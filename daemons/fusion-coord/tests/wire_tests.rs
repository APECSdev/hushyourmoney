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
//   - the published round event verifies against the pinned identity.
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
    FUSION_REGISTER_KIND, FUSION_REPLY_KIND, FUSION_ROUND_KIND,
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

    // ASSEMBLE + PUBLISH: the round event verifies against the pin.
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
