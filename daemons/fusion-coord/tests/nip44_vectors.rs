// daemons/fusion-coord/tests/nip44_vectors.rs
//
// The official NIP-44 v2 vector suite — the cross-language oracle for
// the seal/wrap transport layer. The fixture (tests/nip44.vectors.json,
// sha256 269ed0f69e4c192512cc779e78c555090cebc7c785b609e338a62afc3ce25040)
// is a synced copy of the official reference vectors
// (paulmillr/nip44 nip44.vectors.json), byte-identical to the daemon
// family's TypeScript fixture (daemons/shared/test/fixtures/
// nip44.vectors.json) — the same file drives both suites, so the Rust
// port and the TS implementation cannot drift.
//
// Mirrors daemons/shared/test/nip44.test.js's OFFICIAL-mode cases: all
// 35 conversation keys, the message-keys derivation, all 24 padding
// lengths, all 10 encrypt/decrypt round-trips + the 3 long-message
// cases, and the invalid decrypt inputs.

use fusion_coord::nip44::{
    calc_padded_len, conversation_key_hex, decrypt_with_conversation_key,
    encrypt_with_conversation_key, message_keys, pad, unpad, NIP44_VERSION,
};
use serde_json::Value;

fn vectors() -> Value {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/nip44.vectors.json"
    ))
    .expect("fixture present");
    serde_json::from_str(&raw).expect("fixture is valid JSON")
}

fn hex32(s: &str) -> [u8; 32] {
    hex::decode(s).expect("valid hex")[..32]
        .try_into()
        .unwrap()
}

#[test]
fn version_is_2() {
    assert_eq!(NIP44_VERSION, 2);
}

#[test]
fn conversation_keys_match_the_official_vectors() {
    let vv = vectors();
    let v = vv["v2"]["valid"]["get_conversation_key"].as_array().unwrap();
    assert_eq!(v.len(), 35);
    for case in v {
        let got = conversation_key_hex(
            case["sec1"].as_str().unwrap(),
            case["pub2"].as_str().unwrap(),
        )
        .expect("valid case");
        assert_eq!(hex::encode(got), case["conversation_key"].as_str().unwrap());
    }
}

#[test]
fn invalid_conversation_keys_are_rejected() {
    let vv = vectors();
    let v = vv["v2"]["invalid"]["get_conversation_key"].as_array().unwrap();
    assert_eq!(v.len(), 8);
    for case in v {
        assert!(
            conversation_key_hex(
                case["sec1"].as_str().unwrap(),
                case["pub2"].as_str().unwrap(),
            )
            .is_err(),
            "case must be rejected: {}",
            case.get("note").and_then(Value::as_str).unwrap_or("?")
        );
    }
}

#[test]
fn message_keys_match_the_official_vectors() {
    let vv = vectors();
    let v = &vv["v2"]["valid"]["get_message_keys"];
    let conv = hex32(v["conversation_key"].as_str().unwrap());
    for case in v["keys"].as_array().unwrap() {
        let nonce = hex32(case["nonce"].as_str().unwrap());
        let keys = message_keys(&conv, &nonce);
        assert_eq!(
            hex::encode(keys.chacha_key),
            case["chacha_key"].as_str().unwrap()
        );
        assert_eq!(
            hex::encode(keys.chacha_nonce),
            case["chacha_nonce"].as_str().unwrap()
        );
        assert_eq!(hex::encode(keys.hmac_key), case["hmac_key"].as_str().unwrap());
    }
}

#[test]
fn padded_lengths_match_the_official_vectors() {
    let vv = vectors();
    let v = vv["v2"]["valid"]["calc_padded_len"].as_array().unwrap();
    assert_eq!(v.len(), 24);
    for case in v {
        let len = case[0].as_u64().unwrap() as usize;
        let expected = case[1].as_u64().unwrap() as usize;
        assert_eq!(calc_padded_len(len), expected, "len {len}");
    }
}

#[test]
fn payloads_reproduce_and_round_trip() {
    let vv = vectors();
    let v = vv["v2"]["valid"]["encrypt_decrypt"].as_array().unwrap();
    assert_eq!(v.len(), 10);
    for case in v {
        let conv = hex32(case["conversation_key"].as_str().unwrap());
        let nonce = hex32(case["nonce"].as_str().unwrap());
        let plaintext = case["plaintext"].as_str().unwrap();
        let payload =
            encrypt_with_conversation_key(plaintext.as_bytes(), &conv, &nonce).expect("encrypts");
        assert_eq!(payload, case["payload"].as_str().unwrap());
        let back = decrypt_with_conversation_key(&payload, &conv).expect("decrypts");
        assert_eq!(back, plaintext.as_bytes());
    }
}

