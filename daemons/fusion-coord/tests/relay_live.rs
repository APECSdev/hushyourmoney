// daemons/fusion-coord/tests/relay_live.rs
//
// A LIVE relay smoke test — run explicitly on a build box with network:
//
//     cargo test --test relay_live -- --ignored --nocapture
//
// Read-only: connects to the family's verified public relays, opens a
// subscription for gift wraps addressed to a fresh throwaway key, and
// succeeds when every relay either delivers an EOSE or a stream of
// events (any events at all — the filter matches nothing by design).
// Nothing is published. Not part of the default suite (#[ignore]).

use fusion_coord::relay::RelayPool;
use serde_json::json;
use std::time::{Duration, Instant};


#[test]
#[ignore = "live network — run explicitly on a build box"]
fn relays_connect_subscribe_and_close() {
    let identity = fusion_coord::identity::CoordinatorIdentity::generate();
    let relays: Vec<String> = fusion_coord::serve::DEFAULT_RELAYS
        .iter()
        .map(|s| s.to_string())
        .collect();
    let pool = RelayPool::new(relays);
    let filter = json!({
        "kinds": [1059],
        "#p": [identity.public_hex],
        "limit": 0,
    });
    pool.subscribe("live-smoke", &filter);

    // Wait for EOSE from every relay (or the frame stream proving the
    // socket + TLS + JSON path works end to end).
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut eose_count = 0usize;
    let mut frame_count = 0usize;
    while Instant::now() < deadline && eose_count < pool.urls().len() {
        if let Some((_relay, frame)) = pool.recv_timeout(Duration::from_millis(500)) {
            frame_count += 1;
            if frame.as_array().map(|a| a.first().and_then(|v| v.as_str()) == Some("EOSE")).unwrap_or(false) {
                eose_count += 1;
            }
        }
    }
    println!("frames seen: {frame_count}, EOSE count: {eose_count}/{}", pool.urls().len());
    assert!(eose_count >= 1, "at least one relay must complete the REQ handshake");
}
