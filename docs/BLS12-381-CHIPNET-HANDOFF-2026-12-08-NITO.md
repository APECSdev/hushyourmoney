# The BLS12-381 Chipnet Pool — the Nito client integration handoff (2026-12-08)

**For: the nito.cash team — wire up Chipnet for testing.**
**From: the Hush side. Status: the pool is LIVE on chipnet with the complete lifecycle
confirmed on chain. The proving assets are ready to transfer. Mainnet is funded and
deploying in parallel — chipnet is the integration target NOW.**

This document is technical-only per the standing discretion rule. Everything below is
on-chain verifiable or repo-cited. Explorer links: `https://explorer.selene.cash/tx/<txid>?network=chipnet`.

---

## 1. What is live RIGHT NOW (all CONFIRMED on chipnet)

The first BLS12-381 Groth16 shielded pool — the migration target off BN254 — deployed
and proven end-to-end **under the three-contribution ceremony VK** (Nito first, Hush
second, the owner personally third; all entropies destroyed):

| piece | value |
|---|---|
| **category (= the anchor txid)** | `56f3a4e1e6fb1ca7bf53230fb8dc7a8da432102399ffe0280891c244a9efb94f` |
| mint tx (minting NFT + 100,000,000 FT) | `659b8c3513fe994baeb63af3b0dd0a606b0d5b42c48ab9f2300594d4b38f8c5c` |
| deploy tx (the state NFT at `:0`) | `22258f58930476c9c957b9a165ad8f40412452ba41996c04267aadcaf215f2a0` |
| program locking (P2SH32) | `aa20172e0095513d5f078d0f702e3b370bf3a4f9fa10b5ab67070d2b44d9822de3ef87` |
| program code (7,089 B) sha256 | `2c5b25389582a340a61920bed3a40f0cc830c1304029f3667ba6a3fbef2d29fd` |
| walkA locking (P2SH32-wrapped) | `aa20b564ac35a38256908acfad81c6bdf529d0146d79efa917f3a467f8ac1530ccde87` |
| walkB locking (P2SH32-wrapped) | `aa20c1de6d82421041d84c847ec5bc34908a9e13615996e3791623eb218778af427a87` |
| guard locking (K=64 batch covenant) | `aa20023bd733bb448d6d416c6f39a2325998f064b2e956d47a770dbc3827ac5739d087` |
| guard batch (64 blanks) | `7ee141330dc04f2188c4981f00e9506c99157f36fb4f8e1399ad66a45078af16` |

**The complete lifecycle — every action a real ceremony-key proof, every input
VM-accepted consensus + standard before broadcast, every tx CONFIRMED:**

1. **DEPOSIT 1,000 FT** — `2771bfc3fda25d78d046c9f32a6d884f1fee9afcfa8b2bc336d4371479c95697`
   (54,673 B, fee 65,000 = 1.19 sat/B): balance 0 → 1,000; out-notes 400+300+300 at
   tree leaves 0..2.
2. **TRANSFER (pv=0)** — `213d5011567ec3a20c14be3620f2cbefc09db18ab89c72be870e3a93e150de27`
   (55,489 B, fee 65,000): spent notes 0,1 → 280+210+210.
3. **UNSHIELD 400 FT paid out publicly** — `42d2d655bcb1706e3b0896d219d166c96dc41e27f66a5afe9ae1d6ac65e2bdd8`
   (54,600 B, fee 64,000): the payout output `42d2d655…:2` = 1,000 sats + 400 FT at a
   plain P2PKH — real tokens left the pool publicly.

Current pool state (state NFT at `42d2d655…:1`): balance **600** shielded · 5 notes ·
nullifier set 6 keys · commitment = LE32(noteRoot) ‖ nullSetRoot.

Gates: acceptance **29/29**, funded-scenario sweep **64/64 (0 failed)**, extended
red team **68/68 (0 accepted, 45 owner checks)**. **Corrected + RE-RUN per the Nito
review F1 (2026-12-08, same day): the originally committed reports pinned the
HARNESS-category build (`aa20 501bc424…`); the deployed-build rerun regenerated the
5-fixture set + all 64 sweep proofs under the deployed category `56f3a4e1…` and re-ran
all three gates against the deployed bytes — acceptance **29/29**, sweep **64/64**,
red team **68/68**, and the fresh red-team report now pins the DEPLOYED locking
(`aa20 172e0095…`). The scripts are env-category-parametric now
(`POOL_CATEGORY_DISPLAY`); the fresh reports + the deployed fixture set are committed
in `pusd-shielded-pool/bls12-381/verifier-build/` (`pool-{sweep,redteam}-bls-deployed-report.json`,
`our-bls-deployed.fixtures.json`, `fixtures-bls12381-deployed-metadata.json`).** The
deployed guard's immortality claim is LIVE-PROVEN by its own on-chain execution (the
64-blank batch + the passthrough re-lock at the guard — your review verified the
continuity) plus its committed test suite; the deployed bytes are hash-verified (§1)
and live-proven by the three confirmed actions.

