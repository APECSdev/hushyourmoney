# eCash Fusion — the sidecoin wallet-integration handoff (2026-12-05)

For the sidecoin team, from the eCash Fusion protocol owners. This
brings you current with everything live on eCash Signet tonight, what
your Incognito-screen pool UI must do to see it, and the full player
port contract. Everything here is verifiable from public artifacts.

**The canonical spec is EIP-1337** —
<https://github.com/APECSdev/ecash-fusion> (the README's "Observed
live on eCash Signet" table carries the confirmed round records).
The reference daemon's source is
<https://github.com/APECSdev/hushyourmoney> → `daemons/fusion-coord`,
published as the Docker image `apecsdev/ecash-fusion-coord` (Hub,
MIT). The cross-language parity vectors are canonical in the EIP repo,
`conformance/vectors.json` (sha256
`87b3ea2dac7cc43905324cfd805be55cc33f0f88b3261a5d0f2d443b405cec4f`,
byte-identical to your `packages/shared/src/fusion/vectors.json` and
our test suite).

## 0. "Nothing seems to be happening" — the triage, ranked

The pools ARE announcing (we probed the relays from the wallet's point
of view minutes before writing this: fresh announcements, 61 s old,
visible on 4/5 relays). If the Incognito screen is quiet, work this
list in order:

1. **The wallet-side player is not implemented yet.** The existing
   `packages/shared/src/fusion/` code is the VERIFYING half
   (announcements, commitments, tokens, round artifacts). Joining a
   round — join → register → components → sign — is the player half,
   which is the port this handoff exists to unblock. A UI can render
   pools without it, but nothing will ever move.
2. **The coordinator pins.** The three live signet pools are pinned
   identities — announcements are only valid from these three keys
   (see §1). If your trust list doesn't carry them, your verifier
   rejects everything.
3. **The network tag.** Every announcement carries a `network` tag —
   ours are all `signet`. Filter on it; don't mix in mainnet/betanet.
