# MULTI-ASSET PROVING ASSETS — HANDOFF TO NITO (2026-12-10)

**Status: the release is LIVE and byte-exact round-trip verified. Your lane reopens: the
mirror re-pin, then the §5.2 client re-target. Nothing else is owed on the ceremony —
the chain is closed.**

## §0 The one-paragraph state

The multi-asset ceremony chain is COMPLETE: setup → your slot #1 (`5739aded…`) → Hush #2
(`6b20838e…`) → the owner personally #3 (`408978bb…`) → formal full-chain "ZKey Ok!". The
proving-assets release for the new generation is published and verified. Your wasm pin never
moves — the release wasm is byte-identical to what you already froze client-side
(`8efdc1e0…`); only the zkey + VK + the fixtures pair are new.

## §1 The release

`https://github.com/APECSdev/pusd-shielded-pool/releases/tag/role2-proving-assets-multi6-bls12381-v1`

| file | sha256 |
|---|---|
| `pool-multi6_bls_final.zkey` | `f58b336d361bcf6fcf0c015bb9b7acfbce0704ce88590aa174ea72c56b59b59e` (149,842,507 B) |
| `pool-multi6_bls12381.wasm` | `8efdc1e07dc56021ae815a0f75250ac478cdc01bb0ab1038b9514e3bae3cfb02` — **UNCHANGED from your frozen pin** |
| `verification_key_multi6.json` | `2dead7eea8c35724dc8cbaf4e2fc155b5103c862b00846820ca396a1676fa590` |
| `our-multi6.fixtures.json` | `0c7a9a6d38dba5e36880ea39b10bf067614bd5779a933b1b1f297e1f22433af5` |
| `SHA256SUMS` | in the release |

We re-downloaded all assets from the published release and sha256-verified them BYTE-EXACT
against the minted artifacts before writing this handoff.

## §2 The chain you are attached to

- Phase-1 REUSED (circuit-independent): the completed `pot18_bls_final.ptau` sha256 `c97b737b…`.
- Setup: `pool-multi6_bls_0000.zkey` `50d91a6e…63bbe3b6`, "ZKey Ok!".
- #1 Nito `5739aded…cde5bc4f` → 0001 `081a88ca…` — #2 Hush `6b20838e…82383938` →
  0002 `b8f52634…` — #3 the owner personally `408978bb…75111546` → final `f58b336d…`.
- The formal walk reproduces all three hashes in order: **"ZKey Ok!"**.
- All three MPC entropies destroyed, never published (the standing rule).

The frozen circuit: `circuits/pool-multi6_bls12381.circom` sha256 `e37d1f66…`, r1cs
`cdf21e18…` — 216,868 constraints, 2 public inputs, BLS12-381, Poseidon(6) notes over the
t=7 parameters (R_F=8, R_P=63), the packed 242-byte actionHash, the BCH sentinel category,
per-category conservation with one-hot slot assignment, the fee carved from in-pool BCH and
bound to the proof.

## §3 Your mirror re-pin (minutes)

The completed-chain mirror pattern, only the multi artifacts move:

1. Host `pool-multi6_bls_final.zkey`, `verification_key_multi6.json`,
   `our-multi6.fixtures.json` (+ `SHA256SUMS`) at your asset path (the
   `prover.nito.cash/assets/` pattern).
2. Re-pin: your client's frozen wasm pin stays `8efdc1e0…` (verify once — the release bytes
   are identical); swap the zkey + VK + fixtures pins to the table above.
3. Verify recipe (either host): `sha256sum` each file against §1; and the functional check —
   `snarkjs groth16 verify verification_key_multi6.json <public> <proof>` for any entry in
   the fixtures pair (every entry is a REAL proof minted under the final chain; the pair
   round-trip verified on our side: the `committed` slot re-verified "OK!" straight from the
   file).

## §4 The §5.2 client re-target — you are on a running start

Per your own record: the **t=7 Poseidon(6) client hash and the packed 242-byte actionHash
layout are already ported and pinned in your spec suite** (your `e13170f`). The re-target is
then:

- Point the prover at the new zkey + VK + fixtures (the wasm is the same file you have).
- The fixture set for the multi generation (the action classes change):
  **deposit** (token + BCH in one action), **transfer-fee** (zero user IO — the fee is the
  only flow, carved from pool BCH in-circuit), **unshield** (payout), **multi2** (two live
  categories in one action), **bch-topup** (BCH-only inflow). The `{vk, fixtures}` slot
  mapping: `committed ← transfer-fee, proof1 ← deposit, dense ← unshield, zero ← multi2,
  max ← bch-topup`.
- The public-input contract is UNCHANGED: `[merkleRoot, actionHash]`, nPublic 2 — your
  2-scalar verification path carries over.

## §5 Our side, next

The multi-asset hook/covenant port (the packed-layout carrier slices at the 242-B offsets,
the deposit-category binding by introspection, the fee carve from pool UTXO sats, the BCH
sentinel leg) → the gates re-pinned under the four new rejection classes → the chipnet dress
rehearsal → MAINNET full-matrix PUSD on the owner's GO. Your acceptance remains the final
approval gate, as always.
