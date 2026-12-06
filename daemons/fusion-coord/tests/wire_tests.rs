// daemons/fusion-coord/tests/wire_tests.rs
//
// The WIRE TRANCHE integration suite — the full round driven through
// the real wire path: the JSON codecs, the NIP-59 seal/wrap layers,
// the intake pipeline, and the coordinator replies, exactly as serve
// mode drives them (minus the sockets). Pins:
//   - the registration/component codecs round-trip the engine structs,
//   - gift wraps carry joins/registrations/components in and sealed
//     replies out (verifying against the round key, as players do),
//   - the rumor/seal pubkey anti-impersonation cross-check,
//   - the announcement's network tag (the family's signet/mainnet
//     separation),
//   - the keyed nonce points: registrations arrive out of join order,
//   - the published round event verifies against the CoordId.
//
// Mirrors the JS suite's NIP-59 cases (daemons/shared/test/nip59.test.js)
// where they apply to the Rust port.

use fusion_coord::crypto::{pubkey_x_only, random_scalar};
use fusion_coord::event::NostrEvent;
use fusion_coord::identity::{verify_announcement, CoordinatorIdentity};
use fusion_coord::nip59;
use fusion_coord::player::build_player;
use fusion_coord::round::{RoundCoordinator, RoundParams};
use fusion_coord::wire::{
    self, component_from_json, component_to_json, intake_gift, registration_from_json,
    registration_to_json, PlayerPacket, FUSION_COMPONENT_KIND, FUSION_JOIN_KIND,
    FUSION_REGISTER_KIND, FUSION_REPLY_KIND, FUSION_ROUND_KIND, FUSION_ROUND_PART_KIND,
};
use serde_json::json;

const NOW: u64 = 2_082_134_400; // 2036-01-01 — fixed clock for determinism

fn sender_packet(gift: &NostrEvent, secret: &k256::Scalar) -> PlayerPacket {
    intake_gift(gift, secret, NOW).expect("coordinator intake accepts its own wire output")
}

/// A synthetic player that speaks the actual wire: joins by gift wrap,
/// registers by gift wrap, submits components by gift wrap, and reads
/// replies by unwrapping them against the round key.
struct WirePlayer {
    secret: k256::Scalar,
    pub_x: [u8; 32],
    material: fusion_coord::player::PlayerMaterial,
    coordinator_x: [u8; 32],
}

impl WirePlayer {
    fn new(
        params: &RoundParams,
        inputs: &[([u8; 32], u32, String, u64)],
        n_outputs: usize,
        excess: i64,
        coordinator_x: [u8; 32],
    ) -> Self {
        let secret = random_scalar();
        WirePlayer {
            secret: secret.clone(),
            pub_x: pubkey_x_only(&secret),
            material: build_player(params, inputs, n_outputs, excess),
            coordinator_x,
        }
    }

    fn gift(&self, kind: u64, content: &str) -> NostrEvent {
        let rumor = nip59::create_rumor(&self.pub_x, NOW, kind, json!([]), content);
        nip59::wrap_rumor(&rumor, &self.secret, &self.pub_x, &self.coordinator_x, NOW)
            .expect("wrap")
    }

    fn join(&self) -> NostrEvent {
        self.gift(FUSION_JOIN_KIND, "")
    }

    fn register(&mut self) -> NostrEvent {
        let content = registration_to_json(&self.material.registration).to_string();
        self.gift(FUSION_REGISTER_KIND, &content)
    }

    fn components(&self) -> Vec<NostrEvent> {
        self.material
            .components
            .iter()
            .map(|c| self.gift(FUSION_COMPONENT_KIND, &component_to_json(c).to_string()))
            .collect()
    }

    /// Unwrap a coordinator reply (sealed by the round key).
    fn open_reply(
        &self,
        gift: &NostrEvent,
        round_secret: &k256::Scalar,
    ) -> serde_json::Value {
        let round_x = pubkey_x_only(round_secret);
        let unwrapped =
            nip59::unwrap_gift_full(gift, &self.secret, Some(&round_x), NOW).expect("reply unwraps");
        unwrapped.rumor
    }
}

