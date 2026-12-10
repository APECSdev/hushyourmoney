<!-- web/pages/research/bls12-381.vue — topic 06 (the curve the pool runs on) -->

<script setup lang="ts">
/* Shared shell + styles come from layouts/research.vue (user refactor 2026-11-13). */
definePageMeta({
    layout: 'research',
})

/* OpenGraph + Twitter + canonical (shared composable; per-page poster).
   NOTE: reuses the hub poster — a dedicated bls12-381 poster is a follow-up. */
useOg({
    title: `BLS12-381 — Hush Your Money`,
    description: `BLS12-381 on Bitcoin Cash: the curve the shielded pool runs on TODAY — our own three-slot ceremony, the constraint-neutral circuit port, the role-2 verifier rebuilt, and the full matrix confirmed on chipnet and mainnet.`, 
    path: '/research/bls12-381',
    image: '/posters/research.jpg',
    type: 'article',
    imageAlt: `BLS12-381 — the 381-bit pairing-friendly curve the shielded pool runs on`,
})

/* Scroll-reveal (shared composable). */
useReveal()

/* ── Curve parameters (verified: groth16_cashscript/singleton/bls12-381/README.md
      curve comparison table, fetched 2026-11-23) ── */
const PARAMS = [
    { k: 'family', v: 'BLS (Barreto–Lynn–Scott) · pairing-friendly · embedding degree 12' },
    { k: 'base prime', v: '381-bit · 48 B serialized field element' },
    { k: 'curve x', v: '−0xd201000000010000 (negative → conjugate f at the end of the Miller loop)' },
    { k: 'G1 b', v: '4' },
    { k: 'G2 twist', v: 'M-twist b′ = 4·(1+u) → mulByB(a) = (4a₀−4a₁, 4a₀+4a₁)' },
    { k: 'ξ (sextic)', v: '1 + u → fp2MulXi(a) = (a₀−a₁, a₀+a₁)' },
    { k: 'ate loop', v: 'NAF of |x|, no Q1/Q2 ψ post-step' },
    { k: 'line mul', v: 'mul014 (multiplicative twist)' },
    { k: 'final exp', v: 'BLS / Hayashida–Scott chain' },
    { k: 'compiler', v: 'circom 2.2.3, --prime bls12381 — verified via circom --help' },
    { k: 'unchanged', v: 'Fp2 basis u² = −1, pointDouble/pointAdd, the Fp12 tower, cyclotomic squaring' },
]

/* The comparison table below is written inline in the template because every row
   carries a different emphasis (a delta, a unit, a reference) — a data array would
   flatten it. All values are [cited] from groth16_cashscript/verifiers.md except the
   proof sizes, which are [derived] from the point encodings. */

/* ── What the BLS12-381 migration cost — EXECUTED 2026-12-06 → 12-08 ── */
const COST = [
    {
        step: 'circuit source',
        verdict: 'DONE · constraint-neutral',
        detail: 'circom --prime bls12381 compiles the full production circuit at 247,128 constraints (+8 over BN254\'s 247,120 — the only logic change is FieldToBE256 widening Num2Bits 254→255 for the wider field elements). The official-grain Poseidon parameters (t=3 R_P=57, t=5 R_P=60) generated from the reference script; the R2/R3 fixes in-circuit. r1cs sha256 3d8bad9a… frozen.',
        tone: 'lime',
    },
    {
        step: 'R1CS + proving key',
        verdict: 'DONE · 2 pub, 174 priv',
        detail: 'The new R1CS measured at 2 public inputs / 174 private / 245,609 wires; the frozen wasm 369ae198…. The witness oracle caught the one field-induced bug live (the Num2Bits widening — every fixture failed until it was fixed).',
        tone: 'lime',
    },
    {
        step: 'trusted setup',
        verdict: 'DONE · our own PoT + 3 zkey slots',
        detail: 'Powers-of-Tau transcripts are curve-specific, so we ran our own at power 18 (no public BLS12-381 Groth16 ptau exists) — three PoT slots, then three phase-2 zkey slots: Nito first, Hush second, the owner PERSONALLY third and final. All six entropies piped from /dev/urandom at run time and destroyed — never files, never published. VK sha256 c30cf2f0…; the full chain verified twice green.',
        tone: 'lime',
    },
    {
        step: 'verifier program',
        verdict: 'DONE · gates green',
        detail: 'The role-2 hook rebuilt on the bls-native-sound shape: the 7,089-B program with the pool rules inside the verifier, the six-input signature-free shape (4 miller-chunk carriers), the on-chain SHA256 nullifier-SMT walk scripts. Acceptance 29/29 · sweep 64/64 · red team 68/68 — re-run against the DEPLOYED category bytes.',
        tone: 'lime',
    },
    {
        step: 'covenant',
        verdict: 'DONE · role 2',
        detail: 'There is no separate covenant anymore: the pool rules ride role 2 inside the sound verifier, and the R2/R3 enforcement (the nullifier set) runs in dedicated walk-script inputs on every action. The deposit tag binds the fuel to the funded action\'s own nullifiers.',
        tone: 'lime',
    },
    {
        step: 'pool',
        verdict: 'DONE · chipnet + mainnet',
        detail: 'Deployed twice — the chipnet dress rehearsal (56f3a4e1…, the full matrix confirmed 2026-12-07) and MAINNET (49d9b3ee…, the full matrix confirmed 2026-12-08, the unshield\'s 400-FT public payout at 3ed049e6…:2, block 980,798). ≈ $0.12 per action, value-independent, 1.16–1.19 sat/B.',
        tone: 'lime',
    },
]

