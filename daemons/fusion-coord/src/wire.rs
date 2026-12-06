// daemons/fusion-coord/src/wire.rs
//
// The eCash Fusion WIRE VOCABULARY — the NIP-59 rumor kinds, the JSON
// message codecs, and the intake pipeline that feeds the round engine.
//
// The transport model (the EIP §5): player→coordinator packets ride
// NIP-59 gift wraps (the rumor inside is UNSIGNED — the seal's
// signature authenticates the sender, and the rumor's pubkey must equal
// the seal's, the same anti-impersonation cross-check the family's
// shuffle registrations use); the coordinator's public artifacts
// (announcements, round completions) are plain signed NIP-01 events.
//
// The kinds (draft band, all revisable by the v0.2 kind review):
//
//   21010 ANNOUNCE       signed by the pinned identity — the round key,
//                        params, tier + network tags (identity.rs)
//   21011 JOIN           player→coordinator rumor: request 23 nonce
//                        points. Content: "" (the seal sender is the
//                        player's round key).
//   21012 REGISTER       player→coordinator rumor: the full Message-3
//                        registration JSON.
//   21013 COMPONENT      player→coordinator rumor: ONE covert component
//                        (23 gift wraps per player — unlinkable
//                        arrivals).
//   21014 REPLY          coordinator→player rumor: the nonce points,
//                        the token responses, or an intake error.
//                        Sealed by the ROUND key — players verify the
//                        seal sender against the announcement's round
//                        key.
//   21015 ROUND           signed by the pinned identity: the shuffled
//                         component list, the session hash, and the tx
//                         skeleton (the players' input-signing surface).
//   21016 SIGS            player→coordinator rumor: the player's BIP-143
//                         input signatures over the published skeleton
//                         (each names its skeleton input index; the
//                         signature must verify against that input's
//                         declared pubkey + amount).
//   21017 TX              signed by the pinned identity: the broadcast
//                         receipt — the session hash, the txid, and
//                         the fee of the fully-signed, broadcast
//                         transaction. Players verify the txid against
//                         the one they computed from the skeleton
//                         (the consensus txid excludes witnesses, so
//                         it is known BEFORE any signature exists).
//
// JSON field names are camelCase, matching the announcement content
// the wallets already parse. Registration/component codecs round-trip
// the engine's structs exactly.

use crate::crypto::pubkey_x_only;
use crate::event::NostrEvent;
use crate::nip59;
use crate::round::{CovertComponent, ComponentBody, Registration};
use crate::schnorr;
use k256::Scalar;
use serde_json::{json, Value};

pub use crate::identity::FUSION_ANNOUNCE_KIND;

pub const FUSION_JOIN_KIND: u64 = 21011;
pub const FUSION_REGISTER_KIND: u64 = 21012;
pub const FUSION_COMPONENT_KIND: u64 = 21013;
pub const FUSION_REPLY_KIND: u64 = 21014;
pub const FUSION_ROUND_KIND: u64 = 21015;
/// THE RN LARGE-FRAME BYPASS (2026-12-05): React Native's WebSocket
/// bridge kills the JS runtime when a large (~20 KB) text frame lands —
/// five device captures, every round skeleton, zero exceptions. The
/// parts channel re-publishes the IDENTICAL round-event content in
/// ≤ 8 KB slices (kind 21018); the mobile player reassembles and signs
/// without ever receiving a large frame. The Rust bots keep the legacy
/// single-event 21015 path (they are not subject to the RN bug).
pub const FUSION_ROUND_PART_KIND: u64 = 21018;
pub const FUSION_SIGS_KIND: u64 = 21016;
pub const FUSION_TX_KIND: u64 = 21017;

// ---- registration codec -------------------------------------------------

pub fn registration_to_json(reg: &Registration) -> Value {
    json!({
        "commitments": reg.commitments.iter().map(|c| json!({
            "saltHash": hex::encode(c.salt_hash),
            "pedersen": c.pedersen_hex,
            "commKey": c.comm_key_hex,
        })).collect::<Vec<_>>(),
        "totalNonce": reg.total_nonce_hex,
        "totalAmount": reg.total_amount,
        "xHash": hex::encode(reg.x_hash),
        "noncePoints": reg.nonce_points,
        "blindRequests": reg.blind_requests,
    })
}

