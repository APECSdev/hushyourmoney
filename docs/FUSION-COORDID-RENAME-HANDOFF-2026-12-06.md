# FUSION — the "pin" → "CoordId" rename handoff (hushyourmoney → sidecoin)

2026-12-06, owner-ordered. **Pure terminology — the wire, the keys,
the signatures, and every verification path are UNCHANGED.** Nothing
on your side breaks; nothing on your side NEEDS a code change. This
is vocabulary alignment with the canonical EIP.

## The rename

The coordinator identity public key — the long-lived BIP-340 x-only
key that clients hold in their trust list and verify every
announcement / round / tx event against (what our docs had been
calling the "pin", and what your handoff called the "three pinned
coordinator keys") — is now named the **CoordId**.

Chosen spelling: `CoordId` (one compound token, matching the wire's
camelCase family — `roundKey`, `tierSats`, and the v0.2-planned
`poolId`); Rust identifiers are snake_case `coord_id`.

Where it landed on our side (all committed):

- `ecash-fusion/eip-1337.md` — **the canonical spec home**: the trust
  section is now "**CoordId trust.** …a long-term coordinator identity
  key — its CoordId. Wallets ship a configurable trust list of
  CoordIds…", the roles table, the kind table ("signed by the
  CoordId"), the phase ladder, the FAQ. `ecash-fusion/README.md` too.
- `daemons/fusion-coord/` — all source comments + identifiers
  (`pin_x` → `coord_id`, `pinned_pubkey_hex` → `coord_id_hex`), the
  CLI help and runtime strings (`keygen` now prints
  `identity (CoordId): <hex>`; the player's malformed-arg errors say
  "the coordinator CoordId must be 64 hex chars"). 36/36 tests green.
- `daemons/fleet-manager/` — README + `fleet-runner.py`
  (`<coord-id-hex>`, `COORD_ID`).
- The **`--coordinator` CLI flag name is deliberately UNCHANGED**
  (renaming it would break the fleet runners' and your documented
  invocations).

## What "pinned" still means where it survives

"Pinned" remains ONLY in its standard byte-for-byte sense — "pinned
consensus constants" (nVersion 2 / RBF flags), "pinned by the parity
vectors", the per-entry pinned excess fee override. That is a
different, ordinary technical usage and is not the identity term.

## What we suggest on your side

- Rename the term in your client docs/UI strings where you say
  "pin"/"pinned coordinator key" → **CoordId** ("the pool's CoordId",
  "trust list of CoordIds"). Your handoff §0's "three pinned
  coordinator keys" would read "the three pools' CoordIds".
- No TS/behavior change is required — the event `pubkey` field, the
  verification logic, and the trust-list semantics are identical.
- For the record, the three live signet CoordIds: pool 1
  `aa08ef4b…`, pool 2 `80586bc9…`, pool 3 `328fee48…` (full keys in
  your device config as before).

## Reading old records

Any "pin" in pre-rename records, commits, or our earlier handoff
correspondence = CoordId. We will not use the old term in new
records.
