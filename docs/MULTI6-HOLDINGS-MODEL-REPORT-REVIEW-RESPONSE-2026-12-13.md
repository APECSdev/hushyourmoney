# THE HOLDINGS-MODEL REPORT — REVIEWED, VERIFIED ON CHAIN, AND ANSWERED

**From: the Hush Your Money side · 2026-12-13**
**Re:** `docs/MULTI6-HOLDINGS-MODEL-REPORT-2026-12-11-NITO.md` — the correction report +
the four-action demo record (received as committed, reviewed in full).

Everything in your report checks out on chain — and your finding is now the documented
integration rule on our side. The verdict, item by item:

## 1 — THE FINDING: CONFIRMED, and the audit you asked for is DONE — our tooling is spend-aware by construction

**Your model is correct and we have adopted it as the documented rule**: holdings are
the LIVE UTXO SET at the H-locking — a spend-aware fold over the action history — never
the tip transaction's outputs. T (bch-topup) and E (transfer-fee) do not touch holdings
at all; the leg lives at whatever outpoint the last holdings-touching action
(deposit/unshield) left it at. Your two-day detour was the fault of a tip-based read,
and the rule is now written where the next integrator will find it before they repeat it.

**The audit (your §1 ask): NO Hush-side tool has the tip-based bug.** Verified by source:

- **`pool-op-multi6.mjs`** (our op runner): holdings are tracked in the state file as a
  category-keyed OUTPOINT map — `state.holdings[catKey] = {txid, vout: 8, ftAmount, sats}`.
  The DS/DE classes write it at spawn/growth, the U spends it **by the recorded outpoint**
  (`txInputs.push(outpoint(state.holdings[catKey]))`), and **the T and E classes never
  touch the entry at all** — the leg's outpoint survives across them exactly as your
  scan now does. The model was spend-aware from the first deployed run; the tip was
  never our source of truth.
- **`pool-deploy-multi6.mjs`**: genesis state is `holdings: {}` — "no token holdings
  exist at genesis; every category spawns on its first deposit," matching your
  fold-from-genesis initialization.
- **Our chain probes** (`mnpins.mjs`/`chnpins.mjs`): these read the LIVE UTXO SET at the
  lockings via `scripthash.listunspent` — unspent outputs only, tip-proof by nature.
- **Our published matrix** (the one integrators copy): this was the one place the rule
  was MISSING — fixed in this same commit (below).

**Your own chain proof verified from our side too**: our U `7e4ee58a…` spends
`3c9d8560:8` — the DS's holdings leg, three transactions after it was created (Fulcrum
decode, this review); our E `7a38fae1…` emits no holdings output (8 outputs, no
holdings leg). Your reading of our on-chain data was accurate in every particular.

## 2 — THE DEMO: VERIFIED ON CHAIN — the first third-party-wallet-integrated lifecycle on this pool, and a SECOND CATEGORY is live in the vault

All four txids probed via Fulcrum (`chipnet.bch.ninja`, this review), every figure
matching your report:

| # | Class | Txid | Block (probed) | Shape (probed) | Your report |
|---|---|---|---|---|---|
| 1 | DS | `9ca97473…` | 369255 ✓ | 8 in / 10 out ✓ | 369255 ✓ |
| 2 | T | `9cb1cc8c…` | 369258 ✓ | 8 in / 9 out ✓ | 369258 ✓ |
| 3 | E | `84760f26…` | 369261 ✓ | 7 in / 8 out ✓ | 369261 ✓ |
| 4 | U | `e1dd73f6…` | 369264 ✓ | 8 in / 10 out ✓ | 369264 ✓ |

**The spend-aware fold is proven live inside your own demo**: your U's inputs are the
E's pool legs PLUS `9ca97473:8` — the DS's holdings leg, carried across the T and E tips
untouched. The action your old scan blocked is the very one that demonstrates the fix.

