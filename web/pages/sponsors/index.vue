<!-- web/pages/sponsors/index.vue -->

<script setup lang="ts">
/* NOTE: layout 'fullscreen' initializes the Profile/System stores (see layouts/fullscreen.vue). */
definePageMeta({
    layout: 'fullscreen',
})

useHead({
    link: [
        { rel: 'canonical', href: 'https://hushyourmoney.com/sponsors' },
    ],
    title: `Sponsors — Hush Your Money`,
    meta: [
        { name: 'description', content: `Support Hush Your Money. Donation addresses for Bitcoin, Bitcoin Cash, eCash and Nexa — with Monero, Zcash (shielded) and Dash slots reserved.` }
    ],
})

/* Import modules. */
import QRCode from 'qrcode'

/* Initialize stores. */
import { useSystemStore } from '@/stores/system'
const System = useSystemStore()

/* Scroll-reveal (shared composable). */
useReveal()

// onBeforeUnmount(() => {
//     console.log('Before Unmount!')
//     // Now it's safe to perform setup operations.
// })

/* ── Donation addresses ────────────────────────────────────────────
   NOTE: single donation address per network. Monero / Zcash / Dash
   slots are RESERVED for now. */
const donations = [
    {
        network: 'Bitcoin',
        ticker: 'BTC',
        accent: 'amber',
        address: 'bitcoin:3Gwb2zrg64REcnDFdGHeAUMuibfpk932Kr',
    },
    {
        network: 'Bitcoin Cash',
        ticker: 'BCH',
        accent: 'lime',
        address: 'bitcoincash:qzdyw35wslfrk6qjrcva2ujzkwv5a6ufl5uhg5xjkg',
    },
    {
        network: 'eCash',
        ticker: 'ECX',
        accent: 'violet',
        /* eCash mainnet P2WPKH (BIP-173 bech32). The QR and the copy button use
           the RAW address string — there is no verified `ecash:` URI scheme, so
           the bare bech32 form is the canonical payload (handoff 2026-12-05).
           Keep it exactly as printed: lowercase is the canonical bech32 form. */
        address: 'bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte',
        /* Hardware-wallet custody, spend-control proven on-chain (handoff). */
        note: 'hardware-wallet custody · spend-proof on-chain',
        /* Public verification links (all live-checked 2026-12-05 per the handoff). */
        links: [
            { label: 'address', href: 'https://explorer.ecash.com/address/bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte' },
            { label: 'spend-proof tx', href: 'https://explorer.ecash.com/tx/4c9dfa475bfe1401ff6f1689971caac7507b60c83fbadeaddc795af46c9b37a9' },
            { label: 'api', href: 'https://esplora.ecash.ninja/address/bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte' },
        ],
    },
    {
        network: 'Nexa',
        ticker: 'NEXA',
        accent: 'cyan',
        address: 'nexa:nqtsq5g5fxezfwrhc323dm9npzy77lay7p26x903hkk4u8zu',
    },
]

/* Reserved networks — addresses to be added. */
const reserved = [
    { network: 'Monero', ticker: 'XMR', note: 'privacy by default' },
    { network: 'Zcash', ticker: 'ZEC', note: 'shielded pool' },
    { network: 'Dash', ticker: 'DASH', note: 'shielded' },
]

/* ── Sponsor recognition tiers (per docs/FUNDME.md) ─────────────────
   Recognition ONLY — no tokens, no returns. Contribution thresholds are
   deliberately NOT listed here: they are defined per campaign, never on
   this page (user directive 2026-12-05). */
const tiers = [
    {
        name: 'Silver',
        badge: 'S',
        medal: 'border-slate-300/40 bg-gradient-to-br from-slate-300/20 to-slate-100/5 text-slate-200',
        benefit: 'Your name listed on the Sponsors page.',
    },
    {
        name: 'Gold',
        badge: 'G',
        medal: 'border-amber-300/50 bg-gradient-to-br from-amber-300/25 to-amber-100/5 text-amber-200',
        benefit: 'Your name and link on the Sponsors page.',
    },
    {
        name: 'Platinum',
        badge: 'P',
        medal: 'border-cyan-200/50 bg-gradient-to-br from-cyan-200/25 to-white/5 text-cyan-100',
        benefit: 'Name, link, and featured placement at the top of the Sponsors page.',
    },
]

/* QR codes (data urls, generated client-side). */
const qrCodes = ref(null)
const copiedIdx = ref(null)

const init = async () => {
    /* Build QR codes for each live address. */
    const codes = {}

    for (const donation of donations) {
        codes[donation.ticker] = await QRCode.toDataURL(donation.address, {
            margin: 1,
            width: 240,
            color: {
                dark: '#0b1220',
                light: '#e8f0da',
            },
        }).catch(err => console.error(err))
    }

    qrCodes.value = codes
}

