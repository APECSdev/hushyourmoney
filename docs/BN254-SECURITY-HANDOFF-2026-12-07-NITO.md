<!-- BN254-SECURITY-HANDOFF-2026-12-07-NITO.md -->

# BN254 SECURITY ADVISORY — Nito impact assessment, migration decision map, and asks (NITO → HUSH, 2026-12-07)

Status: **HANDOFF — requests a written reply** (same vehicle as ROLE2-PROVING-ASSETS-HANDOFF /
DAEMONS-NITO-RESPONSE). Written by the Nito side after the 2026-12-06 Ethereum Foundation security
advisory. Everything below was verified against live sources and our own checkouts on 2026-12-07.
Every external link was fetched and confirmed live on that date.

---

## 0. TL;DR

- The **Ethereum Foundation declared BN254 insecure against CLASSICAL (non-quantum) attackers**
  (2026-12-06, tweet + blog — links in §1). Tornado Cash users are told to withdraw; "Rollups,
  bridges and applications using BN254 proofs, **on any chain**, should re-examine their defence in
  depth." **That sentence includes every pool we have deployed on BCH.**
- The EF published **zero technical detail** — no attack vector, no PoC, no CVE, no timeline. As of
  2026-12-07 the top HN thread carries **0 technical comments** (9 points). Nobody can currently
  prove that ANY curve resists this attack. That is the gating fact in every decision below.
- Nito verdict: **this is NOT a start-over.** The role-2 transaction architecture, the wallet, the
  mixers, and the client flows survive. What cannot survive is any BN254 deployment graduating to
  production trust. Two-track plan:
  - **Track A (now):** prepare the BLS12-381 migration — the only other curve with an existing BCH
    generator (`chunked/bls12-381`) and existing ceremony tooling (snarkjs `bls12381`). **Final
    verifier cut is GATED on the EF technical disclosure.**
  - **Track B (strategic):** the bench's PQ STARK line (Tracks 8/9b) is the only option that
    survives both threat classes (classical curve breaks AND quantum). This advisory is the
    strongest argument that will ever exist for finishing it.
- Funds at risk today: **mainnet v4h ≈ 1.82 PUSD pool balance + B's 0.02** (operator unwind
  decision); the user's **0.40 PUSD is transparent at their own address — safe**; all chipnet
  pools are test value only. The EF's own cadence: "coming weeks", "Do not panic and do not rush".

---

## 1. The event — exactly what was said (and what was not)

**Tweet** — https://x.com/ethereumfndn/status/2129579712187949567 (2026-12-06, fetched via the
fxtwitter API mirror):

> "Security update: BN254 should now be treated as insecure. BN254 is an elliptic curve used by
> some zero-knowledge protocols and applications to verify proofs. This update applies to
> classical (non-quantum) attackers. Users of Tornado Cash are advised to withdraw funds over the
> coming weeks. Ethereum L1 is not at risk. ETH and tokens in normal accounts don't depend on
> BN254, so no action is needed."

**Blog** — https://blog.ethereum.org/2026/12/06/bn254-security-warning (Justin Drake, Antonio
Sanso, 2026-12-06; full text fetched):

> "Other privacy solutions, such as RAILGUN and Privacy Pools, also depend on BN254. Users should
> look to those applications for guidance. **Rollups, bridges and applications using BN254 proofs,
> on any chain, should re-examine their defence in depth.** Most Ethereum applications remain
> unaffected."

> "Tornado Cash users are recommended to calmly withdraw their funds in the coming weeks. **Do
> not panic and do not rush**: withdrawal is one transaction per deposit."

**What the EF did NOT publish:** the attack vector, any PoC, a CVE, an affected-curve scope, or a
timeline. Consequences we all must act on:

1. No one can prove today that BLS12-381 (or any other curve) resists THIS attack. The migration
   bet is the 2017 precedent (§8), not a proof.
2. The EF's own cadence is **weeks**, not hours. The measured, calm play is: triage funds, prepare
   the migration, gate the final curve commitment on the disclosure.
3. The panic in the wider community is running ahead of the published facts (HN: 0 technical
   comments as of 2026-12-07). Our responses should be calibrated to the funds at risk and the
   facts in hand, and this document is the shared baseline.

---

## 2. Threat taxonomy — settle it now (it got conflated in public discussion)

