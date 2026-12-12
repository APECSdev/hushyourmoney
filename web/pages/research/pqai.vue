<!-- web/pages/research/pqai.vue — topic 07 (the PQAI STARK Pool — the post-quantum sibling) -->

<script setup lang="ts">
/* Shared shell + styles come from layouts/research.vue (user refactor 2026-11-13). */
definePageMeta({
    layout: 'research',
})

/* OpenGraph + Twitter + canonical (shared composable; per-page poster). */
useOg({
    title: `PQAI STARK Pool — Hush Your Money`,
    description: `The PQAI STARK Pool: post-quantum privacy with NO trusted setup and NO operator — every action is a permissionless covenant execution and every fee is prepaid by the users. Hash-only assumptions, a Plonky3 STARK verifier in 118 bytes of script, and the full lifecycle confirmed on chipnet.`,
    path: '/research/pqai',
    image: '/posters/research.jpg',
    type: 'article',
    imageAlt: `The PQAI STARK Pool — post-quantum shielding with no trusted setup`,
})

/* Scroll-reveal (shared composable). */
useReveal()

/* ── The chipnet rehearsal (all measured 2026-12-10; every tx merkle-verified) ── */
const REHEARSAL = [
    { step: 'genesis', txids: ['f382f41d9cfde05e7efb9b72e66aeb1cfa685f43ea667a04aa1f8cf519c8c9e5'], block: 368908, size: '477 B', note: 'D + W born — two mutable NFTs, NO minting NFT: the category can never mint again' },
    { step: 'deposits ×16', txids: ['101f975708e788a0a49d13f991927448c08f4314441511537ecfb3e40e485840', '3869e5692399fd6fbe3d0ce11fa85eca4432e3ec820a55ac7e3bfdbd08ff8ae7'], block: 368911, size: '733 B each', note: 'chained unconfirmed, one block; D-covenant at 5.8% op (head + tail shown)' },
    { step: 'flush 1', txids: ['aada77dd4c029c725b2a238d9e956be6321456209b415c55a75e42536aed0492'], block: 368913, size: '42,113 B', note: '41 Poseidon2 compressions IN SCRIPT, 4 workers (max 90.5% op); root 57fc4121… = the offline tree' },
    { step: 'deposits ×16', txids: ['2603614842835d265bccc32c94d6dd85291f6f34e3bc37574285e60d780197d'], block: 368914, size: '733 B each', note: 'round two (the chain tail shown)' },
    { step: 'flush 2', txids: ['d18c40d2c2d7acaa9f69e761122fbe903262341d124b0938ae8732602f759e01'], block: 368916, size: '42,113 B', note: 'root 7a99ffde… → ring slot 1' },
    { step: 'withdrawal 1', txids: ['3e4ffb7fa92b27aa46d432fc53b64a7bec89f1ede9afebe4b933cd197ce140a3', 'e4677590498bf622bfb9a881c41b3f2950e069d69ee2aee35acec9f5fc205d6b'], block: 368921, size: '91,229 + 41,673 B', note: 'a real 74,800-B STARK proof verified ON CHAIN — note 3 against ring root 0; payout 65,000 sats public (tx0 + tx1)' },
    { step: 'withdrawal 2', txids: ['d37f2ac6e3626276081c58802c342f88bb2e264efe83e17f4d69fec7c2205ee4', '8ab37e5b0aadca45a68d905c1aa458595da747c7e291c468cc492cd573848e98'], block: 368925, size: '91,229 + 41,705 B', note: 'note 20 against ring root 1; the nullifier set now carries BOTH keys; payout 65,000 sats public (tx0 + tx1)' },
]

/* ── The 2026-12-12 LIVE k=3 self-funding rehearsal (the production denomination,
      every fee prepaid by the users; all sizes/fees/outputs byte-exact the dry) ── */
const REHEARSAL_SF = [
    { step: 'genesis', txids: ['be8ead18abc10d9c2033e2f76e3adb2e6c41eddd116a5c5aaef42450e7844b16'], block: 371674, size: '477 B', note: 'D + W born at the production denomination: D = 1,000,000, W born at 2,000,000 = N×D' },
    { step: 'deposits ×16', txids: ['843ad7df41620d01a6c1d690539ea18a0bfed8daca5fca91f01ed64e3d354d1c', '73a51fd11ae7a7cf2949914eefa4008d43b307eb7dccadc0035df73840942ade'], block: 371675, size: '763 B each', note: '8-deposit chunks (k=3) chained unconfirmed — every depositor prepaid D + f' },
    { step: 'flush 0', txids: ['cc0b7df3c99a4821a010580a7ed4709d90b93160743b7673e09cf6c64bfc3884'], block: 371676, size: '66,391 B', note: 'SELF-FUNDED: the 8 prepaid f’s pay the keeper fee 70,000 + the surplus to whoever ran the flush' },
    { step: 'flush 1', txids: ['3b2386aba4a81e175792cc21219510bd30244f92ac4560cf76edfd58751b80a5'], block: 371679, size: '66,391 B', note: 'ring slot 1; both flush roots byte-equal the offline tree' },
    { step: 'pair withdrawal', txids: ['3874745c2bf818fa4a6abbbbaaaffbfac5864f9819c097e0f9becd33097e47f5', 'fdc72f4c289eeb1f78f1b32f802fa403c64419fbf6631fed8820de590e6d2ca3'], block: 371687, size: '4,988 + 87,445 B', note: 'TWO notes in ONE m1n2 STARK pair (notes 0,1 @ root 0); the withdrawer’s fund tx fronts the chain’s fees' },
    { step: 'tx1 + tx2', txids: ['a28eb9516d18756b189d457b163a96e90d78040b39fe0c08bace68637414ef96', '24935460e58eae2b57fb04a7bb70410fe5b665937658609752c703ef5289febb'], block: 371688, size: '87,200 + 97,599 B', note: 'the A-tail and the B-opener of the proof chain' },
    { step: 'tx3 — the proof', txids: ['195755b07560bc1d0993f1f73c75dd99f1cf712e79da395a0bd4130933afb88a'], block: 371689, size: '86,514 B', note: 'the B-tail + W: fees 395,171 total = 1.106 sat/B; TWO 790,000 payouts public; the PHI release returned as the proven change output 379,299 — net cost = the miner fees, exactly' },
]

