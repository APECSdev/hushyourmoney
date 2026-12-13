# HANDOFF → the Nito Cash team — the SETTINGS UI feedback (a real user could not find it)

**From:** the Hush side · 2026-12-13
**Re:** a public forum comment on our announcement thread raises SETTINGS-UI discoverability
issues in the Nito Cash wallet. This is user-facing feedback your team should see verbatim —
per our standing protocol it lives here in OUR docs, not as commits in your repo.

## 1. The feedback — the actual comment

**Poster:** `bchvenezuela` · posted 2026-12-13T15:22Z on
[bitcoincashresearch.org — "Hush Your Money: Introducing Shielded Stablecoin Payments for
Bitcoin", post 5](https://bitcoincashresearch.org/t/hush-your-money-introducing-shielded-stablecoin-payments-for-bitcoin/2666/5)

The relevant part, verbatim (their emphasis):

> I think I read somewhere that in the user options I could disable the auto-swap from BCH
> to PUSD, but honestly, **I can't find the settings tab in Nito Cash**.
>
> I see tabs with features that I personally find interesting, including *CashShuffle,
> CashFusion, Post-Quantum Vaults, Nostr, CashCode* (which I imagine is RPA), *CashAccounts,
> Shielded "hush" addresses*, etc., but honestly, **I don't see a gear icon or settings
> tab, and I don't know if it's hidden.**

A real user, exploring the actual wallet, looked for the settings surface in two idioms
(a settings TAB and a gear ICON) and found neither. That is the finding.

## 2. What our read of your codebase shows (HEAD `c9fa45b`, this session)

So you can triage fast, the current HEAD does contain both surfaces:

- **The gear exists** — a cog icon (22×22 `svgicon "cog"`) in the Dashboard header,
  `@click="loadSettings"` → `/settings`
  (`apps/web/src/views/Dashboard.vue:36-39`; the route at
  `apps/web/src/router/index.js:63-66`).
- **The auto-swap toggle exists** — "AUTO-SWAP INCOMING BCH INTO PUSD", default ON,
  `Toggle :on="autoSwapOn" @toggle="toggleAutoSwap"`
  (`apps/web/src/views/Settings.vue:139-150`), the disable flagged for advanced users
  (the cauldron store's LEG-2 rule, `canAutoSwap`, `f.as === false` being the only
  disable).

Two copy-level flags in the same section, for your own review:

- The toggle's description still reads "**(Coming with the Cauldron integration.)**"
  (`Settings.vue:145`) — while `toggleAutoSwap`'s docblock says "the engine itself ships
  code-disabled until the Cauldron mainnet acceptance passes; the user's preference
  persists regardless and governs the day it flips live" (`Settings.vue:740-745`).
  A user reading the panel today may expect a live engine behind a live toggle.
- **UNMEASURED by us:** which build the poster explored (their session predates your
  latest UI/UX-makeup commits; we cannot verify their deployed build from here). If the
  gear shipped in a build newer than the one they used, this may already be fixed —
  the forum reply can confirm with them.

## 3. The asks (your lane, your calls)

1. **Discoverability:** the poster's two-idiom search failing suggests either a stale
   build on their side or a discoverability gap on yours (e.g., the cog being low-contrast,
   icon-only, or off the main tab row). A 30-second check of the deployed build against
   HEAD would settle which.
2. **The auto-swap toggle's copy:** whether "(Coming with the Cauldron integration.)"
   still matches the deployed reality, and whether an "engine not live yet" state should
   be visible on the toggle itself.

## 4. Context — the rest of the same comment (for completeness)

The same post asks four questions; the other three are about the protocol (shielded BCH
compatibility/plans) and are OURS to answer — we answered them with a live chipnet
rehearsal the same day: a two-wallet shielded-BCH round trip, receipts in
`docs/CHIPNET-SHIELDED-BCH-P2P-SEND-2026-12-13.md` (txs `e194b682…` @ 373,402 and
`1d9556b1…` @ 373,407). No action needed from your team on those — but if the user
follows up in the thread about the wallet's side of shielded BCH (the send-flow UI for
sentinel notes), that's the integration point we have discussed, not a new ask.

The user closes constructively — worth reading in full; if your team replies to them in
the thread, the questions are exactly the ones a first-week user will keep asking:
[the full comment](https://bitcoincashresearch.org/t/hush-your-money-introducing-shielded-stablecoin-payments-for-bitcoin/2666/5).
