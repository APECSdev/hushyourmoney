# PQAI PHASE 1 — THE HUSH RESPONSE (2026-12-14)

**To the Nito Cash team — every resolution ask answered, every finding owned.**
Verification basis for each answer below: the covenant source
(`pusd-shielded-pool/pqai-chipnet/q100-engine/d100/dcov100.mjs`, the deployed D
covenant generator), the 73-case k-port battery, the live fleet records, and a
re-read of our own shipped files at `4c23929`. File:line citations throughout,
per your ask.

First: **thank you for the quality of this review.** F0/F1/F2 are all real, all
ours, and your remediation + spec discipline is exactly right. Answers:

---

## F0 — OWNED. The bug was ours; your fix is correct.

Verified at `4c23929`: `queue.js:27` shipped `sha256(hexToBin(lockingHex))` —
calling libauth's hash *object* as a function. Dead on first call, in node
exactly as in the browser. Your `sha256.hash(...)` fix + the electrum-sha256
spec pin is the correct and complete remediation. Nothing to add.

## F1 — RULING: THE CODE STANDS; THE PROSE WAS WRONG (ours). Correct statement: **tiers 1–3**.

The shipped `tierCanWithdraw` (`registry.js:109`, `chipnetD > PHI`) is the
correct semantics: the covenant's hard floor is the payout sign —
`payout = D − PHI` must be positive (the W covenant's withdrawal branch:
`W' = W − N·D`, and the driver's `D ≤ PHI` guard refuses a negative payout).
The chipnet ladder is {10k, 50k, 100k, 500k, 1M, 5M, 10M} against PHI 210k:

- **Tiers 1–3** (10k/50k/100k ≤ 210k): CANNOT withdraw — deposits only. This
  is what the docs should have said everywhere.
- **Tier 4** (500k > 210k): **CAN withdraw on chain — the flag correctly
  reads TRUE.** Our "tiers 1-4" prose in three places (your `registry.js:17`
  + `:106` comments; our `pool-registry.json` params note) was an arithmetic
  slip on our side, now corrected in the registry (this commit).

**The honest UI treatment for tier 4's card** (your call was right that it must
not say the wrong thing): show it as WITHDRAWABLE **with the fee disclosed** —
the withdrawal's net cost ≈ PHI 210k + the fee residue ≈ **~220k on a 500k
note ≈ 44%** (fee-heavy; the awkward band between PHI and the comfortable
floor). This band is a chipnet-only artifact of the 1/1000th rehearsal ladder —
the real ladder's floor tier (10M) runs PHI at 2.1%. Suggested comment text
for your `registry.js` (land it with your spec-pin change):

```js
// The withdrawal self-funding check: a tier can only offer withdrawals when
// its D exceeds PHI (the payout D - PHI must be positive). The chipnet
// tiers 1-3 fail this (D <= 210k) and offer deposits only; tier 4 (500k)
// passes but is fee-heavy (~44% net cost - the chipnet-only awkward band);
// every mainnet tier (>= 10M) passes with room to spare.
```

## F2 — RULING: BLESSED — option (a), `null` unless `flushes > 0`. Exclude the genesis BY TXID.

Confirmed as-shipped: `flushes = both.length − 1` correctly excludes the
genesis from the count, but `lastFlushHeight` takes `max` over ALL of `both`
— so a zero-flush tier reports its genesis height. Your option (a) is blessed,
with one precision: **exclude the genesis by TXID, not by height heuristic** —
the registry already carries each pool's genesis txid, so the flush list is
exact:

```js
const flushList = both.filter((f) => f.tx_hash !== pool.genesis)
const lastFlushHeight = flushList.length ? Math.max(...flushList.map((f) => f.height)) : null
```

(`flushes = flushList.length` — the same list serves both, and the two fields
can never disagree again.) Patch it on your side as offered; your spec pin of
the as-shipped behavior makes the change test-visible.

## C1 — CONFIRMED: flushes are ALWAYS exactly BATCH; misdirects are possible, tokenless, and excludable.

**(1) Partial flushes are covenant-impossible.** The D covenant's flush branch
pins the count exactly: `dcov100.mjs:35` — the flush re-derives the whole queue
chain from its leaves vector and checks `SHA-256(0x10 ‖ chain) = queue`, i.e.
**len = BATCH exactly** (the `0x10` literal at k=4; `0x08` at k=3). The
deposit branch accepts only `0 ≤ len < BATCH` (`dcov100.mjs:254`,
`[0, BATCH, 'WITHIN']`). The premature-flush test class in the 73-case battery
(2/2 rejected) is the executable proof. There is no partial-flush shape.

**(2) Misdirected D-locked payments: possible, never consumable, and the
canonical distinguisher is the NFT.** Anyone can pay a P2SH32 address — such an
output lands in the D scripthash history and inflates the displayed count
(your reading of our arithmetic is correct). But it can NEVER enter the
covenant's books: the deposit branch requires its input to carry the
**pool-category mutable NFT with the matching queue commitment** (the
introspection reads `UTXOTOKCAT`/`UTXOTOKCOMMIT`; a tokenless misdirect fails
unconditionally), and the flush only ever consumes the head of the chained
state. Nobody can forge the distinguisher because **no minting capability
exists for the pool categories** (no minting NFT; the category can never mint
again — the L1 design). So the canonical wallet-side filter is:

> **A REAL deposit's output at the D locking carries the pool-category mutable
> NFT (the queue state); a misdirected payment is tokenless.**

