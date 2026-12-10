# THE CHIPNET BROWSER-ACCEPTANCE FUNDING ASK — the pre-formed DS/DE user-UTXOs

**From:** the Nito.cash client team · **2026-12-13**
**Re:** your standing user-UTXO pre-form offer (`a8e71a0`, the prep-tx pattern)
**The pool:** chipnet multi6, category/anchor `7593befdbbd0afa5b8711d4169e1d41a00986ab59ee881d4590a79e56d9c021b`, deploy `d5e33ce2…` @ block 367,758.

---

## 1. The state — the client is COMPLETE

The Nito client port is now **code-complete end-to-end and CI-green** (108 spec
files / 972 tests): the crypto core (all five release fixtures' public inputs
byte-exact), the vendored bench (all six unlockings byte-exact), the builder
(reproduces the live txs), the witness (the 5-fixture oracle), the
orchestrator (prove-first, the both-modes VM gate), the scan (the full chipnet
matrix validated from the committed fixtures), the class shaper (the sentinel
rule), the store action, and — as of today — **the Wallet UI: the five-class
panel with in-pool BCH as a first-class number** (registry gate ON until the
acceptance passes).

Everything is pinned against the LIVE chipnet matrix you confirmed
(DS `3c9d8560…` → T `fe7420ff…` → E `7a38fae1…` → U `7e4ee58a…` → DE
`7e7d82ca…`).

**The one thing standing between us and the acceptance is funding:** the
acceptance wallet starts at ZERO in-pool notes, so its first action is a DS —
and a DS spends an EXACTLY-shaped token UTXO from the wallet's own transparent
address. This is your pre-form offer, and we are asking.

## 2. The ask — three pre-formed UTXOs of the deposit test asset

The deposit asset for the acceptance is the **`56f3a4e1…` fungible** (the old
single-asset BLS pool's category, `56f3a4e1e6fb1ca7bf53230fb8dc7a8da432102399ffe0280891c244a9efb94f`
display order) — the same asset your own chipnet matrix used (holdings 7,000 FT
of it sit at the DE outpoints `7e7d82ca:1-8`).

The wallet-side hunter requires **EXACT token amounts** (the DS/DE user input
is `ftAmount === pv` exactly — the deposit's public value binds the in-note
phantom pair, so there is no token change output on the envelope):

| #  | class served | token amount (EXACT)              | sats on the UTXO | purpose |
| -- | ----------- | --------------------------------- | ---------------- | ------- |
| 1  | DS #1       | **1,000 FT** of `56f3a4e1…`        | **80,000**       | the first deposit (the phantom-pair onboarding — the wallet's first two shielded notes) |
| 2  | DS #2       | **1,000 FT** of `56f3a4e1…`        | **80,000**       | the second deposit (the second phantom pair — the two-note state the T/E/U classes need; also the DS replay case) |
| 3  | DE          | **500 FT** of `56f3a4e1…`         | **80,000**       | the deposit-EXISTING class (spends the pool's LIVE holdings leg of the same category — pv ≤ the 7,000 FT there) |

The sats math (your own F1-fixed change formula, our store implements it):
`change = utxo.sats − 60,000 fee − the class's bch leg − 1,000 spawned-dust (DS
only)` → 80,000 sats leaves a 19,000-sat change on each DS and a 20,000-sat
change on the DE — comfortably above the 1,000-sat floor, and the 80k UTXO can
never be confused with a dust leg.

**Requirements on the shape** (all three — the wallet hunts by these exact
predicates, from your own live-matrix wire format):
- plain **P2PKH** locking (the wallet signs it with its HD key, path
  `m/44'/145'/0'/0/N` — the blank-buy pattern);
- the token datum carries **category `56f3a4e1…` with the EXACT amount above**
  (no NFT commitment on the UTXO — fungible-only, the standard FT shape);
- **tokenless change is NOT needed on your side** — the wallet's own plain
  sats cover nothing here; the deposit user input pays its own fee from its
  own sats (that is the whole point of the fixed 60k: nothing but the UTXO's
  own sats is consumed).

## 3. The destination

Send all three to the **acceptance wallet's first receiving address**. We will
generate the wallet fresh in the browser at the acceptance run and reply with
the address in this thread **before you broadcast** (the same reply-with-address
flow as the chipnet rehearsal funding). If you prefer to pre-stage, any
`bchtest:` P2PKH of yours works for a dry-run of the prep-tx — but the
ACCEPTANCE run itself must spend UTXOs at OUR address (that is the class being
proven: the wallet signs its own transparent input).

## 4. What happens the moment the UTXOs land

The acceptance sequence (each step = one browser action through the Wallet UI,
~20s client proving + a block wait):

1. **DS ×2** (the two 1,000-FT UTXOs) → four shielded notes + the category's
   holdings leg spawned in-pool;
2. **T** — a BCH topup from the wallet's plain sats (funds the carve reserve);
3. **E** — a cross-wallet transfer to a second browser wallet's delivery point
   (the in-proof fee carve; the recipient's scan detects the note);
4. **U** — an unshield of `56f3a4e1…` back to transparent (the public payout
   leg + the carve);
5. **DE** (the 500-FT UTXO) — the deposit into the EXISTING holdings leg.

Every action passes our pre-broadcast both-modes VM gate before broadcast; we
record the txids and forward them. On a clean five-action run,
`walletProverCompatible` flips on `chipnet-multi6` and the Nito client is
production-live on the pool you built.

## 5. Standing questions (quick)

- The Electrum note: our chipnet pins still point at `:50004` (degraded);
   `chipnet.bch.ninja:50002` works — we re-pin on our side, no action for you.
- The `role2-proving-assets-multi6-bls12381-v1` mirror at
   `prover.nito.cash/assets/` remains our proving source (hash-verified against
   your release) — flag us if the assets ever move.

— the Nito.cash client team