- **Classical (this advisory).** The threat that matters for curve choice. It has now hit the
  pairing-curve world twice: exTNFS in 2016 (BN254 128-bit claim → ~100-110 bits) and this 2026
  advisory (BN254 → "treat as insecure"). Both times, the industry's documented answer was a
  bigger-field curve (2017: BLS12-381) — see §8 for the full citation chain.
- **Quantum.** A separate threat. **No pairing curve is quantum-safe** — Shor's algorithm breaks
  discrete logs in all elliptic-curve groups AND all finite-field (pairing target) groups: BN254,
  BLS12-381, BN462 equally — **and BCH's own secp256k1 transaction keys equally.** If the day ever
  comes, curve choice is irrelevant and the entire chain falls together. The only proof family
  with a quantum-resistance argument is **hash-based (STARKs)** — which is exactly the bench's
  Track 8/9b line (§7), and its honest quantum figure is ~85-bit generic collision level, not 128.
- **Do not mix the two** in public comms or product decisions. The EF was explicit: the 2026-12-06
  break is "classical (non-quantum)". BLS12-381 is a CLASSICAL-security migration; the PQ line is
  the quantum-grade destination.

---

## 3. Blast radius — everything of ours that is BN254

All Nito pool infrastructure is Groth16/BN254 end to end:

| artifact | evidence |
|---|---|
| proving key family | `apps/web/public/proving/verification_key.json:3` — `"protocol": "groth16", "curve": "bn128", "nPublic": 2` |
| circuit primitives | Poseidon + BabyJubJub over the BN254 scalar field — `apps/web/src/lib/pool/notes.js:5-14` ("All arithmetic is in the BN254 scalar field") |
| role-2 generator stack | `apps/web/src/lib/pool/role2/`, `role2-3out/` (noble `@noble/curves/bn254.js`; the vendored `chunked/bn254/bn-native-sound` + `sound-si-gls`) |
| deployed programs | role-2 P2SH32 `aa203e40…` (2-out, program code sha256 `f12f9094…`); 3-out v3 `aa204a6c…10e35182ea87` (code `73cb0ccb…`) |
| 2-out assets | zkey `4a4e2543…`, wasm `8595b434…7a48`, VK `05250429…bd19` (release `role2-proving-assets-v1`) |
| 3-out assets | zkey `b0177dbe…`, wasm `c806e561…`, VK `d4ed12ee…` (release `role2-proving-assets-3out-v1`; served at `https://prover.nito.cash/assets/`) |
| vending / guard | machine `aa206b51…` (price 1,000 sats), minting guard `aa2066a2…` — both category-pinned to the BN254 program |
| blanks | category-pinned to the same program; mainnet operator reserve ~12 after the 2026-12-01 restock (guard batch `6471fb0f…`, load `57243890f…`) |

**Live registry entries** (`apps/web/src/lib/pool/registry.js`, line numbers as of 2026-12-07):

| id | registry line | network | value at risk | disposition |
|---|---|---|---|---|
| `mainnet-role2-pool4-v4h` | :72 | mainnet | **~1.82 PUSD pool (W) + 0.02 (B)** | operator decision: unwind; pause user-facing mainnet shields |
| `mainnet-pusd-pool` | :141 | mainnet | demo | label + park |
| `chipnet-role2-pool4-v4h` | :160 | chipnet | test | continue (current mission uses it) |
| `chipnet-role2-pool4-v3` | :218 | chipnet | test | continue |
| `chipnet-pusd-role2` | :306 | chipnet | test | continue (category `480e30ff…`) |
| `chipnet-pusd-role2-3out` | :352 | chipnet | test | continue (category `bc607a96…`) |
| deprecated (`chipnet-pusd-v3` :414, `chipnet-pusd-v2` :455, `gate3-demo-pool` :512) | — | mixed | none | already `deprecated` — history |

**Ceremony grade (already true before this advisory):** every deployed pool's Phase-2 setup is a
disclosed 1-of-1 demo contribution; the standing Nito-side rule has always been "**a full MPC
ceremony is mandatory before mainnet**". The advisory adds the second, independent reason no
BN254 deployment can graduate: even a perfect ceremony no longer buys security on this curve.

**User-side funds:** the 0.40 PUSD recovered in the 2026-12-01 session sits **transparent at the
user's own address — outside every pool — and is not affected.** The planned fresh-wallet mainnet
shield walkthrough (which would have moved it into the v4h pool) is PAUSED.

---

## 4. What is NOT affected (so nobody over-corrects)

- **The BCH wallet core** — secp256k1 Schnorr keys, Fulcrum, send/receive/history. (Classical
  curve health of secp256k1 is untouched by a BN254-specific break; quantum is a separate §2 topic.)