/* ── Sources ── */
const SOURCES = [
    { label: 'groth16_cashscript — verifiers.md (both curves, the map)', href: 'https://github.com/mr-zwets/groth16_cashscript/blob/main/verifiers.md' },
    { label: 'singleton/bls12-381 — the curve comparison table', href: 'https://github.com/mr-zwets/groth16_cashscript/blob/main/singleton/bls12-381/README.md' },
    { label: 'bls-native-sound — the reviewed 4-input verifier', href: 'https://github.com/mr-zwets/groth16_cashscript/blob/main/chunked/bls12-381/bls-native-sound/README.md' },
    { label: 'zk-verifier-bench — the grading harness', href: 'https://github.com/mr-zwets/zk-verifier-bench' },
    { label: 'perpetualpowersoftau — why the ceremony is curve-bound', href: 'https://github.com/privacy-scaling-explorations/perpetualpowersoftau' },
    { label: 'our circuit + design records', href: 'https://github.com/APECSdev/pusd-shielded-pool' },
]
</script>

<template>

    <!-- ── Topic hero ── -->
    <section class="relative z-10 mx-auto flex min-h-[72vh] w-full max-w-7xl flex-col items-center justify-center px-6 pb-20 pt-14 text-center">

        <NuxtLink to="/research" class="crumb animate-rise" style="animation-delay: 0.04s">
            research <span class="sep">/</span> bls12-381
        </NuxtLink>

        <p class="animate-rise mt-6 font-mono text-[0.8rem] uppercase tracking-[0.5em] text-cyan-200 sm:text-xs" style="animation-delay: 0.1s">
            06 · the curve the pool runs on
        </p>

        <h1 class="animate-rise mt-5 font-display text-[clamp(2.4rem,8vw,5.6rem)] font-extrabold leading-[0.95] tracking-tight text-white" style="animation-delay: 0.16s">
            BLS12-381
        </h1>

        <p class="animate-rise mt-6 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg" style="animation-delay: 0.22s">
            The 381-bit curve behind Zcash's Sapling, Ethereum's consensus layer and nChain's
            reference verifier — and, since the Ethereum Foundation's 2026-12-06 BN254 security
            warning, <strong class="text-white">the curve our shielded pool runs on</strong>. The role-2
            Groth16 verifier is rebuilt on it, our own three-slot ceremony signed it, the full
            deposit → transfer → unshield matrix is <strong class="text-white">confirmed on chipnet and
            mainnet</strong>, and the multi-asset generation-4 pool now runs on it <strong class="text-white">with
            the miner fee inside the proof and the owner's real PUSD in the tree</strong>.
            This page records what it cost — measured, not projected.
        </p>

        <div class="animate-rise mt-9 flex flex-wrap items-center justify-center gap-3" style="animation-delay: 0.28s">
            <a href="#compare" class="btn-primary btn-pulse">The Comparison</a>
            <a href="#cost" class="btn-ghost">What the Migration Cost</a>
        </div>

        <p class="animate-rise mt-10 max-w-2xl font-mono text-[0.78rem] leading-relaxed text-slate-300" style="animation-delay: 0.34s">
            [measured] = first-party measurement · [cited] = third-party bench number ·
            [derived] = arithmetic from the curve parameters · UNMEASURED = we have not run it
        </p>
    </section>

    <!-- ── 01 What it is ── -->
    <section id="what" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="grid items-start gap-12 lg:grid-cols-[1fr,1.3fr]">
            <div class="reveal">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">01 · the object</p>
                <h2 class="mt-5 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                    What BLS12-381<br />Actually Is
                </h2>
                <p class="mt-5 text-sm leading-relaxed text-slate-200">
                    A Barreto–Lynn–Scott curve over a 381-bit prime with embedding degree 12. Every
                    field element is 48 bytes instead of 32, and the arithmetic is not a rescaling of
                    BN254 — the twist, the line-multiplication form and the final exponentiation all
                    change shape. What stays identical is the tower and the point formulas.
                </p>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    That last sentence is the whole reason a verifier for it exists on BCH at all:
                    the Fp2 basis, the doubling and addition formulas, the Fp12 tower and cyclotomic
                    squaring are <em>near-mechanical re-parameterizations</em> of the BN254 verifier,
                    so the engineering effort was porting, not invention.
                </p>
            </div>

            <div class="reveal" style="transition-delay: 0.12s">
                <div class="fact-card">
                    <div class="flex items-center justify-between gap-3">
                        <h3 class="font-mono text-sm text-cyan-300">parameters, and what changes</h3>
                        <span class="badge badge-live">verified</span>
                    </div>
                    <dl class="mt-4 space-y-2.5 font-mono text-[0.82rem] leading-relaxed">
                        <div v-for="p in PARAMS" :key="p.k" class="flex gap-3">
                            <dt class="w-24 shrink-0 uppercase tracking-widest text-slate-300">{{ p.k }}</dt>
                            <dd class="break-all text-slate-300">{{ p.v }}</dd>
                        </div>
                    </dl>
                    <p class="mt-4 font-mono text-[0.78rem] leading-relaxed text-slate-300">
                        curve comparison table: <a href="https://github.com/mr-zwets/groth16_cashscript/blob/main/singleton/bls12-381/README.md" target="_blank" rel="noopener" class="src-link">groth16_cashscript/bls12-381 ↗</a>
                        · compiler: <span class="text-slate-200">circom 2.2.3</span> on the apecsdev VM
                    </p>
                </div>
            </div>
        </div>
    </section>

    <!-- ── 02 The comparison ── -->
    <section id="compare" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">02 · the comparison</p>
            <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                Two Reviewed Verifiers, One Transaction Each
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                These are the two artifacts the public bench currently ranks as its best deployable
                sound verifiers on each curve — both independently reviewed on 2026-10-26, both fitting
                one standard BCH transaction. The comparison is therefore like-for-like, which is rare
                in this space.
            </p>
        </div>

        <div class="reveal mt-10 overflow-x-auto rounded-2xl border border-white/10 bg-white/[0.03] backdrop-blur">
            <table class="data-table min-w-[720px]">
                <thead>
                    <tr>
                        <th scope="col">quantity</th>
                        <th scope="col">BN254</th>
                        <th scope="col">BLS12-381</th>
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">verifier bytes</td>
                        <td class="text-slate-100">27,624</td>
                        <td class="text-slate-100"><strong class="text-white">34,229</strong> <span class="font-mono text-[0.78rem] text-slate-300">(+24%)</span></td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">inputs</td>
                        <td class="text-slate-100">3</td>
                        <td class="text-slate-100"><strong class="text-white">4</strong></td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">transactions</td>
                        <td class="text-slate-100">1 standard</td>
                        <td class="text-slate-100">1 standard</td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">op-cost</td>
                        <td class="text-slate-100">20.72M</td>
                        <td class="text-slate-100">24.0M</td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">redeem</td>
                        <td class="text-slate-100">65 B, identical in all 3 inputs</td>
                        <td class="text-slate-100">81 B, shared by 4 inputs</td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">reviewed</td>
                        <td class="text-slate-100">2026-10-26</td>
                        <td class="text-slate-100">2026-10-26</td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">liveness margin</td>
                        <td class="text-slate-100">5.81% standard · 6.26% consensus</td>
                        <td class="text-slate-100">6.18% standard · 6.42% consensus</td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">soundness error</td>
                        <td class="text-slate-100">see the artifact</td>
                        <td class="text-slate-100">ε ≈ 2<sup>−248</sup></td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">Groth16 proof</td>
                        <td class="text-slate-100">128 B <span class="font-mono text-[0.78rem] text-slate-300">(2×32 + 64)</span></td>
                        <td class="text-slate-100">192 B <span class="font-mono text-[0.78rem] text-slate-300">(2×48 + 96)</span></td>
                    </tr>
                    <tr>
                        <td class="whitespace-nowrap font-mono text-[0.82rem] uppercase tracking-wider text-slate-200">nChain reference</td>
                        <td class="text-slate-100">—</td>
                        <td class="text-slate-100">522,564 B <span class="font-mono text-[0.78rem] text-slate-300">(the same curve)</span></td>
                    </tr>
                </tbody>
            </table>
        </div>

        <p class="reveal mt-4 font-mono text-[0.8rem] leading-relaxed text-slate-200">
            bench entries: <a href="https://github.com/mr-zwets/groth16_cashscript/blob/main/verifiers.md" target="_blank" rel="noopener" class="src-link">verifiers.md ↗</a>
            · proof sizes are [derived] from the point encodings (G1 32/48 B, G2 64/96 B)
        </p>

        <div class="mt-10 grid gap-6 lg:grid-cols-2">
            <div class="fact-card reveal">
                <h3 class="font-mono text-sm text-lime-300">what 24% more bytes buys</h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    A larger base field. Whether that translates into a materially higher security
                    level is the question that matters and the one we cannot yet answer with a primary
                    source — see <a href="#open" class="src-link">07 · open</a>. We will not print a
                    bits-of-security figure without a citation.
                </p>
            </div>
            <div class="fact-card reveal" style="transition-delay: 0.1s">
                <h3 class="font-mono text-sm text-cyan-300">what the extra input costs</h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    One more input in the same transaction. On BCH the per-input op budget is
                    <code class="text-cyan-200">(41 + unlockingLength) × 800</code>, so a fourth role is a
                    re-split of the same work, not extra budget pressure — the margins are actually
                    <em>better</em> than BN254's (6.18% vs 5.81%).
                </p>
            </div>
        </div>
    </section>

    <!-- ── 03 What the migration cost ── -->
    <section id="cost" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-violet-200">03 · the cost — executed</p>
            <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                What the Migration Cost — Measured
            </h2>
            <p class="mt-5 max-w-3xl text-base leading-relaxed text-slate-200 sm:text-lg">
                Six steps, executed 2026-12-06 → 12-08 after the EF warning. The expensive one was the
                ceremony — and it is done.
            </p>
        </div>

        <div class="mt-10 space-y-4">
            <div v-for="(c, i) in COST" :key="c.step" class="fact-card reveal" :style="{ transitionDelay: (i * 0.06) + 's' }">
                <div class="flex flex-wrap items-center gap-3">
                    <span class="font-mono text-xs uppercase tracking-widest text-slate-300">{{ c.step }}</span>
                    <span class="ml-auto badge" :class="c.tone === 'rose' ? 'badge-error' : 'badge-done'">{{ c.verdict }}</span>
                </div>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">{{ c.detail }}</p>
            </div>
        </div>

        <div class="reveal mt-10 rounded-2xl border border-lime-300/40 bg-lime-300/10 px-5 py-4 font-mono text-xs leading-relaxed text-lime-100">
            the ceremony ran · our own power-18 PoT + a three-slot zkey chain · Nito first, Hush second, the owner personally third ·
            all six entropies destroyed · the chipnet + mainnet matrices confirmed under the ceremony VK
        </div>
    </section>

    <!-- ── 04 Why this became THE pool ── -->
    <section id="why-not" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">04 · the decision</p>
            <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                Why This Became<br />THE Pool, Not a Second Option
            </h2>
        </div>

        <div class="mt-10 grid gap-6 lg:grid-cols-3">
            <div class="fact-card reveal">
                <h3 class="font-mono text-sm text-lime-300">the EF warning closed the question</h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    On 2026-12-06 the Ethereum Foundation declared BN254 insecure against classical
                    attackers. What was a "two pools, two anonymity sets" trade-off became a single
                    decision: migrate. The security delta stopped being unquantified — the warning named
                    the whole curve, on any chain.
                </p>
            </div>
            <div class="fact-card reveal" style="transition-delay: 0.08s">
                <h3 class="font-mono text-sm text-lime-300">one ceremony, not two</h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    The old "deciding earlier costs a ceremony; deciding later costs a pool" arithmetic
                    resolved itself: the migration replaced the curve, so there is exactly one
                    production ceremony — the three-slot chain that signed this pool's zkey.
                </p>
            </div>
            <div class="fact-card reveal" style="transition-delay: 0.16s">
                <h3 class="font-mono text-sm text-lime-300">the honest caveats stand</h3>
                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    BLS12-381's own honest margins are recorded: ~126-bit per the GMT19 rating, and
                    the IETF memo's caution that an improved attack could erode it further. The EF
                    published no vector/PoC/CVE for BN254 — the migration is defense in depth, executed.
                    The six-input shape is the one structural premium (~54.6 KB, ≈ $0.12 per action).
                </p>
            </div>
        </div>
    </section>

    <!-- ── 05 Open ── -->
    <section id="open" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-cyan-200">05 · open</p>
            <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">
                Open Questions
            </h2>
        </div>

        <div class="mt-10 space-y-4">
            <details class="faq-card reveal">
                <summary>How many constraints does the circuit have on BLS12-381?</summary>
                <p>
                    <strong class="text-white">UNMEASURED.</strong> We have confirmed the compiler
                    supports it — <code class="text-cyan-200">circom 2.2.3</code> lists
                    <code class="text-cyan-200">bls12381</code> among its
                    <code class="text-cyan-200">--prime</code> values — but we have not compiled
                    <code class="text-cyan-200">pool.circom</code> against it. R1CS is field-generic, so
                    the count should land close to 183,472, and "should" is not a number we publish.
                </p>
            </details>

            <details class="faq-card reveal">
                <summary>Is BLS12-381 more secure than BN254, and by how much?</summary>
                <p>
                    The field is 1.5× wider (381 vs 254 bits) and the curve was designed for a higher
                    security target, which is why it is the default for production ZK systems. But we
                    have not obtained a primary citation for the specific bit figures, so this page
                    carries <strong class="text-white">no number</strong>. The
                    <NuxtLink to="/research/bn254#tradeoffs" class="src-link">BN254 page</NuxtLink>
                    marks the same gap.
                </p>
            </details>

            <details class="faq-card reveal">
                <summary>Could we run the same circuit on both curves and compare honestly?</summary>
                <p>
                    Yes, and that is the experiment worth running: compile once per curve, count
                    constraints, generate a proof on each, regenerate the verifier under each curve's
                    own key, and measure the pool transaction on the BCH-2026 VM. Four numbers, one
                    afternoon of compute. Until then, every claim on this page is either cited from the
                    bench or marked UNMEASURED.
                </p>
            </details>

            <details class="faq-card reveal">
                <summary>Does a BLS12-381 pool dodge the problems we found on BN254?</summary>
                <p>
                    Neither the withdrawn densless verifier nor the covenant's missing sibling pin
                    was curve-specific — and both are fixed in the deployed generation, which now runs
                    on THIS curve: the reviewed sound role-2 verifier rebuilt for BLS12-381, the pool
                    rules inside role 2, the sibling gone, and the nullifier set additionally enforced
                    on-chain by SHA256 SMT walk scripts on every action (the R2/R3 fixes in-circuit
                    plus the walks). The BLS12-381 pool is not a proposal: the three-slot ceremony
                    chain (Nito → Hush → the owner personally, all entropies destroyed) signed the
                    zkey, and the full matrix is confirmed on chipnet and mainnet — and the
                    multi-asset generation-4 pool took it further: the 216,868-constraint multi6
                    circuit, the fee carved from inside the proof, and the five-class matrix run on
                    mainnet with the owner's real PUSD, conservation exact. See
                    <NuxtLink to="/research/shielded-pool#multi-asset" class="src-link">the generation-4 record</NuxtLink>.
                </p>
            </details>
        </div>
    </section>

    <!-- ── Sources ── -->
    <section id="sources" class="relative z-10 mx-auto w-full max-w-6xl px-6 pb-28 sm:pb-36">
        <div class="reveal">
            <p class="font-mono text-[0.8rem] uppercase tracking-[0.45em] text-lime-200">06 · sources</p>
            <h2 class="mt-3 font-display text-[clamp(1.9rem,5vw,3.4rem)] font-bold leading-[1.08] text-white">Sources</h2>
        </div>
        <div class="mt-10 grid gap-4 sm:grid-cols-2">
            <a v-for="s in SOURCES" :key="s.href" :href="s.href" target="_blank" rel="noopener" class="doc-card reveal">
                <h3 class="font-mono text-sm text-lime-300">{{ s.label }}</h3>
                <p class="mt-2 break-all font-mono text-[0.78rem] text-slate-300">{{ s.href }}</p>
            </a>
        </div>
    </section>

    <!-- ── Pager ── -->
    <section class="relative z-10 mx-auto w-full max-w-5xl px-6 pb-24">
        <div class="pager reveal">
            <NuxtLink to="/research/bn254" class="pager-link">
                <span class="pager-dir">← previous</span>
                <span class="pager-title">BN254</span>
            </NuxtLink>
            <NuxtLink to="/ceremony" class="pager-link right">
                <span class="pager-dir">next topic →</span>
                <span class="pager-title">Trusted Setup · The Hush Ceremony</span>
            </NuxtLink>
        </div>
    </section>

</template>
