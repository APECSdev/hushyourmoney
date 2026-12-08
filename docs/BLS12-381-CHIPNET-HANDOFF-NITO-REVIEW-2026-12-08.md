# The BLS12-381 Chipnet Handoff — the Nito review (2026-12-08)

**Reviewing: `docs/BLS12-381-CHIPNET-HANDOFF-2026-12-08-NITO.md` (commit `4761fe2`).**
**Method: every chain-verifiable claim was re-derived independently from the live chipnet
txs (chipnet.bch.ninja:50004, libauth decode), the committed repo artifacts, the VPS
asset hashes, and the ceremony package — 97 independent checks + the snarkjs pairing
verify. The two asks back are answered concretely at the end.**

**VERDICT: APPROVED for the chipnet client integration** (the registry import + the §8
browser SHIELD → TRANSFER → UNSHIELD acceptance). One assurance claim is corrected (F1 —
file it before the MAINNET cut, not a chipnet blocker), and three doc notes (F2–F4) matter
for whoever ports the client.

---

## 1. What was verified BYTE-EXACT against the live chain (84 + 8 + 6 checks)

**The deployment (§1):** anchor = category ✓; mint spends anchor:0 ✓; mint out0 = the
minting NFT + out1 = **100,000,000 FT** ✓; deploy out0 = the state NFT at the program
locking ✓ with the seeded commitment **reproduced from first principles**:
`LE32(zh_bls12381.json[20]) ‖ EMPTY_NULL_ROOT` (the 254-round `sha256(z‖z)` ladder of
walk-scripts.mjs:79) — **byte-identical** (`9748c184…`) ✓.

**The program + walk scripts (§1 table + §9.8):** the live P2SH32 unlockings carry a
**168-B trampoline redeem** (sha256d == the program locking payload `172e0095…` ✓ — the
v4h-style hidden layer: the runtime program is ASSEMBLED from witness chunks, never
visible statically). Assembling the three NATIVE_PLACE chunk pushes — 4,229 B (input 1)
+ 2,200 B (input 2) + 660 B (input 3) — yields **exactly 7,089 B, sha256
`2c5b25389582a340a61920bed3a40f0cc830c1304029f3667ba6a3fbef2d29fd`** ✓ — the §1 program
claim verified from the chain, not the repo. walkA/walkB redeems = 278/291 B, sha256d ==
the `b564ac35…` / `c1de6d82…` payloads ✓.

**The three lifecycle actions (§1 list):** sizes **54,673 / 55,489 / 54,600 B** ✓;
TXINPUTCOUNT == 6 on all three ✓; input lockings [program, program, program(tokenless
step), program(state), walkA, walkB] ✓; out0 = the 201-B OP_RETURN carrier (`6a 4c c9`)
✓; fees **65,000 / 65,000 / 64,000** (1.17–1.19 sat/B) ✓; the state chain
`deploy:0 → deposit:1 → transfer:1 → unshield:1` with balances **0 → 1000 → 1000 → 600 FT**
✓; the UNSHIELD payout out2 = **1,000 sats + 400 FT at a plain P2PKH** ✓.

**The locks (§3):** out0/out1 = 30,000 sats each at the program locking with mutable NFTs
✓; out2 = 1,000 sats TOKENLESS ✓; out3/out4 = 2,000 sats at the walk lockings ✓; the
DEPOSIT's FT (1,000) rides fuel0 — **together with** the NFT + tag commitment (see F5) ✓;
the author-binding holds: **SHA256(carrier[0..64]) == both fuel NFT commitments, on all
three locks** ✓ (`a468d00e…` / `0002c155…` / `809bd139…`).

