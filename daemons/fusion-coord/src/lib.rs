// daemons/fusion-coord/src/lib.rs
//
// The eCash Fusion COORDINATOR DAEMON — the anyone-can-run, CoordId-trust-list
// round orchestrator: a Rust daemon over the Nostr dumb pipe (no
// central worker, no Tor dependency), dockerized — it runs on any
// docker host.
//
// v0.1 scope: the cryptographic core (Pedersen + blind Schnorr +
// BIP-340 CoordId identity), the full round phase machine with the
// deterministic blame machinery, and the synthetic-players demo. The
// wire tranche added the Nostr transport: the relay pool, the official
// NIP-44 v2 + NIP-59 seal/wrap layers, the join/register/component
// intake, sealed replies, and serve mode. BIP-143 signature
// verification of assembled transactions is the next tranche.
//
// CROSS-LANGUAGE PARITY: the wallets verify everything this daemon
// produces with the TypeScript library (@sidecoin/shared/fusion). Two
// implementations of the crypto rules exist by design (Rust daemon +
// TS wallets); the committed golden vectors (canonical: the
// APECSdev/ecash-fusion EIP repo conformance/vectors.json; synced
// copies in both implementations) — generated from the production
// TS module functions — are the neutral oracle both suites consume.
// No crypto rule may change on either side without regenerating the
// vectors and landing BOTH suites in the same change.

pub mod bip143;
pub mod crypto;
pub mod event;
pub mod identity;
pub mod live_player;
pub mod nip44;
pub mod nip59;
pub mod player;
pub mod proof;
pub mod relay;
pub mod round;
pub mod schnorr;
pub mod serve;
pub mod watchdog;
pub mod wire;
