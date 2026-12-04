// daemons/fusion-coord/src/nip44.rs
//
// NIP-44 v2 encryption (the OFFICIAL mode) — the Rust half of the
// seal/wrap transport primitives the fusion wire rides on.
//
// Byte-compatible with the daemon family's TypeScript implementation
// (daemons/shared/src/nostr/nip44.js, official mode), which itself
// passes the official reference vectors (paulmillr/nip44
// nip44.vectors.json). The same vector file is the cross-language
// oracle here: tests/nip44.vectors.json (synced copy; source of the
// sync: the shared module's test fixture) pins —
//   - all 35 conversation-key cases,
//   - the message-keys derivation (2 nonces),
//   - all 24 padding lengths,
//   - all 10 encrypt/decrypt round-trips + the 3 long-message cases,
//   - the invalid inputs (non-canonical scalars, bad payload shapes).
//
// Official v2 scheme (NIP-44):
//   conversation_key = HKDF-Extract(sha256, ikm = ECDH_x, salt = "nip44-v2")
//   message_keys     = HKDF-Expand(sha256, conversation_key, info = nonce, 76 B)
//                      → chacha_key[32] ‖ chacha_nonce[12] ‖ hmac_key[32]
//   padded           = u16be(len) ‖ plaintext ‖ zero pad to the NIP-44
//                      power-of-two/chunk padding schedule
//   ciphertext       = ChaCha20(chacha_key, chacha_nonce, counter 0, padded)
//   mac              = HMAC-SHA256(hmac_key, nonce ‖ ciphertext)
//   payload          = base64( [2] ‖ nonce(32) ‖ ciphertext ‖ mac(32) )
//
// The x-only→even-y lift for 32-byte peer keys follows the reference
// convention (a bare x is lifted with even y, exactly like a 0x02
// prefix) and reuses this crate's BIP-340 lift_x_even.

use crate::crypto::{lift_x_even, scalar_from_bytes_strict};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chacha20::cipher::{KeyIvInit, StreamCipher};
use chacha20::ChaCha20;
use hmac::{Hmac, Mac};
use k256::elliptic_curve::bigint::U256;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::{AffinePoint, ProjectivePoint, Scalar};
use sha2::Sha256;

pub const NIP44_VERSION: u8 = 2;
pub const NIP44_SALT: &[u8; 8] = b"nip44-v2";

const MIN_PLAINTEXT: usize = 1;
const MAX_PLAINTEXT: usize = 0xffff;

/// The minimum payload length: version(1) + nonce(32) + at least one
/// ciphertext block(2+32 padded ⇒ 32+ bytes) + mac(32).
const MIN_PAYLOAD_LEN: usize = 99;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, PartialEq, Eq)]
pub struct MessageKeys {
    pub chacha_key: [u8; 32],
    pub chacha_nonce: [u8; 12],
    pub hmac_key: [u8; 32],
}

// ---- ECDH → conversation key -------------------------------------------

/// The raw ECDH shared x-coordinate (32 bytes) for a secret scalar and
/// a 32-byte x-only peer key (even-y lift, the reference convention).
/// The secret must be a canonical scalar (< n) — non-canonical encodings
/// are rejected, matching the reference library.
pub fn shared_x(secret: &Scalar, peer_x: &[u8; 32]) -> Result<[u8; 32], &'static str> {
    let peer: AffinePoint = lift_x_even(U256::from_be_slice(peer_x))
        .ok_or("nip44: invalid public key")?;
    let shared = ProjectivePoint::from(peer) * *secret;
    let enc = shared.to_affine().to_encoded_point(false);
    let mut out = [0u8; 32];
    out.copy_from_slice(&enc.as_bytes()[1..33]);
    Ok(out)
}

/// HKDF-Extract(sha256, ikm = shared_x, salt = "nip44-v2") → the
/// 32-byte conversation key.
pub fn conversation_key(secret: &Scalar, peer_x: &[u8; 32]) -> Result<[u8; 32], &'static str> {
    let ikm = shared_x(secret, peer_x)?;
    let mut mac = HmacSha256::new_from_slice(NIP44_SALT).expect("hmac accepts any key length");
    mac.update(&ikm);
    Ok(mac.finalize().into_bytes().into())
}

