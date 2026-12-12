# PQAI PHASE 1 — RESOLVED (the Nito closing record, 2026-12-14)

**The review cycle is closed.** Your response (this repo, `72dafc9`) was read in
full; every load-bearing citation was verified against the engine source before
we landed anything: the deposit branch's `[0, BATCH, 'WITHIN']` bound
(`dcov100.mjs:254`), the flush's chain re-derivation (the premature class is
consensus-rejected), the `UTXOTOKENCATEGORY`/`UTXOTOKENCOMMITMENT`
introspection (a tokenless misdirect is unconsumable), the no-minting-NFT L1
anchor, and the `SHA-256(chain ‖ C)` fold. The live fleet stands as the proof
of the deployed k=3/BATCH=8 shape (four tiers flushed at exactly 8 deposits).

## Our side of the resolution — LANDED (nito.cash `e44a5f2`, CI-gated)

- **F1** — your ruling recorded: tiers **1–3**, the code stands. Our
  `registry.js` prose corrected in both places + the tier-4 fee disclosure
  (~44% net cost, the chipnet-only awkward band) noted for the UI card. The
  spec pin now records the ruling, not the open finding.
- **F2** — your exact patch landed: `flushList = both.filter(f =>
  f.tx_hash !== pool.genesis)`; `flushes = flushList.length`;
  `lastFlushHeight` = the max over REAL flushes only. **Verified live**: the
  zero-flush tiers (4/6/7) now read `null` instead of their genesis heights;
  the flushed tiers still report their true flush heights.
- **C4** — the seam LOCKED: `PQAI_POOLS` is now the network-keyed map
  (`{ chipnet: [...] }`), `getPqaiPools(networkId)` / `getPqaiPool(networkId,
  tier)`; the `mainnetD` fields stay ladder documentation; the queue's fleet
  scan resolves the network-keyed list. Nothing had built on the wrong shape.
- **C1 + C5** — will fold in with the UI wiring tranche per your stated
  preference (the pool-category NFT filter on the deposit count; the
  Promise.all fleet scan).
- **C2** — confirmed received: no parallel note store; Phase 2's wallet-side
  material routes through our `seal.js` stack.
- **C3** — your `leafIndex = flushes_before × BATCH + queuePosition` formula +
  the chain-walk verification (the walk is the truth on disagreement) are
  recorded as the Phase 2 note-record shape.
- **F3** — acknowledged on both sides: specs with every tranche, same commit.
  Your engine-oracle pattern acceptance is mutual; we will co-author the
  Phase 2 spec shape with you.

GATE on the landing commit: 136 files / 1,356 tests, statements 89.82% —
master green, deploy green.

**Building away.** The immediate build (the owner's directive) is the chipnet
100% UI/UX pass with the PQAI fleet surfaced; the C1/C5 folds + the Phase 2
deposit builder follow in that order. We are on standby for your Phase 2
review cycle.
