<!-- web/pages/research/shielded-pool.vue — topic 01 (flagship deep dive) -->

<script setup lang="ts">
/* Shared shell + styles come from layouts/research.vue (user refactor 2026-11-13). */
definePageMeta({
    layout: 'research',
})

/* OpenGraph + Twitter + canonical (shared composable; per-page poster). */
useOg({
    title: `The Shielded Pool — Hush Your Money`,
    description: `A Groth16 shielded pool for CashTokens, measured on chipnet: 183,472 two-output and 184,528 three-output constraints, 2 public inputs, no consensus changes.`,
    path: '/research/shielded-pool',
    image: '/posters/research-shielded-pool.jpg',
    type: 'article',
    imageAlt: `The Shielded Pool — 183,472 constraints, 2 public inputs, reviewed sound on-chain verifier with the pool rules inside, live on chipnet`,
})

/* Scroll-reveal (shared composable). */
useReveal()

/* ── MEASURED NUMBERS ──────────────────────────────────────────────
   Every value below is a live measurement with a recorded source
   (session log / on-chain decode / snarkjs output). No estimates. */
const STATS = [
    { value: 'BLS12-381', label: 'the current curve · Groth16 · mainnet live · multi-asset', tag: 'measured', color: 'text-lime-300' },
    { value: '216,868', label: 'constraints · the multi6 generation-4 circuit', tag: 'measured', color: 'text-lime-300' },
    { value: '7,563 B', label: 'deployed multi6 program · pool rules + fee inside the proof', tag: 'measured', color: 'text-violet-300' },
    { value: '28/28 · 68/68 · 64/64', label: 'acceptance · red team · sweep — the generation-4 gates', tag: 'measured', color: 'text-white' },
    { value: '3+3', label: 'ceremony contributions · PoT + zkey · all entropies destroyed', tag: 'measured', color: 'text-cyan-300' },
    { value: '11/11', label: 'actions confirmed · the chipnet + mainnet generation-4 matrices', tag: 'measured', color: 'text-lime-300' },
    { value: '30 PUSD', label: 'shielded on mainnet · the generation-4 matrix · conservation exact', tag: 'measured', color: 'text-lime-300' },
    { value: '653 B', label: 'the note-delivery envelope · atomic in-action delivery · seed-only recovery', tag: 'measured', color: 'text-lime-300' },
    { value: '≈ $0.13', label: 'per pool action · value-independent · 60,000 sats flat', tag: 'measured', color: 'text-white' },
    { value: '247,128', label: 'the generation-3 circuit · the EF-warning migration', tag: 'measured', color: 'text-slate-400' },
    { value: '27,624 B', label: 'the prior BN254 verifier · generation 2', tag: 'cited + measured', color: 'text-slate-400' },
]

