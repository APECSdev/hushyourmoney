// daemons/fusion-coord/src/event.rs
//
// The generic NIP-01 event machinery — serialization, ids, BIP-340
// signing and verification — shared by the announcement path
// (identity.rs, the pinned coordinator key) and the NIP-59 seal/wrap
// transport (nip59.rs).
//
// One canonical recipe, byte-compatible with the daemon family's
// TypeScript (daemons/shared/src/nostr/event.js) and with the sidecoin
// wallets' relay verifier (packages/shared/src/shuffle/relay.ts):
//
//   id  = SHA-256(compact JSON [0, pubkey, created_at, kind, tags, content])
//   sig = BIP-340 Schnorr over the id bytes (aux = 0^32)
//
// identity.rs's event-id helper delegates here so the recipe exists in
// exactly one place on the Rust side (it already existed in exactly one
// place on the TS side).

use crate::schnorr;
use k256::Scalar;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// A signed NIP-01 event. Field declaration order fixes the
/// serialization order for event→JSON conversions inside seal/wrap
/// content (receivers parse — never byte-compare — so TS-side object
/// ordering differences are interop-safe).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NostrEvent {
    pub id: String,
    pub pubkey: String,
    pub created_at: u64,
    pub kind: u64,
    /// The tags array, kept as raw JSON (arrays of arrays).
    #[serde(default)]
    pub tags: serde_json::Value,
    pub content: String,
    pub sig: String,
}

impl NostrEvent {
    pub fn parse(v: &serde_json::Value) -> Option<Self> {
        serde_json::from_value(v.clone()).ok()
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).expect("event serializes")
    }
}

/// NIP-01 canonical event id: SHA-256 over the compact JSON
/// [0, pubkey, created_at, kind, tags, content].
pub fn event_id(
    pubkey_hex: &str,
    created_at: u64,
    kind: u64,
    tags: &serde_json::Value,
    content: &str,
) -> String {
    let serial = json!([0, pubkey_hex, created_at, kind, tags, content]).to_string();
    hex::encode(crate::crypto::sha256(serial.as_bytes()))
}

/// Sign an event body under a secret scalar. The pubkey must be the
/// x-only public key of the secret (the caller supplies it — sealing
/// code already holds both).
pub fn sign_event(
    pubkey_hex: &str,
    created_at: u64,
    kind: u64,
    tags: &serde_json::Value,
    content: &str,
    secret: &Scalar,
) -> NostrEvent {
    let id = event_id(pubkey_hex, created_at, kind, tags, content);
    let sig = schnorr::sign(secret, &[0u8; 32], &hex::decode(&id).unwrap())
        .expect("signer secret is a valid scalar");
    NostrEvent {
        id,
        pubkey: pubkey_hex.to_string(),
        created_at,
        kind,
        tags: tags.clone(),
        content: content.to_string(),
        sig: hex::encode(sig),
    }
}

/// Verify a signed NIP-01 event: the stated id must equal the
/// canonical serialization hash, and the BIP-340 signature over the id
/// bytes must verify against the x-only event pubkey. False on any
/// malformed input (the TS verifier's try/catch → false).
pub fn verify_event(event: &NostrEvent) -> bool {
    let id = event_id(&event.pubkey, event.created_at, event.kind, &event.tags, &event.content);
    if id != event.id {
        return false;
    }
    let pubkey: [u8; 32] = match hex::decode(&event.pubkey) {
        Ok(b) if b.len() == 32 => b.try_into().unwrap(),
        _ => return false,
    };
    let msg: [u8; 32] = match hex::decode(&event.id) {
        Ok(b) if b.len() == 32 => b.try_into().unwrap(),
        _ => return false,
    };
    let sig: [u8; 64] = match hex::decode(&event.sig) {
        Ok(b) if b.len() == 64 => b.try_into().unwrap(),
        _ => return false,
    };
    schnorr::verify(&pubkey, &msg, &sig)
}
