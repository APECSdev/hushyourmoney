// daemons/fusion-coord/src/serve.rs
//
// SERVE MODE — the coordinator's live round loop over public Nostr
// relays (v0.1 wire tranche):
//
//   1. ANNOUNCE   publish the signed round announcement (the
//                 CoordId, the fresh round key, tier + network tags);
//                 re-published on the announce interval — relays need
//                 not store the draft-band kinds, so the coordinator
//                 keeps the announcement alive itself (the EIP §5
//                 mitigation).
//   2. INTAKE     gift wraps addressed to the identity key:
//                 JOIN → 23 nonce points; REGISTER → token responses
//                 (the engine validates blindly); COMPONENT × 23 per
//                 player. Every reply is sealed by the ROUND key and
//                 gift-wrapped to the player — the player verifies the
//                 seal sender against the announcement.
//   3. ASSEMBLE    when every registered player's 23 components are
//                 in: the engine assembles (count, fee arithmetic,
//                 shuffled list, session hash, tx skeleton).
//   4. PUBLISH    the signed ROUND event (kind 21015) carrying the
//                 list + session hash + skeleton — the players'
//                 input-signing surface.
//   5. SIGNATURES  players submit BIP-143 input signatures (kind 21016,
//                 gift-wrapped); the coordinator VERIFIES each against
//                 the published skeleton under the pinned consensus
//                 constants, acks progress, and — once every skeleton
//                 input is signature-covered — assembles the witnesses,
//                 broadcasts the fully-signed transaction on the
//                 chain API, and publishes the signed broadcast event
//                 (kind 21017: txid + fee). Aborts roll the round over
//                 (nothing broadcasts on an abort).
//
// Deadlines: the registration phase ends at the register deadline (or
// the pool cap); below the minimum player count the round aborts and a
// fresh round starts. The component phase ends when all registered
// players' components are in (or the component deadline — abort).
// Aborted rounds publish nothing further; players time out client-side
// and rejoin on the next announcement (v0.1 policy; a round-abort
// event is a v0.2 refinement).
//
// Intake is idempotent per sender: a repeated JOIN re-sends the SAME
// nonce points (no new issuance — tokens are one-shot and anti-stuffing
// is the point), and a repeated registration re-sends the SAME token
// responses if it succeeded. Dropped gift wraps are therefore safe to
// retry.
//
// Operational notes: the identity secret comes from a file (mode 600,
// outside the repo — daemons/CONVENTIONS.md §2); the default network
// is signet (dev/test); mainnet operation is a deliberate flag.

use crate::event::NostrEvent;
use crate::identity::CoordinatorIdentity;
use crate::nip59;
use crate::relay::RelayPool;
use crate::round::{RoundCoordinator, RoundParams, RoundError};
use crate::wire::{self, PlayerPacket};
use serde_json::{json, Value};
use crate::watchdog;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// The default relay pool — five public relays, health-verified live
/// (REQ/EOSE probe 2026-12-05; the shuffle live probe 2026-11-30 for
/// the original three). Design rule: keep AT LEAST THREE ACTIVE relays
/// at all times — with five defaults, two can drop and the pool still
/// holds the floor. The ephemeral-band announcements rely on this
/// fan-out: every publish goes to every relay, and any live relay keeps
/// a round alive. Users may add or replace via --relays.
pub const DEFAULT_RELAYS: &[&str] = &[
    "wss://nos.lol",
    "wss://relay.snort.social",
    "wss://nostr.mom",
    "wss://relay.primal.net",
    "wss://offchain.pub",
];

