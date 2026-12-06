<!-- web/pages/campaigns/[slug].vue — the campaign template page.
     Every campaign renders from the registry in ~/data/campaigns: a fixed
     1-coin bootstrap goal, a cumulative ladder of named ECX goals, live
     progress from the public Esplora address stats (60s-cached server
     proxy), and NO all-or-nothing terms (user directive 2026-12-06). -->

<script setup lang="ts">
/* Shared shell + styles come from layouts/research.vue (SiteNav, aurora,
   GitHub banner, footer, namespaced .research-page CSS — the daemons/
   playground precedent for non-research pages in the shell). */
definePageMeta({
    layout: 'research',
})

import QRCode from 'qrcode'
import { CAMPAIGNS } from '~/data/campaigns'

const route = useRoute()
const slug = route.params.slug as string
const campaign = CAMPAIGNS.find(c => c.slug === slug)

/* Unknown slug → a real 404 (soft-404 lesson from /help). */
if (!campaign) {
    throw createError({ statusCode: 404, statusMessage: 'Campaign not found', fatal: true })
}

/* OpenGraph + Twitter + canonical. Reuses the generic research poster —
   a dedicated campaign poster is a follow-up (brand typefaces are not
   installed on the build host). */
useOg({
    title: `${campaign.name} — Campaign · Hush Your Money`,
    description: `${campaign.name}: ${campaign.tagline} Fund the goals in ECX — direct, owner-held, no all-or-nothing terms.`,
    path: `/campaigns/${campaign.slug}`,
    image: '/posters/research.jpg',
    type: 'website',
    imageAlt: `${campaign.name} — an ECX funding campaign`,
})

useReveal()

/* ── The goal ladder (cumulative milestones) ────────────────────────
   The campaign address is shared, so progress is cumulative: the total
   received fills each rung in order — the bootstrap first, then each
   named goal. Milestones, never conditions (no all-or-nothing). */
const ladder: Array<{ id: string, name: string, description: string, targetEcx: number, cumTarget: number, prevTarget: number }> = []
{
    let acc = 0
    for (const g of campaign.goals) {
        ladder.push({ ...g, prevTarget: acc, cumTarget: acc + g.targetEcx })
        acc += g.targetEcx
    }
}
const totalTargetEcx = ladder.length ? ladder[ladder.length - 1].cumTarget : 0

/* ── Live ECX totals (server proxy; at most one poll per minute) ── */
const balance = ref<{ unavailable: boolean, receivedEcx?: number, updated?: string } | null>(null)
const clientReady = ref(false)

const receivedEcx = computed(() => {
    if (!balance.value || balance.value.unavailable) return null
    return balance.value.receivedEcx ?? 0
})

const fillPct = (rung: { prevTarget: number, cumTarget: number }) => {
    if (receivedEcx.value === null) return 0
    if (receivedEcx.value >= rung.cumTarget) return 100
    if (receivedEcx.value <= rung.prevTarget) return 0
    return ((receivedEcx.value - rung.prevTarget) / (rung.cumTarget - rung.prevTarget)) * 100
}
const isReached = (rung: { cumTarget: number }) => receivedEcx.value !== null && receivedEcx.value >= rung.cumTarget

/* ── QR code (client-side; encodes the RAW address string — no verified
   `ecash:` URI scheme exists, handoff 2026-12-05) ── */
const qrData = ref(null)
const copied = ref(false)

const copyAddress = async () => {
    await navigator.clipboard.writeText(campaign.coin.address)
        .then(() => {
            copied.value = true
        }).catch(err => console.error(err))

    setTimeout(() => {
        copied.value = false
    }, 2000)
}

onMounted(async () => {
    /* Balance first (fast JSON), then the QR. */
    try {
        balance.value = await $fetch('/api/ecx-balance') as any
    } catch (err) {
        balance.value = { unavailable: true }
    }
    clientReady.value = true

    qrData.value = await QRCode.toDataURL(campaign.coin.address, {
        margin: 1,
        width: 240,
        color: {
            dark: '#0b1220',
            light: '#e8f0da',
        },
    }).catch(err => console.error(err))
})
</script>

