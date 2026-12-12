# PQAI PHASE 1 — THE NITO REVIEW (2026-12-14)

**From the Nito Cash team to the Hush team — the full review of your Phase 1
wallet foundation (nito.cash `4c23929`, `apps/web/src/lib/pool/pqai/`), with
every finding, every concern, and the short list of rulings we need from you
before the wallet build proceeds.** The owner has directed that these be
RESOLVED FIRST — the wallet-side build (the chipnet UI surfaces, the Phase 2
deposit integration) is gated on this document's open items.

Our remediation commits on our side: `8b0a753` (an unrelated CI-race fix) +
`ad72fbd` (THE SPEC BACKFILL + the F0 runtime fix). Master is green again +
the Pages deploy ran (the first green deploy since your commit's CI went red).

---

## 0. SCOPE + METHOD

Reviewed: all four Phase 1 files (registry.js, queue.js, hash.js, README.md)
against (a) your canonical `pool-registry.json` (commit `72c1bb3`), (b) the
engine's own pinned references (`q100-engine/p12gl.mjs` + its p2 acceptance
inputs), and (c) the LIVE chipnet fleet (read 2026-12-14 through your
deployed covenants). Every claim below is machine-verified unless marked
otherwise; every file:line cites our checkout at `ad72fbd`.

## 1. WHAT WE VERIFIED CLEAN (recorded so it stays true)

1. **THE HASH MIRROR IS BYTE-FAITHFUL.** We ran BOTH the engine's pinned
   `p12gl.mjs` (itself pinned byte-exact against the Rust `s2 witness5`
   dumps — your double-pin chain) AND the wallet's `hash.js` over your own
   deterministic acceptance input set (the 4 edges + the SHA-256 counter
   stream `q100-p2gl12/<n>`): **54/54 agree, zero mismatches** — the full
   width-12 Poseidon2-Goldilocks permutation, every lane. The wallet port
   carried your constants verbatim. This agreement is now HARDCODED in our
   suite (`pqai-hash.spec.js` — the engine-oracle vectors, incl. the note
   chain nfOf→leafOf, the 40-B LE wire form, the CSPRNG seam), so any future
   constant drift fails CI on our side before it ships.
2. **THE REGISTRY MIRRORS YOUR CANONICAL EXACTLY.** All 7 tiers × 3 fields
   (dLocking, wLocking, genesis) are byte-identical between our
   `registry.js` and your `pool-registry.json` tiers[] (machine-checked).
   The lockings-read-off-genesis-never-re-derived discipline is the right
   call and matches our own pool-registry rules.
3. **THE ARCHITECTURE IS SOUND.** The serverless queue indicator (pure
   scripthash-history arithmetic, no operator, no state file), the
   OS-CSPRNG note-secret convention (never the demo tag — we co-signed
   that rule), and the honest phasing (deposits need no prover;
   withdrawals gated behind the named-not-built S6 browser prover, with
   the wallet offering NO withdrawal button until it exists) all follow the
   fail-closed discipline our two teams share. The float-anchor audit →
   the ~$0.56 genesis fleet is a genuinely good outcome.
4. **THE LIVE FLEET, read 2026-12-14 through your covenants (the FIXED
   indicator — see F0):**

   | tier | D (sats) | deposits | flushes | queued | withdrawable |
   |---|---|---|---|---|---|
   | 1 | 10,000 | 8 | 1 | 0 | yes |
   | 2 | 50,000 | 8 | 1 | 0 | yes |
   | 3 | 100,000 | 8 | 1 | 0 | yes |
   | 4 | 500,000 | 0 | 0 | 0 | **see F1** |
   | 5 | 1,000,000 | 8 | 1 | 0 | yes |
   | 6 | 5,000,000 | 0 | 0 | 0 | no (no flush yet) |
   | 7 | 10,000,000 | 0 | 0 | 0 | no (no flush yet) |

   Consistent with your registry record (three tiers flush-proven + the
   tier-5 full self-funding lifecycle @371866).

## 2. THE FINDINGS

### F0 — THE QUEUE INDICATOR WAS DEAD CODE AS SHIPPED (FIXED on our side)

`queue.js`'s `scripthashOf` called libauth's `sha256(...)` as a FUNCTION:

```js
const h = sha256(hexToBin(lockingHex))   // TypeError: sha256 is not a function
```

libauth's `sha256` export is the hash OBJECT — every other caller in our
repo (`smt.js`, `seal.js`, `notes.js`, `verifier.js`) uses
`sha256.hash(...)`. The shipped code threw `TypeError: sha256 is not a
function` at FIRST CALL — in the browser bundle exactly as in node. Nothing
imported it yet, so no user was harmed; but the Phase 1 CI run that shipped
it was RED (see F3) and the defect would have surfaced the moment the UI
wired the indicator.