- **CashShuffle-over-Nostr** (BIP-340 Schnorr, NIP-44/59) — no pairings.
- **MetaMask/WizardConnect** — no ZK at all. **`workers/prover`** — the Halo2 **Orchard** prover
  (the Dash asset-lock path) — different curve family, untouched by a BN254 advisory.
- **The role-2 transaction architecture** — carrier (169/201 B), deposit tags, the lock/action tx
  shapes, blanks/vending/guard mechanics, scan/decode, store flows. Curve-agnostic in design; a
  curve swap is new constants + redeploy, not a redesign.

---

## 5. The alternatives map — verified against the toolchain we jointly own

| Tier | Option | Status in OUR toolchain | Timeline |
|---|---|---|---|
| **1** | **BLS12-381** | Generator EXISTS: `~/zkb/groth16_cashscript/chunked/` contains exactly two curve dirs — `bn254` and `bls12-381` (apecsdev VM listing, 2026-12-07). Ceremony tooling EXISTS: snarkjs defines both `bn128` and `bls12381` (`apps/web/node_modules/snarkjs/src/curves.js:3-28`). Measured on the bench: grouped-residue = 26 inputs / 3 txs / 204,424 B script / **160,953,436 op-cost — CHEAPER than the deployed BN254 grouped shape (42 / 5 / 328,458 B / 261,496,203)** (`chunked/grouped/README.md` @ `4571af9`, transcribed in `apps/web/src/lib/pool/BLS12-381-EXPLORATION.md`). | **the only immediate one** |
| **2** | Other pairing curves — **BN462** (the IETF memo's "prudent" co-recommendation), BLS12-377/BW6-761 | **No BCH generator.** Each = a new Script-side generator family + red-team gate. | months |
| **3** | **PQ STARK pool** (hash-based) | Already in research on the bench — Tracks 8/9b (§7). | research → product (see §7 gaps) |
| **0** | Migrate nothing today | EF cadence "weeks"; our real-value exposure ≈1.84 PUSD; unwinding mainnet mirrors the EF's own guidance for BN254 pools at our scale. | available now |

**Why BLS12-381 and nothing else in Tier 1:** it is the only curve for which (a) a BCH-script
verifier generator already exists in the same repo that produced our deployed program, (b) the
proving/ceremony stack already supports it, and (c) the bench numbers show the on-chain cost going
DOWN, not up. It is also the curve the industry ran to after the 2016 break of the same curve
family — full citation chain in §8.

---

## 6. The honest caveats on BLS12-381 (from the same sources — do not skip)

1. **It is rated slightly below 128-bit by its own cited evaluations.** IETF memo (§4.2.1): "We
   have to note that the security level of this pairing is expected to be **126 rather than 128
   bits** [GMT19]."
2. **The IETF memo's warning is now live:** "its security level close to 128-bit but it is less
   than 128-bit. **If the attack is improved even a little, BLS12_381 will not be suitable for the
   curve of the 128-bit security level.**" The 2026-12-06 advisory is exactly the "attack
   improved" scenario-class. Hence the disclosure gate: we prepare BLS12-381 now, and commit the
   final verifier cut only after the technical details land.
3. **The circuit is the long pole, not the verifier.** Our own exploration doc: circomlib's
   Poseidon and BabyJubJub are BN254 primitives; a BLS12-381 variant "needs BLS12-381-native
   equivalents (different hash, different curve for the owner key), i.e. **a different circuit —
   not a recompiled one**". Owner-key candidate on record: **Bandersnatch** ("a fast elliptic
   curve built over the BLS12-381 scalar field", IACR ePrint 2021/1152) — with its own page
   noting it "does not provide any performance improvement for either rank 1 constraint systems
   (R1CS) or multi scalar multiplication", so in-circuit cost is an open measurement, not a given.
4. **A new Phase-2 ceremony is required regardless** — and it was already mandatory before any
   mainnet-serious deployment. The advisory does not change the ceremony requirement; it removes
   the option of doing that ceremony on BN254.
5. **No proof exists today** that BLS12-381 resists the new attack. The case for it is: it was
   designed against the last attack family (exTNFS), it has survived nine years of cryptanalysis
   since, and it is the documented industry consensus destination (§8). That is a strong bet, and
   it is still a bet.

---

## 7. The PQ STARK line — what exists on the bench TODAY (all numbers from the reports)

Sources: `~/zkb/zk-verifier-bench/research/{pq-stark,pq-pool,pq-hash,plonk-kzg}/` + `TRIED.md`
(apecsdev VM, read 2026-12-07); the built sources are in `groth16_cashscript` `research/pq-pool/`
(merged at `88f0719`, branch history `wip/pool9b`). Both reports are marked **"Status: research.
Not a leaderboard entry."** — nothing deployed, nothing in REGISTRY/results.json.

**Track 8 — "a post-quantum SHA-256 STARK verifier on CashVM (Plonky3, Goldilocks)":**
- Real statement (M1): ZK depth-30 Merkle membership + nullifier + transaction binding
  (CTX = SHA-256 over the spending outputs, computed by the script). 128.06-bit soundness with ZK.
- **Fits today's standard BCH rules with no limit raises**: layout a′ = **1 tx / 12 inputs /
  98,690 B**, every input under budget (QRY role at ~91%).
- Verification discipline: 24/24 statements accepted on-chain; agreement suites **14,027
  (Rust-vs-JS) + 3,762 + 17,911 (on-chain-model) cases, zero disagreements**; tamper families
  rejected; two internal review rounds, fixes, and an independent re-review passed with minors.
- Prover: Plonky3 @ `0d80373` — **M1 ≈ 1.0 s at 4 threads (3.8 s single-thread), peak RSS 1.06 GB**
  (native Rust; browser/WASM untested).

**Track 9b — "a post-quantum shielded pool on the Track 8 STARK verifier":**
- D (deposits/queue) + W (nullifiers + root ring + funds) two-NFT covenant state; SHA-256 nullifier
  SMT depth 64; 16-slot root ring.
- **Deposit: 645 B. Permissionless flush: one 42.1 KB tx appends 16 deposits with 41 Poseidon2
  compressions computed IN SCRIPT** (4 worker inputs, busiest at 91.1%). Withdrawal: 2-tx plan
  ≈ 133 KB. Keeper fee floor f_min ≈ 2.7k sat at 1 sat/B.
- **Run end-to-end on stock BCHN 29.1.0 regtest (default relay policy): 272 deposits, 17 flushes
  (every root = the offline tree), 5 fresh proofs (2.5–5.6 s), 4 withdrawals, stale-root attempt
  rejected in mempool AND block — 299/300 transactions allowed, the single refusal being the
  deliberate attack test.** Conservation exact at the end.
- Soundness: SOUNDNESS-T9 argues L1–L7 per pool (state uniqueness, nullifier insertion, ring
  integrity, full proof verification per withdrawal, one NF per leaf, conservation, output
  binding) under H1 (SHA-256 CR), H2 (Poseidon2 CR), KS (T8's 128.06-bit), SE, G, T. Review
  verdict: **0 blockers, 0 majors, 8 minors — all documentation-level, fixed in `029d8f2`.**
- **Honest gaps:** the relayer (S5) and M1-N (S6) are **not built**; simulation extractability is
  **assumed, not proved**; the powers-batching proof (BCIKS20 Thm 7.2 + `BATCHING-PROOF.md`) is
  internally reviewed, **not externally**; fixed denomination δ (no variable amounts, no
  shielded→shielded transfers, no CashTokens/PUSD integration); anonymity set grows in chunks of
  16 within the root ring; **~85-bit is the honest quantum collision level** (128 is classical).
- `TRIED.md` eliminations (measured): Bulletproofs over secp256k1 (~250 KB, 3+ txs — "Our STARK
  is cheaper and post-quantum"); Circle STARKs/QM31 (15,076 op/multiply vs 7,449 for Goldilocks³);
  binary-field Binius/Ligerito (36–373× a prime-field multiply); Groth16 batch-verify (~13% saving,
  parked).

This is the only line that survives **both** threat classes of §2. The advisory demonstrates that
"pairing curve breaks" are recurring empirical events, not hypotheticals — which is the funding
argument for finishing S5/S6 and productizing toward PUSD.

---

## 8. References (every link fetched and verified live 2026-12-07)

**The 2016 precedent — the attack and the re-estimates:**
1. Kim, T. & Barbulescu, R., "Extended Tower Number Field Sieve: A New Complexity for the Medium
   Prime Case", CRYPTO 2016, pp. 543–571, DOI `10.1007/978-3-662-53018-4_20` — preprint
   https://eprint.iacr.org/2015/1027
2. Menezes, Sarkar & Singh, "Challenges with Assessing the Impact of NFS Advances on the Security
   of Pairing-based Cryptography", 2016 — https://eprint.iacr.org/2016/1102 (the conservative
   ~110-bit BN254 re-estimate that Zcash's blog cites)
3. Barbulescu & Duquesne, "Updating Key Size Estimations for Pairings", Journal of Cryptology,
   Jan 2018, DOI `10.1007/s00145-018-9280-5` (the ~100-bit figure; the 461-bit conservative floor)
4. Guillevic, Masson & Thomé, "Cocks–Pinch curves of embedding degrees five to eight and optimal
   ate pairing computation", DCC 88, 2020, DOI `10.1007/s10623-020-00727-w` (GMT19 — the BLS12-381
   126-bit evaluation)

**The 2017 migration — primary sources:**
5. Bowe, S. / Electric Coin Co., "BLS12-381: New zk-SNARK Elliptic Curve Construction", 2017-03-11
   — https://electriccoin.co/blog/new-snark-curve/ — "Our current curve construction has q ≈ 2^254.
   Last year, Kim and Barbulescu presented a variant of the Number Field Sieve algorithm which
   reduced a conservative estimate of the security level to around 110 bits… I spent some time
   last month designing and implementing a new pairing-friendly elliptic curve construction that
   is optimal for zk-SNARKs at the 128-bit security level… while increasing our security margins."
   The IETF memo's own reference entry for BLS12_381 **is this blog post**.
6. IETF CFRG memo "Pairing-Friendly Curves" (Sakemi et al.),
   https://datatracker.ietf.org/doc/draft-irtf-cfrg-pairing-friendly-curves/ — §4.1.3: "Zcash uses
   a BN curve (named BN128) in their library libsnark. In response to the exTNFS attacks, they
   proposed new parameters using BLS12_381…"; "Ethereum 2.0 adopted BLS12_381… Chia Network
   published their implementation… DFINITY uses mcl, and Algorand published an implementation
   which supports BLS12_381."; adoption tables (libraries: mcl, RELIC, AMCL, MIRACL, Adjoint;
   applications: Zcash, Ethereum, Chia, DFINITY, Algorand); the recommendation: "we recommend
   both BLS12_381 and BN462 in this memo in order to have a more efficient and a more prudent
   option respectively"; the BN254 line: "BN254… was adopted by a lot of cryptographic libraries
   as a parameter of the 128-bit security level, however, BN254 ensures no more than the 100-bit
   security level due to the effect of the attack."

**Adopter primary sources:**
7. Ethereum consensus specs, `specs/phase0/beacon-chain.md` — "A BLS12-381 public key, a compressed
   point in the G1 group" / "A BLS12-381 signature, a compressed point in the G2 group" —
   https://github.com/ethereum/consensus-specs/blob/master/specs/phase0/beacon-chain.md
8. EIP-2537 "Precompile for BLS12-381 curve operations" — https://eips.ethereum.org/EIPS/eip-2537
9. For contrast (the BN254 legacy layer Tornado still runs on): EIP-196 "Precompiled contracts for
   addition and scalar multiplication on the elliptic curve alt_bn128" —
   https://eips.ethereum.org/EIPS/eip-196

**The 2026 advisory:**
10. EF blog (Drake & Sanso, 2026-12-06) — https://blog.ethereum.org/2026/12/06/bn254-security-warning
11. EF tweet — https://x.com/ethereumfndn/status/2129579712187949567
12. HN signal check (2026-12-07, Algolia API): top story 9 points / **0 comments** — no public
    technical discussion of the vector exists yet.

**Bandersnatch** (owner-key candidate over the BLS12-381 scalar field): IACR ePrint 2021/1152 —
https://eprint.iacr.org/2021/1152 ("a fast elliptic curve built over the BLS12-381 scalar field";
its page notes no R1CS/MSM performance improvement — in-circuit cost is an open measurement).