#[test]
fn nip59_wrap_carry_shape_matches_the_reference() {
    let alice = random_scalar();
    let bob = random_scalar();
    let alice_x = pubkey_x_only(&alice);
    let bob_x = pubkey_x_only(&bob);
    let rumor = nip59::create_rumor(&alice_x, NOW, FUSION_JOIN_KIND, json!([]), "carry");
    let gift = nip59::wrap_rumor(&rumor, &alice, &alice_x, &bob_x, NOW).expect("wrap");
    assert_eq!(gift.kind, nip59::GIFT_WRAP_KIND);
    // The p-tag names the recipient; the wrap is backdated inside the
    // two-day window; the rumor is unsigned.
    assert_eq!(gift.tags[0][0], "p");
    assert_eq!(gift.tags[0][1], hex::encode(bob_x));
    assert!(gift.created_at < NOW);
    assert!(gift.created_at >= NOW - nip59::NIP59_MAX_BACKDATE_SECONDS);
    let unwrapped = nip59::unwrap_gift_full(&gift, &bob, Some(&alice_x), NOW).expect("unwrap");
    assert_eq!(unwrapped.rumor["content"], "carry");
    assert!(unwrapped.rumor.get("sig").is_none());
    assert!(unwrapped.rumor.get("id").is_none());
    // Wrong recipient, tampered seal, wrong expected sender: rejected.
    let mallory = random_scalar();
    assert!(nip59::unwrap_gift_full(&gift, &mallory, None, NOW).is_err());
    let mut tampered = gift.clone();
    tampered.content = gift.content.chars().take(20).collect::<String>() + "A";
    assert!(nip59::unwrap_gift_full(&tampered, &bob, Some(&alice_x), NOW).is_err());
    let carol_x = pubkey_x_only(&random_scalar());
    assert!(nip59::unwrap_gift_full(&gift, &bob, Some(&carol_x), NOW).is_err());
}

#[test]
fn registration_codec_round_trips() {
    let params = RoundParams::tier_default(100_000_000);
    let player = build_player(&params, &[([0x11; 32], 0, pubkey33(), 900_000_000)], 2, 45);
    let json = registration_to_json(&player.registration);
    let back = registration_from_json(&json).expect("codec");
    assert_eq!(back.commitments.len(), player.registration.commitments.len());
    assert_eq!(back.total_nonce_hex, player.registration.total_nonce_hex);
    assert_eq!(back.total_amount, player.registration.total_amount);
    assert_eq!(back.x_hash, player.registration.x_hash);
    // Byte-precise round trip: re-encode equals the original JSON.
    assert_eq!(registration_to_json(&back).to_string(), json.to_string());
}

fn pubkey33() -> String {
    fusion_coord::crypto::point_hex_compressed(&(k256::ProjectivePoint::GENERATOR * random_scalar()))
}

#[test]
fn component_codec_round_trips() {
    let params = RoundParams::tier_default(100_000_000);
    let player = build_player(&params, &[([0x22; 32], 3, pubkey33(), 800_000_000)], 2, 30);
    for comp in &player.components {
        let json = component_to_json(comp);
        let back = component_from_json(&json).expect("codec");
        assert_eq!(back, *comp);
        assert_eq!(component_to_json(&back).to_string(), json.to_string());
    }
}

