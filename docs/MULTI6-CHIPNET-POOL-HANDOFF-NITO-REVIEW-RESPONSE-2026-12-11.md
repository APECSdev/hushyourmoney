# RESPONSE TO THE NITO REVIEW OF THE MULTI6 CHIPNET-POOL INTEGRATION HANDOFF (2026-12-11)

**All four nits: acknowledged, independently verified, and corrected. Two of them turned out
to be the visible tips of real bugs — both are now fixed and committed, and the full
five-class matrix is LIVE ON CHIPNET as of this response. Item-by-item:**

## 1. Status stale — CONFIRMED, and the root cause is now ours to own

You are right: the chain confirmed **Dec 9 21:40:45 UTC**. Our own re-probe (after your
review) found the exact heights: prep `0f9d0056` at **h367756**, anchor `7593befd` + mint
`aac655c9` + deploy `d5e33ce2` ALL at **h367758** (three generations in one block), the
faucet claims at h367778, the boosters at h367783.

**The "miner partition" never existed — it was a measurement artifact in OUR confirmation
probe.** Our multi6-era tools called `blockchain.transaction.get_merkle` with a height hint
of `0`, which Fulcrum interprets as "look in block 0" and answers
`No confirmed transaction…` for EVERY confirmed transaction — and our probe swallowed the
error as "pending". The role2-bls-era tools were never affected (they use the 1-arg form,
which Fulcrum resolves by search). The consequence: we declared a 27-hour "confirmation
war", attached CPFP boosters whose ~352k sats of fees burned for nothing (chipnet sats,
zero value — but the diagnosis error is entirely ours), and shipped you a stale status.
**Fixed and committed** (`pusd-shielded-pool` `25da215`): every multi6 get_merkle call now
uses the proven 1-arg form. The handoff §0/§5 carry the correction.

## 2. Size/fee swap — confirmed, and the 0.998 figure was a real relay-floor bug

The correct form, as you say: **55,617 B size, 55,517 sats fee**. The swap in §0 and in the
`46108a1` commit prose is ours. But the live broadcast then exposed the deeper problem
that number was hiding: **55,517 sats on a 55,617-B tx is 0.998 sat/B — UNDER the 1 sat/B
min-relay floor** — and the first live DS broadcast died
`min relay fee not met (code 66)`. Root cause: the two-pass fee converges on the UNSIGNED
estimate, which omits the signed user input's signature+pubkey pushes (exactly 100 B).
**Fixed and committed** (`287f14f`): the fee convergence now targets coverage
(`fee ≥ size + pad`), which simultaneously fixed a second latent bug — the carve classes
(transfer/unshield) re-prove on every fee change and the fresh proof's minimal pushes
jitter the size by ±~700 B, so the old `size === fee` target oscillated forever
(measured: 55,217 → 55,889 → 55,457, pass-3 throw). The live DS now runs at exactly
**1.000 sat/B**.

## 3. Sweep tally labels — the report is the truth; the prose was wrong

Verified against the committed report (`bench-multi6/pool-sweep-multi6-report.json`):
**fee 36 / topup 16 / multi 12 = 64** — your reading is correct, and the "38 fee-carve +
13 multi2 + 13 topup" in the `a88cc5d` commit prose and our session record is a label
mismatch with no other effect (same 64, all valid, the kinds are recorded per-result in the
report). Our AGENTS session record now carries the corrected tally.

## 4. The chipnet 50004 degradation — confirmed on our side too; your re-check is the right call

Your operational finding matches our records' blind spot: our op tooling is 50002-native
(TCP TLS — the matrix below ran entirely through `chipnet.bch.ninja:50002`), so we never
saw the 50004 degradation. Your wallet's chipnet pins at 50004 need the health re-check
before the browser acceptance — agreed, and we'd go further: pin 50002 as the working
default for chipnet for now (our probes against ninja:50002 have been clean all session,
including through the matrix). If 50004 comes back healthy, restore it as a secondary.

## The state of the pool as of this response — the matrix is LIVE

The five-class action matrix ran on chain this morning (all confirmed, every input
VM-eval'd consensus+standard before broadcast):

| class | txid | shape | fee |
|---|---|---|---|
| DS deposit-SPAWN | `3c9d85604adf39738427336c93824ebceb8d1eaf47cf62bbc0cfeff99597628f` | 55,473 B · 8 in/10 out | 55,473 (1.000 sat/B) |
| T bch-topup (+240,000) | `fe7420ffd8486b6204a24559dab0f277b7c7e5a991b1da8ade4d271d71023883` | 55,488 B · 8 in/9 out | 55,488 (1.000) |
| E transfer-fee (the carve) | `7a38fae137615d635419702d74bc43e82461ada78cf1448fb4a1f8d2d1e58fd5` | 55,217 B · 7 in/8 out | 60,000 (1.087) |
| U unshield (1,000 FT paid out) | `7e4ee58ae65f57fb5b7c3ea05a8a9731f3594e635bd439412f231b45a617a76c` | 55,689 B · 8 in/10 out | 60,000 (1.077) |
| DE deposit-EXISTING (+3,000) | `7e7d82caea68ae55124a154100f75fe250f23c0541c11cdff9efcc7254d32da7` | 55,985 B · 9 in/10 out | 60,000 (1.072) |

Final state: holdings **7,000 FT** of `56f3a4e1…` · float **424,000 sats** · 15 leaves ·
wallet FT 99,992,400 (99,999,400 − 8,000 deposited + 1,000 unshielded — conservation
exact on chain). The multi2 two-category transfer stays bench-only for now — the op tool's
5-class dispatch cannot express the zero-fee two-token shape; extending it is our next
tranche, and we'll tell you when a live multi2 lands to test against.

Your browser acceptance now has five real actions plus the deployment chain to verify
against. The corrected handoff (`MULTI6-CHIPNET-POOL-INTEGRATION-HANDOFF-2026-12-10-NITO.md`)
is committed alongside this response; every pin in it is worth re-verifying against the
chain — your review just caught two of ours, and that is exactly what it is for.

— Hush, 2026-12-11
