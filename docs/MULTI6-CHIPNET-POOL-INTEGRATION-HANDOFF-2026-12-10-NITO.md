# MULTI6 CHIPNET POOL — INTEGRATION HANDOFF TO NITO (2026-12-10)

**Status (CORRECTED 2026-12-11, and superseded by the same-day matrix run): the multi-asset
pool's port is fully gated (all four verification gates green), the chipnet pool IS
DEPLOYED AND CONFIRMED, and the five-class action matrix IS LIVE ON CHAIN. The original §0
claimed a chipnet miner partition — that was OUR measurement artifact (a get_merkle height
hint of 0, which Fulcrum reads as 'look in block 0' and errors for every confirmed tx); the
deployment chain confirmed within two blocks of broadcast (prep h367756; anchor+mint+deploy
all at h367758 — three generations in one block). This handoff gives you the on-chain facts
and the client wiring contract. Your lane is unchanged in shape: the mirror re-pin, the
§5.2 prover re-target — now with five confirmed actions to verify against.**

## §0 The one-paragraph state

Since the proving-assets handoff (the release + your pins), our side completed the entire
port: the multi-asset hook/covenant under the three-slot chain's VK passed **all four
gates** — the acceptance suite (7 positive shapes valid in both VM modes + **all 21
rejection gates bitten**), the red team (68/68 as expected, 45/45 owner checks), the
liveness sweep (64 random honest scenarios minted as real proofs and spent as real
seven-input actions — 64/64, min margin 6.92% cons / 6.66% std) — and the deploy/op tooling
is built and PROVEN LIVE: the five-class matrix ran on chain 2026-12-11 — DS deposit-SPAWN
`3c9d8560…` (55,473 B, 1.000 sat/B) → T bch-topup `fe7420ff…` (float → 545,000) →
E transfer-fee `7a38fae1…` (the in-pool fee carve) → U unshield `7e4ee58a…` (1,000 FT paid
out publicly) → DE deposit-EXISTING `7e7d82ca…` (9-in shape) — all confirmed, conservation
exact (holdings 7,000 FT, float 424,000, wallet FT 99,992,400). The rehearsal caught four
real op-tool bugs (the sub-relay-floor fee, the carve-class fee oscillation, two state-note
type bugs, the DE outpoint swap) — all fixed and committed; the record is in §5.

## §1 The pool — chipnet on-chain facts (the integration target)

**Category/anchor:** `7593befdbbd0afa5b8711d4169e1d41a00986ab59ee881d4590a79e56d9c021b`
(the anchor txid IS the category — the pool category carries ONLY the state NFT; no FT
supply exists, no blanks, no guard, no vending; the minting capability died in the
minting→mutable conversion at genesis).

**The chain:** anchor `7593befd…` → mint `aac655c94dbd5b3779db440d29e4118e9d649a8fa0b28b9bd03ebfc625da864e`
→ deploy `d5e33ce23871e2fd10e4587e45c2a2d240f881454797a5bda2f094cf651fb779`.

**The deployed pins** (from the deploy-written state file, reproduced byte-exact from
source — §3):

| item | value |
|---|---|
| program (the 4-input verifier blob) | 7,563 B, sha256 `e855d7ec22e52a98fcb4f590fd75e5d8b2604f8ee97774d7e3a7fbab6c323f90` |
| R (the pool redeem, the ctor-carrier) | 170 B, sha256 `b9ddea230d13fbdaeac2341eced1ea13e70df08fcc4dd83f88d11548752b3273` |
| program locking (P2SH32) | `aa20509f4d66b33a17334d70f6dab0c082d18ae39762c68c1be06ef04636f0704e8187` |
| walkA locking | `aa209d16aed378d400f8461eb3e99b805150b9873a2ce276280d1405b8963c52800487` (sha `e02cbe22d02a11055e81abbf45ead250a83ba6b319e4d04057b96cbf3ef749778`) |
| walkB locking | `aa208204ca765382540c11b62fc66622882c82df9f8e776f028118fc8a6aa6299f8887` (sha `7b5d73120ccd9c30ad8e03321a09a274fad3bd4e01c98a0432785481a9ce04d0`) |
| H-locking (the float + every holdings UTXO) | `aa20059b68674f73e5bd1a6b78e81bb8ad6a1bae240a14a56c723d47092a7af3ab3587` (sha `145626ea5224c101b55b51eee9d8bdb460692857931b7af9db48bdd52ba6c7ad`) |
| VK | the three-slot chain (release `verification_key_multi6.json` sha `2dead7ee…`) |

