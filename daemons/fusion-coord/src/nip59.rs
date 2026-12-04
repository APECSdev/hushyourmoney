// daemons/fusion-coord/src/nip59.rs
//
// NIP-59 gift wrapping (seal + wrap) — the covert transport every
// player→coordinator and coordinator→player packet rides on.
//
// Byte-compatible with the daemon family's TypeScript implementation
// (daemons/shared/src/nostr/nip59.js):
//
//   rumor = the unsigned packet ({pubkey, created_at, kind, tags,
//          content}) — pubkey is the SENDER's x-only key
//   seal  = kind 13, NIP-44(rumor JSON), signed by the sender's key,
//          tags [], backdated up to 2 days
//   gift  = kind 1059, NIP-44(seal JSON), signed by a FRESH throwaway
//          key, tags [["p", recipient]], backdated up to 2 days
//
// The receiver accepts a two-day window plus clock skew (NIP-59 line
// 111). The NIP-44 layer is the official v2 mode (nip44.rs), pinned by
// the official vectors.

use crate::crypto::pubkey_x_only;
use crate::event::{sign_event, verify_event, NostrEvent};
use crate::nip44;
use k256::Scalar;
use serde_json::{json, Value};

pub const SEAL_KIND: u64 = 13;
pub const GIFT_WRAP_KIND: u64 = 1059;
pub const NIP59_MAX_BACKDATE_SECONDS: u64 = 172_800;
pub const NIP59_CLOCK_SKEW_SECONDS: u64 = 300;

/// A backdated timestamp: now − random(1..=172800) — the NIP-59
/// timestamp-hiding convention (the seal and the wrap are backdated
/// independently by the sender).
pub fn random_past_timestamp(now: u64) -> u64 {
    use rand_core::RngCore;
    let mut b = [0u8; 8];
    rand_core::OsRng.fill_bytes(&mut b);
    let backdate = (u64::from_be_bytes(b) % NIP59_MAX_BACKDATE_SECONDS) + 1;
    now.saturating_sub(backdate)
}

/// Build an unsigned rumor body (the packet's plaintext shape).
pub fn create_rumor(
    sender_pub_x: &[u8; 32],
    created_at: u64,
    kind: u64,
    tags: Value,
    content: &str,
) -> Value {
    json!({
        "pubkey": hex::encode(sender_pub_x),
        "created_at": created_at,
        "kind": kind,
        "tags": tags,
        "content": content,
    })
}

/// Seal a rumor: NIP-44-encrypt the rumor JSON to the recipient and
/// sign the seal with the sender's key.
pub fn seal_rumor(
    rumor: &Value,
    sender_secret: &Scalar,
    sender_pub_x: &[u8; 32],
    recipient_pub_x: &[u8; 32],
    now: u64,
) -> Result<NostrEvent, &'static str> {
    let plaintext = serde_json::to_string(rumor).map_err(|_| "nip59: rumor not serializable")?;
    let content =
        nip44::encrypt(plaintext.as_bytes(), sender_secret, recipient_pub_x)?;
    Ok(sign_event(
        &hex::encode(sender_pub_x),
        random_past_timestamp(now),
        SEAL_KIND,
        &json!([]),
        &content,
        sender_secret,
    ))
}

/// Gift-wrap a seal: NIP-44-encrypt the seal JSON to the recipient
/// under a fresh throwaway key, tag only the recipient.
pub fn gift_wrap(
    seal: &NostrEvent,
    recipient_pub_x: &[u8; 32],
    now: u64,
) -> Result<NostrEvent, &'static str> {
    let throwaway_secret = crate::crypto::random_scalar();
    let throwaway_pub = pubkey_x_only(&throwaway_secret);
    let plaintext =
        serde_json::to_string(&seal.to_json()).map_err(|_| "nip59: seal not serializable")?;
    let content = nip44::encrypt(plaintext.as_bytes(), &throwaway_secret, recipient_pub_x)?;
    Ok(sign_event(
        &hex::encode(throwaway_pub),
        random_past_timestamp(now),
        GIFT_WRAP_KIND,
        &json!([["p", hex::encode(recipient_pub_x)]]),
        &content,
        &throwaway_secret,
    ))
}

