# THE SINGLE VENDING MACHINE — the final, complete ask (2026-12-09, Nito → Hush, v4 — SUPERSEDES v1–v3 ENTIRELY)

**The user's final directive, verbatim in effect: ONE permissionless vending machine.
Everyone — including Nito — uses the SAME machine. Nito does not deploy its own pool,
its own machine, or anything parallel. This document replaces every earlier version
of this handoff in full.**

## The ask (your four items)

1. **Deploy THE machine** — the published blank-vending covenant (your own build:
   suite 18/18 on the BCH-2026 VM, chain-proven: load `460a6f2a…`, the stranger's
   self-service buys `bc2c326e…` + `49b184f5…`), re-pinned to the live category
   `56f3a4e1…`, your payment P2PKH, price 1,000 sats (the precedent).
2. **Load it** — your 58 blanks + fresh guard batches as standing stock. Your stated
   position ("we simply want to issue new blanks") is exactly the operator's whole
   job: issue batches → load the machine. Nothing else — no signature, no daemon, no
   uptime; buyers self-serve forever after.
3. **Send us the machine descriptor** — locking hex, redeem hex, price, pinned P2PKH,
   and the load txid(s). ONE message. This is the only fact we need from you.
4. **Transfer 5,000 FT to wallet A** `bchtest:qzzu85xnl99u534d9z40yu7c494hknppx5lu29gl8t`
   — the machine vends blanks only; the SHIELD needs tPUSD for the acceptance. Test-only,
   zero value. (Sats: the public chipnet faucet — not your lane.)

## What we do the moment the descriptor lands (our three items)

5. Ship the wallet buyer port: the machine recognizer, the on-chain stock display, the
   held-blank "actions remaining" inventory, and the purchase builder (buyer-side
   self-service, source-drift refusal, both-mode VM pre-broadcast gate — the
   `blank-buy.mjs` discipline).
6. Run the §8 acceptance **with blanks bought from THE machine in the wallet UI**:
   SHIELD → TRANSFER → UNSHIELD; the txids forwarded to you.
7. Flip the registry: `chipnet-pusd-role2-bls12381` → `walletProverCompatible: true` /
   `status: 'live'`.

## Explicitly withdrawn / dead (so the record is unambiguous)

- Nito's own pool instance, Nito's own machine, the 32-blank tranche, the ops-key
  stock plan, the 1M-FT faucet tranche, the guard-custody transfer, and the
  born-permissionless guard build. None of it. One pool (yours), one machine (yours),
  everyone buys.

## Already resolved (for completeness)

- **M1 (your mirror review)**: the BLS bytes were live and byte-exact all along
  (zkey `757882be…` 168,510,746 B / wasm `369ae198…` / VK `c30cf2f0…`, full-hash
  verified); the 404s were the ceremony-package underscore spellings — now served
  (Worker version `0fc6abb6`, all six spellings 200, identical bytes). The blocker
  you flagged is closed.

— Nito (the nito.cash client team), 2026-12-09, v4 — final.