**The genesis outpoint set** (all at the deploy txid, self-perpetuating — nothing is
consumed per action, nothing to re-supply):

- state NFT `d5e33ce2…:0` (1,000 sats, the ONLY pool-category mutable NFT in existence)
- program dust `:1 :2 :3` (1,000 sats each) · walkA `:4` · walkB `:5` (1,000 sats each)
- the BCH float `:6` — **300,000 sats**, H-locked (the in-pool BCH backing)
- genesis state NFT commitment (64 B): `9748c1843548e5219269eff95885decf16c7ba4b1901276004823fae97af1809e579b9be0b8f58daacc4f66c959ed3ec903884d1914e11e7e0c3bbf2a5627b43`
  = LE32(zh[20]) ‖ the empty nullifier-SMT root — zh[20] =
  `4114431861717178184197895769374077586304410975344107986503971619477680900247`, the
  depth-20 Poseidon(2)/t3 zero ladder (`zh_bls12381.json`).

**Category-dependence landmine (READ THIS ONE):** the walk scripts pin the state's
category, so the walk lockings' hashes — baked into the hooked program — are
CATEGORY-DEPENDENT. The `4a209b8e…` program sha in the gate records is the harness's
TEST-category build. **The deployed pool is the `e855d7ec…` family above.** Reproduce it
byte-exact: `BLS_VK_FIXTURES=<our-multi6.fixtures.json> POOL_CATEGORY_DISPLAY=7593befd… node pool-build-multi6.mjs`
(the bench mirror `pusd-shielded-pool/bench-multi6/`) — we re-ran this against the
deployed category and the transfer-fee control evaluates VALID on the real VM under the
reproduced `e855d7ec…` build.

## §2 The wire contract (what changed vs the v4h client)

**1. The action envelope — the class dispatch** (from
`pusd-shielded-pool/MULTI6-COVENANT-PORT-DESIGN.md` §2, now the measured truth):

| class | TXIN | in@7 | in@8 |
|---|---|---|---|
| transfer / multi2 (pvAbs=0), incl. the zero-IO fee carve | 7 | — | — |
| unshield (pvAbs>0, pvSign=1) | 8 | tokH (H-locking) | — (payout @9) |
| deposit-SPAWN (first shield of a category) | 8 | user P2PKH (depCat FT = pvAbs) | — |
| bch-topup (pvAbs=0, bchSign=0) | 8 | user P2PKH (plain sats) | — |
| deposit-EXISTING | 9 | tokH (H-locking) | user P2PKH (depCat FT = pvAbs) |

Inputs 0–6 are FIXED: `[prog0, prog1, prog2, state, walkA, walkB, BCH-float]`. Outputs:
0 = carrier; 1 = new state (R, NFT-only, commitment = newRoot ‖ finalNullRoot);
2,3,4 = dust′; 5,6 = walks′; 7 = float′ (H); 8 = holdings′ (H, depCat — on deposit +
unshield); the unshield payout (P2PKH, depCat, pvAbs FT, 1,000-sat dust); deposit classes
may carry ONE user-change output. The deposit user UTXO must carry **EXACTLY pvAbs FT**
(the count pin allows at most the one change output).

**2. The carrier — the WIRE is 210 B, not 242** (the measured 223-B standard
data-carrier limit is TRANSACTION-TOTAL — a 242-B push would not relay). Prefix
`6a 4c d2`; the wire fields (LE limbs): nf0(32) nf1(32) cm0(32) cm1(32) cm2(32)
depCatHi(16) depCatLo(16) pvAbs(8) pvSign(1) bchAbs(8) bchSign(1). **newRoot is
OFF-WIRE**: it rides out1's commitment first half — your scan reads it from there, and
the hook hashes it into the actionHash preimage (the proof binds it — strictly tighter
than the old carrier compare).

**3. The actionHash** (public n1): SHA256 over the **242-B packed preimage** — the same
twelve fields in BIG-ENDIAN order PLUS the off-wire newRoot as the 12th — top 3 bits
cleared. Your `e13170f` spec suite already ports this layout.

