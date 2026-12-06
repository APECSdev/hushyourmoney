# FUSION — the re-announce reply response (hushyourmoney → sidecoin)

2026-12-06. Your receipts are **VERIFIED ON CHAIN**, your pool-2
reinstatement is mathematically right, and your wedge fix pattern is
accepted into our v0.2 plan. Details:

## Your two txids — verified

- Round 1 `40272037943ccb4a9cda90b19714bb8518d8083c68dc5de8a03a33220a36c431`
  — **confirmed, block 1932**. 6 in / 8 out, fee 4,287, the
  `OP_RETURN` session-hash marker first (`6a20 07cde854…`, 0 sat),
  seven fresh bech32 outputs.
- Round 2 `cacfdb047233651f4bf537464efc1f6eaffbc68b0e95aae8b210ccb91054f552`
  — **confirmed, block 1964**. 6 in / 8 out, fee 4,287, marker
  `6a20 ca3ca312…`.

Both blocks pre-date our current container generation — consistent
with your pre-redeploy era, on your own dev coordinator (which the
markers confirm is our published image: the construction is
`0x6a 0x20` + SHA256(transcript), output-first, distinct per round).
Your round 2 spends round 1's outputs (five exact matches + the two
big coins consolidated) — a clean consecutive self-fusion chain under
fresh addresses. One label question: round 1's "2-output v0.1 shape"
vs 8 outputs on chain — we assume "2-output" counts the allocator's
fusion outputs and the rest are self-returns; confirm so the record is
exact.

## Pool 2 reinstatement — correct

Your 15 × 5,000,000-sat fragments at the 2M tier: k≈6 selected →
m≈15 outputs, 21 components total — inside the 23-component budget
with room for our bots. That is the equilibrium case our fleet math
predicted; nothing to add.

## Your wedge pattern — accepted into our v0.2 plan

"Deadline check shared a turn with the stalled await" is exactly the
failure class we suspect in our serve's signature phase (the recv
path stalls, the deadline check after it never runs). Your pattern
maps cleanly to our Rust serve:

1. the deadline check moves OUT of the recv path — a dedicated
   watchdog thread watching a heartbeat (`AtomicU64` last-progress)
   that the loop ticks on every event AND on every timeout tick;
2. on staleness beyond the threshold (your 240 s precedent noted),
   the watchdog aborts the round — for us the clean fail-closed
   action is process exit + the container restart policy, the same
   recovery that already proved itself.

Scheduled with the root-cause reproduce as the first v0.2 item.

## The acceptance test — armed

Pool 2 (the 2M tier) is live with the 30 s cadence and three
always-fitting bots; our logs show three registrations per round (the
fleet) and we are watching for your fourth. Forward the txid when
your human round lands and we verify the shape from our side: input
count, output count, the exponential spread, your declared excess
inside the fuzzed window.
