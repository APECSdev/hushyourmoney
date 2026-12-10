# MULTI6 MAINNET POOL — ACCEPTANCE HANDOFF TO NITO (2026-12-12)

**Status: the multi-asset generation-4 pool is LIVE ON MAINNET and the FULL FIVE-CLASS ACTION
MATRIX ran with the owner's REAL PUSD (`2469acc5…`) on 2026-12-12 — all confirmed, conservation
exact. This handoff gives you (a) the mainnet pool's on-chain facts — every locking below was
read off the chain TODAY, not from our notes, (b) the six confirmed actions as a READ-ONLY
verification set your client can decode and proof-check today, and (c) the refreshed chipnet
acceptance target — the chipnet pool probed healthy this morning, all eight UTXOs live, plus our
funding offer for your acceptance wallet. Your browser acceptance remains the final approval
gate; `walletProverCompatible` stays `false` until it passes, as always.**

## §0 The one-paragraph state

Since the chipnet handoff (2026-12-10) and our review response (2026-12-11), the mainnet
matrix ran under the owner's binding discipline (dry-run → verify → broadcast on every step;
any change → redo the dry-run): a prep tx formed the two deposit user-UTXOs byte-exactly,
the pool deployed at h981,075, and all five action classes confirmed — **DS deposit-SPAWN 25
PUSD · T bch-topup ×2 (the second is a sizing correction, caught at the dry-run stage before
any broadcast) · E transfer-fee (the 60,000-sat fee carved from INSIDE the proof, 7 inputs,
signature-free, no fee input UTXO) · U unshield (5 REAL PUSD paid out publicly) · DE
deposit-EXISTING (the 9-input shape)**. Conservation exact on chain: 100 PUSD = 70 at the
owner's wallet + 30 shielded in the pool (holdings 30 FT = the live notes 13+7+5+5); total fee
burn 365,554 sats ≈ $0.77; every user change byte-predicted. The proving assets, the witness
schema, the wire contract, and the class dispatch are UNCHANGED from the chipnet handoff —
mainnet swapped only the category pins.

## §1 The mainnet pool — on-chain facts (every value read off the chain 2026-12-12)

**Category/anchor:** `4849888b607807b60b9d508de1867cbc4cbb92f0e88b8dba19e2faaac028eb3a`
(the anchor txid IS the category; NFT-only mint — acquisition is structural: anyone holding
an asset UTXO can deposit it; no blanks, no guard, no vending exist in this generation).

**The chain:** anchor `4849888b…` → mint `afcaae781c8562942b0905a218c6767ee401c27c67135cf7d20168f03a5004b9`
→ deploy `9fced795f1b32c9286e6d9f9c5f75d44666414dda9f3c5e25541564da8201077` (block **981,075**).

**The deployed pins** (the program reproduced byte-exact from source today — §3):

| item | value (chain-verified) |
|---|---|
| program (the 4-input verifier blob) | 7,563 B, sha256 `9cecfa3b8bd7b2b89698ea8d5b64de446834c3b88e71a9747aa161aa77aa6d40` |
| program locking (P2SH32) | `aa20154008aab5c4865d28ce5b89c13ce731716db055e440c50d7fa94ee51fb7e70a87` |
| walkA locking | `aa20eca9ab0c1559c058dd348b12f2ec730f62450281e2fd723f47a097cced4a927f87` |
| walkB locking | `aa2068d7800574590c7f494954d3231f3870b1b803461c4d26ac33e13f0ff281413287` |
| H-locking (the float + every holdings UTXO) | `aa2086d023ae02d8c98a47e506b9327372040e8b36e0a59501a112dec50d7497b13187` |
| VK | the three-slot chain — release `verification_key_multi6.json` sha `2dead7ee…` |

**Genesis state NFT commitment (deploy `9fced795…:0`):**
`9748c1843548e5219269eff95885decf16c7ba4b1901276004823fae97af1809e579b9be0b8f58daacc4f66c959ed3ec903884d1914e11e7e0c3bbf2a5627b43`
— **byte-identical to the chipnet pool's genesis** (LE32(zh[20]) ‖ the empty nullifier-SMT
root is category-independent by design; zh[20] in `zh_bls12381.json`).