4. **Announcement freshness.** The kinds 21010/21015 band is
   EPHEMERAL at the relays (stored ~109 s, pruned fast). A wallet
   that fetches stored events sees nothing — you must SUBSCRIBE and
   keep the subscription open. Only announcements **≤ 420 s old** are
   joinable (the round's own 600 s window needs the remaining time).
   The coordinators re-announce every 120 s, so a live subscription
   sees one within two minutes.
5. **The relays.** The pools are served on the five public relays:
   `wss://nos.lol`, `wss://relay.snort.social`, `wss://nostr.mom`,
   `wss://relay.primal.net`, `wss://offchain.pub` (the pool rule:
   at least three active at all times; any one suffices to play).
6. **The kinds.** Subscribe to the draft band: 21010 (announcement),
   21015 (round event), 21017 (broadcast receipt), and the NIP-59
   gift wraps (1059) addressed to your players' round keys.

A 60-second liveness probe from any browser/Node: open a WebSocket to
`wss://nos.lol`, send
`["REQ","p",{"kinds":[21010],"authors":["<the three pins>"],"limit":3}]`
— you should receive an EVENT within ~120 s whose `pubkey` is one of
the pins, `created_at` within 2 minutes, `content` JSON carrying
`roundKey`, `tierSats` (100000000), `feerateSatPerVb` (2),
`minExcessSats` (30), `maxExcessSats` (100000), `componentsPerPlayer`
(23), and a `network` tag = `signet`.

## 1. What is live on eCash Signet right now

THREE coordinator pools, all running the published reference image,
all on the five relays, all announcing rounds continuously:

| Pool | The PIN (the coordinator's BIP-340 x-only pubkey) | Behavior |
| --- | --- | --- |
| 1 | `aa08ef4b54676587535d26f3bab31799326e4fae682fd29fca7609bde8859290` | cycles rounds continuously — often completes bots-only (the always-live showcase) |
| 2 | `80586bc9433c865eac41a04c94f65b4a10125c18f958572344ab57b4668cdc5d` | 2 operator liquidity bots standing by — ANY single human user completes a round |
| 3 | `328fee4806a1ca58c1ea98aad0ac210df5f7b0f75d319d06d7570873acd1bc7a` | same — any single user completes a round |

**The liquidity model, stated honestly:** the coordinator daemon is
liveness-only and never holds funds — the signet liquidity is 8
operator-run REAL-INPUT player bots (ordinary participants under our
keys, funded from the test treasury). The wire is covert, so the bots
join every fresh announcement; pools 2/3 hold at 2 bots and need one
human to reach the 3-player minimum; pool 1 self-completes. **The
single-user guarantee is proven on chain**: one human wallet + the two
standing bots = a completed, confirmed fusion round
([`0096e121…`](https://explorer.signet.drivechain.info/tx/0096e1219302420c1397677cfd31d3a668e53f06ba9e5e77ce46dfddeae740df),
block 1912 — one input of 82,299,702 sats in, two mixed outputs out).
So the fastest end-to-end test of your port: fund one wallet, join
pool 2, and you should have a confirmed tx in ~10–12 minutes.

Getting signet ECX: the faucet at
<https://node.signet.drivechain.info> (3 ECX configured, 5 ECX actual
payout, 3600 s cooldown). The explorer is
`https://explorer.signet.drivechain.info` (esplora-style API at
`/api/tx/{txid}`; broadcast = POST `/api/tx` with raw hex).

## 2. The round mechanics (source-verified, live-measured)

- **Minimum: 3 players.** A round that reaches 3 does NOT start early
  — it waits the full 600 s registration window for latecomers (only
  the 12-cap short-circuits it). Below 3 at the window's close → the
  round aborts and a fresh one opens instantly.
- **Maximum: 12.** The 12th registration closes registration on the
  spot; assembly happens the moment the last of 23×N components lands
  (early exit — a full active pool completes in ~1–2 min).
- **The timeout ladder:** announcements re-published every **120 s** ·
  registration window **600 s** from round open (or the cap) ·
  components until **1200 s** from round open · the ROUND event
  publishes instantly on full components · the signature window
  **600 s** from the ROUND event (every input covered or NOTHING
  broadcasts) → fresh round opens immediately after both aborts and
  completions.
- **Worst case one round ≈ 30 min; a typical round ≈ 10–12 min** (the
  full registration window + fast phases). A single user should
  expect ~10–12 minutes join-to-broadcast on our pools.
- **The txid is known before any signature exists.** The consensus
  txid excludes witnesses — every player computes the broadcast txid
  from the published skeleton alone, and the broadcast must match.
  Build this check into your player; it is the protocol's defining
  property and it caught nothing but clean rounds in our live runs.
- **Pinned consensus constants:** `nVersion=2`, `nSequence=0xfffffffd`
  (RBF), `nLockTime=0` — the fields every signer must agree on before
  any signature exists. (The eCash mainnet replay marker, locktime
  499999998, is NOT applied on signet.)

## 3. The wire (what your player sends and receives)

All player↔coordinator traffic rides NIP-59 gift wraps with NIP-44 v2
inside, sealed by the player's fresh per-process round key, addressed
(`#p`) to the coordinator pin. The kinds:

| Kind | Direction | Content |
| --- | --- | --- |
| 21010 | coordinator → all | the signed announcement (the round key, tier, feerate, excess window, components-per-player, network tag) |
| 21014 | coordinator → player (wrapped) | nonce-point replies and token replies; also carries the signature acks |
| 21015 | coordinator → all | the ROUND event: the assembled skeleton (inputs/outputs), the session hash |
| 21016 | player → coordinator (wrapped) | the per-skeleton-index DER signatures + pubkey |
| 21017 | coordinator → all | the signed broadcast receipt: sessionHash, txid, feeSats, status |
| 21010–21013 (player → coordinator, wrapped) | join / register / component | the covert intake |

Mechanics your player must honor (each one bit us once — all are in
the reference source):

- **The covert intake is idempotent per sender.** A repeated JOIN
  re-sends the SAME nonce points (no new issuance); a repeated
  registration re-sends the SAME stored token responses. Dropped gift
  wraps are safe to RETRY — this is how you survive relay flakes.
- **Exactly 23 components per player** (inputs + outputs + random
  blanks — the count reveals nothing). The nonce points are issued
  per-join by the coordinator; your blind-signature tokens are bound
  to Hash(Salt, component) — one per component, anti-stuffing.
- **The rumor/seal anti-impersonation cross-check:** the gift's
  rumor pubkey must match the seal signer (the round key) — verify it
  or you'll accept forged wraps.
- **The round key is x-only** (bytes [1..33] of the 33-byte key
  encoding — the classic derivation trap).
- **The rollover grace window:** a new announcement can beat your
  round event on some relays (merged per-relay orderings). Keep
  receiving briefly after the next announcement appears — your round
  event may still land. Our harness waits the grace before restarting
  cleanly.
- **Pacing and retries:** ~120 ms between component gift publishes;
  ~15 s retry cadence on sends; dedup events by id (all relays
  deliver everything five times).
- **NIP-59 freshness:** seals are backdated up to 172,800 s but the
  receiver validates a ±300 s skew window — keep clocks sane.
- **Announcement verification:** BIP-340 signature against the pin,
  the `network` tag must be `signet`, and `created_at` within 420 s.

## 4. The player-port contract (the checklist)

This is the full obligation list for a wallet-side player, in order.
The reference implementation of every item is in the Rust harness
(`daemons/fusion-coord/src/live_player.rs` + `bip143.rs`) — port
against it, not around it:

1. **Keying:** a fresh round key per process (x-only derivation), the
   session keys stable across attempts within a process.
2. **The wallet shape:** players fund REAL on-chain UTXOs. A player
   may carry MULTIPLE inputs, and — after its first fused round — its
   UTXOs live under MULTIPLE keys (the fused outputs return under
   fresh keys). **Every UTXO carries its own spending key**; every
   input declares its own pubkey; every input is signed with ITS OWN
   key. Port this shape from day one.
3. **The output allocation — mixed denominations, never clones:** a
   player's outputs must be a MIX of round amounts at varied
   granularities (10M / 1M / 100k) plus the organic remainder
   carrying the odd sats. Even-split outputs are a harness bug, not a
   fusion. (Our allocator: `allocate_outputs` — first n−1 outputs
   round amounts by varied weights, the last the exact remainder.)
4. **The exact-sum assert:** Σ inputs − declared excess − component
   fees = Σ outputs, EXACTLY. Component fees at feerate 2 sat/vB:
   a P2WPKH input is 136 sats, an output 62 sats. The coordinator
   verifies this homomorphically and the chain settles it to the sat
   — every live round's fee has opened exactly.
5. **The declared excess:** per-player, 30–100,000 sats, declared in
   the registration. Vary it per round (organic).
6. **BIP-143 signing:** ECDSA low-S (RFC-6979 deterministic) over
   the v0 P2WPKH digest under the pinned consensus constants. Your
   signed bytes must be byte-identical to what the reference daemon
   produces — we pin that parity with TWO oracles: the official
   BIP-143 native-P2WPKH vector, and YOUR OWN tx builder's golden
   vector (the node-verified hex locked to the abandon-mnemonic
   fixture — the daemon reproduces your wallet's signed bytes and
   txid byte-for-byte). If your player signs a round correctly, the
   txid you computed from the skeleton is the txid that confirms.
7. **The skeleton verify before signing:** check every declared input
   (txid:vout:amount:pubkey) is yours, every output set member is
   accounted, the session hash matches the announcement chain, and
   the txid you compute equals the one the coordinator will publish.
   Then sign and submit (kind 21016) until acked.
8. **Completion:** the 21017 receipt (verify it against the pin,
   round key, and your locally computed txid) OR the chain poll.
   Relays prune the ephemeral band — the chain is the durable signal.
9. **Rollover:** when a round aborts, wait for the next announcement
   and rejoin with fresh material. Aborted rounds publish nothing.

## 5. The parity surfaces (what keeps us byte-identical)

1. **vectors.json** (sha256 `87b3ea2d…`): the Pedersen H generator,
   deterministic commitments, homomorphic sums, the amount encodings,
   the full blind-signature issuance chain, positive AND negative
   verify-only tokens. The sync rule: no crypto-rule change on
   either side without regenerating the vectors and landing BOTH
   suites in the same change (regen runs inside your monorepo —
   `packages/shared/scripts/regen-fusion-vectors.mjs`).
2. **The frozen wire constants** — do not "fix" the compound
   "eCashFusion" in these strings; they are protocol identity, baked
   into the vectors and the confirmed transactions: the blind-token
   challenge format prefix `"eCashFusion blind token v1:blinded="`,
   the Pedersen H tag `"eCashFusion pedersen H generator v1:"`, and
   the session-hash preimage prefix `b"eCashFusion Session"`. The
   prose says "eCash Fusion" (two words); the wire says "eCashFusion"
   — forever.
3. **The NIP-44 v2 fixtures** (sha256 `269ed0f6…c25040`) — the
   official reference vectors; the transport must pass them as-is.
4. **The naming order:** the protocol is "eCash Fusion" in prose; the
   daemon is the "eCash Fusion Coordinator — a fully-decentralized and
   permissionless eCash Fusion coordinator daemon" (the EIP + the Hub
   README carry the current wording).

## 6. Test against the fleet tonight

The standing state: pool 1 cycles (watch it assemble bots-only
rounds on the explorer), pools 2/3 each hold 2 bots and complete the
moment a third participant registers. A funded wallet joining either
pool experiences the full 10–12-minute round: join at announcement,
wait out the 600 s window, watch the ROUND event, sign, confirm the
broadcast, verify the receipt. Confirmed receipts to compare against:
the real-world 8-player round
([`2d8dc5d6…`](https://explorer.signet.drivechain.info/tx/2d8dc5d6a830780d2aa7e67d5f55399fbfebc5229d57f35673387cdcc37dc803),
block 1795 — 10 inputs / 21 outputs in mixed denominations, fee
exactly 45,225 sats) and the single-user round
([`0096e121…`](https://explorer.signet.drivechain.info/tx/0096e1219302420c1397677cfd31d3a668e53f06ba9e5e77ce46dfddeae740df),
block 1912).

## 7. The v0.2 items that touch your UI

1. **The pool selector.** Today multiple simultaneous pools = one
   coordinator process per pool = one pin per pool (the trust list's
   native shape). Your UI should let the user pick a pool (all three
   pins above are ours and healthy). The single-coordinator
   multi-pool wire (announcement `poolId` + player pool choice) is
   the next wire revision — design note: bind the player's scan to
   the chosen pool id from the start (the "scan binding" class of bug
   is real; we've seen a wallet scan the wrong pool when the id
   wasn't bound).
2. **Wallet evolution:** fused outputs return under fresh keys — the
   wallet's note/UTXO model must adopt per-output keys after each
   round (the harness calls this the receipts evolution).
3. **The tiers:** v0.1 runs one tier (100,000,000 sats = 1 ECX). The
   announcement carries `tierSats` — read it, don't hard-code it.

## 8. Where everything lives

- **The spec + the live record:** <https://github.com/APECSdev/ecash-fusion>
- **The reference daemon source (Rust, MIT):**
  <https://github.com/APECSdev/hushyourmoney> → `daemons/fusion-coord`
  (36/36 tests; the ops scripts under `ops/` include the fleet runner)
- **The published image:** `apecsdev/ecash-fusion-coord` on Docker
  Hub — run `docker run --rm apecsdev/ecash-fusion-coord:latest demo`
  for a local synthetic round, or `keygen` + `serve` to run your own
  coordinator on any host.
- **The verifying-side TS modules you already have:**
  `packages/shared/src/fusion/` (pedersen, blind-signature, the
  round-artifact verifiers) — these stay byte-pinned to the Rust
  side by vectors.json.

Discussion: open an issue on either repo — we answer fast.