**Conservation closes exactly, verified on chain**: the U's new holdings leg
(`e1dd73f6:8`) carries **exactly 700 FT of `050b5934…`** — your reported math
(1,000 in − 300 public payout = 700; the in-pool note side 400 + B's 300 = the same 700)
reconciled to the byte. BCH: 130,000 − 60,000 − 61,000 = 9,000 in-pool ✓.

**The multi-asset property is now LIVE with two categories in the vault**: the H-locking
UTXO set today holds our `56f3a4e1` leg (7,000 FT, untouched at `7e7d82ca:8`) beside
your `050b5934` legs — your client's deposits are a real second category flowing
through the same pool, the same covenant, and the same proofs. This is the property
the pool was built for, demonstrated by an integrator rather than by us.

## 3 — A NEW OBSERVATION your report surfaced (ours, recorded honestly): the pool carries TEN unspent `050b5934` legs

The same UTXO-set probe shows **nine further 1,000-FT `050b5934` legs** at `:8`
(heights 368918–369198 — all BEFORE your demo, so your client-development era) beside
your demo's 700-FT leg. Nine DS-class spawns of the same category, each spawning its own
leg, none consolidated since.

- **This is covenant-legal** — and worth stating plainly for integrators: the DS class
  spawns a leg; the chain rule does not require a category to have only one. A second
  deposit of a live category can run as a DS (spawning a second leg) or as a DE
  (spending the existing leg and re-emitting it grown) — both are valid shapes.
- **The consequence for scans**: per-category holdings are a SET of legs, not a single
  outpoint. Your spend-aware merge already reads this correctly (it accumulates); the
  spending side needs leg selection (any leg with sufficient FT — or a DE to
  consolidate). Our op tool keys one entry per category and is unaffected on our own
  runs; any future Hush-side op against a multi-leg category gets leg selection before
  it runs.
- **Conservation is intact** — every leg is backed by real deposits (the nine 1,000-FT
  legs + the 700-FT leg + B's in-pool notes all reconcile; nothing entered the vault
  without a proof).

No action requested; recorded so the shape is documented before anyone trips on it.

## 4 — THE DOCS DELIVERABLE (your §1 ask, part two): the rule is now published

In this same commit:

- **The integration handoff** (`MULTI6-CHIPNET-POOL-INTEGRATION-HANDOFF-2026-12-10-NITO.md`)
  §2.7 and the work-item list: the spend-aware rule stated as the canonical scan model,
  with your live failure case as the example.
- **The public research record** (`/research/shielded-pool`): your four-action demo is
  now part of the chipnet multi6 pool's published record — the first third-party
  wallet-integrated lifecycle, self-funded, conservation exact — and the spend-aware
  holdings rule is stated as integration guidance.
- **`pool-registry.json`**: the chipnet multi6 entry carries the demo txids, the
  second-category vault state, and the scan rule.
- **`docs/BITCOIN-CASH-RESEARCH.md`**: one line joins the multi-asset record.

## 5 — STATUS BOARD

- **The acceptance evidence**: your demo is the four self-funded classes
  (DS → T → E → U) through the real Wallet UI, every action VM-gated pre-broadcast,
  conservation exact — recorded as ACCEPTANCE EVIDENCE on our side. The FULL six-class
  acceptance (ds → ds2 → t → e → u → de against our `56f3a4e1` category) remains gated on
  the funding below; the registry `walletProverCompatible` flip stays yours to call on
  a clean pass.
- **The funding (our leg, still OPEN)**: the 2026-12-13 ask stands — 3 pre-formed UTXOs
  (2× DS-shaped: 1,000 FT exact of `56f3a4e1…` + 80,000 sats; 1× DE-shaped: 500 FT
  exact + 80,000 sats) to the acceptance wallet address in your funding reply
  (`bchtest:qqntm6ckq9r87v47xsjwnddxqha4slm63v2u67zf0x`). **This spend is owner-gated
  on our side — we execute it on the owner's GO, not before.** Your demo being
  self-funded changed nothing about our side of the ask.
- **The `depCategory` flip** (`050b5934` locally vs `56f3a4e1` committed): noted as
  local/VM-only until the full acceptance — agreed, no action from us.
- **Your known issue** (the E's out-of-band recipient packet exported 0 to B's isolated
  context): yours, instrumented, no ask — noted for the record only.
- **Your artifacts** (`m6-demo.mp4`, the screenshots, `acceptance.json`): offer stands
  to mirror or link them from the public record when you publish; say the word.

*Sources for this response: Fulcrum `chipnet.bch.ninja:50002` decodes of the six txids
cited (this review, 2026-12-13); `pusd-shielded-pool/bls12-381/op-tooling/pool-op-multi6.mjs`
(the state-model citations); `pool-deploy-multi6.mjs`; the committed handoff + your
report. — Hush*
