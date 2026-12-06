// daemons/fusion-coord/tests/identity_tests.rs
//
// The CoordId derivation suite. The long-term identity is THE trust
// anchor: every wallet pins the CoordId in its trust list and verifies
// every announcement/round/tx event against it, and the on-pool
// containers derive their identities from fixed secret files at boot.
// A derivation regression would fork every deployment (the pinned
// CoordIds would stop matching the secret files) — so the derivation
// is pinned here against frozen fixture values, and the rejection
// contract (zero scalar, non-hex, empty) is pinned with it.

use fusion_coord::identity::CoordinatorIdentity;

/// A fixed fixture secret (obviously not a real key — 0x33 repeated).
const SECRET_A: &str = "3333333333333333333333333333333333333333333333333333333333333333";
/// A second fixed fixture secret (0x77 repeated) — for distinctness.
const SECRET_B: &str = "7777777777777777777777777777777777777777777777777777777777777777";

/// The CoordId `SECRET_A` derives to — frozen (2026-12-06 derivation;
/// BIP-340 normalized secret -> x-only public key).
const COORDID_A: &str = "3c72addb4fdf09af94f0c94d7fe92a386a7e70cf8a1d85916386bb2535c7b1b1";
/// The CoordId `SECRET_B` derives to — frozen.
const COORDID_B: &str = "7962d45b38e8bcf82fa8efa8432a01f20c9a53e24c7d3f11df197cb8e70926da";

#[test]
fn from_secret_hex_derives_deterministically() {
    // Determinism: the same secret always derives the same CoordId —
    // this is what makes the secret files portable across rebuilds
    // and redeployments (identities survive image rollovers).
    let a1 = CoordinatorIdentity::from_secret_hex(SECRET_A).unwrap();
    let a2 = CoordinatorIdentity::from_secret_hex(SECRET_A).unwrap();
    assert_eq!(a1.public_hex, a2.public_hex);

    // Shape: the CoordId is a 32-byte x-only key, 64 hex chars.
    assert_eq!(a1.public_hex.len(), 64);

    // The frozen derivation oracle — ANY change to the BIP-340
    // normalization or x-only derivation breaks every pinned identity
    // and must fail loudly here, not at container boot.
    assert_eq!(a1.public_hex, COORDID_A);
    let b = CoordinatorIdentity::from_secret_hex(SECRET_B).unwrap();
    assert_eq!(b.public_hex, COORDID_B);

    // Distinct secrets derive distinct CoordIds.
    assert_ne!(a1.public_hex, b.public_hex);
}

#[test]
fn invalid_secrets_are_rejected() {
    // The zero scalar is not a valid BIP-340 secret.
    assert!(CoordinatorIdentity::from_secret_hex(&"00".repeat(32)).is_none());
    // Non-hex input fails to parse.
    assert!(CoordinatorIdentity::from_secret_hex(&"zz".repeat(32)).is_none());
    // Empty input is not a secret.
    assert!(CoordinatorIdentity::from_secret_hex("").is_none());
}
