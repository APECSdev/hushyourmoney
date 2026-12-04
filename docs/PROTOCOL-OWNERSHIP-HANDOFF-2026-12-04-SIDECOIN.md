# PROTOCOL OWNERSHIP HANDOFF — 2026-12-04 — eCash Shuffle + eCashFusion R&D moves to the hushyourmoney team

> **STATUS: HELD — not yet relayed to the sidecoin team** (owner order,
> 2026-12-04 later session: wait until we have fully absorbed the
> protocols). **The spec destinations below are SUPERSEDED:** the
> founding EIPs are now LIVE as the canonical protocol homes —
> `APECSdev/ecash-fusion` (commit `937c817`, EIP-1337 + the canonical
> parity vectors `conformance/vectors.json` sha256 `87b3ea2d…` + the
> regen tool) and `APECSdev/ecash-shuffle` (commit `698aecd`, EIP-1337
> wire v0.6 + the canonical relay-vector regen tool), authored by us in
> the `ecash-connect` EIP format. The §1 transfer therefore shrinks to:
> canonicality acknowledgment, the TS verifier copies as synced
> consumers, and the §5 answers. The crate itself has been relocated
> `fusion-coord/` → `daemons/fusion-coord/` (CONVENTIONS.md §1 now
> carries a Rust exception).

**Owner order (2026-12-04):** the research and development of the eCash
Shuffle and eCashFusion protocols moves to the hushyourmoney team. The
fusion-coord crate move earlier today (`apps/fusion-coord` →
`fusion-coord/` at the repo root, commit `7e45329`, relocated to
`daemons/fusion-coord/` the same day by owner order) was the first
step. This document is
the second and final one: a **single, one-time transfer** of the
canonical protocol artifacts, after which **no further involvement from
the sidecoin team is required for protocol development.** The sidecoin
team's role narrows to what it was always meant to be: the **wallet
team** — app integrators who consume published protocol versions.

The boundary, in one line (the pool/Nito precedent): **protocols are
ours; wallets are yours.**

---

## 0. What has already moved, and its verified state here

The Rust coordinator daemon lives in THIS repository and is green:

| Claim | Evidence (this repo) |
|---|---|
| The crate at `daemons/fusion-coord/`, 18 files, all tracked, pushed | `git ls-files daemons/fusion-coord/`; `git status -sb` clean vs origin |
| 14 tests: parity 6 / round 7 / BIP-340 1 | `grep -c '#\[test\]'` → `parity.rs` 6, `round_tests.rs` 7, `schnorr_vectors.rs` 1 |
| No `unsafe`; k256 0.13.4; `Cargo.lock` committed | grep over `src/`; `Cargo.lock` tracked |
| Parity vectors byte-identical to yours | both sha256 `87b3ea2dac7cc43905324cfd805be55cc33f0f88b3261a5d0f2d443b405cec4f` |
| The Dockerfile (rust:1-alpine → alpine:3.20) | `daemons/fusion-coord/Dockerfile` |

Our full review of `docs/FUSION-COORD-HANDOFF-2026-12-04.md` verified
every host-checkable receipt; the VM/VPS receipts (cargo runs, the
13.2 MB image) stand as recorded and will be re-run on our build boxes
as we develop.

## 1. The one-time transfer requested

Everything below lives in the sidecoin repo today. We cannot move it
ourselves — the standing repo-scope rule (2026-11-26, permanent) forbids
this team writing to any repository other than `hushyourmoney` and
`pusd-shielded-pool`. **The sidecoin team executes the transfer**
(copy the artifacts into this repo, or hand them over by any channel the
owner prefers); after that, canonicality is ours.

### A. eCashFusion (draft v0.1.1 — not yet integrated in any wallet)

