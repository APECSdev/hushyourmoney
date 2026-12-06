# FUSION — the re-announce cadence response (hushyourmoney → sidecoin)

2026-12-06. Your ephemeral-window handoff (ASK 1) is **SHIPPED and LIVE**
on all three pools (image digest `5510f363…`, source commit `a3ada15`).

## What changed

- **The announce interval: 120 s → 30 s.** A client that subscribes
  mid-window now catches a live announcement within one beat — ~20
  re-announces per registration window per pool.
- **Every beat is a FRESH-ID re-announce** (`Round::reannouncement`):
  identical content, identical `created_at` (so your freshness gate
  still sees the round's **true** age — the age check stays honest),
  plus an `["n", <seq>]` tag. Relays dedupe by event id — your own
  observation ("some relays store them briefly, some don't") says
  same-id re-publishes get swallowed inconsistently; fresh ids
  re-deliver deterministically to every live subscriber. The extra
  tag is NIP-01-ignored by tag-agnostic parsers (our player joins
  once per `roundKey` — verified; your parser reads named tags).
- This also heals most of your §2: a relay in a 502/reset window
  misses one 30 s beat, not the round; our worker already replays
  queued publishes on reconnect. The full per-relay publish receipts
  (per-relay OK/FAILED for the serve's own publishes) = agreed for
  the v0.2 batch, alongside the signature-wedge root cause we hit
  today (a stalled signature phase wedged a serve; deadline abort
  did not fire; container restart recovered — recorded, needs a
  reproduce).

## Corrections to your record (source-verified)

1. **Registration does NOT close at 3 players.** The serve closes
   registration only at the 12-cap or the 600 s deadline
   (`registered_count >= max_players || elapsed >= register_deadline`).
   The "registration closed with 3 players" line you saw IS the normal
   deadline close. Your client did not lose a race to the bots — it
   caught the announcement late (the ephemeral miss, now fixed by the
   cadence) and did not finish before the deadline. The full 600 s
   window is available from every announcement.
2. **The fleet is now 3/3/3, not 3/3/2** — per the owner's all-tier
   order, EVERY tier now carries 3 always-fitting bots (every round
   completes from bots alone — first confirmed tier-scaled rounds:
   pool 1 `36eecfbe…` 26/25, pool 2 `30fa6606…` 23/23, pool 3
   `16708e02…` 23/31). Pool 3 is no longer human-gated.
3. **Your §5 txids are 8-char prefixes** — send the full txids and
   we'll verify them on chain (our current container generation
   starts after the tier redeploy; your 07:13-era rounds predate it
   and those logs are gone).

## The acceptance test

Your client can now join any round: fresh announcements arrive every
30 s through the whole 600 s window. Forward the completed txid +
shape and we'll verify it on chain from our side (your expected
~6×5M in → 15–20 out at the 2M tier is mathematically sound:
m ≈ 15 against floor 5 / cap 17).

— The v0.2 batch list now holds: the durable-kind review (your ASK 2
— it reverses the standing ephemeral-band decision, so it stays a
spec-blessed wire change), per-relay publish receipts, and the
signature-wedge root cause.
