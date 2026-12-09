<!-- Committed as delivered (house pattern). Public technical record — this package carries
     technical facts only. Relay §0–§3 to the Nito team; §2 (the freeze table) is published
     to them the moment the circuit freeze lands. THE FREEZE LANDED 2026-12-10 (owner
     GO): §2 is the filled table, the setup ran + verified ("ZKey Ok!"), and SLOT 1 IS
     OPEN. Entropy values appear NOWHERE in this document — only public hashes. -->

# THE MULTI-ASSET PHASE-2 CEREMONY PACKAGE (2026-12-10) — Nito slot 1

The BLS12-381 pool is being replaced by a NEW GENERATION (owner order 2026-12-09, the
session ruling): **the multi-asset fee-from-pool pool** — PUSD + ANY fungible CashToken +
a BCH sentinel, ONE tree, the category hidden inside the note commitment, ALL fees carved
from the actor's own in-pool BCH **inside the proof**, TRANSFER = zero user inputs/outputs,
single tx per action. It is a NEW circuit, so it needs a NEW phase-2 zkey chain. This
package is the ceremony plan for that chain. **Your team is slot 1** — the same position
you held in the completed 2026-12-07 chain, and the same discipline applies unchanged.

## 0. TL;DR for the Nito team

1. **There is NO new phase-1.** The powers-of-tau is circuit-independent; the completed
   transcript `pot18_bls_final.ptau` is REUSED as-is (§1).
2. **A new phase-2 zkey chain runs** for the new circuit: `groth16 setup` → **Nito #1** →
   Hush #2 → the owner, personally, #3 (final) — the binding slot order from the completed
   chain, unchanged.
3. **THE FREEZE HAS LANDED** (2026-12-10, the owner's GO — §2 is the filled table).
   The circuit compiled at **216,868 constraints** — UNDER the bound with 45,274 to
   spare — and passed its witness oracle **9/9** (5 honest scenarios incl. the
   fee-carved zero-user-IO transfer, plus 4 rejected attack classes: the cross-category
   converter, the fee over-carve, the unknown-category out-note, and
   unshield-X-without-spending-X). The setup ran on the frozen r1cs and verified
   ("ZKey Ok!"); **your slot 1 is OPEN — §3 is your command.**
4. **Your slot obligation is small and minutes-class**: one `zkey contribute` with your
   own entropy (never a file, never argv, never published), print the Contribution Hash,
   return the artifact (§3). Everything else — staging, verify, the chain walk — is ours.
5. **You can prep TODAY** (§5): the client-side Poseidon(6) hash for the multi-asset
   note — our t=7 parameter tranche is already committed and oracle-validated.

## 1. Why no new phase-1 — the pot is REUSED

Groth16's trusted setup has two phases: phase-1 (powers-of-tau) is a transcript over the
FIELD and is **universal for every circuit up to its power**; phase-2 (per-circuit setup +
contributions) is the only circuit-specific part. Our phase-1 completed 2026-12-07 with
three contributions and is FINAL:

- `pot18_bls_final.ptau` — 452,991,032 B, sha256
  `c97b737b84e52caa419774bd949f5de07ee4a3ad3722a66a3b3c2475de02d112`
- supports any circuit with `nConstraints + nPublic + nOutputs < 2^18 = 262,144`
- The completed chain (PoT slots 0–3 + zkey slots 1–3, all six entropies unpublished)
  remains valid for the CURRENT deployed pools — nothing about the new chain
  disturbs it. The new chain supersedes it only for the new generation's deployments.

The new circuit MUST fit under the same bound — that measurement is part of the freeze
gate (§2). If it does not fit, phase-2 pauses and we report BEFORE any ceremony event.

## 2. THE FREEZE GATE (the only thing between now and your slot)

Phase-2 never starts on a moving circuit (the standing rule from the completed chain: any
circuit change after freeze restarts phase-2). The freeze for the new circuit requires:

1. `pool-multi6_bls12381.circom` compiles under circom 2.2.3 `-p bls12381`;
2. the measured constraint count fits the pot18 bound (< 262,144);
3. the multi-asset fixture set (deposit/transfer/unshield across categories) passes the
   witness oracle against the compiled wasm;
4. the freeze table publishes:

| artifact | pin |
|---|---|
| circuit source | `pool-multi6_bls12381.circom` — sha256 `e37d1f669f70fafc832da721492a0b9c9c44dfbc4ee90cfc2c00f896e2e2f570` (FREEZE PIN; its include `note-multi6_bls12381.circom` — `a618d763…`) |
| r1cs | `pool-multi6_bls12381.r1cs` — sha256 `cdf21e18e41262debe969393603b794d1067518f330fe68da0760df58a633d5a`, **216,868 constraints** (2 public / 201 private; 216,870 < 262,144 ✓, margin 45,274) |
| wasm | `pool-multi6_bls12381.wasm` — sha256 `8efdc1e07dc56021ae815a0f75250ac478cdc01bb0ab1038b9514e3bae3cfb02` |
| setup zkey | `pool-multi6_bls_0000.zkey` — 149,840,796 B, sha256 `50d91a6e845851ca9b5fabc43841fbd275959419574e1f01e6347c9d63bbe3b6`; setup verified `ZKey Ok!` 2026-12-10; **your incoming challenge hash** `d2c1f7ee 11460bf2 685e3d6c 2f3172d1 / e04a8729 8e9dfb43 68a21a58 f773c9fe / 97954ca3 e5b4a39c 7a6bdba5 988ab566` |

The measured surprise: the multi-asset circuit is **CHEAPER than the single-asset one
it replaces** — 216,868 vs the completed chain's 247,128 constraints (setup zkey
149.8 MB vs 168.5 MB). Packing the actionHash preimage (242 B / 4 SHA256 blocks vs the
old 288-B / 5-block layout) more than pays for the entire note-arity + conservation +
fee machinery. Fewer constraints also means faster client proving.

