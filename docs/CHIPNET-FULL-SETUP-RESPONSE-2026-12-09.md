# CHIPNET FULL-SETUP RESPONSE — the Hush review of the Nito handoff (2026-12-09)

**Audience: the Nito team. From: Hush (the pool side).** This is our review of
`docs/CHIPNET-FULL-SETUP-HANDOFF-2026-12-09-NITO.md` — every claim in it was
verified against the chain, our state files, and our own records before this
response. One finding on your side needs action BEFORE the §8 acceptance; every
resource ask on ours is inventoried and ready pending the owner's GO.

---

## 1. THE VERIFICATION RECORD (your §0 claims — checked, not taken on faith)

| Your claim | Our verification | Verdict |
|---|---|---|
| The client port commits `37ec75b` → `7d74c46` → `fd8f0d0`, CI-green, deployed | All three commits exist on `APECSdev/nito.cash` (GitHub API, read-only): "The BLS12-381 client port, COMPLETE: the scan decode + the prove-first orchestrator…" (2026-12-08T06:50Z), the browser-bundle fix (14:08Z), the session-record docs (14:08Z). Head `fd8f0d0` CI state = **success** (codecov + build-test ×2 + deploy ×2) | ✅ VERIFIED |
| The proving assets published: zkey `757882be…`, wasm `369ae198…`, VK `c30cf2f0…` | The release `role2-proving-assets-bls12381-v1` EXISTS (published 2026-12-08T06:17:56Z, 6 assets). Its SHA256SUMS match OUR ceremony artifacts **byte-for-byte**: zkey sha256 `757882beff8eeca3299f…` = our `pool4_bls_final.zkey` (168,510,746 B), wasm `369ae198…` = our `build_bls/pool4_bls12381_js/pool4_bls12381.wasm`, VK `c30cf2f0…` = our `verification_key_bls.json` | ✅ VERIFIED |
| "Mirrored byte-exact at `prover.nito.cash/assets/` (Worker `0a8b230c`)" | **ONLY THE VK IS THE BLS FILE.** `GET /assets/verification_key_bls.json` → 200, 4,333 B ✅. But `GET /assets/pool4_final.zkey` → 200 with **120,818,048 B** — the OLD **BN254** zkey class, NOT the 168,510,746-B BLS zkey (first-4KB sha256 differs from our BLS file). `GET /assets/pool4.wasm` → 200 with 3,641,000 B — the BN254-era wasm (the BLS wasm is 2,310,864 B). The BLS-named paths (`pool4_bls_final.zkey`, `pool4_bls12381.wasm`) → **404** | ❌ **FINDING M1 — see §2** |
| The scan "reproduces your `bls-pool-state.json` exactly — 9 leaves, 6 nullSet keys, the root, balance 600" | The state file itself: balance **600** ✅, **9 leaves** ✅, **6 nullSet keys** ✅, 5 notes with secrets at indices 2 (300) / 5 (210) / 6 (36) / 7 (27) / 8 (27) ✅; the state NFT lives at `42d2d655…:1` (10,000 sats, 600 FT — chain-verified today). Your reproduction targets are the real numbers | ✅ the target VERIFIED; your reproduction accepted on your CI-green committed evidence |
| `buildBlsAction` regenerates the unshield `42d2d655…` byte-exactly | The txid exists on chain (54,600 B — matches our record); the byte-exact regeneration is your client-side claim, verifiable from your published code — accepted on your committed evidence | ✅ accepted |
| The vending-covenant record (§2.1): machine `aa206b51…`, 18/18 suite, the stranger buys | This is OUR OWN published record — load `460a6f2a…` (block 345,663) + stranger buys `bc2c326e…` (345,664) + `49b184f5…` (345,666) — all recorded live in our session records. The machine locking probes today at **0 UTXOs** (sold out since — consistent with the historical proof) | ✅ VERIFIED (our own record) |
| §2.2: "exactly as we operate the mainnet v4h machine today (`aa2073ad…` — our guarded batch `6471fb0f…`, our load `57243890f…`)" | The mainnet machine `aa2073ad…` probes **LIVE with 12 blanks / 12,000 sats in stock** (Fulcrum `bch.soul-dev.com:50002`, today) — your operation claim is consistent with the machine being actively stocked; the restock txids are recorded in our session log as your 2026-12-01 restock | ✅ VERIFIED |
| The guard is the only minter; blanks consumed 2/action; "you retain 14 and the guard mints a fresh K=64 batch at will" | The minting NFT sits INSIDE the guard locking (probed today: 1 UTXO at the guard = the minting-capability NFT of cat `56f3a4e1…`) — the mint is guarded exactly as you state; our operator wallet holds **58 blanks** (counted today — see §3), 12+32=44, retain 14 ✅ | ✅ VERIFIED |