#[derive(Clone)]
pub struct ServeConfig {
    /// Path to the identity secret (the keygen output's secret half).
    pub secret_file: String,
    pub relays: Vec<String>,
    /// The chain tag — mainnet/signet/betanet pools never collide.
    pub network_id: String,
    /// The announcement/round event kinds (the v0.2 kind review).
    pub announce_kind: u64,
    pub round_kind: u64,
    /// The parts channel kind (the RN large-frame bypass — see wire.rs).
    pub part_kind: u64,
    pub tier_sats: u64,
    pub min_players: usize,
    pub max_players: usize,
    pub register_deadline: Duration,
    pub component_deadline: Duration,
    pub announce_interval: Duration,
    /// How long the signature phase waits for every skeleton input to
    /// be covered before the round aborts (nothing broadcasts).
    pub signature_deadline: Duration,
    /// The esplora-style chain API base for the broadcast (POST
    /// {url}/api/tx). Derived from the network when None: signet →
    /// the drivechain.info explorer API; other networks must set it
    /// explicitly.
    pub broadcast_url: Option<String>,
}

impl Default for ServeConfig {
    fn default() -> Self {
        ServeConfig {
            secret_file: String::new(),
            relays: DEFAULT_RELAYS.iter().map(|s| s.to_string()).collect(),
            network_id: "signet".to_string(),
            announce_kind: wire::FUSION_ANNOUNCE_KIND,
            round_kind: wire::FUSION_ROUND_KIND,
            part_kind: wire::FUSION_ROUND_PART_KIND,
            tier_sats: 100_000_000, // 1 ECX pool class
            min_players: 3,
            max_players: 12,
            register_deadline: Duration::from_secs(600),
            component_deadline: Duration::from_secs(600),
            // 30 s (was 120 s) — the 2026-12-06 sidecoin client handoff's
            // ephemeral-window ask: a client that subscribes mid-window
            // catches a live announcement within one interval; the fresh-id
            // re-announce below makes every interval beat re-deliver.
            announce_interval: Duration::from_secs(30),
            signature_deadline: Duration::from_secs(600),
            broadcast_url: None,
        }
    }
}

