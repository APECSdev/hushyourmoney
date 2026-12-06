# The Fleet Manager — the eCash Fusion liquidity fleet

The operator tooling that guarantees **every announced tier carries
liquidity for at least the pool minimum (3 players) at all times**: a
human connecting at any tier never waits for peers — every round
completes from bots alone.

## The two tools

| file | role |
|---|---|
| `fleet-rebuild.py` | the mint/rebuild tool — generates the tier-scaled bot wallets from a single funding UTXO, broadcasts the mint, writes the per-pool wallet state. **Keys-to-disk-FIRST discipline** (every output key saved mode-600 before the tx is built or broadcast). |
| `fleet-runner.py` | the per-pool runner loop — selects the pool's bots, launches the player harness each round (`--one-attempt`), and evolves the wallet state from the receipts (spent UTXOs out, fresh per-UTXO-key fused outputs in). |

## The math (why the shape is what it is)

From the actual CashFusion client (Electron-Cash `fusion.py`/`plugin.py`):
a wallet of *n* coins at tier scale *T* with fraction *f* selects
*k ~ Bin(n, f)* coins, spends *S = kT*, draws *m ≈ S/T* exponentially
scaled outputs, and fits the round's component rules iff

```
11 - k  <=  m  <=  23 - k
  floor        cap
```

With coins **at the tier scale**, *m ≈ k*, so the fit band is *k ∈ [6, 11]*.
Chosen shape: **n = 10 coins, f = 0.8** → P(k ∈ [6,10]) = **96.7 % per
attempt**, and the player re-rolls selection + draws in-process (up to
64×) on a tier misfit — so every bot produces a fitting material every
round.

## The fleet (as minted 2026-12-06 from the owner's 5 ECX funding)

| pool | tier (sats) | bots | wallet | total |
|---|---|---|---|---|
| 1 | 5,000,000 | 3 | 10 coins × 5M | 150,000,000 |
| 2 | 2,000,000 | 3 | 10 coins × 2M | 60,000,000 |
| 3 | 1,000,000 | 3 | 10 coins × 1M | 30,000,000 |

Mint 240,000,000 + fee; the remainder → one reserve UTXO at a fresh
fleet key. Post-fusion the exponential redistribution returns
tier-shaped coins under fresh keys — the wallets **self-sustain**
(decay ≈ 1.4k sats/bot/round, covered by the reserve).

## Usage

```sh
# rebuild/mint (the funding record: {"keyHex": "…", "address": "tb1…"})
python3 fleet-rebuild.py /path/to/funding-wallet.json

# the per-pool runners (all pools now hold exactly 3 bots → select 3-3)
python3 fleet-runner.py <pool#> <coord-id-hex> 3 3 0.8
```

Wallet state lives at `~/.secrets/fusion-pool{1,2,3}-wallet.json`
(mode 600 — real keys); the full key record at
`~/.secrets/fleet-rebuild-keys.json` (mode 600); the reserve at
`~/.secrets/fusion-fleet-reserve.json` (mode 600).

## The 2026-12-06 incident (recorded in the manager's header)

The previous fleet (417.5M sats) was burned by a "dry run" whose DRY
flag never reached the spend binary: the mint tx broadcast with output
keys that existed only in process memory (`a9846063…`, confirmed block
1984 — unrecoverable). The discipline above is the fix. Also learned:
this signet esplora's `/tx` status has `{confirmed, block_height, …}`
and **no** `confirmations` field — wait loops must key on
`status.confirmed`. Signet blocks move every ~10 minutes.