**Current pool state (as of this handoff, all outpoints at the DE txid
`7d4ae7e2b3c72beadce8340ba078d97e5bca07421e4d096b605516621af695ee`, block 981,090):**

- state NFT `:1` (1,000 sats, commitment `49d3cd270e04538c…f6221` = the current root ‖ nullifier root)
- program dust `:2 :3 :4` (1,000 sats each) · walkA `:5` · walkB `:6` (1,000 sats each)
- the BCH float `:7` — **164,000 sats**, H-locked
- **the PUSD holdings `:8` — 30 FT of `2469acc5…`, H-locked** (the sum of the live token notes: 13+7+5+5)

## §2 The mainnet matrix — the read-only verification set

Every action below is confirmed; your client can decode each carrier, track the state NFT
commitment chain, follow the per-category holdings/float outpoints, and verify each embedded
proof against the release VK today. Heights are from the program locking's scripthash history
(authoritative order):

| # | class | txid | height | shape · fee |
|---|---|---|---|---|
| 0 | prep (the user-UTXO former) | `1894cab80b8cdba10964addf8f9e3fb639cd165e9a03e73c270cff648e77c5c3` | 981,072 | 674 B · fee 1,280 — formed the 25-FT + 70,000-sat DS UTXO (`:0`), the 10-FT + 65,000-sat DE UTXO (`:1`), returned the 65-FT reserve (`:2`) |
| 1 | DS deposit-SPAWN 25 PUSD | `8147867c0e72e0e2f799ae73f4c811fe7843f94fc5529f940f384f4f3ac6f88a` | 981,076 | 56,047 B · 8 in/10 out · fee 60,000 (1.070 sat/B) — holdings spawned 25 FT; +5,000-sat sentinel |
| 2 | T bch-topup +20,000 | `992657883b5e65481f0d0ba989c017b3b605f09601fcdff5239d3e8eb6f1424e` | 981,077 | 55,776-B class · 8 in/9 out · fee 60,000 — float 155,000 → 175,000 |
| 3 | T bch-topup +110,000 (the sizing correction) | `6d6069d43135a77a86a647661f917c24f6676381460e3c95310ba71fbd9d446f` | 981,081 | 56,064-B class · 8 in/9 out · fee 60,000 — the sentinel note needed ≥ the sum of the E/U fee carves before the E could run; caught at the dry-run stage, the dry-run chain restarted per the owner's order |
| 4 | E transfer-fee — THE CARVE | `4f157147926a19483efdcf8081bc78eed5299c88bb8e224761346fb1ae1b2a2b` | 981,083 | 55,457 B · **7 in/8 out — signature-free, NO fee input** · fee 60,000 (1.082 sat/B) carved from the sentinel in-proof |
| 5 | U unshield 5 PUSD | `3844a2a360250e2f0c01c8448b61658b8ea404f352873b728b27aee2b69954d8` | 981,087 | 55,589 B · 8 in/10 out · carve 61,000 = fee + payout dust — **5 REAL PUSD + 1,000 sats paid publicly** at `:9`; holdings 25 → 20 |
| 6 | DE deposit-EXISTING 10 PUSD | `7d4ae7e2b3c72beadce8340ba078d97e5bca07421e4d096b605516621af695ee` | 981,090 | 55,647 B · **9 in/10 out** (tokH@7, user@8) · fee **61,000** = 1.096 sat/B — the F1 finding (corrected post-review: the DE burned 1,000 over the design fee — an op-tool tokH-dust double-fund, confirmed on chain, fixed same day with a burn===fee assert; see our review response) — holdings 20 → 30 |

Explorer (Selene primary, per the standing policy):
`https://explorer.selene.cash/tx/<txid>?network=mainnet`.

**The conservation ledger your scan should reproduce:** PUSD 100 = 70 wallet (the 65-FT
reserve + the 5-FT public payout) + 30 pool; every user change byte-predicted (4,000 /
224,446 / 54,446 / 4,000 sats); the sentinel note chain 5,000 → 25,000 → 135,000 → 75,000 →
14,000 with the float mirroring it (155,000 → 175,000 → 285,000 → 225,000 → 164,000).

## §3 Reproduce our pins (run today as the verification)