/* ── Measured results table ──────────────────────────────────────── */
const RESULTS = [
    { q: 'THE MIGRATION · the EF disclosure', v: 'On 2026-12-06 the Ethereum Foundation published a security warning declaring BN254 insecure against CLASSICAL (non-quantum) attackers — "Rollups, bridges and applications using BN254 proofs, on any chain, should re-examine their defence in depth" (no vector, no PoC, no CVE published with it). Every BN254 pool on this site — including our own deployed ones — fell inside that class. Our response, executed in one week: the full BLS12-381 migration below.', src: 'blog.ethereum.org/2026/12/06/bn254-security-warning (Drake & Sanso) · our migration record 2026-12-06 → 12-08', href: 'https://blog.ethereum.org/2026/12/06/bn254-security-warning' },
    { q: 'THE MULTI-ASSET GENERATION (4) · the circuit', v: '216,868 constraints · 2 public inputs · the multi6 circuit: Poseidon(6) t=7 note commitments carrying the full 256-bit category limbs, per-slot value conservation with the zero-flow relaxation, and THE FEE INSIDE THE PROOF — a BCH-sentinel note carves the miner fee IN-CIRCUIT, so transfer-class actions are signature-free with NO fee input UTXO at all. The 210-B wire carrier (newRoot off-wire; the packed 242-B actionHash preimage). r1cs sha256 cdf21e18… frozen.', src: 'circuits/pool-multi6_bls12381.circom · the MULTI6 build record · release role2-proving-assets-multi6-bls12381-v1', href: 'https://github.com/APECSdev/pusd-shielded-pool/tree/master/circuits' },
    { q: 'The generation-4 ceremony + release', v: 'Phase-1 REUSED (pot18_bls_final.ptau — a second powers-of-tau was never needed) + a fresh three-slot phase-2 zkey chain: Nito first, Hush second, the owner PERSONALLY third and final; every entropy piped from /dev/urandom at run time and destroyed. Final zkey f58b336d…, VK 2dead7ee…; the M2 release role2-proving-assets-multi6-bls12381-v1 re-downloaded and sha256-verified byte-exact. Witness proving ≈ 7.7–8 s per proof on the build host.', src: 'docs/MULTI-ASSET-PHASE2-CEREMONY-PACKAGE-2026-12-10-NITO.md · the GitHub release', href: 'https://github.com/APECSdev/pusd-shielded-pool/releases/tag/role2-proving-assets-multi6-bls12381-v1' },
    { q: 'The generation-4 gates', v: 'Acceptance 28/28 (7 positive shapes valid in both VM modes + all 21 rejection gates — carrier tamper, wrong category, forged commitments, replay, every class) · extended red team 68/68 (0 accepted, 45/45 owner checks) · funded liveness sweep 64/64 (min margin 6.92% consensus / 6.66% standard) — then the mandatory chipnet dress rehearsal: THE FIVE-CLASS MATRIX CONFIRMED 2026-12-11 (DS 3c9d8560… → T fe7420ff… → E 7a38fae1… → U 7e4ee58a… → DE 7e7d82ca…), conservation exact, four op-tool bugs found and fixed BEFORE mainnet.', src: 'the committed gate reports · docs/MULTI6-CHIPNET-POOL-HANDOFF-NITO-REVIEW-RESPONSE-2026-12-11.md', href: 'https://github.com/APECSdev/pusd-shielded-pool' },
    { q: 'THE MAINNET MATRIX · generation 4 · REAL PUSD', v: 'Deployed 2026-12-12 (anchor/category 4849888b… → mint afcaae78… → deploy 9fced795…, block 981,075) and ALL FIVE ACTION CLASSES run with the owner\'s real 2469acc5… PUSD under the owner\'s binding discipline (dry-run → verify → broadcast on every step; any change → redo the dry-run): DS deposit-SPAWN 8147867c… (25 PUSD, 56,047 B, 1.070 sat/B) → T bch-topup 99265788… (20,000) → T 6d6069d4… (110,000) → E transfer-fee 4f157147… (THE 60,000-SAT FEE CARVED INSIDE THE PROOF — 7 inputs, signature-free, no fee input) → U unshield 3844a2a3… (5 PUSD + 1,000 sats paid out publicly) → DE deposit-EXISTING 7d4ae7e2… (10 PUSD, the 9-input shape). CONSERVATION EXACT: 100 = 70 wallet + 30 pool; total fee burn 365,554 sats ≈ $0.77; every user change byte-predicted.', src: 'mainnet 2026-12-12 · pool-registry.json (the first entry) · explorer links live', href: 'https://explorer.selene.cash/tx/7d4ae7e2b3c72beadce8340ba078d97e5bca07421e4d096b605516621af695ee?network=mainnet' },
    { q: 'The two-token (multi2) verdict', v: 'BENCH-ONLY, BY WIRE NECESSITY — not a tooling gap: the hook pins the BCH flow exactly (fOut === fIn + bch − 2·bch·bchSign) and the E-class output-count pin forecloses a change leg, so with bch=0 every sat is pinned and a standalone two-token action leaves ZERO sats for a miner fee — it cannot relay. The two-category property is PROVEN in-circuit (the acceptance positives + the sweep\'s 12 multi scenarios); a live two-token action needs a v0.2 wire redesign (a fee-input variant trips the class dispatch + count pins). The five-class matrix IS the complete live set.', src: 'MULTI6-COVENANT-PORT-DESIGN.md — the multi2 verdict block', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/MULTI6-COVENANT-PORT-DESIGN.md' },
    { q: 'Cost per action · generation 4', v: '60,000 sats ≈ $0.13 per pool action (55.5–56.0 KB at 1.07–1.09 sat/B, mainnet-measured) — VALUE-INDEPENDENT and now FEE-SOURCE-INDEPENDENT TOO: the transfer class pays its fee from inside the proof (the sentinel note), so no separate fee UTXO, no lock tx, and no signature exists in the action at all. The multi6 premium over generation 3 is the extra witness for the in-proof fee arithmetic.', src: 'the mainnet matrix 2026-12-12 · /compare carries the full table', href: '/compare' },
    { q: 'The BLS12-381 circuit (generation 3)', v: '247,128 constraints (194,649 nonlinear + 52,479 linear — +8 over BN254\'s 247,120; the field swap is constraint-neutral, the only logic change is FieldToBE256 widening Num2Bits 254→255) · 2 public inputs · 174 private · 245,609 wires · the official-grain Poseidon (t=3 R_P=57, t=5 R_P=60) · the R2 (nullifier doubling) + R3 (free newRoot) fixes IN CIRCUIT · the nullifier set additionally enforced ON CHAIN by SHA256 SMT walk scripts', src: 'circuits/pool4_bls12381.circom · r1cs sha256 3d8bad9a… (frozen) · bls12-381/ workspace', href: 'https://github.com/APECSdev/pusd-shielded-pool/tree/master/bls12-381' },
    { q: 'The BLS12-381 ceremony', v: 'Our own powers-of-tau at power 18 (no public BLS12-381 Groth16 ptau exists) — three PoT slots, then three phase-2 zkey slots: Nito first, Hush second, the owner PERSONALLY third and final. All six entropies live-piped from /dev/urandom and destroyed, never files, never published. VK sha256 c30cf2f0…; the wasm frozen at 369ae198…; the full chain verified twice green.', src: 'docs/BLS12-381-CEREMONY-PACKAGE-2026-12-07.md — every contribution hash recorded', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/BLS12-381-CEREMONY-PACKAGE-2026-12-07.md' },
    { q: 'The deployed BLS verifier + gates', v: 'The bls-native-sound build: program 7,089 B with the pool rules inside role 2 (the six-input shape — 4 miller-chunk carriers) · acceptance 29/29 · funded-scenario sweep 64/64 (0 failed) · extended red team 68/68 (0 accepted, 45 owner checks) — RE-RUN against the DEPLOYED category bytes with the fresh reports pinning the deployed lockings (the deployed-build gate rerun, 2026-12-08).', src: 'bls12-381/verifier-build/pool-{sweep,redteam}-bls-deployed-report.json · the Nito review F1 correction executed', href: 'https://github.com/APECSdev/pusd-shielded-pool/tree/master/bls12-381/verifier-build' },
    { q: 'The first third-party client lifecycle', v: 'The nito.cash wallet client ran the first integrator-driven action set on the chipnet multi6 pool (2026-12-13, verified on chain): DS 9ca97473… → T 9cb1cc8c… → E 84760f26… → U e1dd73f6…, self-funded with their own 050b5934 stand-in category, one browser session, every action VM-gated pre-broadcast, conservation exact — the U\'s new holdings leg carries exactly 700 FT and a second category now lives in the pool\'s vault beside ours. THE MULTI-ASSET PROPERTY, demonstrated by an integrator. The same demo surfaced THE SPEND-AWARE HOLDINGS RULE for scanners: holdings are the live UTXO set at the H-locking, NEVER the tip transaction\'s outputs — the T and E classes do not touch holdings, so a tip-based read reports an empty vault (their client hit it live, fixed it spend-aware, and their U spent the DS\'s out-8 leg three transactions later as the on-chain proof). The rule is documented in the integration handoff §2.7.', src: 'docs/MULTI6-HOLDINGS-MODEL-REPORT-2026-12-11-NITO.md + our review response · Fulcrum chipnet decodes', href: 'https://explorer.selene.cash/tx/e1dd73f6d2c812f5eaa638d87ac736f7792bdcf8813eacc025b1d49af8934de3?network=chipnet' },
    { q: 'THE NOTE-DELIVERY ENVELOPE · design v2 (the float-scriptSig carrier)', v: 'Every action\'s three out-note packets (epk 32 ‖ ct 168 each, the NP02 construction) ride the BCH-float input\'s scriptSig — input 6, present in every class — as a 605-B payload push; the 653-B unlocking is head 4d5d02 (pushdata2), magic NE02, version 01, three packets, then the H-redeem push (a 6-B OP_INPUTINDEX OP_6 NUMEQUAL IF DROP ENDIF self-selector prefix + the deployed tail — the tokH input 7 executes it identically). The hook\'s M-env block (+108 B: program 7,671 B sha256 f8601793…) pins presence + shape on-chain (header/magic/version/total-size/redeem-tail); the packet CONTENT is never hashed by hook, covenant, or proof — opaque, a within-shape swap dies at the client\'s trial-decrypt. DELIVERY IS ATOMIC (the payment confirming IS the delivery — same transaction, zero reveal lag, the last action ever mined stays recoverable forever); RECOVERY IS SEED-ONLY (seed → delivery-point key → scan → trial-decrypt = every note the wallet created or received). The circuit (216,868 constraints), the ceremony and the proving assets are UNTOUCHED — the witness is envelope-blind; the walks are the deployed generation\'s construction, category-pinned (walkA aa20e0144cf3…, walkB aa20e7d68f83…, read off the deploy); the genesis commitment is byte-identical (9748c184…). Bench, both VM modes: the 7-shape class matrix + the 21 original rejection gates byte-stable + the 6-gate envelope battery (presence/magic/tail/version/push-smuggling REJECTED, content swap ACCEPTED — the opacity window) · liveness 64/64 (envelope op cost 0.5% of the float budget, 99.50% margin) · red team 73/73.', src: 'MULTI6-ENVELOPE-CARRIER-DESIGN.md (pusd-shielded-pool) · the committed bench records', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/MULTI6-ENVELOPE-CARRIER-DESIGN.md' },
    { q: 'THE EIGHT-LEG WALLET ACCEPTANCE · the Notes handling COMPLETE', v: 'Deployed by the Nito team as a SECOND chipnet pool (our deployed generation untouched — the originals stay byte-pinned as their oracle) and live as the Nito wallet\'s CHIPNET DEFAULT: anchor/category a7c68a3c… → mint 2878b867… → deploy a606d2be… @ block 372,625 (733 B; float 300,000 sats; no holdings at genesis — the first DS spawned the category). The eight legs, every leg its own fresh browser session: DS deposit 1,000 tPUSD b7ac09c4… @372,651 → DE deposit-expand 500 5e37bb89… @372,654 → T bch-topup 130,000 6c678998… @372,657 → E transfer 300 to wallet B 1233c076… @372,661 → U unshield 300 paid publicly b01f96ef… @372,665 → breceive: wallet B restored SEED-ONLY in a fresh session and received BY SCAN (the E\'s packet trial-decrypted from the confirmed action tx; 1 note, 300 FT, sealed present) → THE DESTRUCTIVE-RESTORE WIPE: the whole store wiped (14,111 B → 0), a real reload, a seed-only restore — the scan returned EVERY note (14 notes, values + spend-state exact against the pre-wipe oracle, in-pool BCH 9,000, the sealed state re-formed) → bcheck: the received note resumed across the session break. The m6Outbox stayed EMPTY — delivery is ATOMIC, the out-of-band export is RETIRED. Client side shipped + spec-pinned in nito.cash (5d848a8 → dc77f94 → 21debdf → 115504c; 139 files / 1,379 tests, 89.89% statements). Every txid + block independently re-verified on chain by Hush (chipnet.bch.ninja), and the DS\'s input-6 envelope decoded byte-for-byte: exactly 653 B.', src: 'docs/MULTI6-ENVELOPE-ACCEPTANCE-2026-12-15-NITO.md (the receipts) · the Hush on-chain decode', href: 'https://explorer.selene.cash/tx/b7ac09c41f22968ee85cafe939d517acafbcd16c893146cf7206d68b14f0cdb7?network=chipnet' },
 { q: 'THE CHIPNET MATRIX · generation 3', v: 'All three lifecycle actions CONFIRMED under the ceremony VK: DEPOSIT 2771bfc3… (54,673 B, fee 65,000 = 1.19 sat/B, 1,000 FT in) → TRANSFER 213d5011… (55,489 B, pv=0) → UNSHIELD 42d2d655… (54,600 B — the 400-FT PUBLIC PAYOUT confirmed at 42d2d655…:2). Every action: the six-input signature-free spend, every input VM-accepted consensus + standard before broadcast.', src: 'chipnet 2026-12-07 · explorer links live', href: 'https://explorer.selene.cash/tx/2771bfc3fda25d78d046c9f32a6d884f1fee9afcfa8b2bc336d4371479c95697?network=chipnet' },
    { q: 'THE MAINNET MATRIX · generation 3', v: 'The identical pipeline on mainnet, zero code changes — only the category pins: anchor 49d9b3ee… (the category) → mint 14699045… → deploy 1a379ddb… (born inside the K=16 minting guard) → DEPOSIT a3dfd7aa… (54,625 B, fee 65,000) → TRANSFER a84c299c… (54,673 B) → UNSHIELD 3ed049e6… (54,984 B — the 400-FT payout confirmed at 3ed049e6…:2, block 980,798). Final state: 600 FT shielded, 5 notes, 6 nullifier keys. The BLS12-381 pairing verification ran ON MAINNET under the three-contribution ceremony VK.', src: 'mainnet 2026-12-08 · explorer links live', href: 'https://explorer.selene.cash/tx/3ed049e6d227a215c67a5b891d801b4fbb17b64a29da3c043a2affc252c9bf60?network=mainnet' },
    { q: 'Cost per action · generation 3', v: '≈ $0.12 per pool action (64–65k sats at 1.16–1.19 sat/B) — VALUE-INDEPENDENT: 1 FT or 100,000 FT costs the same, because the fee pays for the ~54.6 KB of zero-knowledge witness, not the transfer. The BLS premium over the BN254 generation\'s ≈ $0.06 is the 4th carrier input + longer witnesses. A plain transparent CashToken transfer costs the same sub-cent class as plain BCH.', src: 'measured on our own chipnet + mainnet runs, 2026-12-07/08 · /compare carries the full table', href: '/compare' },
    { q: 'Circuit (single-asset)', v: '183,472 constraints · 107 private inputs · 181,959 wires', src: 'snarkjs r1cs info build256/pool.r1cs', href: 'https://github.com/APECSdev/pusd-shielded-pool' },
    { q: 'Circuit (3-out v3)', v: '184,528 constraints (+1,056, +0.58%) · 112 private inputs · 183,017 wires · 2 public inputs · 20.2 s compile', src: 'circom 2.2.3 --O2 on apecsdev, 2026-11-26 · circuits/pool3.circom', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/circuits/pool3.circom' },
    { q: '3-out carrier + actionHash', v: 'carrier 169 → 201 B · actionHash 8 → 9 fields (cm2) · action +32 B · r1cs 39,449,264 B · wasm 3,380,815 B', src: 'measured 2026-11-26 · v3 design', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md' },
    { q: '3-out verifier + hook + witness', v: 'BUILT: plain sound verifier 7,310 B sha256 6ec7ca8e… (6.01% std margin); hooked program 7,848 B sha256 628207b1…, locking aa200240…; hook 39,082/37,930 op, 537 B; acceptance 21/21; red team 146/0; sweep 69/69 (min 6.00% std). The Nito client 3-out witness path is built and byte-exact against the live UNSHIELD (ec31a41c…); the UI and the browser acceptance remain, while 3-out blanks ARE permissionless (vending aa2020bd…, first stranger buy 569a6e6d…); the proving assets are live on prover.nito.cash.', src: 'POOL_3OUT=1 pool-info / pool-cost / pool-test / pool-redteam / pool-sweep, 2026-11-26', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md' },
    { q: '3-out demo pool · chipnet', v: 'DEPLOYED 2f650791… (category bc607a96…, program 7,848 B sha256 73cb0ccb…, locking aa204a6c…); SHIELD e847ef56… (28,326 B, 1.059 sat/B), TRANSFER ef64f3dd… (28,389 B, 1.057 sat/B), UNSHIELD 300 ec31a41c… (28,368 B, 1.022 sat/B, out 112+84+84), a ZERO-VALUE-DUMMY transfer 30f0f9d4… (out 400+20+0) and the spend of that zero note cbfb0503… (out 200+100+100) confirmed; final state 700 FT, notes 112/84/84/20/200/100/100, 17 leaves', src: 'chipnet 2026-11-26 · docs/ROLE2-3OUT-V3-DESIGN.md §6', href: 'https://explorer.selene.cash/tx/cbfb05033282a3338fdddc6f837113a4b2ec3ad065589bc56d723f0d7ec7dadf?network=chipnet' },
    { q: 'Role-2 browser acceptance', v: 'SHIELD 1ca58773… → TRANSFER 50644d00… → UNSHIELD f52008f4… · state 760,400 FT · wallet A 19,986,800 + 600 FT, 128,323 plain, 0 blanks · pool history 48', src: 'nito.cash browser acceptance 2026-11-26 · docs/ROLE2-BROWSER-ACCEPTANCE-HANDOFF-2026-11-26.md', href: 'https://explorer.selene.cash/tx/f52008f44999f05261a905f8120900888a233e07d7cd489574909d51d0232b70?network=chipnet' },
    { q: 'Notes management · v3', v: '3-out change splitting: BUILT + DEPLOYED as a chipnet demo (SHIELD e847ef56…, TRANSFER ef64f3dd…, UNSHIELD 300 ec31a41c…); deposit path (0-in/2-out onboarding) and encrypted note delivery remain DESIGN; UNMEASURED. The nullifier gap is a DEMONSTRATED full-balance drain — see the R2-NULLIFIER-DOUBLING disclosure on this page', src: 'docs/ROLE2-3OUT-V3-DESIGN.md §6', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md' },
    { q: 'Failed acceptance locks', v: '2,200 FT + 150,000 fuel sats standing: 3db76294… is public-bootstrap-tagged (1,000 FT + 30,000 sats, sweepable); 10f26fa3…, 1946084e…, c3e21c7a…, dff42ddb… carry lost notes (1,200 FT + 120,000 sats, stuck)', src: 'docs/ROLE2-BROWSER-ACCEPTANCE-REVIEW-2026-11-26.md', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-BROWSER-ACCEPTANCE-REVIEW-2026-11-26.md' },
    { q: 'Transfer note delivery', v: 'the TRANSFER 50644d00… 400 FT recipient note is UNDELIVERED; the 169-B carrier has no encrypted note; the 201-B 3-out carrier still cannot carry a full note — the off-chain channel is UNMEASURED', src: 'nito handoff caveat 1 · v3 design', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-BROWSER-ACCEPTANCE-HANDOFF-2026-11-26.md' },
    { q: 'Public inputs', v: '2 — [merkleRoot, actionHash]', src: 'pool.r1cs + verification_key.json (ic.length = 3)', href: 'https://github.com/APECSdev/pusd-shielded-pool' },
    { q: 'Circuit (multi-asset, variant b)', v: '186,007 constraints (+1.38%) · Poseidon(6) commitments bind the full 256-bit category', src: 'circom 2.2.3 --O2 compile, 2026-11-01 build record', href: 'https://github.com/APECSdev/pusd-shielded-pool' },
    { q: 'On-chain verifier · generation 1', v: '35,626 B inside ONE standard transaction (densless-msm — withdrawn, see below)', src: 'chipnet on-chain measurement', href: 'https://explorer.selene.cash/tx/b0a488db5b7e9bac07eebc45977523cd0730ddfe078571f2e17135231e30546b?network=chipnet' },
    { q: 'Verifier soundness · generation 1', v: 'WITHDRAWN by its author 2026-10-26 — densless-msm, finding F6: the Miller slopes are not constrained by the tangent/chord equations and the terminal compares a value with itself instead of checking the B endpoint. Carried by every pool deployed before 2026-11-24 (gate3, gate6, gate6b, mainnet, nito v2/v4)', src: 'groth16_cashscript chunked/bn254/densless-msm README · issue #32', href: 'https://github.com/mr-zwets/groth16_cashscript/tree/main/chunked/bn254/densless-msm' },
    { q: 'Deployed verifier · generation 2', v: 'bch-groth16-bn254-sound-native — 27,624 B, 3 inputs, one standard tx, independently reviewed 2026-10-26 — DEPLOYED 2026-11-24 inside chipnet-role2-pool-v2-tagged (block 345,467) with the pool rules as a role-2 hook', src: 'chipnet deploy 2eaeb97f… · verifiers.md', href: 'https://explorer.selene.cash/tx/2eaeb97fc85b2ff0fdd6c6afd1d807f8a715bd92a40258fae9f0e6ce50fe83b8?network=chipnet' },
    { q: 'Covenant verifier-sibling pin', v: 'MISSING in every pool deployed before 2026-11-24 — spend() read the genesis sibling\'s unlocking at fixed offsets and never checked that input\'s locking bytecode, so a 1-byte OP_1 script at that index was ACCEPTED on the BCH-2026 VM. Resolved two ways: the generation-1 covenant got the sibling pin in source (358 B, covenant op-cost 36,805 → 42,478; gate 6/6) — and the deployed role-2 pool eliminated the sibling entirely, moving the pool rules INSIDE the verifier', src: 'pin-sibling-test.mjs — 6/6 cases · role-2 deployment 2026-11-24', href: 'https://github.com/APECSdev/pusd-shielded-pool' },
    { q: 'Role-2 hook price', v: '37,198 op standard / 36,046 op consensus · 524 B of role-2 code inside the 7,834-B program (code pin d71851a1…)', src: 'pool-cost.mjs statement→slices diff · pool-registry.json', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/wip-role2-hook/STATUS.md' },
    { q: 'Role-2 acceptance suite', v: '20/20 — including the theft replay: a valid proof consuming fuel tagged for ANOTHER action REJECTS at check 4g (deposit tags bind fuel to the funded action\'s own nullifiers)', src: 'wip-role2-hook/STATUS.md · pool-registry.json', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/wip-role2-hook/STATUS.md' },
    { q: 'Red team · deployed program', v: '146 runs, 0 accepted · both positive controls accepted', src: 'pool-redteam-tagged-report.json (verified from the committed report)', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/wip-role2-hook/pool-redteam-tagged-report.json' },
    { q: 'Liveness sweep · deployed program', v: '69 funded-pool scenarios, 0 failed · worst per-input margin 6.00% standard / 6.49% consensus · max proof nq 123', src: 'pool-sweep-tagged-report.json (verified from the committed report)', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/wip-role2-hook/pool-sweep-tagged-report.json' },
    { q: 'Role-2 action size + fee', v: '~28.1–28.2 KB per action · BARE fees 29,000–30,000 sats ≈ 1.03–1.07 sat/B, prepaid by the user\'s lock tx', src: 'POOL-DEPLOYMENT.md §16', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/docs/POOL-DEPLOYMENT.md' },
    { q: 'Witness generation (role-2)', v: '22.8 s for the deployed SHIELD witness under our ceremony zkey', src: 'wip-role2-hook/STATUS.md', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/wip-role2-hook/STATUS.md' },
    { q: 'Covenant redeem bytecode', v: '347 B — identical for every asset (category = constructor param)', src: 'decoded from transfer tx input 0 witness', href: 'https://explorer.selene.cash/tx/b0a488db5b7e9bac07eebc45977523cd0730ddfe078571f2e17135231e30546b?network=chipnet' },
    { q: 'Proof generation', v: '16.967 s (183,472) / 17.6 s (186,007) · build runner (hardware spec UNMEASURED)', src: 'snarkjs fullProve, session records', href: null },
    { q: 'Covenant op-cost (Gate 6, input 0)', v: '84,819 / 556,800 budget (15.2%)', src: 'libauth BCH-2026 VM debug on the broadcast tx', href: 'https://explorer.selene.cash/tx/fc585fc9bf6499024c89c73a2bcb945de2ec212fb36f8ffc5acb617b6636912f?network=chipnet' },
    { q: 'Verifier step op-costs (Gate 6)', v: '82.4% – 92.3% of the per-input budget', src: 'libauth BCH-2026 VM debug on the broadcast tx', href: 'https://explorer.selene.cash/tx/fc585fc9bf6499024c89c73a2bcb945de2ec212fb36f8ffc5acb617b6636912f?network=chipnet' },
    { q: 'Pool-op tx size', v: '~36.8 – 37.8 KB per shielded operation', src: 'on-chain transactions', href: 'https://explorer.selene.cash/tx/60fe613ec853043908b8dc83fac8165da5b6b7f0ef3e26a4299fd87560784273?network=chipnet' },
]

/* ── Gate-by-gate evidence ───────────────────────────────────────── */
type Gate = {
    gate: string
    title: string
    result: string
    href?: string
    hrefLabel?: string
    to?: string
    status: 'confirmed' | 'in-flight' | 'pending'
}
const GATES: Gate[] = [
    {
        gate: 'G1', title: 'Full pipeline reproduction',
        result: '4th chained TRANSFER built, proved (16.967 s) and broadcast; VM-eval passed on all 7 inputs; confirmed in block 330142.',
        href: 'https://explorer.selene.cash/tx/3e21097c212a3821fa186623eb38b1e785f9fca544e57f3f4562bdd0c6615e78?network=chipnet', hrefLabel: '3e21097c…5e78',
        status: 'confirmed',
    },
    {
        gate: 'G2', title: 'Compile-from-source parity',
        result: 'pool.r1cs + pool.wasm + pool.sym byte-identical (sha256-verified) against the canonical build256 artifacts.',
        status: 'confirmed',
    },
    {
        gate: 'G3', title: 'Path A lifecycle — fresh deploy',
        result: 'PREP → GENESIS → DEPLOY → SHIELD 1,000,000 units, all in block 330438; first pool-registry entry.',
        href: 'https://explorer.selene.cash/tx/f5927a0bb67d4688976f98483828259057bd399522a587e66e3b1099a2ab7426?network=chipnet', hrefLabel: 'f5927a0b…7426',
        status: 'confirmed',
    },
    {
        gate: 'G4', title: 'Multi-asset circuit',
        result: 'Variant (b) Poseidon(6): 186,007 constraints (+1.38%). Anti-converter negative test (1 unit moved across categories) REJECTED in-circuit.',
        status: 'confirmed',
    },
    {
        gate: 'G5', title: 'Multi-category covenant',
        result: 'All 6 tx shapes ACCEPTED on the BCH-2026 VM; worst op-cost 49,549 / 195,200 (~25%).',
        status: 'confirmed',
    },
    {
        gate: 'G6', title: 'Multi-asset E2E on chipnet',
        result: 'Fresh 1-of-1 setup + deploy + SHIELD 500,000 units of a DIFFERENT category than the pool — block 330459.',
        href: 'https://explorer.selene.cash/tx/fc585fc9bf6499024c89c73a2bcb945de2ec212fb36f8ffc5acb617b6636912f?network=chipnet', hrefLabel: 'fc585fc9…912f',
        status: 'confirmed',
    },
    {
        gate: 'G6b', title: 'Two-asset lifecycle, one pool',
        result: 'SHIELD A → SHIELD B → TRANSFER → UNSHIELD B on one multi-asset pool; all four ops VM-verified and broadcast 2026-11-10/11 — never confirmed: the op set was RBF-replaced with a fresh set and the replacements also remain unconfirmed on chain, so there is no explorer link.',
        status: 'in-flight',
    },
    {
        gate: 'G7', title: 'MPC trusted setup → mainnet',
        result: 'Perpetual Powers-of-Tau ceremony — in design. Public landing page live; monitor UI marked [demo].',
        to: '/ceremony',
        status: 'pending',
    },
]

/* ── Mainnet matrix (2026-11-20) ──────────────────────────────────
   The SAME circuit, covenant and verifier that ran on chipnet, executed on
   MAINNET with real PUSD (category 2469acc5…2544). Every tx below is a
   broadcast mainnet transaction [measured]; the shielded op was evaluated on
   all seven inputs with the libauth BCH-2026 VM before broadcast.
   Setup grade: DEMO — solo 1-of-1 ceremony, entropy published
   (c490ce06a2f364ee1ec87c75b0a8d9138e18df4e0f17b931). NOT the Gate-7 public
   ceremony; production deployment remains gated on it. */
/* ── The PERMANENT POOL lifecycle (v4h C architecture, mainnet, REAL PUSD — 2026-11-27) ── */
const V4H_LIFECYCLE = [
    {
        stage: 'Deposit',
        cls: 'stage-lime',
        dot: '#bef264',
        network: 'mainnet',
        kicker: 'the user\'s $1 enters the pool',
        bullets: [
            'pv=100 — real 2469acc5… PUSD rides the H-covenant deposit pair (in6)',
            'previously "frozen" at the H covenant — unfrozen INTO the pool',
            'balance 0 → 100 · notes 3 · nullSet 2 keys · 46,079 B · fee 1.19 sat/B',
        ],
        meta: ['7 inputs · 0 signatures', 'merkle-proof confirmed'],
        tx: '5b54fb97…',
        txFull: '5b54fb9783806fca229953dd2b3505e2d0cb5927f795611c45d1715dec48316f',
    },
    {
        stage: 'Transfer',
        cls: 'stage-cyan',
        dot: '#67e8f9',
        network: 'mainnet',
        kicker: 'the $1 moves shielded',
        bullets: [
            'pv=0 — in-notes 2 → out-notes 3, value conserved in-circuit',
            'ASSET 100 → 100 · holdings line recreated at out2',
            'nullSet 4 keys · 46,083 B · fee 1.02 sat/B',
        ],
        meta: ['append proven in-circuit', 'walkA/walkB nullifier SMT'],
        tx: '63ccd3db…',
        txFull: '63ccd3db592c07c7677deb08e297080ca2e26ed356f7ff9d1158e115778add1b',
    },
    {
        stage: 'Unshield',
        cls: 'stage-violet',
        dot: '#c4b5fd',
        network: 'mainnet',
        kicker: 'real PUSD paid out publicly',
        bullets: [
            'pv=10 — 10 units of REAL PUSD to the wallet\'s P2PKH (out3)',
            'balance 100 → 90 · holdings 90 at out2 · nullSet 6 keys',
            '46,157 B · fee 1.003 sat/B · every input VM-verified both modes',
        ],
        meta: ['public payout on mainnet', 'merkle-proof confirmed'],
        tx: 'd8a93aa2…',
        txFull: 'd8a93aa2b6250a8d37d3f9ea587a8ae5a1a61e4f662a4f9f56316bc1d4b8b4f6',
    },
]

const MAINNET_LIFECYCLE = [
    {
        stage: 'Prep',
        cls: 'stage-lime',
        dot: '#bef264',
        network: 'mainnet',
        kicker: 'pool category created',
        bullets: [
            'genesis input = any input spending a vout-0 outpoint',
            'its txid becomes the pool state-NFT category',
            'zero-value carrier — no tokens minted yet',
        ],
        meta: ['mainnet', '219 B [measured]'],
        tx: 'dd1e3506…0e7d',
        txFull: 'dd1e3506f4fb7e81dd4f9146612df1f0aff1f812378332297556653356020e7d',
    },
    {
        stage: 'Genesis',
        cls: 'stage-cyan',
        dot: '#67e8f9',
        network: 'mainnet',
        kicker: 'state NFT minted',
        bullets: [
            'mutable NFT commitment = merkle root ‖ nullifier-set hash',
            'root = 49bda9bd…830f (the proof vector\u2019s anchored root)',
            'the pool\u2019s whole state lives in 64 bytes',
        ],
        meta: ['mainnet', '459 B [measured]'],
        tx: '0a8cb008…c5c4',
        txFull: '0a8cb008cbacc618a27726e4422a61748fe5d5aa1e75c3ed379eff918441c5c4',
    },
    {
        stage: 'Deploy',
        cls: 'stage-violet',
        dot: '#c48dff',
        network: 'mainnet',
        kicker: 'covenant + verifier funded',
        bullets: [
            'P2SH32 covenant aa20a8d375c44dfa… pins poolCategory',
            '5 Groth16 verifier step UTXOs pre-funded (36,649 B)',
            '100 base units (1.00 PUSD) holdings locked under the same covenant',
        ],
        meta: ['mainnet', '909 B [measured]'],
        tx: '63ddfdd4…af7c',
        txFull: '63ddfdd4718b5186dfb0ed36ceebb66a8c5dde06ad28b291b53bd040b1f5af7c',
    },
    {
        stage: 'Transfer',
        cls: 'stage-lime',
        dot: '#bef264',
        network: 'mainnet',
        kicker: '100 base units (1.00 PUSD) shielded',
        bullets: [
            'real Groth16 proof · 2 public inputs · 183,472 constraints',
            '7 inputs VM-validated before broadcast, all OK',
            'state root advanced to d5ec91ad…d508; 100 base units (1.00 PUSD) conserved',
        ],
        meta: ['mainnet', '38,475 B · 1 sat/B [measured]'],
        tx: '4fda8a8b…544f',
        txFull: '4fda8a8b63ff2ef82cc1f5a9ad89bdcbbc86fec254e9c08bb1b874312f6b544f',
    },
]

/* ── The CURRENT pool: role-2, deposit-tagged (deployed 2026-11-24) ──
   Sources: pool-registry.json (chipnet-role2-pool-v2-tagged) + docs/POOL-DEPLOYMENT.md
   §16–§18 + docs/POOL-HANDOFF-2026-11-24-NITO-ROLE2-TAGGED.md. Every txid below is a
   CONFIRMED chipnet transaction (Selene-verified 200 this session). The minting-guard
   adoption is a custody upgrade — program, state NFT, category and notes untouched. */
const ROLE2_LIFECYCLE = [
    {
        stage: 'Deploy',
        cls: 'stage-lime',
        dot: '#bef264',
        network: 'chipnet',
        kicker: 'the pool is born',
        bullets: [
            'anchor 480e30ff… = the category → mint 5ea499ff… → deploy',
            'state NFT at :0 — the PUBLIC bootstrap root 551108f6…510f ‖ zeros',
            'minting NFT passed forward at :1 — the tag supply\'s source',
        ],
        meta: ['chipnet', 'block 345,467', 'program 7,834 B'],
        tx: '2eaeb97f…83b8',
        txFull: '2eaeb97fc85b2ff0fdd6c6afd1d807f8a715bd92a40258fae9f0e6ce50fe83b8',
    },
    {
        stage: 'Shield',
        cls: 'stage-cyan',
        dot: '#67e8f9',
        network: 'chipnet',
        kicker: '1,000,000 units enter, tagged',
        bullets: [
            'lock 97d135f9… tags the fuel: SHA256(nf0‖nf1) as NFT commitments',
            'action broadcast ATOMICALLY with its unconfirmed lock — 28,127 B',
            'balance 0 → 1,000,000 FT in the state NFT; 2 tag NFTs burned',
        ],
        meta: ['chipnet', 'fee 30,000 sats · 1.067 sat/B'],
        tx: '9d9aa97a…ccf0',
        txFull: '9d9aa97a1ccdcd6662eb934fd55c72dff17ddba8c6c152a506871f795026ccf0',
    },
    {
        stage: 'Transfer',
        cls: 'stage-violet',
        dot: '#c48dff',
        network: 'chipnet',
        kicker: 'private notes change hands',
        bullets: [
            'lock 5db06be7… (tag 620e2824…) + action, atomic',
            '28,211 B · 30,000 sats (1.063 sat/B) · public value moved: zero',
            'sender, receiver, amount: invisible on chain',
        ],
        meta: ['chipnet', 'fee 30,000 sats · 1.063 sat/B'],
        tx: '5262417b…9987',
        txFull: '5262417b7fff1b0e9f9cd60ab80625e573ac565a916ff1d451369d433bd09987',
    },
    {
        stage: 'Unshield',
        cls: 'stage-lime',
        dot: '#bef264',
        network: 'chipnet',
        kicker: '250,000 units exit, proven honest',
        bullets: [
            'lock 70ab2a1f… (tag cec1170e…) + action, atomic',
            'the public payout output EXECUTED: 250,000 FT to the wallet',
            '28,175 B · 29,000 sats (1.029 sat/B) · Hush lifecycle final root 1829766…, balance 750,000; the browser acceptance then advanced the state to f52008f4… (760,400 FT, 44 leaves)',
        ],
        meta: ['chipnet', 'payout executed'],
        tx: 'e54d19fb…8eab',
        txFull: 'e54d19fb751f60a0955ba92a0af75ad87083b2e1cb1648b4fa08312b901d8eab',
    },
]

/* Minting guard + blank vending — the custody and distribution layers (all live). */
const ROLE2_INFRA = [
    {
        kicker: 'custody, settled',
        title: 'The minting guard',
        body: 'The category\'s minting NFT is locked at the guard P2SH32 aa2066a2…, and the ONLY spendable shape recreates it at the guard\'s own locking while minting exactly K=64 NFT-only empty-commitment blanks. Burning the minting NFT and minting any fungible amount are consensus-impossible — the 100M supply is frozen; a fully compromised operator key can only choose WHEN a batch runs. Adopted live with no redeploy (block 345,503); the first guarded batch executed on chain at block 345,504 — consensus 157,733 op / standard 178,853 op, both ACCEPT.',
        buttons: [
            { label: 'adopt a5d73b4e…', href: 'https://explorer.selene.cash/tx/a5d73b4e4d4645eb8d014c59fb5ce40d58f8a661b45ccb00e40530e58bc034e4?network=chipnet' },
            { label: 'batch ad1d7845…', href: 'https://explorer.selene.cash/tx/ad1d7845cc53013ac0d0f2001b87fd78ecf2e8dcd344c3853ee242c62d3fa165?network=chipnet' },
        ],
    },
    {
        kicker: 'permissionless acquisition',
        title: 'The blank vending machine',
        body: 'A P2SH32 machine per blank with NO signature anywhere: the buyer\'s tokenless funding input pays the exact pinned price (1,000 sats) to the operator\'s P2PKH and the blank is delivered to the funding input\'s OWN locking — the blank follows the money. Proven live by a total stranger: the load put 2 blanks in the machine (block 345,663) and a key never seen by the operator bought BOTH (blocks 345,664 and 345,666) using only its own signature — the covenant executed on chain, 7,545 op consensus / 8,057 op standard, both ACCEPT.',
        buttons: [
            { label: 'load 460a6f2a…', href: 'https://explorer.selene.cash/tx/460a6f2a1418e6312df2cb6bec12ef771cc913b507173c18cf74f3b9be535d18?network=chipnet' },
            { label: 'buy bc2c326e…', href: 'https://explorer.selene.cash/tx/bc2c326e9c86301cf20275a6a1e2374a04988a9c6cb1e9fb88159aaae718dec6?network=chipnet' },
        ],
    },
]

/* ── Live pools (from pool-registry.json) ────────────────────────── */
/* Explorer: Selene (user directive 2026-11-13 — imaginary.cash is FALLBACK ONLY, never primary). */
const EXPLORER = 'https://explorer.selene.cash/tx/'
const NETQ = '?network=chipnet'
const MAINNET_NETQ = '?network=mainnet'
const POOLS = [
    {
        name: 'mainnet-multi6-pool-bls12381',
        cat: '4849888b…eb3a',
        catFull: '4849888b607807b60b9d508de1867cbc4cbb92f0e88b8dba19e2faaac028eb3a',
        locking: 'aa201540…7e70a87',
        lockingFull: 'aa20154008aab5c4865d28ce5b89c13ce731716db055e440c50d7fa94ee51fb7e70a87',
        root: 'the multi6 genesis (LE32(zh_bls[20]) ‖ EMPTY_NULL_ROOT)',
        firstOp: 'DEPLOYED 2026-12-12 · generation 4 · multi-asset · REAL PUSD · block 981,075',
        tx: '9fced795…0777',
        txFull: '9fced795f1b32c9286e6d9f9c5f75d44666414dda9f3c5e25541564da8201077',
        badge: 'badge-done',
        badgeLabel: 'deployed · current · MAINNET · multi-asset · REAL PUSD',
        note: 'THE CURRENT GENERATION: the multi6 pool — multi-asset (Poseidon(6) t=7 notes carry the full category limbs) with THE FEE INSIDE THE PROOF (a BCH-sentinel note carves the miner fee in-circuit). Program 7,563 B sha256 9cecfa3b…, walkA aa20eca9…, walkB aa2068d78…, H-locking aa2086d02…; NFT-only mint (acquisition is structural — no blanks, no guard, no vending). THE FULL FIVE-CLASS ACTION MATRIX ran with the owner\'s REAL 2469acc5… PUSD on 2026-12-12 under the three-slot ceremony VK (Nito → Hush → the owner personally; phase-1 reused; all zkey entropies destroyed): DS 8147867c… (25 PUSD) → T 99265788… → T 6d6069d4… → E 4f157147… (the in-proof fee carve — signature-free, no fee input) → U 3844a2a3… (5 PUSD paid out publicly) → DE 7d4ae7e2… (10 PUSD, the 9-input shape). Final state: 30 PUSD shielded (holdings 30 FT = live notes 13+7+5+5, conservation exact), float 164,000 sats, 18 leaves. Fees 60,000 sats ≈ $0.13 per action, value-independent.',
    },
    {
        name: 'chipnet-multi6-pool-bls12381',
        cat: '7593befd…021b',
        catFull: '7593befdbbd0afa5b8711d4169e1d41a00986ab59ee881d4590a79e56d9c021b',
        locking: 'aa20509f…e8187',
        lockingFull: 'aa20509f4d66b33a17334d70f6dab0c082d18ae39762c68c1be06ef04636f0704e8187',
        root: 'the multi6 genesis (LE32(zh_bls[20]) ‖ EMPTY_NULL_ROOT)',
        firstOp: 'DEPLOYED 2026-12-11 · generation 4 · the five-class dress rehearsal · block 367,758',
        tx: 'd5e33ce2…b779',
        txFull: 'd5e33ce23871e2fd10e4587e45c2a2d240f881454797a5bda2f094cf651fb779',
        badge: 'badge-done',
        badgeLabel: 'dress rehearsal · five classes · passed',
        note: 'The mandatory chipnet dress rehearsal, one day before mainnet: the identical program (7,563 B sha256 e855d7ec… under this category\'s pins) and THE FIVE-CLASS MATRIX CONFIRMED with conservation exact — DS 3c9d8560… (55,473 B, exactly 1.000 sat/B) → T fe7420ff… → E 7a38fae1… → U 7e4ee58a… → DE 7e7d82ca… (the 9-in shape). Four op-tool bugs were found here and fixed BEFORE mainnet (the fee-pad, the coverage convergence, the state-note normalization, the DE outpoint order — all in the rehearsal record). This is the pool the nito.cash multi6 integration handoff targets (docs/MULTI6-CHIPNET-POOL-INTEGRATION-HANDOFF-2026-12-10-NITO.md). THE INTEGRATOR RECORD (2026-12-13, verified on chain): the Nito client completed THE FIRST THIRD-PARTY WALLET-INTEGRATED LIFECYCLE on this pool — a self-funded four-action demo (their own 050b5934 stand-in category), one browser session, every action VM-gated pre-broadcast: DS 9ca97473 (b369255) → T 9cb1cc8c (b369258) → E 84760f26 (b369261) → U e1dd73f6 (b369264), conservation exact (the U\'s holdings leg carries exactly 700 FT) — and a SECOND CATEGORY now lives in the vault beside our 7,000-FT 56f3a4e1 leg: the multi-asset property, demonstrated by an integrator. The demo also surfaced THE SPEND-AWARE HOLDINGS RULE (holdings = the live UTXO set at the H-locking, never the tip transaction\'s outputs — the T and E classes never touch holdings; their U spent the DS\'s out-8 leg three transactions after it was created), now documented in the integration handoff §2.7.',
    },
    {
        name: 'chipnet-multi6-envelope-pool-bls12381',
        cat: 'a7c68a3c…c26b',
        catFull: 'a7c68a3ced4e78bb62a847b1a26099e4b596f64f7b25574a8be6338b7c24c26b',
        locking: 'aa205cdd…e89087',
        lockingFull: 'aa205cdda864d104d0512d0598aeced1a631be9dbc05e3ec392d05b8c9302e9de89087',
        root: 'the multi6 genesis (LE32(zh_bls[20]) ‖ EMPTY_NULL_ROOT) — byte-identical to the deployed generation',
        firstOp: 'DEPLOYED 2026-12-13 · generation 4 design v2 · the note-delivery envelope · block 372,625',
        tx: 'a606d2be…ca34',
        txFull: 'a606d2be06bc371aeb7e0faec308d0550ebd0e73eafbc09162ce68b631a7ca34',
        badge: 'badge-done',
        badgeLabel: 'the Nito wallet\'s chipnet default · accepted end-to-end',
        note: 'THE ENVELOPE REVISION (design v2, deployed by the Nito team): the same multi-asset generation-4 pool PLUS in-action note delivery — every action\'s three out-note packets (epk 32 ‖ ct 168, the NP02 construction) ride the BCH-float input\'s scriptSig (input 6, present in every class) as a 653-B push (head 4d5d02, magic NE02, ver 01, then the H-redeem with its 6-B self-selector prefix); the hook\'s M-env block pins presence + shape (program 7,671 B sha256 f8601793… = the deployed 7,563 B + the 108-B block), the packet content is never hashed — opaque, tamper dies at trial-decrypt. Delivery ATOMIC (the payment confirming IS the delivery — zero reveal lag, the last action ever mined stays recoverable); recovery SEED-ONLY (scan → trial-decrypt); the circuit, ceremony + proving assets UNTOUCHED (zkey f58b336d… reused — the witness is envelope-blind); walkA aa20e0144cf3…, walkB aa20e7d68f83… (the deployed generation\'s walk construction, category-pinned); env H aa20ef09ddba…; float 300,000 sats, no holdings at genesis. THE EIGHT-LEG WALLET ACCEPTANCE PASSED (all confirmed; every txid + block re-verified on chain by Hush): DS 1,000 tPUSD b7ac09c4… @372,651 → DE 500 5e37bb89… @372,654 → T 6c678998… @372,657 → E 300 to wallet B 1233c076… @372,661 → U 300 public b01f96ef… @372,665 → breceive (seed-only fresh-session receive BY SCAN) → THE DESTRUCTIVE-RESTORE WIPE (store wiped 14,111 B → 0; seed-only restore returned EVERY note — 14 notes, values + spend-state exact, sealed re-formed) → bcheck (the cross-session resume). The m6Outbox stayed EMPTY — the out-of-band export RETIRED. The receipts: docs/MULTI6-ENVELOPE-ACCEPTANCE-2026-12-15-NITO.md; the design of record: MULTI6-ENVELOPE-CARRIER-DESIGN.md (pusd-shielded-pool).',
    },
    {
        name: 'mainnet-role2-pool-bls12381',
        cat: '49d9b3ee…1ce8',
        catFull: '49d9b3ee70889bb0854ebd5f9d6616877695e4512e8840a7cf24800893bb1ce8',
        locking: 'aa2002f0…c6df',
        lockingFull: 'aa2002f020d6bb913fd526f899189466af5f8ebd396c6a4f582ee82bfc80238c6fdf87',
        root: 'the BLS genesis (LE32(zh_bls[20]) ‖ EMPTY_NULL_ROOT)',
        firstOp: 'DEPLOYED 2026-12-08 · generation 3 · BLS12-381 · block 980,777',
        tx: '1a379ddb…45cf',
        txFull: '1a379ddb0538148c7b52392f7c905de3f802f79aba6dc7780506f19b06ce45cf',
        badge: 'badge-done',
        badgeLabel: 'generation 3 · superseded by generation 4',
        note: 'The generation-3 BLS12-381 pool, deployed on mainnet after the Ethereum Foundation\'s 2026-12-06 BN254 security warning. Program 7,089 B with the pool rules inside role 2, the six-input signature-free shape (4 miller-chunk carriers), the R2/R3 fixes in-circuit PLUS the on-chain SHA256 nullifier-SMT walk scripts, born inside the K=16 minting guard (the batch 4926a4f6…). The FULL matrix CONFIRMED under the three-contribution ceremony VK (Nito → Hush → the owner personally; all six entropies destroyed): DEPOSIT a3dfd7aa… → TRANSFER a84c299c… → UNSHIELD 3ed049e6… (the 400-FT public payout confirmed at 3ed049e6…:2, block 980,798; final state 600 FT shielded). Fees ≈ $0.12 per action, value-independent, 1.16–1.19 sat/B.',
    },
    {
        name: 'chipnet-role2-pool-bls12381',
        cat: '56f3a4e1…b94f',
        catFull: '56f3a4e1e6fb1ca7bf53230fb8dc7a8da432102399ffe0280891c244a9efb94f',
        locking: 'aa20172e…3ef8',
        lockingFull: 'aa20172e0095513d5f078d0f702e3b370bf3a4f9fa10b5ab67070d2b44d9822de3ef87',
        root: 'the BLS genesis (LE32(zh_bls[20]) ‖ EMPTY_NULL_ROOT)',
        firstOp: 'DEPLOYED 2026-12-07 · generation 3 · BLS12-381 · the dress rehearsal',
        tx: '22258f58…f2a0',
        txFull: '22258f58930476c9c957b9a165ad8f40412452ba41996c04267aadcaf215f2a0',
        badge: 'badge-done',
        badgeLabel: 'dress rehearsal · BLS12-381 · passed',
        note: 'The BLS12-381 dress rehearsal, one day before mainnet: the same program (7,089 B under this category\'s pins), the K=64 guard, and the full matrix CONFIRMED — DEPOSIT 2771bfc3… → TRANSFER 213d5011… → UNSHIELD 42d2d655… (the 400-FT payout at 42d2d655…:2). This is the pool the nito.cash client integration handoff targets (docs/BLS12-381-CHIPNET-HANDOFF-2026-12-08-NITO.md).',
    },
    {
        name: 'mainnet-pusd-v4h-permanent',
        cat: '324b1dbf…5814',
        catFull: '324b1dbfb05c605937f7e68f62210102beacc8b0ece0537e5bde04e90a875814',
        locking: 'aa2006d76…c987',
        lockingFull: 'aa2006d764d4a149900fe8cbe2a0b01753643b21bda74b0fc76018172bfc098dc3c987',
        root: 'the EMPTY depth-20 tree (genesis)',
        firstOp: 'DEPLOYED 2026-11-27 · v4h C architecture · born-guarded · REAL PUSD',
        tx: '61022b8b…f944',
        txFull: '61022b8b46087f2a5c5b49ae9782d05a316807726cc078995b2291e500efc944',
        badge: 'badge-done',
        badgeLabel: 'BN254 · superseded by generations 3–4',
        note: 'THE PERMANENT POOL (BN254, superseded by the BLS12-381 generations above after the EF warning): the C architecture — a fresh valueless pool category (state NFT + 16 guard blanks) with the ASSET (real 2469acc5… PUSD, a category we do not own) riding the H-covenant holdings/deposit pair. 96-B state commitment [noteRoot ‖ nullSetRoot ‖ balance]. The FULL lifecycle ran on mainnet with REAL PUSD under the three-contribution chain (final VK f6b49cc0…): DEPOSIT 5b54fb97… (pv=100, the previously-frozen $1 unfrozen INTO the pool) → TRANSFER 63ccd3db… (pv=0) → UNSHIELD d8a93aa2… (pv=10 paid out publicly). Every action: 7 signature-free inputs, VM-evaluated in both modes pre-broadcast, merkle-proof confirmed. The chipnet dress rehearsal ran first (deposit 5fca6027… → transfer df6e80c0… → unshield 6c930969…, all confirmed). Proving assets: role2-proving-assets-v3-v1.',
    },
    {
        name: 'chipnet-role2-pool-v4h-rehearsal',
        cat: '654d3230…87d5',
        catFull: '654d323009ec4f4af3805257fc281b46f47b3624a86a3a8357cff78a0d5687d5',
        locking: 'aa206b8a…6887',
        lockingFull: 'aa206b8a685dcfb83db7c7fa9767e5fdc2ed3ce24ca01a6e2648bbdfd0eafe712b6887',
        root: 'the EMPTY depth-20 tree (genesis)',
        firstOp: 'DEPLOYED 2026-11-27 · v4h rehearsal · zero user value',
        tx: '7648c6ca…6a75b',
        txFull: '7648c6ca03940c16ea34ebec44b4c4f8faa1c0f9fdc8fc3bb97f1e769926a75b',
        badge: 'badge-done',
        badgeLabel: 'rehearsal · passed',
        note: 'The mandatory chipnet dress rehearsal (the standing user order before mainnet value ops): the identical v4h architecture with the chipnet e56c0a85… FT as the asset — DEPOSIT 5fca6027… (pv=1,000) → TRANSFER df6e80c0… → UNSHIELD 6c930969… (200 paid out publicly), all confirmed with merkle proofs. This is where the lock-tool in5 off-by-one was reproduced and then fixed at the source.',
    },
    {
        name: 'mainnet-pool5-links',
        cat: '0631da2b…e169',
        catFull: '0631da2b91b7b04d83eecc9b6d764998f2c5b22495fbd34f896141d30e7ee169',
        locking: 'aa20c654…d2587',
        lockingFull: 'aa20c654d3e8e7ac8b4229dec4d0948aa8bafe1baad73edda3dd2aa21ab01bcd9d2587',
        root: '72936d2a… (the {1,0} honest seed)',
        firstOp: 'DEPLOYED 2026-11-27 · old-gen demo · the announcement\'s three links',
        tx: 'd122abab…66fcd',
        txFull: 'd122ababa767e9b0d878c43f305a13ad891c2099f20890967ae1f49ba6366fcd',
        badge: 'badge-done',
        badgeLabel: 'demo · the three links',
        note: 'The old-gen (Gate-5-form) mainnet pool built in one evening for the bitcoincashresearch announcement\'s three REAL-PUSD links: SHIELD 627013ca… (the user\'s 4 units) → TRANSFER 4fda8a8b… (the confirmed 100-PUSD op from the 11-20 pool) → UNSHIELD 998a0474… (2 PUSD paid out publicly). Built because the 11-20 pool\'s covenant carried vestigial v1 balance arithmetic (pv≠0 impossible) and its terminal pinned TXINPUTCOUNT==7 with fee-starved steps — both measured, both documented in the repo. DEMO ONLY: the old 2-in/2-out circuit (no nullifier set) under the withdrawn F6 verifier and the 1-of-1 solo ceremony.',
    },
    {
        name: 'chipnet-role2-pool-v2-tagged',
        cat: '480e30ff…b9d0',
        catFull: '480e30ff1d3f5f0b6fe9dd2dbe363b1776f61566f29a395628d0b50abd01b9d0',
        locking: 'aa203e40…2987',
        lockingFull: 'aa203e40b64cff154d4b3305e8c8cc4e3174bc595ad74342a8445a9a7798b7be3a2987',
        root: '551108f6…510f',
        firstOp: 'DEPLOYED 2026-11-24 · role-2 · reviewed sound verifier · block 345,467',
        tx: '2eaeb97f…83b8',
        txFull: '2eaeb97fc85b2ff0fdd6c6afd1d807f8a715bd92a40258fae9f0e6ce50fe83b8',
        badge: 'badge-done',
        badgeLabel: 'BN254 · superseded',
        note: 'The current generation: the pool rules run INSIDE the independently reviewed sound verifier as a role-2 hook (program 7,834 B, locking aa203e40…). Signature-free 3-input actions — every pool UTXO spends the one program P2SH32; there is no separate covenant and no step fleet. Deposit tags (checks 4c+4g) bind the fuel to the funded action\'s own nullifiers — the theft replay REJECTS at 4g. Minting guard + permissionless blank vending live (see above). Full lifecycle confirmed: SHIELD 9d9aa97a… → TRANSFER 5262417b… → UNSHIELD 250,000 e54d19fb… (payout executed), each broadcast atomically with its tagged lock. Under OUR solo-ceremony VK (sha256 05250429…). The nito.cash browser acceptance then ran the full lifecycle through the real UI: SHIELD 1ca58773… → TRANSFER 50644d00… → UNSHIELD f52008f4… (state 760,400 FT, 44 leaves; wallet A 19,986,800 + 600 FT). The 400 FT transfer note is undelivered; four failed locks (1,200 FT + 120,000 sats) are stuck, one (3db76294…, 1,000 FT + 30,000 sats) is sweepable. The 3-out v3 is the next generation — see Notes Management.',
    },
    {
        name: 'chipnet-role2-pool',
        cat: 'b6ee4196…eb72',
        catFull: 'b6ee4196da1b0e3d548a03ea86a63d61445cd38d74300b2f7a8725eea05ceb72',
        locking: 'aa20cd37…cd87',
        lockingFull: 'aa20cd37fe80b308ae414c2d342dae482256548f7280918b4b1946057f1b631d4acd87',
        root: '551108f6…510f',
        firstOp: 'DEPLOYED 2026-11-24 · role-2 · untagged · block 345,413',
        tx: 'f8f215c3…3319',
        txFull: 'f8f215c3826b763805c71f0ee281b406cfa2e0d944f541dfdc3ae56e473b3319',
        badge: 'badge-wait',
        badgeLabel: 'superseded',
        note: 'The first role-2 deployment — full lifecycle confirmed on chain (SHIELD 582cefee… block 345,415 → TRANSFER 17f1322b… 345,423 → UNSHIELD 250,000 24cd6b42… 345,427, payout executed; final root 19318325…, balance 750,000). Superseded the same day by the tagged v2: its hook binds no author (standing fuel was consumable by any valid action between lock- and action-confirmation — user-surfaced), and its minting NFT was burned in the deploy, so it can never mint tag blanks. Its 750,000 shielded FT remain spendable.',
    },
    {
        name: 'chipnet-pusd-v4-covenant0',
        cat: '0d31da75…d664',
        catFull: '0d31da753c6855b830ea683ac11552404139008bfbfac97801fe30d31a42d664',
        locking: 'aa209dd6…5587',
        lockingFull: 'aa209dd6f6ef70c453134afd0f13f3a1aff6b9507576c97fe1649ba5aaa06abaa15587',
        root: '551108f6…510f',
        firstOp: 'DEPLOYED 2026-11-23 · covenant-at-input-0 · block 344638',
        tx: 'efd3314e…857c',
        txFull: 'efd3314edb42bddd7f7438be5dfba5ffd3da378ab13082610edd68426f38357c',
        badge: 'badge-done',
        badgeLabel: 'spendable',
        note: 'Wallet-originated actions confirmed: SHIELD 43ca7bca…2e4d (block 344641) and TRANSFER fdd2981d…7b8b (block 344646, encrypted note carrier at out[6]). Same seeded tree root as v2 — the two deploys\' state-NFT commitments are byte-identical.',
    },
    {
        name: 'chipnet-pusd-v2',
        cat: '050b5934…504a9',
        catFull: '050b5934bea9a7713e842371d8fb233b14f5596b7339fcbf8c1c7dac58c504a9',
        locking: 'aa20e6b3…5587',
        lockingFull: 'aa20e6b3af9822cdaf8d2c0744bdf51e7d61b8edd280820f661b8641d3c9844d585587',
        root: '551108f6…510f',
        firstOp: 'DEPLOYED 2026-11-22 · wallet-committed key · block 343322',
        tx: '53014fd4…66da',
        txFull: '53014fd4749ff205795e288689e12316a1497e09fc6a97bcfaa38360206766da',
        badge: 'badge-error',
        badgeLabel: 'not spendable',
        note: 'Deployed with the five-input fixture verifier program: its terminal pins inputs == 5 and its steps read input 3 as the genesis witness, while every wallet action emits seven inputs. No action can satisfy those scripts. Its pool UTXO is still the deploy output, unspent since block 343322 — zero actions. Successor: v4 above.',
    },
    {
        name: 'gate3-demo-pool',
        cat: '98690dba…b153',
        catFull: '98690dba09831a8099613ba2eb4cbe12fffa53739bdfce4978e311032a85b153',
        locking: 'aa207c0c…2087',
        lockingFull: 'aa207c0c15fbdc14dda43fb0540846e065a1bbd4076e7ab64720e64c3ecd3515208087',
        root: '2c0f5336…4525',
        firstOp: 'SHIELD 1,000,000 units · block 330438',
        tx: 'f5927a0b…7426',
        txFull: 'f5927a0bb67d4688976f98483828259057bd399522a587e66e3b1099a2ab7426',
        badge: 'badge-done',
        badgeLabel: 'deployed',
        note: '',
    },
    {
        name: 'gate6-multi-pool',
        cat: 'd85ba98a…b70a',
        catFull: 'd85ba98a8185106edd087a78bac3c5b6ba75aa0a9bfa72860dd8ed582386b70a',
        locking: 'aa201754…8e87',
        lockingFull: 'aa20175470b9d5f5ade49873c008de362cd352d2ff33c5420c4720a43d90a3f7238e87',
        root: '6fefb09c…7e20',
        firstOp: 'SHIELD 500,000 units (foreign category) · block 330459',
        tx: 'fc585fc9…912f',
        txFull: 'fc585fc9bf6499024c89c73a2bcb945de2ec212fb36f8ffc5acb617b6636912f',
        badge: 'badge-done',
        badgeLabel: 'deployed',
        note: '',
    },
]

/* ── The generation-4 action classes (the five-class matrix, mainnet, REAL PUSD,
   2026-12-12 — every tx CONFIRMED, every input VM-eval'd consensus + standard
   pre-broadcast, dry-run-then-broadcast per the owner's standing order).
   The second T is included for honesty: the sentinel note needed sizing for the
   E/U fee carves BEFORE the E could run — the correction was caught at the
   dry-run stage and restarted the dry-run chain, per the owner's order. */
const MULTI6_MATRIX = [
    {
        cls: 'DS · deposit-SPAWN',
        kicker: '25 PUSD · phantom in-notes · 8 in / 10 out',
        bullets: ['the onboarding class: no prior notes required — the in-notes are phantom, the deposit value enters as 3 fresh out-notes (12 + 13 PUSD + the 5,000-sat BCH sentinel)', 'holdings spawned at the H-locking: 25 FT of REAL PUSD, category-agnostic by construction', '56,047 B · fee 60,000 = 1.070 sat/B · the 25-PUSD user UTXO was formed by the prep tx 1894cab8…, byte-exact change 4,000'],
        tx: '8147867c…f88a',
        txFull: '8147867c0e72e0e2f799ae73f4c811fe7843f94fc5529f940f384f4f3ac6f88a',
    },
    {
        cls: 'T · bch-topup',
        kicker: '+20,000 sats into the sentinel · 8 in / 9 out',
        bullets: ['the pool accepts BCH directly: a signed user input adds sats to the in-proof sentinel note and the on-chain float in the same action', 'float 155,000 → 175,000 · sentinel note 5,000 → 25,000 · change byte-predicted 224,446', '55,776-B class · fee 60,000 = 1.076 sat/B'],
        tx: '99265788…424e',
        txFull: '992657883b5e65481f0d0ba989c017b3b605f09601fcdff5239d3e8eb6f1424e',
    },
    {
        cls: 'T · bch-topup (the sizing correction)',
        kicker: '+110,000 sats · the E/U carves need a bigger sentinel',
        bullets: ['the dry-run discipline caught it: the E/U fee carves flow through the in-proof SENTINEL NOTE, which at 25,000 was 35k short of the ~60k carve — the correction restarted the dry-run chain before any broadcast', 'sentinel 25,000 → 135,000 · float → 285,000 · change byte-predicted 54,446', '56,064-B class · fee 60,000 = 1.070 sat/B'],
        tx: '6d6069d4…446f',
        txFull: '6d6069d43135a77a86a647661f917c24f6676381460e3c95310ba71fbd9d446f',
    },
    {
        cls: 'E · transfer-fee — THE CARVE',
        kicker: '7 in / 8 out · signature-free · NO fee input',
        bullets: ['THE FLAGSHIP PROPERTY: the miner fee is carved from inside the proof — the sentinel note supplies 60,000 sats in-circuit; there is no fee UTXO, no lock tx, and no signature in the action at all', 'the 12-PUSD note splits 7 + 5 · sentinel 135,000 → 75,000 · float −60,000', '55,457 B · fee 60,000 = 1.082 sat/B — the fee paid by the pool\'s own proof'],
        tx: '4f157147…2a2b',
        txFull: '4f157147926a19483efdcf8081bc78eed5299c88bb8e224761346fb1ae1b2a2b',
    },
    {
        cls: 'U · unshield',
        kicker: '5 PUSD out publicly · 8 in / 10 out',
        bullets: ['the public payout: 5 FT of REAL PUSD + 1,000 sats to a plain P2PKH output on mainnet — visible on chain, provable from the pool', 'the carve: 61,000 sats from the sentinel (fee 60,000 + payout dust 1,000) · sentinel → 14,000 · holdings 25 → 20', '55,589 B · fee 60,000 = 1.079 sat/B · the payout confirmed at 3844a2a3…:9'],
        tx: '3844a2a3…54d8',
        txFull: '3844a2a360250e2f0c01c8448b61658b8ea404f352873b728b27aee2b69954d8',
    },
    {
        cls: 'DE · deposit-EXISTING',
        kicker: '10 PUSD into live holdings · 9 in / 10 out',
        bullets: ['the deposit class on a NON-empty holdings slot: the 10-FT user UTXO (pre-formed by the prep tx) joins the existing 20 FT — the 9-input shape, the tokH@7/user@8 wiring exercised on mainnet', 'holdings 20 → 30 FT at 7d4ae7e2…:8 — the pool ends at 30 PUSD shielded, the live notes summing to exactly 30 (13 + 7 + 5 + 5)', '55,647 B · fee 61,000 = 1.096 sat/B — the F1 finding: our partner review caught the DE burning 1,000 over the design fee (an op-tool tokH-dust double-fund, confirmed on chain, fixed same day + a burn===fee assert); the design fee 60,000 held exactly on the other five actions · change byte-predicted 4,000'],
        tx: '7d4ae7e2…95ee',
        txFull: '7d4ae7e2b3c72beadce8340ba078d97e5bca07421e4d096b605516621af695ee',
    },
]

/* ── Featured lifecycle (user directive 2026-11-13) ──────────────────
   One full pass through the pool: SHIELD → TRANSFER → UNSHIELD.
   All three txs are CONFIRMED chipnet transactions (our pool has ZERO
   mainnet txs — mainnet is gated on Gate 7, the MPC ceremony). Every
   button is honestly labeled 'chipnet'; swap the three txids when the
   mainnet deployment lands. */
const LIFECYCLE = [
    /* All three txs are CONFIRMED chipnet transactions (our pool has ZERO
       mainnet txs — mainnet is gated on Gate 7, the MPC ceremony). Every
       button carries s.network, so featuring mainnet txs later is a pure
       data swap: set network: 'mainnet' + the three mainnet txids. */
    {
        stage: 'Shield',
        cls: 'stage-lime',
        dot: '#bef264',
        network: 'chipnet',
        kicker: 'public tokens enter',
        bullets: [
            '500,000 units of asset 98690dba… enter publicly',
            'afterwards, on-chain: a note commitment only',
            'shielded asset ≠ pool category — multi-asset on the first op',
        ],
        meta: ['block 330459', '37,212 B [measured]'],
        tx: 'fc585fc9…912f',
        txFull: 'fc585fc9bf6499024c89c73a2bcb945de2ec212fb36f8ffc5acb617b6636912f',
    },
    {
        stage: 'Transfer',
        cls: 'stage-cyan',
        dot: '#67e8f9',
        network: 'chipnet',
        kicker: 'private notes change hands',
        bullets: [
            'shielded → shielded; sender, receiver, amount: invisible',
            '3 chained transfers confirmed in ONE block',
            '~36.8 KB each · no public value moved',
        ],
        meta: ['block 329764', '3 chained txs'],
        tx: '60fe613e…84273',
        txFull: '60fe613ec853043908b8dc83fac8165da5b6b7f0ef3e26a4299fd87560784273',
    },
    {
        stage: 'Unshield',
        cls: 'stage-violet',
        dot: '#c48dff',
        network: 'chipnet',
        kicker: 'value exits, proven honest',
        bullets: [
            'note spent; covenant pays the public leg',
            'Groth16 proof authorizes the spend',
            'nullifier fold archives the spends (a hash chain, not a set — see the R2-NULLIFIER-DOUBLING disclosure); stale roots block replay',
        ],
        meta: ['block 329736', 'confirmed'],
        tx: 'e90b9a56…717d',
        txFull: 'e90b9a568d6908bf507e3239cde8b5ef055f9377aa95240d14453669f784717d',
    },
]
</script>

<template>

    <!-- ── Topic hero ── -->
        <section class="relative z-10 mx-auto flex min-h-[78vh] w-full max-w-7xl flex-col items-center justify-center px-6 pb-20 pt-14 text-center">

            <NuxtLink to="/research" class="crumb animate-rise" style="animation-delay: 0.04s">
                research <span class="sep">/</span> shielded-pool
            </NuxtLink>

            <p class="animate-rise mt-6 font-mono text-[0.8rem] uppercase tracking-[0.5em] text-lime-200 sm:text-xs" style="animation-delay: 0.1s">
                topic 01 · flagship · zero-knowledge · CashTokens
            </p>

            <h1 class="animate-rise mt-6 font-display text-[clamp(2.4rem,8vw,6rem)] font-extrabold leading-[1.04] tracking-tight text-white" style="animation-delay: 0.2s">
                The <span class="text-gradient">Shielded</span><br />
                Pool
            </h1>

            <p class="animate-rise mt-6 font-mono text-[clamp(1rem,2.8vw,1.5rem)] italic text-cyan-100" style="animation-delay: 0.32s">
                Zero-knowledge payments on the UTXO model — measured, not promised.
            </p>

            <p class="animate-rise mt-8 max-w-2xl text-base leading-relaxed text-slate-100/95 sm:text-lg" style="animation-delay: 0.42s">
                A complete Groth16 shielded pool for CashTokens — note commitments, nullifiers,
                a Merkle tree, and the pool rules running <strong class="font-semibold text-white">inside</strong> a full
                on-chain Groth16 verifier — deployed and measured on Bitcoin Cash, chipnet and
                <strong class="font-semibold text-white">mainnet</strong>. <strong class="font-semibold text-white">It runs
                today</strong>: one standard transaction, one scripting VM, no fork required.
            </p>

            <div class="animate-rise mt-8 flex flex-wrap items-center justify-center gap-3" style="animation-delay: 0.5s">
                <span class="status-chip status-lime">live on mainnet</span>
                <span class="status-chip status-lime">BLS12-381 · generation 4 · multi-asset</span>
                <span class="status-chip status-cyan">no consensus changes</span>
                <span class="status-chip status-violet">asset-generic — category is a private witness</span>
                <span class="status-chip status-lime">sound verifier — deployed</span>
            </div>

            <div class="animate-rise mt-10 flex flex-col items-center gap-4 sm:flex-row" style="animation-delay: 0.58s">
                <a href="#evidence" class="btn-primary btn-pulse">
                    Read the Evidence
                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-4 w-4">
                        <path d="M5 12h14M13 6l6 6-6 6" />
                    </svg>
                </a>

                <a href="#bls-migration" class="btn-ghost">
                    The BLS12-381 Migration
                </a>

                <a href="#architecture" class="btn-ghost">
                    How It Works
                </a>
            </div>
        </section>

        <!-- ── Key numbers ── -->
        <section class="relative z-10 mx-auto w-full max-w-7xl px-6 pb-24">
            <div class="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5">
                <div v-for="(s, i) in STATS" :key="s.label" class="stat-card reveal" :style="{ transitionDelay: (i * 0.08) + 's' }">
                    <div class="font-display text-2xl font-extrabold sm:text-3xl" :class="s.color">{{ s.value }}</div>
                    <div class="mt-2 text-xs uppercase tracking-widest text-slate-100">{{ s.label }}</div>
                    <div class="mt-1 font-mono text-[0.78rem] text-slate-200">[{{ s.tag }}]</div>
                </div>
            </div>
        </section>

        <!-- ── Featured: the PERMANENT POOL (v4h C architecture, mainnet, REAL PUSD) ── -->
        <section id="permanent-pool" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">live · mainnet · real paryonusd · 2026-11-27</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    The Permanent Pool:<br />Real Stablecoin, Shielded on Bitcoin
                </h2>
                <p class="mx-auto mt-5 max-w-3xl text-base leading-relaxed text-slate-100 sm:text-lg">
                    The C architecture (<span class="font-mono text-xs text-lime-300">v4h</span>):
                    the pool keeps a fresh valueless category (state NFT + blanks — our key, no third
                    party), and the ASSET — real ParyonUSD <span class="font-mono text-xs">2469acc5…</span>, a
                    category we do NOT own — rides the H-covenant holdings/deposit pair. The state
                    commitment is 96 B: <span class="font-mono text-xs">[noteRoot ‖ nullSetRoot ‖ balance]</span>.
                    The full lifecycle ran on MAINNET with REAL PUSD — deposit, transfer, and a public
                    unshield payout — every action a signature-free 7-input spend with all inputs
                    VM-evaluated in both consensus and standard mode before broadcast, all confirmed
                    with merkle proofs. Proofs run under the three-contribution ceremony chain
                    (Nito → Hush → third; the final VK <span class="font-mono text-xs">f6b49cc0…</span>;
                    the proving assets are published as
                    <a href="https://github.com/APECSdev/pusd-shielded-pool/releases/tag/role2-proving-assets-v3-v1" target="_blank" rel="noopener" class="text-lime-300 underline decoration-lime-300/40 underline-offset-4">role2-proving-assets-v3-v1</a>).
                </p>
            </div>

            <div class="reveal mt-14 overflow-x-auto">
                <div class="flex min-w-[680px] items-start px-1">
                    <template v-for="(s, i) in V4H_LIFECYCLE" :key="s.stage">
                        <div class="life-stage">
                            <div class="stage-dot" :class="s.cls" :style="{ animationDelay: (i * 2) + 's' }">
                                <span class="font-display text-lg font-extrabold">{{ String(i + 1).padStart(2, '0') }}</span>
                            </div>
                            <h3 class="mt-5 font-display text-xl font-bold text-white">{{ s.stage }}</h3>
                            <p class="mt-1 font-mono text-[0.78rem] uppercase tracking-[0.22em] text-slate-200">{{ s.kicker }}</p>
                            <ul class="life-points" :style="{ '--dot': s.dot }">
                                <li v-for="b in s.bullets" :key="b">{{ b }}</li>
                            </ul>
                            <div class="mt-4 flex flex-wrap justify-center gap-2">
                                <span v-for="m in s.meta" :key="m" class="life-meta">{{ m }}</span>
                            </div>
                            <div class="mt-6 flex justify-center">
                                <a :href="EXPLORER + s.txFull + MAINNET_NETQ" target="_blank" rel="noopener" class="tx-btn tx-btn-lg">
                                    <span class="tx-chip">{{ s.network }}</span>
                                    <span class="tx-id">{{ s.tx }}</span>
                                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                        <path d="M7 17L17 7M9 7h8v8" />
                                    </svg>
                                </a>
                            </div>
                        </div>
                        <div v-if="i < V4H_LIFECYCLE.length - 1" class="life-seq" />
                    </template>
                </div>
            </div>

            <div class="reveal mt-12 grid gap-4 md:grid-cols-3">
                <div class="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <h3 class="font-display text-base font-bold text-white">The dress rehearsal (chipnet)</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">The mandatory chipnet rehearsal ran first — the same v4h architecture, zero user value at risk: DEPOSIT <a href="https://explorer.selene.cash/tx/5fca602751e55a9ed323fb38fe8465cf808f62775dd929617e4744df7c993005?network=chipnet" target="_blank" rel="noopener" class="font-mono text-xs text-lime-300">5fca6027…</a> (pv=1,000) → TRANSFER <a href="https://explorer.selene.cash/tx/df6e80c0a3f7621fabafbd52048e2a5dac76e53ce8e6b065def36f6a43ef3e04?network=chipnet" target="_blank" rel="noopener" class="font-mono text-xs text-lime-300">df6e80c0…</a> → UNSHIELD <a href="https://explorer.selene.cash/tx/6c9309699f86f165f5b8c00240b11c285089ffb221caa4349d11848cab19cac8?network=chipnet" target="_blank" rel="noopener" class="font-mono text-xs text-lime-300">6c930969…</a> (200 paid out publicly) — all confirmed before any mainnet value moved. [measured]</p>
                </div>
                <div class="reveal rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <h3 class="font-display text-base font-bold text-white">The bug that wasn't a protocol bug</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">The pool was believed "dead" for a day: actions passed the local VM but failed on nodes with OP_EQUALVERIFY. On-chain measurement (probe ladder <span class="font-mono text-xs">mn-ab.mjs</span>) proved both token-commitment introspection ops push raw bytes — then the real cause fell out of the state file: the lock tool recorded the in5 slot one vout off, so the action spent a wallet change output (a tokenless P2PKH source) with a covenant unlocking. Fixed at the tool source; both the mainnet and chipnet deposits then confirmed immediately. A case study in why the builder's source-synthesis trust boundary must be verified against the chain. [measured]</p>
                </div>
                <div class="reveal rounded-2xl border border-rose-400/20 bg-rose-400/[0.06] p-5">
                    <h3 class="font-display text-base font-bold text-rose-200">Posture — read this</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">The permanent pool holds REAL PUSD at demo scale — as a BN254 pool it is now SUPERSEDED by the generation-3 BLS12-381 deployment above: the Ethereum Foundation's 2026-12-06 warning covers every deployed BN254 pool, including this one. The earlier "dead pool" disclosure on this page is superseded by the measured record above: the deployed program was correct; the failure was tooling. The R2/R3/F6 disclosures below remain the governing context for every generation before v3.</p>
                </div>
            </div>
        </section>

        <!-- ── Featured: the CURRENT pool (role-2, deposit-tagged) ── -->
        <section id="bls-migration" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">generation 3 · the BLS12-381 migration · live on mainnet</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                The EF Said Move.<br />We Moved.
            </h2>
            <p class="mt-5 max-w-3xl text-sm leading-relaxed text-slate-200 sm:text-base">
                On <strong class="text-white">2026-12-06</strong> the Ethereum Foundation published a BN254 security
                warning — the curve is insecure against <strong class="text-white">classical (non-quantum) attackers</strong>, and
                "rollups, bridges and applications using BN254 proofs, on any chain" should re-examine their defences.
                That class included every pool on this page. Within one week we ran the full migration the warning demanded:
            </p>
            <div class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the circuit</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">The field swap to BLS12-381 is constraint-neutral — 247,128 constraints (+8 for the wider field-element encoding), the official-grain Poseidon, the R2/R3 fixes in-circuit, the official zero-hash ladder.</p>
                </div>
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the ceremony</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">Our own power-18 powers-of-tau (no public BLS12-381 Groth16 transcript exists), then the phase-2 zkey — three slots each: Nito first, Hush second, <strong class="text-white">the owner personally third and final</strong>. All six entropies destroyed.</p>
                </div>
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the gates</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">Acceptance 29/29 · funded-scenario sweep 64/64 · extended red team 68/68 — re-run against the DEPLOYED category bytes, the fresh reports pinning the deployed lockings (the Nito review's F1 finding, corrected and executed same-day).</p>
                </div>
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the deployments</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">The full deposit → transfer → unshield matrix CONFIRMED on chipnet (2026-12-07) and then on MAINNET (2026-12-08) — the identical pipeline, zero code changes, only the category pins. Every tx linked in the results table.</p>
                </div>
            </div>
            <p class="mt-6 max-w-3xl text-sm leading-relaxed text-slate-300">
                The six-input shape is the one structural premium: BLS12-381's pairing needs a fourth miller-chunk
                carrier input, so each action is ~54.6 KB (vs the BN254 generation's ~28 KB) at ≈ $0.12 — the fee is
                value-independent, and the on-chain nullifier SMT (the R2/R3 enforcement) now runs in dedicated walk
                scripts on every action. The honest ledger on the old BN254 PUSD: the user's transparent funds were
                recovered to the new wallet; the shielded BN254 remainder stays parked per the owner's standing order,
                with ~95 base units permanently dead (dead-session note secrets — recorded in the Nito review exchange).
            </p>
        </section>

        <!-- ── Featured: THE MULTI-ASSET GENERATION (generation 4, mainnet, REAL PUSD) ── -->
        <section id="multi-asset" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">generation 4 · the multi-asset pool · live on mainnet with real PUSD</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    One Pool. Every Asset.<br />The Fee Inside the Proof.
                </h2>
                <p class="mx-auto mt-5 max-w-3xl text-base leading-relaxed text-slate-100 sm:text-lg">
                    The multi6 generation: <strong class="font-semibold text-white">Poseidon(6) t=7 note commitments</strong> carry the
                    full 256-bit CashToken category inside every note — per-slot value conservation with the zero-flow
                    relaxation, the 210-B wire carrier — and <strong class="font-semibold text-white">the miner fee is
                    carved from inside the proof</strong> by a BCH-sentinel note. The result: transfer-class actions are
                    <strong class="font-semibold text-white">signature-free spends with no fee input UTXO at all</strong> —
                    the action pays for itself, in zero knowledge.
                </p>
            </div>

            <div class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the circuit</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">216,868 constraints · 2 public inputs · per-slot conservation with the zero-flow relaxation · the packed 242-B actionHash preimage · r1cs frozen at cdf21e18…</p>
                </div>
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the ceremony</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">Phase-1 REUSED (pot18_bls_final.ptau) + a fresh three-slot zkey chain — Nito first, Hush second, <strong class="text-white">the owner personally third and final</strong>. VK 2dead7ee…; the M2 release sha256-verified byte-exact on round-trip.</p>
                </div>
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the gates</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">Acceptance 28/28 (7 positives + all 21 rejection gates) · red team 68/68 (45/45 owner checks) · funded sweep 64/64 (min margin 6.66% standard) — then the chipnet dress rehearsal passed with conservation exact.</p>
                </div>
                <div class="stat-card reveal">
                    <div class="font-display text-lg font-extrabold text-lime-300">the matrices</div>
                    <p class="mt-2 text-xs leading-relaxed text-slate-300">The five-class matrix CONFIRMED on chipnet (2026-12-11) and then on MAINNET with the owner's real PUSD (2026-12-12): 11/11 actions, conservation exact, total fee burn 365,554 sats ≈ $0.77 for the whole program.</p>
                </div>
            </div>

            <div class="reveal mt-14">
                <div class="grid grid-cols-1 gap-6 md:grid-cols-2">
                    <template v-for="a in MULTI6_MATRIX" :key="a.tx">
                        <div class="fact-card">
                            <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">{{ a.cls }}</p>
                            <p class="mt-2 font-mono text-[0.78rem] uppercase tracking-[0.22em] text-slate-200">{{ a.kicker }}</p>
                            <ul class="life-points mt-3" style="--dot: #bef264">
                                <li v-for="b in a.bullets" :key="b">{{ b }}</li>
                            </ul>
                            <div class="mt-5 flex justify-center">
                                <a :href="EXPLORER + a.txFull + MAINNET_NETQ" target="_blank" rel="noopener" class="tx-btn tx-btn-lg">
                                    <span class="tx-chip">mainnet</span>
                                    <span class="tx-id">{{ a.tx }}</span>
                                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                        <path d="M7 17L17 7M9 7h8v8" />
                                    </svg>
                                </a>
                            </div>
                        </div>
                    </template>
                </div>
            </div>

            <p class="reveal mt-8 text-center font-mono text-[0.8rem] leading-relaxed text-slate-200">
                conservation ledger [measured]: 100 PUSD = 70 at the owner's wallet (the 65-FT reserve + the 5-FT public
                payout) + 30 shielded in the pool (holdings 30 FT = the live notes 13 + 7 + 5 + 5) · every user change
                byte-predicted (4,000 / 224,446 / 54,446 / 4,000 sats) · the two-token (multi2) class is
                <strong class="text-slate-200">bench-only by wire necessity</strong> — the hook pins every sat, so a standalone
                two-token action leaves zero for a miner fee; a live two-token action is a v0.2 wire redesign, recorded in
                MULTI6-COVENANT-PORT-DESIGN.md · the five classes above are the complete live set
            </p>
        </section>

        <section id="role2" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">generation 2 · BN254 · the architecture that survives in generation 3</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    The Generation-2 Pool:<br />Rules Inside the Verifier
                </h2>
                <p class="mx-auto mt-5 max-w-3xl text-base leading-relaxed text-slate-100 sm:text-lg">
                    The successor to every pool below: the independently reviewed
                    <span class="font-mono text-xs text-lime-300">bch-groth16-bn254-sound-native</span>
                    verifier with the pool rules running as a <strong class="font-semibold text-white">role-2 hook inside the same
                    program</strong> — no separate covenant, no step-UTXO fleet. Every pool UTXO (state NFT, deposits,
                    fee fuel) is locked to the one program P2SH32, and every action is a
                    <strong class="font-semibold text-white">signature-free 3-input spend</strong>: the script satisfaction
                    is its own authorization. Deployed on chipnet 2026-11-24 under our solo-ceremony
                    VK, with deposit tags binding fuel to the funded action, a minting guard making
                    burn and FT-inflation consensus-impossible, and permissionless blank vending —
                    all confirmed on chain.
                </p>
            </div>

            <div class="reveal mt-12">
                <svg viewBox="0 0 960 584" class="h-auto w-full" role="img" aria-label="Role-2 pool architecture: three signature-free inputs — two tagged fuel UTXOs and the state NFT — all spending one program P2SH32 that contains the reviewed sound verifier plus the role-2 hook with the pool rules; outputs are the 169-byte OP_RETURN carrier, the new state NFT, and the unshield payout.">
                    <defs>
                        <marker id="arr2" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
                            <path d="M0 0L10 5L0 10z" fill="#7dd3a8" />
                        </marker>
                    </defs>

                    <!-- Private band -->
                    <rect x="40" y="24" width="880" height="80" rx="16" fill="rgba(190,242,100,0.04)" stroke="rgba(190,242,100,0.35)" stroke-dasharray="7 5" />
                    <text x="60" y="50" font-family="Space Mono, monospace" font-size="13" fill="#bef264" letter-spacing="3">PRIVATE — WITNESSES + PROOF, NEVER ON-CHAIN</text>
                    <text x="60" y="76" font-family="Space Mono, monospace" font-size="12" fill="#e2e8f0">notes cm&#7522; · nullifiers nf&#7522; · Groth16 proof 128 B (22.8 s witness)</text>

                    <!-- Arrow: private -> program -->
                    <line x1="480" y1="104" x2="480" y2="138" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <text x="494" y="126" font-family="Space Mono, monospace" font-size="11" fill="#94a3b8">witness + proof ride the unlocking</text>

                    <!-- The one program -->
                    <rect x="230" y="144" width="500" height="168" rx="16" fill="rgba(103,232,249,0.05)" stroke="rgba(103,232,249,0.45)" />
                    <text x="480" y="176" text-anchor="middle" font-family="Space Mono, monospace" font-size="14" fill="#67e8f9" letter-spacing="2">THE ONE PROGRAM — P2SH32 aa203e40…2987</text>
                    <text x="480" y="202" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#cbd5e1">reviewed sound verifier · 27,624 B · roles 1/2/3</text>
                    <text x="480" y="224" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#bef264">role-2 hook = THE POOL RULES · 524 B · 37,198 op</text>
                    <text x="480" y="246" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#94a3b8">carrier binding · tags 4c/4g · nullifier archive · payout</text>
                    <rect x="330" y="262" width="300" height="16" rx="8" fill="rgba(190,242,100,0.14)" />
                    <text x="480" y="274" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#bef264">signature-free — the script satisfaction IS the authorization</text>

                    <!-- Inputs (left) -->
                    <rect x="40" y="340" width="200" height="56" rx="10" fill="rgba(255,255,255,0.04)" stroke="rgba(255,255,255,0.12)" />
                    <text x="140" y="362" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#e2e8f0">in0 · FUEL UTXO</text>
                    <text x="140" y="380" text-anchor="middle" font-family="Space Mono, monospace" font-size="10" fill="#94a3b8">tag = SHA256(nf0‖nf1)</text>
                    <rect x="40" y="416" width="200" height="56" rx="10" fill="rgba(255,255,255,0.04)" stroke="rgba(255,255,255,0.12)" />
                    <text x="140" y="438" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#e2e8f0">in1 · FUEL UTXO</text>
                    <text x="140" y="456" text-anchor="middle" font-family="Space Mono, monospace" font-size="10" fill="#94a3b8">tag = SHA256(nf0‖nf1)</text>
                    <rect x="40" y="492" width="200" height="56" rx="10" fill="rgba(196,141,255,0.05)" stroke="rgba(196,141,255,0.4)" />
                    <text x="140" y="514" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#c48dff">in2 · STATE NFT</text>
                    <text x="140" y="532" text-anchor="middle" font-family="Space Mono, monospace" font-size="10" fill="#94a3b8">root ‖ nullifier set · FT = balance</text>

                    <!-- Arrows: inputs -> program -->
                    <line x1="240" y1="368" x2="230" y2="250" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <line x1="240" y1="444" x2="230" y2="270" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <line x1="240" y1="520" x2="230" y2="290" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <text x="252" y="470" font-family="Space Mono, monospace" font-size="11" fill="#94a3b8">3 inputs, one locking</text>

                    <!-- Outputs (right) -->
                    <rect x="720" y="340" width="200" height="56" rx="10" fill="rgba(190,242,100,0.05)" stroke="rgba(190,242,100,0.3)" />
                    <text x="820" y="362" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#bef264">out0 · OP_RETURN carrier</text>
                    <text x="820" y="380" text-anchor="middle" font-family="Space Mono, monospace" font-size="10" fill="#94a3b8">nf0‖nf1‖cm0‖cm1‖root‖pv‖sign</text>
                    <rect x="720" y="416" width="200" height="56" rx="10" fill="rgba(196,141,255,0.05)" stroke="rgba(196,141,255,0.4)" />
                    <text x="820" y="438" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#c48dff">out1 · NEW STATE NFT</text>
                    <text x="820" y="456" text-anchor="middle" font-family="Space Mono, monospace" font-size="10" fill="#94a3b8">newRoot ‖ newNull · FT = newBalance</text>
                    <rect x="720" y="492" width="200" height="56" rx="10" fill="rgba(103,232,249,0.05)" stroke="rgba(103,232,249,0.4)" />
                    <text x="820" y="514" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#67e8f9">out2 · PAYOUT (unshield)</text>
                    <text x="820" y="532" text-anchor="middle" font-family="Space Mono, monospace" font-size="10" fill="#94a3b8">pv FT → any address · public by design</text>

                    <!-- Arrows: program -> outputs -->
                    <line x1="730" y1="250" x2="720" y2="368" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <line x1="730" y1="270" x2="720" y2="444" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <line x1="730" y1="290" x2="720" y2="520" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr2)" />
                    <text x="700" y="470" font-family="Space Mono, monospace" font-size="11" fill="#94a3b8">2 + sign outputs</text>

                    <!-- Bottom strip: chipnet context -->
                    <rect x="120" y="556" width="720" height="24" rx="12" fill="rgba(190,242,100,0.1)" stroke="rgba(190,242,100,0.4)" />
                    <text x="480" y="572" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#bef264">chipnet · deploy 2eaeb97f… block 345,467 · minting guard aa2066a2… · blank vending aa206b51…</text>
                </svg>
            </div>

            <div class="reveal mt-14">
                <div class="grid grid-cols-1 gap-6 md:grid-cols-2">
                    <template v-for="(s, i) in ROLE2_LIFECYCLE" :key="s.stage">
                        <div class="life-stage">
                            <div class="stage-dot" :class="s.cls" :style="{ animationDelay: (i * 2) + 's' }">
                                <span class="font-display text-lg font-extrabold">{{ String(i + 1).padStart(2, '0') }}</span>
                            </div>
                            <h3 class="mt-5 font-display text-xl font-bold text-white">{{ s.stage }}</h3>
                            <p class="mt-1 font-mono text-[0.78rem] uppercase tracking-[0.22em] text-slate-200">{{ s.kicker }}</p>
                            <ul class="life-points" :style="{ '--dot': s.dot }">
                                <li v-for="b in s.bullets" :key="b">{{ b }}</li>
                            </ul>
                            <div class="mt-4 flex flex-wrap justify-center gap-2">
                                <span v-for="m in s.meta" :key="m" class="life-meta">{{ m }}</span>
                            </div>
                            <div class="mt-6 flex justify-center">
                                <a :href="EXPLORER + s.txFull + NETQ" target="_blank" rel="noopener" class="tx-btn tx-btn-lg">
                                    <span class="tx-chip">{{ s.network }}</span>
                                    <span class="tx-id">{{ s.tx }}</span>
                                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                        <path d="M7 17L17 7M9 7h8v8" />
                                    </svg>
                                </a>
                            </div>
                        </div>
                    </template>
                </div>
            </div>

            <p class="reveal mt-8 text-center font-mono text-[0.8rem] leading-relaxed text-slate-200">
                every tx confirmed on chipnet [measured] · each action was broadcast ATOMICALLY with
                its tagged lock (the action spends the lock's unconfirmed outputs — first-seen wins,
                closing the theft window to ~zero) · fees are BARE per the fee policy: 1 sat/B floor,
                fuel prepaid in the lock · Hush lifecycle final state: root 1829766…, balance 750,000, notes at tree 6,7 · the nito.cash browser acceptance then advanced the state to f52008f4… (760,400 FT, 44 leaves) — see Notes Management
            </p>

            <!-- Guard + vending -->
            <div class="reveal mt-14">
                <div class="grid gap-6 lg:grid-cols-2">
                    <div v-for="infra in ROLE2_INFRA" :key="infra.title" class="fact-card">
                        <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">{{ infra.kicker }}</p>
                        <h3 class="mt-3 font-display text-xl font-bold text-white">{{ infra.title }}</h3>
                        <p class="mt-3 text-sm leading-relaxed text-slate-100">{{ infra.body }}</p>
                        <div class="mt-5 flex flex-wrap gap-3">
                            <a v-for="b in infra.buttons" :key="b.href" :href="b.href" target="_blank" rel="noopener" class="tx-btn">
                                <span class="tx-chip">tx</span>
                                <span class="tx-id">{{ b.label }}</span>
                                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                    <path d="M7 17L17 7M9 7h8v8" />
                                </svg>
                            </a>
                        </div>
                    </div>
                </div>
            </div>

            <p class="reveal mt-8 text-center font-mono text-[0.8rem] leading-relaxed text-slate-200">
                client integration: the nito.cash browser acceptance PASSED — SHIELD 1ca58773… → TRANSFER
                50644d00… → UNSHIELD f52008f4…, registry live, CI green. The next client surface is the
                3-out v3 (201-B carrier, 9-field actionHash, new VK/MPC) — the verifier and hook are
                built and a chipnet demo is live; see Notes Management ·
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-BROWSER-ACCEPTANCE-HANDOFF-2026-11-26.md" target="_blank" rel="noopener" class="src-link">browser acceptance handoff ↗</a> ·
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md" target="_blank" rel="noopener" class="src-link">v3 design ↗</a>
            </p>
        </section>

        <!-- ── Featured: MAINNET matrix (PREP → GENESIS → DEPLOY → TRANSFER) ── -->
        <section id="mainnet-matrix" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">live · mainnet</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    Live on Bitcoin Cash mainnet
                </h2>
                <p class="mt-3 font-mono text-xs text-slate-200">real PUSD · real Groth16 proof · every stage linked to its mainnet transaction [measured] · the first generation's architecture, demo grade</p>
            </div>

            <div class="reveal mt-14">
                <div class="grid grid-cols-1 gap-6 md:grid-cols-2">
                    <template v-for="(s, i) in MAINNET_LIFECYCLE" :key="s.stage">
                        <div class="life-stage">
                            <div class="stage-dot" :class="s.cls" :style="{ animationDelay: (i * 2) + 's' }">
                                <span class="font-display text-lg font-extrabold">{{ String(i + 1).padStart(2, '0') }}</span>
                            </div>
                            <h3 class="mt-5 font-display text-xl font-bold text-white">{{ s.stage }}</h3>
                            <p class="mt-1 font-mono text-[0.78rem] uppercase tracking-[0.22em] text-slate-200">{{ s.kicker }}</p>
                            <ul class="life-points" :style="{ '--dot': s.dot }">
                                <li v-for="b in s.bullets" :key="b">{{ b }}</li>
                            </ul>
                            <div class="mt-4 flex flex-wrap justify-center gap-2">
                                <span v-for="m in s.meta" :key="m" class="life-meta">{{ m }}</span>
                            </div>
                            <div class="mt-6 flex justify-center">
                                <a :href="EXPLORER + s.txFull + MAINNET_NETQ" target="_blank" rel="noopener" class="tx-btn tx-btn-lg">
                                    <span class="tx-chip">{{ s.network }}</span>
                                    <span class="tx-id">{{ s.tx }}</span>
                                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                        <path d="M7 17L17 7M9 7h8v8" />
                                    </svg>
                                </a>
                            </div>
                        </div>
                    </template>
                </div>
            </div>

            <p class="reveal mt-8 text-center font-mono text-[0.8rem] leading-relaxed text-slate-200">
                all four txs broadcast on BCH mainnet, 2026-11-20 [measured] · setup grade:
                <strong class="text-slate-200">demo — solo 1-of-1 ceremony, entropy published</strong>
                (c490ce06…17b931) · production remains gated on the
                <NuxtLink to="/ceremony" class="src-link">public ceremony</NuxtLink>
            </p>
        </section>

        <!-- ── Featured: the lifecycle (SHIELD → TRANSFER → UNSHIELD) ── -->
        <section id="lifecycle" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">01 · the first lifecycle · chipnet 2026-10</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    Shield, Transfer, Unshield
                </h2>
                <p class="mt-3 font-mono text-xs text-slate-200">the sibling-split generation's first full pass through the pool — every stage linked to the transaction that performed it [measured]</p>
            </div>

            <div class="reveal mt-14 overflow-x-auto">
                <div class="flex min-w-[680px] items-start px-1">
                    <template v-for="(s, i) in LIFECYCLE" :key="s.stage">
                        <div class="life-stage">
                            <div class="stage-dot" :class="s.cls" :style="{ animationDelay: (i * 2) + 's' }">
                                <span class="font-display text-lg font-extrabold">{{ String(i + 1).padStart(2, '0') }}</span>
                            </div>
                            <h3 class="mt-5 font-display text-xl font-bold text-white">{{ s.stage }}</h3>
                            <p class="mt-1 font-mono text-[0.78rem] uppercase tracking-[0.22em] text-slate-200">{{ s.kicker }}</p>
                            <ul class="life-points" :style="{ '--dot': s.dot }">
                                <li v-for="b in s.bullets" :key="b">{{ b }}</li>
                            </ul>
                            <div class="mt-4 flex flex-wrap justify-center gap-2">
                                <span v-for="m in s.meta" :key="m" class="life-meta">{{ m }}</span>
                            </div>
                            <div class="mt-6 flex justify-center">
                                <a :href="EXPLORER + s.txFull + NETQ" target="_blank" rel="noopener" class="tx-btn tx-btn-lg">
                                    <span class="tx-chip">{{ s.network }}</span>
                                    <span class="tx-id">{{ s.tx }}</span>
                                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                        <path d="M7 17L17 7M9 7h8v8" />
                                    </svg>
                                </a>
                            </div>
                        </div>

                        <div v-if="i < LIFECYCLE.length - 1" class="life-flow hidden md:block">
                            <span class="pulse" :class="i === 0 ? '' : i === 1 ? 'p2' : 'p3'"></span>
                        </div>
                    </template>
                </div>
            </div>

            <p class="reveal mt-8 text-center font-mono text-[0.8rem] leading-relaxed text-slate-200">
                all three txs confirmed on chipnet [measured] · the mainnet matrix above ran the same
                circuit and covenant with real PUSD · production deployment remains gated on the
                <NuxtLink to="/ceremony" class="src-link">trusted-setup ceremony</NuxtLink>
            </p>
        </section>

        <!-- ── What this is ── -->
        <section class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="grid items-start gap-12 lg:grid-cols-[1fr_1.4fr]">
                <div class="reveal">
                    <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">02 · what this is</p>
                    <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                        Payments that<br />leave no trace
                    </h2>
                </div>

                <div class="reveal space-y-6 text-base leading-relaxed text-slate-100 sm:text-lg" style="transition-delay: 0.12s">
                    <p>
                        The pool is a <strong class="font-semibold text-white">join-split state machine</strong>:
                        users deposit CashTokens publicly (<strong class="font-semibold text-white">SHIELD</strong>),
                        move them privately between notes (<strong class="font-semibold text-white">TRANSFER</strong>),
                        and withdraw them publicly (<strong class="font-semibold text-white">UNSHIELD</strong>).
                        Inside the pool, notes are commitments — value, owner and history are never
                        visible on-chain.
                    </p>
                    <p>
                        Every operation is authorized by a <strong class="font-semibold text-white">Groth16 zero-knowledge
                        proof</strong> that the transition is honest: spent notes existed in the pool's Merkle
                        tree, their nullifiers are unique, value is conserved per asset, and only the
                        owner could spend. The chain stores just two public inputs per proof:
                        the tree root and a hash binding the whole action.
                    </p>
                    <ul class="mt-4 space-y-3 text-sm sm:text-base">
                        <li class="flex gap-3">
                            <span class="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-lime-300"></span>
                            <span><strong class="text-white">Works on today's scripting:</strong> the full verifier runs as one standard transaction on the BCH 2026 VM — no CHIP, no fork, no new opcodes.</span>
                        </li>
                        <li class="flex gap-3">
                            <span class="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-cyan-300"></span>
                            <span><strong class="text-white">Asset-generic by construction:</strong> the CashToken category is a private witness — the same circuit and verifying key serve any token.</span>
                        </li>
                        <li class="flex gap-3">
                            <span class="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-violet-300"></span>
                            <span><strong class="text-white">Not a black box:</strong> covenant + verifier + circuit are all reproducible from source; the gate trail below is linked on-chain.</span>
                        </li>
                    </ul>
                </div>
            </div>

            <!-- Architecture -->
            <div id="architecture" class="reveal mt-24 text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">03 · the machine</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Architecture</h2>
                <p class="mt-3 font-mono text-xs text-slate-200">generation 1 — verifier as sibling inputs · rendered from GENERALIZED-SHIELDING.md / COVENANT-DESIGN.md · generation 2 is diagrammed in the role-2 section above · generation 3 (BLS12-381, the current) carries the same role-2 architecture forward</p>
            </div>

            <div class="reveal mt-12">
                <svg viewBox="0 0 960 520" class="h-auto w-full" role="img" aria-label="Shielded pool architecture: private witnesses feed the Groth16 circuit, whose two public inputs bind the covenant state machine and the on-chain verifier on chipnet.">
                    <defs>
                        <marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
                            <path d="M0 0L10 5L0 10z" fill="#7dd3a8" />
                        </marker>
                    </defs>

                    <!-- Private band -->
                    <rect x="40" y="28" width="880" height="104" rx="16" fill="rgba(190,242,100,0.04)" stroke="rgba(190,242,100,0.35)" stroke-dasharray="7 5" />
                    <text x="60" y="56" font-family="Space Mono, monospace" font-size="13" fill="#bef264" letter-spacing="3">PRIVATE — WITNESSES, NEVER ON-CHAIN</text>
                    <rect x="64" y="74" width="272" height="38" rx="10" fill="rgba(255,255,255,0.04)" stroke="rgba(255,255,255,0.12)" />
                    <text x="200" y="98" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#e2e8f0">C&#7522; = Poseidon(value, &#961;, r, pk)</text>
                    <rect x="356" y="74" width="248" height="38" rx="10" fill="rgba(255,255,255,0.04)" stroke="rgba(255,255,255,0.12)" />
                    <text x="480" y="98" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#e2e8f0">nf&#7522; = H(nullifierKey, &#961;)</text>
                    <rect x="624" y="74" width="272" height="38" rx="10" fill="rgba(255,255,255,0.04)" stroke="rgba(255,255,255,0.12)" />
                    <text x="760" y="98" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#e2e8f0">encrypted tag &#8594; receiver scan</text>

                    <!-- Arrow: private -> circuit -->
                    <line x1="480" y1="132" x2="480" y2="176" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr)" />
                    <text x="494" y="160" font-family="Space Mono, monospace" font-size="11" fill="#94a3b8">witnesses</text>

                    <!-- Circuit band -->
                    <rect x="200" y="182" width="560" height="120" rx="16" fill="rgba(103,232,249,0.05)" stroke="rgba(103,232,249,0.45)" />
                    <text x="480" y="214" text-anchor="middle" font-family="Space Mono, monospace" font-size="14" fill="#67e8f9" letter-spacing="2">GROTH16 JOINSPLIT CIRCUIT — pool.circom</text>
                    <text x="480" y="240" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#cbd5e1">183,472 constraints · 2 public inputs · BN254</text>
                    <text x="480" y="262" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#94a3b8">Merkle membership · value conservation · spend authorization</text>
                    <rect x="330" y="276" width="300" height="16" rx="8" fill="rgba(103,232,249,0.14)" />
                    <text x="480" y="288" text-anchor="middle" font-family="Space Mono, monospace" font-size="11" fill="#67e8f9">public: [merkleRoot, actionHash]</text>

                    <!-- Arrows: circuit -> covenant / verifier -->
                    <line x1="330" y1="302" x2="270" y2="346" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr)" />
                    <text x="118" y="332" font-family="Space Mono, monospace" font-size="11" fill="#94a3b8">actionHash</text>
                    <line x1="630" y1="302" x2="690" y2="346" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr)" />
                    <text x="716" y="332" font-family="Space Mono, monospace" font-size="11" fill="#94a3b8">proof</text>

                    <!-- Covenant box -->
                    <rect x="60" y="352" width="420" height="116" rx="16" fill="rgba(196,141,255,0.05)" stroke="rgba(196,141,255,0.45)" />
                    <text x="270" y="382" text-anchor="middle" font-family="Space Mono, monospace" font-size="14" fill="#c48dff" letter-spacing="2">ASSETPOOL COVENANT</text>
                    <text x="270" y="406" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#cbd5e1">P2SH32 · 347 B redeem (category = ctor param)</text>
                    <text x="270" y="428" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#94a3b8">state NFT { merkleRoot, nullifierSet }</text>
                    <text x="270" y="450" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#94a3b8">6-input / 7-output tx shape</text>

                    <!-- Verifier box -->
                    <rect x="540" y="352" width="360" height="116" rx="16" fill="rgba(255,255,255,0.04)" stroke="rgba(226,232,240,0.4)" />
                    <text x="720" y="382" text-anchor="middle" font-family="Space Mono, monospace" font-size="14" fill="#e2e8f0" letter-spacing="2">ON-CHAIN GROTH16 VERIFIER</text>
                    <text x="720" y="406" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#cbd5e1">35,626 B · one standard tx · BCH 2026 VM</text>
                    <text x="720" y="428" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#94a3b8">vk_x recomputed in-script</text>
                    <text x="720" y="450" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#94a3b8">5 sibling step-inputs</text>

                    <!-- Arrows: covenant + verifier -> chipnet -->
                    <line x1="270" y1="468" x2="430" y2="500" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr)" />
                    <line x1="720" y1="468" x2="560" y2="500" stroke="#7dd3a8" stroke-width="2" marker-end="url(#arr)" />

                    <!-- Chipnet strip -->
                    <rect x="280" y="492" width="400" height="24" rx="12" fill="rgba(190,242,100,0.1)" stroke="rgba(190,242,100,0.4)" />
                    <text x="480" y="508" text-anchor="middle" font-family="Space Mono, monospace" font-size="12" fill="#bef264">Bitcoin Cash chipnet — no fork · CashTokens · P2SH32</text>
                </svg>
            </div>

            <!-- One operation -->
            <div class="mt-14 grid gap-6 md:grid-cols-3">
                <div class="step-card reveal">
                    <div class="step-num text-lime-300">1</div>
                    <h3 class="mt-4 font-display text-lg font-bold text-white">Prove</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-200">
                        The wallet builds the action locally, generates the Groth16 witness
                        and proof — 22.8 s measured for the deployed role-2 witness under our
                        ceremony zkey (16.967 s for the same circuit on the build runner) —
                        and assembles one transaction.
                    </p>
                </div>

                <div class="step-card reveal" style="transition-delay: 0.12s">
                    <div class="step-num text-cyan-300">2</div>
                    <h3 class="mt-4 font-display text-lg font-bold text-white">Verify</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-200">
                        The action has three inputs, all spending the one program P2SH32 — the
                        reviewed sound verifier (27,624 B) runs inside it, and the role-2 hook
                        checks the pool rules in the same script. No signature: the script
                        satisfaction is the authorization.
                    </p>
                </div>

                <div class="step-card reveal" style="transition-delay: 0.24s">
                    <div class="step-num text-violet-300">3</div>
                    <h3 class="mt-4 font-display text-lg font-bold text-white">Settle</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-200">
                        The hook recomputes the actionHash from the on-chain carrier and binds
                        it to the proof, archives the nullifiers, adopts the new tree root in
                        the state NFT and pays the unshield leg — all in the same transaction.
                    </p>
                </div>
            </div>
        </section>

        <!-- ── Measured results ── -->
        <section id="results" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">04 · the numbers</p>
                <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Measured Results</h2>
                <p class="mt-2 font-mono text-xs text-slate-200">[ measured ] = live measurement with a recorded source · nothing on this page is estimated</p>
            </div>

            <div class="reveal mt-10 overflow-x-auto rounded-2xl border border-white/10 bg-white/[0.03] backdrop-blur">
                <table class="data-table min-w-[720px]">
                    <thead>
                        <tr>
                            <th scope="col">quantity</th>
                            <th scope="col">value</th>
                            <th scope="col">source</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="r in RESULTS" :key="r.q">
                            <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">{{ r.q }}</td>
                            <td class="text-slate-100">{{ r.v }}</td>
                            <td class="font-mono text-[0.82rem] text-slate-200">
                                <a v-if="r.href" :href="r.href" target="_blank" rel="noopener" class="src-link">{{ r.src }} ↗</a>
                                <span v-else>{{ r.src }}</span>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <p class="reveal mt-4 font-mono text-[0.8rem] leading-relaxed text-slate-200">
                build records: APECSdev/pusd-shielded-pool (CHIPNET.md · wip-role2-hook/STATUS.md) · hushyourmoney (POOL-DEPLOYMENT.md §15–§18) — measured on chipnet 2026-10/11 and 2026-11-24.
            </p>
        </section>

        <!-- ── Evidence: gates ── -->
        <section id="evidence" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-violet-200">05 · the trail</p>
                <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Gate-by-Gate Evidence</h2>
                <p class="mt-2 font-mono text-xs text-slate-200">seven launch gates · six passed · one in design</p>
            </div>

            <div class="mt-10 space-y-4">
                <div v-for="(g, i) in GATES" :key="g.gate" class="gate-card reveal" :style="{ transitionDelay: (i * 0.06) + 's' }">
                    <div class="flex flex-wrap items-center gap-3">
                        <span class="gate-chip" :class="g.status === 'confirmed' ? 'gate-done' : g.status === 'in-flight' ? 'gate-live' : 'gate-wait'">{{ g.gate }}</span>
                        <h3 class="font-display text-base font-bold text-white sm:text-lg">{{ g.title }}</h3>
                        <span class="ml-auto badge" :class="g.status === 'confirmed' ? 'badge-done' : g.status === 'in-flight' ? 'badge-live' : 'badge-wait'">
                            {{ g.status === 'confirmed' ? 'passed' : g.status === 'in-flight' ? 'in flight' : 'in design' }}
                        </span>
                    </div>
                    <p class="mt-3 text-sm leading-relaxed text-slate-200">{{ g.result }}</p>
                    <div class="mt-4 flex flex-wrap gap-3">
                        <a v-if="g.href" :href="g.href" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">tx</span>
                            <span class="tx-id">{{ g.hrefLabel }}</span>
                            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                <path d="M7 17L17 7M9 7h8v8" />
                            </svg>
                        </a>
                        <NuxtLink v-if="g.to" :to="g.to" class="tx-btn tx-btn-ghost">
                            <span class="tx-chip">gate 7</span>
                            <span class="tx-id">the Hush Ceremony</span>
                            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-3 w-3">
                                <path d="M5 12h14M13 6l6 6-6 6" />
                            </svg>
                        </NuxtLink>
                    </div>
                </div>
            </div>
        </section>

        <!-- ── Live pools ── -->
        <section id="pools" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">06 · on-chain state</p>
                <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Live Pools</h2>
                <p class="mt-2 font-mono text-xs text-slate-200">from pool-registry.json · chipnet</p>
            </div>

            <div class="mt-10 grid gap-6 lg:grid-cols-2">
                <div v-for="p in POOLS" :key="p.name" class="pool-card reveal">
                    <div class="flex items-center justify-between gap-3">
                        <h3 class="font-mono text-sm text-lime-300">{{ p.name }}</h3>
                        <span class="badge" :class="p.badge">{{ p.badgeLabel }}</span>
                    </div>
                    <dl class="mt-4 space-y-2.5 font-mono text-[0.82rem] leading-relaxed">
                        <div class="flex gap-3">
                            <dt class="w-24 shrink-0 uppercase tracking-widest text-slate-200">category</dt>
                            <dd class="break-all text-slate-100"><a :href="EXPLORER + p.catFull + NETQ" target="_blank" rel="noopener" class="src-link">{{ p.cat }}</a></dd>
                        </div>
                        <div class="flex gap-3">
                            <dt class="w-24 shrink-0 uppercase tracking-widest text-slate-200">locking</dt>
                            <dd class="break-all text-slate-100" :title="p.lockingFull">{{ p.locking }}</dd>
                        </div>
                        <div class="flex gap-3">
                            <dt class="w-24 shrink-0 uppercase tracking-widest text-slate-200">tree root</dt>
                            <dd class="break-all text-slate-100">{{ p.root }}</dd>
                        </div>
                        <div class="flex gap-3">
                            <dt class="w-24 shrink-0 uppercase tracking-widest text-slate-200">first tx</dt>
                            <dd class="break-all text-slate-100">
                                {{ p.firstOp }} ·
                                <a :href="EXPLORER + p.txFull + NETQ" target="_blank" rel="noopener" class="src-link">{{ p.tx }} ↗</a>
                            </dd>
                        </div>
                    </dl>
                    <p v-if="p.note" class="mt-4 border-t border-white/10 pt-4 text-[0.82rem] leading-relaxed text-slate-200">
                        {{ p.note }}
                    </p>
                </div>
            </div>

            <p class="reveal mt-6 text-sm leading-relaxed text-slate-200">
                A fifth pool (Gate 6b) demonstrates the full two-asset lifecycle — SHIELD A, SHIELD B,
                TRANSFER, UNSHIELD — on a single multi-asset instance; its operations were VM-verified and
                broadcast 2026-11-10/11 but never confirmed: the op set was RBF-replaced with a fresh set
                and the replacements also remain unconfirmed on chain, so there is no explorer link.
                Full registry: <a href="https://github.com/APECSdev/hushyourmoney/blob/master/pool-registry.json" target="_blank" rel="noopener" class="src-link">pool-registry.json ↗</a>
            </p>
        </section>

        <!-- ── Notes Management: the 3-out v3 ── -->
        <section id="notes-management" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">07 · notes management</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    Notes Management<br />The 3-Output Generation
                </h2>
                <p class="mx-auto mt-5 max-w-3xl text-base leading-relaxed text-slate-100 sm:text-lg">
                    The generation-2 pool is <strong class="font-semibold text-white">2-in / 2-out</strong>. The v3
                    <strong class="font-semibold text-white">3-out</strong> circuit adds one output note:
                    a SHIELD can create two wallet-owned notes plus the Hush change in one action, and a
                    TRANSFER can split change cleanly. It is the <strong class="font-semibold text-white">note-management
                    layer</strong>, not the whole solution — the deposit path, a real nullifier set and
                    encrypted note delivery are the v3 core. The 3-out is measured <strong class="font-semibold text-white">and
                    deployed as a chipnet demo</strong>: the SHIELD, TRANSFER and UNSHIELD are confirmed.
                </p>
            </div>

            <!-- ── DISCLOSURE: the demonstrated nullifier-doubling drain (R2-NULLIFIER-DOUBLING) ── -->
            <div class="reveal mt-10 rounded-2xl border border-rose-300/30 bg-rose-300/5 px-5 py-5">
                <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-rose-200">disclosure · measured 2026-11-26 · both role-2 pools</p>
                <h3 class="mt-3 font-display text-xl font-bold text-rose-100">
                    The nullifier fold permits a full-balance drain — demonstrated, not hypothetical
                </h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-100">
                    <strong class="text-rose-200">Finding R2-NULLIFIER-DOUBLING:</strong> a valid Groth16
                    proof can use <strong class="text-white">one note as BOTH in-notes</strong>. Neither
                    circuit (2-out or 3-out) constrains the two in-notes to be distinct, the on-chain hook's
                    check 7 only <em>folds</em>
                    <span class="font-mono text-xs">newNull = SHA256(oldNull ‖ nf0 ‖ nf1)</span> — a hash
                    chain with no membership test — and both verifying keys have exactly 2 public inputs,
                    so the nullifier archive is not verifiable by the proof system. The same note's value
                    counts twice against the conservation law.
                </p>
                <p class="mt-3 text-sm leading-relaxed text-slate-100">
                    <strong class="text-white">Measured, proven, not executed:</strong> two draining proofs
                    exist (one per pool), both verify with snarkjs against their own deployed verifying
                    keys, and neither was broadcast — no funds moved, the state was untouched. The worst
                    case is the 2-out pool: its 450,600-FT note as both in-notes gives 901,200 ≥ the pool
                    balance 762,400, so <strong class="text-rose-200">a single UNSHIELD action pays out the
                    entire balance</strong>. The 3-out pool drains in three actions. Unlike the withdrawn
                    verifier (F6 — soundness not established, no forged proof demonstrated), here the
                    <strong class="text-white">honest prover</strong> produces the draining proof.
                </p>
                <p class="mt-3 text-sm leading-relaxed text-slate-100">
                    <strong class="text-white">Standing rule until the v3 nullifier set ships: no valued
                    asset may enter any pool running this hook.</strong> The nullifier set is now a mainnet
                    gate alongside the MPC ceremony. Full record — proofs, commands, drain arithmetic:
                    <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/HANDOFF-2026-11-26-3OUT-NOTES-MANAGEMENT.md" target="_blank" rel="noopener" class="src-link">handoff §12 ↗</a>
                    · the fix design:
                    <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md" target="_blank" rel="noopener" class="src-link">v3 design §3.2 ↗</a>.
                </p>
            </div>

            <div class="mt-12 grid gap-6 md:grid-cols-3">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">measured · 2026-11-26</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">184,528 constraints</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The 3-out circuit adds one note: <strong class="text-white">+1,056 constraints
                        (+0.58%)</strong> over the 183,472 2-out circuit. 2 public inputs, 112 private
                        inputs, 20.2 s compile, r1cs 39,449,264 B, wasm 3,380,815 B.
                    </p>
                    <p class="mt-3 font-mono text-xs leading-relaxed text-slate-200">circuits/pool3.circom · circom 2.2.3 · apecsdev</p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-cyan-200">the carrier grows</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">201 B · 9 fields</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The carrier grows 169 → <strong class="text-white">201 B</strong>; the actionHash
                        grows 8 → <strong class="text-white">9 fields</strong> (cm2); the action grows
                        +32 B. The 2-public-input verifier contract is unchanged.
                    </p>
                    <p class="mt-3 font-mono text-xs leading-relaxed text-slate-200">cm2 is bound exactly as cm0/cm1</p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.2s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-rose-200">the gate</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">A new setup</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The 1-of-1 demo setup is built (new VK d4ed12ee…, zkey b0177dbe…, wasm c806e561…);
                        the 3-out verifier program, the 201-B hook, the 9-field actionHash and the 3-out
                        witness are built and measured. The new MPC (Gate 7) and the Nito client UI remain
                        pending; 3-out blanks are permissionless (machine aa2020bd…, first stranger buy 569a6e6d…);
                        the 3-out witness path is built and byte-exact, and the proving assets are live. A demo pool is deployed on chipnet.
                    </p>
                    <p class="mt-3 font-mono text-xs leading-relaxed text-slate-200">demo ≠ mainnet · Gate 7 is the gate</p>
                </div>
            </div>

            <div class="mt-10 grid gap-6 md:grid-cols-2">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">measured · the 3-out program</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Built under the new VK</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        Plain sound verifier <strong class="text-white">7,310 B</strong> sha256
                        <span class="font-mono text-xs">6ec7ca8e…</span> (6.01% standard margin); hooked
                        program <strong class="text-white">7,848 B</strong> sha256
                        <span class="font-mono text-xs">628207b1…</span>, locking
                        <span class="font-mono text-xs">aa200240…</span>; hook
                        <strong class="text-white">39,082 / 37,930 op</strong> (537 B of role-2 code);
                        acceptance <strong class="text-white">21/21</strong>; red team
                        <strong class="text-white">146 / 0</strong>; sweep <strong class="text-white">69 / 69</strong>
                        (min 6.00% standard, input 2). The 2-out hooked program is byte-identical after
                        the carrier change (sha256 <span class="font-mono text-xs">d71851a1…</span>).
                    </p>
                    <p class="mt-3 font-mono text-xs leading-relaxed text-slate-200">POOL_3OUT=1 · apecsdev · 2026-11-26</p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-cyan-200">deployed · chipnet demo</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Five confirmed 3-out actions</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        Category <span class="font-mono text-xs">bc607a96…</span>; deploy
                        <span class="font-mono text-xs">2f650791…</span>; program 7,848 B sha256
                        <span class="font-mono text-xs">73cb0ccb…</span>, locking
                        <span class="font-mono text-xs">aa204a6c…</span>. SHIELD
                        <span class="font-mono text-xs">e847ef56…</span> (28,326 B, 1.059 sat/B, out
                        400+300+300) → TRANSFER <span class="font-mono text-xs">ef64f3dd…</span> (28,389 B,
                        1.057 sat/B, spends notes 2+3, out 280+210+210) → UNSHIELD 300
                        <span class="font-mono text-xs">ec31a41c…</span> (28,368 B, 1.022 sat/B, spends
                        notes 4+5, out 112+84+84, 300 FT payout at :2) → <strong class="text-white">ZERO-VALUE
                        DUMMY</strong> <span class="font-mono text-xs">30f0f9d4…</span> (28,252 B, 1.062 sat/B,
                        spends notes 6+7, out <strong class="text-white">400+20+0</strong> — a 2-out flow through
                        the 3-out circuit) → <strong class="text-white">the zero note is spent</strong>
                        <span class="font-mono text-xs">cbfb0503…</span> (28,262 B, 1.061 sat/B, in-notes 11+13
                        i.e. 400 and <strong class="text-white">0</strong>, out 200+100+100). Final state 700 FT;
                        notes 112 / 84 / 84 / 20 / 200 / 100 / 100; 17 leaves. Every input VM-ACCEPTED
                        consensus + standard.
                    </p>
                    <div class="mt-5 flex flex-wrap gap-3">
                        <a href="https://explorer.selene.cash/tx/2f65079182cf1ecd736e897afad741b9218c6afd16f711042ba4cacf5dd8aa7e?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">deploy 2f650791…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/e847ef567bd06ec6585e4d7384d0eb28ca77913c7b8813beb52a9194e83017e0?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">3-out shield e847ef56…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/ef64f3dda71ed0110f488ea366e8fab79ff214649586c00ccba14d12da46e325?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">3-out transfer ef64f3dd…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/ec31a41c591c4af4ad95c2fab76c1ad2bb34b483393bce53758982a9d8e9de03?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">3-out unshield ec31a41c…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/30f0f9d4fc3cff162d5421896326cca676d08b7ea5a40e8451771658731dbd85?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">zero-dummy transfer 30f0f9d4…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/cbfb05033282a3338fdddc6f837113a4b2ec3ad065589bc56d723f0d7ec7dadf?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">zero note spent cbfb0503…</span>
                        </a>
                    </div>
                </div>
            </div>

            <div class="reveal mt-10 fact-card">
                <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">the note shapes</p>
                <pre class="mt-4 overflow-x-auto font-mono text-[0.75rem] leading-relaxed text-slate-100">2-out (current)                     3-out (v3 demo, chipnet)
in0 ─┐                              in0 ─┐
in1 ─┴─▶ out0, out1                  in1 ─┴─▶ out0, out1, out2
        wallet note + change                  wallet note + wallet note + change</pre>
                <p class="mt-4 text-sm leading-relaxed text-slate-100">
                    The 3-out is the note-management layer: it lets a SHIELD create two wallet-owned
                    notes plus the Hush change in one action, and lets a TRANSFER split change cleanly.
                    It is <strong class="text-white">not</strong> the onboarding fix — the deposit path is.
                </p>
                <p class="mt-4 text-sm leading-relaxed text-slate-100">
                    A 2-out flow still fits: the third output can be a <strong class="text-white">zero-value
                    dummy note</strong>. `circuits/pool3.circom` only RangeChecks each out value and
                    constrains <span class="font-mono text-xs">sumIn + signedPublic === sumOut</span>, so
                    a 0 is legal — and it was exercised on chain both ways: created in
                    <span class="font-mono text-xs">30f0f9d4…</span> (out 400+20+0) and then
                    <strong class="text-white">spent as an in-note</strong> in
                    <span class="font-mono text-xs">cbfb0503…</span> (in-notes 400 and 0). A dummy is a
                    real tree member, not a dead leaf — it costs a leaf and is recoverable.
                </p>
            </div>

            <div class="reveal mt-10 fact-card">
                <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">live · permissionless</p>
                <h3 class="mt-3 font-display text-xl font-bold text-white">3-out blanks: the machine is loaded</h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-100">
                    The 3-out category's vending machine is live at
                    <span class="font-mono text-xs">aa2020bd…</span> (157-B redeem, price
                    <strong class="text-white">1,000 sats</strong>, operator wallet A). The load put 6 blanks
                    in (<span class="font-mono text-xs">784ef9c4…</span>); a key the operator had never seen
                    bought the first one (<span class="font-mono text-xs">569a6e6d…</span>, block
                    <strong class="text-white">348,775</strong>, 487 B) with <strong class="text-white">no
                    operator signature</strong> — the covenant's input 0 accepted consensus 7,545 /
                    standard 8,057 op, byte-identical to the 2-out machine because only the
                    category / price / operator constructor bytes differ. 5 blanks remain; blank
                    conservation 12 + 5 + 1 = 18, nothing minted or burned. The 2-out machine
                    <span class="font-mono text-xs">aa206b51…</span> is category-specific and does not
                    dispense <span class="font-mono text-xs">bc607a96…</span> blanks.
                </p>
                <div class="mt-5 flex flex-wrap gap-3">
                    <a href="https://explorer.selene.cash/tx/784ef9c4eac4c6925c455ad2b699b2a86ffffc6445b4b5d8ca4c73600d67bd30?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                        <span class="tx-chip">chipnet</span><span class="tx-id">vending load 784ef9c4…</span>
                    </a>
                    <a href="https://explorer.selene.cash/tx/569a6e6d4e4f3364bba23802e6b0927144e1704f9775f7588cb19c3b0f196884?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                        <span class="tx-chip">chipnet</span><span class="tx-id">stranger buy 569a6e6d…</span>
                    </a>
                </div>
            </div>

            <div class="mt-10 grid gap-6 md:grid-cols-2">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">01 · shield</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">A public deposit becomes notes</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The current 2-out SHIELD needs two in-notes; the 3-out lets one action create two
                        wallet-owned notes plus the Hush change. The onboarding fix is the deposit path,
                        not the 3-out.
                    </p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-cyan-200">02 · transfer</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Notes change hands privately</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The browser acceptance's 400 FT recipient note is <strong class="text-rose-200">undelivered</strong>;
                        the 169-B carrier has no encrypted note. The 201-B 3-out carrier still cannot carry
                        a full note; the off-chain channel is the missing piece.
                    </p>
                </div>
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-violet-200">03 · unshield</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">A note becomes a public payout</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The 600 FT payout at <span class="font-mono text-xs">f52008f4…:2</span> is the
                        successful unshield; the public leg is public by design.
                    </p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">04 · change</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Change without spending the first note</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        Two wallet-A notes + the Hush change in one SHIELD; the 2-out circuit forces the
                        one-note workaround. This is the note-management win.
                    </p>
                </div>
            </div>

            <div class="mt-10 grid gap-6 md:grid-cols-2">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">v3 core · onboarding</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">The deposit path</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        0-in/2-out; public FT deposit; signed deposit input; two private notes; no prior
                        pool notes. <strong class="text-white">DESIGN — UNMEASURED.</strong>
                    </p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-rose-200">v3 core · double-spend</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">A real nullifier set — now the drain fix</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The current state is <span class="font-mono text-xs">root ‖ rolling nullifier hash</span>;
                        hook check 7 only folds — and the gap is no longer hypothetical: it is a
                        <strong class="text-rose-200">demonstrated full-balance drain</strong> (see the disclosure above).
                        The v3 needs a Merkle nullifier tree with membership.
                        <strong class="text-white">DESIGN — UNMEASURED; the exploit is measured.</strong>
                    </p>
                </div>
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-cyan-200">v3 core · usability</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Encrypted note delivery</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The 400 FT transfer note is undelivered; the carrier cannot carry it. NIP-44/Nostr
                        or a dedicated channel; recovery from the seed. <strong class="text-white">DESIGN — UNMEASURED.</strong>
                    </p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">v3 core · note management</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">The 3-out circuit</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        Measured and deployed as a chipnet demo: SHIELD <span class="font-mono text-xs">e847ef56…</span>,
                        TRANSFER <span class="font-mono text-xs">ef64f3dd…</span> and UNSHIELD
                        <span class="font-mono text-xs">ec31a41c…</span> confirmed. It is not a
                        substitute for onboarding, the nullifier set or note delivery.
                    </p>
                </div>
            </div>

            <div class="mt-10 grid gap-6 lg:grid-cols-2">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">measured · the browser acceptance</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">The second lifecycle</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        SHIELD <span class="font-mono text-xs">1ca58773…</span> (27,773 B) → TRANSFER
                        <span class="font-mono text-xs">50644d00…</span> (28,157 B) → UNSHIELD
                        <span class="font-mono text-xs">f52008f4…</span> (28,036 B). State
                        <span class="font-mono text-xs">f52008f4…:1</span> = 760,400 FT; payout
                        <span class="font-mono text-xs">:2</span> = 600 FT; wallet A = 19,986,800 + 600 FT,
                        128,323 plain, 0 blanks; pool history 48.
                    </p>
                    <div class="mt-5 flex flex-wrap gap-3">
                        <a href="https://explorer.selene.cash/tx/1ca587730fece8eabfea6eedf077ac7cd9a683610a0c6779ce5328616b09032d?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">shield 1ca58773…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/50644d00b5aec5e7bd92bfda87371ab252f0a11c365909ef69dd66512f0fadac?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">transfer 50644d00…</span>
                        </a>
                        <a href="https://explorer.selene.cash/tx/f52008f44999f05261a905f8120900888a233e07d7cd489574909d51d0232b70?network=chipnet" target="_blank" rel="noopener" class="tx-btn">
                            <span class="tx-chip">chipnet</span><span class="tx-id">unshield f52008f4…</span>
                        </a>
                    </div>
                    <p class="mt-4 text-sm leading-relaxed text-slate-100">
                        Two caveats: the 400 FT transfer note is undelivered; four failed locks
                        (1,200 FT + 120,000 sats) are stuck; the one public lock
                        (<span class="font-mono text-xs">3db76294…</span>, 1,000 FT + 30,000 sats) is sweepable.
                    </p>
                </div>
                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-cyan-200">the migration</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Current pool → v3</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The 3-out demo pool is deployed; the Hush 750,000 notes and the wallet A notes still
                        need to re-shield into it. The four stuck locks remain; the one public lock is swept;
                        the new MPC (Gate 7), the deposit path, the nullifier set (the demonstrated drain fix)
                        and note delivery are the gate. The current 2-out pool stays as a read-only
                        historical record — no valued asset may enter either pool until the nullifier set
                        ships (see the R2-NULLIFIER-DOUBLING disclosure).
                    </p>
                </div>
            </div>

            <div class="reveal mt-10 rounded-2xl border border-lime-300/25 bg-lime-300/5 px-5 py-5 font-mono text-xs leading-relaxed text-lime-100">
                the 3-out is measured and deployed as a chipnet demo · the new MPC (Gate 7) is a mainnet
                gate, and the nullifier set is now a second one (R2-NULLIFIER-DOUBLING is demonstrated) ·
                the verifier/hook/witness are built; the Nito client witness path is built and byte-exact, the UI remains, the blanks are permissionless · the deposit path,
                the nullifier set and note delivery are the v3 core · the community presentation is
                docs/ROLE2-3OUT-V3-DESIGN.md
            </div>

            <p class="reveal mt-8 text-center font-mono text-[0.8rem] leading-relaxed text-slate-200">
                sources: <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md" target="_blank" rel="noopener" class="src-link">ROLE2-3OUT-V3-DESIGN.md ↗</a> ·
                <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/circuits/pool3.circom" target="_blank" rel="noopener" class="src-link">pool3.circom ↗</a> ·
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-BROWSER-ACCEPTANCE-HANDOFF-2026-11-26.md" target="_blank" rel="noopener" class="src-link">browser acceptance handoff ↗</a> ·
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-BROWSER-ACCEPTANCE-REVIEW-2026-11-26.md" target="_blank" rel="noopener" class="src-link">Hush review ↗</a> ·
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-BROWSER-ACCEPTANCE-REVIEW-RESPONSE-2026-11-26.md" target="_blank" rel="noopener" class="src-link">nito response ↗</a>
            </p>
        </section>

        <!-- ── Partner integration: the dead pool ── -->
        <section id="integration" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">08 · integration</p>
                <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    What a Partner<br />Integration Taught Us
                </h2>
                <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-100 sm:text-lg">
                    The nito.cash wallet was the first client built on this pool. Its first deployment
                    was confirmed on chain and <strong class="font-semibold text-white">unusable</strong>.
                    That failure is more instructive than any green gate row, so it is recorded here in
                    full rather than quietly replaced.
                </p>
            </div>

            <div class="mt-12 grid gap-6 lg:grid-cols-2">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-rose-200">the failure</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">A pool nobody could spend</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        <span class="font-mono text-xs text-rose-200">chipnet-pusd-v2</span> deployed fine —
                        correct covenant, correct state NFT, correct verifying key. Its five step scripts,
                        though, were the <em>five-input test fixture</em>: the terminal pinned
                        <span class="font-mono text-xs">inputs == 5</span> and the executor scripts read
                        input 3 as the genesis witness. Every wallet action emits <strong>seven</strong>
                        inputs. No proof, however valid, could ever satisfy those scripts.
                    </p>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        Verified on chain: the pool UTXO is still the deploy output, unspent since block
                        343322, and the covenant's address history holds exactly one entry — the deploy.
                        Zero actions in ~1,340 blocks.
                    </p>
                </div>

                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-cyan-200">the cause</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">The verifier is a loader</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The Groth16 verifier is split across five inputs, and three of them load an
                        <strong>assembled shared program</strong> carried as data inside their witnesses —
                        hashed, defined as function 100, and invoked at runtime. The transaction layout is
                        therefore baked in three times: in the redeems, in the generator sources, and in the
                        assembled program's own dispatch.
                    </p>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        That third layer is <strong>invisible to byte comparison</strong> — the fragments are
                        witness data, so two builds look identical and the divergence only exists at runtime.
                        Four attempts failed on chain while every static diff came back clean. The fix was
                        30 size-preserving source edits across five files, regenerating the program from
                        source rather than patching bytecode.
                    </p>
                </div>
            </div>

            <div class="mt-6 grid gap-6 lg:grid-cols-2">
                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">the method that found it</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Reproduce the failure offline</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        Build a <strong>synthetic</strong> seven-input transaction — covenant, three
                        executors, genesis, terminal, funding — and evaluate every input on the BCH-2026 VM
                        before any broadcast. The synthetic run failed <em>identically</em> to the wallet's
                        real transaction, which exonerated the wallet port and isolated the artifact. A
                        failure that reproduces in the harness is a bug in our own program, not in the
                        counterparty's integration.
                    </p>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        This is the same discipline the pool's own gates use: every input VM-evaluated
                        before broadcast. It is the reason a dead pool cost zero sats to discover.
                    </p>
                </div>

                <div class="fact-card reveal" style="transition-delay: 0.1s">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">the fix</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">Same key, same tree, new shape</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        <span class="font-mono text-xs text-lime-300">chipnet-pusd-v4-covenant0</span> is the
                        spendable successor: the same wallet-committed verifying key, the same two public
                        bootstrap seed notes — its genesis state-NFT commitment is byte-identical to v2's —
                        with the program generalized to the final shape. Two wallet-originated actions are
                        confirmed: a SHIELD at block 344641 and a TRANSFER at block 344646 carrying an
                        encrypted note to a second wallet.
                    </p>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The covenant script itself did not change. Its 347-byte redeem contains no
                        input-count check at all — the seven-input pin lives in the terminal step. The
                        covenant is shape-agnostic; the program around it is not.
                    </p>
                </div>

                <div class="fact-card reveal">
                    <p class="font-mono text-[0.72rem] uppercase tracking-[0.3em] text-lime-200">the successor</p>
                    <h3 class="mt-3 font-display text-xl font-bold text-white">The role-2 pool is the next integration</h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-100">
                        The browser acceptance closed the client question: the nito.cash wallet ran
                        the full lifecycle through the real UI — SHIELD <span class="font-mono text-xs">1ca58773…</span>
                        → TRANSFER <span class="font-mono text-xs">50644d00…</span> → UNSHIELD
                        <span class="font-mono text-xs">f52008f4…</span> — against the role-2 pool under our
                        VK (<span class="font-mono text-xs">05250429…</span>), and the registry is live. The
                        next integration surface is the 3-out v3: 201-B carrier, 9-field actionHash, new
                        VK/MPC — built and deployed as a chipnet demo (SHIELD
                        <span class="font-mono text-xs">e847ef56…</span> → TRANSFER
                        <span class="font-mono text-xs">ef64f3dd…</span>) — and the off-chain note delivery
                        the 400 FT transfer still lacks; see
                        <a href="#notes-management" class="src-link">07 · notes management</a>.
                    </p>
                </div>
            </div>

            <div class="reveal mt-10 rounded-2xl border border-cyan-300/25 bg-cyan-300/5 px-5 py-5 font-mono text-xs leading-relaxed text-cyan-100">
                research conclusion · a deployed pool's locking bytecode is a loader, not the constraint
                system · static review of chain data cannot tell you which transaction shape a pool accepts
                · reproducible generator source is a review requirement, not a convenience
            </div>
        </section>

        <!-- ── Security posture & limits ── -->
        <section id="limits" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="grid items-start gap-12 lg:grid-cols-[1fr_1.4fr]">
                <div class="reveal">
                    <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-rose-200">09 · posture</p>
                    <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                        Security<br />&amp; Limits
                    </h2>
                </div>

                <div class="reveal space-y-6 text-base leading-relaxed text-slate-100 sm:text-lg" style="transition-delay: 0.12s">
                    <p>
                        <strong class="font-semibold text-white">What was attacked:</strong> the first
                        generation's on-chain verifier survived a red-team pass on its <em>public-input
                        binding</em> — 5/5 valid proofs accepted, 9/9 mutated public inputs rejected, 26/26
                        red-team runs rejected. vk_x is recomputed in-script, so the public-input vector
                        cannot be forged by a malicious spender. The deployed role-2 program carries its
                        own gates under our verifying key: acceptance <strong class="text-white">20/20</strong>
                        (the theft replay REJECTS at check 4g), red team <strong class="text-white">146/0</strong>,
                        and a 69-scenario liveness sweep with <strong class="text-white">0 failures</strong>
                        — worst per-input margin 6.00% standard / 6.49% consensus, re-verified from the
                        committed reports.
                    </p>
                    <p>
                        <strong class="font-semibold text-white">What was withdrawn — and what replaced it:</strong>
                        the first generation's verifier is the
                        <span class="font-mono text-xs">densless-msm</span> construction, and its author
                        <strong class="text-rose-200">withdrew the soundness claims on 2026-10-26</strong>:
                        the shared Miller event consumes slopes without the tangent/chord equations, and the
                        terminal's carried-R predicate compares a value with itself instead of checking the
                        B endpoint (finding F6). Every pool deployed before 2026-11-24 — gate3, gate6,
                        gate6b, mainnet, nito v2/v4 — still runs it, and that record stands. The
                        <strong class="text-white">role-2 pools do not</strong>: they run the independently
                        reviewed <span class="font-mono text-xs">bch-groth16-bn254-sound-native</span>
                        (27,624 B, reviewed 2026-10-26), which verifies the same relation under the same
                        verifying key — no new trusted setup — with the pool rules as a role-2 hook.
                    </p>
                    <p>
                        <strong class="font-semibold text-white">A second, independent gap — ours.</strong>
                        The covenant reads the proven public inputs out of the <em>genesis sibling's</em>
                        unlocking bytecode at fixed offsets (n0 at 1825, n1 at 1792). That read
                        authenticates nothing on its own: the stored root is public (it is the pool's own
                        NFT commitment) and the actionHash is recomputed from values the spender supplies.
                        <strong class="text-rose-200">The covenant never checked which script it was
                        reading from</strong>, and never checked the input count — verified by disassembling
                        the deployed 347-byte redeem, whose whole introspection set contains no
                        <code class="text-rose-200">TXINPUTCOUNT</code> and no sibling
                        <code class="text-rose-200">UTXOBYTECODE</code> read. A one-byte
                        <code class="text-rose-200">OP_1</code> script at that index was
                        <strong class="text-rose-200">ACCEPTED</strong> on the BCH-2026 VM: no proof, no
                        verifier, full drain. Resolved on both routes: the generation-1 covenant got the
                        sibling pin in source (all five step lockings and the genesis index as constructor
                        arguments; regression gate 6/6), and the deployed role-2 pool went further — the
                        sibling is <strong class="text-white">gone entirely</strong>, because the pool rules
                        moved inside the verifier and every input of an action spends the one program
                        locking. There is no script position left to substitute.
                    </p>
                    <div class="rounded-2xl border border-rose-300/40 bg-rose-300/10 px-5 py-4 font-mono text-xs leading-relaxed text-rose-100">
                        DISCLOSURE · (1) the first generation's verifier (densless-msm) is WITHDRAWN by
                        its author under finding F6 — every pool deployed before 2026-11-24 still carries
                        it · (2) that generation's covenant did not pin its verifier sibling, so a
                        substituted script was accepted — pinned in source, and eliminated structurally
                        by the role-2 redesign · the current pool (chipnet-role2-pool-v2-tagged, deployed
                        2026-11-24) carries the reviewed sound verifier with the rules inside role 2 —
                        the nito.cash browser acceptance then passed (SHIELD 1ca58773… → TRANSFER
                        50644d00… → UNSHIELD f52008f4…; state 760,400 FT) — but the hook is our own code,
                        with no independent review · the 3-out v3 is measured AND deployed as a chipnet
                        demo (SHIELD e847ef56… → TRANSFER ef64f3dd… → UNSHIELD ec31a41c…; 184,528 constraints, +0.58%): the
                        3-out verifier, the 201-B hook, the 9-field actionHash and the witness are built;
                        the new MPC (Gate 7) and the Nito client UI are not, while 3-out blanks ARE
                        permissionless (vending aa2020bd…, first stranger buy 569a6e6d…); the 3-out witness path is built and byte-exact, and the proving assets are live · the 400 FT transfer note is
                        UNDELIVERED · four failed locks (1,200 FT + 120,000 sats) are STUCK; one
                        (3db76294…, 1,000 FT + 30,000 sats) is public-bootstrap-tagged and sweepable ·
                        the deposit path, nullifier set and note delivery are DESIGN and UNMEASURED ·
                        every setup remains 1-of-1
                    </div>
                    <p class="font-mono text-[0.8rem] leading-relaxed text-slate-200">
                        withdrawal record:
                        <a href="https://github.com/mr-zwets/groth16_cashscript/blob/main/chunked/bn254/densless-msm/README.md" target="_blank" rel="noopener" class="src-link">densless-msm README ↗</a>
                        ·
                        <a href="https://github.com/mr-zwets/groth16_cashscript/blob/main/verifiers.md" target="_blank" rel="noopener" class="src-link">verifiers.md (F6) ↗</a>
                        ·
                        <a href="https://github.com/mr-zwets/groth16_cashscript/blob/main/chunked/bn254/bn-native-sound/README.md" target="_blank" rel="noopener" class="src-link">sound replacement ↗</a>
                    </p>
                    <p>
                        <strong class="font-semibold text-white">What cannot happen:</strong> the pool cannot
                        convert value across asset categories — per-category conservation is enforced
                        inside the circuit, and the anti-converter negative test is rejected at
                        witness time (Gate 4).
                    </p>
                    <p>
                        <strong class="font-semibold text-white">What is NOT done:</strong> every trusted setup
                        so far was a disclosed single-party (1-of-1) contribution on chipnet —
                        appropriate for a testnet only. Mainnet requires a genuine multi-party
                        ceremony (Gate 7). A proof is bound to its verifying key and public inputs,
                        never to a txid. The current nullifier state is a rolling hash, not a set:
                        hook check 7 only folds <code class="text-xs">SHA256(oldNull ‖ nf0 ‖ nf1)</code>,
                        so the spent bootstrap notes were reusable. The v3 needs a real Merkle
                        nullifier set with membership. The 3-out circuit is measured at 184,528
                        constraints (+1,056, +0.58%); its 1-of-1 demo setup is built (new VK
                        d4ed12ee…, zkey b0177dbe…, wasm c806e561…), and the 3-out verifier, the
                        201-B hook, the 9-field actionHash and the witness are BUILT; a demo pool is
                        deployed on chipnet (SHIELD e847ef56… → TRANSFER ef64f3dd… → UNSHIELD ec31a41c…). The new MPC
                        (Gate 7) and the Nito client UI are NOT built, while the 3-out blank path IS
                        (vending machine aa2020bd…, first stranger buy 569a6e6d…, block 348,775); the 3-out witness path is built and byte-exact, and the proving assets are live. The deposit
                        path (onboarding) and encrypted note delivery are DESIGN and UNMEASURED.
                        The browser acceptance's 400 FT transfer note is undelivered; four failed
                        locks (1,200 FT + 120,000 sats) are stuck, one public lock
                        (3db76294…, 1,000 FT + 30,000 sats) is sweepable. The 3-out is the
                        note-management layer; it is not the whole solution.
                    </p>
                    <div class="rounded-2xl border border-rose-300/25 bg-rose-300/5 px-5 py-4 font-mono text-xs leading-relaxed text-rose-200">
                        testnet only · 1-of-1 trusted setup · no audits yet · the 3-out v3 needs a NEW MPC (Gate 7) · the deposit/nullifier/note-delivery are UNMEASURED · /ceremony is the path to mainnet
                    </div>
                    <p>
                        <span class="font-mono text-xs text-slate-200">[cited · third-party]</span> — the pool
                        sits inside an active research conversation, and we place it there deliberately.
                        Confidential-transaction designs pursue amount-hiding at the protocol level
                        (topic 1724, continued as topic 2028); this pool is the complementary opt-in
                        covenant route — no consensus change required. The community's Verifier.cash
                        initiative (topic 1896) explores the same on-chain Groth16-verifier design
                        space; our measured verifier sizes and op-costs are inputs for exactly those
                        discussions. What the pool does not touch: network-layer metadata — IP-linked
                        transaction propagation is a separate research axis (topic 1524).
                    </p>
                    <div class="flex flex-wrap gap-3 font-mono text-[0.8rem]">
                        <a href="https://bitcoincashresearch.org/t/optimized-groth16-verifier-contract-for-bch-verifier-cash-initiative/1896" target="_blank" rel="noopener" class="src-link">Verifier.cash — Groth16 verifier initiative ↗</a>
                        <a href="https://bitcoincashresearch.org/t/confidential-transactions/1724" target="_blank" rel="noopener" class="src-link">Confidential Transactions ↗</a>
                        <a href="https://bitcoincashresearch.org/t/proofnote-apnt-phase-3-public-evidence-current-limits-and-the-next-experiment/2028" target="_blank" rel="noopener" class="src-link">Proofnote / APNT (continuation) ↗</a>
                        <a href="https://bitcoincashresearch.org/t/network-layer-privacy-on-bitcoin-cash/1524" target="_blank" rel="noopener" class="src-link">Network-layer privacy ↗</a>
                    </div>
                </div>
            </div>
        </section>

        <!-- ── Design docs ── -->
        <section id="docs" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">10 · go deeper</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Design Docs</h2>
            </div>

            <div class="mt-10 grid gap-6 md:grid-cols-2 lg:grid-cols-3">
                <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/CIRCUIT-DESIGN.md" target="_blank" rel="noopener" class="doc-card reveal">
                    <h3 class="font-mono text-sm text-lime-300">CIRCUIT-DESIGN.md</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The Groth16 joinsplit: note commitments, nullifiers, the actionHash binding, and the public-input packing.</p>
                </a>
                <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/COVENANT-DESIGN.md" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.08s">
                    <h3 class="font-mono text-sm text-cyan-300">COVENANT-DESIGN.md</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The CashScript pool covenant: state machine, action-hash recomputation, holdings path, unshield payout.</p>
                </a>
                <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/GENERALIZED-SHIELDING.md" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.16s">
                    <h3 class="font-mono text-sm text-violet-300">GENERALIZED-SHIELDING.md</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">Why one category is a deployment choice, not a limit — per-asset pools now, one multi-asset pool next.</p>
                </a>
                <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/CHIPNET.md" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.24s">
                    <h3 class="font-mono text-sm text-lime-300">CHIPNET.md</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The build record and on-chain worked examples: deployment, SHIELD / TRANSFER / UNSHIELD, verifier wiring.</p>
                </a>
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/POOL-DEPLOYMENT.md" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.32s">
                    <h3 class="font-mono text-sm text-cyan-300">POOL-DEPLOYMENT.md</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The deployment runbook — the full Path A lifecycle executed end-to-end on chipnet (Gate 3).</p>
                </a>
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/pool-registry.json" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.4s">
                    <h3 class="font-mono text-sm text-violet-300">pool-registry.json</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The machine-readable registry: category ↔ covenant address ↔ tree root ↔ first operations.</p>
                </a>
                <a href="https://github.com/APECSdev/hushyourmoney/blob/master/docs/ROLE2-3OUT-V3-DESIGN.md" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.48s">
                    <h3 class="font-mono text-sm text-lime-300">ROLE2-3OUT-V3-DESIGN.md</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The 3-out v3: 184,528 constraints (+1,056, +0.58%), 201-B carrier, 9-field actionHash; the 1-of-1 demo setup; the deposit path, nullifier set and note delivery; the new MPC and the migration.</p>
                </a>
                <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/circuits/pool3.circom" target="_blank" rel="noopener" class="doc-card reveal" style="transition-delay: 0.56s">
                    <h3 class="font-mono text-sm text-cyan-300">pool3.circom</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-200">The measured and deployed 3-output circuit: 2-in/3-out, 184,528 constraints, 2 public inputs, 112 private inputs.</p>
                </a>
            </div>
        </section>

        <!-- ── FAQ ── -->
        <section id="faq" class="relative z-10 mx-auto w-full max-w-4xl px-6 pb-28 sm:pb-36">
            <div class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">11 · questions</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Reviewer FAQ</h2>
            </div>

            <div class="mt-10 space-y-4">
                <details class="faq-card reveal">
                    <summary>Does this need a fork or a new opcode?</summary>
                    <p>
                        No. The Groth16 verifier runs as an ordinary script inside one standard
                        transaction on the BCH 2026 VM, using CashTokens and P2SH32 — all shipped
                        features. The withdrawn generation measured 35,626 bytes; the reviewed sound
                        verifier now deployed is 27,624 bytes. That is the point of the exercise:
                        the existence proof came before any proposal. Which programs are
                        <em>sound</em> is a separate question — see
                        <a href="#limits" class="src-link">09 · posture</a>.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Can the pool convert asset A into asset B?</summary>
                    <p>
                        No. Value conservation is enforced per category inside the circuit. In the
                        Gate 4 negative test, moving a single unit across categories was rejected
                        at witness generation. The covenant additionally enforces per-category
                        holdings continuity on-chain.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Why did the pool rules move inside the verifier?</summary>
                    <p>
                        Because the reviewed sound build forced the question. Its graph pins exactly
                        three inputs, every one of them spending the same P2SH32, and forbids any
                        funding or fee input with another locking — so a covenant cannot sit beside it.
                        The artifact documents the integration itself: applications that release funds
                        add output rules in role 2. The pool's state machine, carrier binding, deposit
                        tags and payout rules are that hook — 524 B of role-2 code, priced at 37,198 op.
                        A side effect worth stating: the old sibling-substitution hole is structurally
                        gone, because there is no sibling left to substitute.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Can the operator censor users or inflate the supply?</summary>
                    <p>
                        Both are closed on chain. The minting NFT lives in the minting guard, whose
                        only spendable shape recreates the NFT at the guard and mints exactly K=64
                        NFT-only, empty-commitment blanks — burning it and minting fungible tokens are
                        consensus-impossible, so the 100M supply is frozen. A compromised operator key
                        can only choose when a batch runs. And acquisition is permissionless: the blank
                        vending machine delivers a blank to any buyer's funding input against the exact
                        pinned price, with no signature and no operator involvement — proven live by a
                        total stranger who bought both machine blanks with only its own key. The
                        operator's residual discretion is machine stock depth only.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Is this the only pool you run?</summary>
                    <p>
                        No — we run <strong class="text-white">two equally valuable pools, side by side</strong>.
                        The multi-asset BLS12-381 Groth16 pool this page describes is the flexible daily driver:
                        any fungible CashToken + BCH, variable amounts, shielded-to-shielded transfers, ≈ $0.13 per
                        action, live on mainnet with real PUSD. Its sibling is the
                        <NuxtLink to="/research/pqai" class="src-link">PQAI STARK Pool</NuxtLink> —
                        post-quantum, hash-only assumptions, <strong class="text-white">no trusted setup of any
                        kind</strong> — for the threat model that includes a quantum adversary or refuses ceremony
                        trust outright. Neither replaces the other; they share no cryptography, so they share no
                        failure. Choose by your needs.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>What do you trust today?</summary>
                    <p>
                        The deployed mainnet pools run under a real multi-party ceremony: our own
                        power-18 powers-of-tau plus the three-slot phase-2 zkey chain — Nito first,
                        Hush second, <strong class="text-white">the owner personally third and final</strong> —
                        so the toxic waste is destroyed unless all three participants collude (and
                        the owner's own slot was typed by the owner's own hands). Every contribution
                        hash is public in the ceremony record; the proving assets are re-downloaded
                        and sha256-verified byte-exact. The historical 1-of-1 disclosed setups remain
                        labeled per pool where they were used. See
                        <NuxtLink to="/ceremony" class="src-link">/ceremony</NuxtLink>.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Why not a CHIP first?</summary>
                    <p>
                        Because we could build it first. The pool needs no consensus change, so
                        the right order was: build, measure, publish evidence — then discuss what
                        (if anything) the protocol should standardize. The measured op-costs and
                        verifier sizes are inputs for exactly those discussions.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Is the on-chain verifier sound?</summary>
                    <p>
                        The generation-2 pool's verifier is the reviewed sound build
                        (<span class="font-mono text-xs">bch-groth16-bn254-sound-native</span>, 27,624 B,
                        3 inputs, one standard tx, independently reviewed 2026-10-26): every
                        accept-relevant value is computed on-chain, a baked VK constant, hash-committed
                        before any challenge it meets, or fixed by an exact field or integer equation.
                        The first generation ran <span class="font-mono text-xs">densless-msm</span>, whose
                        author withdrew the full-verifier soundness claims on 2026-10-26 (finding F6) —
                        every pool deployed before 2026-11-24 still runs it, and that record stands. The
                        swap needed <strong>no new trusted setup</strong>: both builds verify the same
                        relation under the same verifying key. The deployed current generation runs
                        the BLS12-381 role-2 rebuild of that same reviewed sound shape (the 7,563-B
                        multi6 program with the pool rules + the fee inside the proof). Still not
                        established: the role-2 hook is our own code with no independent review — the
                        bar remains the nito.cash client's own acceptance against the live pool. The
                        setups: the old chipnet demos were disclosed 1-of-1; every mainnet deployment
                        runs under the three-slot ceremony. See
                        <a href="#limits" class="src-link">09 · posture</a>.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>What is the 3-out / Notes Management?</summary>
                    <p>
                        The generation-2 pool is 2-in/2-out. The v3 3-out circuit is measured at
                        184,528 constraints (+1,056, +0.58%) and adds a third out-note: a SHIELD can
                        create two wallet-owned notes plus the Hush change, and a TRANSFER can split
                        change cleanly. It is the note-management layer, not the whole solution: the
                        deposit path (onboarding), a real nullifier set and encrypted note delivery
                        are the other v3 pieces. The 3-out is measured AND deployed as a chipnet demo:
                        SHIELD e847ef56… (out 400+300+300) → TRANSFER ef64f3dd… (out 280+210+210) →
                        UNSHIELD 300 ec31a41c… (out 112+84+84, 300 FT payout), all confirmed; the
                        3-out verifier, 201-B hook, 9-field actionHash and witness are
                        built; the new MPC (Gate 7) and the Nito client UI are not, while 3-out blanks are
                        permissionless (vending aa2020bd…); the 3-out witness path is built and byte-exact, and the proving assets are live. See
                        <a href="#notes-management" class="src-link">07 · notes management</a>.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Did the browser acceptance pass?</summary>
                    <p>
                        Yes. The nito.cash wallet ran SHIELD 1ca58773… → TRANSFER 50644d00… →
                        UNSHIELD f52008f4… through the real UI; the state is 760,400 FT and wallet A
                        holds 19,986,800 + 600 FT. Two caveats: the 400 FT transfer note is
                        undelivered (the 169-B carrier has no encrypted note), and four failed locks
                        (1,200 FT + 120,000 sats) are stuck; one public-bootstrap lock
                        (3db76294…, 1,000 FT + 30,000 sats) is sweepable. The 3-out v3 is the next
                        client surface.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Are the failed locks recoverable?</summary>
                    <p>
                        One is. 3db76294… carries the public bootstrap tag and can be swept by any
                        holder of the public seeds. The other four — 10f26fa3…, 1946084e…,
                        c3e21c7a…, dff42ddb… — carry the lost notes' private tags; their preimages
                        are gone, so they are stuck, not stealable. The total is 2,200 FT + 150,000
                        fuel sats.
                    </p>
                </details>

                <details class="faq-card reveal">
                    <summary>Is there a working wallet?</summary>
                    <p>
                        Yes, on chipnet. The nito.cash browser acceptance ran the full lifecycle
                        through the real UI — SHIELD <span class="font-mono text-xs">1ca58773…</span>
                        → TRANSFER <span class="font-mono text-xs">50644d00…</span> → UNSHIELD
                        <span class="font-mono text-xs">f52008f4…</span> — against the role-2 pool under
                        our VK, and the registry is live. The state is 760,400 FT; wallet A holds
                        19,986,800 + 600 FT. Two caveats: the 400 FT transfer note is undelivered,
                        and four failed locks are stuck (one public lock is sweepable). The 3-out v3
                        is the next client surface: 201-B carrier, 9-field actionHash, new VK/MPC.
                        See <a href="#notes-management" class="src-link">07 · notes management</a>.
                    </p>
                </details>
            </div>
        </section>

        <!-- ── CTA ── -->
        <section class="relative z-10 mx-auto w-full max-w-5xl px-6 pb-20 text-center sm:pb-28">
            <div class="cta-glow reveal relative overflow-hidden rounded-[2rem] bg-gradient-to-br from-lime-300/10 via-transparent to-violet-300/10 px-8 py-16 shadow-[0_24px_80px_-40px_rgba(190,242,100,0.35)]">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.5em] text-lime-200">gate 7 · the last gate</p>
                <h2 class="mt-6 font-display text-[clamp(1.8rem,5vw,3.6rem)] font-extrabold leading-tight text-white">
                    Before mainnet,<br /><span class="text-gradient">break the waste</span>
                </h2>
                <p class="mx-auto mt-6 max-w-xl text-base leading-relaxed text-slate-100">
                    The trusted-setup ceremony is the one thing standing between chipnet and mainnet.
                    Bring your entropy — one honest participant is all it takes.
                </p>

                <div class="mt-10 flex flex-col items-center justify-center gap-4 sm:flex-row">
                    <NuxtLink to="/ceremony" class="btn-primary btn-pulse">
                        The Hush Ceremony
                        <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="h-4 w-4">
                            <path d="M5 12h14M13 6l6 6-6 6" />
                        </svg>
                    </NuxtLink>

                    <!-- TODO: replace href with the live bitcoincashresearch.org topic URL once the flagship post is published -->
                    <a href="#" class="btn-ghost opacity-60" title="discussion thread link goes live with the publication" @click.prevent>
                        Discuss on BCH Research — soon
                    </a>
                </div>

                <p class="mt-6 font-mono text-[0.78rem] uppercase tracking-[0.3em] text-slate-200">[ discussion link pending publication ]</p>
            </div>
        </section>

        <!-- ── Pager ── -->
        <section class="relative z-10 mx-auto w-full max-w-5xl px-6 pb-24">
            <div class="pager reveal">
                <NuxtLink to="/research" class="pager-link">
                    <span class="pager-dir">← all topics</span>
                    <span class="pager-title">Research hub</span>
                </NuxtLink>
                <NuxtLink to="/research/cashfusion" class="pager-link right">
                    <span class="pager-dir">next topic →</span>
                    <span class="pager-title">CashFusion</span>
                </NuxtLink>
            </div>
        </section>

</template>