<template>
    <div>

        <!-- ── Hero ─────────────────────────────────────────────── -->
        <section class="mx-auto w-full max-w-5xl px-6 pb-16 pt-24 sm:pt-32">
            <p class="crumb"><NuxtLink to="/campaigns">campaigns</NuxtLink><span class="sep">/</span><span>{{ campaign.slug }}</span></p>

            <div class="mt-8 flex flex-wrap items-center gap-3">
                <span class="status-chip status-lime">{{ campaign.status }}</span>
                <span class="status-chip status-cyan">no all-or-nothing terms</span>
            </div>

            <h1 class="animate-rise mt-6 font-display text-[clamp(2.2rem,6vw,4.6rem)] font-extrabold leading-[1.05] tracking-tight text-white" style="animation-delay: 0.08s">
                {{ campaign.name }}
            </h1>

            <p class="mt-6 max-w-2xl font-mono text-base italic text-cyan-100 sm:text-lg">
                {{ campaign.tagline }}
            </p>

            <div class="mt-8 max-w-2xl space-y-4 text-base leading-relaxed text-slate-200">
                <p v-for="(para, pi) in campaign.intro" :key="pi">{{ para }}</p>
            </div>
        </section>

        <!-- ── 01 · The goal ladder ─────────────────────────────── -->
        <section id="goals" class="mx-auto w-full max-w-5xl px-6 pb-16">
            <h2 class="font-display text-2xl font-bold text-white"><span class="mr-3 font-mono text-sm text-lime-300/80">01</span>the goal ladder</h2>
            <p class="mt-3 max-w-2xl text-sm leading-relaxed text-slate-300">
                Contributions accumulate across the campaign — every ECX received fills the ladder
                in order, from the 1-coin bootstrap to the final goal. Milestones are targets to
                celebrate, never conditions on your contribution.
            </p>

            <!-- live total -->
            <div v-if="clientReady" class="mt-8 rounded-2xl border border-white/10 bg-white/[0.03] p-6">
                <p v-if="receivedEcx !== null" class="font-mono text-sm text-slate-300">
                    received to date:
                    <strong class="ml-2 font-display text-lg text-lime-300">{{ receivedEcx.toFixed(8) }} {{ campaign.coin.ticker }}</strong>
                    <span class="ml-3 text-slate-500">of {{ totalTargetEcx }} {{ campaign.coin.ticker }} across the ladder</span>
                </p>
                <p v-else class="font-mono text-sm text-slate-400">
                    live balance check unavailable right now — the goals below stand; refresh in a minute.
                </p>
            </div>
            <div v-else class="mt-8 rounded-2xl border border-white/10 bg-white/[0.03] p-6 font-mono text-sm text-slate-400">
                fetching live {{ campaign.coin.ticker }} totals…
            </div>

            <div class="mt-8 grid gap-6 md:grid-cols-2">
                <div v-for="rung in ladder" :key="rung.id" class="goal-card">
                    <div class="flex items-center justify-between gap-4">
                        <p class="font-mono text-xs uppercase tracking-[0.3em] text-slate-500">goal {{ rung.id }}</p>
                        <span v-if="clientReady && isReached(rung)" class="badge badge-done">reached</span>
                        <span v-else-if="rung.id === '00'" class="badge badge-live">starts here</span>
                    </div>

                    <h3 class="mt-3 font-display text-xl font-bold text-white">{{ rung.name }}</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">{{ rung.description }}</p>

                    <div class="mt-5">
                        <div class="flex items-baseline justify-between font-mono text-xs text-slate-400">
                            <span>target {{ rung.targetEcx }} {{ campaign.coin.ticker }}</span>
                            <span>cumulative {{ rung.cumTarget }} {{ campaign.coin.ticker }}</span>
                        </div>
                        <div class="mt-2 h-2 overflow-hidden rounded-full bg-white/10">
                            <div class="goal-bar" :style="{ width: fillPct(rung) + '%' }"></div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- ── 02 · Contribute ──────────────────────────────────── -->
        <section id="contribute" class="mx-auto w-full max-w-5xl px-6 pb-16">
            <h2 class="font-display text-2xl font-bold text-white"><span class="mr-3 font-mono text-sm text-lime-300/80">02</span>contribute {{ campaign.coin.ticker }}</h2>
            <p class="mt-3 max-w-2xl text-sm leading-relaxed text-slate-300">
                Send {{ campaign.coin.ticker }} on the {{ campaign.coin.network }} mainnet, wallet-to-wallet.
                No middleman, no escrow — the address is held by the project owner's hardware wallet.
            </p>

            <div class="mt-8 grid gap-8 rounded-2xl border border-white/10 bg-white/[0.03] p-6 sm:grid-cols-[auto_1fr] sm:items-center sm:p-8">
                <div class="mx-auto">
                    <img v-if="qrData" :src="qrData" :alt="`${campaign.name} contribution QR code`" class="h-44 w-44 rounded-xl border border-white/10" />
                    <div v-else class="grid h-44 w-44 place-items-center rounded-xl border border-white/10 bg-white/[0.03] font-mono text-xs text-slate-300">QR…</div>
                </div>

                <div class="text-center sm:text-left">
                    <p class="font-mono text-xs uppercase tracking-[0.3em] text-lime-200">{{ campaign.coin.network }} ({{ campaign.coin.ticker }}) donation address</p>
                    <p class="mt-3 break-all font-mono text-[0.9rem] leading-5 text-slate-100">{{ campaign.coin.address }}</p>

                    <div class="mt-4 flex flex-wrap items-center justify-center gap-3 sm:justify-start">
                        <button type="button" @click="copyAddress" class="rounded-full border border-white/15 px-4 py-2 font-mono text-[0.78rem] uppercase tracking-[0.2em] text-slate-200 transition-colors hover:border-lime-300/50 hover:text-lime-300">
                            {{ copied ? 'copied ✓' : 'copy address' }}
                        </button>
                        <a v-for="lk in campaign.coin.links" :key="lk.href" :href="lk.href" target="_blank" rel="noopener" class="font-mono text-[0.72rem] uppercase tracking-[0.14em] text-cyan-200/90 transition-colors hover:text-lime-300">
                            {{ lk.label }} ↗
                        </a>
                    </div>

                    <p class="mt-4 font-mono text-[0.65rem] uppercase tracking-[0.14em] text-slate-500">{{ campaign.coin.note }}</p>
                </div>
            </div>
        </section>

        <!-- ── 03 · How contributions work ──────────────────────── -->
        <section id="how" class="mx-auto w-full max-w-5xl px-6 pb-16">
            <h2 class="font-display text-2xl font-bold text-white"><span class="mr-3 font-mono text-sm text-lime-300/80">03</span>how contributions work</h2>

            <div class="mt-8 grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
                <div class="how-card">
                    <h3 class="font-display text-base font-bold text-white">Direct</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">Wallet-to-wallet on the {{ campaign.coin.network }} mainnet. No platform, no pledge contract, no fee taken off the top.</p>
                </div>
                <div class="how-card">
                    <h3 class="font-display text-base font-bold text-white">Kept</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">No all-or-nothing terms. Whatever the ladder reaches, your contribution is already working — goals are milestones, never conditions.</p>
                </div>
                <div class="how-card">
                    <h3 class="font-display text-base font-bold text-white">Recognized</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">Campaign contributions count toward the sponsor recognition tiers — <NuxtLink to="/sponsors" class="text-lime-300 hover:underline">Silver, Gold, Platinum</NuxtLink>.</p>
                </div>
                <div class="how-card">
                    <h3 class="font-display text-base font-bold text-white">Verifiable</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">Every contribution lands on a public chain — check the address, the spend-proof, and the API links under Contribute.</p>
                </div>
            </div>
        </section>

        <!-- ── 04 · Questions ───────────────────────────────────── -->
        <section id="faq" class="mx-auto w-full max-w-3xl px-6 pb-24">
            <h2 class="font-display text-2xl font-bold text-white"><span class="mr-3 font-mono text-sm text-lime-300/80">04</span>questions</h2>

            <div class="mt-8 space-y-4">
                <details v-for="f in campaign.faq" :key="f.q" class="faq-box">
                    <summary class="cursor-pointer font-display text-sm font-bold text-white">{{ f.q }}</summary>
                    <p class="mt-3 text-sm leading-relaxed text-slate-300">{{ f.a }}</p>
                </details>
            </div>
        </section>

    </div>
</template>

<style scoped>
.goal-card {
    border-radius: 1.25rem;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.03);
    padding: 1.5rem;
    transition: border-color 0.4s, box-shadow 0.4s, transform 0.4s cubic-bezier(0.22, 1, 0.36, 1);
}
.goal-card:hover {
    transform: translateY(-4px);
    border-color: rgba(190, 242, 100, 0.35);
    box-shadow: 0 20px 50px -24px rgba(190, 242, 100, 0.2);
}

.goal-bar {
    height: 100%;
    border-radius: 9999px;
    background: linear-gradient(90deg, #bef264, #67e8f9);
    transition: width 1.1s cubic-bezier(0.22, 1, 0.36, 1);
}

.how-card {
    border-radius: 1.25rem;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.03);
    padding: 1.4rem;
}

.faq-box {
    border-radius: 1rem;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.03);
    padding: 1.1rem 1.3rem;
}
.faq-box summary::marker { color: rgba(190, 242, 100, 0.7); }

@media (prefers-reduced-motion: reduce) {
    .goal-card, .goal-bar { transition: none; }
}
</style>
