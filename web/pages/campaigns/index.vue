<!-- web/pages/campaigns/index.vue — the campaigns hub.
     Every campaign follows the same template: a fixed 1-coin bootstrap,
     a ladder of named ECX goals, direct owner-held contributions, and
     NO all-or-nothing terms (user directive 2026-12-06). -->

<script setup lang="ts">
/* Shared shell + styles come from layouts/research.vue. */
definePageMeta({
    layout: 'research',
})

import { CAMPAIGNS } from '~/data/campaigns'

/* Total ECX target per campaign (the ladder's cumulative top). */
const totalTarget = (c: typeof CAMPAIGNS[number]) => c.goals.reduce((sum, g) => sum + g.targetEcx, 0)

useOg({
    title: 'Campaigns — Hush Your Money',
    description: 'Fund specific missions in ECX — the 1-coin bootstrap, a goal ladder, direct owner-held contributions, and no all-or-nothing terms. Ever.',
    path: '/campaigns',
    image: '/posters/research.jpg',
    type: 'website',
    imageAlt: 'Campaigns — ECX funding missions',
})

useReveal()
</script>

<template>
    <div>

        <!-- ── Hero ─────────────────────────────────────────────── -->
        <section class="mx-auto w-full max-w-5xl px-6 pb-16 pt-24 sm:pt-32">
            <p class="crumb"><NuxtLink to="/">home</NuxtLink><span class="sep">/</span><span>campaigns</span></p>

            <div class="mt-8 flex flex-wrap items-center gap-3">
                <span class="status-chip status-lime">funding missions</span>
                <span class="status-chip status-cyan">no all-or-nothing terms</span>
            </div>

            <h1 class="animate-rise mt-6 font-display text-[clamp(2.2rem,6vw,4.6rem)] font-extrabold leading-[1.05] tracking-tight text-white" style="animation-delay: 0.08s">
                Campaigns
            </h1>

            <p class="mt-6 max-w-2xl text-base leading-relaxed text-slate-200">
                Back a specific mission instead of the project in general. Every campaign sets
                concrete goals you can support in <strong class="font-semibold text-lime-300">ECX</strong>,
                starts with the same <strong class="font-semibold text-white">1-coin bootstrap</strong>,
                and runs without escrow or refund cliffs — contributions go directly to the project's
                eCash address and keep working whatever the ladder reaches.
            </p>
        </section>

        <!-- ── Active campaigns ─────────────────────────────────── -->
        <section id="active" class="mx-auto w-full max-w-5xl px-6 pb-16">
            <h2 class="font-display text-2xl font-bold text-white"><span class="mr-3 font-mono text-sm text-lime-300/80">01</span>active campaigns</h2>

            <div class="mt-8 grid gap-6 md:grid-cols-2">
                <NuxtLink v-for="c in CAMPAIGNS" :key="c.slug" :to="`/campaigns/${c.slug}`" class="topic-card topic-lime">
                    <div class="flex items-start justify-between gap-4">
                        <p class="topic-num">⚡</p>
                        <span class="badge badge-live">{{ c.status }}</span>
                    </div>
                    <h3 class="mt-4 font-display text-xl font-bold text-white">{{ c.name }}</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">{{ c.tagline }}</p>
                    <p class="mt-4 font-mono text-xs uppercase tracking-[0.2em] text-slate-400">
                        {{ c.goals.length }} goals · {{ totalTarget(c) }} {{ c.coin.ticker }} ladder · starts at 1 coin
                    </p>
                    <p class="topic-go mt-4 font-mono text-xs uppercase tracking-[0.25em]">view the campaign →</p>
                </NuxtLink>
            </div>
        </section>

        <!-- ── How every campaign works ─────────────────────────── -->
        <section id="how" class="mx-auto w-full max-w-5xl px-6 pb-16">
            <h2 class="font-display text-2xl font-bold text-white"><span class="mr-3 font-mono text-sm text-lime-300/80">02</span>how every campaign works</h2>

            <div class="mt-8 grid gap-6 sm:grid-cols-3">
                <div class="stat-card">
                    <p class="font-display text-3xl font-extrabold text-lime-300">1</p>
                    <h3 class="mt-2 font-display text-base font-bold text-white">coin to bootstrap</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">Every campaign opens with the same ask: the first whole ECX. A signal, not a gate.</p>
                </div>
                <div class="stat-card">
                    <p class="font-display text-3xl font-extrabold text-cyan-300">☰</p>
                    <h3 class="mt-2 font-display text-base font-bold text-white">a goal ladder</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">Named milestones, funded cumulatively. Milestones are targets to celebrate — never conditions on your contribution.</p>
                </div>
                <div class="stat-card">
                    <p class="font-display text-3xl font-extrabold text-violet-300">🔑</p>
                    <h3 class="mt-2 font-display text-base font-bold text-white">owner-held, on-chain</h3>
                    <p class="mt-2 text-sm leading-relaxed text-slate-300">Contributions land directly on the eCash mainnet at a hardware-wallet-held address — spend-control proven on-chain.</p>
                </div>
            </div>

            <p class="mt-8 max-w-2xl text-sm leading-relaxed text-slate-400">
                Prefer to support the project in general — or in BTC, BCH or NEXA? The
                <NuxtLink to="/sponsors" class="text-lime-300 hover:underline">sponsors page</NuxtLink>
                lists every direct donation address, and every contribution counts toward the
                recognition tiers.
            </p>
        </section>

    </div>
</template>