#[test]
fn long_messages_match_plaintext_and_payload_hashes() {
    let vv = vectors();
    let v = vv["v2"]["valid"]["encrypt_decrypt_long_msg"].as_array().unwrap();
    assert_eq!(v.len(), 3);
    for case in v {
        let conv = hex32(case["conversation_key"].as_str().unwrap());
        let nonce = hex32(case["nonce"].as_str().unwrap());
        let pattern = case["pattern"].as_str().unwrap();
        let repeat = case["repeat"].as_u64().unwrap() as usize;
        let plaintext = pattern.repeat(repeat);
        assert_eq!(
            hex::encode(fusion_coord::crypto::sha256(plaintext.as_bytes())),
            case["plaintext_sha256"].as_str().unwrap()
        );
        let payload =
            encrypt_with_conversation_key(plaintext.as_bytes(), &conv, &nonce).expect("encrypts");
        assert_eq!(
            hex::encode(fusion_coord::crypto::sha256(payload.as_bytes())),
            case["payload_sha256"].as_str().unwrap()
        );
        let back = decrypt_with_conversation_key(&payload, &conv).expect("decrypts");
        assert_eq!(back, plaintext.as_bytes());
    }
}

#[test]
fn invalid_plaintext_lengths_are_rejected() {
    let vv = vectors();
    let case = &vv["v2"]["valid"]["encrypt_decrypt"][0];
    let conv = hex32(case["conversation_key"].as_str().unwrap());
    let nonce = hex32(case["nonce"].as_str().unwrap());
    assert!(encrypt_with_conversation_key(b"", &conv, &nonce).is_err());
    let long = vec![b'a'; 65_536];
    assert!(encrypt_with_conversation_key(&long, &conv, &nonce).is_err());
    assert!(pad(&long).is_err());
    assert!(calc_padded_len(65_536) == 65_536);
}

#[test]
fn invalid_payloads_are_rejected() {
    let vv = vectors();
    let v = vv["v2"]["invalid"]["decrypt"].as_array().unwrap();
    assert_eq!(v.len(), 12);
    for case in v {
        let conv = hex32(case["conversation_key"].as_str().unwrap());
        let payload = case["payload"].as_str().unwrap();
        assert!(
            decrypt_with_conversation_key(payload, &conv).is_err(),
            "payload must be rejected: {}",
            case.get("note").and_then(Value::as_str).unwrap_or("?")
        );
    }
}

#[test]
fn keypair_round_trip_with_x_only_public_key() {
    use fusion_coord::nip44::{decrypt, encrypt};
    use fusion_coord::crypto::pubkey_x_only;
    let alice = fusion_coord::crypto::random_scalar();
    let bob = fusion_coord::crypto::random_scalar();
    let bob_x = pubkey_x_only(&bob);
    let alice_x = pubkey_x_only(&alice);
    let payload = encrypt(b"hello eCashFusion", &alice, &bob_x).expect("encrypts");
    let back = decrypt(&payload, &bob, &alice_x).expect("decrypts");
    assert_eq!(back, b"hello eCashFusion");
}

#[test]
fn tampered_payload_is_rejected() {
    use base64::Engine;
    use fusion_coord::nip44::{decrypt, encrypt};
    use fusion_coord::crypto::pubkey_x_only;
    let alice = fusion_coord::crypto::random_scalar();
    let bob = fusion_coord::crypto::random_scalar();
    let payload = encrypt(b"tamper me", &alice, &pubkey_x_only(&bob)).expect("encrypts");
    // Flip the MAC tail's low bits.
    let mut raw = base64::engine::general_purpose::STANDARD
        .decode(&payload)
        .unwrap();
    let n = raw.len();
    raw[n - 1] ^= 0x01;
    let tampered = base64::engine::general_purpose::STANDARD.encode(&raw);
    assert!(decrypt(&tampered, &bob, &pubkey_x_only(&alice)).is_err());
    // The padding schedule is enforced exactly on decrypt too.
    let padded = pad(b"probe").unwrap();
    let mut short = padded.clone();
    short.truncate(short.len() - 1);
    assert!(unpad(&short).is_err());
}