pub fn registration_from_json(v: &Value) -> Option<Registration> {
    let commitments = v.get("commitments")?.as_array()?.iter().map(|c| {
        let salt = hex::decode(c.get("saltHash")?.as_str()?).ok()?;
        let pedersen = c.get("pedersen")?.as_str()?.to_string();
        let comm_key = c.get("commKey")?.as_str()?.to_string();
        if salt.len() != 32 {
            return None;
        }
        Some(crate::round::ComponentCommitment {
            salt_hash: salt.try_into().unwrap(),
            pedersen_hex: pedersen,
            comm_key_hex: comm_key,
        })
    }).collect::<Option<Vec<_>>>()?;
    let total_nonce_hex = v.get("totalNonce")?.as_str()?.to_string();
    let total_amount = v.get("totalAmount")?.as_i64()?;
    let x_hash = hex::decode(v.get("xHash")?.as_str()?).ok()?;
    if x_hash.len() != 32 {
        return None;
    }
    let nonce_points = v
        .get("noncePoints")?
        .as_array()?
        .iter()
        .map(|p| p.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()?;
    let blind_requests = v
        .get("blindRequests")?
        .as_array()?
        .iter()
        .map(|p| p.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()?;
    Some(Registration {
        commitments,
        total_nonce_hex,
        total_amount,
        x_hash: x_hash.try_into().unwrap(),
        nonce_points,
        blind_requests,
    })
}

// ---- component codec ------------------------------------------------------

pub fn component_to_json(comp: &CovertComponent) -> Value {
    let body = match &comp.body {
        ComponentBody::Input { txid, vout, pubkey_compressed_hex, amount } => json!({
            "type": "input",
            "txid": hex::encode(txid),
            "vout": vout,
            "pubkey": pubkey_compressed_hex,
            "amount": amount,
        }),
        ComponentBody::Output { script_hex, amount } => json!({
            "type": "output",
            "script": script_hex,
            "amount": amount,
        }),
        ComponentBody::Blank => json!({"type": "blank"}),
    };
    json!({
        "salt": hex::encode(comp.salt),
        "body": body,
        "tokenPoint": comp.token_blinded_point_hex,
        "tokenSignature": comp.token_signature_hex,
    })
}

pub fn component_from_json(v: &Value) -> Option<CovertComponent> {
    let salt = hex::decode(v.get("salt")?.as_str()?).ok()?;
    if salt.len() != 32 {
        return None;
    }
    let body_v = v.get("body")?;
    let body = match body_v.get("type")?.as_str()? {
        "input" => {
            let txid = hex::decode(body_v.get("txid")?.as_str()?).ok()?;
            if txid.len() != 32 {
                return None;
            }
            ComponentBody::Input {
                txid: txid.try_into().unwrap(),
                vout: body_v.get("vout")?.as_u64()? as u32,
                pubkey_compressed_hex: body_v.get("pubkey")?.as_str()?.to_string(),
                amount: body_v.get("amount")?.as_u64()?,
            }
        }
        "output" => ComponentBody::Output {
            script_hex: body_v.get("script")?.as_str()?.to_string(),
            amount: body_v.get("amount")?.as_u64()?,
        },
        "blank" => ComponentBody::Blank,
        _ => return None,
    };
    Some(CovertComponent {
        salt: salt.try_into().unwrap(),
        body,
        token_blinded_point_hex: v.get("tokenPoint")?.as_str()?.to_string(),
        token_signature_hex: v.get("tokenSignature")?.as_str()?.to_string(),
    })
}

// ---- the player-side packets ---------------------------------------------

/// A decoded player packet (the intake's output).
#[derive(Debug)]
pub enum PlayerPacket {
    /// A join request — the sender wants 23 nonce points.
    Join { sender_x: [u8; 32] },
    /// A full registration.
    Register { sender_x: [u8; 32], registration: Registration },
    /// One covert component.
    Component { sender_x: [u8; 32], component: CovertComponent },
    /// The player's BIP-143 input signatures (kind 21016).
    Sigs { sender_x: [u8; 32], entries: Vec<SigEntry> },
}

/// One input signature: the skeleton input index + the DER signature
/// (hashtype byte included) + the compressed pubkey (which must equal
/// the input component's declared pubkey).
#[derive(Clone, Debug)]
pub struct SigEntry {
    pub index: usize,
    pub sig: Vec<u8>,
    pub pubkey: Vec<u8>,
}

/// Decode a rumor into a player packet. The rumor's pubkey must equal
/// the seal sender's key (anti-impersonation), so intake passes the
/// verified seal pubkey alongside.
pub fn decode_player_packet(rumor: &Value, seal_pub_x: &[u8; 32]) -> Result<PlayerPacket, &'static str> {
    let stated = rumor
        .get("pubkey")
        .and_then(Value::as_str)
        .ok_or("wire: rumor has no pubkey")?;
    let stated_x: [u8; 32] = hex::decode(stated)
        .map_err(|_| "wire: bad rumor pubkey")?
        .try_into()
        .map_err(|_| "wire: bad rumor pubkey")?;
    if stated_x != *seal_pub_x {
        return Err("wire: rumor pubkey does not match its seal signer");
    }
    let kind = rumor
        .get("kind")
        .and_then(Value::as_u64)
        .ok_or("wire: rumor has no kind")?;
    let content = rumor.get("content").and_then(Value::as_str).unwrap_or("");
    match kind {
        FUSION_JOIN_KIND => Ok(PlayerPacket::Join { sender_x: stated_x }),
        FUSION_REGISTER_KIND => {
            let reg_v: Value = if content.trim().is_empty() {
                return Err("wire: empty registration");
            } else {
                serde_json::from_str(content).map_err(|_| "wire: registration is not JSON")?
            };
            let registration = registration_from_json(&reg_v)
                .ok_or("wire: malformed registration")?;
            Ok(PlayerPacket::Register { sender_x: stated_x, registration })
        }
        FUSION_COMPONENT_KIND => {
            let comp_v: Value = serde_json::from_str(content)
                .map_err(|_| "wire: component is not JSON")?;
            let component = component_from_json(&comp_v)
                .ok_or("wire: malformed component")?;
            Ok(PlayerPacket::Component { sender_x: stated_x, component })
        }
        FUSION_SIGS_KIND => {
            let sigs_v: Value = if content.trim().is_empty() {
                return Err("wire: empty signature packet");
            } else {
                serde_json::from_str(content).map_err(|_| "wire: signature packet is not JSON")?
            };
            let arr = sigs_v
                .get("sigs")
                .and_then(Value::as_array)
                .ok_or("wire: signature packet has no sigs array")?;
            let mut entries = Vec::with_capacity(arr.len());
            for e in arr {
                let index = e.get("index").and_then(Value::as_u64).ok_or("wire: sig entry has no index")? as usize;
                let sig = hex::decode(e.get("sig").and_then(Value::as_str).ok_or("wire: sig entry has no sig")?)
                    .map_err(|_| "wire: sig entry is not hex")?;
                let pubkey = hex::decode(e.get("pubkey").and_then(Value::as_str).ok_or("wire: sig entry has no pubkey")?)
                    .map_err(|_| "wire: sig entry pubkey is not hex")?;
                entries.push(SigEntry { index, sig, pubkey });
            }
            if entries.is_empty() {
                return Err("wire: signature packet is empty");
            }
            Ok(PlayerPacket::Sigs { sender_x: stated_x, entries })
        }
        _ => Err("wire: unknown fusion rumor kind"),
    }
}

/// The player's SIGS rumor content (kind 21016) — one entry per input
/// the player owns in the published skeleton.
pub fn sigs_content(session_hash_hex: &str, entries: &[SigEntry]) -> Value {
    json!({
        "sessionHash": session_hash_hex,
        "sigs": entries.iter().map(|e| json!({
            "index": e.index,
            "sig": hex::encode(&e.sig),
            "pubkey": hex::encode(&e.pubkey),
        })).collect::<Vec<_>>(),
    })
}

/// Unwrap + decode a player's gift wrap against the coordinator's
/// identity secret — the serve loop's intake entry point. No pinned
/// expected sender: any player may join; the rumor/seal pubkey
/// cross-check inside decode_player_packet is the authentication
/// bound.
pub fn intake_gift(
    gift: &NostrEvent,
    coordinator_secret: &Scalar,
    now: u64,
) -> Result<PlayerPacket, &'static str> {
    let unwrapped = nip59::unwrap_gift_full(gift, coordinator_secret, None, now)?;
    decode_player_packet(&unwrapped.rumor, &unwrapped.seal_pub_x)
}