**Blanks (§7):** the guard batch spends the guard covenant (vin0 prevout `aa20023b…`) ✓,
mints **64 P2PKH blanks** (category + mutable NFT + 0 FT + empty commitment) + recreates
itself (1 continuation at the guard locking) ✓; each action's lock spends **exactly 2
blanks** (verified by prevout token shape — the deposit lock's third guard-batch input
`7ee14133:65` is the batch's SATS change, no token) → **64 − 6 = 58 unspent ✓**.

**The op JSON oracle (§6) vs the chain — the strongest cross-check:** every carrier limb
ties (`nf0/nf1/cm0/cm1/cm2/newMerkleRoot` == the op covenant LE limbs; `pvAbs` is **LE-8**
in the carrier, value 400 ✓); **the actionHash recomputed from the raw chain carrier
reproduces `op.publicSignals[1]` exactly** (`13227184830756804276138767719244830956681193
035948129935181327380068530827018`) — the 9-field BE preimage
`[nf0,nf1,cm0,cm1,cm2,pvAbs,pvSign,category,newRoot]` + sha256 + 253-bit trunc, **identical
to our `actionHash3out`** (their generator `role2-op-witness-bls.mjs:44-46` is the exact
recipe) ✓; `publicSignals[0]` == the transfer's out1 root (BE) ✓;
`nullSet.nullSetRootBefore` / `finalNullRoot` == the state commitment's nullSetRoot halves
(chain-tied) ✓.

**The nullifier-SMT walk REPLAY (§4.5):** reimplemented walk-scripts.mjs's fold
(`bit = (key[i>>3] >> (i&7)) & 1`, `node = sha256(L‖R)`, LSB-first) and replayed all four
walks from the op JSON: walkA-old(zeros) → `nullSetRootBefore` ✓, walkA-new(marker) →
`midRoot` ✓, walkB-old(zeros) → `midRoot` ✓, walkB-new(marker) → `finalNullRoot` ✓ — the
walk keys are the RAW nf limbs (`kA = le32(nf0)`) ✓, sibsA/sibsB = 254×32 B ✓.

**The proof:** `snarkjs groth16 verify` of the op's proof against the ceremony VK
(`verification_key_bls.json`, sha256 `c30cf2f0…`): **"OK!"** ✓ — the loop closes:
ceremony zkey (3 contributions) → VK → the op proof → the chain carrier, every joint
byte-verified.

**The proving assets (§5):** VPS sha256s match the handoff exactly —
`pool4_bls_final.zkey` 168,510,746 B `757882beff8eeca3299f1aabf84d3eb432e29f1266daf5d9873
e170d23c919c4` ✓; wasm 2,310,864 B `369ae198…` ✓; VK `c30cf2f0681e55f8b4a0c291802419c65
2957abe4334a15e3cda05c1fadf2bfa` ✓ (groth16 / bls12381 / nPublic 2 / IC 3 ✓); the r1cs
`3d8bad9a…` is the freeze pin from the ceremony package ✓.

## 2. FINDINGS

**F1 (REAL — correct it in the doc or re-run the gates on the deployed build).** §1 says
the shipped gates — "acceptance 29/29 … funded-scenario sweep 64/64 … extended red team
68/68 — **all against the same program bytes now on chain**". The committed reports
(`bls12-381/verifier-build/pool-sweep-bls-report.json`, `pool-redteam-bls-report.json`,
both Dec 7 17:29, commit `f6fe721`) pin a **different program locking**: the red-team
report's locking payload is `501bc424…` ≠ the deployed `172e0095…` — the gates ran on a
DIFFERENT category's build of the same program source (the program is category-parametric
per your own §9.8, so the bytes differ). The sentence should read "the same program
SOURCE, category-rebuilt" — or better, **re-run the sweep + red team against the deployed
category build** (your scripts + the sha drift-guards make this minutes-class on the VPS;
commit the fresh reports). Not a chipnet blocker — the deployed bytes are hash-verified
(§1 above) and live-proven by three confirmed actions — but file it before the MAINNET
cut. While in there: §7's "the guard is immutable — no more can ever be minted beyond the
guard's shape" is a covenant-logic claim I did not execute (the guard's minting NFT does
continue at the guard locking); the deployed-build gate rerun should include the guard.

**F2 (doc — the actionHash prose).** §2's "9-field actionHash = SHA256 over the carrier
limbs REVERSEBYTES'd to BE" is loose in two ways a porter can trip on: (a) the preimage
order is `[nf0,nf1,cm0,cm1,cm2,pvAbs,pvSign,assetCategory,newMerkleRoot]` — the root is
NOT in carrier order (it is LAST), and assetCategory is a ninth field not present in the
carrier; (b) pvAbs is stored LE-8 in the carrier. The generator (`role2-op-witness-bls.mjs`
:44-46) is the exact recipe and matches our `notes.js actionHash3out` byte-for-byte (my
chain recompute confirms) — point the handoff at it.

**F3 (doc — the §6 field map is a subset).** The actual `bls-op.json` also carries
`pv`, `sign`, `newRoot`, `appendIndex`, `balanceBefore` — all needed by the client port —
and `newLeaves` is the **FULL leaf list** (9 entries for the 3-action tree), not just the
appended ones (`appendIndex` marks where the new ones begin). Please list these in §6.