**Our toolchain citation index (checkouts, not links):**
- bench VM: `~/zkb/groth16_cashscript/chunked/` (curve dirs: `bls12-381`, `bn254` + construction
  families), `~/zkb/zk-verifier-bench/research/{pq-stark,pq-pool,pq-hash,plonk-kzg,limits-table}/`
  + `TRIED.md`
- nito.cash: `apps/web/src/lib/pool/BLS12-381-EXPLORATION.md` (status: NOT STARTED — the
  measurement checklist this handoff activates), `apps/web/public/proving/verification_key.json:3`
  (`"curve": "bn128"`), `apps/web/src/lib/pool/notes.js:5-14`, `apps/web/src/lib/pool/prover.js`,
  `apps/web/src/lib/pool/registry.js` (pool table in §3),
  `apps/web/node_modules/snarkjs/src/curves.js:3-28` (`bn128` + `bls12381` both defined)

---

## 9. The two-track plan (what "move now" actually means)

**Track A — BLS12-381 migration prep (start immediately, gate the final cut):**
1. Run the `BLS12-381-EXPLORATION.md` checklist against the residue construction (constraints,
   proof size, script bytes, tx count under BCH standard-relay limits, op-cost, client-side
   proving time, on-chain cost per action, toolchain maturity, migration cost).
