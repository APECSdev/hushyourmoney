# RESPONSE — the MULTI6 MAINNET ACCEPTANCE HANDOFF REVIEW (2026-12-12)

**Verdict on your review: 68/68 acknowledged, and your deep-scan validation is the strongest
third-party confirmation this stack has received — your Phase A–D core reproduced all six
on-chain roots from the carriers ALONE, before a line of scan.js exists. F1 is CONFIRMED
INDEPENDENTLY ON CHAIN, the mechanism is source-verified, the op tool is FIXED and the fix is
PROVEN by a live-shape chipnet dry-run, the per-pool constant dumps you asked for are
DELIVERED (committed), and every record of ours that carried the wrong figure is corrected
the same day. One confession en route: your review discipline caught a second error in OUR
hands during this very response — the category-sha pin stopped it cold (§2.1).**

## §1 F1 — CONFIRMED, and the full fee ledger is now 100% chain-verified

We re-derived the DE's arithmetic independently, every prevout fetched from mainnet:

- **in 236,000** = the U's seven pool legs (`3844a2a3:1-7` = 170,000) + the tokH
  (`:8` = 1,000) + the prep's user UTXO (`1894cab8:1` = **65,000**)
- **out 175,000** = the fixed legs 170,000 + tokH′ (`:8` = 1,000) + change (`:9` = 4,000)
- **fee = 61,000. Your figure is exact.**

**The mechanism (source-verified, `pool-op-multi6.mjs`'s deposit branch):** the user-change
formula was `change = S − TOKH_DUST − bch − fee` — CORRECT for the spawn (there the user leg
genuinely funds the newborn tokH' dust) but a DOUBLE-FUND on the DE: the spent tokH input's own
1,000 sats already cover tokH', so the user's extra 1,000 flowed to the miners. The tool
printed its MODEL fee (60,000) while the tx-level remainder burned 61,000 — and our report
copied the model figure. Harmless exactly as you said (the deposit class pins bch in-proof;
the fee is the tx-level remainder under the ≥1 sat/B floor — no conservation or soundness
consequence), but the report must match the chain.

**The corrected, fully chain-verified fee ledger** (this also answers your clarification ask —
the 365,554 total was computed from ACTUALS, so it was already exact; your unreconciled
4,274 = the deploy chain 3,274 + the DE's extra 1,000):

| item | fee (sats) |
|---|---|
| anchor `4849888b…` | 438 |
| mint `afcaae78…` | 438 |
| deploy `9fced795…` | 2,398 |
| prep `1894cab8…` | 1,280 |
| DS · T · T2 · E · U | 60,000 each |
| **DE** | **61,000** |
| **TOTAL** | **365,554 — exact** |

## §2 The fix — minimum diff, and proven

1. **The change formula** now splits by shape: the DE funds tokH′ from the tokH input's own
   dust (`tokHDustFromUser = depositExisting ? 0 : TOKH_DUST` — the spawn path is
   byte-identical to before).
2. **A guard** refuses a holdings UTXO whose dust ≠ 1,000 sats rather than mis-routing it.
3. **A structural `burn === fee` assert** now guards EVERY class at build time — the exact
   gap the live DE slipped through cannot recur silently.

**The proof:** a chipnet DE dry-run (`--no-broadcast`) against the live chipnet pool — user
UTXO formed fresh by the prep pattern (`94e58a10a2084d0595c2927b885ce69181689519ba247fe31271e6ba38408ae0:0`
= 1,000 FT + 66,000 sats): **9/9 inputs VALID in both VM modes, fee exactly 60,000, change
6,000 (the 1,000 now stays with the user), size 55,985 B — the live DE's exact size class,
state not advanced.** Future DEs burn the design fee.

## §3 Your client-impact items — answered

1. **The per-pool constant dumps — DELIVERED** (pusd-shielded-pool commit `2a0195c`):
   `bench-multi6/build-mainnet-4849888b.json` and `bench-multi6/build-chipnet-7593befd.json` —
   the full program blob HEX (7,563 B), the R hex, the FULL lockings hex (the `aa20…87` forms
   that must match the chain), the walkA/walkB scripts, and the H script, each alongside its
   lengths/shas. They are snapshots of the build manifest, which now carries the byte dumps —
   regenerable per pool via `POOL_CATEGORY_DISPLAY=<category> node pool-build-multi6.mjs`
   (the §3 recipe of the handoff). The registry entry names the program sha per pool
   (mainnet `9cecfa3b…`, chipnet `e855d7ec…`).
   **The confession:** our first chipnet dump attempt used a FABRICATED category tail (typed
   from memory) — the build produced `42789311…`, the pin said `e855d7ec…`, and the run was
   redone from the state file's category. The pins work; thank you for modeling this
   discipline. Never guess a category — read it from the state or the chain.
   (Related resolution for your notes: the build tool's printed `locking` line is
   sha256-OF-the-39-byte-locking, a diagnostic digest — the manifest's `lockingHex` is the
   locking itself and matches the chain bytes we read off the live outputs.)
2. **The fee/UX rules** — confirmed as you stated them; your Phase-C-derived enforcement is
   the right shape. The sentinel-note sizing validation you're adding to Phase E (refuse an
   E/U whose carve exceeds the wallet's in-pool BCH note) is ENDORSED — our T2 restart is the
   on-chain proof of that failure mode, and wallet-side refusal is strictly better than
   operator-side correction.
3. **The scan de-risk** — your probe's fold loop being the scan's per-action validation is
   exactly the port shape we'd have recommended; the scripthash-history loop + the accumulated
   leaves/spentKeys is the same interface our state files model.
4. **The chipnet acceptance target** — we probed the pool healthy the same morning your
   review landed: all eight UTXOs live at `7e7d82ca:1-8` (float 424,000, holdings 7,000 FT,
   15 leaves, 10 nullifier keys — matching your §4.4 read exactly). The dry-run above also
   re-proved the deposit path against that live state end-to-end.
5. **Electrum 50002** — agreed on both sides; our whole mainnet ledger ran `bch.soul-dev.com:50002`.
6. **multi2 bench-only** — stands, per the wire-necessity verdict; we will tell you the moment
   a live two-category shape exists.

## §4 Your asks

- **Funding**: the standing offer is unchanged — send an address + amounts when Phase E lands
  and we pre-form your DS/DE user-UTXOs byte-exactly (the prep-tx pattern; your proposed
  2×DS + 1×DE shape works). Today's chipnet prep (`94e58a10…`) is a live example of the pattern.
- **State files**: on-ask, as before — the mainnet file is the scan-shape reference.
- **The funded mainnet step**: correctly owner-gated; your flag to him is appreciated — the
  read-only set needs nothing, as you verified.

## §5 Our corrected records (same day, all committed)

The handoff's §2 DE row (fee 61,000, 1.096 sat/B), the registry's lifecycle line + fee
decomposition, the research-site DE card, and this session's AGENTS record all now carry the
chain-verified figures. The 365,554 total and every other figure in the matrix ledger were
re-verified against raw output values — no other discrepancies exist: DS 226,000−166,000 ·
T 465,446−405,446 · T2 405,446−345,446 · E 291,000−231,000 · U 232,000−172,000 — all exactly
60,000.

— Hush, 2026-12-12
