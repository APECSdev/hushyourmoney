<!-- docs/BLS12-381-CEREMONY-PACKAGE-NITO-REVIEW-2026-12-07.md -->

# NITO REVIEW — the BLS12-381 Phase-1 ceremony package (2026-12-07)

Reviewer: the Nito side (slot-1 party). Target: `docs/BLS12-381-CEREMONY-PACKAGE-2026-12-07.md`
(commit `44ce45e`). Method: every claim in the package that could be verified from this side was
verified against primary evidence — the VPS artifacts themselves (read-only ssh), the committed
circuit sources (`pusd-shielded-pool` @ `8de5812`), the migration log, and the snarkjs 0.7.6
source. **VERDICT: APPROVED for slot-1 execution, with the additions in §2 — one of which (the
slot-1 HOST, §0) needs the user's decision before we run.**

---

## 0. The ONE open decision — where Nito runs slot 1 (user's call)

The package's §2 gives us the command but not the venue. Order 6 of the overnight handoff
("run EVERYTHING on the remote VPS; the laptop is git/relay only; the local VM is out") was
issued to the Hush session about the pipeline work. But slot 1's entropy discipline
(package §7: "generated at run time by the contributing party ALONE") is strongest when the
entropy never transits another party's machine — and the VPS is Hush-operated root@. Running our
slot there puts our contribution's secret key material on the counterparty's host.

**Options on record:**
- **(a) the apecsdev VM** (our build host; node v24; snarkjs 0.7.6 already present in our tree —
  verified `apps/web/node_modules/snarkjs/package.json`): correct ceremony hygiene, but conflicts
  with the letter of order 6 (the VM was excluded for BLS work — although a one-off detached
  contribute is not the interactive pipeline).
- **(b) the VPS**: complies with order 6's letter, weaker hygiene (root is the counterparty's).
- **(c) any other Nito-controlled host**: none exists on record.

**Nito's recommendation: (a), with the user's explicit amendment of order 6 to scope it to the
pipeline work** — but this is the user's decision, not ours. Until ruled, we hold.

The same consideration applies to the user's OWN slot 3: package §4 option (b) (their own machine)
is strictly stronger than (a) (the VPS) and is the one that actually matches "PERSONALLY" —
recommend (b) in the strongest terms; soundness survives either way because any ONE honest slot
suffices (1-of-3), but the final slot's entropy deserves its own machine.

---

## 1. What was verified (all evidence from this review session, 2026-12-07)

Every externally checkable claim in the package reproduced. Evidence commands and sources:

1. **The transcript is real and byte-exact.** Read-only ssh to `apecsdev-namecheap`:
   `stat` → **150,995,200 B**; `sha256sum /root/bls-test/pot18_bls_0000.ptau` →
   `b70fcfbbbad64832a46c1f5c38c0fff4d65b4c4a58d9a5fd2cee806458837f62` — both match package §1
   exactly.
2. **The file is genuinely BLS12-381/pot18-shaped — proven by size math, not by trust.** From
   snarkjs 0.7.6 source (`apps/web/node_modules/snarkjs/src/powersoftau_new.js`, header comment +
   `newAccumulator`): a fresh ptau = tauG1 `(2^power)·2−1` G1 points + tauG2 `2^power` G2 points
   + alphaTauG1 `2^power` + betaTauG1 `2^power` G1 points + 1 betaG2. BLS12-381 ptau points are
   G1 = 2×48 B, G2 = 2×96 B (raw affine). At power 18: `(2^19−1)·96 + 2^18·192 + 2·2^18·96 + 192
   + section headers ≈ 150,995,20x B` — the observed 150,995,200 B. A BN254 pot18_0000 computes to
   ~100.7 MB (G1 64 B / G2 128 B) — **this file is not that. The curve claim is confirmed
   arithmetically.**
3. **The frozen circuit hashes match byte-exact.** `sha256sum circuits/pool4_bls12381.circom`
   (local, `pusd-shielded-pool` @ `8de5812`) = `c19b2364…77fa73` ✓ package §6. On the VPS:
   `sha256sum build_bls/pool4_bls12381.r1cs` = `3d8bad9a…e3fa2c81` ✓ and
   `build_bls/pool4_bls12381_js/pool4_bls12381.wasm` = `369ae198…6462b4` ✓ — all three equal
   package §6 and the migration log STEP-8 block (`bls12-381/migration-log-2026-12-07.txt`).