/// Derive the 32-byte conversation key from hex inputs (secret hex,
/// peer x-only hex) — the vector-test entry point.
pub fn conversation_key_hex(secret_hex: &str, peer_hex: &str) -> Result<[u8; 32], &'static str> {
    let s_bytes = hex::decode(secret_hex).map_err(|_| "nip44: bad secret hex")?;
    let p_bytes = hex::decode(peer_hex).map_err(|_| "nip44: bad pubkey hex")?;
    if s_bytes.len() != 32 {
        return Err("nip44: private key must be 32 bytes");
    }
    if p_bytes.len() != 32 {
        return Err("nip44: public key must be 32 bytes");
    }
    let s: [u8; 32] = s_bytes.try_into().unwrap();
    let p: [u8; 32] = p_bytes.try_into().unwrap();
    let secret = scalar_from_bytes_strict(&s).ok_or("nip44: invalid private key")?;
    conversation_key(&secret, &p)
}

// ---- message keys (HKDF-Expand) ----------------------------------------

/// HKDF-Expand(sha256, prk = conversation_key, info = nonce, 76 bytes) →
/// the OKM slice layout chacha_key = OKM[0..32], chacha_nonce =
/// OKM[32..44], hmac_key = OKM[44..76] (note: 76 is NOT a multiple of
/// 32 — the hmac key spans T2's tail and T3's head).
pub fn message_keys(conversation_key: &[u8; 32], nonce: &[u8; 32]) -> MessageKeys {
    // T(1) = HMAC(PRK, info ‖ 0x01)
    let mut mac = HmacSha256::new_from_slice(conversation_key).expect("hmac accepts any key length");
    mac.update(nonce);
    mac.update(&[0x01]);
    let t1: [u8; 32] = mac.finalize().into_bytes().into();
    // T(2) = HMAC(PRK, T(1) ‖ info ‖ 0x02)
    let mut mac = HmacSha256::new_from_slice(conversation_key).expect("hmac accepts any key length");
    mac.update(&t1);
    mac.update(nonce);
    mac.update(&[0x02]);
    let t2: [u8; 32] = mac.finalize().into_bytes().into();
    // T(3) = HMAC(PRK, T(2) ‖ info ‖ 0x03) — only its first 12 bytes are used.
    let mut mac = HmacSha256::new_from_slice(conversation_key).expect("hmac accepts any key length");
    mac.update(&t2);
    mac.update(nonce);
    mac.update(&[0x03]);
    let t3 = mac.finalize().into_bytes();
    let mut chacha_key = [0u8; 32];
    chacha_key.copy_from_slice(&t1);
    let mut chacha_nonce = [0u8; 12];
    chacha_nonce.copy_from_slice(&t2[..12]);
    let mut hmac_key = [0u8; 32];
    hmac_key[..20].copy_from_slice(&t2[12..]);
    hmac_key[20..].copy_from_slice(&t3[..12]);
    MessageKeys { chacha_key, chacha_nonce, hmac_key }
}

// ---- padding ------------------------------------------------------------

/// The official padding schedule: pad to 32 for ≤32, else to the
/// chunked next-power-of-two schedule.
pub fn calc_padded_len(len: usize) -> usize {
    if len <= 32 {
        return 32;
    }
    // next power of two strictly above (len − 1)
    let next_power = 1usize << ((len - 1).ilog2() + 1);
    let chunk = if next_power <= 256 { 32 } else { next_power / 8 };
    chunk * ((len - 1) / chunk + 1)
}

fn u16be(v: usize) -> [u8; 2] {
    [(v >> 8) as u8, v as u8]
}

/// u16be(len) ‖ plaintext ‖ zero-pad to the schedule.
pub fn pad(plaintext: &[u8]) -> Result<Vec<u8>, &'static str> {
    let len = plaintext.len();
    if len < MIN_PLAINTEXT || len > MAX_PLAINTEXT {
        return Err("nip44: invalid plaintext length");
    }
    let mut out = vec![0u8; 2 + calc_padded_len(len)];
    out[0] = u16be(len)[0];
    out[1] = u16be(len)[1];
    out[2..2 + len].copy_from_slice(plaintext);
    Ok(out)
}

/// Inverse of pad, with the schedule verified exactly.
pub fn unpad(padded: &[u8]) -> Result<Vec<u8>, &'static str> {
    if padded.len() < 2 {
        return Err("nip44: invalid padding");
    }
    let len = ((padded[0] as usize) << 8) | padded[1] as usize;
    if len < MIN_PLAINTEXT || len > MAX_PLAINTEXT {
        return Err("nip44: invalid padding");
    }
    if padded.len() != 2 + calc_padded_len(len) {
        return Err("nip44: invalid padding");
    }
    Ok(padded[2..2 + len].to_vec())
}