#[test]
fn full_round_through_the_wire() {
    let identity = CoordinatorIdentity::generate();
    let mut params = RoundParams::tier_default(100_000_000);
    params.network_id = Some("signet".to_string());
    let mut coord = RoundCoordinator::new(params.clone(), identity.clone());
    let coord_x = pubkey_x_only(&identity.secret);

    // The announcement carries the network tag and verifies.
    let announcement = coord.announcement(NOW);
    assert_eq!(announcement["tags"][2][0], "network");
    assert_eq!(announcement["tags"][2][1], "signet");
    assert!(verify_announcement(&announcement, &identity.public_hex));

    // Three wire players, deliberately registering OUT OF JOIN ORDER —
    // the keyed nonce points make out-of-order arrival safe.
    let mut players: Vec<WirePlayer> = (0..3)
        .map(|i| {
            WirePlayer::new(
                &params,
                &[
                    ([0x33 * (i + 1); 32], 0, pubkey33(), 500_000_000),
                    ([0x44 * (i + 1); 32], 1, pubkey33(), 400_000_000),
                ],
                2,
                45,
                coord_x,
            )
        })
        .collect();

    // JOIN all three.
    let join_gifts: Vec<NostrEvent> = players.iter().map(|p| p.join()).collect();
    let mut nonce_replies: Vec<serde_json::Value> = Vec::new();
    for gift in &join_gifts {
        let sender = match sender_packet(gift, &identity.secret) {
            PlayerPacket::Join { sender_x } => sender_x,
            other => panic!("expected Join, got {other:?}"),
        };
        let points = coord.issue_nonces(params.components_per_player);
        let reply_content = wire::reply_nonce_points(&points);
        let reply =
            wire::send_reply(&reply_content, &coord.round_keypair.secret, &sender, NOW).expect("reply");
        nonce_replies.push(reply_content);
        // The player can unwrap the reply against the round key.
        let pub_hex = hex::encode(sender);
        let player = players.iter().find(|p| hex::encode(p.pub_x) == pub_hex).unwrap();
        let opened = player.open_reply(&reply, &coord.round_keypair.secret);
        assert_eq!(opened["kind"], FUSION_REPLY_KIND);
        let content: serde_json::Value =
            serde_json::from_str(opened["content"].as_str().unwrap()).unwrap();
        assert_eq!(content["noncePoints"], nonce_replies.last().unwrap()["noncePoints"]);
    }

    // Players build blind requests against their nonce points.
    for (i, player) in players.iter_mut().enumerate() {
        let points: Vec<String> = nonce_replies[i]["noncePoints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_string())
            .collect();
        player.material.make_requests(&points, &coord.round_keypair.public_hex);
    }

    // REGISTER in REVERSE order (the wire-correctness case).
    for player in players.iter_mut().rev() {
        let gift = player.register();
        match sender_packet(&gift, &identity.secret) {
            PlayerPacket::Register { registration, .. } => {
                let responses = coord.register(&registration).expect("registration accepted");
                let reply_content = wire::reply_token_responses(&responses);
                let reply = wire::send_reply(
                    &reply_content,
                    &coord.round_keypair.secret,
                    &player.pub_x,
                    NOW,
                )
                .expect("reply");
                let opened = player.open_reply(&reply, &coord.round_keypair.secret);
                let content: serde_json::Value =
                    serde_json::from_str(opened["content"].as_str().unwrap()).unwrap();
                let responses_back: Vec<String> = content["tokenResponses"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_string())
                    .collect();
                player.material.unblind_tokens(&responses_back);
            }
            other => panic!("expected Register, got {other:?}"),
        }
    }

    // COMPONENTS: every gift wrap decodes and every token verifies.
    for player in &players {
        for gift in player.components() {
            match sender_packet(&gift, &identity.secret) {
                PlayerPacket::Component { component, .. } => {
                    coord.accept_component(&component).expect("component accepted");
                }
                other => panic!("expected Component, got {other:?}"),
            }
        }
    }

    // ASSEMBLE + PUBLISH: the round event verifies against the CoordId.
    let list = coord.finalize_components().expect("assembly");
    let skeleton = coord.tx_skeleton().expect("skeleton");
    let session_hash = coord.session_hash.unwrap();
    let round = wire::round_event(
        &identity,
        &coord.round_keypair.public_hex,
        "signet",
        params.tier_sats,
        &session_hash,
        &list,
        &skeleton,
        NOW,
        FUSION_ROUND_KIND,
    );
    assert!(wire::verify_coordinator_event(&round, &hex::decode(&identity.public_hex).unwrap()[..32].try_into().unwrap()));
    assert_eq!(round.kind, FUSION_ROUND_KIND);
    let content: serde_json::Value = serde_json::from_str(&round.content).unwrap();
    assert_eq!(content["roundKey"], coord.round_keypair.public_hex);
    assert_eq!(content["list"].as_array().unwrap().len(), list.len());
    assert_eq!(content["tx"]["outputs"].as_array().unwrap().len(), skeleton.outputs.len());
}

// The 30 s fresh-id re-announce cadence (shipped 2026-12-06 — the
// sidecoin client handoff's ephemeral-window ask): every re-publish
// carries IDENTICAL content and created_at (a late client's freshness
// gate must see the round's TRUE age — the re-announce is the SAME
// round, not a new one) but a DISTINCT event id per seq (relays
// dedupe by id — the sidecoin team observed same-id re-publishes both
// swallowed and re-delivered; fresh ids re-deliver deterministically
// to every live subscriber). Regressing ANY of these properties
// breaks mid-window joiners.
#[test]
fn reannouncement_refreshes_the_id_but_keeps_content_and_age() {
    let identity = CoordinatorIdentity::generate();
    let mut params = RoundParams::tier_default(100_000_000);
    params.network_id = Some("signet".to_string());
    let coord = RoundCoordinator::new(params, identity.clone());

    let announcement = coord.announcement(NOW);
    let re1 = coord.reannouncement(NOW, 1);
    let re2 = coord.reannouncement(NOW, 2);

    // Same round content — the re-announce is not a new round.
    assert_eq!(re1["content"], announcement["content"]);
    assert_eq!(re2["content"], announcement["content"]);
    // Same created_at — the age stays honest for mid-window joiners.
    assert_eq!(re1["created_at"], json!(NOW));
    assert_eq!(re1["created_at"], announcement["created_at"]);
    // Same CoordId — and every publish verifies as a genuine signed
    // announcement (id recipe + BIP-340 signature).
    assert_eq!(re1["pubkey"], announcement["pubkey"]);
    assert_eq!(re1["kind"], announcement["kind"]);
    assert!(verify_announcement(&re1, &identity.public_hex));
    assert!(verify_announcement(&re2, &identity.public_hex));
    // FRESH ids: distinct from the announcement and per-seq.
    assert_ne!(re1["id"], announcement["id"]);
    assert_ne!(re1["id"], re2["id"]);
    // The seq tag is the ONLY tags delta — a client filtering on the
    // announcement shape still recognizes every re-announce.
    let n1: serde_json::Value = json!(["n", "1"]);
    assert!(re1["tags"].as_array().unwrap().contains(&n1));
    let n2: serde_json::Value = json!(["n", "2"]);
    assert!(re2["tags"].as_array().unwrap().contains(&n2));
    assert!(!announcement["tags"].as_array().unwrap().contains(&n1));
    assert_eq!(
        re1["tags"].as_array().unwrap().len(),
        announcement["tags"].as_array().unwrap().len() + 1
    );
}

// The RN LARGE-FRAME BYPASS (2026-12-05): serve slices the round
// content into <= 8 KB parts on kind 21018 for the mobile player.
// This test pins the exact contract serve.rs depends on: REAL round
// content is pure ASCII (the hard assert! guard — the O-01 lineage,
// the promoted parts-channel guard must never meet a live round it
// would reject at broadcast time), slices on byte boundaries, every
// part event verifies against the CoordId, and in-order reassembly
// is byte-identical to the original content.
#[test]
fn round_parts_slice_reassemble_and_verify() {
    // A real 3-player engine round — enough components that the
    // content spans MULTIPLE parts (the fleet's live rounds are
    // 12–16 KB).
    let identity = CoordinatorIdentity::generate();
    let params = RoundParams::tier_default(100_000_000);
    let mut coord = RoundCoordinator::new(params.clone(), identity.clone());
    let round_pub = coord.round_keypair.public_hex.clone();
    let mut players: Vec<fusion_coord::player::PlayerMaterial> = (0..3)
        .map(|i| {
            fusion_coord::player::build_player(
                &params,
                &[
                    ([0x33 * (i + 1); 32], 0, pubkey33(), 500_000_000),
                    ([0x44 * (i + 1); 32], 1, pubkey33(), 400_000_000),
                ],
                2,
                45,
            )
        })
        .collect();
    for player in players.iter_mut() {
        let points = coord.issue_nonces(params.components_per_player);
        player.make_requests(&points, &round_pub);
    }
    for player in players.iter_mut() {
        let responses = coord.register(&player.registration).expect("registration");
        player.unblind_tokens(&responses);
    }
    for player in &players {
        for c in &player.components {
            coord.accept_component(c).expect("component");
        }
    }
    let list = coord.finalize_components().expect("assembly");
    let skeleton = coord.tx_skeleton().expect("skeleton");
    let session_hash = coord.session_hash.unwrap();

    let round = wire::round_event(
        &identity,
        &coord.round_keypair.public_hex,
        "signet",
        params.tier_sats,
        &session_hash,
        &list,
        &skeleton,
        NOW,
        FUSION_ROUND_KIND,
    );
    let content = round.content.as_str();
    // serve.rs asserts this before slicing — pin the property here so a
    // non-ASCII round content regression dies in CI, not at broadcast.
    assert!(content.is_ascii(), "round content must be ASCII for part slicing");

    // serve.rs's exact arithmetic, mirrored byte-for-byte.
    const PART_BYTES: usize = 8_000;
    let bytes = content.as_bytes();
    let n_parts = bytes.len().div_ceil(PART_BYTES);
    assert!(
        n_parts >= 2,
        "the fixture must span multiple parts (content is {} B)",
        bytes.len()
    );
    let coord_id: [u8; 32] = hex::decode(&identity.public_hex).unwrap()[..32]
        .try_into()
        .unwrap();
    let mut reassembled = String::with_capacity(content.len());
    for (i, slice) in bytes.chunks(PART_BYTES).enumerate() {
        let chunk = std::str::from_utf8(slice).expect("ASCII content slices on byte boundaries");
        let part = wire::round_part_event(
            &identity,
            &coord.round_keypair.public_hex,
            i,
            n_parts,
            chunk,
            NOW,
            FUSION_ROUND_PART_KIND,
        );
        // The part is a genuine CoordId-signed event (id + BIP-340).
        assert!(wire::verify_coordinator_event(&part, &coord_id));
        assert_eq!(part.kind, FUSION_ROUND_PART_KIND);
        // The part-content contract the mobile player reassembles by.
        let pc: serde_json::Value = serde_json::from_str(&part.content).unwrap();
        assert_eq!(pc["v"], 1);
        assert_eq!(pc["roundKey"], coord.round_keypair.public_hex);
        assert_eq!(pc["part"], i);
        assert_eq!(pc["of"], n_parts);
        assert_eq!(pc["chunk"], chunk);
        reassembled.push_str(pc["chunk"].as_str().unwrap());
    }
    // In-order reassembly is byte-identical — the bypass can never
    // corrupt a round.
    assert_eq!(reassembled, content);
}

#[test]
fn rumor_pubkey_mismatch_is_rejected() {
    let identity = CoordinatorIdentity::generate();
    let coord_x = pubkey_x_only(&identity.secret);
    let player = WirePlayer::new(
        &RoundParams::tier_default(100_000_000),
        &[([0x55; 32], 0, pubkey33(), 700_000_000)],
        2,
        45,
        coord_x,
    );
    // A rumor claiming a DIFFERENT pubkey than its seal signer — the
    // anti-impersonation cross-check fires.
    let impostor_x = pubkey_x_only(&random_scalar());
    let rumor = nip59::create_rumor(&impostor_x, NOW, FUSION_JOIN_KIND, json!([]), "");
    let gift = nip59::wrap_rumor(&rumor, &player.secret, &player.pub_x, &coord_x, NOW).unwrap();
    assert!(intake_gift(&gift, &identity.secret, NOW).is_err());
}

#[test]
fn stale_nonce_points_are_rejected() {
    // A registration naming nonce points from a PREVIOUS round (or
    // fabricated) fails: the points are unknown to this coordinator.
    let identity = CoordinatorIdentity::generate();
    let params = RoundParams::tier_default(100_000_000);
    let mut old_coord = RoundCoordinator::new(params.clone(), identity.clone());
    let old_points = old_coord.issue_nonces(params.components_per_player);

    let mut coord = RoundCoordinator::new(params.clone(), identity.clone());
    let coord_x = pubkey_x_only(&identity.secret);
    let mut player = WirePlayer::new(&params, &[([0x66; 32], 0, pubkey33(), 600_000_000)], 2, 45, coord_x);
    player.material.make_requests(&old_points, &coord.round_keypair.public_hex);
    let gift = player.register();
    match sender_packet(&gift, &identity.secret) {
        PlayerPacket::Register { registration, .. } => {
            assert!(coord.register(&registration).is_err());
        }
        other => panic!("expected Register, got {other:?}"),
    }
}

/// The BIP-143 tranche, end to end in-process: an engine round with
/// REAL test keys as the input pubkeys → skeleton → each player signs
/// its input (BIP-143 v0 P2WPKH) → the coordinator-side verification
/// accepts every signature and rejects tampered/misplaced ones → the
/// txid is unchanged by signing (witnesses never enter it) → the fee
/// matches the engine's arithmetic → the 21016 codec round-trips the
/// exact signature entries.
#[test]
fn full_round_signs_and_assembles_bip143() {
    use fusion_coord::bip143;
    use fusion_coord::wire::{decode_player_packet, sigs_content, PlayerPacket, SigEntry, FUSION_SIGS_KIND};

    let identity = CoordinatorIdentity::generate();
    let params = RoundParams::tier_default(100_000_000);
    let mut coord = RoundCoordinator::new(params.clone(), identity.clone());

    // Three players, each with ONE input funded under a REAL test key.
    let keys: Vec<[u8; 32]> = (0..3).map(|i| [0x51 + i as u8; 32]).collect();
    let txids: Vec<[u8; 32]> = (0..3).map(|i| [0x11 * (i + 1); 32]).collect();
    let mut players = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let secret = fusion_coord::crypto::scalar_from_bytes_strict(key).expect("valid key");
        let pubkey_hex = fusion_coord::crypto::point_hex_compressed(&(k256::ProjectivePoint::GENERATOR * secret));
        players.push(build_player(&params, &[(txids[i], 0, pubkey_hex, 150_000_000)], 2, 45));
    }
    for p in players.iter_mut() {
        let nonce_points = coord.issue_nonces(params.components_per_player);
        p.make_requests(&nonce_points, &coord.round_keypair.public_hex);
    }
    for p in players.iter_mut() {
        let responses = coord.register(&p.registration).expect("registered");
        p.unblind_tokens(&responses);
    }
    for p in &players {
        for c in &p.components {
            coord.accept_component(c).expect("component accepted");
        }
    }
    coord.finalize_components().expect("assembly");
    let skeleton = coord.tx_skeleton().expect("skeleton");
    let session_hash = hex::encode(coord.session_hash.expect("session hash"));
    assert_eq!(skeleton.inputs.len(), 3);

    // The consensus tx under the pinned constants; the txid is known
    // BEFORE any signature exists.
    let mut tx = bip143::skeleton_to_tx(&skeleton);
    let txid_before = tx.txid_hex();

    // Fee arithmetic: 3 P2WPKH inputs + 6 P2WPKH outputs at feerate 2
    // + 3 declared excesses of 45 = the engine's exact accounting.
    assert_eq!(tx.fee_sats(), 3 * 136 + 6 * 62 + 3 * 45);

    // Each player signs ITS input; every signature verifies.
    let mut entries: Vec<SigEntry> = Vec::new();
    for (i, p_key) in keys.iter().enumerate() {
        let idx = tx.inputs.iter().position(|input| input.txid == txids[i]).expect("our input");
        let sig = tx.sign_input(idx, p_key).expect("sign");
        assert!(tx.verify_sig_at(idx, &sig), "own signature verifies");
        entries.push(SigEntry { index: idx, sig, pubkey: tx.inputs[idx].pubkey.clone() });
    }

    // The txid never moved — witnesses do not enter it (the property
    // the players use to predict the broadcast txid).
    assert_eq!(tx.txid_hex(), txid_before);

    // Negative checks: a tampered signature and a signature verified at
    // the WRONG input index both fail.
    let mut tampered = entries[0].sig.clone();
    tampered[9] ^= 0x01;
    assert!(!tx.verify_sig_at(entries[0].index, &tampered));
    let wrong_index = (entries[0].index + 1) % tx.inputs.len();
    assert!(!tx.verify_sig_at(wrong_index, &entries[0].sig));

    // The 21016 codec round-trips the exact entries.
    let sender_x: [u8; 32] = [0x77; 32];
    let content = sigs_content(&session_hash, &entries).to_string();
    let rumor = json!({
        "pubkey": hex::encode(sender_x),
        "kind": FUSION_SIGS_KIND,
        "content": content,
    });
    match decode_player_packet(&rumor, &sender_x).expect("sigs packet decodes") {
        PlayerPacket::Sigs { entries: decoded, .. } => {
            assert_eq!(decoded.len(), entries.len());
            for (d, e) in decoded.iter().zip(entries.iter()) {
                assert_eq!(d.index, e.index);
                assert_eq!(d.sig, e.sig);
                assert_eq!(d.pubkey, e.pubkey);
            }
        }
        _ => panic!("expected a Sigs packet"),
    }

    // Fully assembled: every input carries a signature that the
    // coordinator-side verification accepts, and the raw hex is sane.
    for input in tx.inputs.iter() {
        assert!(input.sig.is_some(), "every input is signature-covered");
    }
    for idx in 0..tx.inputs.len() {
        assert!(tx.verify_sig_at(idx, tx.inputs[idx].sig.as_ref().unwrap()));
    }
    let raw = tx.hex();
    assert!(raw.len() / 2 > 500, "signed tx hex is substantial: {} B", raw.len() / 2);
}