impl ServeConfig {
    /// The broadcast URL for the configured network (signet default:
    /// the drivechain.info explorer API).
    pub fn effective_broadcast_url(&self) -> Result<String, String> {
        if let Some(url) = &self.broadcast_url {
            return Ok(url.clone());
        }
        match self.network_id.as_str() {
            "signet" => Ok("https://explorer.signet.drivechain.info".to_string()),
            other => Err(format!(
                "no default broadcast URL for network {other:?} — pass --broadcast-url"
            )),
        }
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// A player's wire state within one round.
struct PlayerWire {
    joined: bool,
    registered: bool,
    components: usize,
    /// The JOIN reply content (nonce points) — re-sent verbatim on
    /// repeated JOINs (idempotent, no re-issuance).
    nonce_reply: Value,
    /// The REGISTER reply content (token responses) — re-sent on
    /// retries after success.
    token_reply: Option<Value>,
    /// Set once this player's signature packet verified (re-sends get
    /// re-acked, no state change).
    sigs_acked: bool,
}

enum RoundOutcome {
    Completed,
    Aborted(String),
}

/// Run the coordinator forever: announce → intake → assemble → publish,
/// round after round.
pub fn serve(cfg: &ServeConfig) -> Result<(), String> {
    let secret_hex = std::fs::read_to_string(&cfg.secret_file)
        .map_err(|e| format!("cannot read secret file {}: {e}", cfg.secret_file))?
        .trim()
        .to_string();
    let identity = CoordinatorIdentity::from_secret_hex(&secret_hex)
        .ok_or("the secret file does not hold a valid 32-byte scalar hex")?;

    let pool = RelayPool::new(cfg.relays.clone());
    let filter = json!({
        "kinds": [nip59::GIFT_WRAP_KIND],
        "#p": [identity.public_hex],
        "limit": 0,
    });
    pool.subscribe("fusion-intake", &filter);

    println!("eCash Fusion coordinator — serving");
    println!("  identity (CoordId): {}", identity.public_hex);
    println!("  network: {} · tier: {} sats", cfg.network_id, cfg.tier_sats);
    println!("  relays: {}", pool.urls().join(", "));
    println!("  pool target: {}–{} players", cfg.min_players, cfg.max_players);

    // THE WATCHDOG (2026-12-06, the v0.2 item pulled forward on owner
    // order — humans are live on pool 2): arm the liveness guard that
    // converts the recorded wedge class (a stalled await means the
    // deadline check sharing its turn never runs — pool dark until a
    // MANUAL restart) into a process exit + container restart, the
    // proven fail-closed recovery. Ticked on every event-loop turn.
    watchdog::spawn();
    loop {
        watchdog::tick();
        let outcome = run_round(cfg, &identity, &pool);
        match outcome {
            RoundOutcome::Completed => println!("round complete — starting the next round"),
            RoundOutcome::Aborted(reason) => println!("round aborted: {reason} — starting fresh"),
        }
    }
}

fn run_round(cfg: &ServeConfig, identity: &CoordinatorIdentity, pool: &RelayPool) -> RoundOutcome {
    let mut params = RoundParams::tier_default(cfg.tier_sats);
    params.min_players = cfg.min_players;
    params.network_id = Some(cfg.network_id.clone());
    let mut coord = RoundCoordinator::new(params, identity.clone());

    // 1. ANNOUNCE
    let announcement = coord.announcement(unix_now());
    println!("round opened — round key {}", coord.round_keypair.public_hex);
    pool.publish(&announcement);

    let mut players: HashMap<String, PlayerWire> = HashMap::new();
    let mut registered: Vec<String> = Vec::new();
    let mut seen_events: HashSet<String> = HashSet::new();
    let mut accepted_components: usize = 0;
    let mut registration_closed = false;
    let phase_start = Instant::now();
    let mut last_announce = Instant::now();
    let opened_at = announcement["created_at"].as_u64().unwrap_or_else(unix_now);
    let mut announce_seq = 0u64;

    // 2. INTAKE — the registration phase, then the component phase.
    'intake: loop {
        watchdog::tick();
        // Keep the ephemeral-band announcement alive — every interval a
        // FRESH-ID re-announce (same content, same created_at, a seq tag)
        // so mid-window subscribers and relay-flake windows heal within
        // one beat (the 2026-12-06 sidecoin client handoff).
        if last_announce.elapsed() >= cfg.announce_interval {
            announce_seq += 1;
            pool.publish(&coord.reannouncement(opened_at, announce_seq));
            println!(
                "announcement re-published: seq {announce_seq}, {} s into the registration window",
                phase_start.elapsed().as_secs()
            );
            last_announce = Instant::now();
        }

        // Phase transitions: registration closes at the pool cap or the
        // register deadline (abort below the minimum); the component
        // phase ends when every registered player's components are in.
        let registered_count = registered.len();
        if !registration_closed
            && (registered_count >= cfg.max_players || phase_start.elapsed() >= cfg.register_deadline)
        {
            registration_closed = true;
            if registered_count < cfg.min_players {
                return RoundOutcome::Aborted(format!(
                    "registration deadline: {registered_count} registered < {} minimum",
                    cfg.min_players
                ));
            }
            println!("registration closed with {registered_count} players");
        }
        if registration_closed {
            let expected = coord.params.components_per_player * registered_count;
            if accepted_components >= expected {
                break 'intake;
            }
            if phase_start.elapsed() > cfg.register_deadline + cfg.component_deadline {
                return RoundOutcome::Aborted(format!(
                    "component deadline: {accepted_components}/{expected} components"
                ));
            }
        }

        let Some((_relay, frame)) = pool.recv_timeout(Duration::from_millis(500)) else {
            continue;
        };
        let Some(frame_arr) = frame.as_array() else { continue };
        if frame_arr.first().and_then(Value::as_str) != Some("EVENT") {
            continue; // EOSE / NOTICE / OK — logged nowhere (v0.1)
        }
        let Some(event_v) = frame_arr.get(2) else { continue };
        if event_v.get("kind").and_then(Value::as_u64) != Some(nip59::GIFT_WRAP_KIND) {
            continue;
        }
        let event_id = event_v
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if !event_id.is_empty() && !seen_events.insert(event_id) {
            continue; // dedup across relays
        }
        let Ok(gift) = serde_json::from_value::<NostrEvent>(event_v.clone()) else {
            continue;
        };
        let now = unix_now();
        let Ok(packet) = wire::intake_gift(&gift, &identity.secret, now) else {
            continue; // not for us / malformed — silent (covert intake)
        };
        let sender_hex = hex::encode(match &packet {
            PlayerPacket::Join { sender_x } => *sender_x,
            PlayerPacket::Register { sender_x, .. } => *sender_x,
            PlayerPacket::Component { sender_x, .. } => *sender_x,
            PlayerPacket::Sigs { sender_x, .. } => *sender_x,
        });
        match packet {
            PlayerPacket::Join { .. } => {
                if !registration_closed {
                    let entry = players.entry(sender_hex.clone()).or_insert_with(|| PlayerWire {
                        joined: false,
                        registered: false,
                        components: 0,
                        nonce_reply: Value::Null,
                        token_reply: None,
                        sigs_acked: false,
                    });
                    if !entry.joined {
                        let points = coord.issue_nonces(coord.params.components_per_player);
                        entry.nonce_reply = wire::reply_nonce_points(&points);
                        entry.joined = true;
                        println!("join: {}", &sender_hex[..8.min(sender_hex.len())]);
                    }
                    // Send (or re-send) the nonce reply.
                    if let Some(reply) = send_reply(&coord, &entry.nonce_reply, &sender_hex) {
                        pool.publish(&reply);
                    }
                } else if let Some(reply) =
                    send_reply(&coord, &wire::reply_error("registration closed"), &sender_hex)
                {
                    pool.publish(&reply);
                }
            }
            PlayerPacket::Register { registration, .. } => {
                let Some(entry) = players.get_mut(&sender_hex) else {
                    continue; // never joined — drop
                };
                if entry.registered {
                    // Idempotent retry: re-send the stored responses.
                    if let Some(token_reply) = entry.token_reply.clone() {
                        if let Some(reply) = send_reply(&coord, &token_reply, &sender_hex) {
                            pool.publish(&reply);
                        }
                    }
                    continue;
                }
                if registration_closed {
                    continue; // late registration — drop silently
                }
                match coord.register(&registration) {
                    Ok(responses) => {
                        entry.token_reply = Some(wire::reply_token_responses(&responses));
                        entry.registered = true;
                        registered.push(sender_hex.clone());
                        println!(
                            "registered: {} ({} registered)",
                            &sender_hex[..8.min(sender_hex.len())],
                            registered.len()
                        );
                        if let Some(reply) =
                            send_reply(&coord, &entry.token_reply.clone().unwrap(), &sender_hex)
                        {
                            pool.publish(&reply);
                        }
                    }
                    Err(e) => {
                        let reason = describe_error(&e);
                        println!("registration rejected: {reason}");
                        if let Some(reply) =
                            send_reply(&coord, &wire::reply_error(&reason), &sender_hex)
                        {
                            pool.publish(&reply);
                        }
                    }
                }
            }
            PlayerPacket::Sigs { .. } => {
                // Nothing to sign yet — the round is still assembling;
                // signature packets are only meaningful after the
                // published skeleton (the sig phase below).
            }
            PlayerPacket::Component { component, .. } => {
                let Some(entry) = players.get_mut(&sender_hex) else {
                    continue;
                };
                if !entry.registered {
                    continue; // components before registration — drop
                }
                match coord.accept_component(&component) {
                    Ok(true) => {
                        accepted_components += 1;
                        entry.components += 1;
                    }
                    Ok(false) => {} // silent dedup
                    Err(e) => {
                        println!("component rejected: {}", describe_error(&e));
                    }
                }
            }
        }
    }

    // 3. ASSEMBLE
    let Ok(list) = coord.finalize_components() else {
        return RoundOutcome::Aborted("assembly failed (fee arithmetic)".to_string());
    };
    let Ok(skeleton) = coord.tx_skeleton() else {
        return RoundOutcome::Aborted("skeleton failed".to_string());
    };
    let session_hash = coord.session_hash.expect("finalize set it");

    // 4. PUBLISH
    let round = wire::round_event(
        identity,
        &coord.round_keypair.public_hex,
        &cfg.network_id,
        cfg.tier_sats,
        &session_hash,
        &list,
        &skeleton,
        unix_now(),
        cfg.round_kind,
    );
    pool.publish(&round.to_json());
    // THE RN LARGE-FRAME BYPASS (2026-12-05): publish the identical
    // round content in <= 8 KB slices on the parts channel (kind 21018)
    // — the mobile player reassembles; the Rust bots keep the legacy
    // single-event path above. The content is ASCII JSON (hex + digits),
    // so byte slicing cannot split a UTF-8 sequence.
    {
        let content = &round.content;
        // Hard assert (not debug_assert): this guard must survive the
        // release build (Kudelski 2020 O-01 lineage — Python asserts
        // compiled out under -O; Rust debug_assert! compiles out under
        // --release, and this ships as a release image).
        assert!(content.is_ascii(), "round content must be ASCII for part slicing");
        const PART_BYTES: usize = 8_000;
        let bytes = content.as_bytes();
        let n_parts = bytes.len().div_ceil(PART_BYTES);
        for (i, slice) in bytes.chunks(PART_BYTES).enumerate() {
            watchdog::tick();
            let chunk = std::str::from_utf8(slice)
                .expect("ASCII round content slices on byte boundaries");
            let part = wire::round_part_event(
                identity,
                &coord.round_keypair.public_hex,
                i,
                n_parts,
                chunk,
                unix_now(),
                cfg.part_kind,
            );
            pool.publish(&part.to_json());
            // PACE THE SLICES (2026-12-06 device capture: the mobile JS
            // pipeline dies after any event-loop turn that processes
            // >~10-20 KB of socket data — six 7 KB parts delivered in
            // one burst share one turn and kill the loop AFTER the
            // reassembly completes, stranding the signature). One
            // slice per ~250 ms puts each slice in its own turn.
            if i + 1 < n_parts {
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        println!("round parts: {} x <= 8 KB (kind {})", n_parts, cfg.part_kind);
    }
    println!(
        "assembled: {} inputs / {} outputs — session hash {}",
        skeleton.inputs.len(),
        skeleton.outputs.len(),
        hex::encode(&session_hash[..8])
    );

    // 5. SIGNATURES — verify each BIP-143 input signature against the
    //    published skeleton (the pinned consensus constants); every
    //    skeleton input must be covered before anything broadcasts.
    let mut tx = crate::bip143::skeleton_to_tx(&skeleton);
    let n_inputs = tx.inputs.len();
    let mut covered = vec![false; n_inputs];
    let mut covered_count = 0usize;
    let sig_start = Instant::now();
    let session_hash_hex = hex::encode(session_hash);
    while covered_count < n_inputs {
        watchdog::tick();
        if sig_start.elapsed() >= cfg.signature_deadline {
            return RoundOutcome::Aborted(format!(
                "signature deadline: {covered_count}/{n_inputs} inputs signed — nothing broadcast"
            ));
        }
        let Some((_relay, frame)) = pool.recv_timeout(Duration::from_millis(500)) else {
            continue;
        };
        let Some(frame_arr) = frame.as_array() else { continue };
        if frame_arr.first().and_then(Value::as_str) != Some("EVENT") {
            continue;
        }
        let Some(event_v) = frame_arr.get(2) else { continue };
        if event_v.get("kind").and_then(Value::as_u64) != Some(nip59::GIFT_WRAP_KIND) {
            continue;
        }
        let event_id = event_v.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        if !event_id.is_empty() && !seen_events.insert(event_id) {
            continue;
        }
        let Ok(gift) = serde_json::from_value::<NostrEvent>(event_v.clone()) else {
            continue;
        };
        let now = unix_now();
        let Ok(packet) = wire::intake_gift(&gift, &identity.secret, now) else {
            continue;
        };
        let PlayerPacket::Sigs { sender_x, entries } = packet else {
            continue; // late joins/components — the round is assembling
        };
        let sender_hex = hex::encode(sender_x);
        let mut all_ok = true;
        for e in entries {
            let ok = e.index < n_inputs
                && e.pubkey == tx.inputs[e.index].pubkey
                && tx.verify_sig_at(e.index, &e.sig);
            if ok {
                if !covered[e.index] {
                    covered[e.index] = true;
                    covered_count += 1;
                }
                tx.inputs[e.index].sig = Some(e.sig.clone());
                println!(
                    "signature verified: input {} by {}… ({covered_count}/{n_inputs} covered)",
                    e.index,
                    &sender_hex[..8.min(sender_hex.len())]
                );
            } else {
                all_ok = false;
                println!("signature REJECTED: input {} by {}…", e.index, &sender_hex[..8.min(sender_hex.len())]);
            }
        }
        let reply = if all_ok {
            wire::reply_sig_ack(covered_count, n_inputs)
        } else {
            wire::reply_error("signature rejected — wrong index, wrong pubkey, or invalid BIP-143 signature")
        };
        if let Some(reply) = send_reply(&coord, &reply, &sender_hex) {
            pool.publish(&reply);
        }
    }

    // 6. BROADCAST — assemble the witnesses (all inputs covered),
    //    broadcast on the chain API, publish the signed receipt.
    let txid_local = tx.txid_hex();
    let fee = tx.fee_sats();
    if fee <= 0 {
        return RoundOutcome::Aborted(format!("fee arithmetic impossible: {fee} sats"));
    }
    let Ok(url) = cfg.effective_broadcast_url() else {
        return RoundOutcome::Aborted("no broadcast URL for this network".to_string());
    };
    let raw = tx.hex();
    println!("all {n_inputs} inputs signed — broadcasting {} (fee {fee} sats, {} B)…", &txid_local, raw.len() / 2);
    let resp = match crate::bip143::broadcast(&raw, &url) {
        Ok(resp) => resp,
        Err(e) => {
            println!("BROADCAST FAILED: {e}");
            return RoundOutcome::Aborted(format!("broadcast failed: {e}"));
        }
    };
    println!("chain API: {resp}");
    if !resp.contains(&txid_local) {
        return RoundOutcome::Aborted("broadcast txid mismatch — chain reported a different txid".to_string());
    }
    let receipt = wire::tx_event(
        identity,
        &coord.round_keypair.public_hex,
        &cfg.network_id,
        cfg.tier_sats,
        &session_hash_hex,
        &txid_local,
        fee,
        n_inputs,
        tx.outputs.len(),
        unix_now(),
    );
    pool.publish(&receipt.to_json());
    println!("broadcast complete — tx {txid_local} (event id {}…)", &receipt.id[..16]);
    RoundOutcome::Completed
}

fn send_reply(coord: &RoundCoordinator, content: &Value, recipient_hex: &str) -> Option<Value> {
    let recipient: [u8; 32] = hex::decode(recipient_hex).ok()?.try_into().ok()?;
    let event = wire::send_reply(content, &coord.round_keypair.secret, &recipient, unix_now()).ok()?;
    Some(event.to_json())
}

fn describe_error(e: &RoundError) -> String {
    match e {
        RoundError::BadRegistration(s) | RoundError::BadComponent(s) | RoundError::RoundFailure(s) => {
            s.clone()
        }
    }
}