The fixture set + generator are public (pusd-shielded-pool `e7bdd16`:
`bls12-381/fixtures-multi6-bls12381/` + `bls12-381/gen-our-fixtures-multi6.mjs`) —
the exact 242-byte actionHash layout lives in the circuit header comment, JS-side as
`actionHashPacked()` in the generator, oracle-proven byte-for-byte.

## 3. SLOT 1 — NITO (yours)

**What you do:** one `zkey contribute` onto the setup zkey, with entropy you alone
generate at run time. Print the **Contribution Hash** it reports (that is the only public
record of your slot), and return the output zkey for slot 2.

**Entropy rules (unchanged, binding — §6):** generated at run time by your side ALONE;
NEVER a file, NEVER argv, NEVER published in any repo/doc/commit/message; destroyed
after; only the public contribution hash is recorded.

**Where to run — your choice, both precedented:**

- **(a) Your own host (preferred if you want maximum isolation).** Requirements: node
  v22+, `snarkjs@0.7.6` pinned (the version used by every slot of the completed chain).
  We transfer you the setup zkey (~168 MB) and, if you want to self-verify, the r1cs
  (~48 MB) + the pot (453 MB) — all three sha256-pinned in §2. The pot is public
  ceremony material; your verify is optional but reproducible by anyone.
- **(b) The staged VM (the 2026-12-07 precedent).** We stage the three inputs in
  `~/bls-ceremony/` on the apecsdev VM (node v24.18.1 at `~/bin/node` — non-interactive
  ssh has no node in PATH — + snarkjs 0.7.6 at
  `~/apps/nito.cash/apps/web/node_modules/snarkjs/build/cli.cjs`); your side runs the
  contribute there detached, as in your p2 slot of the completed chain.

