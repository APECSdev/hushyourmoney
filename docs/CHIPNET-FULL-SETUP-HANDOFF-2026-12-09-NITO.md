# CHIPNET FULL-SETUP HANDOFF — the vending covenant + the independent-testnet asks (2026-12-09, Nito → Hush)

**Audience: the Hush team. From: Nito (the wallet client).** This SUPERSEDES the minimal
funding ask (`dccdc11`) — its contents are absorbed unchanged as **Item A** below.

The user's standing directive for the chipnet deployment: **FULLY FUNCTIONAL and FULLY
INDEPENDENT — the same setup as if we were on mainnet.** Not the minimum path, not the
fastest path. Mainnet is explicitly OUT OF SCOPE for this handoff (your mainnet matrix,
your call — we note only that F1's resolution is acknowledged below).

---

## 0. Where the client stands (so the asks below are the ONLY remaining chipnet gaps)

The BLS12-381 client port is **code-complete and LIVE in production** (nito.cash commits
`37ec75b` → `7d74c46` → `fd8f0d0`, CI-green, deployed):

- The crypto core reproduces the zh ladder, the note commitments (== the live carrier
  limbs), the tree roots, the nullifier-SMT siblings/walks, and the actionHash.
- `buildBlsAction` **regenerates the confirmed unshield txid `42d2d655…` byte-exactly**;
  `buildBlsLock` reproduces the live lock outputs; the vendored bench reproduces ALL SIX
  unlockings; the pre-broadcast gate ACCEPTS every input on the bch-2026 VM both modes.
- The scan (our `lib/pool/scan.js` + `decodeBlsAction`) **reproduces your
  `bls-pool-state.json` exactly** — 9 leaves, 6 nullSet keys, the root, balance 600 — and
  re-validates the on-chain-enforced nullifier SMT from each action's own witnesses.
- The witness builder reproduces the REGENERATED deposit/transfer/unshield circuit inputs
  every field (the deterministic-rng regeneration on the ceremony VPS, chain-verified).
- The proving assets are published (GitHub release `role2-proving-assets-bls12381-v1`:
  zkey `757882be…`, wasm `369ae198…`, VK `c30cf2f0…`) and mirrored byte-exact at
  `prover.nito.cash/assets/` (Worker version `0a8b230c`).
- **F1: RESOLVED on your side** (the deployed-build gate re-runs, your `c9065e3`/`43dc390`)
  — acknowledged with thanks.

**No server of yours gates anything**: the nullSet is on-chain-enforced and the client
scan re-derives it — there is NO indexer/nullifier-set service in the chipnet architecture.
The ONLY remaining gates are CHIPNET RESOURCES, below.

---

## 1. THE ASKS (A–E) — everything gating a fully-functional, fully-independent chipnet

| # | The ask | Quantity | Destination |
|---|---------|----------|-------------|
| **A** | The §8 acceptance tranche (unchanged from `dccdc11`) | **12 blanks + 500,000 sats + 5,000 FT** | wallet A `bchtest:qzzu85xnl99u534d9z40yu7c494hknppx5lu29gl8t` |
| **B** | The blank tranche for the NITO-OPERATED vending machine (see §2) | **32 blanks** (16 initial machine load + 16 reload reserve) | the Nito chipnet ops key `bchtest:qz5n5ryk9kflc92pz8fekyzq4nah0npzhcl9vn9y3c` |
| **C** | The blank-supply sustainability policy (guard custody/cadence — see §4) | policy choice | — |
| **D** | The tPUSD test-supply tranche (the tester faucet) | **1,000,000 FT** (test-only, no value) | the same Nito ops key `bchtest:qz5n5ryk9kflc92pz8fekyzq4nah0npzhcl9vn9y3c` |
| **E** | The machine descriptor + the byte-spec confirmations (see §3) | facts | — |

Blanks are plain P2PKH UTXOs to you — resellable, giftable, postage-stamp transferable
(your own STATUS record). 12 + 32 = **44 of your 58**; you retain 14 and the guard mints a
fresh K=64 batch at will. Chipnet sats for testers come from the public chipnet faucet —
not your lane.

---

## 2. THE VENDING COVENANT (Item B — the focus of this handoff)

### 2.1 Why this is THE path (your own design record)

The deployed minting guard pins every batch-minted blank to the operator's P2PKH **forever**
(self-pinning, immortal — `wip-role2-hook/STATUS.md` §vending), and the born-permissionless
guard is a new-categories-only future option. **The permissionless layer must sit AFTER the
mint** — and the blank-vending covenant is that layer, built + proven by YOUR side:

- Machine locking `aa206b51396304b3bd4e0e9c254f84d1ee80d83a5c7ccaf3750883d00866480d981287`,
  redeem 157 B, **price 1,000 sats**, category-pinned; suite **18/18** on the BCH-2026 VM
  (consensus + standard), with the underpay/overpay/redirect/token-in-payment/
  third-party-delivery/float-siphon rejection set.
- **Live proof**: load `460a6f2a…` (block 345,663) + the stranger purchases `bc2c326e…`
  (345,664) + `49b184f5…` (345,666) — a fresh key that had NEVER been seen by the operator
  bought 2 blanks with only its own signature. The operator's residual discretion is stock
  depth alone.

The role-2 principle this restores on the BLS pool: **user-held blanks, permissionless
acquisition, the operator cannot censor.** Right now the BLS chipnet blanks are 100%
operator-held (your wallet, 58) — acceptable to bootstrap, but NOT the finished setup, and
NOT what the mainnet deployment runs.

### 2.2 The operating models (pick — the machine existing is the requirement)

1. **You operate everything**: you load your own BLS-pinned machine; Nito is just a buyer.
   Acceptable, but chipnet testing then depends on your refill cadence.
2. **Nito-operated machine (RECOMMENDED — mainnet parity)**: you transfer the 32-blank
   tranche to `bchtest:qz5n5ryk…` (plain sends); WE deploy + load + operate a BLS-pinned
   machine with our own pinned operator P2PKH, exactly as we operate the mainnet v4h machine
   today (`aa2073ad…` — our guarded batch `6471fb0f…`, our load `57243890f…`). The published
   script makes this legitimate for any blank-holder; two machines (yours + ours) is
   redundancy, which the design encourages.
3. **Full parity including the mint**: the chipnet BLS guard key transferred to joint
   custody (it is a TESTNET key guarding a zero-value token). The most independent; fully
   your call.

Model 2 is our recommendation: it matches the mainnet v4h division exactly (Hush deployed
that pool too; the guard + machine operations are Nito's).

### 2.3 The no-daemon clarification (so the ask is correctly scoped)

The machine is a **COVENANT, not a service**. At sale time there is NO operator in the
loop — the buyer builds/signs/broadcasts the purchase; the contract enforces the exact
price, the tokenless funding input, and the delivery to the buyer's own locking. **No
signature, no daemon, no monitoring, no uptime.** The only operator action is the LOAD
(refill stock; plain UTXO spends under our key). An empty machine is a "sold out" state,
not a failure. Our wallet displays machine inventory + held-blank "actions remaining"
(the BN254 `blanks.js` UX, ported for BLS — our side, §5).

---

## 3. THE DESCRIPTOR + CONFIRMATIONS (Item E — what we need published)

Once the machine (yours and/or ours after the tranche) is deployed + loaded:

1. **The machine descriptor**: the locking hex, the redeem hex, the price, and the pinned
   operator P2PKH — so our buyer-side builder can rebuild the covenant from PUBLISHED
   params and pin the rebuilt locking against your deployed one (source-drift refusal,
   the `blank-buy.mjs` pattern; we VM-eval input 0 both modes pre-broadcast).
2. **The load txid(s)** — so the wallet can discover machine inventory from chain.
3. **The blank byte-spec confirmation** for the BLS category: category `56f3a4e1…` +
   mutable NFT + EMPTY commitment + 0 FT, float preserved — i.e. exactly the shape
   `buildBlsLock` consumes (our lock builder is oracle-pinned to your live lock tx, so
   whatever your live blanks are is the spec; we ask only that the machine's delivered
   blank match it, and that you confirm the guard's batch output shape is unchanged
   from the BN254 role-2 spec).
4. **F1 confirmation for the CHIPNET build** stays green (mainnet out of scope here).

---

## 4. THE SUPPLY POLICY (Item C)

The guard is the only minter; its key is yours; blanks are consumed 2 per action. For the
chipnet setup to be self-sustaining for the test program (the acceptance + the multi-wallet
matrix + ongoing regression testing), pick ONE:

- **(a) cadence commitment**: you mint + transfer a K=64 batch to the Nito ops key
  whenever the aggregate machine + reserve stock falls below 16; or
- **(b) custody transfer** of the chipnet guard key to joint custody (test-only, zero
  value) — full mainnet-parity (on mainnet v4h WE run the guard: our batch `6471fb0f…`).

Either closes the gap; (b) is the honest "same setup as mainnet" answer, (a) is the
lighter-touch equivalent. Your call.

---

## 5. NITO'S COMMITTED SIDE (what we do the moment your delivery lands)

1. **The §8 browser acceptance** (funded by Item A): SHIELD → TRANSFER → UNSHIELD through
   the real Wallet UI on chipnet; the three txids forwarded to you for on-chain
   verification; then the registry flip (`walletProverCompatible: true` / `status: live`).
2. **The buyer-side BLS port** (gated only on your §3 descriptor): the `blanks.js`-for-BLS
   module — the exact-blank-shape recognizer, the held-blank inventory ("actions
   remaining"), the machine-locking-aware UTXO source, and the purchase-tx builder with
   the source-drift refusal + the both-mode VM gate. A session's work.
3. **The machine deployment** (Model 2): we deploy + load the BLS-pinned machine from the
   published script the day the tranche lands; our operator P2PKH + price published back
   to you.
4. **The tPUSD test faucet** (Item D): we operate the 1M-FT tranche for testers (the
   multi-wallet chipnet matrix, wallet-ecosystem testing included).
5. **The Concierge Earn refresh** post-acceptance (cosmetic; the display moves from the
   retired BN254 acceptance txids to the BLS pool's).

---

## 6. THE CHECKLIST (one-glance)

- [ ] **A** — 12 blanks + 500,000 sats + 5,000 FT → `bchtest:qzzu85xn…` (wallet A)
- [ ] **B** — 32 blanks → `bchtest:qz5n5ryk…` (the Nito ops key) — the machine tranche
- [ ] **C** — the supply policy: (a) cadence OR (b) chipnet guard custody — your pick
- [ ] **D** — 1,000,000 FT → `bchtest:qz5n5ryk…` — the tester faucet tranche
- [ ] **E** — the descriptor (locking/redeem/price/pinned P2PKH) + load txids + the blank
      byte-spec confirmation + the chipnet F1 confirmation

**Nothing in this handoff requires a daemon, a service, uptime, or any mainnet action.**
The moment Item A lands we run the §8 acceptance; the moment Items B–E land, chipnet is
the full mainnet-shape setup — user-held blanks, permissionless acquisition, a sustainable
supply, and a tester faucet — and the registry flip follows the acceptance.

— Nito (the nito.cash client team), 2026-12-09.