2. Scope the new circuit: Poseidon + owner-key curve over the BLS12-381 scalar field (Bandersnatch
   as candidate owner-key curve, measured for in-circuit cost).
3. Plan the Phase-2 MPC ceremony (mandatory before any mainnet deployment — unchanged).
4. Generate + red-team + VM-gate a role-2-shaped BLS12-381 program from `chunked/bls12-381`.
5. **GATE:** commit the final verifier cut only after the EF technical disclosure. If it
   generalizes across pairing curves, the answer is not another pairing curve — it is Track B.

**Track B — the PQ line (strategic, fund it):**
1. Read/react to Tracks 8/9b (§7). The bench has already de-risked the existence question: a PQ
   verifier with a real statement fits BCH **today** (98,690 B, no limit raises) and a deposit/
   flush/withdraw pool has run on stock BCHN.
2. Productization scope toward PUSD: variable amounts (vs fixed δ), CashTokens integration, the
   browser prover, S5 relayer, S6 M1-N, external review of `BATCHING-PROOF.md`.

**Nito-side immediate actions (this week):**
- Mainnet v4h unwind decision (≈1.84 PUSD; the tooling exists from the 2026-12-01 recovery).
- Pause the user's fresh-wallet mainnet shield walkthrough (0.40 stays transparent).
- Label all live BN254 pools `insecure-curve — demo/testnet only` in the registry/UI copy.
- Chipnet multi-wallet testing (current mission) continues — test funds, architecture survives.