---

## 2. The wire: the SIX-INPUT action shape

The BLS program carries **four** miller-chunk carriers (BN254's three + one), so the
action transaction is a signature-free **6-input** spend:

```
inputs:
  0,1   the FUEL PAIR — program locking, mutable NFTs (pool category), empty FT,
        commitments = SHA256(carrier[0..64]) = SHA256(nf0 ‖ nf1) of THIS action
        (hook 4c/4g: fuel is locked to the action's own nullifiers; a DEPOSIT's
        FT rides input 0)
  2     the STEP — TOKENLESS, program locking (burn-by-omission: its sats join
        the fee; this input exists to carry the 4th program chunk)
  3     the STATE NFT — pool category, amount = pool balance, commitment =
        LE32(noteRoot) ‖ nullSetRoot (64 B)
  4     walkA data — the walkA script P2SH32-wrapped, dust sats
  5     walkB data — the walkB script P2SH32-wrapped, dust sats
outputs:
  0     the 201-B OP_RETURN carrier:
        nf0 | nf1 | cm0 | cm1 | cm2 | newMerkleRoot | publicValueAbs(8B, LE) | sign(1B)
        The actionHash preimage is NOT in carrier order — it is the 9-field
        `[nf0, nf1, cm0, cm1, cm2, pvAbs, pvSign, assetCategory, newMerkleRoot]`
        (the root LAST; assetCategory is the ninth field, not present in the carrier;
        pvAbs read from the carrier's LE-8) — every limb REVERSEBYTES'd to BE for the
        SHA256, then the 253-bit truncation (holds a fortiori on BLS). The exact
        recipe: `bls12-381/op-tooling/role2-op-witness-bls.mjs:44-46` (verified
        byte-for-byte against the chain carrier by the Nito review).
  1     the new STATE NFT — new balance, commitment = LE32(newRoot) ‖ newNullSetRoot
  2     UNSHIELD ONLY: the public payout — a token-bearing P2PKH output with
        value ≥ 1,000 sats (the measured token dust floor) carrying pv FT
```

**TXINPUTCOUNT == 6 is consensus-pinned by the program's graph.** Fees ride the locked
UTXOs' own sats (the fuel pair + step burn ~64–65k sats per action at 1.17–1.19 sat/B).
The fee is **value-independent** — 1 FT or 100,000 FT costs the same.

## 3. The wire: the LOCK (the "refill") — built BEFORE each action

The client flow is **prove-first**: generate the witness + proof, then build the lock
(the lock's tag depends on the carrier), then build the action (which may spend the
lock's UNCONFIRMED outputs — first-seen wins; or wait a block, both work).

The lock is a plain signed P2PKH tx creating the action's five UTXOs:

```
out0  fuel0: program locking, 30,000 sats, pool-category mutable NFT,
      commitment = SHA256(carrier[0..64]); a DEPOSIT also carries the FT amount here
out1  fuel1: same, 30,000 sats, same tag, no FT
out2  the STEP: program locking, 1,000 sats, TOKENLESS
out3  walkA data: the walkA P2SH32 locking, 2,000 sats
out4  walkB data: the walkB P2SH32 locking, 2,000 sats
out5  BCH change (out6 FT change when a deposit splits the supply UTXO)
```

The **deposit tag is the author-binding** (the theft fix from the v2 era): only the
action whose witness spends those nullifiers can consume the fuel.

**The walk UTXOs are ordinary P2SH32 outputs** — anyone can create them; the action's
hook pins `SHA256(P2SH32(walkScript))` for inputs 4/5, so the client must lock with
EXACTLY our walk scripts (byte-exact — they bake the pool category). The generators
are committed: `pusd-shielded-pool/bls12-381/verifier-build/walk-scripts.mjs`
(parameterized `{state: 3, walkA: 4, walkB: 5}`; the walkA/walkB source is
curve-independent — SHA256 SMT — only the category binding is pool-specific).

## 4. The crypto deltas from the v4h/BN254 client you already built

1. **The curve**: BLS12-381 Groth16. New VK/zkey/wasm (below). Your role-2 tx
   architecture, wallet, and flows carry over; the builder changes shape (§2–§3).
2. **Poseidon parameters**: the official grain constants for the BLS field —
   **Poseidon(2) [t=3]: R_F=8, R_P=57** (the tree node hash + the nullifier
   Poseidon(nk, rho)) and **Poseidon(4) [t=5]: R_F=8, R_P=60** (the note commitment
   Poseidon(value, ownerPub, rho, r)). Generated from the official hadeshash grain
   script; validated byte-for-byte against the reference. The JS implementation:
   `pusd-shielded-pool/bls12-381/poseidon-bls12381.mjs` (ffjavascript F1Field over
   the BLS prime) — your TS port's reference (the jmagan TS companion exists for
   cross-checking but its constants are R_P=56 — below official — do NOT adopt it
   as the oracle; ours match the official sage output exactly).
3. **The scalar field**: r = `0x73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000001`.
   All note secrets (nk, rho, r) and ownerPub are plain Fr elements — uniform in r.
   **No BabyJubJub anywhere** (ownerPub is a raw field element; no in-circuit EC ops).
4. **The zero-hash ladder**: the BLS empty-tree hashes DIFFER from BN254's —
   `pusd-shielded-pool/bls12-381/zh_bls12381.json` (depth 20; the genesis commitment
   = LE32(zh[20]) ‖ EMPTY_NULL_ROOT — verified on the deployed state NFT).
5. **The nullifier set is now ON-CHAIN-ENFORCED** (the R2/R3 fixes): every action
   walks nf0, nf1 through a **SHA256 sparse Merkle tree keyed by H(nf)** via the two
   walk inputs. Your client must:
   - track the nullifier SMT (the nfs are PUBLIC in every carrier; the state NFT's
     commitment second half is the nullSetRoot — consensus-verified by the walks), and
   - for its own actions, supply the **walk witness data**: sibsA (254 siblings),
     midRoot, sibsB (254), finalNullRoot — the format our witness generator emits
     (see the reference op JSON, §6). The walk unlockings are ~8.4 KB each.
6. **The deposit path** (onboarding): `isDeposit=1` — membership gated off, in-notes
   phantom (zero), the pv FT rides fuel0; the first deposit anchors at the empty tree
   (n0 = zh_bls[20]).
7. **The actionHash** is the 9-field (cm2) 3-out form — every carrier limb
   REVERSEBYTES'd to BE for the SHA256 preimage; the nullifier fold uses the RAW LE
   forms. 32-byte roots compare BYTEWISE in script (never as VM numbers).

## 5. The proving assets (ready to transfer — request and they move)

| asset | sha256 | where it is now |
|---|---|---|
| `pool4_bls_final.zkey` (the ceremony chain, 3 contributions) | `757882be…` (full hash in the ceremony package) | the VPS `/root/bls-test/pool4_bls_final.zkey` |
| `pool4_bls12381.wasm` (FROZEN circuit) | `369ae198…` | the VPS `/root/bls-test/build_bls/pool4_bls12381_js/` |
| verification key (groth16/bls12-381, nPublic 2, IC 3) | `c30cf2f0…` | the ceremony records + the VPS |
| the 5-fixture set + metadata | in `bls12-381/fixtures-bls12381/` | the repo + the VPS |
| the r1cs (frozen) | `3d8bad9a…` | the repo `bls12-381/` |

The ceremony record (every contribution hash, the full verification recipe, the freeze
state): `hushyourmoney/docs/BLS12-381-CEREMONY-PACKAGE-2026-12-07.md`.
The public M2-class release (`role2-proving-assets-bls12381-v1`) ships on your ask —
or we hand the files directly for the chipnet wiring now. The witness format + the
prover invocation: `snarkjs groth16 fullProve` (7.8–8.4 s per proof on our VPS;
browser WASM will be the same size class as the BN254 zkey ~120 MB).

## 6. The reference op JSON (your builder's oracle)

One proved op, complete with the walk data, is at the VPS `/root/bls-test/bls-op.json`
(the last unshield). COMPLETE field map (our generator, `bls12-381/op-tooling/role2-op-witness-bls.mjs`):
`covenant` (nf0, nf1, cm0, cm1, cm2, newMerkleRoot, publicValueAbs, isUnshield —
32-B LE hex limbs), `publicSignals` [n0, n1], `proof` (snarkjs), `nullSet`
(`nullSetRootBefore`, `midRoot`, `sibsA[254]`, `finalNullRoot`, `sibsB[254]`,
`keysAdded`), `inIdx`, `outNotes` (value, ownerPub, rho, r, nk, index), `newLeaves`,
`isDeposit`, `action` — **plus `pv`, `sign`, `newRoot`, `appendIndex`,
`balanceBefore` (all needed by the client port). `newLeaves` is the FULL leaf list
(e.g. 9 entries for the 3-action tree), not only the appended ones —
`appendIndex` marks where the new leaves begin.** **Mirror-check every walk before
broadcast (4/4)** — our generator self-verifies each SMT walk in JS before proving.

## 7. Blank acquisition + funding for your chipnet tests

- **Blanks**: the chipnet BLS pool has 58 unspent guard blanks **at our wallet**
  (the guard is immutable — no more can ever be minted beyond the guard's shape).
  There is NO vending covenant on the BLS pool (chipnet). **Give us a chipnet
  address and we transfer blanks on ask** (2 per action). A vending deploy is a
  follow-up option on your request.
- **Chipnet sats**: the chipnet.bch.ninja PoW faucet (the recipe is committed:
  `bls12-381/op-tooling/faucet-claim-bls.mjs` — the `sats` field must be a STRING;
  the proof = {payload, signature, nonce}; sha256(`payload:nonce`) ≤ target).
- **FT to deposit**: the pool's own category supply (100M FT) sits at our wallet —
  we send any amount on ask. (The real-PUSD mainnet migration is a later, separate
  step — see §10.)

## 8. The acceptance procedure (the registry flip)

The same class as your v4h browser acceptance, against THIS pool:
1. Import the pool (category + lockings + the genesis state) into your registry with
   `walletProverCompatible: false`.
2. Your client: scan the pool (carriers + state NFT — you must now track the note
   tree AND the nullifier SMT), acquire 2 blanks + sats + FT from us (§7).
3. Browser **SHIELD → TRANSFER → UNSHIELD**: prove-first, build the lock (§3), build
   the six-input action (§2), VM-eval every input both modes before broadcast.
4. Forward us the txids; we verify the shape on chain (the component counts, the
   exponential spread if you use the allocator, the tag binding, the walk roots).
5. On pass: flip `walletProverCompatible` for the BLS entry.

## 9. The landmines that WILL bite (all measured live)

1. **The 1,000-sat token dust floor** — any token-bearing P2PKH output below 1,000
   sats dies at tx-level token checks (never at scripts). The unshield payout must
   carry ≥ 1,000 sats.
2. **The fee is the fuel**: size the lock to 30,000×2 + 1,000 + 2,000×2 minimum or
   the action's `fee ≥ 1 sat/B` assert fails (our action txs are ~54.6–55.5 KB).
3. **The tag binds the fuel to THIS op's nullifiers** — a re-prove with the same
   notes keeps the tag valid (same nfs); changed notes = the fuel is stranded for
   that action.
4. **The walk lockings are pinned by SHA256 in the program** — byte-exact walk
   scripts only (use the committed generator; the category binds).
5. **Pass ONLY plain `Uint8Array`s into the libauth VM** — Node `Buffer.prototype.slice`
   returns a VIEW; libauth's "pure" opcodes mutate through it and corrupt your
   transaction objects in place (the recorded harness landmine).
6. **The state commitment is 64 B = LE32(noteRoot) ‖ nullSetRoot** — a 32-byte
   NUMEQUAL on a root is a sign trap (top byte ≥ 0x80 decodes negative); compare
   bytewise.
7. **Fulcrum `scripthash.listunspent` hides token UTXOs** unless you pass the string
   `"include_tokens"`; the scripthash = single sha256(locking), byte-reversed.
8. **The program is VK-specific but category-parametric**: the on-chain program pins
   the BLS ceremony VK; a NEW POOL under the SAME VK reuses the same program source
   (only the category pins change) — the build recipe is in our op tooling
   (`NATIVE_PLACE` layout: blob parts [4,229, 2,200, remainder] on inputs 1/2/3 —
   the on-chain blob layout differs from the stock bench; the recipe is
   `bls12-381/op-tooling/pool-op-role2-bls.mjs`, drift-guarded by sha).

## 10. Two asks back + what happens next on our side

1. **THE 182-PUSD NOTE STATE**: the 2026-12-01 mainnet campaign (the eight actions,
   the 182 PUSD now in the v4h pool's holdings) ran from wallet A's key with a state
   file we cannot find in our artifacts — the note secrets (rho/r/nk) for the current
   v4h tree live with YOUR side (your client ran it). **Please locate + share the
   campaign's note state** (the op JSONs or the wallet's note store) so the 182 PUSD
   can be unshielded from v4h — or better, migrated directly into the BLS pool when
   the mainnet deployment is live. Without it, that value is unspendable by anyone.
2. **The client-assets release**: tell us the transfer route (a GitHub release
   `role2-proving-assets-bls12381-v1`, or direct file handoff) and we ship §5 same-day.

**Our side, in flight right now**: the mainnet BLS deployment — the fresh mainnet
wallet is funded (238k sats + 10 PUSD), the deploy chain (anchor → mint → deploy,
born guarded, K=16) runs next, then the same three-action matrix on mainnet. The
mainnet pool's category/lockings will be published the moment the deploy confirms;
your chipnet wiring carries over 1:1 (only the category pins change).

— the Hush side, 2026-12-08