// ---- the coordinator-side packets -----------------------------------------

/// The REPLY rumor content (kind 21014) — exactly one of these shapes.
pub fn reply_nonce_points(points: &[String]) -> Value {
    json!({ "noncePoints": points })
}

pub fn reply_token_responses(responses: &[String]) -> Value {
    json!({ "tokenResponses": responses })
}

pub fn reply_error(reason: &str) -> Value {
    json!({ "error": reason })
}

/// The signature-phase ack (a 21014 reply): how many skeleton inputs
/// are signature-covered now, of how many total.
pub fn reply_sig_ack(covered: usize, total: usize) -> Value {
    json!({ "sigAck": { "covered": covered, "total": total } })
}

/// Seal + gift-wrap a reply to a player under the coordinator's round
/// key (the player verifies the seal sender against the announcement's
/// round key).
pub fn send_reply(
    content: &Value,
    round_secret: &Scalar,
    recipient_x: &[u8; 32],
    now: u64,
) -> Result<NostrEvent, &'static str> {
    let round_pub = pubkey_x_only(round_secret);
    let rumor = nip59::create_rumor(&round_pub, now, FUSION_REPLY_KIND, json!([]), &content.to_string());
    nip59::wrap_rumor(&rumor, round_secret, &round_pub, recipient_x, now)
}

