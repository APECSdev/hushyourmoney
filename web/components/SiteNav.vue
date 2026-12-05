<!-- web/components/SiteNav.vue — site-wide navigation for the modern dark pages -->

<script setup lang="ts">
/* Shared top navigation for the fullscreen + research layouts. */

const route = useRoute()
const mobileOpen = ref(false)

/* Topic order is the research hub order (CashFusion is 02 and carries the Nostr research;
   the two curve pages sit before the ceremony, which is where the curve is chosen). */
const RESEARCH = [
    { n: '01', label: 'The Shielded Pool', to: '/research/shielded-pool' },
    { n: '02', label: 'CashFusion', to: '/research/cashfusion' },
    { n: '03', label: 'Shielded Addresses', to: '/research/shielded-addresses' },
    { n: '04', label: 'CoinJoin', to: '/research/coinjoin' },
    { n: '05', label: 'BN254', to: '/research/bn254' },
    { n: '06', label: 'BLS12-381', to: '/research/bls12-381' },
    { n: '07', label: 'Trusted Setup', to: '/ceremony' },
]

/* Sponsors ships as the terminal CTA pill (2026-12-05 makeover): the header was the
   one surface that never linked the Sponsors page. On desktop it appears from `xl`
   up — the lg row stays within its width budget; on mobile it is part of the panel. */
const LINKS = [
    { label: 'Research', to: '/research', research: true },
    { label: 'Compare', to: '/compare' },
    { label: 'Playground', to: '/playground' },
    { label: 'Daemons', to: '/daemons' },
    { label: 'Ceremony', to: '/ceremony' },
    { label: 'Roadmap', to: '/roadmap' },
    { label: 'Security', to: '/security' },
    { label: 'Sponsors', to: '/sponsors', cta: true },
]

function isActive(to: string) {
    if (to === '/research') return route.path.startsWith('/research')
    return route.path === to || route.path.startsWith(to + '/')
}

watch(() => route.fullPath, () => { mobileOpen.value = false })

/* Escape closes the mobile panel (WCAG 2.1.2 — no keyboard trap). The listener is
   only attached while the panel is open, and the toggle keeps focus, so the user
   lands back on a real control. */
function onKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && mobileOpen.value) mobileOpen.value = false
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
    <header class="sticky top-0 z-40 border-b border-white/10 bg-[#060a10]/85 backdrop-blur">
        <!-- WCAG 2.4.1 — first tab stop on every page; jumps to <main id="main-content">. -->
        <a href="#main-content" class="skip-link">Skip to main content</a>

        <!-- Aurora hairline — mirrors the Footer's top gradient (2026-12-05 makeover). -->
        <div class="h-[2px] w-full bg-gradient-to-r from-lime-300/70 via-cyan-300/60 to-violet-400/50" aria-hidden="true"></div>

        <!-- Right padding reserves room for GithubBanner, which is hidden below `sm`. -->
        <nav class="mx-auto flex h-16 w-full max-w-7xl items-center justify-between gap-4 px-4 sm:px-6 sm:pr-32 lg:px-8" aria-label="Main navigation">
            <NuxtLink to="/" class="group flex items-center gap-3" aria-label="Hush Your Money — home">
                <span class="grid h-9 w-9 place-items-center rounded-xl bg-gradient-to-br from-lime-300 to-cyan-300 font-display text-base font-extrabold text-[#060a10] shadow-[0_0_20px_rgba(190,242,100,0.25)] transition group-hover:shadow-[0_0_30px_rgba(190,242,100,0.5)]">H</span>
                <span class="hidden flex-col leading-none sm:flex">
                    <span class="font-display text-[0.82rem] font-bold tracking-tight text-white transition group-hover:text-lime-200">Hush Your Money</span>
                    <span class="mt-1 font-mono text-[0.55rem] uppercase tracking-[0.3em] text-slate-500 transition group-hover:text-slate-300">spend privately · fearlessly</span>
                </span>
            </NuxtLink>

            <div class="hidden items-center gap-0.5 lg:flex">
                <template v-for="l in LINKS" :key="l.to">
                    <div v-if="l.research" class="group relative">
                        <NuxtLink :to="l.to" class="nav-link" :class="{ 'nav-link-active': isActive(l.to) }" :aria-current="isActive(l.to) ? 'page' : undefined">
                            {{ l.label }}
                            <svg class="h-3 w-3 transition-transform group-hover:rotate-180" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <path d="m6 9 6 6 6-6" />
                            </svg>
                        </NuxtLink>
                        <div class="invisible absolute left-0 top-full w-72 pt-2 opacity-0 transition group-hover:visible group-hover:opacity-100 group-focus-within:visible group-focus-within:opacity-100">
                            <div class="overflow-hidden rounded-xl border border-white/10 bg-[#0a1018]/95 p-1.5 shadow-2xl backdrop-blur">
                                <NuxtLink v-for="t in RESEARCH" :key="t.to" :to="t.to" class="flex items-center gap-3 rounded-lg px-3 py-2 transition hover:bg-lime-300/10 hover:pl-4" :class="{ 'bg-white/5': route.path === t.to }" :aria-current="route.path === t.to ? 'page' : undefined">
                                    <span class="font-mono text-xs text-lime-300/80">{{ t.n }}</span>
                                    <span class="text-sm text-slate-200">{{ t.label }}</span>
                                </NuxtLink>
                            </div>
                        </div>
                    </div>
                    <NuxtLink v-else-if="l.cta" :to="l.to" class="nav-cta hidden xl:inline-flex" :class="{ 'nav-cta-active': isActive(l.to) }" :aria-current="isActive(l.to) ? 'page' : undefined">
                        <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" />
                        </svg>
                        {{ l.label }}
                    </NuxtLink>
                    <NuxtLink v-else :to="l.to" class="nav-link" :class="{ 'nav-link-active': isActive(l.to) }" :aria-current="isActive(l.to) ? 'page' : undefined">{{ l.label }}</NuxtLink>
                </template>
            </div>

            <button @click="mobileOpen = !mobileOpen" type="button" class="relative inline-flex items-center justify-center rounded-lg border border-white/10 bg-white/5 p-2 text-slate-200 transition hover:border-lime-300/40 hover:text-lime-200 lg:hidden" :aria-expanded="mobileOpen" aria-controls="site-nav-mobile" aria-label="Toggle navigation">
                <svg v-if="!mobileOpen" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                    <path stroke-linecap="round" d="M4 7h16M4 12h16M4 17h16" />
                </svg>
                <svg v-else class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                    <path stroke-linecap="round" d="m6 6 12 12M18 6 6 18" />
                </svg>
            </button>
        </nav>

        <div v-if="mobileOpen" id="site-nav-mobile" class="border-t border-white/10 bg-[#060a10]/95 lg:hidden">
            <div class="mx-auto w-full max-w-7xl px-4 py-4 sm:px-6">
                <div class="grid gap-1 sm:grid-cols-2">
                    <template v-for="l in LINKS" :key="l.to">
                        <NuxtLink v-if="l.cta" :to="l.to" class="mobile-cta" :class="{ 'mobile-cta-active': isActive(l.to) }" :aria-current="isActive(l.to) ? 'page' : undefined">{{ l.label }} 💗</NuxtLink>
                        <NuxtLink v-else :to="l.to" class="mobile-link" :class="{ 'mobile-link-active': isActive(l.to) }" :aria-current="isActive(l.to) ? 'page' : undefined">{{ l.label }}</NuxtLink>
                    </template>
                </div>

                <div class="mt-4 border-t border-white/10 pt-3">
                    <p class="px-3 font-mono text-xs uppercase tracking-[0.3em] text-slate-300">research topics</p>
                    <div class="mt-2 grid gap-1 sm:grid-cols-2">
                        <NuxtLink v-for="t in RESEARCH" :key="t.to" :to="t.to" class="mobile-sub" :class="{ 'mobile-link-active': route.path === t.to }" :aria-current="route.path === t.to ? 'page' : undefined">
                            <span class="font-mono text-xs text-lime-300/80">{{ t.n }}</span>
                            <span>{{ t.label }}</span>
                        </NuxtLink>
                    </div>
                </div>
            </div>
        </div>
    </header>
