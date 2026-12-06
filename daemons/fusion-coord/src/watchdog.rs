// WATCHDOG — the serve-loop liveness guard.
//
// The wedge class (the recorded 2026-12-05 pool-1 incident): a
// stalled await inside the recv path means the deadline check sharing
// its turn NEVER runs — the round sat assembled 49/54 with 46/49
// inputs covered, the 600 s signature deadline never fired, the
// container stayed "Up", and the pool went dark until a MANUAL
// restart. A stuck-but-alive process does not trigger any restart
// policy; only an EXIT does.
//
// The pattern (accepted from the sidecoin client handoff — their
// 240 s precedent): a heartbeat timestamp in an AtomicU64 ticked on
// every serve-loop turn — event and timeout tick alike, because any
// COMPLETED iteration is progress — plus a dedicated thread that
// exits the process when the heartbeat goes stale. The container's
// --restart policy turns the exit into the proven fail-closed
// recovery, bounding ANY stall — including ones not yet enumerated
// (a hung relay read, a stuck mutex in the pool, an unawaited
// publish) — at one watchdog interval instead of operator-noticed
// pool death.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Staleness threshold — the sidecoin client precedent (240 s). The
/// healthy serve loop completes a turn at least every 500 ms (both
/// event loops poll on bounded 500 ms recv timeouts), and the longest
/// legitimately un-ticked span is the broadcast HTTP call (30 s
/// timeout, bip143::broadcast) — an 8x margin. A stall past this is a
/// wedge by definition.
pub const THRESHOLD_SECS: u64 = 240;

/// Watchdog check cadence — the staleness detection latency beyond
/// the threshold.
const CHECK_INTERVAL_SECS: u64 = 10;

/// The exit code on a detected stall (sysexits EX_SOFTWARE): the
/// container restart policy recovers from any non-zero exit.
const EXIT_CODE: i32 = 70;

static HEARTBEAT: AtomicU64 = AtomicU64::new(0);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Record serve-loop progress — call at the top of every event-loop
/// turn (event or timeout tick alike).
pub fn tick() {
    HEARTBEAT.store(now(), Ordering::Relaxed);
}

/// The staleness decision, factored out for tests: stale only when
/// the heartbeat lags STRICTLY past the threshold, and never when the
/// clock reads behind it (the clock-behind guard).
pub fn is_stale(last: u64, now: u64) -> bool {
    now > last && now - last > THRESHOLD_SECS
}

/// Arm the watchdog: a dedicated thread that exits the process when
/// the heartbeat goes stale. Fail-closed — the exit is the recovery.
pub fn spawn() {
    tick();
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(CHECK_INTERVAL_SECS));
        let last = HEARTBEAT.load(Ordering::Relaxed);
        let n = now();
        if is_stale(last, n) {
            eprintln!(
                "WATCHDOG: serve loop stalled {} s (heartbeat {} -> {}) — exiting for a container restart",
                n - last,
                last,
                n
            );
            std::process::exit(EXIT_CODE);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staleness_needs_the_threshold_strictly()
    {
        assert!(!is_stale(1_000, 1_000 + THRESHOLD_SECS)); // at the boundary: not stale
        assert!(is_stale(1_000, 1_000 + THRESHOLD_SECS + 1)); // one second past: stale
        assert!(!is_stale(1_000, 1_000 + 100)); // an ordinary gap: not stale
    }

    #[test]
    fn clock_behind_never_fires() {
        assert!(!is_stale(1_000, 900)); // clock behind the heartbeat
        assert!(!is_stale(1_000, 0)); // clock at the epoch
    }

    #[test]
    fn tick_advances_the_heartbeat() {
        let before = HEARTBEAT.load(Ordering::Relaxed);
        tick();
        let after = HEARTBEAT.load(Ordering::Relaxed);
        assert!(after >= before);
    }

    #[test]
    fn threshold_exceeds_the_longest_legitimate_span() {
        // THE INVARIANT the threshold exists under: the longest
        // legitimately un-ticked span in the healthy serve path is the
        // broadcast HTTP call — bounded at 30 s (bip143::broadcast's
        // .timeout(30 s); the chain poll is 20 s). The threshold must
        // stay strictly above it or a slow-but-legitimate broadcast
        // alone would exit the process. Anyone lowering the threshold
        // below the network-call bounds breaks this test BEFORE it
        // false-positives a live pool.
        assert!(THRESHOLD_SECS > 30, "the threshold must exceed the 30 s broadcast HTTP timeout");
        assert!(CHECK_INTERVAL_SECS < THRESHOLD_SECS, "the check cadence must be under the threshold");
    }
}
