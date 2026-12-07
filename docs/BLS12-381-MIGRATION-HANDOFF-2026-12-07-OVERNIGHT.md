<!-- docs/BLS12-381-MIGRATION-HANDOFF-2026-12-07-OVERNIGHT.md -->

# BLS12-381 MIGRATION — THE OVERNIGHT HANDOFF (2026-12-07, for the fresh session)

**Read this document FIRST, then AGENTS.md item 10 ("THE OVERNIGHT-CONTINUATION ORDERS + STATE").**
Companion commits: `83ae1a5` (the Nito advisory, in-repo), `8647603` + `4dd74a2` (the AGENTS session
records). This doc is the operational plan; AGENTS is the durable record.

---

## 1. The mission (one paragraph)

The Ethereum Foundation declared BN254 insecure against classical attackers (2026-12-06,
blog.ethereum.org/2026/12/06/bn254-security-warning — NO technical detail published). The user's
binding orders: move off BN254 IMMEDIATELY ("TOO LATE! THIS IS NOT AN OPTION OF WAITING"); TWO
independent pools — **BLS12-381 for TODAY** (this migration), **PQ STARK for the FUTURE** (parked;
scope = Tracks 8/9b, AGENTS item 4). PUSD is PARKED ("DO NOT WORRY AT ALL ABOUT THE PUSD, LEAVE IT").
The end product: a COMPLETE deployed solution that the nito.cash team upgrades/migrates to.

## 2. The binding user orders (verbatim where it matters)

1. **PUSD PARKED** — leave the 182-PUSD pool balance + the 20-PUSD standing lock alone; sort later.
2. **Move off BN254 immediately** — prep proceeds without waiting; only the FINAL DEPLOY CUT
   remains gated on the EF's technical disclosure (the Nito handoff's structure, user-endorsed).
3. **Two pools**: BLS12-381 today; PQ STARK future (parked, nothing owed).
4. **"We will take it from here, then deploy a COMPLETE solution when ready for them to
   upgrade/migrate to."**
5. **Ceremony structure FIXED, both phases (PoT and zkey): Nito first → Hush second →
   THE USER, PERSONALLY, third and final** ("i will run the 3rd and final slot PERSONALLY!").
   Prepare each party's exact command + entropy discipline; NEVER run another party's slot.
6. **"DO NOT USE THE LOCAL VM FOR THIS — PLEASE RUN EVERYTHING ON THE REMOTE VPS."** The apecsdev
   VirtualBox VM is OUT for this work. **The work host is `ssh apecsdev-namecheap` (root@, 8 cores,
   11 GB RAM, 167 GB free, node v22.23.5, Docker 29.1.3).** All BLS artifacts live in
   **`/root/bls-test/`** on that VPS. The laptop (`this host`) is fine for git/repo edits only.
7. "BLS12-384" in the user's order = **BLS12-381** (stated to the user, uncorrected).
8. Standing rules all apply: minimum diff, 1:1 logic parity, one task = one commit + push, the MPC
   entropies NEVER published/committed, repo scope = hushyourmoney + pusd-shielded-pool, every
   published claim cites a file path or command output, UNMEASURED marked as such.

## 3. Current state — everything BANKED (do not redo any of this)

### 3.1 The VPS workspace `/root/bls-test/` (the artifact map)

| path | what it is |
|---|---|
| `circom` | the circom 2.2.3 binary (copied from the VM; runs fine on the VPS) |
| `node_modules/` | fresh `npm install snarkjs@0.7.6 circomlib@2.0.5` — snarkjs CLI at `node_modules/.bin/snarkjs` |
| `circuits/` | the 5 pusd-shielded-pool circuits (note, noteappend, pool, pool3, pool4) |
| `test.circom`, `test.r1cs`, `test_js/` | the Add toy circuit compiled under bls12381 |
| `pot14_bls_{0000,0001,final}.ptau` | the pot14 test chain (final = 28,313,497 B, COMPLETE) |
| `pot18_bls_0000.ptau` | **151 MB — the τ=1 fresh phase-1 transcript, power 18** — the ceremony chain START; `powersoftau verify` correctly says "no contribution, cannot be used in production" (that is the fresh-transcript state, NOT an error) |
| `params/poseidon_t{3,5}_bls12381.txt` | **the official grain-generated BLS12-381 Poseidon parameters** (t=3: 195 round constants + 3×3 MDS, N=765, all 3 security algorithms [True]; t=5: 325 constants + 5×5 MDS) — **verified byte-for-byte against the reference repo's own `poseidonperm_x5_255_3.sage`** (`0x6c4ffa72…`, MDS `0x3d955d6c…` — deterministic grain, our run == the official parameters) |
| `generate_parameters_grain.sage` | the official grain generator (373 lines) |
| `generate_params_poseidon.sage` | the official params generator (516 lines) — emits C+M only, **NOT the S/P sparse constants** |
| `test_0000.zkey`, `vk.json`, `proof.json`, `public.json`, `witness.wtns` | the COMPLETED end-to-end Groth16 artifacts |
| `pipeline-vps.sh`, `verify-pot18-vps.sh` | the working detached-job scripts |
| `poseidon-paper.pdf` | a Cloudflare stub (5 KB HTML) — the real paper was NOT fetched |