</template>

<style scoped>
/* ── Ghost links — mono uppercase with a lime→cyan underline that slides in ── */
.nav-link {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    border-radius: 0.6rem;
    padding: 0.5rem 0.55rem;
    font-family: "Space Mono", ui-monospace, monospace;
    font-size: 0.72rem;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: rgb(226 232 240);
    text-decoration: none;
    transition: color 0.25s;
}
.nav-link::after {
    content: "";
    position: absolute;
    left: 0.55rem;
    right: 0.55rem;
    bottom: 0.12rem;
    height: 1px;
    border-radius: 1px;
    background: linear-gradient(90deg, #bef264, #67e8f9);
    transform: scaleX(0);
    transform-origin: left center;
    transition: transform 0.3s cubic-bezier(0.22, 1, 0.36, 1);
}
.nav-link:hover { color: #bef264; }
.nav-link:hover::after { transform: scaleX(1); }
.nav-link-active { color: #bef264; }
.nav-link-active::after { transform: scaleX(1); }

/* ── Sponsors CTA — filled lime pill, the one saturated element in the bar ── */
.nav-cta {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    border-radius: 9999px;
    padding: 0.5rem 0.95rem;
    font-family: "Space Mono", ui-monospace, monospace;
    font-size: 0.72rem;
    font-weight: 700;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #060a10;
    background: linear-gradient(135deg, #bef264, #a7f3d0);
    text-decoration: none;
    transition: box-shadow 0.25s, transform 0.25s;
}
.nav-cta:hover {
    box-shadow: 0 0 26px rgba(190, 242, 100, 0.4);
    transform: translateY(-1px);
}
.nav-cta-active {
    box-shadow: 0 0 0 2px rgba(190, 242, 100, 0.45), 0 0 26px rgba(190, 242, 100, 0.35);
}

/* ── Mobile panel ── */
.mobile-link {
    display: flex;
    align-items: center;
    border-radius: 0.6rem;
    padding: 0.65rem 0.75rem;
    font-family: "Space Mono", ui-monospace, monospace;
    font-size: 0.78rem;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgb(226 232 240);
    text-decoration: none;
    transition: color 0.25s, background 0.25s;
}
.mobile-link:hover { color: #bef264; background: rgba(255, 255, 255, 0.05); }
.mobile-link-active { color: #bef264; }

.mobile-cta {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
    border-radius: 9999px;
    padding: 0.7rem 0.9rem;
    font-family: "Space Mono", ui-monospace, monospace;
    font-size: 0.78rem;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #060a10;
    background: linear-gradient(135deg, #bef264, #a7f3d0);
    text-decoration: none;
    transition: box-shadow 0.25s;
}
.mobile-cta:hover { box-shadow: 0 0 26px rgba(190, 242, 100, 0.4); }
.mobile-cta-active { box-shadow: 0 0 0 2px rgba(190, 242, 100, 0.45); }

.mobile-sub {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    border-radius: 0.6rem;
    padding: 0.55rem 0.75rem;
    font-size: 0.9rem;
    color: rgb(226 232 240);
    text-decoration: none;
    transition: color 0.25s, background 0.25s;
}
.mobile-sub:hover { color: #bef264; background: rgba(255, 255, 255, 0.05); }

@media (prefers-reduced-motion: reduce) {
    .nav-link, .nav-link::after, .nav-cta { transition: none; }
}
</style>
