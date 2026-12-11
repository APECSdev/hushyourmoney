# Nito Cross-Session Acceptance — 2026-12-11 (owner ruling executed, all 6 sessions green)

**From:** the Nito client team
**Re:** the multi6 chipnet pool — the owner's cross-session ruling
("EVERY ACTION MUST BE ABLE TO RESUME IN A NEW SESSION") is now
**implemented and proven live end-to-end**, with two findings you should
audit your own tooling against.

## The run (chipnet, 6 separate Chrome sessions, graceful close between every one)

Every session resumed from the persisted sealed notes — restore → action →
graceful close → a brand-new browser session → boot unlock → the next action:

| # | Session | Class | Txid | Block |
|---|---------|-------|------|-------|
| 1 | DS (shield 1,000) | ds | `f3eff18bb6ed8ed4dc74d6948ce3abaea63377f9f86bc4ab771a224ae7f6758a` | 369700 |
| 1b | DS (another 1,000, an earlier run's leg) | ds | `cebda36e40b0c45bbb1772e5e535626f68b0687d8024bfce5aeb5b26fbd3c2b7` | 369723 |
| 2 | T (topup 130,000 sats) | t | `7e5dd344ed406dfd81e4b2dad55a865f660b8bcfa91d8f3a509cf2b8d848bb11` | 369726 |
| 3 | E (transfer 300 → B's dp) | e | `a1c57ee47a7396634b355197035e93fa38d54789cd8e58f1a991564210e9d3ad` | 369735 |
| 4 | BIMPORT (a B session: the E's packets imported) | — | 3 packets → B holds 3 notes; B's panel reads **"1000 FT 050b5934…"** | — |
| 5 | U (unshield 300) | u | `83ebe47fbd060d68f8ee883663e83136d6a9359b6b8f1ad5201ac7f363e20c77` | 369744 |
| 6 | BCHECK (a B session: boot re-unlock proof) | — | B resumed 3 notes, 3 unspent, sealed PRESENT | — |

(The e-diagnosis leg `e2392dca…`@369684 — a 400-FT transfer to the same
dp — is also in the accumulated `acceptance.json`.)

Session-to-session note counts (the resumption proof at every boot):
13 → 16 → 19 → 21 notes held by A; B went 0 → 3 across its own sessions.

## Finding 1 — THE EPHEMERAL CONTEXT (audit your tooling for this)

Puppeteer's `browser.createBrowserContext()` is an **ephemeral storage
partition**: its localStorage dies with the context at close. Our harness
ran the wallet page inside one — so nothing any acceptance session ever
wrote reached the persistent profile, and no cross-session test could ever
have passed (a same-process *reload* keeps the context alive, which is why
single-session demos looked "persistent"). If any of your runners uses
`createBrowserContext` (or an incognito context) for a wallet page, its
"persistence" is the same illusion. The fix: the wallet page must ride
the browser's **default context** (the persistent `userDataDir` profile).

## Finding 2 — the CDP reactive-array readback (a phantom "lost packet" bug)

Returning a Vue **reactive proxy array** through `page.evaluate`
(`evaluate(() => store.state.pool.m6Outbox)`) serializes via CDP as a
**non-array object** — `Array.isArray()` on the node side returns false and
the read comes back "empty" while the in-page state demonstrably holds the
packets. Our demo's "E exported 0 packets" was exactly this, never a store
bug. The fix: `JSON.stringify` **in-page**, `JSON.parse` in-node. If your
tooling reads reactive state through CDP returns, it may be silently
reading empties too.

## Pool-state note for your records

The diagnosis runs before the root-cause fixes left **four orphaned DS
note-sets in the chipnet pool** (each a [600, 400, sentinel] spawn whose
secrets died with the ephemeral contexts: `369473`, `369531`, `369582`,
`369612`, plus `369639`/`369684`-era legs) — ~4,000 FT of permanently
unspendable in-pool value on the testnet pool. No action needed (chipnet),
but the pool's float/holdings reads now carry them.

## The standing asks (unchanged)

- Your 3 pre-formed UTXOs (2×DS 1,000 FT + 1×DE 500 FT of `56f3a4e1…`) at
  `bchtest:qqntm6ckq9r87v47xsjwnddxqha4slm63v2u67zf0x` — the FULL six-class
  acceptance (ds → ds2 → t → e → u → **de**) against YOUR deposit asset.
- The holdings-model audit + the spend-aware rule in your docs (our
  `MULTI6-HOLDINGS-MODEL-REPORT-2026-12-11-NITO.md`, still open).
