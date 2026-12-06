<script setup lang="ts">
/* Unified site footer — single component for ALL layouts.
   Makeover (2026-12-05): from the flat pipe-separated row to a structured
   footer — support-the-mission CTA band + brand block + sitemap columns +
   bottom bar. Full link parity with the previous row is preserved (every
   prior link still exists), with the remaining published routes added. */
</script>

<template>
    <footer class="relative z-10 border-t border-white/10 px-6 py-14">
        <!-- Aurora hairline — mirrors the SiteNav top gradient (2026-12-05 makeover). -->
        <div class="absolute inset-x-0 top-0 h-[2px] bg-gradient-to-r from-lime-300/70 via-cyan-300/60 to-violet-400/50" aria-hidden="true"></div>

        <div class="mx-auto w-full max-w-6xl">

            <!-- ── Support-the-mission CTA band ── -->
            <div class="mb-12 flex flex-col items-start justify-between gap-5 rounded-2xl border border-lime-300/20 bg-lime-300/[0.04] px-6 py-5 sm:flex-row sm:items-center">
                <div>
                    <p class="font-mono text-xs uppercase tracking-[0.3em] text-lime-200">support the mission</p>
                    <p class="mt-2 max-w-xl text-sm leading-relaxed text-slate-200">
                        Every contribution keeps the toolkit free and open-source —
                        the CoinJoin wallet, the zero-knowledge pool research, and the infrastructure.
                    </p>
                </div>
                <NuxtLink to="/sponsors" class="footer-cta">sponsor us 💗</NuxtLink>
            </div>

            <!-- ── Sitemap columns ── -->
            <div class="grid gap-10 sm:grid-cols-2 lg:grid-cols-[1.5fr_1fr_1fr_1fr]">

                <!-- Brand -->
                <div>
                    <NuxtLink to="/" class="group inline-flex items-center gap-3" aria-label="Hush Your Money — home">
                        <!-- The site icon (same art as the favicon) replaces the old "H" mark
                             — user directive 2026-12-05. Decorative: the link carries the label. -->
                        <img src="/icon.png" alt="" aria-hidden="true" class="h-9 w-9 rounded-xl" />
                        <span class="flex flex-col leading-none">
                            <span class="font-display text-[0.82rem] font-bold tracking-tight text-white transition group-hover:text-lime-200">Hush Your Money</span>
                            <span class="mt-1 font-mono text-[0.55rem] uppercase tracking-[0.3em] text-slate-500">spend privately · fearlessly</span>
                        </span>
                    </NuxtLink>
                    <p class="mt-5 max-w-xs text-sm leading-relaxed text-slate-400">
                        The UTXO privacy toolkit — free and open-source, built in the open.
                        Donation addresses live on the
                        <NuxtLink to="/sponsors" class="f-link">sponsors page 💗</NuxtLink>.
                    </p>
                    <div class="mt-5">
                        <CcBadge />
                    </div>
                </div>

                <!-- Explore -->
                <nav aria-label="Footer — explore">
                    <p class="footer-overline">explore</p>
                    <ul class="mt-4 space-y-2.5 text-sm">
                        <li><NuxtLink to="/" class="f-link">home</NuxtLink></li>
                        <li><NuxtLink to="/compare" class="f-link">compare privacy coins</NuxtLink></li>
                        <li><NuxtLink to="/playground" class="f-link">playground</NuxtLink></li>
                        <li><NuxtLink to="/daemons" class="f-link">daemons</NuxtLink></li>
                        <li><NuxtLink to="/readme" class="f-link">readme</NuxtLink></li>
                    </ul>
                </nav>

                <!-- Research -->
                <nav aria-label="Footer — research">
                    <p class="footer-overline">research</p>
                    <ul class="mt-4 space-y-2.5 text-sm">
                        <li><NuxtLink to="/research" class="f-link">research hub</NuxtLink></li>
                        <li><NuxtLink to="/research/shielded-pool" class="f-link">the shielded pool</NuxtLink></li>
                        <li><NuxtLink to="/research/cashfusion" class="f-link">cashfusion</NuxtLink></li>
                        <li><NuxtLink to="/research/shielded-addresses" class="f-link">shielded addresses</NuxtLink></li>
                        <li><NuxtLink to="/research/coinjoin" class="f-link">coinjoin</NuxtLink></li>
                        <li><NuxtLink to="/research/bn254" class="f-link">bn254</NuxtLink></li>
                        <li><NuxtLink to="/research/bls12-381" class="f-link">bls12-381</NuxtLink></li>
                    </ul>
                </nav>

                <!-- Project -->
                <nav aria-label="Footer — project">
                    <p class="footer-overline">project</p>
                    <ul class="mt-4 space-y-2.5 text-sm">
                        <li><NuxtLink to="/ceremony" class="f-link">trusted setup ceremony</NuxtLink></li>
                        <li><NuxtLink to="/roadmap" class="f-link">roadmap</NuxtLink></li>
                        <li><NuxtLink to="/security" class="f-link">security</NuxtLink></li>
                        <li><NuxtLink to="/legal" class="f-link">legal</NuxtLink></li>
                        <li><NuxtLink to="/campaigns" class="f-link">campaigns</NuxtLink></li>
                        <li><NuxtLink to="/help" class="f-link">need help?</NuxtLink></li>
                    </ul>
                </nav>
            </div>

            <!-- ── Bottom bar ── -->
            <div class="mt-12 flex flex-col items-center justify-between gap-4 border-t border-white/5 pt-6 font-mono text-xs text-slate-400 sm:flex-row">
                <p>© 2020-2026 <a href="https://apecs.dev" target="_blank" rel="noopener" class="f-link">APECS Dev</a></p>
                <a href="https://cloud.runonflux.io" target="_blank" rel="noopener" class="f-link">running on flux clouds</a>
            </div>

        </div>
    </footer>
</template>

<style scoped>
/* ── Column overline ── */
.footer-overline {
    font-family: "Space Mono", ui-monospace, monospace;
    font-size: 0.68rem;
    text-transform: uppercase;
    letter-spacing: 0.3em;
    color: rgba(190, 242, 100, 0.8);
}

/* ── Links ── */
.f-link {
    color: rgb(148 163 184);
    text-decoration: none;
    transition: color 0.3s;
}
.f-link:hover { color: #bef264; }

/* ── Sponsors CTA pill ── */
.footer-cta {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    border-radius: 9999px;
    padding: 0.6rem 1.15rem;
    font-family: "Space Mono", ui-monospace, monospace;
    font-size: 0.72rem;
    font-weight: 700;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #060a10;
    background: linear-gradient(135deg, #bef264, #a7f3d0);
    text-decoration: none;
    white-space: nowrap;
    transition: box-shadow 0.25s, transform 0.25s;
}
.footer-cta:hover {
    box-shadow: 0 0 26px rgba(190, 242, 100, 0.4);
    transform: translateY(-1px);
}

@media (prefers-reduced-motion: reduce) {
    .f-link, .footer-cta { transition: none; }
}
</style>
