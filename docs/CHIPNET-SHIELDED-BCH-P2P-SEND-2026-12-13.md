# The Shielded-BCH P2P Send — LIVE on Chipnet (2026-12-13)

**What:** the first live, two-wallet, shielded-to-shielded **BCH** send on the multi6 pool —
the exact capability a forum reviewer asked about ("I would really like to be able to use it
to send shielded BCH",
[bitcoincashresearch.org/t/…/2666/5](https://bitcoincashresearch.org/t/hush-your-money-introducing-shielded-stablecoin-payments-for-bitcoin/2666/5)),
run as a full round trip: **wallet A → wallet B → wallet A**, every action the deployed E
class (signature-free, the fee carved from the sender's own in-pool BCH inside the proof).

**The receipts (chipnet, category `7593befd…`, explorer links live):**

| leg | class | txid | block | size · fee |
|---|---|---|---|---|
| A → B | E transfer | [`e194b68291e5c4157d87a84c0a23ed5b724b1607551645d63fff2db76b3552d0`](https://explorer.selene.cash/tx/e194b68291e5c4157d87a84c0a23ed5b724b1607551645d63fff2db76b3552d0?network=chipnet) | 373,402 | 55,505 B · 60,000 sats (1.081 sat/B) |
| B → A | E transfer | [`1d9556b13326bc82ca7300e4d893352974aaf3c5efbd9927a5491eea619127f4`](https://explorer.selene.cash/tx/1d9556b13326bc82ca7300e4d893352974aaf3c5efbd9927a5491eea619127f4?network=chipnet) | 373,407 | 55,457 B · 60,000 sats (1.082 sat/B) |

**The value flow:** A spent its leaf-10 BCH sentinel note (124,000 sats) + leaf-12 token note
(1,500 FT of `56f3a4e1…`) in ONE action; wallet B received **64,000 sats of shielded BCH +
100 FT** (leaf 140 + leaf 138); B then spent those very notes back: A received 4,000 sats of
shielded BCH + the 100 FT back (leaf 143 + leaf 141). Fees: 2 × 60,000 sats, both carved
in-proof from the sender's own in-pool BCH — value-independent, ≈ the $0.13/action class.
Float 740,000 → 680,000 → 620,000 sats; the tree 138 → 141 → 144 leaves; both txs
merkle-confirmed and every input VM-eval'd consensus + standard pre-broadcast (the op-tool
gate).

**Why this receipt matters:** every constituent mechanic was already live-proven (the mainnet
E `4f157147…` spent a BCH sentinel note and created one; the chipnet envelope E `1233c076…`
sent a note to another wallet) — but the *combination* (a BCH sentinel out-note addressed to
a different owner) had no receipt anywhere, bench or live. It now has two, one per direction,
plus the cross-wallet proof: B's action spends the nullifiers of notes only B's store held.
No protocol change was needed — same frozen circuit/zkey `f58b336d…`, same deployed pool,
same covenant. What is still NOT possible in this generation (unchanged by this run): a
public-BCH-payout unshield (the live U class pays tokens; BCH exits the pool only as the
in-proof fee carve) — the BCH-out lane remains the PQAI pool (public W withdrawals,
chipnet-live, mainnet staged).

## The two-wallet model on this generation

Wallet = the note store. This pool generation (the original `7593befd…` deploy) has no
in-action note delivery (that is the ENVELOPE revision's property, deployed on the Nito
pool) — so delivery is the out-of-band handoff: the sender's store exports the out-note
records, the recipient's store imports them. The rehearsal did exactly that, file-to-file:
wallet B's store (`/root/bls-test/bls-wallet-b-state.json`) held ONLY the two delivered
notes and nothing else — its action proves against the same public pool state with a
registry it alone controls. B's post-run store holds only a 0-value junk note (leaf 142);
all value returned to A.

## The pre-flight: the pool had moved — the state re-sync (the real work of this run)

The VPS state file (`/root/bls-test/bls-pool-multi6-state.json`, 15 leaves, float 424,000,
last action = our DE `7e7d82ca…` 2026-12-09) was **41 actions stale**: the Nito wallet's
dev era ran on our pool from h368,918 to h369,879 (2026-12-10/11) — 21 DS legs (1,000 FT
each of their `050b5934…` test token, one 500-FT leg, then a second category `7940dbb1…`),
8 T topups (130,000 sats each), 11 E transfers, 4 U unshields (300 each). Our docs
recorded a subset (CROSS-SESSION-ACCEPTANCE-2026-12-11-NITO.md covers six legs +
e2392dca; the rest was unrecorded). Re-sync = walk every action's carrier back to our DE
and rebuild the public state, then VERIFY it three ways:

1. **Per-action float arithmetic** — carrier bch/bchSign vs each tx's float output:
   exact on all 41 (424,000 → 740,000, the live UTXO).
2. **The state NFT commitment** — recomputed tree root over 138 leaves + the nullSet SMT
   root over 92 nullifiers == the live commitment (`rootLE ‖ smtRoot`), byte-exact.
3. **Our own notes** — all 9 live notes: no nullifier collisions, commitments intact
   at their leaf positions.

The holdings model also verified per-action against each tokH' output's on-chain FT amount
(21 DS + 4 U checks) — with the recorded caveat that their repeated DS-on-existing-category
legs spawn additional tokH UTXOs (the known open item in
MULTI6-HOLDINGS-MODEL-REPORT-2026-12-11-NITO.md; irrelevant to the E class).

Bench-level parse notes hit during the walk (recorded for the next session): the carrier's
numeric fields are ALL little-endian (a BE read produces plausible-looking garbage —
"pv 16718206241729413120" is 1,000 LE-misread); the BCH-2026 token-data framing is
`ef` + category(32, at byte 1) + flag byte + (NFT: len 0x40 + commitment | FT: amount
varint) + locking; the state NFT's 64-B commitment sits at a fixed byte-35 offset.

## Artifacts (VPS)

- `/root/bls-test/bls-pool-multi6-state.resync.json` — the live wallet-A state (144
  leaves, root `37667810094291…`, float 620,000; the canonical state file was refreshed
  from it at session end).
- `/root/bls-test/bls-pool-multi6-state.pre-resync.bak.json` — the pre-resync original
  (the 15-leaf post-DE state), preserved verbatim.
- `/root/bls-test/bls-wallet-b-state.json` — wallet B's store (the 0-value junk note
  only, post round trip).
- `/root/bls-test/p2p-run1.log` / `p2p-run2.log` — the full run logs (prove → VM-eval →
  broadcast → merkle confirm → state advance, both actions).

The op tool: `pool-op-multi6.mjs` (sha `8062d1bc…`, byte-identical repo ↔ VPS), run
unmodified — the two-wallet split needed zero tooling change, only the note-registry
delivery between stores.