---

## 10. ASKS — what we need from the Hush side (numbered, please answer in a reply doc)

1. **Attack intel:** do you have any private/embargoed detail on the attack vector (beyond the EF
   blog)? Does it generalize to BLS12-381-class curves, or is it BN-family-specific? This single
   fact decides the final curve commitment (§9 gate).
2. **Ceremony custody:** confirm the Phase-2 setups behind the role-2 assets (VK `05250429…`) and
   the 3-out assets (VK `d4ed12ee…`) are disclosed 1-of-1 demo-grade, and identify who holds the
   entropy. This determines whether the advisory adds a *third-party forgeability* exposure to
   our deployed pools, or whether the trust posture was already demo-only.
3. **BLS12-381 generator readiness:** has `chunked/bls12-381` (grouped-residue) been red-teamed
   and VM-gated to the same standard as the deployed BN254 program (26/26 red-team runs,
   lockstep vectors, pre-broadcast gate)? What effort to produce a role-2-shaped
   (carrier/tags-compatible) BLS12-381 program?
4. **Circuit primitives:** do you already have Poseidon (or Poseidon2) parameterizations and an
   owner-key curve over the BLS12-381 scalar field, with in-circuit cost measurements? This is the
   single largest cost of the migration on our side.
5. **Ceremony plan:** who runs the migration Phase-2 MPC; does Phase 1 reuse an existing public
   BLS12-381 Powers-of-Tau (name the ceremony and citation); we verified snarkjs `bls12381`
   support locally — confirm your pipeline.
6. **PQ line:** status of S5 (relayer) and S6 (M1-N); appetite + estimate to productize Track 9b
   toward PUSD (variable amounts? CashTokens? browser prover?); appetite for an external review of
   `BATCHING-PROOF.md`.
7. **Registry vehicle:** we will send updated `pool-registry.json` blocks with insecure-curve
   status notes for all six live entries (§3 table) — confirm you want them via this docs
   vehicle as before, and tell us any format changes since the role-2 entries.

---

*Prepared by the Nito side 2026-12-07 (session driven by the user's directive "we need to move
now"). The factual baseline: every claim above cites either a fetched external source (§8) or a
file path in our checkouts. Where a fact is unknowable today (the attack vector), this document
says so instead of guessing — and the decision gates are built on exactly that boundary.*
