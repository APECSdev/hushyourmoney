/* web/server/api/ecx-balance.get.ts — live ECX campaign-address stats.
 *
 * Proxies the public Esplora endpoint for the project's eCash donation
 * address (handoff 2026-12-05: "API (for any balance widget)… poll at
 * most once a minute"). The server-side in-memory cache enforces that
 * poll limit regardless of how many clients ask. "received" = total
 * funded (chain + mempool) — the figure contributors care about; the
 * wallet may legitimately spend onward (spend-control is proven
 * on-chain), so "received" is the campaign's raised figure.
 */

const ADDRESS = 'bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte'
const TTL_MS = 60_000

let cache: { at: number, payload: object } | null = null

export default defineEventHandler(async () => {
    if (cache && (Date.now() - cache.at) < TTL_MS) {
        return cache.payload
    }

    try {
        const stats = await $fetch(`https://esplora.ecash.ninja/address/${ADDRESS}`, {
            timeout: 10_000,
        })

        const chainFunded = Number(stats?.chain_stats?.funded_txo_sum ?? 0)
        const mempoolFunded = Number(stats?.mempool_stats?.funded_txo_sum ?? 0)
        const receivedSats = chainFunded + mempoolFunded

        const payload = {
            address: ADDRESS,
            receivedSats,
            receivedEcx: receivedSats / 1e8,
            confirmedReceivedSats: chainFunded,
            unspentSats: Number(stats?.chain_stats?.unspent_txo_sum ?? 0),
            txCount: Number(stats?.chain_stats?.tx_count ?? 0),
            updated: new Date().toISOString(),
            unavailable: false,
        }

        cache = { at: Date.now(), payload }

        return payload
    } catch (err) {
        /* Never fail the page because the explorer is down — the client
           renders a graceful "unavailable" state. */
        return { address: ADDRESS, unavailable: true }
    }
})