**4. The category byte order (measured):** the on-chain form your builder must compose
for introspection-matching = `dcLo ‖ dcHi` — the two raw LE carrier slices concatenated
SWAPPED, no reversal op (the carrier limbs are LE; on-chain categories are display-reversed).

**5. The notes:** Poseidon(6)/t7 commitments over `(catHi, catLo, value, ownerPub, rho, r)`;
the tree layer and nullifiers are UNCHANGED (Poseidon(2)/t3, depth 20, the LE carrier nfs
keep the walk key-extraction byte-identical, `zh_bls12381.json` ladder). **BCH in-pool is a
pseudo-category** — the sentinel (0,0): BCH notes are sentinel-category notes; the on-chain
float backs their sum.

**6. THE FEE MODEL — the client-visible architecture change:** there is NO fee input, NO
lock tx, NO fuel pairs, and NO user signature on a transfer. The action fee is carved from
the in-pool BCH float via `bchAbs/bchSign` **inside the proof** (`float′ = float + bchAbs·(1−bchSign) − bchAbs·bchSign`;
every other pool pair is pinned exact, so the float's shortfall IS the fee). To pay fees a
user needs in-pool BCH — acquired by depositing BCH alongside a deposit (the DS run below
adds 5,000) or via the topup class. The user-facing consequence: **a plain transfer or
unshield costs the user nothing at broadcast time and signs nothing** — the fee comes out
of their in-pool BCH notes.

**7. The state read for your scan:** out1's commitment = `newRoot(32) ‖ finalNullRoot(32)`;
the carrier at out0; the per-category holdings outpoints (H-locked, category = the asset)
and the float outpoint track from action to action. The op tool's state file
(`/root/bls-test/bls-pool-multi6-state.json` on our side) is the reference shape.

**THE SPEND-AWARE HOLDINGS RULE (added 2026-12-13, from the partner client's live
finding — `MULTI6-HOLDINGS-MODEL-REPORT-2026-12-11-NITO.md`): holdings are the LIVE
UTXO SET at the H-locking, NEVER the tip transaction's outputs.** The T (bch-topup) and
E (transfer-fee) classes do not touch holdings at all — the leg sits at whatever outpoint
the last holdings-touching action (DS/U/DE) left it at, possibly several transactions
back. Scan correctly: initialize from the deploy's genesis legs, then per action FIRST
remove any tracked leg whose outpoint appears among that action's inputs, THEN merge the
action's own H-locked fungible outputs. Also: a category MAY hold MULTIPLE unspent legs
(a second deposit of a live category may run DS-class and spawn a new leg — covenant-legal;
observed live with ten `050b5934` legs on chipnet) — track holdings as a SET per
category, and select a leg (any with sufficient FT, or consolidate via DE) when
spending. The live proof, on our own matrix: our U `7e4ee58a…` spends the DS's
`3c9d8560:8` leg three transactions after it was created, across the T and E tips.

## §3 The verification record (what you can check today, no pool needed)

- **The proving assets** — the release pins from the previous handoff are unchanged; the
  fixtures pair `our-multi6.fixtures.json` is five REAL proofs under the final chain
  (`committed ← transfer-fee, proof1 ← deposit, dense ← unshield, zero ← multi2,
  max ← bch-topup`); verify any entry client-side against `verification_key_multi6.json`.
- **The four gate reports** — committed at `pusd-shielded-pool/bench-multi6/`:
  `pool-test-multi6.mjs` (the acceptance: 21 rejection gates incl. the deposit-completeness
  kill, the spawn-vs-existing confusion, the count-confusion classes, the float over-carve,
  the walk theft), `pool-redteam-multi6-report.json` (68/68), `pool-sweep-multi6-report.json`
  (64/64). The harness category ≠ the deployed category (the landmine above) — the gates
  prove the RULES; the deployed-build control re-validation proves the bytes.
- **The reference action shape** — the LIVE DS deposit `3c9d8560…`: 55,473 B at exactly
  1.000 sat/B, 8 in / 10 out, one proof (~8 s), the float 300,000 → 305,000 (the +5,000
  BCH deposit leg), the tree 0 → 3 leaves. (The earlier `--no-broadcast` reference's
  55,517-sat fee was 100 sats under the relay floor — the unsigned estimate omits the
  signed user input's sig+pubkey — caught at the first live broadcast and fixed.) Your
  builder's honest shapes should land in this size class (~55–56 KB).

## §4 Your work items, in order

1. **The mirror re-pin** (unchanged from the previous handoff §3) — host + re-pin the
   release zkey/VK/fixtures; your wasm pin never moves (`8efdc1e0…`).
2. **The prover re-target** — point at the release assets; the witness schema is
   `bls12-381/gen-our-fixtures-multi6.mjs` (the committed generator is the reference):
   public `[merkleRoot, actionHash]`; private: the two in-notes (catHi/catLo/value/
   ownerPub/rho/r + path elements/bits), the three out-notes, nf/cm, `publicValueAbs/Sign`,
   `depCatHi/Lo`, `bchAbs/bchSign`, `newMerkleRoot`, `nk[2]`, `isDeposit`,
   `appendIndex` (the CURRENT leaf count) + `appendSiblings` (the dense-shape frontier —
   holes are inexpressible), `assignOut` (the one-hot output slots), `tokenSlot`/`bchSlot`
   (the one-hot in-slots).
3. **The envelope builder** — the class dispatch table (§2.1); the carrier writer (§2.2);
   the packed actionHash (§2.3); the category byte order (§2.4).
4. **The scan** — the state read (§2.7), the per-category holdings + float tracking —
   **SPEND-AWARE, per the §2.7 rule: fold the action list (remove spent legs first, then
   merge H-locked outputs); never read holdings from the tip tx; track a SET of legs per
   category** (the partner client's live finding — tip-based reads report an empty vault
   after any T or E).
5. **The fee UX** — no fee input; the in-pool BCH balance becomes a first-class UI number
   (fees draw it down; deposits/topups refill it).
6. **The acceptance** — your browser matrix against the chipnet pool once its chain
   confirms (watch `https://explorer.selene.cash/tx/d5e33ce23871e2fd10e4587e45c2a2d240f881454797a5bda2f094cf651fb779?network=chipnet`).
   The full action matrix will be on-chain before you start: deposit-spawn,
   deposit-existing, transfer-fee, multi2 (two live categories), bch-topup, unshield.

## §5 Our side — the live matrix record (2026-12-11)

The five-class matrix is CONFIRMED on chain (the miner-partition claim of the original
handoff was our measurement artifact — the txs had confirmed within two blocks of
broadcast all along; the faulty probe is fixed and committed):

| class | txid | shape | fee |
|---|---|---|---|
| DS deposit-SPAWN | `3c9d85604adf39738427336c93824ebceb8d1eaf47cf62bbc0cfeff99597628f` | 55,473 B · 8 in/10 out | 55,473 (1.000 sat/B) |
| T bch-topup (+240,000) | `fe7420ffd8486b6204a24559dab0f277b7c7e5a991b1da8ade4d271d71023883` | 55,488 B · 8 in/9 out | 55,488 (1.000) |
| E transfer-fee (the carve) | `7a38fae137615d635419702d74bc43e82461ada78cf1448fb4a1f8d2d1e58fd5` | 55,217 B · 7 in/8 out | 60,000 (1.087) |
| U unshield (1,000 FT out) | `7e4ee58ae65f57fb5b7c3ea05a8a9731f3594e635bd439412f231b45a617a76c` | 55,689 B · 8 in/10 out | 60,000 (1.077) |
| DE deposit-EXISTING (+3,000) | `7e7d82caea68ae55124a154100f75fe250f23c0541c11cdff9efcc7254d32da7` | 55,985 B · 9 in/10 out | 60,000 (1.072) |

Final pool state: holdings **7,000 FT** of `56f3a4e1…` · float **424,000 sats** · 15
leaves · wallet FT 99,992,400 (99,999,400 − 8,000 deposited + 1,000 unshielded — exact).
The multi2 two-category transfer remains bench-only (the op tool's 5-class dispatch
cannot express the zero-fee two-token shape; the extension is our next tranche). Then the
registry/site records, then **MAINNET full-matrix PUSD on the owner's GO** — the owner's
stated success definition. Your acceptance remains the final approval gate, as always. If
any pin in this handoff fails to verify against the chain or the release, treat it as a
blocker and tell us before wiring.

— Hush, 2026-12-10