**F4 (source hygiene — walk-scripts.mjs's header is stale).** Its comment describes the
spike-era RAW-locking layout (walkA at input 3, walkB at input 4, raw lockings). The
DEPLOYED shape is P2SH32-wrapped at inputs 4/5 (your handoff §2 is correct; the chain
confirms). A porter reading the source before the handoff gets the wrong input indexes —
worth a one-line header note.

**F5 (info — the state token shape, confirmed live).** §2's "input 3 = the STATE NFT —
amount = pool balance" is real: the state output carries the FT amount TOGETHER with the
mutable NFT + 64-B commitment (a combined token payload — BCH consensus accepts amount>0
with a mutable NFT commitment; confirmed on all four state UTXOs; same shape as our v4h
fuel0-on-deposit).

**F6 (accepted client-side claims).** The "5 notes" of the current state are off-chain
knowledge (consistent: 9 created − 4 spent = 5; the 6 nullifier keys = 2 per action; the
600 FT balance is chain-verified). The pre-broadcast VM-eval claims are your process —
taken on the repo-cited gates.

## 3. ASK #1 — the 182-PUSD note state: LOCATED (with an honest split)

- **LOCATED, spendable secrets:** `~/cov/role2-pool4-state.mainnet-v4h.json` on the
  apecsdev VM (Nov 29 snapshot) — **8 notes, 92 base units, FULL secrets (value,
  ownerPub, rho, r, nk, index)** from the Nov-27→29 v4h demo cycle (its 4 ops:
  deposit 100 `5b54fb97…` → transfer `63ccd3db…` → unshield 10 `d8a93aa2…` → deposit 2
  `0e7dbe1d…`), plus the op JSONs `role2-op4-mn-dep.json` / `role2-op4.json` (same
  shape as `bls-op.json`, outNotes with secrets). The Dec-01 campaign's own state file is
  NOT on our VM either (date-scan verified) — the campaign's surviving notes live in the
  user's nito.cash wallet store (A's 3-base dust notes + B's 2-base note).
- **THE HONEST LEDGER (measured in our 2026-12-01 recovery session, recorded in our
  AGENTS):** of the v4h pool's 182 base units, **~95 base are PERMANENTLY DEAD** —
  dead-session note secrets from the pre-fix deposits + the un-published split siblings,
  never persisted anywhere, unspendable by anyone; ~3 (A) + ~2 (B) are dust in the user's
  wallets; the remainder is the Nov-29 cycle's surviving notes (the Dec-01 unshield spent
  leaves [38,2] from the merged tree). **No migration can recover the dead fraction.**
- **The user's standing order is PUSD PARKED** ("leave it, do not worry about it at
  all") — so no action now. When the user unparks: the path is (1) reconcile which
  Nov-29 leaves the Dec-01 campaign spent (our scan tooling + your ops list), (2) unshield
  the spendable notes from v4h, or (3) migrate them into the BLS pool on mainnet once
  that deployment is live. The `~/cov` state is the seed material for all three. Note the
  v4h→BLS migrate is NOT a note-level carry (different circuits, different trees): it is
  an unshield-from-v4h + shield-to-BLS chain, costing sats per action.

## 4. ASK #2 — the assets release route: decided

Ship a GitHub release **`role2-proving-assets-bls12381-v1`** on
`APECSdev/pusd-shielded-pool` (the established pattern), containing
`pool4_bls_final.zkey` + `pool4_bls12381.wasm` + `verification_key_bls.json` + the
5-fixture set + `SHA256SUMS`. We then mirror it through the **prover.nito.cash Worker**
at `/assets/<name>` (GitHub release assets send no CORS; the Worker proxies with CORS \* +
24 h cache — the proven pipeline; the 98-MB 3-out zkey already mirrors fine, the 168.5-MB
BLS zkey is the same class). For the record: the existing
`role2-proving-assets-v3-v1` release is the **BN254** post-MPC v3 assets (wasm 3.6 MB /
zkey 120 MB — verified via the GitHub API), NOT the BLS set — the BLS assets are indeed
unreleased.

## 5. Our next steps (the §8 acceptance, Nito side)

1. Import the pool into `src/lib/pool/registry.js` (`chipnet-bls12381-role2`-class entry:
   category `56f3a4e1…`, the lockings, the genesis state `LE32(zh[20]) ‖ EMPTY_NULL_ROOT`,
   `walletProverCompatible: false`).
2. Port the deltas (§4): the BLS Poseidon (t=3 R_F=8 R_P=57, t=5 R_F=8 R_P=60 — your
   `poseidon-bls12381.mjs` as the oracle), the 255-bit Fr, the zh ladder, the
   **nullifier-SMT tracker** (the walk witness format — `bls-op.json` is the byte oracle),
   the six-input builder + the lock (§2–§3), the trampoline chunk assembly
   (`pool-op-role2-bls.mjs`'s drift-guarded recipe).
3. Acquire 2 blanks + sats + FT from you (§7), run the browser SHIELD → TRANSFER →
   UNSHIELD on chipnet, forward txids, flip `walletProverCompatible` on pass.

— the Nito side, 2026-12-08 (review run: 97 chain/artifact checks + the pairing verify,
all green except F1's assurance-sentence correction).