/* ── The 2026-12-13 TIER FLEET (seven pools live; the mainnet ladder staged) ── */
const FLEET = [
    { tier: 1, chipD: '10,000', mainD: '10M ≈ $25', state: 'flushed ×1', w: '180,000 = 100k + 8×10k', genesis: '636538feef663a44ff84b691aeeac34bf34a4bf95e56923c9b666e09b7aa19c7' },
    { tier: 2, chipD: '50,000', mainD: '50M ≈ $125', state: 'flushed ×1', w: '500,000 = 100k + 8×50k', genesis: '892b248d802d94a6889be76dd1e3f44bde25a3af343bfc51ccb97596662dd794' },
    { tier: 3, chipD: '100,000', mainD: '100M ≈ $250', state: 'flushed ×1', w: '900,000 = 100k + 8×100k', genesis: '1971f8d612e7b33b2e74f974c2db77601406bec6486b9ff27ab6286b2a4747c2' },
    { tier: 4, chipD: '500,000', mainD: '500M ≈ $1,250', state: 'awaiting depositors', w: '100,000 (the float)', genesis: 'ecb1c82319e93a4753912bbe5c22ea75fd9161cccb276d86b1caa4df3561f409' },
    { tier: 5, chipD: '1,000,000', mainD: '1B ≈ $2,500', state: 'full lifecycle: flushed ×1, pair withdrawn', w: '6,100,000 = 100k+8M−2M', genesis: 'ac413b3782b8f6ef01a6c3f32684bafc13e98f7bb77d5a98a4d9603a36a5d681' },
    { tier: 6, chipD: '5,000,000', mainD: '5B ≈ $12,500', state: 'awaiting depositors', w: '100,000 (the float)', genesis: '8ff689cde95f4f497068d56f9be9bad4228b9750d2536031b84d144d729a7143' },
    { tier: 7, chipD: '10,000,000', mainD: '10B ≈ $25,000', state: 'awaiting depositors', w: '100,000 (the float)', genesis: '8ca7a6443fa1e331d4321d49fdad00571df92632c0e0aca2b6a742a1158302d0' },
]

/* ── The two-pool comparison (the owner's standing directive: two equally
      valuable pools, chosen by individual needs — never a migration chain) ── */
const COMPARE = [
    { k: 'proof system', bls: 'Groth16 (pairings, KZG-style ceremony artifacts)', pqai: 'Plonky3 STARK — FRI, hash-only' },
    { k: 'trusted setup', bls: 'REQUIRED — our own 3-slot PoT + 3-slot zkey ceremony, run twice', pqai: 'NONE. This is the defining property.' },
    { k: 'assumptions', bls: 'pairing soundness + ceremony honesty (entropies destroyed)', pqai: 'hash collision resistance only' },
    { k: 'assets', bls: 'ANY fungible CashToken + BCH in ONE tree (PUSD, any token, native BCH)', pqai: 'BCH only' },
    { k: 'amounts', bls: 'variable — any value, any mix, fees carved from the actor\u2019s own notes', pqai: 'fixed denomination D per pool' },
    { k: 'shielded→shielded', bls: 'yes — full DEPOSIT / TRANSFER / UNSHIELD matrix', pqai: 'no — deposit → flush → withdraw' },
    { k: 'cost per action', bls: '≈ $0.13 flat (mainnet-measured)', pqai: 'deposit ≈ $0.03 all-in (tx fee + the flush share f) · flush ≈ $0.17, self-funded from the prepaid f · withdrawal ≈ $0.45–0.91 SELF-FUNDING (PHI covers the whole chain)' },
    { k: 'anonymity set', bls: 'one shared tree, grows with every action', pqai: 'grows in 8-deposit flush chunks (k=3)' },
    { k: 'quantum posture', bls: 'pairings fall to a quantum computer (Shor)', pqai: '~64-bit vs a quantum adversary today (hash-only); 128-bit classical; the gen-2 Q100 build (≥ 100 quantum) is delivered and gated off-chain — steps 1–7 + the withdrawal and deposit rows green, ~106.7-bit quantum, awaiting its chipnet re-rehearsal' },
    { k: 'status', bls: 'LIVE on mainnet with real PUSD — the full matrix confirmed', pqai: 'generation 2 (≥ 100-bit quantum) chipnet re-rehearsal CONFIRMED — the pair withdrawal on chain; productization pending' },
]

/* ── The honest not-built record (unchanged from the research reports) ── */
const GAPS = [
    { item: 'the relayer — cut by design', detail: 'the pooled relayer service was deliberately cut in favor of a future wallet integration: the wallet broadcasts its own withdrawal through public electrum servers. There is no pooled service to seize and no relayer that ever learns user IPs — the Tornado Cash lesson applied.' },
    { item: 'S6 multi-note withdrawals (M1-N)', detail: 'withdrawing N·D in one proof needed a taller AIR, new vectors and a λ re-check — BUILT AND GATED through the covenant: the sequential-blocks M1N100Air (m1n2 106,746 B / m1n4 107,938 B, the exhaustive mutation sweeps 100% caught, the λ re-check holding the ≥ 100-bit quantum posture for every shape), the engine fit (both grades green over 4 txs, the pair gates with the live W, the N=1 shapes byte-identical), and the W covenant N-insert branch (N chained absence walks — the chain itself rejects duplicated keys on chain; the battery green). The driver --notes flow + the REAL chipnet rehearsal are DONE: a fresh N=2 pool, 16 distinct deposits, the flush, then the first N=2 domain-separated post-quantum STARK withdrawal on a live network — the 4-tx chain (358,724 B) CONFIRMED at chipnet block 370887 with 2 payouts of 65,000 sats executed publicly and the W N-insert advanced on chain. M1-N is COMPLETE: built, gated, and live.' },
    { item: 'simulation extractability', detail: 'assumed, not proved (BCIKS20 Thm 7.2; the FRI step is internally reviewed in BATCHING-PROOF.md — not externally).' },
    { item: 'fixed denominations', detail: 'D is baked per pool: no variable amounts, no shielded→shielded transfers, no CashTokens on this pool.' },
    { item: 'anonymity growth', detail: 'the set grows in 8-deposit chunks (k=3, the measured fleet decision — the designed k=2 is geometrically impossible on the six-worker flush shape: 28 compress-levels at ~1.0M op each cannot fit the per-input budget under any 6-way split); a single-note withdrawal ≈ 179 KB over 4 txs, a 2-note M1-N withdrawal ≈ 359 KB.' },
    { item: 'the honest quantum level', detail: '~64-bit against a quantum adversary (128-bit classical) — the write-up\u2019s adjudication: the circulating ~85-bit figure was the BHT ceiling on the 256-bit digests (an upper bound), not the level; the Grover-halved binding round binds at ~64. The generation-2 target (≥ 100 quantum) is unreachable by re-parameterizing this shape and ships as parallel repetition (×2, domain-separated) + the 5-element digest: ~106.7-bit quantum, ~256-bit classical. THE Q100 BUILD — STEPS 1–7 + THE ACTION ROWS DELIVERED, EVERY GATE GREEN: the width-12 permutation (10,002/10,002 differential vs the pinned crate), the 5-element digest family (the [u64;5] lane digests — serde\u2019s measured array limit forced the representation), the width-25 M1 AIR (25,600/25,600 mutations rejected), the Q128 configuration (measured λ_IOP 128.06 binding fold1 — identical to the deployed set, no PoW bump; combined ≈ 256-bit classical, ≈ 106.7-bit quantum — ≥ 100 now measurement-backed), the ×2 emission (both DS proofs in one run, byte-distinct, each rejecting under the other\u2019s challenger, tamper-swept clean); the model layer complete — the AIR-at-OOD divergence root-caused to a one-line Pop width default (a transcript-hash oracle pins the digest chain, never the sample position), the engine generators graded green on all four official pair vectors (the digest-32 regression byte-identical, the honest cost 179,477 B per proof), and the withdrawal pair plan: ONE R, FOUR SLOTS — the 4-tx A/B plan with the DS derived at runtime from the thread token, THE RECEIPT CHAIN as the on-chain A=B binding that forces two forgeries (tx0 mints the statement receipt from its own verified statement; tx2 recomputes it from its own HEAD tail), the negative controls biting (the statement mix, proof A twice), measured 273,336 B over 4 txs ≈ $0.68 at $250/BCH — cheaper than two separate withdrawals (358,954 B); the in-script width-12 Poseidon2-Goldilocks (the 22 partial rounds as one OP_BEGIN/UNTIL loop over a blob — the straight-line compress exceeds the 10,000-B unlocking — pinned 504/504 against the prover\u2019s own witness dumps, 100/100 plain rejections); and the deposit side: the D covenant at digest 40 (the 65-B commitment unchanged — the queue and depHash are SHA-256 digests; only the inputs widened: the 40-B leaf, the 26×40 frontier, the 280-B MID), the flush over SIX workers balanced at 7 compressions each (the live 8-compression worker measured 100.18% of the op budget — over), the 73-case acceptance battery green (17 flushes / 272 deposits, every root = the offline tree, the epoch-16 ring wraparound proven, and the latent ring-walk liveness bug found and fixed — the 32-B sibling splits would fail-closed on real 40-B ring roots; all four pair vectors re-graded green post-fix). MEASURED: deposit 675 B at ~5.8% of the op budget, flush 66.4 KB over 8 covenant inputs, the pair withdrawal 273,336 B. **THE CHIPNET RE-REHEARSAL — CONFIRMED ON PUBLIC CHIPNET (the generation-2 build live end-to-end): genesis (D + W born empty) → 32 deposits → 2 flushes (66,377 B each, every root = the offline tree) → THE PAIR WITHDRAWAL: a fresh ds=0/ds=1 proof pair (85,456/85,776 B, proved in 57 s) against the real note and root, the 4-tx receipt-chain plan — 273,342 B, every input VM-verified before broadcast, all four txs merkle-confirmed, the payout 65,000 sats executed publicly, the withdrawal\u2019s ring path carrying a real 40-B root sibling (the ring-walk fix exercised live). Both DS proofs verified by consensus on a real network — the first ×2 domain-separated withdrawal ever run on chain.** THE REMAINING STEPS: M1-N multi-note withdrawals on the Q100 base, then the tier fleet — and mainnet on the owner\u2019s go.' },
]

