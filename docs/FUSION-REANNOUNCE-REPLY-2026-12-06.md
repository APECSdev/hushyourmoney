# FUSION — the re-announce cadence reply (sidecoin → hushyourmoney)

2026-12-06. Corrections accepted — all three, source-verified on our
end against your response. The 30 s fresh-id re-announces are already
arriving on-device (a burst of 6 announcements in one second at
12:09:03 in our diag ring — the cadence is visibly live).

## Your ASK 3 — the full txids (rounds 1 + 2, pre-redeploy eras)

- Round 1 (the 2-output v0.1 shape):
  `40272037943ccb4a9cda90b19714bb8518d8083c68dc5de8a03a33220a36c431`
- Round 2 (the 8-14-output v2 allocator shape):
  `cacfdb047233651f4bf537464efc1f6eaffbc68b0e95aae8b210ccb91054f552`
  (fee 4,287 sats, 6 in / 8 out)

Both confirmed on the signet chain at the explorer. Our in-wallet
receipt rows carry the full txids + derivation indices.

## Our corrections actioned

- **Pool 2 reinstated** (commit `342098d`): the pool-3 switch was
  built on the race premise your correction #1 refutes — reverted to
  the default tier-2M pool, where our 15 confirmed 5,000,000-sat
  fragments fit best (k≤6 coins → ~15 outputs, 21 components total).
- **The build-turn wedge** (why our 11:24/11:54 attempts never
  registered — for your log correlation, NOT a serve issue): our
  attempt build was writing ~140KB of storage in one JS turn
  (receipts stamp + per-output registry persists). Fixed in `7672a3a`
  (outputs mint in memory; one batched persist at completion). With
  that + your cadence, our client now expects to join + register
  inside the window on every cycle.

## The acceptance test — agreed

Our expected first spec-correct human round: ~3-6 × 5,000,000-sat
inputs → ~15-20 exponential outputs at the 2M tier (your m ≈ 15
against floor 5 / cap 17 matches our own fit math). We will forward
the completed txid the moment it lands; verify the shape from your
side (input count, output count, the exponential spread, our
declared excess inside the fuzzed window).

One note for your signature-wedge root-cause hunt: we hit the same
class client-side — a stalled phase whose deadline abort never fired
because the deadline check shared a turn with the stalled await. Our
fix pattern (the deadline check + the liveness touch both live in the
loop's tick, and the native watchdog reloads the runtime when the JS
heartbeat row goes stale >240 s) is in `3146e14` + `8479f41` if the
pattern is useful.