const copy = async (_idx) => {
    const donation = donations[_idx]

    /* Copy donation address. */
    await navigator.clipboard.writeText(donation.address)
        .then(() => {
            copiedIdx.value = _idx
        }).catch(err => console.error(err))

    /* Reset "copied" notice. */
    setTimeout(() => {
        copiedIdx.value = null
    }, 2000)
}

onMounted(() => {
    init()
})
</script>

<template>
    <main id="main-content" tabindex="-1" class="relative min-h-screen w-full overflow-x-clip bg-[#060a10] font-sans text-slate-200 antialiased selection:bg-lime-300 selection:text-slate-900">

        <AuroraBackdrop />

        <!-- GitHub source banner (top-right) -->
        <GithubBanner />

        <div class="relative z-10 mx-auto w-full max-w-4xl px-6 pb-24 pt-24 sm:pt-32">

            <!-- ── Header ── -->
            <section class="reveal text-center">
                <p class="font-mono text-[0.8rem] uppercase tracking-[0.5em] text-lime-200">utxo privacy toolkit · support the mission</p>
                <h1 class="mt-6 font-display text-[clamp(2.4rem,7vw,5.5rem)] font-extrabold leading-[1.05] tracking-tight text-white">
                    Sponsors <span>💗</span>
                </h1>
                <p class="mt-6 font-mono text-lg italic text-cyan-100 sm:text-xl">
                    Backing the cost of a "fair" FIGHT!
                </p>
                <p class="mx-auto mt-6 max-w-2xl text-base leading-relaxed text-slate-100 sm:text-lg">
                    Your support is <strong class="font-semibold text-white">SOOOO greatly appreciated!</strong>
                    Donations fund the development of the UTXO privacy toolkit — the CoinJoin
                    wallet, the zero-knowledge shielded-pool research, and decentralized
                    infrastructure. Every contribution helps keep this free and open-source.
                </p>
            </section>

            <!-- ── Live donation addresses ── -->
            <section class="reveal mt-16">
                <h2 class="font-display text-2xl font-bold text-white">
                    Donation addresses
                </h2>

                <div class="mt-8 grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
                    <div v-for="(d, i) in donations" :key="d.ticker" class="g-card flex flex-col items-center gap-4 !p-6 text-center">
                        <img v-if="qrCodes && qrCodes[d.ticker]" :src="qrCodes[d.ticker]" :alt="`${d.network} donation QR code`" class="h-32 w-32 rounded-xl border border-white/10" />
                        <div v-else class="grid h-32 w-32 place-items-center rounded-xl border border-white/10 bg-white/[0.03] font-mono text-xs text-slate-300">
                            QR...
                        </div>

                        <div>
                            <h3 class="font-display text-lg font-bold text-white">{{ d.network }}</h3>
                            <p class="font-mono text-xs uppercase tracking-[0.3em] text-lime-200">{{ d.ticker }}</p>
                        </div>

                        <p class="break-all font-mono text-[0.8rem] leading-4 text-slate-200">
                            {{ d.address }}
                        </p>

                        <!-- Per-chain verification links (ECX today) — handoff 2026-12-05. -->
                        <div v-if="d.links" class="flex flex-wrap items-center justify-center gap-x-3 gap-y-1">
                            <a v-for="lk in d.links" :key="lk.href" :href="lk.href" target="_blank" rel="noopener" class="font-mono text-[0.68rem] uppercase tracking-[0.14em] text-cyan-200/90 transition-colors hover:text-lime-300">
                                {{ lk.label }} ↗
                            </a>
                        </div>

                        <p v-if="d.note" class="font-mono text-[0.62rem] uppercase tracking-[0.14em] text-slate-500">
                            {{ d.note }}
                        </p>

                        <button type="button" @click="copy(i)" class="mt-auto w-full rounded-full border border-white/15 px-4 py-2 font-mono text-[0.8rem] uppercase tracking-[0.2em] text-slate-300 transition-colors hover:border-lime-300/50 hover:text-lime-300">
                            {{ copiedIdx === i ? 'copied ✓' : 'copy address' }}
                        </button>
                    </div>
                </div>
            </section>

            <!-- ── Campaigns cross-link ── -->
            <section class="reveal mt-16">
                <div class="flex flex-col items-start justify-between gap-5 rounded-2xl border border-lime-300/20 bg-lime-300/[0.03] p-6 sm:flex-row sm:items-center">
                    <div>
                        <h2 class="font-display text-xl font-bold text-white">Back a specific mission</h2>
                        <p class="mt-2 text-sm leading-relaxed text-slate-300">
                            Active campaigns set concrete goals you can fund in ECX — with a 1-coin
                            bootstrap and no all-or-nothing terms.
                        </p>
                    </div>
                    <NuxtLink to="/campaigns" class="mt-4 inline-block shrink-0 rounded-full border border-lime-300/40 px-5 py-2.5 font-mono text-[0.8rem] uppercase tracking-[0.2em] text-lime-300 transition-colors hover:bg-lime-300/10 sm:mt-0">see the campaigns</NuxtLink>
                </div>
            </section>

            <!-- ── Sponsor recognition tiers ── -->
            <section class="reveal mt-16">
                <h2 class="font-display text-2xl font-bold text-white">
                    Sponsor recognition
                </h2>

                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    Recognition only — no tokens, no returns. Contribution thresholds are
                    defined within each funding campaign, never on this page.
                </p>

                <div class="mt-8 grid gap-6 sm:grid-cols-3">
                    <div v-for="(t, ti) in tiers" :key="t.name" class="g-card flex flex-col items-center gap-4 !p-6 text-center">
                        <div class="grid h-16 w-16 place-items-center rounded-full border font-display text-2xl font-extrabold" :class="t.medal">
                            {{ t.badge }}
                        </div>

                        <div>
                            <p class="font-mono text-[0.65rem] uppercase tracking-[0.3em] text-slate-500">tier 0{{ ti + 1 }}</p>
                            <h3 class="mt-1 font-display text-lg font-bold text-white">{{ t.name }}</h3>
                        </div>

                        <p class="text-sm leading-relaxed text-slate-300">{{ t.benefit }}</p>
                    </div>
                </div>
            </section>

            <!-- ── Reserved slots ── -->
            <section class="reveal mt-16">
                <h2 class="font-display text-2xl font-bold text-white">
                    Reserved networks
                </h2>

                <p class="mt-3 text-sm leading-relaxed text-slate-200">
                    Slots reserved for shielded-network donations — addresses coming soon.
                </p>

                <div class="mt-8 grid gap-6 sm:grid-cols-3">
                    <div v-for="r in reserved" :key="r.ticker" class="g-card flex flex-col items-center gap-3 !p-6 text-center opacity-60">
                        <div class="grid h-16 w-16 place-items-center rounded-2xl border border-dashed border-white/15 bg-white/[0.02] font-display text-lg font-bold text-slate-200">
                            {{ r.ticker }}
                        </div>

                        <h3 class="font-display text-lg font-bold text-white">{{ r.network }}</h3>
                        <p class="font-mono text-[0.8rem] uppercase tracking-[0.25em] text-slate-300">{{ r.note }}</p>
                        <p class="mt-auto font-mono text-[0.8rem] uppercase tracking-[0.2em] text-slate-300">
                            reserved slot
                        </p>
                    </div>
                </div>
            </section>

            <!-- ── Please note ── -->
            <section class="reveal mt-16">
                <div class="rounded-2xl border border-white/10 bg-white/[0.03] p-6">
                    <h3 class="font-mono text-xs font-bold uppercase tracking-[0.25em] text-rose-400">
                        Please note
                    </h3>
                    <p class="mt-3 text-sm leading-relaxed text-slate-300">
                        Send donations from a wallet you control.
                        <strong class="font-semibold text-white">Do NOT send from an exchange</strong> —
                        we cannot reconcile exchange deliveries, and funds sent to a wrong
                        network cannot be recovered.
                    </p>
                </div>
            </section>

        </div>

        <!-- ── Footer (link parity with homepage) ── -->
        <Footer />

    </main>
</template>

<style scoped>
/* ── Cards ───────────────────────────────────────────────────────── */
.g-card {
    border-radius: 1.4rem;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.03);
    padding: 1.75rem;
    backdrop-filter: blur(6px);
    transition: transform 0.4s cubic-bezier(0.22, 1, 0.36, 1), border-color 0.4s, box-shadow 0.4s;
}
.g-card:hover {
    transform: translateY(-6px);
    border-color: rgba(190, 242, 100, 0.35);
    box-shadow: 0 24px 60px -24px rgba(190, 242, 100, 0.22);
}

/* ── Scroll reveal ───────────────────────────────────────────────── */
.reveal {
    opacity: 0;
    transform: translateY(26px);
    transition: opacity 0.85s cubic-bezier(0.22, 1, 0.36, 1), transform 0.85s cubic-bezier(0.22, 1, 0.36, 1);
}
.reveal.is-visible { opacity: 1; transform: none; }

@media (prefers-reduced-motion: reduce) {
    .reveal { opacity: 1 !important; transform: none !important; transition: none !important; }
}
</style>