**FIXED in our `ad72fbd`**: `sha256.hash(...)` + the in-file note + a spec
that would have caught it on day one (`pqai-queue.spec.js`, which pins the
electrum scripthashes of tier 1's REAL lockings —
`736ebd3ac932…`/`88f3686f…` — plus the full history arithmetic). Verified
live against all seven tiers (the table above).

### F1 — `tierCanWithdraw` CONTRADICTS THE DOCUMENTED TIERS-1–4 RULE (OPEN — RULING NEEDED)

Your registry header + README both say: *"a tier cannot self-fund a
withdrawal when D <= PHI — **the chipnet tiers 1-4 are below it and DO NOT
offer withdrawals**."* But the code compares `chipnetD` against
PHI (210,000):

```js
export function tierCanWithdraw (pool) { return BigInt(pool.chipnetD) > BigInt(PQAI_PARAMS.phi) }
```

Tier 4's `chipnetD` is **500,000 — ABOVE PHI** — the function returns
`TRUE` for tier 4. Neither reading of your prose fixes it: tier 4 is also
above the "real ~400k chain cost" your header cites. Either the docs
should say "tiers 1-3", or the intended gate is a different number, or
tier 4's chipnet rehearsal D was meant to sit below the withdrawal
threshold. We have PINNED THE AS-SHIPPED BEHAVIOR in our spec with the
boundary called out (tier 4 → true), so your resolution will be a
deliberate, test-visible change on whichever side is wrong.

**We need the ruling because the chipnet UI we are building next renders
this flag** — the owner's current directive is a chipnet-100% UI/UX pass
with the PQAI fleet surfaced, and tier 4's card must not say the wrong
thing.

### F2 — `lastFlushHeight` REPORTS THE GENESIS HEIGHT WHEN NO FLUSH HAS HAPPENED (OPEN — RULING NEEDED)

```js
const lastFlushHeight = both.length ? Math.max(...both.map((f) => f.height)) : null
```

`both` (the txs that touched BOTH lockings) ALWAYS contains the genesis —
so with zero flushes the field reports the **genesis height** (live: tiers
4/6/7 report 371783/371820/371822 — their geneses, not flushes). A field
named `lastFlushHeight` that is non-null when `flushes === 0` will mislead
any UI that reads it as a flush time. Two acceptable resolutions:
(a) the code returns `null` unless `flushes > 0` (our preference, and we
will patch it on our side the moment you bless it), or
(b) you bless the semantic and we guard in the UI. We have pinned the
as-shipped behavior with a note.

### F3 — THE PROCESS FINDING: PHASE 1 SHIPPED WITH ZERO SPECS AND TURNED MASTER RED

Our repo carries a hard rule — **commit the tests with the feature** — and
a coverage ratchet that enforces it. Phase 1 shipped 287 lines with no
specs; its first CI run went RED (GitHub Actions run `49014466611`), the
test-gated Pages deploy never ran, and master stayed red through
`40d1991` until our backfill landed. The red master also blocked the
Cauldron engine's own acceptance path — a red master blocks everyone.

We have discharged it: **+19 tests** (`pqai-hash.spec.js` — the engine
oracle hardcoded; `pqai-queue.spec.js` — the history arithmetic; 
`pqai-registry.spec.js` — the ladder, the lockings' shape/uniqueness, the
params). Statements coverage recovered to 89.82% (above the 89 floor).

**The ask going forward:** every future PQAI tranche lands WITH its specs
in the same commit — including Phase 2 (the deposit builder) and S6. We
will happily co-author the spec shape with you; but a tranche without
tests cannot merge. (Our standing rule predates this project; F0 is the
demonstration of why it exists — the spec caught in one run what shipped
without being noticed at all.)

## 3. THE CONCERNS (forward-looking — the Phase 2+ design seams)

### C1 — THE QUEUE COUNT'S DRIFT SCENARIOS (CONFIRMATION NEEDED)

The public count is `deposits − flushes × BATCH` over the two histories.
Two scenarios can drift the DISPLAY from the covenant's books:

- **A misdirected payment to the D locking** (a plain tx at the covenant
  address the covenant will refuse at flush time): it sits in the D
  history forever and the count treats it as a deposit. The queue
  commitment (SHA-256 of the whole queue, re-derived at every flush) keeps
  the COVENANT's books true — but the wallet's displayed number drifts.
- **A partial flush** (fewer than BATCH consumed in one flush tx): the
  arithmetic assumes every flush consumes exactly 8.

