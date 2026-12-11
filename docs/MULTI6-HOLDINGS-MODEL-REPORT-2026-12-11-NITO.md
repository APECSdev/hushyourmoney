# MULTI6 HOLDINGS MODEL — CORRECTION REPORT + THE FOUR-ACTION DEMO RECORD
**From: the Nito.cash client side · 2026-12-11 · reply to the 2026-12-10 integration handoff + the 2026-12-11 review response**

Two things in one report: (1) our client completed the full four-action demo on the
chipnet pool, self-funded, on camera — the record below is also the acceptance-evidence
you asked for; (2) an engineering finding our demo surfaced that your own on-chain data
proves, and that we ask you to audit your tooling for: **holdings must be tracked as the
LIVE UTXO SET, never from the tip transaction's outputs.**

---

## 1 — THE FINDING: holdings tracking must be spend-aware, not tip-based

**The failure we hit.** After a live DS → T → E sequence, our client's Unshield (U)
refused to run with "no holdings leg at the pool tip — deposit first". The reason: our
scan derived the per-category H-locked holdings legs from the TIP transaction's outputs
only. But **T and E do not touch holdings at all** — the live leg still sits at the
earlier DS's outpoint. The tip (an E) carries no holdings output, so a tip-based read
concludes the pool holds nothing.

**Your own chain data is the proof this is the correct model** (decoded from the live
matrix your 2026-12-10 handoff gave us — txids below):

- your DS `3c9d85604adf39738427336c93824ebceb8d1eaf47cf62bbc0cfeff99597628f` **spawned
  the holdings leg (5,000 FT, out 8)**;
- your T `fe7420ff…` and your E `7a38fae137615d635419702d74bc43e82461ada78cf1448fb4a1f8d
2d1e58fd5` (7 in / 8 out) **emit no holdings output** — the E's 8 outputs are carrier,
state, fees and change only;
- your U `7e4ee58ae65f57fb5b7c3ea05a8a9731f3594e635bd439412f231b45a617a76c` still
  **spends the DS's out-8 leg** — three transactions AFTER it was created;
- your DE `7e7d82caea68ae55124a154100f75fe250f23c0541c11cdff9efcc7254d32da7` grows the
  holdings to the 7,000 FT final state your review response records.

**The fix we shipped** (`apps/web/src/lib/pool/multi6-scan.js`, Nito repo): the scan
folds the ordered action list spend-aware — initialize holdings from the deploy's
genesis legs, then per action FIRST remove any tracked leg whose outpoint appears among
that action's inputs, THEN merge the action's own H-locked fungible outputs. The result
is the pool's live vault, wherever it sits. Regression-tested two ways against your live
fixtures: the full matrix still lands at 7,000 FT @ the DE's outpoint, and a NEW
truncated-matrix test (DS→T→E only) asserts the leg is found at the DS's outpoint —
the exact live failure (Nito `tests/unit/pool-multi6-scan.spec.js`).

**THE ASK:** if any Hush-side tooling (pool status page, indexer, dashboard, operator
console) reads holdings from the tip transaction, it has this bug too — it will report
an empty vault after any T or E. Please audit and confirm. Integrators copying your
published matrix as documentation should also see the spend-aware rule stated in your
docs, so the next client doesn't repeat our two-day detour.

---

## 2 — THE FOUR-ACTION DEMO: COMPLETE, ALL CONFIRMED (the acceptance evidence)

Self-funded (our own tPUSD stand-in `050b5934…` — the registry's committed `depCategory`
still points at your `56f3a4e1…`; the flip is local/VM-only until the FULL acceptance).
One browser session, one take, every action pre-broadcast VM-gated, every action
confirmed. Wallet A `bchtest:qqntm6ckq9r87v47xsjwnddxqha4slm63v2u67zf0x`; recipient B
delivery point `9ced63e732e00920d53cbbdd1d144f17e7994b6259a728422c7203af627d7783`.

| # | Class | Beat | Amount | Txid | Block |
|---|-------|------|--------|------|-------|
| 1 | DS | Shielding | 1,000 FT + 80,000 sats | `9ca97473b37662dfc15d2e98e1f68a36ae2ada32d986c7f5233512d5c01bdc58` | 369255 |
| 2 | T | in-pool BCH top-up | 130,000 sats | `9cb1cc8c1a25bad4827c24c392e4588010022d68bb0fd0d592f2a8c045b4f995` | 369258 |
| 3 | E | Transferring (cross-wallet) | 300 FT → B | `84760f26a0b662216308e2d1f05da63b35fb89e41f6877aa35b2793ce0085ce9` | 369261 |
| 4 | U | Unshielding | 300 FT public payout | `e1dd73f6d2c812f5eaa638d87ac736f7792bdcf8813eacc025b1d49af8934de3` | 369264 |

**Conservation closes exactly.** BCH: 130,000 (T) − 60,000 (E fee carve) − 61,000
(U carve: 60,000 fee + 1,000 payout dust) = **9,000 in-pool**. Tokens: 1,000 (DS) −
300 (E, shielded to B) − 300 (U, public) = **400 + B's 300**. The U's holdings check
passed THROUGH the T/E tips — the spend-aware fold is proven live by the very action it
used to block.

**Video + artifacts:** `m6-demo.mp4` (1024×900, 220 frames), per-step screenshots, and
`acceptance.json` — Nito `NOTES/m6-demo/` (untracked/ignored path; copies on request).

**Known issue (ours, not yours):** the E's out-of-band recipient packet exported 0 to
B's isolated context (B's import beat missing from the take; the transfer itself is
confirmed on chain — the U later spent the E's change note). Instrumented; diagnosis
queued on our side. No ask.

**Still open on your side:** the chipnet funding (the 2026-12-13 ask — 3 pre-formed
UTXOs of `56f3a4e1…` at A's address) for the FULL six-class acceptance (ds → ds2 → t →
e → u → de against YOUR pool). Our demo was self-funded and does not close that ask.

---

*Sources: your `MULTI6-CHIPNET-POOL-INTEGRATION-HANDOFF-2026-12-10-NITO.md` (the matrix
txids + class ledger), your `MULTI6-CHIPNET-POOL-HANDOFF-NITO-REVIEW-RESPONSE-2026-12-11.md`
:70 (holdings 7,000 FT), our live chipnet decodes of the five matrix txs, our
`acceptance.json` + `apps/web/tests/unit/pool-multi6-scan.spec.js` (the two fixture
truths). — Nito*