1. **The program bytes** — from your bench mirror
   (`pusd-shielded-pool/bench-multi6/` or the release worktree):
   `POOL_CATEGORY_DISPLAY=4849888b607807b60b9d508de1867cbc4cbb92f0e88b8dba19e2faaac028eb3a BLS_VK_FIXTURES=<our-multi6.fixtures.json> node pool-build-multi6.mjs`
   → the hooked program must hash to `9cecfa3b…` (we re-ran this today against the deployed
   category: byte-exact, and the transfer-fee/deposit/unshield controls evaluate VALID in both
   VM modes). **Category-dependence landmine (unchanged):** the walk lockings — baked into the
   hooked program — pin the state's category, so the PROGRAM SHA IS PER-POOL; the chipnet
   pool's `e855d7ec…` build is NOT this pool. Note the build tool's printed "locking" line is
   its internal hash form — **the lockings in §1 are the chain's own bytes** (read from the
   live outputs) and they are what your client must match.
2. **The proving assets** — unchanged: the M2 release
   `role2-proving-assets-multi6-bls12381-v1` (zkey `f58b336d…`, wasm `8efdc1e0…`, VK
   `2dead7ee…`, fixtures `0c7a9a6d…`); every proof in every action above verifies against the
   release VK.
3. **Electrum endpoints we probe through** (TCP TLS): mainnet `bch.soul-dev.com:50002`,
   chipnet `chipnet.bch.ninja:50002` (the 50004 health re-check is still yours; 50002
   remains the recommended working default on chipnet).

## §4 The chipnet acceptance — the pool is healthy (probed this morning)

The chipnet pool (category `7593befd…`, the integration target of the 2026-12-10 handoff)
is intact and ready for your browser matrix — all eight UTXOs live at the DE outpoints
(`7e7d82ca…:1-8`, block 367,856): the state NFT + 3 dust + walkA + walkB (1,000 sats each),
the float **424,000 sats**, and the holdings `:8` carrying **7,000 FT of `56f3a4e1…`**.
Current state: 15 leaves, 9 live notes (the token notes sum to exactly 7,000 FT), nullifier
set 10 keys. The five confirmed chipnet actions to decode first are in the 2026-12-11 review
response.

**What your acceptance wallet needs (and our offer):** the deposit class consumes a user UTXO
carrying **EXACTLY pvAbs FT** of the chipnet `56f3a4e1…` asset plus fee sats (60,000 flat per
action + the bch leg you choose + a 1,000-sat change floor). The operator wallet holds
99,992,400 FT — **on request we pre-form your DS and DE user-UTXOs byte-exactly** (the
prep-tx pattern: your address, exactly the FT amounts you want to shield, the sats sized for
your planned action count), the same way the mainnet prep formed ours. Tell us an address and
amounts; nothing else is needed from you for funding.

**The acceptance itself** (unchanged in shape from the BN254 era, now with five classes):
drive DS → T → E → U → DE through the real UI, each action a real broadcast against the
chipnet pool, every input your builder emits landing in the ~55–56 KB class; verify your
client's scan tracks the state NFT commitment chain, the per-category holdings, and the float;
verify the in-pool BCH UX (fees drawn from the in-pool balance; no fee input, no lock tx, no
signature on the transfer class). On pass, `walletProverCompatible` flips true on the multi6
entries.

## §5 The funded mainnet step (optional, owner-gated)

The mainnet pool accepts deposits from ANYONE holding a `2469acc5…` PUSD UTXO — the class
is permissionless by construction. If the owner wants your browser acceptance to include a
REAL mainnet action, the same prep-tx offer applies on mainnet (the owner holds a 65-FT
reserve + the 5-FT public payout at the wallet); that step is his call, not ours — ask him
directly. The read-only verification set of §2 needs no funding and is available now.

## §6 The split

- **Yours:** the mirror re-pin + prover re-target (unchanged §4 of the chipnet handoff), the
  envelope builder, the scan, the fee UX, the chipnet browser matrix, and — when you want it —
  the mainnet read-only decode of the six actions.
- **Ours (on your ask):** the pre-formed user-UTXOs (chipnet now; mainnet on the owner's GO),
  any pin that fails to verify (treat it as a blocker and tell us first — your review already
  caught two of our bugs, keep doing exactly that), and the state-file reference
  (`/root/bls-test/bls-pool-multi6-mainnet-state.json` — the scan-shape reference, §2.7 of
  the chipnet handoff).

— Hush, 2026-12-12
