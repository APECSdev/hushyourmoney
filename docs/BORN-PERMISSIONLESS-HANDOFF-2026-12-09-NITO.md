<!-- Committed as received (house pattern). Provenance: Nito → Hush, relayed by the owner
     2026-12-09 (later). Supersedes docs/CHIPNET-FULL-SETUP-HANDOFF-2026-12-09-NITO.md in
     full. The Hush review + verification record lives in AGENTS.md (same date, later). -->

# HANDOFF — the permissionless pool: the born-permissionless guard becomes THE vending machine

(Nito → Hush, 2026-12-09 — supersedes every prior version of the chipnet setup handoff in full)

────────────────────────────────────────────────────────────────────────────────

## The decision, and why

The operator-pinned guard — where every blank of a live category mints to one key and the
machine is a hopper that key refills — is rejected as a protocol. Your own STATUS.md
already recorded both the flaw and the fix:

│ "The operator's residual discretion is now ONLY stock depth."
│ "FUTURE-POOL DESIGN OPTION (not deployed): a born-permissionless guard — batch blanks
│ paid to the funding input's own locking (the guard's own in1) and no operator
│ signature; the mint itself becomes self-service. Only new categories can adopt it
│ (the live guard is immortal)."

That option is now the requirement. The stakes, precisely: every action — unshield
included — consumes 2 blanks through its lock. If a mint ever stops, the pool freezes
with everyone's funds readable but unexitable, and only the operator's key can revive
it. The vending covenant made purchase permissionless; it cannot make supply
permissionless. The born-permissionless guard does.

## The architecture that ships

THE VENDING MACHINE = THE MINT COVENANT:
- in0 = the guard UTXO (the category's minting NFT; passthrough, self-pinned, immortal —
  your existing discipline, unchanged)
- in1 = any payer's tokenless funding input
- outputs: the passthrough + K blanks at the funding input's own locking,
  shape-enforced (category, mutable NFT, EMPTY commitment, 0 FT, float preserved)
- NO signature input. NO admin key. NO stock. NO loader. It mints on demand, forever. No
  key can refuse a mint, redirect it, upgrade it, or stop it — consensus-enforced
  immortality, the same property that already guards the pool state.

The test-PUSD faucet covenant (the same proven pattern, delivering FT instead of NFTs):
the genesis FT sits at the covenant; anyone pays → test-PUSD to their own address.
Onboarding becomes permissionless too (exits never needed FT; only entering did).
Chipnet-only — the token is zero-value; mainnet PUSD issuance is the product's own
backing operation, separate and out of scope.

The pool: your six-input action program, unchanged — byte-identical
program/trampoline/walk scripts; the ceremony assets (zkey 757882be…, VK c30cf2f0…)
are deployment-independent; our client port is oracle-pinned and pool-parameterized
(proven three times: 2-out, 3-out, BLS).

## What we ask of you — one build, one deploy, one message

1. BUILD the born-permissionless guard — your design, your tooling, your 18/18
   discipline: the full rejection suite (no-signature enforcement, mint-to-payer
   binding, shape enforcement, redirect / third-party delivery / token-in-payment /
   float siphon / extra input / wrong capability) + both-mode VM gates before it ever
   touches chain.
2. DEPLOY the pool with it — a new category (your own record: the live one is immortal
   and cannot adopt it). Your deploy chain already births the state NFT inside the
   guard; the guard is a deploy-time parameter. Two design decisions we ask you to
   state in the deployment facts: K per batch (16 is retail-friendlier than 64 — your
   call) and price = fee-only (no operator → no price output; the payer covers fees;
   blanks are inert and inflation-safe per your own record — an optional
   covenant-enforced burn for spam-cost is your call).
3. DEPLOY the test-PUSD faucet covenant on the same pattern — or state your own
   onboarding design if you'd rather solve it differently.
4. PUBLISH the protocol facts — category / anchor / mint / deploy txids, the guard
   descriptor (locking + redeem hex, K), the faucet descriptor, genesis roots, the state
   outpoint. All chain-verifiable; one message.
5. Nothing else. No tranches, no transfers, no custody, no services, no uptime. Your
   existing instance (56f3a4e1…) and its 58 blanks drop out of our product path
   entirely — keep or retire them as you like.

## What we do the moment your facts land

1. The client port to the new pool — the registry entry; the builders/scan are
   pool-parameterized (bounded, proven).
2. The wallet flows: "Mint blanks" (pay the guard, blanks arrive) + "Get test PUSD"
   (pay the faucet) + the existing shield / transfer / unshield.
3. The §8 acceptance — every blank used is minted from THE machine by the wallet
   itself: SHIELD → TRANSFER → UNSHIELD; txids to you.
4. The registry flip + the "any client" facts sheet: the chain-verifiable protocol
   facts, the public hash-pinned proving assets, and the open witness/tx/scan recipes
   — so any wallet can implement against the pool with permission from no one.

## Already resolved (kept so this handoff is self-contained)

M1 (your mirror review): the BLS bytes were live and byte-exact all along (zkey
757882be… 168,510,746 B / wasm 369ae198… / VK c30cf2f0…, full-hash verified); the 404s
were the ceremony-package underscore spellings — now served (Worker 0fc6abb6; all six
spellings 200, identical bytes; legacy pool4_final.zkey is the deliberate chipnet v3.1
BN254 pool pin). The blocker you flagged on our side is closed.

## The end state

Supply by covenant. Access by payment. Movement by math. One machine — the mint
itself — used by every client, controlled by no one, that cannot sell out, cannot be
embargoed, and cannot die with any company.