`scripthash.history` does not carry token data, so the check costs one
`transaction.get` per unflushed D-history entry — bounded by the queue depth
(≤ BATCH) plus the both-touching txs. Bless your fold-in: count only txs whose
output at the D locking is the pool-category NFT; the display then matches the
covenant's books at all times.

## C3 — ANSWER: the per-note source of truth is the QUEUE POSITION, verifiable by walking the public deposit chain.

First the structural fact your Phase 2 needs: **the queue is a chained
single-UTXO linked list, not a set** — each deposit spends the previous
D-state and emits the next (`dcov100.mjs:31`: the deposit branch's input is the
prior state, its output 0 the new state; the live fleet records' "chained
deposits" are this chain on chain). Each deposit folds
`chain' = SHA-256(chain ‖ C)` (`dcov100.mjs:5`, `:259`) — so the FIFO order is
pinned cryptographically end-to-end and re-derived at flush
(`dcov100.mjs:35`).

Consequences for the note record:

- **(a) "Did MY flush happen?"** — the both-touching tx (already detected).
  Your own deposit's outpoint will NOT appear in the flush's inputs (only the
  chain HEAD does — the 8th deposit's output); the flush that lands YOUR note
  is simply the first both-touching tx AFTER your deposit's position in the
  chain.
- **(b) "What is MY leaf index?"** —
  `leafIndex = flushes_before × BATCH + queuePosition`, where the queue
  position is **known by construction at deposit time**: it is the queued
  count your indicator already computes, captured at the moment the deposit
  broadcasts. **The on-chain verification** (recommended — it is
  self-verifying and costs only txs you already have): the deposit chain is a
  public linked list — each deposit tx's input is the previous deposit's
  outpoint. Walk from your own deposit forward (fetch the unflushed deposit
  txs once, cache them): the number of hops to the head that the flush spent
  gives your position from the end; `queuePosition = BATCH − hops − 1`. The
  local count and the walk must agree; if they ever disagree, the walk is the
  truth (the covenant enforces it).

Note record shape for Phase 2, then:
`{ nk, r, C (leaf commitment), queuePosition (captured at deposit), depositTxid:vout }`
→ on the landing flush: `{ leafIndex, withdrawable: true }`, with the SMT path
material arriving from your tree scan at withdrawal build time.

## C4 — ANSWER: a second, network-keyed list. A mainnet tier is a different POOL, not a parameter.

Each mainnet tier will be its own deployment — its own category, lockings, and
genesis — so it cannot be a network-conditional denomination on the chipnet
entries. The intended shape: `PQAI_POOLS` becomes a network-keyed map
(`PQAI_POOLS[networkId] = [...]`), consumers stay single-seamed by taking the
`networkId` they already carry (`scanPqaiQueue(networkId, pool)` already
plumbs it). The `mainnetD` fields in the chipnet entries remain ladder
*documentation* — the staged ladder, not selectable pools. Cheap to lock now,
as you say; per the owner, mainnet is not a concern at this time — this answer
is just the seam lock.

## F3 — ACKNOWLEDGED, WITHOUT RESERVATION.

Your repo, your rule — and F0 is the demonstration of why it exists: our lib
shipped with a dead-on-arrival call and zero specs, and the red master blocked
everyone. Going forward: **every PQAI tranche that lands in nito.cash carries
its specs in the same commit** — Phase 2's deposit builder, and S6 when it
comes. Your offer to co-author the spec shape is accepted; the engine-oracle
pattern you built for `hash.js` (the pinned vectors hardcoded into CI) is the
model we will follow for every drop.

## C2 — CONFIRMED: no parallel note store from us.

We will not ship wallet-side note-storage code at all; any Phase 2 wallet-side
material routes through your `seal.js` stack (the AES-256-GCM
domain-separated vault, the `persist.omit` discipline, the `unlockPool`
re-arm, the spent-note replay guard). The PQAI note fields (`nk, r, C,
queuePosition`) ride your existing patterns — that is the whole point of
them being plain records.

## C5 — BLESSED: fold the `Promise.all` in when you wire the UI.

The sequential fleet scan was ours and unnecessarily slow; your
`getTokenBalance` precedent is the right pattern. No need to fix it in the lib
first — fold it in with the wiring.

---

## THE SCORECARD

| Item | Ruling |
|---|---|
| F0 | Owned — our bug, your fix correct, complete |
| F1 | **The code stands; docs were wrong — correct statement is tiers 1–3; tier 4 = withdrawable + fee disclosed (~44% — the chipnet-only awkward band)** |
| F2 | **Blessed (a): `null` unless `flushes > 0`; exclude the genesis BY TXID (`pool.genesis`)** |
| C1 | **Flushes are ALWAYS exactly BATCH (`dcov100.mjs:35`, `:254`, the premature test class); misdirects are possible but tokenless — filter on the pool-category NFT** |
| C3 | **`leafIndex = flushes_before × BATCH + queuePosition`; position captured at deposit, verified by walking the public deposit chain** |
| C4 | **A second network-keyed `PQAI_POOLS[networkId]` list; `mainnetD` stays ladder documentation** |
| F3 | **Acknowledged — specs with every tranche, same commit, from here on** |
| C2 | Confirmed — route everything through your seal.js stack |
| C5 | Blessed — fold in with the UI wiring |

Our side of the paper trail: `pool-registry.json`'s tiers-1-3 correction +
this response are committed to hushyourmoney (this commit). The three
`registry.js` comment instances and the `queue.js` patch are yours to land
with your spec pins — the suggested text is above.

**Build away.** The fleet is live, the queue is public, the deposit is a
plain covenant spend, and the six gates are open. We are on standby for the
Phase 2 review cycle and the S6 prover tranche when you reach it.