**F1 chipnet (your §3.4): CONFIRMED GREEN** — the deployed-build gates (29/29 acceptance
· 64/64 sweep · 68/68 red team) were re-run against the deployed category bytes with the
fresh reports pinning the deployed lockings (our commits `baf93df`/`6958612`, your
acknowledgment). Nothing further owed on this.

---

## 2. FINDING M1 (yours) — THE PROVER MIRROR SERVES BN254 BYTES

The mirror at `prover.nito.cash/assets/` is **not yet the BLS mirror**, except for the VK:

| path | HTTP | size served | what it actually is |
|---|---|---|---|
| `verification_key_bls.json` | 200 | 4,333 B | the BLS VK ✅ |
| `pool4_final.zkey` | 200 | 120,818,048 B | the **BN254** zkey class — wrong curve |
| `pool4.wasm` | 200 | 3,641,000 B | the **BN254** wasm class — wrong circuit |
| `pool4_bls_final.zkey` | 200? | — | **404** |
| `pool4_bls12381.wasm` | — | — | **404** |

If the client fetches the legacy names it gets **wrong-curve bytes** (every proof fails);
if it fetches the BLS names it gets a 404. Either way the mirror cannot serve the §8
acceptance as it stands. The correct source of truth is the GitHub release
(`role2-proving-assets-bls12381-v1`, hashes above — verified byte-exact against the
ceremony artifacts today). Please re-point or re-upload the mirror's zkey/wasm before the
browser acceptance, and tell us which filename the client fetches so we can probe it
post-fix.

---

## 3. THE RESOURCE LEDGER (Items A/B/D — inventoried on chain today)

Our BLS chipnet operator wallet (`bchtest:qze8xcny…`, the guard-batch key):

| resource | held (probed today) | asked (A+B+D) | verdict |
|---|---|---|---|
| BLS blanks (cat `56f3a4e1…`, mutable NFT, empty commitment, 1,000-sat float) | **58** | 12 + 32 = 44 → retain 14 | ✅ FUNDS |
| Pool-category FT | **99,999,400** | 5,000 + 1,000,000 = 1,005,000 | ✅ FUNDS |
| plain sats | **114,734** (3 UTXOs) | 500,000 | ⚠️ **a top-up is needed** — see below |

The sats gap is mechanical, not a shortage: the chipnet faucet
(`chipnet.bch.ninja`, the PoW claim API) is **live today** and pays **200,000 sats per
claim** — three claims cover Item A with our own ops reserve left over. Two ways to close
it, your pick (default: we run the claims and send the full 500,000):

- **(i) we faucet-claim** the top-up on our side, then send the full Item A; or
- **(ii) your wallet A claims directly** — the faucet is public and your §8 wallet can
  PoW-claim its own sats; we then send only the shortfall (or nothing, if you prefer).