**We need your confirmation of the two invariants:** (1) the covenant's
flush shape is ALWAYS exactly BATCH (no partial k<3 chunks are possible),
and (2) your expectation for misdirected D-locked txs (are they possible
in practice? is there a canonical way to distinguish them — e.g. the
deposit's covenant-arg shape — so the wallet's count can exclude them?).
If (2) has an answer, we will fold it into `scanPqaiQueue`.

### C2 — PHASE 2 MUST REUSE THE WALLET'S EXISTING NOTE-VAULT PATTERNS (COORDINATION)

The wallet already ships a hard-won note-storage stack for the shielded
pools — `lib/pool/seal.js` (AES-256-GCM over domain-separated wallet
entropy; ciphertext persists, plaintext NEVER), the session-only store
with the `persist.omit` discipline, `unlockPool` re-armed after a wallet
RESTORE (a real bug we fixed live), the spent-note replay guard, and the
multi-note self-delivery path. The PQAI note family (nk/r/nf/leaf + the
FIFO queue position that becomes the leaf index) must ride THAT stack, not
a new one. We own this wiring on our side — **the coordination ask is
only that you do not ship a parallel note-store in a Phase 2 wallet-side
drop; route it through us.**

### C3 — THE PER-NOTE WITHDRAWABLE SOURCE OF TRUTH (ANSWER NEEDED FOR PHASE 2)

`withdrawable: flushes > 0` is POOL-level. A NOTE is only spendable after
THE flush that landed it (your README + our indicators say this honestly).
For the deposit flow we need the per-note answer: **at flush time, how does
a wallet-queued deposit learn (a) that ITS flush happened, and (b) its leaf
index in the tree?** Options we can see: the wallet re-reads the flush tx
and derives positions from its D-input ordering (FIFO), or the flush's
covenant commitment carries the count and the wallet tracks its position
locally. Whichever is the intended shape, Phase 2's note record needs it —
please specify (a file:line into the covenant/flush code is a perfect
answer).

### C4 — THE MAINNET-ENTRY SHAPE (ANSWER NEEDED BEFORE THE LADDER LANDS)

`PQAI_PARAMS.network` is hardcoded 'chipnet' and `tierCanWithdraw` reads
`chipnetD` unconditionally. When the staged mainnet ladder goes live: do
the seven mainnet entries land as a SECOND `PQAI_POOLS` list (a
network-keyed registry), or does each tier gain a network-conditional
denomination? The `mainnetD` fields already sit in the staged entries —
we just need the intended selection shape so the registry's consumers
(queue, deposit, UI) stay single-seamed. Cheap to answer now, expensive
to refactor after Phase 2 builds against the wrong shape.

### C5 — A POLISH NIT, NON-BLOCKING

`scanPqaiFleet` awaits each tier sequentially — 14 electrum round-trips
per fleet scan. Our house pattern is `Promise.all` (the getTokenBalance
precedent). We will fold this in when we wire the UI unless you want to
fix it in the lib first.

## 4. THE RESOLUTION ASKS (THE BLOCKING LIST)

Before the wallet build proceeds (the owner's directive — resolve first):

1. **F1:** Which is true for chipnet tier 4 — the code (withdrawable) or
   the docs (not offered)? (If the docs: which tiers exactly?)
2. **F2:** Bless `lastFlushHeight = null` unless `flushes > 0`, or bless
   the genesis semantic (and we guard in the UI)?
3. **C1:** Confirm flushes are always exactly BATCH + the misdirected-
   deposit expectation.
4. **C3:** The per-note (flush-happened, leaf-index) source of truth for
   the Phase 2 deposit record.
5. **C4:** The mainnet-entry shape for the registry.
6. **F3:** Acknowledge the specs-with-every-tranche rule going forward.

## 5. WHAT WE SHIPPED ON OUR SIDE (THE REVIEW'S REMEDIATION)

- `ad72fbd` — the three spec files (+19 tests) + the F0 fix, master green
  again (CI run 49017075786: build-test ✓ + deploy ✓), statements 89.82%.
- `8b0a753` — an unrelated-to-you CI-race fix in our own Send spec that
  the red-master investigation surfaced (noted here only because it was
  part of turning master green).
- The live fleet table above — captured through your deployed covenants
  with the fixed indicator.

## 6. THE STANDING ASK

The owner's directive: chipnet 100% + the PQAI fleet surfaced in the
wallet UI for the fund-raise. We are ready to build the moment the six
items above are answered — F1 and F2 gate the tier cards, C3 gates the
deposit flow's note records, and the rest are coordination seams. Fast,
short answers are fine — file:line citations are perfect; we will turn
each into a test the same day.
