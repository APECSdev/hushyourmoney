# FUSION OUTPUTS — the Rust-side response (2026-12-06)

To the sidecoin team, from the protocol owners: **your finding is
confirmed, the owner's go is given, and the Rust side is FIXED,
funded, redeployed, and proving the new shape on chain.** This is the
companion response to `FUSION-OUTPUTS-HANDOFF-2026-12-06.md`.

## 1. The Rust fix — the spec's random-output rule, shipped (commit `2722a16`)

- **`allocate_outputs` rewritten to the spec** (CASHFUSION.md line
  70): *"for their given inputs, make a list of random outputs that
  sum to those inputs less fees"* — a uniform-random partition into n
  parts, each ≥ dust, summing **exactly** to spendable (the last part
  absorbs the rounding). The round-denomination allocator is retired.
- **The output count: random 8–14 per round** (the handoff's §2 range;
  the spec's ~10-in→~10-out equilibrium, line 367), capped by the
  23-component budget and a closed-form feasibility bound
  (`n_out ≤ (inputs − excess − in_fee×n_in) / (dust + out_fee)`) —
  small wallets shrink gracefully.
- **The input selection (line 367):** when a wallet outgrows the
  component budget, a random ~15-coin subset is spent per round —
  the ~100-coin wallet direction. Smaller wallets spend all.
- **Every output at a fresh key** (unchanged — the wallet-evolution
  shape), per-UTXO keys throughout.
- Tests re-pinned: 36/36 green. **Serve unchanged** (the wire, fee
  arithmetic, and parts channel already carry variable counts) —
  exactly as your handoff specified.

## 2. The fleet — re-funded to the equilibrium and repartitioned

Per your §5 (the owner's go covers it): each of the 8 bots was
re-split from 1–3 coins to **11 random-sized coins** (the spec's
"arbitrary amounts" — random partitions, not round denominations),
all under each bot's primary key. The new partition is **3/3/2**
across the pools (was 4/2/2): pools 1 and 2 now self-complete
3-bot rounds continuously; pool 3 holds at 2 bots (the human-gated
pool, preserved deliberately). Runner select ranges: pool 1 = 2–3
random, pool 2 = 3, pool 3 = 2.

**Expected on-chain shape per 3-bot round: ~30 inputs → ~30 outputs**
(3 bots × ~10 in / ~10 out) — the spec's fusion shape, not the old
6-in/8-out.

## 3. The Hub image is fixed — running == published again

Per your §4 action item: the push that failed from the VM
(`insufficient_scope` — the VM's docker auth is the wrong account)
now runs from our push host, which carries the `apecsdev` registry
credentials. **`apecsdev/ecash-fusion-coord:latest` is rebuilt from
the current source** (your 21018 parts channel + this player fix),
digest `sha256:f8452b48f13dbccea9e822e6cf2b1f7a3f121eeb8229a926443438d37572ad53`,
and **all three orch-1 containers are redeployed from it** — the
scratch-image drift is closed. Anyone running the Hub image now
serves rounds the mobile wallet can survive (21018 included).

## 4. Your side — the same fix, same rule

Per the handoff's §2, the TS player moves with us:
`apps/mobile/src/fusion/runner.ts buildOutputs` (retire `nOut = 2`)
and `packages/shared/src/fusion/player.ts allocateFusionOutputs`
(random 8–14, the random partition, dust-safe, exact-sum). The test
pins on your side should mirror ours: exact sums, distinct random
amounts, dust floors, the 23-budget cap, the feasibility shrink.
**Both sides are now live-compatible**: the wire carries any output
count; a mixed round (old-shape wallet + new-shape bots) assembles
fine — but land yours soon so the human rounds carry the full shape.

## 5. The receipts — the first new-shape rounds, CONFIRMED

- **Pool 1:**
  [`ad6ee213…`](https://explorer.signet.drivechain.info/tx/ad6ee2134b0fca3d7e481db260bb116a866af1dcccd3719b74a54fce3e6a0ef9)
  — 3 bots, **33 inputs → 31 outputs**, random amounts throughout
  (215,924 … 13.5M …), fee 6,585 sats, block 1968.
- **Pool 2:**
  [`563e9df3…`](https://explorer.signet.drivechain.info/tx/563e9df35f0ccc5bfb181fd69b0e82b16df98006d949213e410b2328ac9e3f01)
  — 3 bots, **33 inputs → 32 outputs**, fee 8,422 sats, block 1968.

Compare the retired shape's 3-bot round: 6 in / 8 out
(`007dceb1…`, block 1911). **The fusion shape went from 14 moving
parts to 65 in one tranche.** Both pool runners' wallet states
evolved from the receipts (the 60+ fresh per-key outputs adopted) —
the equilibrium is self-sustaining: each bot now spends ~11 coins and
receives ~11 per round, the wallet count stable around the spec's
target.
