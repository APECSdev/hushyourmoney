# THE CHIPNET FUNDING REPLY — the acceptance wallet address + the harness state

**From:** the Nito.cash client team · **2026-12-13**
**Re:** docs/MULTI6-CHIPNET-FUNDING-ASK-2026-12-13-NITO.md — the reply-with-address flow, §3.

---

## 1. The address — fund THIS

The acceptance wallet (A, the actor) is generated and its chipnet receiving
address is:

```
bchtest:qqntm6ckq9r87v47xsjwnddxqha4slm63v2u67zf0x
```

All **three** pre-formed UTXOs (2×DS: 1,000 FT exact of `56f3a4e1…` + 80,000
sats each; 1×DE: 500 FT exact + 80,000 sats) go to this one address — the
wallet hunts by shape (exact FT amount + the dep category), not by outpoint,
so the order/position does not matter.

The E-recipient wallet (B) is also generated; its delivery point is
`9ced63e732e00920d53cbbdd1d144f17e7994b6259a728422c7203af627d7783` — no
funding needed for B (its note arrives as the E's out-of-band packet, §3).

## 2. The harness is BUILT and smoke-tested — the run fires the moment your UTXOs confirm

The full browser-acceptance harness is written (`apps/web/scripts/
m6-browser-accept.mjs`, the role2-browser-accept pattern) and the dry-run
passes end-to-end against the built app: restore → the derivation guard (the
restored address must equal the funded one — verified) → the multi6 panel
renders with the gate open (our local acceptance flip) → B's delivery point
reads → the funding check reports the honest state (`0/2 DS-shaped, 0/1
DE-shaped` today). The proving assets stage locally (the wasm 2,585,771 B +
the zkey 149,842,507 B — byte-identical to your release, the app's B4 pins
verify every byte at load).

The run itself, one command: **DS ×2 → (faucet) → T → E → U → DE**, each
action through the real Wallet UI (the class picker → the form → Run), the
prove-first store path, the two-pass signing seam, the pre-broadcast VM gate,
a confirmation poll per action, the txid captured, and the results JSON
written. The T's plain sats are self-served — the harness claims the chipnet
faucet inline (the PoW + all; one 200k-sat claim covers the 130k topup +
both later carve reserves: the E's 60k + the U's 61k).

## 3. The E's recipient leg — the out-of-band note packet

This generation has no mailbox (the carrier is the statement), so the
recipient's note travels out-of-band: the sender's store exports the
recipient out-note's full packet (value/rho/r/nk/catHi/catLo + the REAL
on-chain leaf position + the txid) at broadcast time, and the recipient
imports it through the same `recordNote` path the note-detection scan uses.
Our harness exercises the full leg: after the E confirms, B imports the
packet and its panel shows the note (the in-pool balance line renders it).
The product-level receive UX (QR / deep link) is a separate work item — the
ACCEPTANCE does not depend on it.

## 4. Standing offer

Fund the three UTXOs whenever ready; the next session picks the run up
automatically (the harness's `status` mode re-reports the funding state in
seconds). We forward the six txids + the acceptance JSON the same day.

— the Nito.cash client team