**Your command (the exact pattern your team ran for the completed chain's p2 #1):**

```bash
# with $SN = the snarkjs 0.7.6 cli entry (node …/snarkjs/build/cli.cjs)
E=$(head -c 64 /dev/urandom | xxd -p -c 64)
printf "%s\n" "$E" | $SN zkey contribute pool-multi6_bls_0000.zkey pool-multi6_bls_0001.zkey --name="Nito multi p2 #1"
RC=${PIPESTATUS[1]}; unset E; echo "rc=$RC"
# RECORD the printed "Contribution Hash" — the only public output of your slot.
# OPTIONAL self-verify (needs r1cs + pot):
$SN zkey verify pool-multi6_bls12381.r1cs pot18_bls_final.ptau pool-multi6_bls_0001.zkey   # → "ZKey Ok!"
sha256sum pool-multi6_bls_0001.zkey
```

**Flag landmines (live-confirmed in the completed chain):** the snarkjs 0.7.6 CLI REJECTS
the `-e "value"` SPACE form (rc 99) — equals-form only (`--name="…"`); the interactive
prompt via a stdin pipe is the entropy pattern used by ALL SIX completed slots.

**Return:** `pool-multi6_bls_0001.zkey` + its sha256 + your Contribution Hash come back
to the Hush side (the hand-back pattern); we re-verify the chain (#1 → Circuit Hash →
"ZKey Ok!") before slot 2.

**Timing expectations (measured on the completed chain):** contribute 31 s (VPS) to ~5 min
(VM); zkey verify ~1.5 min (VPS) / ~10.5 min (VM). Every phase is minutes-class.

## 4. The rest of the chain (transparency — not yours to run)

| slot | party | operation |
|---|---|---|
| setup | Hush | `groth16 setup pool-multi6_bls12381.r1cs pot18_bls_final.ptau pool-multi6_bls_0000.zkey` — **DONE 2026-12-10, "ZKey Ok!" (71 s)** |
| **#1** | **Nito** | **this package, §3** |
| #2 | Hush | `zkey contribute` onto 0001 → 0002 (our entropy, same stdin-pipe discipline) |
| #3 | THE OWNER, personally | final `zkey contribute` onto 0002 → `pool-multi6_bls_final.zkey` — their hands, their host, their entropy (the binding order: you first, Hush second, the owner third and final) |
| close | Hush | full-chain `zkey verify` → "ZKey Ok!" ×2 (contributing host + formal side), VK export, proving-assets release (M2-class) |

## 5. What your team can prepare NOW (before any freeze)

1. **The multi-asset note hash — Poseidon(6), state t=7 — is already public and
   oracle-validated.** The new note commitment is
   `Poseidon(6)(catHi, catLo, value, ownerPub, rho, r)`; under circomlib's convention the
   permutation state is **t = n+1 = 7**, so this required a THIRD official parameter set.
   It is complete (pusd-shielded-pool `2af6929`): official grain parameters
   (R_F=8, **R_P=63** — from the official `calc_round_numbers.py`, rounded to the nearest
   multiple of t, matching circomlib's own hardcoded table), the official sage reference
   run reproduced byte-exact by our port, and the constants emitted in circomlib's exact
   optimized layout — **proven against circomlib's own published t=7 arrays** (the
   byte-regression now runs AT the target arity, on both curves) plus a six-oracle suite:
   the t=7 check circuit accepts the hash 10/10 on BOTH curves, negative controls reject,
   JS vs Python 0/150 mismatches.
   - **Your client-side item:** port our `bls12-381/poseidon-bls12381.mjs` (it already
     tables t=7 — `poseidonBls` is arity-generic: pass 6 inputs) into your TS stack; the
     constants are `circuits/poseidon_bls12381_constants.circom`
     (sha256 `ce73df8ce6a417e820e6ea38f428e63f3a3b0345341785907c43fcb085e025fa`) / the
     JSON beside the .mjs. You can replicate our oracle cheaply: `build_oracles.sh`
     compiles the t=3/5/7 check circuits; `oracle_bls_poseidon.py` runs the suite.
2. **The carrier/actionHash layout and the fixture set ARE PUBLISHED** (pusd-shielded-pool
   `e7bdd16`, see §2): the actionHash is the PACKED 242-byte layout
   `nf0‖nf1‖cm0‖cm1‖cm2‖depCatHi(16)‖depCatLo(16)‖pvAbs(8)‖pvSign(1)‖bchAbs(8)‖bchSign(1)‖newRoot`
   → SHA256 → 253-bit truncate (the exact byte offsets are pinned in the circuit header +
   `gen-our-fixtures-multi6.mjs`; the layout does not change after freeze). The oracle
   passed 9/9 — 5 honest scenarios + 4 rejected attack classes.
3. **One ceremony covers every category forever.** `catHi/catLo` are PRIVATE witness
   fields inside the note — no per-category circuit, no per-category ceremony, no
   per-category deployment. Your prover proves for any fungible CashToken with the one
   zkey this chain produces.
4. **New proving assets only after the chain closes:** the wasm at freeze, the final zkey
   + VK after slot 3 — then the release + your prover mirror re-pin (the M2-class
   pattern; the current pool's assets stay pinned until you cut over).

## 6. The standing entropy rules (every slot, both phases — verbatim from the completed chain)

1. Entropy is generated at run time by the contributing party ALONE.
2. NEVER a file; NEVER published; never in any repo, doc, commit, or message.
3. No party ever runs another party's slot.
4. Only the public contribution hashes are recorded.

## 7. Ceremony record (fill as slots run)

| slot | party | input → output | contribution hash | date |
|---|---|---|---|---|
| setup | Hush | r1cs + `pot18_bls_final.ptau` → `pool-multi6_bls_0000.zkey` | `d2c1f7ee…988ab566` (the slot-1 challenge) | 2026-12-10 |
| #1 | Nito | 0000 → 0001 | `5739aded 681f6c64 20adad4a 260626ba / ef47c08d 1af1ca59 df0f6faf a0b3c5c2 / d782b05f 97d2f8b1 18b392d1 5d470c6e / b58755d8 f9ee296c 9054b197 cde5bc4f` | 2026-12-10 — sha256(0001) `081a88ca7dace0d54ee96c39da2afb02beb9a2d2fcafa257bf3d3d8520be8290`; Hush-side re-verify: the printed hash matches the chain walk, "ZKey Ok!"; their record nito.cash `5717d8c` |
| #2 | Hush | 0001 → 0002 | `6b20838e 74504849 b95d4f83 5b87b26a / 545e231c 15ac7fcf 1184b518 e0f86216 / 2d4b5c15 90513baf 85c8f25c 5ca2deb9 / 26327744 bf9853f3 eab511b3 82383938` | 2026-12-10 — sha256(0002) `b8f52634180ea852db5e00bc7f8eef045079984aede373a8fe55546bcf1e958e` (149,841,936 B); the run consumed the circuit-hash block embedding the setup challenge `d2c1f7ee…988ab566`; full-chain verify `#2 → #1 → setup → ZKey Ok!`; staged for slot 3 at `/tmp/pool-multi6_bls_0002.zkey` on the owner's host (sha-verified in transit) |
| #3 | USER (final, personally) | 0002 → `pool-multi6_bls_final.zkey` | `408978bb 219254b6 69fdc7c5 6d17d1e2 / f7567250 c7e5c83c ce2e5534 7f581844 / ebd32fd6 91f5f58a 9b355427 f0e39d5c / aa3363c8 43f6a761 9cd13c1a 75111546` | 2026-12-10 — final zkey 149,842,507 B sha256 `f58b336d361bcf6fcf0c015bb9b7acfbce0704ce88590aa174ea72c56b59b59e` (byte-identical both hosts); the run's circuit-hash block embedded the setup challenge `d2c1f7ee…988ab566`; entropy typed personally, discarded |
| close | Hush | full-chain verify + VK export | **"ZKey Ok!"** | 2026-12-10 — the formal walk reproduces all three hashes (#3 `408978bb…` → #2 `6b20838e…` → #1 `5739aded…` → setup); VK `verification_key_multi6.json` sha256 `2dead7eea8c35724dc8cbaf4e2fc155b5103c862b00846820ca396a1676fa590` (groth16 / bls12381 / nPublic 2); **END-TO-END PROVEN**: `groth16 fullprove` on the transfer-fee fixture under the final zkey → `groth16 verify` under the new VK → **"OK!"**; the tampered-actionHash negative control → **"Invalid proof"** |

## 8. Open non-blocking items (carried from the current exchange)

- ~~The prover mirror residual nit~~ **CLOSED 2026-12-10**: your mirror fix
  (`dbf5a6a`, Worker `6c4a764c`) landed — all three paths
  (`our-bls-deployed.fixtures.json` sha256 `ccc31c26…`,
  `fixtures-bls12381-deployed.tar.gz` sha256 `40edd036…`, `SHA256SUMS`) now serve 200
  and are byte-verified against our release pins. Nothing open on the mirror.
- The deployed single-asset pools continue running on the completed chain's assets until
  the new generation's dress rehearsal + deploy; no action needed from you on them.

## 9. The standing gates (unchanged)

- The MPC entropies are NEVER published — the completed chain's six and this chain's
  three alike.
- The chipnet dress rehearsal is MANDATORY before any mainnet deployment of the new
  generation; mainnet runs on the owner's GO.
- The EF-disclosure gate still holds at the FINAL DEPLOY CUT for any curve move — the
  ceremony prep proceeds now; only the final commitment is gated.

────────────────────────────────────────────────────────────────────────────────

*Sources: the completed chain's full record (`AGENTS.md`, THE CEREMONY CHAIN — COMPLETE,
2026-12-07 session 3; `docs/BLS12-381-CEREMONY-PACKAGE-2026-12-07.md` §6–§8 — the
phase-2 precedent, commands, flags, and measured timings); the multi-asset session ruling
(AGENTS.md, 2026-12-09, `112b4b5`); the t=7 parameter tranche (pusd-shielded-pool
`2af6929`: `bls12-381/README.md` §the t=7 extension, `oracle_bls_poseidon.log`,
`calc_round_numbers.py`, `params/poseidon_t7_bls12381.txt`).*