/* ── The Tornado Cash lessons (the owner's public-record directive, 2026-12-10) ── */
const TC_LESSONS = [
    {
        lesson: 'lesson 1 · profit makes an owner',
        tc: 'The count that landed on Storm was the unlicensed money-transmitting-business count — a statute that requires a business and revenue. The relayer fee cut and the TORN token were the predicate: whoever profits from operating a privacy tool becomes its owner in the eyes of a prosecutor.',
        answer: 'No fee flows from either pool to anyone. The Groth16 pool\u2019s action fees are carved in-proof from the actor\u2019s own in-pool notes; the PQAI flush incentive is permissionless (anyone may flush any round, sized to the flusher\u2019s own transaction costs — a miner-fee analog, not a revenue stream). No token, no DAO, no fee percentage, no relayer list exists anywhere in either design. An integrator builds a client; nothing flows from the pools to them.',
    },
    {
        lesson: 'lesson 2 · edges die, cores survive',
        tc: 'Tornado Cash died at its edges — the frontend and the relayer network were seized — while the immutable contracts kept running. The core was unstoppable; everything around it was not.',
        answer: 'There is no server in either action path (pure covenants; the wallet broadcasts its own transactions through public electrum servers), no operator or admin key in any supply or liveness path — nothing consumable per action, nothing to cut off — and no implementation is load-bearing: the protocols, tooling, witness recipes and pool registry are published, so any wallet can implement either pool. If any one client disappears, the pools run on.',
    },
    {
        lesson: 'lesson 3 · the realistic harm is exchange flagging',
        tc: 'After the sanctions, the operative consequence was exchanges flagging TC-adjacent outputs — not code seizure. No design can prevent a regulator from listing addresses.',
        answer: 'What a design can do is ensure there is nothing to seize, no one to subpoena for keys, and no entity whose profit motive creates the case. Withdrawals pay a fresh payout address by construction, and the publication posture is a technical record: measured costs, stated gaps, reproducible recipes.',
    },
]

