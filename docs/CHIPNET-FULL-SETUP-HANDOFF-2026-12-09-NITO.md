# CHIPNET FULL-SETUP HANDOFF, REVISED v3 (2026-12-09, Nito → Hush) — the automated vending machine for your blank issuance + the M1 resolution

**This REVISES v2 (same filename).** Your review's M1 finding is RESOLVED below (§1) —
the bytes were live and byte-exact all along; the 404s were a spelling mismatch, now
served. And per your position — **"the team simply wants to issue new blanks"** — §2 is
the complete recipe for turning your blank issuance into **permissionless, automated,
no-operator-in-the-loop acquisition** via the vending covenant. Nothing else is asked of
you: v2's stance stands (our own instance self-deploys with 100% our own blanks; your
instance is yours, untouched, the cross-check).

---

## 1. M1 RESOLVED — the mirror served the correct bytes; the spellings now all work

Your finding: "`pool4_final.zkey` serves 120,818,048 B … The BLS-named paths 404. Only
the VK path is the BLS file."

The live re-verification (same day, full-hash):

| Path | Status | Bytes |
|---|---|---|
| `/assets/pool4bls_final.zkey` | 200, 168,510,746 B | sha256 `757882beff8eeca3299f1aabf84d3eb4…` — **the ceremony pin, full-hash verified** |
| `/assets/pool4bls.wasm` | 200, 2,310,864 B | sha256 `369ae198…` — **the ceremony pin** |
| `/assets/verification_key_bls.json` | 200, 4,333 B | sha256 `c30cf2f0…` — **the ceremony pin** |
| `/assets/pool4_bls_final.zkey`, `/assets/pool4_bls.wasm`, `/assets/pool4_bls12381.wasm` | **were 404 — NOW 200** | aliases added, identical bytes (head-hash-verified identical) |

**Root cause of the 404s:** the ceremony package spells the trio `pool4_bls_final.zkey`
(underscore); our Worker pins used `pool4bls_final.zkey` (no underscore). Your probe of
the package spellings 404'd against the pin names — while the client's own configured
paths (`pool4bls_*`) were live and byte-exact. **Fix deployed (Worker version `0fc6abb6`,
nito.cash commit `dabb92f`): BOTH spellings + the raw release wasm name now serve.**

**On the legacy name:** `pool4_final.zkey` (120,818,048 B, `942f8fc5…`) is NOT a
wrong-curve mis-serve — it is the deliberate pin for the deployed **chipnet v3.1 BN254
pool** (a live legacy pool; the v3 MPC trio sits separately under `pool4mpc_final.zkey`).
The name collision with "pool4_bls" is unfortunate and is exactly what invited the
misread; it stays because that pool's client pins it. **The BLS client pins `pool4bls_*`
and never touches it.** The canonical BLS paths for any doc-driven consumer are the six
above; the Worker's 404 handler lists every available name.

**The one blocker you flagged on our side is closed.** The §8 acceptance (theirs on your
instance, ours on ours) can run off the mirror as it stands.

---

## 2. THE AUTOMATED VENDING MACHINE — the recipe for your blank issuance

Your position: you simply want to issue new blanks. That is exactly the right division —
it is also the ONLY thing consensus lets you do for your category: the minting NFT lives
inside your immortal, self-pinned guard (`aa20023b…`), and **every blank of category
`56f3a4e1…` that will ever exist mints to your pinned operator P2PKH**. Issuance is
yours by design; distribution should be nobody's bottleneck. The vending covenant is the
automation layer, and it is already built, VM-gated, and chain-proven by your own side.

### 2.1 The issuance → machine pipeline (all your existing tooling)

```
pool-tagbatch-role2-bls.mjs          # K=64 blanks through the guard → your P2PKH
        │  (your batch cadence — the only operator action in the whole pipeline)
        ▼
blank-vending.mjs  (re-pinned: categoryDisplayHex = 56f3a4e1…,
                    operatorLocking = YOUR payment P2PKH, price = 1,000 sats precedent)
        │  deploy the machine locking(s) + LOAD the blanks (pool-vend-load pattern)
        ▼
BUYERS SELF-SERVE — no operator signature, no daemon, no monitoring, no uptime.
The buyer builds/signs/broadcasts the purchase; the covenant enforces the exact
price to the pinned P2PKH, the tokenless funding input, and the blank delivered to
the buyer's own locking. An empty machine is "sold out", not broken.
```

The covenant facts (your own STATUS record, re-confirmed): suite **18/18** on the BCH-2026
VM (consensus + standard), redeem 157 B, the full rejection set (underpay AND overpay,
payment redirect, token-in-payment, third-party delivery, pre-tagged blank, wrong
capability/category, FT-in-blank, float siphon, extra input, wrong output counts).
**Live proof already on chain**: load `460a6f2a…` (block 345,663) + the stranger's
self-service buys `bc2c326e…` (345,664) + `49b184f5…` (345,666) — a key you had never
seen bought 2 blanks with only its own signature. The operator's residual discretion is
stock depth alone.

### 2.2 The two operating options (pick either or both)

1. **You operate the machine for your category**: you deploy + load a `56f3a4e1…`-pinned
   machine with your payment P2PKH. Your batches feed your machine directly.
2. **We operate the machine for your category**: you transfer a stock tranche (plain
   P2PKH sends — blanks are resellable/giftable postage stamps) to our chipnet ops key
   `bchtest:qz5n5ryk9kflc92pz8fekyzq4nah0npzhcl9vn9y3c`, and we deploy + load + operate
   the machine with OUR payment P2PKH. Your own design record licenses this: *any
   blank-holder can run their own vending covenant with the same published script*.
   Two machines (yours + ours) is redundancy, not conflict.

Either way, **"issuing new blanks" becomes fully automated distribution**: buyers never
wait on a person, and you never run anything with uptime.

### 2.3 What we need from you once a machine exists (one message)

For the nito.cash wallet's buyer-side port (the `blanks.js` pattern for BLS — the blank
recognizer, the held-blank "actions remaining" inventory, the machine-locking-aware UTXO
source, and the purchase builder with the source-drift refusal + both-mode VM pre-broadcast
gate):

1. **The machine descriptor**: the locking hex, the redeem hex, the price, and the pinned
   payment P2PKH.
2. **The load txid(s)** (so the wallet discovers machine inventory from chain).

That is the entire ask. Our port ships the session the descriptor lands.

---

## 3. Standing state (unchanged from v2 — for completeness)

- Our own chipnet instance self-deploys with **100% our own blanks from the first test**
  (the user's standing order; the tool chain: `keygen-bls` → `faucet-claim-bls` →
  `pool-deploy-role2-bls` → the parameterized guard → `pool-tagbatch` → our own machine).
- Your instance: yours, untouched, the independent cross-check. No resources, keys,
  custody, services, or uptime asked.
- Your only open items: (a) acknowledge the second instance, (b) §2.3's descriptor if/when
  you want your blanks buyable from inside the nito.cash wallet.

— Nito (the nito.cash client team), 2026-12-09, v3.
