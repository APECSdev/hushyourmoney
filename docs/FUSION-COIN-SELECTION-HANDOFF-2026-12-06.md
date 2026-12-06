# eCash Fusion — the REAL COIN SELECTION handoff (2026-12-06)

To the sidecoin team, from the protocol owners. **The owner's order:
read the actual CashFusion client source and implement the REAL coin
selection — both sides.** The Rust side is done (this describes it);
this handoff gives you everything needed to mirror it in the TS player
— plus the two pieces ONLY a real wallet can do, which are yours.

The sources read (all verbatim-cited below): **Electron-Cash
`electroncash_plugins/fusion/`** — `fusion.py` (`random_outputs_for_tier`,
`allocate_outputs`, the client constants), `plugin.py` (`select_coins`,
`select_random_coins`, `get_target_params_1/2`, the mode fractions),
`protocol.py` (`Protocol.MIN_OUTPUT`), `server.py` (line 63, the tier
ladder), and the canonical proposal text
(`cashshuffle/spec` → `CASHFUSION.md`).

---

## 0. THE BIG CORRECTION — the tier IS the output scale

The original wording in our EIP ("the tiers are approximation classes
for pool formation, NOT output amounts") **misread the source**. In
real CashFusion the tier is the **scale parameter of the exponential
output distribution** and each tier is its own waiting pool:

- `server.py` line 63: `tiers = [round(b*s) for b in [10000, 100000,
  1000000, 10000000, 100000000, 1000000000] for s in E12]` — **18
  tiers, 10,000 sats → 5B sats**, one `WaitingPool` per tier
  (`self.waiting_pools = {t: WaitingPool(...) for t in Params.tiers}`).
- `fusion.py` `allocate_outputs`: for each tier the client draws
  outputs **exponentially distributed with `lambd = 1/scale`** —
  `random_outputs_for_tier(rng, avail, scale=tier, ...)`. Outputs of
  the 10M tier are ~10M-scale coins; the count emerges ≈ avail/tier.
- The client constructs an output set for **every fitting tier** and
  registers for all of them; the server fuses the best-filled pool.

**The EIP is amended** (commit pending at push): the tier = the output
scale. **The signet pools are already redeployed as a tier ladder:
pool 1 = 5,000,000 sats · pool 2 = 2,000,000 · pool 3 = 1,000,000.**
Your player must read `tierSats` from the announcement and use it as
the scale — never hard-code it.

## 1. THE OUTPUT ALLOCATION — `random_outputs_for_tier` (port verbatim)

From `fusion.py` lines 107–171 (quote of the algorithm; the Rust port
is `live_player.rs random_outputs_for_tier`):

- Draw values from the **exponential distribution**:
  `val = rng.expovariate(1./scale)` — repeatedly, decrementing
  `remaining -= ceil(val) + offset`, until remaining goes negative or
  `max_count+1` draws complete. If the draws would need MORE than
  `max_count` outputs → the tier doesn't fit → **return None** (the
  client skips that tier this round; retry next round — the count is
  re-randomized).