/// The ROUND completion event (kind 21015) — the public, signed
/// artifact carrying the shuffled component list, the session hash,
/// and the tx skeleton.
pub fn round_part_event(
    identity: &crate::identity::CoordinatorIdentity,
    round_key_hex: &str,
    part_index: usize,
    part_of: usize,
    chunk: &str,
    created_at: u64,
    kind: u64,
) -> NostrEvent {
    let content = json!({
        "v": 1,
        "roundKey": round_key_hex,
        "part": part_index,
        "of": part_of,
        "chunk": chunk,
    })
    .to_string();
    let tags = json!([
        ["fusion", "v1"],
        ["part", part_index.to_string()],
        ["of", part_of.to_string()],
        ["round", round_key_hex],
    ]);
    crate::event::sign_event(
        &identity.public_hex,
        created_at,
        kind,
        &tags,
        &content,
        &identity.secret,
    )
}

pub fn round_event(
    identity: &crate::identity::CoordinatorIdentity,
    round_key_hex: &str,
    network_id: &str,
    tier_sats: u64,
    session_hash: &[u8; 32],
    list: &[CovertComponent],
    tx: &crate::round::TxSkeleton,
    created_at: u64,
    kind: u64,
) -> NostrEvent {
    let content = json!({
        "v": 1,
        "roundKey": round_key_hex,
        "sessionHash": hex::encode(session_hash),
        "list": list.iter().map(component_to_json).collect::<Vec<_>>(),
        "tx": {
            "inputs": tx.inputs.iter().map(|i| json!({
                "txid": hex::encode(i.txid),
                "vout": i.vout,
                "pubkey": i.pubkey_compressed_hex,
                "amount": i.amount,
            })).collect::<Vec<_>>(),
            "outputs": tx.outputs.iter().map(|o| json!({
                "script": o.script_hex,
                "amount": o.amount,
            })).collect::<Vec<_>>(),
        },
    })
    .to_string();
    let tags = json!([
        ["fusion", "v1"],
        ["tier", tier_sats.to_string()],
        ["network", network_id],
        ["round", round_key_hex],
    ]);
    crate::event::sign_event(
        &identity.public_hex,
        created_at,
        kind,
        &tags,
        &content,
        &identity.secret,
    )
}

/// The BROADCAST event (kind 21017) — the signed on-chain receipt:
/// the session hash, the broadcast txid, and the fee of the completed
/// fusion transaction.
pub fn tx_event(
    identity: &crate::identity::CoordinatorIdentity,
    round_key_hex: &str,
    network_id: &str,
    tier_sats: u64,
    session_hash_hex: &str,
    txid_hex: &str,
    fee_sats: i128,
    n_inputs: usize,
    n_outputs: usize,
    created_at: u64,
) -> NostrEvent {
    let content = json!({
        "v": 1,
        "roundKey": round_key_hex,
        "sessionHash": session_hash_hex,
        "txid": txid_hex,
        "feeSats": fee_sats,
        "inputs": n_inputs,
        "outputs": n_outputs,
        "status": "broadcast",
    })
    .to_string();
    let tags = json!([
        ["fusion", "v1"],
        ["tier", tier_sats.to_string()],
        ["network", network_id],
        ["round", round_key_hex],
    ]);
    crate::event::sign_event(
        &identity.public_hex,
        created_at,
        FUSION_TX_KIND,
        &tags,
        &content,
        &identity.secret,
    )
}

/// Verify a coordinator public event (announcement or round) against
/// the pinned identity — the wallets' verification path.
pub fn verify_coordinator_event(event: &NostrEvent, pinned_x: &[u8; 32]) -> bool {
    if hex::encode(pinned_x) != event.pubkey {
        return false;
    }
    crate::event::verify_event(event)
}

/// Schnorr re-export convenience for callers verifying seal senders.
pub fn verify_signature(pubkey_x: &[u8; 32], msg: &[u8; 32], sig: &[u8; 64]) -> bool {
    schnorr::verify(pubkey_x, msg, sig)
}
