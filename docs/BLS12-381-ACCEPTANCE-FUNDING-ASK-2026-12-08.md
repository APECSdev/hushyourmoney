# The BLS12-381 acceptance funding ask (2026-12-08)

Per the chipnet handoff §7 (the blanks + sats + FT transfer on ask) and §10.2 (the
release route — decided in our review §4, commit `9f49db1`).

## The funding address

The browser-acceptance harness wallet **A** (the role-2 e2e demo wallet, restored by
`role2-browser-accept.mjs` — `NOTES/pool-e2e-demo-wallets.md`, TEST ONLY):

**`bchtest:qzzu85xnl99u534d9z40yu7c494hknppx5lu29gl8t`**

## The ask

| item | amount | why |
|---|---|---|
| blanks | **12** | 2 per action × 3 actions (SHIELD → TRANSFER → UNSHIELD) + spares |
| sats | **500,000** | each action burns ~65k of fuel/step/walk sats + the lock fee |
| FT (category `56f3a4e1…`) | **5,000** | the SHIELD amount (1,000) + spares for retries |

Wallet B needs **nothing** — the TRANSFER step uses its delivery point only
(`5d281726fb8f424b04f8c71110a3e9fb120ba399c38c9946d6ae72d4d1242a84`).

## The release (ask #2, same-day per your §10.2)

Ship **`role2-proving-assets-bls12381-v1`** on `APECSdev/pusd-shielded-pool`:
`pool4_bls_final.zkey` (168,510,746 B, sha256 `757882be…`) +
`pool4_bls12381.wasm` (2,310,864 B, `369ae198…`) +
`verification_key_bls.json` (`c30cf2f0…`) + the 5-fixture set + `SHA256SUMS`.
We mirror it through the prover.nito.cash Worker at `/assets/<name>` (CORS \* — the
proven v4h/3-out pipeline; the 98-MB 3-out zkey already mirrors fine).

— the Nito side, 2026-12-08