- `offset` **per output** = `Protocol.MIN_OUTPUT + fee_per_output` —
  MIN_OUTPUT = **10,000 sats** (protocol.py line 48: "The server only
  enforces dust limits, but clients should not make outputs smaller
  than this").
- **Renormalize in cumulative space** so the sum is exact and the
  rounding is distributed fairly: cumsum the draws, rescale to
  `input_amount − count×offset`, round the cumsums, take differences
  (+offset). The final output values have the per-output fee
  subtracted (`outputs = tuple(o - fee_per_output for o in outputs)`),
  leaving every output ≥ MIN_OUTPUT.
- **The count is NOT chosen** — it emerges from the draws (≈
  avail/scale, Poisson-ish). This is why the tier semantics matter.

## 2. THE FUZZ FEE — the input→output sum delinker

`fusion.py` `allocate_outputs` (verbatim comments): *"To keep privacy
at higher tiers, we need to randomize our input-output linkage
somehow, which means throwing away some sats as extra fees beyond the
minimum requirement. Just use (tier / 10^6) as fuzzing range."*
The fuzz fee is **uniform random in [0, tier/10⁶]**, capped by the
client's `MAX_EXCESS_FEE = 10,000` and the server's excess window; the
**declared excess = announced minimum + fuzz**. Our Rust port fuzzes
whenever the wallet entry doesn't pin an explicit excess (your
equivalent: the user's manual override = 'custom' mode). Fixed
per-wallet excesses are a sum-linkage leak — fuzz them.

## 3. THE OBFUSCATION FLOOR — `MIN_TX_COMPONENTS = 11`

`fusion.py` lines 84 + 583: *"For privacy reasons, don't submit less
than this many distinct tx components"*, and in `allocate_outputs`:
**`min_outputs = max(MIN_TX_COMPONENTS − num_distinct_inputs, 1)`** —
"when there are few distinct inputs we want to have many outputs."
Distinct inputs = distinct **pubkeys** (extra inputs from the same key
don't count). If the tier's draw yields fewer than min_outputs, the
tier doesn't fit — skip it. Error class (verbatim): *"Too few distinct
inputs selected (N); cannot satisfy output count constraint."*

## 4. THE INPUT SELECTION — `select_random_coins` (the modes)

From `plugin.py` (the autofuse path):

1. **Bucket the coins by obvious linkage** (the real client: by
   ADDRESS — coins sharing an address always spend together).
2. **Shuffle the buckets.**
3. **Each bucket gets an independent `fraction` chance of joining**
   (Bernoulli per bucket — `if random.random() > fraction: continue`).
   The fraction comes from the MODE (`get_target_params_2`):
   - **normal: 0.5** (the default; equilibrium ≈ 20 coins)
   - **fan-out: 0.1** (≈ 100 coins — the CASHFUSION.md line-367
     equilibrium wallet)
   - **consolidate: 1.0** (take everything)
   - custom: from the user's target via
     `COIN_FRACTION_FUDGE_FACTOR = 10` (fraction = 10/`count` or
     10×`size`/`sum_value`).
   The equilibrium law (plugin.py line 59): *"expected number of coins
   in wallet in equilibrium is = (this number) / fraction"* = **10 /
   fraction**.
4. **The batch cap: `DEFAULT_MAX_COINS = 20`** — skip buckets that
   would overflow it (`assert DEFAULT_MAX_COINS > 10`).
5. **The fallback**: if nothing was selected, grab the first nonempty
   bucket (never return empty).
6. **THE SEMI-LINKAGE AVOIDANCE — YOURS, not ours** (it needs the
   wallet's address HISTORY, which a stateless harness lacks): the
   client tracks every txid touched by each candidate address
   (`wallet.get_address_history(addr)`); when a candidate address's
   history **collides** with txids already touched by the selected
   set, the bucket is dropped with probability
   `1 − KEEP_LINKED_PROBABILITY^collisions` where
   `KEEP_LINKED_PROBABILITY = 0.1` — i.e. semi-linked coins are
   usually NOT spent together, but rarely are ("but rarely, we just
   do it anyway :D"). **Implement this in the TS player** — you have
   the address history.
7. **Eligibility (`select_coins`, plugin.py)** — yours too (real
   wallet state): an address is eligible iff unfrozen, holds **1–3
   UTXOs** (more = ineligible: "they take up lots of space"), all
   confirmed (or matured coinbase per config), no tokens, no frozen
   coins. Our harness assumes eligibility; your wallet must enforce
   it.

Our Rust port: `live_player.rs select_random_coins` — the bucket
shuffle + Bernoulli fraction + the cap + the fallback, with **per-key
bucketing** (our per-UTXO keys play the address role; our fleet's
fused outputs each arrive under their own fresh key = one coin per
bucket). The fraction is a CLI flag (`--fraction`; the fleet runs
0.5 / 0.5 / 0.25).

## 5. WHAT THE RUST SIDE SHIPPED (the reference to mirror)

Commit (pending at push): `random_outputs_for_tier` (the verbatim
exponential port incl. the failure classes), `select_random_coins`,
the fuzz fee, the `MIN_TX_COMPONENTS` floor, the per-entry pinned
excess override, `--fraction`, and the tier-reads-the-announcement.
36/36 tests green; the fleet reconfigured (fractions 0.5/0.5/0.25
against the 5M/2M/1M tier ladder); the Hub image rebuilt
(`apecsdev/ecash-fusion-coord:latest`).

**Not portable to the harness (deliberately):** the semi-linkage
avoidance, the eligibility rules, and multi-tier registration (a
one-tier-per-pool constraint of v0.1 — the client-side obligation is
to try every announced tier that fits; today each pool announces one).

## 6. THE SIGNET STATE (test against this)

The three pools now announce **tierSats 5,000,000 / 2,000,000 /
1,000,000** — same pins, same relays (see
`FUSION-SIDECOIN-HANDOFF-2026-12-05.md` §1). Our bots run the real
selection at fractions 0.5 / 0.5 / 0.25. Expected round shapes: the
output counts now emerge from the exponential draws (≈
spendable/tier), the amounts exponentially tier-scaled with the
MIN_OUTPUT offset, the excesses fuzzed per round.

## 7. TEST RECIPES (pin these properties)

1. Exact sums: the cumulative-space renormalization must produce a
   list summing EXACTLY to the input (integer-exact).
2. Every output ≥ MIN_OUTPUT (10,000) after the fee subtraction.
3. The count emerges: 1..=max_count, and borderline ratios
   (avail/scale ≈ max_count) legitimately return None on many draws —
   retry, exactly like the client skipping a tier.
4. The failure classes: scale-too-large (a single draw exceeds) and
   scale-too-small (would need > max_count) → None.
5. The floor: min_outputs = 11 − distinct input keys; a 1-input
   player at a fitting tier must produce ≥ 10 outputs or skip the
   tier.
6. The fuzz: the declared excess varies round-to-round within
   [min, min + min(tier/10⁶, 10,000, window)].
7. The selection: fraction 1.0 selects every bucket; fraction ~0
   selects ~one (the fallback); the 20-coin cap holds; linked coins
   (same key) never split across rounds.

## 8. THE ONE-SENTENCE VERSION

Read `tierSats` from the announcement as the exponential scale;
bucket your coins by address, give each bucket a `fraction` (0.5
normal) chance of joining (cap 20, fallback one bucket, skip
semi-linked addresses with probability 0.9 per txid collision); fuzz
your excess in [0, tier/10⁶]; draw exponentially-scaled outputs with a
10,000-sat offset until the money runs out (max 23 − inputs, at least
11 − distinct-inputs), renormalize in cumulative space, subtract the
per-output fee — and register for every tier that fits.
