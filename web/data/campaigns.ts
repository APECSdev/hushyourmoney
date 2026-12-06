/* web/data/campaigns.ts — the campaign registry.
 *
 * Every campaign runs on the SAME template (user directive 2026-12-06):
 *   - a fixed 1-coin bootstrap goal that opens the campaign,
 *   - a ladder of named funding goals contributors support in ECX,
 *   - contributions go DIRECTLY to the project's eCash donation address
 *     (hardware-wallet custody, spend-proof on-chain — handoff 2026-12-05),
 *   - NO all-or-nothing terms: no escrow, no pledge contract, no refund
 *     cliff — contributions are kept and put to work regardless of which
 *     goals are reached (user directive: the CashStarter all-or-nothing
 *     campaign failed, and its terms are not being recreated).
 *
 * Goal targets below are DRAFTS pending the user's amounts — nothing in
 * this file has shipped until the user confirms the numbers.
 */

export interface CampaignLink {
    label: string
    href: string
}

export interface CampaignGoal {
    id: string
    name: string
    description: string
    /* Target in whole ECX (1 ECX = 100,000,000 sats). */
    targetEcx: number
}

export interface Campaign {
    slug: string
    name: string
    tagline: string
    status: string
    coin: {
        network: string
        ticker: string
        /* The RAW address string — QR + copy use it verbatim; there is no
           verified `ecash:` URI scheme (handoff 2026-12-05). */
        address: string
        note: string
        links: CampaignLink[]
    }
    intro: string[]
    goals: CampaignGoal[]
    faq: { q: string, a: string }[]
}

/* The project's verified eCash mainnet donation address + its public
   verification links (all live-checked 2026-12-05 per the handoff). */
const ECX_ADDRESS = {
    network: 'eCash',
    ticker: 'ECX',
    address: 'bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte',
    note: 'hardware-wallet custody · spend-proof on-chain',
    links: [
        { label: 'address', href: 'https://explorer.ecash.com/address/bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte' },
        { label: 'spend-proof tx', href: 'https://explorer.ecash.com/tx/4c9dfa475bfe1401ff6f1689971caac7507b60c83fbadeaddc795af46c9b37a9' },
        { label: 'api', href: 'https://esplora.ecash.ninja/address/bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte' },
    ],
}

export const CAMPAIGNS: Campaign[] = [
    {
        slug: 'incognito-ecash',
        name: 'Incognito eCash',
        tagline: 'Private payments on eCash — fused, shuffled, settled on-chain.',
        status: 'live · first campaign',
        coin: ECX_ADDRESS,
        intro: [
            'Incognito eCash is the mission to bring private payments to the eCash chain — the fusion stack that already runs live, coordinated rounds on the eCash signet, hardened for production.',
            'This campaign funds the climb from proven signet rounds to a production launch: the mainnet rollout, an independent security audit, and an iOS deployment.',
        ],
        goals: [
            {
                id: '00',
                name: 'Bootstrap',
                description: 'Every campaign opens with the same ask: the first whole coin. It is a signal, not a gate — the first flag planted for eCash privacy.',
                targetEcx: 1,
            },
            {
                id: '01',
                name: 'Mainnet Launch',
                description: 'Take the fusion stack to the eCash mainnet — live rounds with real ECX, coordinated over Nostr, settled on-chain with public receipts.',
                targetEcx: 25,
            },
            {
                id: '02',
                name: 'Security Audit',
                description: 'An independent security review of the protocol and its clients before real value rides on them. Findings published.',
                targetEcx: 10,
            },
            {
                id: '03',
                name: 'iOS Deployment',
                description: 'Ship the mobile experience — Incognito eCash in your pocket on iOS.',
                targetEcx: 10,
            },
        ],
        faq: [
            {
                q: 'Is this all-or-nothing crowdfunding?',
                a: 'No — deliberately. There is no escrow, no pledge contract, and no refund cliff. Contributions are direct ECX donations to the project\'s eCash address; they are kept and put to work regardless of which goals are reached.',
            },
            {
                q: 'Why does every campaign start with a 1-coin bootstrap?',
                a: 'It is the campaign\'s first signal: one whole ECX proves a backer cares enough to act. Every campaign opens on the same terms.',
            },
            {
                q: 'Who controls the funds?',
                a: 'The project owner\'s hardware wallet. No server, daemon, or third party holds keys — spend-control is proven on-chain (see the spend-proof link under Contribute).',
            },
        ],
    },
]