// ---- encrypt / decrypt ---------------------------------------------------

/// Encrypt with an explicit conversation key + nonce (the deterministic
/// vector-test entry point).
pub fn encrypt_with_conversation_key(
    plaintext: &[u8],
    conversation_key: &[u8; 32],
    nonce: &[u8; 32],
) -> Result<String, &'static str> {
    let keys = message_keys(conversation_key, nonce);
    let padded = pad(plaintext)?;
    let mut ciphertext = padded;
    let mut cipher = ChaCha20::new(&keys.chacha_key.into(), &keys.chacha_nonce.into());
    cipher.apply_keystream(&mut ciphertext);
    let mut mac_input = Vec::with_capacity(32 + ciphertext.len());
    mac_input.extend_from_slice(nonce);
    mac_input.extend_from_slice(&ciphertext);
    let mut mac = HmacSha256::new_from_slice(&keys.hmac_key).expect("hmac accepts any key length");
    mac.update(&mac_input);
    let tag: [u8; 32] = mac.finalize().into_bytes().into();
    let mut payload = Vec::with_capacity(1 + 32 + ciphertext.len() + 32);
    payload.push(NIP44_VERSION);
    payload.extend_from_slice(nonce);
    payload.extend_from_slice(&ciphertext);
    payload.extend_from_slice(&tag);
    Ok(B64.encode(payload))
}

/// Decrypt with an explicit conversation key. Returns the plaintext bytes.
pub fn decrypt_with_conversation_key(
    payload: &str,
    conversation_key: &[u8; 32],
) -> Result<Vec<u8>, &'static str> {
    // Strict base64 (decode → re-encode equality, matching the reference).
    let raw = B64.decode(payload).map_err(|_| "nip44: invalid base64")?;
    if raw.len() < MIN_PAYLOAD_LEN {
        return Err("nip44: payload too short");
    }
    if raw[0] != NIP44_VERSION {
        return Err("nip44: unknown encryption version");
    }
    if B64.encode(&raw) != payload {
        return Err("nip44: invalid base64");
    }
    let nonce: [u8; 32] = raw[1..33].try_into().unwrap();
    let ciphertext = &raw[33..raw.len() - 32];
    let mac: [u8; 32] = raw[raw.len() - 32..].try_into().unwrap();
    let keys = message_keys(conversation_key, &nonce);
    let mut mac_input = Vec::with_capacity(32 + ciphertext.len());
    mac_input.extend_from_slice(&nonce);
    mac_input.extend_from_slice(ciphertext);
    let mut mac_ = HmacSha256::new_from_slice(&keys.hmac_key).expect("hmac accepts any key length");
    mac_.update(&mac_input);
    let expected: [u8; 32] = mac_.finalize().into_bytes().into();
    if !constant_time_eq(&expected, &mac) {
        return Err("nip44: invalid MAC");
    }
    let mut padded = ciphertext.to_vec();
    let mut cipher = ChaCha20::new(&keys.chacha_key.into(), &keys.chacha_nonce.into());
    cipher.apply_keystream(&mut padded);
    unpad(&padded)
}

fn constant_time_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

// ---- secret-key conveniences (the NIP-59 call sites) ---------------------

/// A fresh random 32-byte nonce.
pub fn random_nonce() -> [u8; 32] {
    use rand_core::RngCore;
    let mut n = [0u8; 32];
    rand_core::OsRng.fill_bytes(&mut n);
    n
}

/// Encrypt plaintext to a peer's x-only key under a secret scalar.
pub fn encrypt(
    plaintext: &[u8],
    secret: &Scalar,
    peer_x: &[u8; 32],
) -> Result<String, &'static str> {
    let conv = conversation_key(secret, peer_x)?;
    encrypt_with_conversation_key(plaintext, &conv, &random_nonce())
}

/// Decrypt a payload from a peer's x-only key under a secret scalar.
pub fn decrypt(payload: &str, secret: &Scalar, peer_x: &[u8; 32]) -> Result<Vec<u8>, &'static str> {
    let conv = conversation_key(secret, peer_x)?;
    decrypt_with_conversation_key(payload, &conv)
}