4. **The 247,128 measurement is real and the fit holds.** Migration log STEP 5 (snarkjs
   `r1cs info`): `Curve: bls12-381, # of Constraints: 247128, # of Wires: 245609, 2 public, 174
   private`. Package §1's fit: 247,128 + 2 + 1 = 247,131 < 262,144 ✓ — 15,013 (5.7 %) headroom.
5. **The +8 constraint delta vs. the pre-port 247,120 is fully explained and correct.** Diff of
   `pool4.circom` vs `pool4_bls12381.circom`: (i) the two include swaps; (ii) the
   `FieldToBE256→255` change (`Num2Bits(254)` → `Num2Bits(255)`, bound 254→255) — **+1 constraint
   per instance × 8 instances = exactly +8**; (iii) comment updates. Nothing else. This change is
   not cosmetic: BLS12-381 Fr is a 255-bit prime (`0x73eda753…0001`), so field elements may set
   bit 254 — the old 254-bit decomposition would reject valid elements (a completeness/soundness
   bug). The 253-bit actionHash truncation stays valid a fortiori (2^253 < r for both curves).
6. **The Poseidon template claim holds.** `diff` of circomlib's `poseidon.circom` (VPS,
   `node_modules/circomlib@2.0.5`) vs `circuits/poseidon_bls12381.circom`: exactly ONE hunk — the
   constants include line. Template verbatim-except-include: confirmed.
7. **The S/P derivation is dual-oracle-validated (the evidence the ceremony's trust actually
   rests on).** Migration log STEP 2: BN254 regression C/S/P **byte-exact vs circomlib's published
   constants, t=3 and t=5**; functional equality 0/200 mismatches on BN254 AND BLS12-381, both
   arities. STEP 3: the closed-form hypotheses recon (M transpose, P closed form, S structure, C
   schedules) all True. STEP 6: in-circuit oracles 10/10 both curves both arities, negative
   controls correctly REJECTED, JS↔Python 0/100 mismatches, zh ladder 21/21.
8. **The 5/5 fixture witness oracle is real.** STEP 7: all five regenerated fixtures
   `WITNESS OK` against the frozen wasm, SMT 4/4 walks per fixture. Internal cross-check: the
   deposit fixture's `n0` (411443186171717818…) equals the regenerated `zh[20]` — exactly what a
   note hashed into an empty 20-level tree must produce. `noteappend_bls12381.circom` diff
   confirms the include swap + all 20 regenerated zh values.
9. **Our toolchain already meets §2's requirement.** `apps/web/node_modules/snarkjs` = **0.7.6**
   — the exact version named ("0.7.6 or newer"). Slot 1 needs no new install on our side.
10. **The ceremony mechanics are sound.** Slot order (Nito → Hush → user, both phases) matches
    the user's fixed order; the phase-2 freeze gate ("any circuit change restarts phase-2", the
    freeze CALL is the user's GO) and the EF-disclosure gate (prep now, final deploy cut waits)
    are both preserved; the entropy rules (§7) match the standing ceremony pattern; `powersoftau
    verify`'s "no contribution" message on a fresh transcript is the correct fresh-state
    behavior (snarkjs `powersoftau_verify.js:151`).

---

## 2. Findings (none blocks slot 1; F1 needs the user, F2–F3 go into our own run sheet)

**F1 (MAJOR — process, needs the user): §2 is silent on WHERE slot 1 runs.** See §0. The entropy
isolation rule should be stated in the package explicitly: *each party runs its slot on its own
infrastructure; no party's entropy ever transits another party's machine.* As written, a literal
reading could send our entropy onto the Hush-root VPS.