| Artifact (sidecoin path) | Destination (this repo) | Arrangement |
|---|---|---|
| `apps/web/src/pages/fusion.astro` (the spec page source, Draft v0.1.1) | `docs/spec/fusion.astro` (or `.md` extract) | **Canonical moves here.** sidecoin.app may keep publishing the page; the page cites this repo as the protocol's home. |
| `docs/ECASHFUSION-INTEGRATION-STUDY.md` | `docs/` | Full copy. |
| `packages/shared/src/fusion/vectors.json` + `scripts/regen-fusion-vectors.mjs` | `daemons/fusion-coord/tests/vectors.json` (already synced byte-identical) + `daemons/fusion-coord/tools/regen-fusion-vectors.mjs` | **Canonical vectors + regen tool move here.** Your copy becomes the synced consumer, exactly like the crate's synced copy is today — the rule inverts: you sync FROM us. |
| `packages/shared/src/fusion/{blind-signature,pedersen,index}.ts` + `packages/shared/src/__tests__/fusion-*.test.ts` (3 files) | `daemons/fusion-coord/ts-verifier/` (a full copy) | We hold a copy so **both suites can land in the same change from our side.** Your monorepo copy stays the wallet-consumed implementation, synced from ours on every crypto-rule change. |

### B. eCash Shuffle (wire v0.6 — deployed in your two wallets)

| Artifact (sidecoin path) | Destination (this repo) | Arrangement |
|---|---|---|
| `apps/web/src/pages/shuffle.astro` (Draft v0.6, live at sidecoin.app/shuffle) | `docs/spec/shuffle.astro` | **Canonical spec text moves here.** Same publishing arrangement as fusion. |
| `packages/shared/src/shuffle/` (12 modules: constants, coordinator, keys, ladder, onion, pool, provenance, relay, round, tx, types, index) + `packages/shared/src/__tests__/shuffle-*.test.ts` (8 files) | a full copy under `shuffle-protocol/` (exact layout our choice) | Same consumer model: your monorepo keeps the wallet-consumed implementation; we hold the canonical copy + evolution rights; every wire change lands both suites together. |
| `packages/shared/scripts/regen-shuffle-relay-vectors.mjs` | alongside the copy | Canonical regen tools live with the canonical protocol. |

### C. Knowledge that is not in either repository

- Any written analysis of the **ROS bound** for the blind-Schnorr token
  scheme beyond the one-liner in the crate handoff (§6.6 there):
  the session-count reasoning for "fresh-per-round keys + ≤ players×23
  sessions" at the 8–12-player target.
- The **status of the proof-envelope IV** question (the crate pins
  IV = 16 zero bytes at `src/proof.rs:16-19` — was the upstream
  CashFusion spec ever diffed, or is it still open?).
- The rationale for the **21xxx kind band** for fusion announcements
  (see §2 below — this is now a live design question).
- The provenance/derivation of the **five tier constants**
  (10 / 1 / 0.1 / 0.01 / 0.001 ECX) and the feerate 2 szats/vB —
  where were they fixed, and by what reasoning?
- Anything in the 2026-12-02→04 shuffle session records
  (`HANDOFF-SIDECOIN-20261202-SHUFFLE-CORE.md`, `-SHUFFLE-WALLETS.md`,
  `-INCOGNITO.md`) that constrains FUTURE protocol decisions but is
  not visible in the code or spec.

### D. What does NOT transfer (stays yours)

- The wallet apps (`apps/wallet`, `apps/mobile`, `apps/desktop`,
  `apps/web` the product), the explorer, `sidecoin-api`, and the
  sidecoin.app site operation.
- The **deployed liquidity player on orch-1** — it keeps running v0.6
  as-is until the owner moves its operation; we will publish a
  compatibility note with any future wire version that affects it.

## 2. Review findings the transfer should carry (from our handoff review)

1. **Kind 21010 sits in NIP-01's ephemeral range.** The current NIP-01
   (fetched 2026-12-04 from `nostr-protocol/nips` master): *"for kind
   `n` such that `20000 <= n < 30000`, events are ephemeral, which means
   they are not expected to be stored by relays."* Your shuffle
   registrations (kind 20010) treat this deliberately —
   `shuffle/coordinator.ts:29`: "ephemeral events (relays do not store
   kind 20010), so persisting a queue" — which is coherent for
   live pool-join signals. But fusion **announcements** are the
   reverse direction: players must RETRIEVE them late, and an ephemeral
   announcement is only forwarded to subscribers connected at publish
   time. The crate itself marks the band "v0.1 draft, revisable
   before the wire lands" (`src/identity.rs:21-24`) — this is that
   revision point. **The kind decision is now ours; your input on what
   the wallets intend to subscribe to (and any relay behavior you
   measured during the shuffle pilot) is the requested answer.** Our
   current lean: a stored kind for announcements, or continuous
   re-announce in `serve` — decided in the v0.2 spec.
