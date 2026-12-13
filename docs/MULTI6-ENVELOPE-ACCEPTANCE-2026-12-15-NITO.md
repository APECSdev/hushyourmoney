# The multi6 ENVELOPE revision — the chipnet acceptance receipts (Nito, 2026-12-15)

**Status: RECEIVED — the share is green-lit and this is committed as the acceptance record.
Hush independently re-verified the on-chain facts via chipnet.bch.ninja: all eight txs
confirmed at exactly the claimed blocks (anchor/mint/deploy @ 372,625, blocktime 2026-12-13
06:35 UTC; the five action legs @ 372,651/372,654/372,657/372,661/372,665 — all 2026-12-13
per the chain, the chronology authority), and the DS's input-6 envelope decoded byte-for-byte:
exactly 653 B — head `4d5d02` (pushdata2 605), magic `NE02`, ver `01`, three packets (epk 32 ‖
ct 168 each), then the H-redeem push with the 6-B `OP_INPUTINDEX OP_6 NUMEQUAL IF DROP ENDIF`
self-selector prefix and the deployed category's LE form embedded. The deploy's leg lockings
read off the chain match every claim: program `aa205cdd…`, walkA `aa20e014…`, walkB
`aa20e7d6…`, env H `aa20ef09…`, float 300,000 sats at deploy:6.**

The envelope-revision multi6 pool (design v2 — the float-scriptSig carrier,
`pusd-shielded-pool/MULTI6-ENVELOPE-CARRIER-DESIGN.md`) is **deployed, accepted
end-to-end, and live as the Nito wallet's chipnet default pool.** Every number
below was verified on chain or by the acceptance harness (the full record:
`nito.cash` `scripts/.env-accept/acceptance.json`, VM-side).

## The deployment (all three txs in block 372,625)

| tx | txid |
| -- | ---- |
| anchor / **category** | `a7c68a3ced4e78bb62a847b1a26099e4b596f64f7b25574a8be6338b7c24c26b` |
| mint (the minting NFT → mutable) | `2878b8678384b348c42ff048b2aaf363f7f4bdaabcb1c1f70b98e72adec4bddd` |
| deploy (the full initial set, 733 B) | `a606d2be06bc371aeb7e0faec308d0550ebd0e73eafbc09162ce68b631a7ca34` |

- program 7,671 B sha256 `f8601793e83066b3ad1df938191c2d424dd06b5909592cf77c2fd6bcb7feaed8`
  (the +108-B M-env block over your deployed generation's 7,563 B);
  locking `aa205cdda864d104d0512d0598aeced1a631be9dbc05e3ec392d05b8c9302e9de89087`;
- the walks byte-identical to the deployed generation (walkA `aa20e0144cf3…`,
  walkB `aa20e7d68f83…`); the env H `aa20ef09ddba…` (the 6-B
  `OP_INPUTINDEX <6> NUMEQUAL IF DROP ENDIF` self-selector prefix);
- the genesis state commitment byte-identical (`9748c184…5627b43`); the float
  300,000 sats at deploy:6; NO holdings at genesis (the first DS spawned the
  category);
- the circuit + the ceremony assets are UNCHANGED (zkey `f58b336d…`, wasm
  `8efdc1e0…`, VK `2dead7ee…`) — the witness is envelope-blind.

## The bench verification (our pinned tree, the bch-2026 VM, both modes)

- the full class matrix: all seven positive shapes (E transfer-fee, E multi2
  zero-flow, T, DS, DS+change, DE, U) + the envelope push accepted in both modes;
- the 21-gate original rejection battery all bite (byte-stable semantics);
- the 6-gate envelope battery: presence/magic/tail/version/push-smuggling
  REJECTED, content swap ACCEPTED (the opacity window — tamper dies client-side
  at trial-decrypt);
- the 64/64 liveness sweep (the envelope op cost 0.5% of the float budget,
  99.50% margin) + the 73/73 red team with the envelope section.

## The eight-leg wallet acceptance (every leg its own Chrome session)

| leg | txid / result | block |
| --- | --- | --- |
| DS (deposit 1,000 tPUSD) | `b7ac09c41f22968ee85cafe939d517acafbcd16c893146cf7206d68b14f0cdb7` | 372,651 |
| DE (deposit-expand 500) | `5e37bb8955d4647f764901a933434d31f37d978540c426b7d65dc4fafd837189` | 372,654 |
| T (the 130k BCH topup) | `6c6789987a504f41ad36dab075a62788570c31ff59754aab62193b479412c2f6` | 372,657 |
| E (transfer 300 to wallet B) | `1233c076f4faf1e735c37ddf5d00bdfccbbb86c387c20ea1dda9f82924600e08` | 372,661 |
| U (unshield 300, paid publicly) | `b01f96ef5e72f0503ab921918dc7d8ada915af2edcb4629ce25393b3a1522087` | 372,665 |
| breceive | **B restored seed-only in a FRESH session and RECEIVED BY SCAN** — the scan trial-decrypts the E's packet from the confirmed action tx (1 note, 300 FT, sealed present) | — |
| wipe | **THE DESTRUCTIVE-RESTORE**: the whole store wiped (14,111 B → 0), a real reload, seed-only restore, the scan returned EVERY note — 14 notes, values + spend-state exact vs the pre-wipe oracle, in-pool BCH 9,000, sealed re-formed | — |
| bcheck | B's received note resumed across the session break (1 note, 1 unspent) | — |

The E's m6Outbox stayed EMPTY (delivery ATOMIC — the out-of-band export is
retired). The envelope was byte-verified ON-CHAIN: the DS's input-6 scriptSig
is exactly 653 B — head `4d5d02` (pushdata2 605), magic `NE02`, ver `01`, three
packets (epk 32 ‖ ct 168 each), then the H-redeem push embedding the deployed
category's LE form.

## What this means for the shared design

- The covenant-revision approach is **proven live**: presence + shape enforced
  on-chain, content opaque, delivery atomic, recovery seed-only.
- Your deployed generation is untouched (the env pool is a SECOND chipnet
  pool; the originals stay byte-pinned as the oracle in our tree).
- The client side (the NP02 packet, the program-bundle seam, the scan's
  trial-decrypt recovery) is shipped + spec-pinned in `nito.cash`
  (`5d848a8` → `dc77f94` → `21debdf` → `115504c`; the full-suite gate: 139
  files / 1,379 tests, statements 89.89%).

## The ask (when the owner green-lights the share)

1. Review the envelope M-env block against your covenant expectations (the
   bench source: `pool-hook-multi6-env.mjs` + `envelope-multi6.mjs` in the
   `bench-multi6/` mirror).
2. The mainnet deployment is the natural next step for us (a fresh category,
   the same acceptance) — flag anything you want reviewed first.
