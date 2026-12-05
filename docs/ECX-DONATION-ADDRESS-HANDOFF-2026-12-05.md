# ECX Donation Address — Sponsors Page Handoff (2026-12-05)

Everything the Sponsors page needs to list the project's ECX (eCash)
donation address. The address is live on the eCash mainnet, funded, and
**spend-control is proven on-chain today** — receipts below. This document
carries technical facts only (per the repo rule); no key material appears
here or belongs in any public repo.

---

## TL;DR — what to publish

```
eCash (ECX) donation address:

  bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte
```

- **Label it "eCash (ECX)"** — donors send ECX on the eCash mainnet.
- **QR code: encode the raw address string above** (nothing else). There is
  no verified `ecash:` URI scheme for QR payloads — the bare BIP-173
  address string is universally scannable and unambiguous.
- The address is lowercase bech32 — keep it exactly as printed (bech32 is
  case-sensitive in its non-checksum forms; the all-lowercase form above is
  canonical).
- Public verification links (both live-checked 2026-12-05):
  - Address page: https://explorer.ecash.com/address/bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte
  - Spend-proof tx: https://explorer.ecash.com/tx/4c9dfa475bfe1401ff6f1689971caac7507b60c83fbadeaddc795af46c9b37a9
  - API (for any balance widget): https://esplora.ecash.ninja/address/bc1qzaztza9s72r53r8zd4k3074mswl6nln0f4qkte
    (Esplora JSON; same data the explorer.ecash.com UI shows)

---

## What this address is

A dedicated P2WPKH (BIP-173 bech32) donation address on the **eCash
mainnet**, derived at BIP-84 **account 1337** (`m/84'/0'/1337'/0/0`) from
the project owner's **Ledger Nano S** seed. The account is registered on
the device as the named wallet policy **"ECX donations 1337"**, so the
device displays the address on-screen and signs spends at this
non-standard account. Account 1337 is deliberately outside every other
derivation namespace in the Sidecoin wallet stack (account 100 is the
split-staging namespace; the wallet L1 scan covers account 0 only).

## Live receipts (all 2026-12-05, eCash mainnet)

| Step | Receipt |
| --- | --- |
| Device registration | "ECX donations 1337" registered on the mainnet Bitcoin app; `wallet_id` cross-check matched host computation |
| On-device address display | Device displayed the address via the registered policy; device = host derivation = recorded address (triple match) |
| First funding | `fc001cb51fe80c8a15cc297fefd1783c7d9a1feb3ec7a01a3e46915736ce6d35:1` = 12,300 sats from the owner's wallet |
| **Spend proof** | `4c9dfa475bfe1401ff6f1689971caac7507b60c83fbadeaddc795af46c9b37a9` — Ledger-signed on-device at account 1337, broadcast to the eCash mainnet and **ACCEPTED**: 1,337 sats back to the owner's wallet, 10,663 sats change back to the donation address, 300 sats fee |

The spend proof is the load-bearing receipt: it demonstrates end-to-end
that (a) the address receives, (b) the owner's device alone controls the
funds, and (c) signatures from that device are valid under the chain's
consensus. At handoff time the funding + spend pair was in the mempool as
a package (child-pays-for-parent); once confirmed, the address holds
**10,663 sats** of its first donation-cycle funds.

## Custody and what NOT to publish

- Spending requires the owner's physical Ledger (the registered wallet
  policy) — the flow was exercised live today; no server, daemon, or
  coordinator holds keys or can move these funds.
- The private record (account xpub, master fingerprint, wallet policy id,
  and the **wallet_hmac — a spend-enabling credential**) lives only in a
  gitignored file on the working host. **None of those values may appear
  in this or any public repo**, on the Sponsors page, or in any client.
- The address string itself is the only publishable identifier.

## Technical notes

- P2WPKH, BIP-173 bech32, mainnet version bytes — a standard SegWit v0
  address on the eCash mainnet.
- Signatures are standard **double-SHA BIP-143** (SIGHASH_ALL) — the same
  convention the fusion-coord crate already implements and has proven on
  live signet rounds; nothing new to integrate. A regression pin for the
  whole topic lives in the sidecoin repo
  (`packages/shared/src/__tests__/ecdsa-semantics.test.ts`).
- Receiving is key-derived and chain-family-agnostic, but the donation
  context is the **eCash mainnet** — publish it under the ECX label only.

## Relation to the existing campaign surfaces

`docs/FUNDME.md` carries the BCH CashStarter campaign address
(`bitcoincash:qzdyw35wslfrk6qjrcva2ujzkwv5a6ufl5uhg5xjkg`) — a separate
chain and a separate surface (pledges held by the CashStarter contract).
The ECX address above is an additional, direct sponsor/donation surface on
eCash, held the same way all direct donations are: by the owner's
hardware wallet. If the Sponsors page lists multiple coins, label them by
chain and keep their QRs separate.

## Ops (for whoever maintains the page)

- Balance checks: the public Esplora endpoint above (poll at most once a
  minute if displayed live; it is the same API the explorer UI uses).
- Moving funds: owner-signed on the Ledger; the working session tooling is
  proven and reusable — no page-side work needed.
- If a second donation address is ever desired (e.g. a fresh address per
  campaign), derive the next index (`m/84'/0'/1337'/0/1`) — but each new
  index needs its own on-device display registration run before it can be
  verified the same way; do not publish an index that has not been
  through that flow.