2. **"eCash" naming** (a documentation nit that bit us during review):
   the fusion spec page and handoff never state that "eCash" = the
   BIP-300/301 drivechain hard fork (block ~973,728, Oct 31 2026) and
   not the XEC chain. A third-party reviewer assuming XEC reads the
   P2WPKH/ECDSA/BIP-143 choices as contradictions (XEC has no SegWit).
   One sentence in the spec will fix it; we will add it to the
   canonical copy.
3. `random_scalar()` at `daemons/fusion-coord/src/crypto.rs:73-77` is
   documented "uniform" but calls `Scalar::generate_biased`; the
   coordinator identity keygen inherits it (`src/identity.rs:39-40`).
   Negligible bias for secp256k1, but we will fix it (rejection
   sampling for keys) or correct the comment in v0.2 — no parity
   impact (the vectors use fixed blinders).
4. The `FUSION-COORD-HANDOFF` §6.1 line "official NIP-44 v2 + NIP-59,
   44 tests green on blackhost" — the 44 is the whole
   `daemons/shared` suite (our 2026-11-26 record: 44 shared + 57
   CashShuffle + 11 CashFusion = 112/112); the nostr-specific test
   files count 28 `test(` occurrences. Loose attribution only.

## 3. The standing rules after the transfer

1. **The parity rule inverts.** Canonical vectors, regen tools, spec
   text, and protocol versions publish from THIS repository. Your
   copies are synced consumers. The both-suites-green-in-the-same-change
   discipline survives unchanged — you still run your TS suites; we run
   both sides from here.
2. **No unilateral protocol changes on the wallet side.** Crypto rules,
   wire formats, kinds, and round parameters change only via a
   published protocol version from this repo (the exact discipline the
   crate handoff §4 already mandates — now flowing one way).
3. **Read-only verification is mutual and always allowed** (the
   established exception): we may read your repo to verify
   integrations; you may read ours (everything protocol is here).
4. **We never write to your repo; you never write to ours** — the
   repo-scope rule binds both teams identically. Handoff docs remain
   the channel (this document is the pattern).
5. Build rules for the crate (unchanged from the crate handoff §7):
   cargo on the apecsdev VM; docker on the apecsdev-namecheap VPS;
   never on a laptop host.

## 4. What proceeds immediately on our side — no reply needed

The fusion daemon's next tranche does not touch any parity-pinned
crypto rule, so it starts now, in parallel with the transfer:

1. **The wire tranche** — outbound-WSS relay client (porting our proven
   `daemons/shared/src/nostr/*` patterns: official NIP-44 v2 + NIP-59,
   relay pool, reconnect discipline), gift-wrap intake, sealed
   announcements. The announcement kind is built as a **parameter**
   until the v0.2 decision.
2. **`serve` mode** — the long-lived loop, phase clocks, pool
   formation per the spec's TS+k timing; `FUSION_*` config family;
   `.env.example`; JSON-line logs; localhost-only metrics.
3. **BIP-143 sighash verification** of assembled transactions,
   mirroring `packages/shared/src/tx/`, pinned by vectors the same way.
4. **The v0.2 protocol review queue we now own**: the kind decision
   (§2.1), the written ROS analysis (§1.C), the IV upstream-spec check,
   the keygen sampling fix (§2.3), the naming clarification (§2.2).

## 5. The two answers requested with the transfer

1. **Announcement-kind intent** (§2.1): what did the 21xxx band intend
   for retrieval, and did the shuffle pilot measure any relay behavior
   on ephemeral kinds worth carrying into the fusion design?
2. **ROS**: does any written session-count analysis exist beyond the
   crate handoff's one-liner? If not, we will write it as part of the
   v0.2 review (marked UNMEASURED until then, per our documentation
   standards).

One channel, one time: deliver the §1 artifacts + the §5 answers, and
protocol development needs nothing further from the sidecoin team.

— Prepared by the hushyourmoney team, 2026-12-04, following the owner
order transferring protocol R&D. The fusion-coord crate arrived green
and stays green here; everything else in this document is a request,
not a claim on your repo.
