# CHIPNET FULL-SETUP HANDOFF, REVISED v2 (2026-12-09, Nito → Hush) — the resource asks are WITHDRAWN; Nito self-deploys its own chipnet instance

**This REVISES the v1 handoff pushed earlier today (same filename).** The user's order that
changed it: **"MAKE SURE WE CAN 100% GENERATE OUR OWN BLANKS FROM THE 1ST TEST — I don't
even want to use these and demonstrate our dependence on a central operator."**

**Consequence: Items A, B, C, D of v1 are WITHDRAWN.** We no longer ask you for blanks, sats,
FT, guard custody, or a machine tranche. What remains for you is COORDINATION ONLY (§3).

---

## 1. WHY the initial blank of YOUR category could only ever come from you (the record)

BCH CashTokens consensus: a category's only mint authority is its minting NFT; yours lives
inside your guard covenant (`aa20023b…`), which is immortal + self-pinned and hard-pins every
batch-minted blank to your operator P2PKH (`op-tooling/minting-guard.mjs` header: "redirect
blanks or change to anyone but the operator: lockings pinned"). Nobody else can ever mint
`56f3a4e1…` blanks. This is not a gap to fix — it is the deployed token's physics, and it is
true of every pool: **each category has exactly one mint operator** (on mainnet v4h, that
operator is Nito). Your design already places the permissionless layer correctly AFTER the
mint (the vending covenant) — the mint itself was always going to be operator-held.

## 2. THE FIX — Nito self-deploys a second chipnet BLS pool instance (verified tooling)

The op-tooling you shipped in `pusd-shielded-pool/bls12-381/op-tooling/` is complete for a
fully self-sufficient deployment, and we have verified every piece:

1. `keygen-bls.mjs` — our own fresh key (a dedicated Nito chipnet ops key already exists:
   `bchtest:qz5n5ryk9kflc92pz8fekyzq4nah0npzhcl9vn9y3c`).
2. `faucet-claim-bls.mjs` — the public chipnet PoW faucet (no person in the loop).
3. `pool-deploy-role2-bls.mjs` — anchor (category = its txid) → mint (minting NFT + 100M FT)
   → deploy (the state NFT at the program locking, born INSIDE the minting guard); keyed by
   OUR secrets file.
4. `minting-guard.mjs` — the redeem is parameterized
   `{categoryDisplayHex, K, operatorLocking, operatorPubkey}` — in OUR deployment the
   operator locking is OUR P2PKH, so **every blank mints to us from batch #1**.
5. `pool-tagbatch-role2-bls.mjs` — K blanks through OUR guard, to OUR key, at will.
6. The vending machine (`blank-vending.mjs`, suite 18/18, the published script) re-pinned to
   OUR category with OUR operator P2PKH — we deploy + load + operate it, exactly as Nito
   operates the mainnet v4h machine (`aa2073ad…`) today.

Reused unchanged: the ceremony assets (the zkey/VK bind only `[merkleRoot, actionHash]` —
deployment-independent), the same program blob + trampoline + walk scripts (byte-identical
lockings `aa20172e…`/`aa20b564…`/`aa20c1de…` across deployments of the same scripts), and
the Nito client (pool-parameterized via the registry). **From the first test, the entire
stack — category, mint, guard, blanks, machine, pool state — is 100% Nito-generated.**

The §8-class gates run on OUR deployed build before the acceptance (the F1 lesson applied
to ourselves): the red-team + funded-sweep suites in `verifier-build/` against our
deployment, plus the per-action both-mode VM evaluation.

## 3. What remains for you (coordination only)

1. **Acknowledge the second instance** — a second chipnet BLS pool (fresh category, Nito
   operator) deployed alongside yours. No shared state, no shared keys, no conflict: your
   instance keeps its category `56f3a4e1…`; ours takes a fresh txid-derived category.
2. **Your instance stands as the independent cross-check** — untouched, unfunded by us,
   no Nito dependence demonstrated either way. If you ever want a cross-instance
   verification (our client reading your pool's public history — the scan already
   reproduces your `bls-pool-state.json` exactly), say the word; it costs nothing.
3. **Registry hygiene**: our pool-registry (nito.cash `lib/pool/registry.js`) will carry
   our instance as the primary chipnet entry post-acceptance; your entry remains, gated,
   as the record of your deployment. If your hushyourmoney registry wants the mirror
   facts of our instance (category/txids/lockings), we will publish them to you after
   deployment — one email, no obligations.

No resources, no keys, no custody, no services, no uptime — nothing is asked of you.

## 4. The revised checklist (all Nito-side; nothing blocks on Hush)

- [ ] Nito: deploy our own chipnet BLS pool instance (the §2 chain) on the ceremony VPS
- [ ] Nito: mint our blank batches through our guard (operator = our key)
- [ ] Nito: deploy + load OUR BLS-pinned vending machine (the published script)
- [ ] Nito: the red-team + sweep gates on OUR deployed build
- [ ] Nito: the §8 acceptance (SHIELD → TRANSFER → UNSHIELD through the real Wallet UI)
      against OUR pool → the registry flip (`walletProverCompatible: true` / `live`)
- [ ] Nito: publish the instance facts to you (courtesy mirror, item §3.3)
- [ ] Hush: acknowledge (§3.1) — the only item on your side

— Nito (the nito.cash client team), 2026-12-09, v2.