### 3.2 Proven facts (with the exact working recipes)

**The END-TO-END BLS12-381 Groth16 pipeline is PROVEN** (run 2026-12-07 on the VPS):

```bash
cd /root/bls-test
SN=node_modules/.bin/snarkjs
# setup + zkey verify (on the pot14 chain + the toy r1cs):
$SN groth16 setup test.r1cs pot14_bls_final.ptau test_0000.zkey     # → circuit hash 52d86142…
$SN zkey verify test.r1cs pot14_bls_final.ptau test_0000.zkey       # → "ZKey Ok!"
# prove (snarkjs 0.7.6 CLI — the witness step is MANDATORY, the 5-arg prove form does NOT exist):
$SN wtns calculate test_js/test.wasm in.json witness.wtns
$SN groth16 prove test_0000.zkey witness.wtns proof.json public.json
$SN zkey export verificationkey test_0000.zkey vk.json
$SN groth16 verify vk.json public.json proof.json                   # → "OK!"
# vk.json: protocol groth16, curve bls12381
```

**The full production circuit compiles under BLS12-381 with the IDENTICAL constraint count**
(run on the VM before the host switch, with circomlib's BN254 Poseidon constants still in place):

```bash
/root/bls-test/circom circuits/pool4.circom --r1cs --wasm -p bls12381 -o <outdir>
# → 247,120 constraints (194,632 nonlinear + 52,488 linear), 2 pub, 174 priv, 245,601 wires, ~22 s
# = EXACTLY the BN254 count — the field swap is constraint-neutral at the r1cs level.
```

**The Poseidon parameter generation recipe (done, reproducible):**

```bash
docker run --rm --user root -v /root/bls-test:/work -w /work sagemath/sagemath:latest \
  sage generate_parameters_grain.sage 1 0 255 3 8 57 0x73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000001
docker run --rm --user root -v /root/bls-test:/work -w /work sagemath/sagemath:latest \
  sage generate_parameters_grain.sage 1 0 255 5 8 60 0x73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000001
```

**The circomlib template discovery:** circomlib's `N_ROUNDS_P` array = `[56, 57, 56, 60, …]` indexed
`t−2` → t=3→**57**, t=5→**60** — ALREADY the official BLS12-381 round counts. **The BLS Poseidon
template is circomlib's `poseidon.circom` VERBATIM with only the constants include swapped.**

## 4. The overnight work — the critical path, in order

### Task 1 — the S/P sparse-constants derivation (THE critical path)

circomlib's optimized template consumes FOUR arrays per t: `POSEIDON_C(t)`, `POSEIDON_S(t)`,
`POSEIDON_M(t)`, `POSEIDON_P(t)`. We have C and M (the grain output, official + verified). **S and P
must be derived** — the official scripts do not emit them.

**The semantics to satisfy** (read from circomlib's `poseidon.circom` wiring,
`/root/bls-test/node_modules/circomlib/circuits/poseidon.circom`):

- Full rounds r=0..Rf/2−2: `Ark(C, r·t)` → `Sigma` (all t) → `Mix(M)`.
- The middle full round: ark → Sigma(all) → **`Mix(P)`** (P replaces M here).
- Partial rounds r=0..Rp−1: `Sigma` on the carried element-0 value; then
  `mixS.in[0] <== sigmaP.out + C[(Rf/2+1)·t + r]` (**the partial ark constant for element 0 is
  added POST-sbox**); `MixS(t, S, r)` with `out[0] <== Σ_j S[(2t−1)r+j]·in[j]` and
  `out[i] <== in[i] + in[0]·S[(2t−1)r + t + i − 1]` for i≥1; the other elements carry.
- Second-half full rounds + final `MixLast(M)` as in the template.

**The reference permutation (what the optimized form must equal):** the PLAIN form in the official
`poseidonperm_x5_255_{3,5}.sage` (fetch from
`https://extgit.isec.tugraz.at/krypto/hadeshash/-/raw/master/code/poseidonperm_x5_255_3.sage`):
every round = ark (add C_r to ALL t) → sbox (element 0 only, in partial rounds) → full `M` multiply.

**The derivation method (linear algebra mod p, no Sage needed — pure Python):** expand the plain
permutation's partial-rounds chain symbolically. The state stays affine in (the post-middle state,
the sbox outputs w_1..w_Rp): each partial round r computes u = state + C_r (full ark),
w_r = sbox(u_0), state = M·(w_r, u_1..u_{t−1}). The circomlib wiring computes the same class of
function but with the constant schedule folded differently (post-sbox add on element 0; carries).
Solve the linear system for **P** (the middle mix absorbs the difference between the plain M-mix
entering the partials and the optimized carry form) and the **S_r** rows (Rp × (2t−1) constants) so
that optimized(x) == plain(x) identically. Work mod p with explicit integer matrices (t is 3 or 5 —
tiny systems).