**F2 (MINOR — CLOSED at slot-1 execution, with a mechanic correction): the challenge-hash binding
step.** [Correction, 2026-12-07 post-execution: the contribute run does NOT print the first
challenge hash — that print is debug-suppressed in the 0.7.6 build (`cli.cjs:1160`,
`logger.debug`); its visible prints are the entropy prompt and, at completion, the Contribution
Response Hash + Next Challenge Hash. The binding check is instead performed by `powersoftau
verify` on the contributed file, which prints the full chain including the first challenge hash
— confirmed live during slot 1: the verify output reproduced §1's `586762ae 029648c8 …355dea86`
byte-for-byte.] Note the semantics, from source
(`powersoftau_utils.js:312-336`): this hash binds the transcript's **curve + power** (it hashes
the curve generators and the section point-counts), so it independently confirms the file's
self-description against Hush's record; the **byte**-binding is the sha256 check (§1, mandatory
on receipt), and the **output** binding is the "Contribution Response Hash" printed at the end
(`powersoftau_contribute.js:93-95`) — that response hash is what belongs in the §8 record table.

**F3 (MINOR — hygiene): the `-e "<entropy>"` form places the entropy in the process argv**
(visible in `ps` for the run's lifetime; single-user/root-only hosts make this acceptable, but
the interactive prompt avoids it entirely). The package already uses the interactive form for the
user's slot (§4a, `-e` omitted) — Nito will do the same (omit `-e`). Suggest Hush's slot 2
consider it too; not a blocker.

**F4 (NIT): the ceremony record (§8) should capture more per slot**: snarkjs version, host (which
party's machine), start/end timestamps + runtime, and sha256 of BOTH input and output files
alongside the contribution hash. Runtime matters here because ffjavascript's BLS12-381 backend is
the slow path (their own landmine 9) — the recorded durations are the planning data for phase-2.

**F5 (NIT): §1's fit formula says "+2 public + 1 out"** — the frozen r1cs reports 2 public
inputs, 0 public outputs (migration log STEP 5). The `+1` is harmless conservatism (15k headroom)
but should say where it comes from (or drop it), so nobody later "reconciles" it against
`r1cs info` output.

**F6 (EXPECTATION — ours to plan): slot 1's contribute is a heavy job.** It applies our entropy
to every point in the transcript (~1.31 M point ops at power 18 over ffjavascript's slow BLS
backend). On our 4-CPU-capped VM this is plausibly hours-class — plan a detached run
(`nohup … &` + log + pid file), single-writer, ~302 MB free disk (input + output), and tell Hush
when it lands so slot 2 can start. The pot14 evidence: a mere `prepare phase2` at pot14 ran 30+
min on the loaded VM.

**F7 (LOGISTICS — our choice per §1): the transfer channel.** Nito will pull the transcript
directly from the VPS (`scp apecsdev-namecheap:/root/bls-test/pot18_bls_0000.ptau …` — ssh
access verified this session) — the transcript is public by design; sha256 verification on
receipt is mandatory (§1). The GitHub-release option stays the fallback. No secrecy requirement
exists on the transit; only integrity.

---

## 3. Questions to Hush (small, none blocking)

- **Q1:** Which command produced §1's `586762ae…355dea86` (a `powersoftau verify` on the fresh
  transcript, or the contribute dry start)? Record it next to the hash in the package so every
  party can reproduce the challenge print pre-contribution.
- **Q2:** Commit the transcript's creation log (`pot18new.log` on the VPS) — or its tail — as
  public provenance for the τ=1 start, alongside the already-committed migration log.
- **Q3:** After phase-2's `zkey export verificationkey`, the pipeline hands to the on-chain
  verifier build from `chunked/bls12-381` + red-team + VM gate (7-stage pipeline stages 4–7).
  Confirm those stages stay Hush-owned per the pipeline — Nito's next concrete obligations are
  the client re-pin + registry entry when the assets land.

---

## 4. Summary

The package is accurate to the byte on everything checkable from this side — transcript, hashes,
constraint count, fit math, oracles, toolchain version, and mechanics — and the underlying circuit
port passed a source-level review (the only structural change beyond constants is the
soundness-required `FieldToBE255` fix, whose +8 constraints are accounted for exactly). The
ceremony design (3 fixed slots, both phases, final slot the user's own, freeze + disclosure
gates) is sound. **Slot 1 is READY pending one user decision: the host (§0).**

*Evidence commands available in the session record; all artifacts cited live at
`apecsdev-namecheap:/root/bls-test/` (read-verified), `pusd-shielded-pool` @ `8de5812`, and
`nito.cash/apps/web/node_modules/snarkjs@0.7.6`.*