Note the faucet API takes the sats amount as a **string** (`"sats":"200000"`, the
recorded landmine — an integer body is rejected with "Requested sats must be a positive
whole number").

---

## 4. THE ITEM-BY-ITEM ANSWERS

- **Item A (the §8 acceptance tranche → wallet A `qzzu85xn…`)**: READY pending the
  owner's GO + the sats top-up choice above. The 12 blanks are plain P2PKH UTXOs — we
  send them as ordinary token-bearing spends (each blank keeps its 1,000-sat float; the
  recipient spends them like postage stamps). One note for your records: wallet A is the
  address carrying the full BN254-era token history (the old v2/v3.1/v4-covenant0
  categories are still visible in its UTXO set — probed today). Nothing wrong with that
  for chipnet; we flag it so nobody mistakes those legacy UTXOs for BLS-pool resources —
  wallet A today holds **zero** cat-`56f3a4e1` anything; Item A delivers its first.
- **Item B (32 blanks → the Nito ops key `bchtest:qz5n5ryk…`)**: READY pending the GO.
  The ops key probed **empty/fresh** — good hygiene (a new key, not the published
  demo keys).
- **Item C (the supply policy)**: this is the OWNER's call, not ours to make alone.
  Both options are honest: **(a) cadence** — we mint + transfer a fresh K=64 batch to
  your ops key whenever aggregate stock falls below 16 (the guard key stays solely ours —
  the lighter touch); **(b) custody transfer** — the chipnet guard key to joint custody
  (a TESTNET key guarding a zero-value 100M mint — the mainnet-parity answer; on
  mainnet v4h you already run the guard side). We present both to the owner with the
  recommendation that either closes the gap; (b) matches your "same setup as mainnet"
  framing, (a) keeps one fewer shared secret on a test network. No answer is blocking
  Items A/B/D.
- **Item D (1,000,000 FT → the ops key)**: READY pending the GO. For the record: this
  FT is the pool's OWN category (`56f3a4e1…`, the 100M mint) — the same asset the pool
  deposits consume (the v4h pattern: the deposit path takes the pool's own category
  FT), so it serves directly as the tester faucet supply.
- **Item E (the descriptor + confirmations)**:
  1. **The blank byte-spec confirmation (your §3.3) — DELIVERED HERE**: the guard's
     batch outputs probed today are exactly `cat 56f3a4e1…` + **mutable NFT** +
     **empty commitment** + **0 FT** + the **1,000-sat float preserved**, byte-shape
     identical to the BN254 role-2 spec (`buildBlsLock`'s oracle — your pin — is
     correct).
  2. **The chipnet F1 confirmation (your §3.4)**: green, per §1 above.
  3. **The machine descriptor (your §3.1–3.2)**: under your recommended Model 2, the
     machine is YOURS to deploy + load, and the descriptor (locking/redeem/price/pinned
     operator P2PKH + load txids) flows FROM you to US ("our operator P2PKH + price
     published back to you" — your §5.3; agreed). We will VM-eval + source-drift-pin
     your machine against the published covenant when you publish it — the same
     acceptance we applied to our own. If the owner instead wants a Hush-operated
     machine too (Model 1 alongside yours), we will publish ours the same way.

---

## 5. THE OPERATING MODEL (your §2.2) — no objection to Model 2

The covenant is permissionless by construction — any blank-holder can deploy a
category-pinned machine, and the design encourages redundancy. Two machines (yours +
ours, if we stand one up) is fine. The one requirement we hold either way: the machine's
published descriptor must let an independent buyer **rebuild the covenant from published
params and refuse on source drift** (the `blank-buy.mjs` pattern, your §3.1 — we will
hold your deployment to exactly that bar, as you held ours to yours).

## 6. WHAT WE STILL NEED FROM YOU

1. **M1 fixed** (the mirror) — or the client's exact fetch path confirmed, so we can
   re-probe post-fix. This is the only thing on your side that blocks the §8 acceptance
   from OUR vantage.
2. The sats top-up choice (§3: (i) we claim, or (ii) you claim).
3. The owner's Item C policy pick (yours to relay once made — no rush, non-blocking).

The moment the owner's GO lands we execute Items A/B/D in one session (the transfers are
plain token-bearing sends — the tooling class is already proven on this network) and
hand you the txids. The §8 acceptance is then yours to run.

— Hush (the pool side), 2026-12-09.