**THE DUAL ORACLE (mandatory before trusting any derivation):**
1. **Byte-regression:** run the derivation on circomlib's OWN BN254 inputs (M and C for t=3 and
   t=5, parsed from `/root/bls-test/node_modules/circomlib/circuits/poseidon_constants.circom`)
   and diff the derived S and P against circomlib's published `POSEIDON_S(t)`/`POSEIDON_P(t)`.
   **Byte-for-byte match = the derivation is validated.** (This is the drain-probe/vectors
   discipline: a derived tool must reproduce the known-good oracle before touching new parameters.)
2. **Functional equality:** implement both permutations in Python (plain vs optimized-with-derived-
   constants) over random inputs mod p — must agree on every input, both t values.

**Fallback if the derivation stalls (do NOT sink more than ~3 hours):** the PLAIN form — a
circomlib-shaped template with full `Mix(M)` every round and ark handled plainly (this is what the
jmagan repo does, but with the OFFICIAL round counts 57/60, NOT jmagan's below-official 56).
Compile + measure. Expected ≈ 315k constraints → **EXCEEDS pot18 (262,144) → a pot19 ceremony**
(double-size ptau, slower ceremony/prover — the number goes to the user in the morning; do NOT
commit to pot19 autonomously). The plain form is the fallback, not the target — the optimized form
keeps pot18 AND the fast client-side prover (which matters for Nito's web wallet).

### Task 2 — the constants converter + the BLS constants file

Python script (VPS, `/root/bls-test/`): parse `params/poseidon_t{3,5}_bls12381.txt` (the grain
format: a Python-literal list of hex strings, then `MDS matrix:` literal) + the derived S/P → emit
`poseidon_bls12381_constants.circom` in **circomlib's exact format** (`POSEIDON_C(t)`,
`POSEIDON_S(t)`, `POSEIDON_M(t)`, `POSEIDON_P(t)` function bodies mirroring
circomlib's `poseidon_constants.circom` shape). Also export `poseidon_bls12381_constants.json`
(the same arrays as JSON) for the JS side (Task 5).

### Task 3 — the template + the circuit port + THE MEASUREMENT

- `poseidon_bls12381.circom` = circomlib's `poseidon.circom` **byte-identical except the include
  line** → our constants file. (Same `Poseidon`/`PoseidonEx` template names, same N_ROUNDS_P —
  the counts already match.)
- The include-swap circuit chain (the deployed BN254 sources stay UNTOUCHED — zero risk to the
  deployed parity):
  - `note_bls12381.circom` = a sed-generated copy of `note.circom` with the
    `include "../node_modules/circomlib/circuits/poseidon.circom"` line → our template (watch the
    relative path; keep all other lines byte-identical — minimum diff, 1:1 parity).
  - `pool4_bls12381.circom` = a sed-generated copy of `pool4.circom` with
    `include "./note.circom"` → `./note_bls12381.circom` (noteappend.circom — check whether it
    includes note.circom or poseidon directly; from the session: noteappend uses `Poseidon(2)` and
    its header shows no direct poseidon include — VERIFY; if it includes note.circom, one more sed
    copy is needed for the include chain to be consistent).
  - Generate via a small committed script (the `generalize-bench-source.sh` pattern — regeneration
    from the canonical source, never hand-edited copies).
- **Compile + measure:** `circom pool4_bls12381.circom --r1cs --wasm -p bls12381`. THE DECISION
  NUMBER: if ≤ 262,144 (+2 pub +1 out margins — snarkjs needs 2^power ≥ nConstraints+nPublic+nOut;
  the BN254 v3 fit pot18 at 247,120) → **pot18 stands**; record the count + a wtns-calculate smoke
  (witness generation on a trivial input is NOT yet possible for the full circuit — the witness
  INPUT format needs the note-tree values, Task 5's JS hash — so the compile + r1cs stats are the
  Task-3 deliverable; a full witness comes after Task 5).

### Task 4 — the JS-side BLS Poseidon (needed by Task 6 and by Nito's client)

Port circomlib's `poseidon.js` (optimized permutation, C/S/M/P) to the BLS constants — the
algorithm is identical, only the constants change; the constants come from Task 2's JSON. The
field arithmetic: circomlib's JS uses `ffjavascript`'s bn128 F1 — for BLS12-381 Fr use
`ffjavascript`'s `F1Field` with the BLS12-381 modulus (`0x73eda753…00000001`) — construct
explicitly, do not rely on any "bls" wrapper. **Oracle:** the JS implementation must reproduce the
Python plain-perm hash on random inputs (cross-language parity — the same discipline as the fusion
vectors: two implementations, one oracle).

### Task 5 — fixture regeneration + witness oracle (depends on 4)

The fixture generators (`gen-our-proofs-v3.mjs`-class, on the VM at
`~/zkb/pusd-shielded-pool/` — **copy them to the VPS; do not run on the VM**) compute note trees
in JS. After Task 4, re-derive: the 20-level zero-hashes (zh[i+1] = Poseidon(zh[i], zh[i]) under
the NEW field params — the zero tree CHANGES), the note commitments, nullifiers, the SMT walk data.
Regenerate the 5-fixture set (transfer/shield/unshield/transfer2/DEPOSIT) as INPUT JSONs; prove one
against a pot18 chain once the phase-2 zkey exists (NOT tonight — tonight's deliverable is the
fixtures + the witness-calculate smoke against the compiled wasm). The witness inputs' field
values are just integers — the input JSON format is unchanged; only the VALUES change (new
Poseidon outputs).

### Task 6 — the ceremony prep package (paper only tonight — nothing runs)

Prepare, as committed docs in the hushyourmoney repo (or a docs/ file the user relays):
- **Slot 1 (Nito):** the exact `snarkjs powersoftau contribute` command over
  `pot18_bls_0000.ptau` → `pot18_bls_0001.ptau` (their entropy: `-e` or interactive; NEVER a file;
  never published), the 151 MB transfer logistics (rsync/scp the transcript TO them — it is public
  by design), their `powersoftau verify` recipe, and the return-path for `pot18_bls_0001.ptau`.
- **Slot 2 (Hush):** the same command shape, run by us on the VPS (entropy: `/dev/urandom` piped,
  never a file — the standing BN254 ceremony pattern).
- **Slot 3 (THE USER, personally):** the exact command with a written entropy-discipline note
  (their hands, their entropy, e.g. `head -c 64 /dev/urandom | xxd -p` typed/pasted as `-e`, or
  the interactive prompt), + the post-run verification recipe (`powersoftau verify` on
  `pot18_bls_0003.ptau`).
- Then: `powersoftau prepare phase2` (the SLOW step — detached, hours-class even on the VPS;
  single unraced writer) + `powersoftau verify pot18_final.ptau`.
- Phase-2 (after the circuit is FINAL and pot18_final exists): `groth16 setup pool4_bls12381.r1cs
  pot18_final.ptau pool4_0000.zkey` → the same 3-slot zkey contribute chain (Nito first, Hush
  second, the USER third and final) → `zkey verify` → VK export. **The circuit must be FROZEN
  before phase-2 starts — any circuit change restarts phase-2.**
- Timing note for the user: ffjavascript's BLS path is slower than BN128 (measured: a pot14
  `prepare phase2` ran 30+ min on the loaded VM; the VPS is faster but still plan detached hours
  for pot18-scale steps).

### Task 7 — the AGENTS + repo commits as you go

One task = one commit + push. The BLS circuit + constants + converter/derivation scripts land in
**`pusd-shielded-pool`** (the standing exception repo) — e.g. `circuits/poseidon_bls12381.circom`,
`circuits/poseidon_bls12381_constants.circom`, the generator script, the oracle logs. The hushyourmoney
repo carries docs (this handoff, the ceremony package). Commit the derivation oracle results
(the byte-regression diff + the functional-equality log) — they are the review evidence.

## 5. The landmines (all measured this session)

1. **`pkill -f` SELF-MATCHES** the invoking session's own cmdline (exit 255, silent death) — list
   with `ps | grep` first, kill by PID only.
2. **ssh-timeout'd remote processes SURVIVE** (they look like nohup strays) — and **never start a
   ptau/zkey consumer while a writer is live** (two stray setups burned CPU reading an incomplete
   ptau). Detached jobs via **script files** (`nohup ./x.sh > log 2>&1 < /dev/null &`), absolute
   paths inside, explicit pid tracking. Non-exported shell vars do NOT reach nohup'd `bash -c`
   children — that is why the script-file pattern exists.
3. **circom 2.2.3 parser:** the template must be DEFINED BEFORE `component main` (the reverse →
   P1008 "Missing semicolon" pointing at the closing brace — misleading).
4. **snarkjs 0.7.6 CLI:** `groth16 prove` takes `[zkey] [witness.wtns] [proof] [public]` — the
   witness is built FIRST via `snarkjs wtns calculate [wasm] [input.json] [witness.wtns]`. The
   5-arg prove form does not exist in 0.7.6.
5. **circomlib's Poseidon COMPILES under `-p bls12381`** (it did in our test) — but its constants
   are BN254's. NEVER use circomlib's constants in the BLS circuit; the compile succeeding is NOT
   a correctness signal.
6. **The jmagan repo (`poseidon-bls12381-circom`, npm) uses R_P=56 for t=3 and t=5 — BELOW the
   official 57/60** (and it is the plain form). Comparison point only; never the oracle. Same for
   its TS companion.
7. **Sage in docker needs `--user root`** (else PermissionError writing preparse temps to the bind
   mount). The sagemath image is ~4.8 GB — it is NOT yet pulled on the VPS (only the VM has it);
   only needed if regenerating parameters (already done — you should not need Sage again).
8. **Cloudflare blocks eprint.iacr.org from both the laptop and the VPS** (the "PDF" is a 5 KB
   HTML stub). If the Poseidon paper's optimized-appendix formulas are wanted: try alternate
   mirrors (the IACR archive, arxiv, or a university mirror) — OR proceed from first principles
   with the dual oracle (Task 1) — the oracle is the safety net, the paper is a convenience.
9. **ffjavascript BLS12-381 is much slower than its BN128 path** — the VM's pot14 prepare ran 30+
   min (BN254 class ≈ 30 s). The VPS is faster (the npm/circom steps were quick) but pot18-scale
   ceremony steps are still hours-class: always detached, single-writer.
10. **The local VM is OUT of scope for this work** (user order). Do not ssh apecsdev for BLS work.
    The laptop is fine for repo edits + relaying files.

## 6. What needs the user (for the morning — nothing overnight)

1. **Relay the Nito phase-1 package** (Task 6's slot-1 materials) to the Nito team — their
   contribution is theirs to run.
2. **The user's own third slot** — runs after Nito's and Hush's; the exact command + discipline
   will be in the package.
3. **The pot19-vs-pot18 call** ONLY IF the optimized derivation fails and the plain form is the
   fallback (present the measured trade-off; do not decide autonomously).
4. Nothing else. No funding, no PUSD action (parked), no unmade decisions block Tasks 1–6.

## 7. The overnight success definition (for the morning report)

- The S/P derivation VALIDATED by the dual oracle (byte-regression vs circomlib's BN254 + functional
  equality), or the plain-form fallback measured with the pot19 number on the table.
- `pool4_bls12381.circom` compiled under bls12381 with the REAL BLS Poseidon constants — the
  constraint count recorded (the pot18-fit answer).
- The JS BLS Poseidon ported + cross-language-parity-checked.
- The fixtures regenerated (or the blocker documented).
- The 3-slot ceremony package written and committed.
- All of it committed to the repos as evidence (one task = one commit), AGENTS updated at session
  end with the morning's state.

*Prepared 2026-12-07 (evening session end). The AGENTS items 1–10 carry the full durable record;
this doc is the operational torch.*