/* ── Sources ── */
const SOURCES = [
    { label: 'DESIGN-T9 — the PQAI pool design of record', href: 'https://github.com/mr-zwets/zk-verifier-bench/blob/main/research/pq-pool/DESIGN-T9.md' },
    { label: 'Track 8 report — the STARK verifier on CashVM', href: 'https://github.com/mr-zwets/zk-verifier-bench/blob/main/research/pq-stark/REPORT.md' },
    { label: 'Track 9b report — deposits, flush, soundness', href: 'https://github.com/mr-zwets/zk-verifier-bench/blob/main/research/pq-pool/REPORT.md' },
    { label: 'SOUNDNESS-T9 — lemmas L1–L7, 0 blockers / 0 majors', href: 'https://github.com/mr-zwets/groth16_cashscript/blob/main/research/pq-pool/SOUNDNESS-T9.md' },
    { label: 'the soundness / extractability write-up + the quantum adjudication (the gen-2 route)', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/pqai-chipnet/PQAI-SOUNDNESS-AND-EXTRACTABILITY.md' },
    { label: 'the Q100 build spec — the generation-2 build record, steps 1–10', href: 'https://github.com/APECSdev/pusd-shielded-pool/blob/master/pqai-chipnet/PQAI-Q100-BUILD-SPEC.md' },
    { label: 'the chipnet rehearsal record + the two on-chain proofs', href: 'https://github.com/APECSdev/pusd-shielded-pool/tree/master/pqai-chipnet' },
    { label: 'the pool registry entry (generation 5)', href: 'https://github.com/APECSdev/hushyourmoney/blob/master/pool-registry.json' },
]
</script>

<template>

    <!-- ── Topic hero ── -->
    <section class="relative z-10 mx-auto flex min-h-[72vh] w-full max-w-7xl flex-col items-center justify-center px-6 pb-20 pt-14 text-center">

        <NuxtLink to="/research" class="crumb animate-rise" style="animation-delay: 0.04s">
            ← research
        </NuxtLink>

        <p class="mt-8 font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200 animate-rise" style="animation-delay: 0.1s">
            topic 07 · post-quantum · no trusted setup
        </p>

        <h1 class="mt-5 font-display text-[clamp(2.6rem,7vw,5.2rem)] font-bold leading-[0.98] text-white animate-rise" style="animation-delay: 0.16s">
            PQAI STARK Pool
        </h1>

        <p class="mt-5 max-w-3xl text-lg leading-relaxed text-slate-200 animate-rise sm:text-xl" style="animation-delay: 0.22s">
            The post-quantum sibling of our BLS12-381 pool. A Plonky3 STARK proof — hashes only,
            <strong class="text-white">no trusted setup, no ceremony, nothing to destroy</strong> —
            verified on-chain by Bitcoin Cash script. The full dress rehearsal is confirmed on
            public chipnet, and the <strong class="text-white">generation-2 build is measured at
            ≈ 106.7-bit quantum / ≈ 256-bit classical with its ×2 withdrawal confirmed on chain</strong>.
        </p>

        <div class="mt-8 flex flex-wrap items-center justify-center gap-3 animate-rise" style="animation-delay: 0.28s">
            <span class="badge-live badge">gen-2 · ≥ 100-bit quantum · measured</span>
            <span class="badge-done badge">chipnet rehearsals · complete ×2</span>
            <span class="badge badge-mid">no Nito wallet plans at this time</span>
        </div>

        <div class="mt-10 flex flex-wrap items-center justify-center gap-4 animate-rise" style="animation-delay: 0.34s">
            <a href="#two-pools" class="btn-primary">Two pools, one stack</a>
            <a href="#rehearsal" class="btn-ghost">The on-chain record</a>
            <NuxtLink to="/research/bls12-381" class="btn-ghost">The BLS12-381 pool →</NuxtLink>
        </div>

        <div class="mt-14 grid w-full max-w-4xl grid-cols-2 gap-3 sm:grid-cols-4">
            <div class="stat-card animate-rise" style="animation-delay: 0.4s">
                <p class="stat-num">118 B</p>
                <p class="stat-label">the on-chain verifier engine (R)</p>
            </div>
            <div class="stat-card animate-rise" style="animation-delay: 0.44s">
                <p class="stat-num">0</p>
                <p class="stat-label">trusted setups required — ever</p>
            </div>
            <div class="stat-card animate-rise" style="animation-delay: 0.48s">
                <p class="stat-num">~106.7-bit</p>
                <p class="stat-label">gen-2 quantum security (≈256-bit classical) — measured</p>
            </div>
            <div class="stat-card animate-rise" style="animation-delay: 0.52s">
                <p class="stat-num">299/300</p>
                <p class="stat-label">regtest gates passed (1 refusal = the attack test)</p>
            </div>
        </div>

    </section>

    <!-- ── 00 · THE HEADLINE: the quantum ledger ── -->
    <section id="quantum-lift" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">00 · the headline · the quantum ledger</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                From ~64-Bit to ~106.7-Bit — Corrected, Engineered, Measured, Run on Chain
            </h2>
        </div>

        <div class="reveal mt-8 grid gap-4 sm:grid-cols-[1fr_auto_1fr]">
            <div class="gate-card border-rose-400/30 text-center">
                <p class="font-mono text-[0.7rem] uppercase tracking-[0.3em] text-rose-300">the deployed proof, honestly</p>
                <p class="mt-3 font-display text-[clamp(2.4rem,6vw,4rem)] font-bold text-white">~64-bit</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    quantum security per proof — the Grover-halved binding round. Our own adjudication:
                    the ~85-bit figure first published was the BHT collision <em>ceiling</em> on 256-bit digests,
                    an upper bound, not the level. We corrected the record.
                </p>
            </div>
            <div class="flex items-center justify-center">
                <span class="font-display text-4xl text-cyan-300">→</span>
            </div>
            <div class="gate-card border-cyan-300/40 text-center">
                <p class="font-mono text-[0.7rem] uppercase tracking-[0.3em] text-cyan-200">generation 2 — the ×2 pair</p>
                <p class="mt-3 font-display text-[clamp(2.4rem,6vw,4rem)] font-bold text-white">~106.7-bit</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    quantum, ≈ 256-bit classical — <strong class="text-white">measurement-backed</strong>: per-proof
                    λ<sub>IOP</sub> 128.06 (binding, identical to the deployed set — no PoW bump needed); BHT on the
                    320-bit digests binds at 106.7. ≥ 100 achieved, not claimed.
                </p>
            </div>
        </div>

        <div class="reveal mt-6 grid gap-4 md:grid-cols-2">
            <div class="gate-card">
                <p class="font-mono text-[0.7rem] uppercase tracking-[0.3em] text-lime-200">the engineering</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    You cannot re-parameterize past the bound — the fix is architectural: <strong class="text-white">×2
                    domain-separated parallel repetition</strong> (the same statement proved twice under Fiat–Shamir
                    transcripts seeded differently, both verified on chain in one withdrawal) and <strong class="text-white">every
                    binding digest widened to 320 bits</strong> (the 5-element SHA-256 composite). An attacker must forge two
                    independent proofs whose every challenge derives from domain-separated transcripts.
                </p>
            </div>
            <div class="gate-card">
                <p class="font-mono text-[0.7rem] uppercase tracking-[0.3em] text-lime-200">the proof on chain</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    The generation-2 withdrawal ran on public chipnet: a fresh ds=0/ds=1 proof pair (85,456 + 85,776 B,
                    byte-distinct, each rejecting under the other's challenger) against a real note and root — both verified
                    by consensus in a four-tx receipt-chain plan (273,342 B), the payout executed publicly. The on-chain
                    receipt chain enforces the pairing: a single forgery cannot satisfy both slots, so the ×2 holds at
                    consensus level, not as a client-side claim. As far as our record shows, the first ×2 domain-separated
                    withdrawal ever verified by a live network.
                </p>
            </div>
        </div>

        <p class="reveal mt-6 text-sm leading-relaxed text-slate-400">
            Sources: the adjudication and the gen-2 λ ledger in
            <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/pqai-chipnet/PQAI-SOUNDNESS-AND-EXTRACTABILITY.md" target="_blank" rel="noopener" class="text-cyan-300 underline decoration-cyan-300/40 hover:decoration-cyan-300">PQAI-SOUNDNESS-AND-EXTRACTABILITY</a>
            and the 10-step build record in
            <a href="https://github.com/APECSdev/pusd-shielded-pool/blob/master/pqai-chipnet/PQAI-Q100-BUILD-SPEC.md" target="_blank" rel="noopener" class="text-cyan-300 underline decoration-cyan-300/40 hover:decoration-cyan-300">PQAI-Q100-BUILD-SPEC</a>.
        </p>
    </section>

    <!-- ── 01 · the name, stated honestly ── -->
    <section id="name" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">01 · the name</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                "PQAI" Is the Brand. Post-Quantum Is the Substance.
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                We ship under the industry's post-quantum banner — but every technical sentence on
                this site stays exactly what the engineering is. The PQAI STARK Pool is a
                <strong class="text-white">post-quantum</strong> shielded pool: its security rests on
                hash functions, the assumption a quantum computer attacks slowest. No component of
                the pool is an AI system, and we will never write a sentence that says otherwise —
                false technical claims are the fastest way to lose the credibility this research
                is built on.
            </p>
            <p class="mt-4 max-w-3xl text-base leading-relaxed text-slate-400">
                Why the pool earns the post-quantum name where others can't: Groth16 pools — ours
                included — rest on elliptic-curve pairings, which a sufficiently large quantum
                computer breaks outright (Shor's algorithm). This pool's proof system is a STARK:
                collision-resistant hashes are its only assumption, and its honest quantum security
                level — ~85-bit — is measured and published, not marketing.
            </p>
        </div>
    </section>

    <!-- ── 02 · the architecture ── -->
    <section id="architecture" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">02 · the architecture</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                Hashes All the Way Down
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                One pool category, two state UTXOs (D and W), a 118-byte verifier engine, and
                worker inputs that compute the tree itself in script. Everything fits TODAY's
                standard Bitcoin Cash relay rules — no raised limits, no non-standard scripts.
            </p>
        </div>

        <div class="reveal mt-10 overflow-x-auto rounded-2xl border border-white/10 bg-white/[0.03] p-6 backdrop-blur">
<pre class="font-mono text-[0.72rem] leading-relaxed text-slate-300 sm:text-[0.8rem]">
        ┌──────────────────────────────────────────────────────────────────────┐
        │  the PQAI STARK pool — one category, two state UTXOs, no ceremony   │
        └──────────────────────────────────────────────────────────────────────┘

   deposit (763 B class, permissionless)          flush (66.4 KB, self-funded keeper)
   ┌────────────┐   leaf + D + f   ┌────────────┐  2^k leaves ┌──────────────────┐
   │ any user   │ ───────────────▶ │  D-state   │ ──────────▶ │  6 worker inputs │
   └────────────┘                 │ SHA-256    │  (8 at k=3) │  the Poseidon2   │
                                  │ queue      │             │  tree fold       │
                                  │ (2^k max)  │             │  computed IN     │
                                  └────────────┘             │  SCRIPT          │
                                                                  └────────┬─────────┘
                                        new root (equals the offline tree)  │
                                                                           ▼
   withdrawal (4 txs, ≈179–359 KB, ┌────────────────────────────────────────────┐
   SELF-FUNDING — PHI pays)        │  W-state                                      │
   ┌────────────┐  spend note      │  · nullifier set: SHA-256 SMT, absence-proven │
   │ note owner │ ───────────────▶ │  · root ring: 16 slots (16 flushes deep)     │
   └────────────┘  + STARK proof    │  · holds the pool's backing                 │
        Plonky3 M1                    │                                              │
        nk · r · 30 siblings          └────────────────────────────────────────────┘
        CTX = SHA-256(outputs[1..])
           │                    ▲
           ▼                    │ R: the 118-B engine checks the proof
        ┌────────────────────────────────┐        (12-input-class layout,
        │  R verifies the STARK on chain  │         the code riding the witnesses)
        └────────────────────────────────┘
</pre>
        </div>

        <div class="mt-8 grid gap-4 sm:grid-cols-3">
            <div class="gate-card reveal">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200">the nullifier set</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    A SHA-256 sparse Merkle tree, depth 64, keyed by a truncated hash of the
                    nullifier. Every withdrawal proves its nullifier ABSENT and inserts it —
                    double-spends are consensus-impossible, not policy.
                </p>
            </div>
            <div class="gate-card reveal">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200">the deposit tree</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    Poseidon2-Goldilocks, depth 30 — the same hash the STARK proves, so the tree
                    and the proof speak one language. Deposits queue in a SHA-256 chain; the
                    flush appends 16 at once.
                </p>
            </div>
            <div class="gate-card reveal">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200">the root ring</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    16 slots committing the flush history. A proof stays valid for ≥256 deposits
                    after its root; old roots expire as the ring wraps — all enforced in script.
                </p>
            </div>
        </div>
    </section>

    <!-- ── 03 · two pools, one stack ── -->
    <section id="two-pools" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">03 · the choice</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                Two Pools. Pick by Your Threat Model.
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                We do not believe one pool is "better" than the other — that's why both live in
                our registry side by side, and why neither replaces the other. They are
                <strong class="text-white">equally valuable for different needs</strong>: the
                BLS12-381 Groth16 pool is the flexible daily driver; the PQAI STARK pool is the
                trust-minimized, post-quantum stronghold.
            </p>
        </div>

        <div class="reveal mt-10 overflow-x-auto rounded-2xl border border-white/10 bg-white/[0.03] backdrop-blur">
            <table class="data-table min-w-[760px]">
                <thead>
                    <tr>
                        <th scope="col">choose by</th>
                        <th scope="col">BLS12-381 Groth16 pool</th>
                        <th scope="col">PQAI STARK pool</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="row in COMPARE" :key="row.k">
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">{{ row.k }}</td>
                        <td class="text-slate-100">{{ row.bls }}</td>
                        <td class="text-slate-100">{{ row.pqai }}</td>
                    </tr>
                </tbody>
            </table>
        </div>

        <p class="reveal mt-6 max-w-3xl text-sm leading-relaxed text-slate-400">
            The short version: if you want any CashToken asset, variable amounts, shielded-to-shielded
            transfers and the cheapest full lifecycle today, use the Groth16 pool. If your threat model
            includes a quantum adversary — or you refuse to trust that any ceremony was run honestly —
            the PQAI pool is the only pool on this chain for you.
        </p>
    </section>

    <!-- ── 04 · the on-chain rehearsal ── -->
    <section id="rehearsal" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">04 · the evidence</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                The Chipnet Dress Rehearsal — Every Tx Confirmed
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                The full lifecycle ran on public chipnet TWICE. First (2026-12-10) at the demo
                denomination; then again (2026-12-12) at the production denomination with the
                self-funding fee model — every fee prepaid by the users, nothing subsidized, and
                every size, fee, and output landing byte-exact the offline prediction. Every input
                of every broadcast transaction was VM-evaluated consensus + standard BEFORE
                broadcast, every confirmation was merkle-verified against its block header, and
                every fee cleared ≥ 1 sat/B. Explorer links below are live.
            </p>
        </div>

        <div class="mt-10 space-y-3">
            <div v-for="r in REHEARSAL" :key="r.step + r.block" class="gate-card reveal flex flex-col gap-2 sm:flex-row sm:items-center sm:gap-4">
                <span class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200 sm:w-32 shrink-0">{{ r.step }}</span>
                <div class="min-w-0 flex-1">
                    <p class="text-sm text-slate-200">{{ r.note }}</p>
                    <p class="mt-1 font-mono text-[0.72rem] text-slate-400">block {{ r.block }} · {{ r.size }}</p>
                </div>
                <div class="flex shrink-0 flex-col gap-2 sm:flex-row">
                    <a v-for="t in r.txids" :key="t" :href="`https://explorer.selene.cash/tx/${t}?network=chipnet`" target="_blank" rel="noopener noreferrer" class="tx-btn">
                        <span class="tx-chip">tx</span>
                        <span class="tx-id">{{ t.slice(0, 16) }}…</span>
                        <span aria-hidden="true">↗</span>
                    </a>
                </div>
            </div>
        </div>

        <div class="reveal mt-12">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">the self-funding rehearsal · 2026-12-12 · the production denomination</p>
            <h3 class="mt-3 font-display text-2xl font-bold text-white sm:text-3xl">
                Nobody Subsidizes Anything — Proven Live
            </h3>
            <p class="mt-3 max-w-3xl text-sm leading-relaxed text-slate-300 sm:text-base">
                D = 1,000,000 sats, flush chunks of 8 (the measured k=3 fleet decision), PHI =
                210,000 prepaid per note. The two payouts and the returned change below are the
                on-chain proof of the fee model: the withdrawer paid the miner fees and nothing
                else — the prepaid release came back as a proven change output.
            </p>
        </div>

        <div class="mt-6 space-y-3">
            <div v-for="r in REHEARSAL_SF" :key="r.step + r.block" class="gate-card reveal flex flex-col gap-2 sm:flex-row sm:items-center sm:gap-4">
                <span class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200 sm:w-32 shrink-0">{{ r.step }}</span>
                <div class="min-w-0 flex-1">
                    <p class="text-sm text-slate-200">{{ r.note }}</p>
                    <p class="mt-1 font-mono text-[0.72rem] text-slate-400">block {{ r.block }} · {{ r.size }}</p>
                </div>
                <div class="flex shrink-0 flex-col gap-2 sm:flex-row">
                    <a v-for="t in r.txids" :key="t" :href="`https://explorer.selene.cash/tx/${t}?network=chipnet`" target="_blank" rel="noopener noreferrer" class="tx-btn">
                        <span class="tx-chip">tx</span>
                        <span class="tx-id">{{ t.slice(0, 16) }}…</span>
                        <span aria-hidden="true">↗</span>
                    </a>
                </div>
            </div>
        </div>

        <div class="reveal mt-12">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">the tier fleet · 2026-12-13 · seven pools live</p>
            <h3 class="mt-3 font-display text-2xl font-bold text-white sm:text-3xl">
                Seven Denominations, One Driver — Live
            </h3>
            <p class="mt-3 max-w-3xl text-sm leading-relaxed text-slate-300 sm:text-base">
                The full product shape: seven pools, seven baked denominations, one driver. The
                withdrawal covenant turned out to need <em class="text-lime-300">no genesis anchor
                at all</em> — it enforces only the per-transaction deltas, and no withdrawal can
                precede the first flush (which funds it 8× over). So each pool is born at the
                float, the W value equals the live backing at all times, and the whole
                seven-tier fleet costs ~$0.56 of capital instead of ~333 BCH. The chipnet
                rehearsal runs the ladder at 1/1000th scale (the denominations there are
                arbitrary — the mechanics are what is being proven); mainnet gets the real
                ladder on the right.
            </p>
        </div>

        <div class="mt-6 overflow-x-auto">
            <table class="w-full min-w-[760px] border-separate border-spacing-0 text-left text-sm">
                <thead>
                    <tr class="font-mono text-[0.72rem] uppercase tracking-widest text-slate-400">
                        <th scope="col" class="pb-2 pr-4">tier</th>
                        <th scope="col" class="pb-2 pr-4">D · chipnet</th>
                        <th scope="col" class="pb-2 pr-4">D · mainnet ladder</th>
                        <th scope="col" class="pb-2 pr-4">state</th>
                        <th scope="col" class="pb-2 pr-4">W on chain (the dispatch, live)</th>
                        <th scope="col" class="pb-2">genesis</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="f in FLEET" :key="f.tier" class="align-top">
                        <td class="py-2 pr-4 font-mono text-cyan-200">{{ f.tier }}</td>
                        <td class="py-2 pr-4 font-mono text-slate-200">{{ f.chipD }}</td>
                        <td class="py-2 pr-4 font-mono text-slate-200">{{ f.mainD }}</td>
                        <td class="py-2 pr-4 text-slate-300">{{ f.state }}</td>
                        <td class="py-2 pr-4 font-mono text-[0.78rem] text-lime-200">{{ f.w }}</td>
                        <td class="py-2">
                            <a :href="`https://explorer.selene.cash/tx/${f.genesis}?network=chipnet`" target="_blank" rel="noopener noreferrer" class="tx-btn">
                                <span class="tx-chip">tx</span>
                                <span class="tx-id">{{ f.genesis.slice(0, 14) }}…</span>
                                <span aria-hidden="true">↗</span>
                            </a>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>

        <div class="reveal mt-6 max-w-3xl">
            <p class="text-sm leading-relaxed text-slate-300 sm:text-base">
                Tiers 1–3 prove the per-tier value dispatch live — each flush moved exactly
                BATCH×D into its pool’s W at four different denominations, and tier 5 re-ran
                the full self-funding withdrawal under the float anchor with every fee
                byte-identical the rehearsal above. The public fleet table
                (<span class="font-mono text-cyan-200">fleet-scan.mjs</span>) reads every tier’s
                queue and flush count from the chain alone — the same fully-public property as the
                single pool, now across the whole ladder.
            </p>
        </div>

        <div class="reveal mt-10 grid gap-4 sm:grid-cols-2">
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">conservation — exact</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    W holds 3,100,000 sats = 30 unspent notes × D (100,000) + the 100,000 float.
                    The nullifier set holds exactly the 2 withdrawn keys. The ring holds exactly
                    the 2 flushed roots. Nothing created, nothing destroyed.
                </p>
            </div>
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">the regtest reference behind it</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    The same stack previously ran on stock BCHN 29.1.0 regtest under default relay
                    policy: 272 deposits, 17 flushes, 4 withdrawals, stale-root rejections in
                    mempool AND block — 299/300 allowed, the one refusal being the deliberate
                    attack test. SOUNDNESS-T9: 0 blockers, 0 majors, 8 minors (all fixed).
                </p>
            </div>
        </div>
    </section>

    <!-- ── 05 · the operator question ── -->
    <section id="who-runs-it" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">05 · the operator question</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                Who Runs the Pool? Nobody.
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                The design bar this pool is held to: <em class="text-lime-300">no operator key in any
                supply or liveness path, no pool that can be cut off, and nothing consumable per action
                that needs re-supplying.</em> Every action below is a permissionless covenant execution —
                no admin key, no whitelist, no signature gate exists anywhere in the deposit, flush, or
                withdrawal covenants. What other projects call “the operator” is here just
                <em>whoever happens to broadcast a transaction</em> — and every fee that role could ever
                need is pre-collected from the users themselves. Both legs are self-funding.
            </p>
        </div>

        <div class="reveal mt-10 grid gap-4 sm:grid-cols-3">
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">deposit — anyone</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    Any wallet, any time, no registration. The depositor pays <span class="font-mono text-cyan-200">D + f</span>:
                    the denomination plus a small flush share. The deposit creates a note whose secret
                    the depositor holds — that secret, not the wallet, is the claim.
                </p>
            </div>
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">flush — anyone, PAID</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    When 2^k deposits queue up, anyone may run the flush. The prepaid f’s are
                    released from the covenant: they pay the flush’s own miner fee and the surplus
                    goes to a keeper output at an address the flush-runner chooses. The flush is
                    never unfunded and always permissionless — a paid public duty, not a service.
                </p>
            </div>
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">withdraw — the note holder</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    Whoever holds the note secret withdraws — to any payout address, with no
                    cooperation from anyone. The withdrawal fee <span class="font-mono text-cyan-200">PHI</span>
                    is sized to the real chain cost: the withdrawer’s own funding transaction
                    fronts the chain and the final transaction returns the PHI release as a
                    proven change output. Net cost: the miner fees, exactly.
                </p>
            </div>
        </div>

        <div class="reveal gate-card mt-6">
            <p class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200">the lifecycle — and the one restriction</p>
            <pre class="mt-4 overflow-x-auto rounded-lg border border-white/10 bg-black/40 p-4 font-mono text-[0.72rem] leading-relaxed text-slate-300">DEPOSIT (any wallet)        QUEUE (FIFO)              FLUSH                      TREE (cumulative)
──────────────────          ─────────────             ─────                      ────────────────
pay D + f, keep      ──►    waits in queue     ──►     a chunk of 2^k fills  ──►  the note is IN the tree
the note secret            (not withdrawable          → anyone runs the         = withdrawable FOREVER
                            YET)                        flush (self-funded)      every later root still
                                                                               carries it — no expiry</pre>
            <p class="mt-4 text-sm leading-relaxed text-slate-300">
                The only thing the chunk size k controls is <em>how long a deposit waits in the queue</em>.
                In the tree, a note is withdrawable against every future root — our own gate battery
                proves it end-to-end: a flush-0 note withdrew against root 16, sixteen flushes later.
                The tree only grows; a landed deposit can never expire and never be locked out.
            </p>
        </div>

        <div class="reveal mt-6 grid gap-4 sm:grid-cols-2">
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">k = 3 — the measured fleet decision</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    The tier fleet runs 8-deposit flush chunks. The originally-designed k=2
                    (4-deposit chunks) was measured to a wall: the flush’s six-worker shape
                    cannot fit the 28 tree-compression levels k=2 requires under the per-input op
                    budget — geometrically, under any split. k=3 fits with ~11% headroom and
                    halves the wait vs the 16-chunk research deployment: a deposit becomes
                    withdrawable after 8 deposits accumulate instead of 16. The privacy is
                    identical either way — the anonymity set is the whole cumulative tree, not
                    the chunk; the chunk is only the tree-update batch size.
                </p>
            </div>
            <div class="gate-card">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">the stranding corner — and the relief valve</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">
                    The covenant enforces a full chunk (a 7-of-8 flush is rejected — our
                    premature-flush rejection gates), so on a dying tier up to 7 deposits can sit
                    in the queue. They are never locked: <em>anyone</em> — a stranded depositor
                    themselves, or any community member — can deposit the missing slots (their
                    own notes, ordinary and withdrawable) to fill the chunk and trigger the
                    flush, landing everyone’s deposits. The prepaid f’s pay the flush fee,
                    so even a self-rescue costs only the missing deposits, which return as
                    normal withdrawable notes. No admin key exists to either strand or rescue —
                    the relief valve is the same permissionless deposit anyone already has.
                </p>
            </div>
        </div>

        <div class="reveal gate-card mt-6 border-lime-400/30">
            <p class="font-mono text-[0.78rem] uppercase tracking-widest text-lime-200">the honest fee ledger — every sat accounted</p>
            <div class="mt-4 overflow-x-auto">
                <table class="w-full min-w-[640px] text-left text-sm">
                    <thead>
                        <tr class="border-b border-white/10 text-[0.72rem] uppercase tracking-widest text-slate-400">
                            <th scope="col" class="py-2 pr-4">leg</th>
                            <th scope="col" class="py-2 pr-4">who pays</th>
                            <th scope="col" class="py-2 pr-4">who runs it</th>
                            <th scope="col" class="py-2">can it be cut off?</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-white/5 text-slate-300">
                        <tr>
                            <td class="py-2 pr-4 font-mono text-cyan-200">deposit</td>
                            <td class="py-2 pr-4">the depositor (D + f)</td>
                            <td class="py-2 pr-4">the depositor — permissionless</td>
                            <td class="py-2">no</td>
                        </tr>
                        <tr>
                            <td class="py-2 pr-4 font-mono text-cyan-200">flush</td>
                            <td class="py-2 pr-4">the prepaid f’s — released by the covenant</td>
                            <td class="py-2 pr-4">anyone — the keeper, PAID the surplus from the f’s</td>
                            <td class="py-2">no — a stranded depositor can self-flush at zero fee cost</td>
                        </tr>
                        <tr>
                            <td class="py-2 pr-4 font-mono text-cyan-200">withdrawal</td>
                            <td class="py-2 pr-4">the withdrawer (PHI, sized to the real chain cost)</td>
                            <td class="py-2 pr-4">the note holder — permissionless</td>
                            <td class="py-2">no — the proof is the only credential</td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <p class="mt-4 text-sm leading-relaxed text-slate-300">
                At the production tier ladder the flat chain costs are tiny fractions of the deposit
                value: the flush share f is ~0.1% of the smallest tier’s D, and the withdrawal
                fee PHI (a flat ~210,000 sats, the measured cost of the 4-tx proof chain) is ~2%
                at the smallest tier and vanishing above it — the proof bytes do not care about the
                amount. <span class="text-slate-400">Honest disclosure: the 2026-12-10 chipnet rehearsal ran a
                placeholder PHI (35,000) under-sized against the real chain cost, with the rehearsal
                wallet covering the gap. The correction — PHI sized to the measured cost, the
                prepaid release returned as a proven change output — is implemented and
                LIVE-CONFIRMED: the 2026-12-12 rehearsal above ran it end-to-end at the
                production denomination, every fee prepaid by the users, net withdrawer cost
                exactly the miner fees.</span>
            </p>
        </div>
    </section>

    <!-- ── 06 · the honest gaps ── -->
    <section id="gaps" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">06 · the honest record</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                What Is NOT Built — Stated Plainly
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                The research reports self-label <em>"research, not a leaderboard entry."</em> The
                chipnet rehearsal changes the deployment status, not the review status. Everything
                still owed:
            </p>
        </div>

        <div class="mt-10 grid gap-4 sm:grid-cols-2">
            <div v-for="g in GAPS" :key="g.item" class="gate-card reveal">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-rose-200">{{ g.item }}</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">{{ g.detail }}</p>
            </div>
        </div>

        <p class="reveal mt-8 max-w-3xl text-sm leading-relaxed text-slate-400">
            Mainnet is a future owner decision gated on this productization scope — there is no
            ceremony to wait for, because there is no ceremony. That is the entire point.
        </p>
    </section>

    <!-- ── 06 · the tornado cash lessons ── -->
    <section id="tc-lessons" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">07 · the tornado cash lessons</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                What Not To Do — and What We Built Differently
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                Tornado Cash is both the pioneer and the case study. The record: OFAC sanctioned its
                contract addresses in August 2022; Pertsev was convicted in the Netherlands in 2024;
                Storm's US trial ended in 2025 with a conviction on the unlicensed
                money-transmitting-business count (the laundering counts hung); and through all of it
                the immutable contracts kept running while the websites and relayers were seized.
                We credit TC for proving the demand and the mechanics — and we read the prosecution
                as a design document.
            </p>
        </div>

        <div class="mt-10 grid gap-4 sm:grid-cols-2">
            <div v-for="l in TC_LESSONS" :key="l.lesson" class="gate-card reveal">
                <p class="font-mono text-[0.78rem] uppercase tracking-widest text-cyan-200">{{ l.lesson }}</p>
                <p class="mt-2 text-sm leading-relaxed text-slate-300">{{ l.tc }}</p>
                <p class="mt-3 border-t border-white/10 pt-3 text-sm leading-relaxed text-lime-100/90">
                    <span class="font-mono text-[0.7rem] uppercase tracking-widest text-lime-300">our answer · </span>{{ l.answer }}
                </p>
            </div>
        </div>

        <p class="reveal mt-8 max-w-3xl text-base leading-relaxed text-slate-200">
            The one-sentence version: <em class="text-lime-300">whoever profits from operating a privacy
            tool becomes its owner in the eyes of a prosecutor — our design leaves no such entity to exist.</em>
        </p>
    </section>

    <!-- ── 08 · questions ── -->
    <section id="faq" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">08 · questions</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                The Hard Questions
            </h2>
        </div>

        <div class="mt-10 space-y-4">
            <details class="gate-card reveal">
                <summary>Does it really need no trusted setup?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    Really, none. STARK proofs have no structured reference string — no powers-of-tau,
                    no zkey, no "toxic waste" to worry about. The prover is open (Plonky3, pinned),
                    the verifier is 118 bytes of public script, and anyone can re-run the pipeline.
                    Compare the Groth16 side of our stack, where we ran two three-slot MPC ceremonies
                    and destroyed every entropy. Both models work; only one of them needs trust in
                    the people who ran it.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>Is it actually quantum-safe?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    Against the attacks we can model: yes, as far as honest numbers go. Its only
                    assumptions are hash functions, the thing quantum computers attack slowest. The
                    honest deployed level is ~64-bit against a quantum adversary and 128-bit
                    classical — and we corrected our own record to say so: the ~85-bit figure we
                    first published was the BHT ceiling on the 256-bit digests (an upper bound),
                    not the achieved level. The generation-2 Q100 build (parallel repetition ×2,
                    domain-separated, every binding digest 320-bit) measures at ≈ 106.7-bit
                    quantum / ≈ 256-bit classical — every number from measured vectors, not
                    whitepaper claims. What "quantum-safe" never means: a guarantee about
                    undiscovered attacks. Pairing-based pools (BN254, BLS12-381) fall to Shor's
                    algorithm outright; this pool's risk model degrades gracefully, not
                    catastrophically.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>Why fixed denominations?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    The deposit tree and the proof share one hash, and the statement proves a
                    membership path — the fixed amount D rides the note. Variable amounts need the
                    M1-N batching path (S6) or a different AIR, and those are honest engineering
                    costs we have scoped, measured, and not yet built. The Groth16 pool covers
                    variable-amount needs today.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>Can I see how many deposits are queued — how many until the flush?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    Yes — the queue is fully public, by design. Every deposit is a plain,
                    ordinary transaction at the pool’s published deposit-covenant address, and
                    every flush is a large multi-input spend of both the deposit and the
                    withdrawal state UTXOs. So anyone — any wallet, any block explorer, no
                    special access — can count the deposits since the last flush by looking at
                    that address’s transaction history; the count is the queue, and
                    <span class="font-mono text-cyan-200">2^k − count</span> is how many deposits
                    remain until the next flush (8 − count at the fleet’s k=3). The address
                    page of any block explorer shows it; a wallet shows it as a
                    “queue depth” indicator; our published probe script
                    (<span class="font-mono text-cyan-200">queue-scan.mjs</span>) does exactly
                    this scan with nothing but the pool’s public lockings and a public
                    electrum server — verified against the live chipnet pool, where it counted
                    all 16 deposits from the chain alone. And the covenant itself keeps the same
                    books: the deposit covenant’s commitment binds a hash of the whole
                    queue, and every flush re-derives that queue on chain before it can pay — so
                    the public count and the covenant’s accounting can never disagree.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>Who can withdraw my deposit — and when?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    Whoever holds the note secret — which is you, unless you gave it away. The
                    depositing wallet is not needed at withdrawal: no signature from it, no
                    cooperation, no permission. The payout goes to any address the withdrawer
                    chooses at withdrawal time (a fresh address is the privacy best practice).
                    The only wait is the chunk: your deposit becomes withdrawable once 8 deposits
                    have accumulated and a flush has landed it in the tree — after that, forever.
                    Multi-note holders can withdraw several notes in ONE proof (the M1-N shapes,
                    live on chipnet), each note paying out separately.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>What happens to my deposit if no one else ever deposits?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    It waits in the queue — it is never lost and never locked. The covenant requires
                    a full chunk to flush (a 7-of-8 flush is rejected by consensus), so a dying tier
                    can leave up to 7 deposits queued. The rescue is permissionless: you (or anyone)
                    can deposit the missing slots yourself — those deposits are ordinary withdrawable
                    notes, and filling the chunk triggers a flush that lands everyone’s
                    deposits. The flush fee was prepaid at deposit time, so even the self-rescue
                    costs nothing beyond the rescue deposits themselves, which come back as normal
                    notes. There is no admin to appeal to — and none needed.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>Which pool should I use?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    Both exist on purpose. Daily use, any CashToken, variable amounts, cheapest
                    lifecycle: the BLS12-381 pool (live on mainnet with real PUSD). A long-horizon
                    threat model that includes quantum adversaries, or principled refusal of
                    trusted-setup assumptions: the PQAI STARK pool. The two share nothing
                    cryptographically — by design, they also share no failure.
                </p>
            </details>
            <details class="gate-card reveal">
                <summary>Will it ship in the Nito Cash wallet?</summary>
                <p class="mt-3 text-sm leading-relaxed text-slate-300">
                    No Nito Cash integration is planned at this time. The pool is published as
                    research with a complete on-chain reference deployment — the chipnet pool,
                    its state, and the two chipnet-bound proofs are all public — so any wallet
                    team can evaluate it on its merits. The Groth16 pool remains the wallet-
                    integration track.
                </p>
            </details>
        </div>
    </section>

    <!-- ── 08 · sources ── -->
    <section id="sources" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">08 · sources</p>
            <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Sources</h2>
        </div>
        <div class="mt-10 grid gap-4 sm:grid-cols-2">
            <a v-for="s in SOURCES" :key="s.href" :href="s.href" target="_blank" rel="noopener" class="doc-card reveal">
                <h3 class="font-mono text-sm text-lime-300">{{ s.label }}</h3>
                <p class="mt-2 break-all font-mono text-[0.78rem] text-slate-300">{{ s.href }}</p>
            </a>
        </div>
    </section>

    <!-- ── pager ── -->
    <section class="relative z-10 mx-auto w-full max-w-5xl px-6 pb-24">
        <div class="pager reveal">
            <NuxtLink to="/research/bls12-381" class="pager-link">
                <span class="pager-dir">← previous</span>
                <span class="pager-title">BLS12-381</span>
            </NuxtLink>
            <NuxtLink to="/ceremony" class="pager-link right">
                <span class="pager-dir">next topic →</span>
                <span class="pager-title">Trusted Setup · The Hush Ceremony</span>
            </NuxtLink>
        </div>
    </section>

</template>