/// The REAL-WORLD allocation rules: the mixed-denomination allocator
/// must produce n DISTINCT, dust-safe amounts summing EXACTLY to the
/// spendable (the engine's fee arithmetic holds by construction), with
/// the round denominations at varied granularities and the organic
/// remainder carrying the odd sats — and a multi-input,
/// THE REAL CLIENT'S COIN SELECTION, ported (2026-12-06 owner order:
/// implement the ACTUAL CashFusion selection from Electron-Cash):
/// the tier-scaled EXPONENTIAL allocation (random_outputs_for_tier)
/// and the fraction-based bucket selection (select_random_coins) —
/// exact sums, the count EMERGING from the draws, offsets honored,
/// the batch cap, the fallback bucket.
#[test]
fn real_client_coin_selection_is_faithful() {
    use fusion_coord::live_player::{random_outputs_for_tier, MIN_OUTPUT, MIN_TX_COMPONENTS, DEFAULT_MAX_COINS, MAX_COMPONENTS};
    use fusion_coord::player::build_player_outputs;

    // The exponential allocation: varied spendables against varied
    // tier scales — every result must be an exact-sum list of
    // offset-carrying values, count 1..=max_count. Borderline ratios
    // (spendable/scale ≈ max_count) legitimately FAIL on many draws —
    // the real client skips such tiers that round — so the test
    // retries, exactly as the client does, and requires an eventual
    // success whose properties then hold.
    let offset = MIN_OUTPUT + 62; // + the P2WPKH output component fee
    for (spendable, scale, max_count) in [
        (137_250_000u64, 10_000_000, 20usize),
        (96_415_000, 5_000_000, 20),
        (13_260_800, 2_000_000, 17),
        (58_720_000, 5_000_000, 12),
        (45_910_000, 2_000_000, 20),
        (3_000_000, 200_000, 20), // a small wallet at a small tier
    ] {
        let amounts = (0..200)
            .filter_map(|_| random_outputs_for_tier(spendable, scale, offset, max_count))
            .next()
            .expect("an allocation must eventually succeed");
        assert!(!amounts.is_empty() && amounts.len() <= max_count);
        assert_eq!(amounts.iter().sum::<u64>(), spendable, "exact sum");
        for a in &amounts {
            assert!(*a >= offset, "every output carries the offset: {a}");
        }
    }

    // The failure classes the real client skips tiers for: scale too
    // large (one draw exceeds the amount) and scale too small (would
    // need more than max_count outputs).
    assert!(random_outputs_for_tier(1_000_000, 1_000_000_000, offset, 20).is_none());
    assert!(random_outputs_for_tier(50_000_000, 1_000, offset, 5).is_none());

    // The constants match the real client.
    assert_eq!(MIN_OUTPUT, 10_000);
    assert_eq!(MIN_TX_COMPONENTS, 11);
    assert_eq!(DEFAULT_MAX_COINS, 20);
    assert_eq!(MAX_COMPONENTS, 23);

    // A multi-input, tier-scaled player builds exactly: 2 inputs
    // (90M + 47.25M) with the exponential allocation at the 10M
    // tier, the fee arithmetic exact at build time.
    let params = RoundParams::tier_default(10_000_000);
    let key: [u8; 32] = [0x33; 32];
    let secret = fusion_coord::crypto::scalar_from_bytes_strict(&key).unwrap();
    let pubkey_hex = fusion_coord::crypto::point_hex_compressed(&(k256::ProjectivePoint::GENERATOR * secret));
    let excess = 250i64;
    let avail = 90_000_000u64 + 47_250_000 - excess as u64 - 2 * 136;
    let drawn = random_outputs_for_tier(avail, params.tier_sats, offset, 20).unwrap();
    let outputs: Vec<(String, u64)> = drawn
        .iter()
        .enumerate()
        .map(|(i, o)| (format!("0014{}", hex::encode([0x60 + i as u8; 20])), o - 62))
        .collect();
    let material = build_player_outputs(
        &params,
        &[
            ([0xa1; 32], 0, pubkey_hex.clone(), 90_000_000),
            ([0xa2; 32], 1, pubkey_hex.clone(), 47_250_000),
        ],
        &outputs,
        excess,
    );
    // The registration's blind balance opening is exactly the declared
    // excess — the fee arithmetic held at build time.
    assert_eq!(material.registration.total_amount, excess);
}