/// Wrap a rumor in one call (seal + gift wrap).
pub fn wrap_rumor(
    rumor: &Value,
    sender_secret: &Scalar,
    sender_pub_x: &[u8; 32],
    recipient_pub_x: &[u8; 32],
    now: u64,
) -> Result<NostrEvent, &'static str> {
    let seal = seal_rumor(rumor, sender_secret, sender_pub_x, recipient_pub_x, now)?;
    gift_wrap(&seal, recipient_pub_x, now)
}

/// The unwrapped packet: the rumor plus the verified seal's sender
/// key (the authentication surface the intake cross-checks the rumor's
/// stated pubkey against).
pub struct Unwrapped {
    pub rumor: Value,
    pub seal_pub_x: [u8; 32],
}

/// Unwrap a gift wrap into its rumor and seal sender. Checks, in
/// order: the gift is a kind-1059 event with a valid signature; the
/// p-tag names THIS recipient; the decrypted seal is a kind-13 event
/// with a valid signature from `expected_sender` (when pinned); both
/// timestamps sit inside the two-day window (no future beyond clock
/// skew); the seal's content decrypts under the seal sender's key.
pub fn unwrap_gift_full(
    gift: &NostrEvent,
    recipient_secret: &Scalar,
    expected_sender: Option<&[u8; 32]>,
    now: u64,
) -> Result<Unwrapped, &'static str> {
    if gift.kind != GIFT_WRAP_KIND {
        return Err("nip59: not a gift wrap");
    }
    if !verify_event(gift) {
        return Err("nip59: invalid gift-wrap signature");
    }
    let recipient_x = pubkey_x_only(recipient_secret);
    let p_tag = gift
        .tags
        .as_array()
        .and_then(|tags| {
            tags.iter().find(|t| t.as_array().map(|a| a.first().and_then(Value::as_str) == Some("p")).unwrap_or(false))
        })
        .and_then(|t| t.as_array())
        .and_then(|a| a.get(1))
        .and_then(Value::as_str);
    match p_tag {
        Some(p) if p == hex::encode(recipient_x) => {}
        _ => return Err("nip59: wrong recipient tag"),
    }
    let gift_pub: [u8; 32] = hex::decode(&gift.pubkey)
        .map_err(|_| "nip59: bad gift pubkey")?
        .try_into()
        .map_err(|_| "nip59: bad gift pubkey")?;
    let seal_raw = nip44::decrypt(&gift.content, recipient_secret, &gift_pub)?;
    let seal_value: Value =
        serde_json::from_slice(&seal_raw).map_err(|_| "nip59: seal is not valid JSON")?;
    let seal = NostrEvent::parse(&seal_value).ok_or("nip59: not a seal shape")?;
    if seal.kind != SEAL_KIND {
        return Err("nip59: not a seal");
    }
    if !verify_event(&seal) {
        return Err("nip59: invalid seal signature");
    }
    if let Some(expected) = expected_sender {
        if seal.pubkey != hex::encode(expected) {
            return Err("nip59: unexpected sender");
        }
    }
    let max_age = NIP59_MAX_BACKDATE_SECONDS + NIP59_CLOCK_SKEW_SECONDS;
    for event in [&gift.clone(), &seal] {
        if event.created_at > now + NIP59_CLOCK_SKEW_SECONDS {
            return Err("nip59: timestamp in the future");
        }
        if event.created_at < now.saturating_sub(max_age) {
            return Err("nip59: timestamp outside the two-day window");
        }
    }
    let seal_pub: [u8; 32] = hex::decode(&seal.pubkey)
        .map_err(|_| "nip59: bad seal pubkey")?
        .try_into()
        .map_err(|_| "nip59: bad seal pubkey")?;
    let rumor_raw = nip44::decrypt(&seal.content, recipient_secret, &seal_pub)?;
    let rumor: Value =
        serde_json::from_slice(&rumor_raw).map_err(|_| "nip59: rumor is not valid JSON")?;
    Ok(Unwrapped { rumor, seal_pub_x: seal_pub })
}

/// Unwrap a gift wrap into its rumor only.
pub fn unwrap_gift(
    gift: &NostrEvent,
    recipient_secret: &Scalar,
    expected_sender: Option<&[u8; 32]>,
    now: u64,
) -> Result<Value, &'static str> {
    Ok(unwrap_gift_full(gift, recipient_secret, expected_sender, now)?.rumor)
}
