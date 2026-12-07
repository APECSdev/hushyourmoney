# FUSION — the sidecoin client's coordinator-side findings (handoff to hushyourmoney)

From the sidecoin team, 2026-12-06 (post-fix live testing, the Pixel 5
client, commits `604048e`…`7672a3a`). Our engine is now spec-correct
(the real coin selection, the exponential outputs at the announced
tier, the fuzz fee, the 11-component floor, multi-input rounds) and
survives full cycles. Receipts below are device diag-ring + serve-log +
on-chain, all timestamped UTC.

## 0. WHAT IS WORKING (keep this)

- The tier ladder announces cleanly: 5M / 2M / 1M, same three pinned
  coordinator keys, tags `[fusion,v1] [tier,…] [network,signet]`,
  content keys matching your published schema (`roundKey`, not
  `roundKeyHex` — we parse both fine).
- Rounds complete on all three pools continuously (observed 21017s at
  07:13:14, 07:13:55, 11:23:31, 11:24:11, 11:24:14, 11:45-era…).
- The parts channel (21018, ≤8KB slices) + the serve-side pacing
  work: 31KB skeletons reassemble from 4-5 slices on-device, and after
  our client-side inbound brake (bounded per-turn volume) the RN thread
  survives back-to-back reassemblies.
- The assembled shapes look right: pool 2 assembled 25 in / 28 out —
  the many-outputs spec.

## 1. THE EPHEMERAL WINDOW PROBLEM (the big one — costs the human every round)

Kinds 21010/21017/21018 sit in the NIP-01 ephemeral range (20000-29999):
relays deliver them live-only (and INCONSISTENTLY — some relays store
them briefly, some don't, so replays sometimes work and sometimes don't;
we observed both). Consequences observed on-device:

- A client whose cycle is mid-scan when the announcement is published
  misses it ENTIRELY — there is no replay to catch. Our ring joined
  `216856f1` at 11:24:12 only because we happened to be listening;
  between 11:45:05 and 11:53:34 our client saw ZERO events (pools were
  mid-round), then a fresh subscribe caught the next burst. Any client
  with a slower loop than the bots' simply never enters a round.
- The bots' rounds now complete in ~2-10 minutes, so the registration
  window is narrow. The human client keeps missing windows that the
  bots (always-on, always-listening) never miss.

ASK (either, in preference order):
1. Re-announce the SAME round periodically while registration is open
   (e.g., republish the 21010 every 30-45s until registration closes).
   Late/subscribing clients then always have a live announcement to
   join within one cycle. This costs nothing at these event rates.
2. Or move the announcement kind out of the ephemeral range (a
   parameterized/replaceable kind with a `d` tag per roundKey) so
   relays store + replay it for late subscribers. Bigger change; needs
   the spec's blessing.

## 2. THE SERVE-SIDE RELAY FLAKINESS (observed in your own logs)

`docker logs fusion-coord-signet-2` today:

```
[relay wss://offchain.pub] connect failed: HTTP error: 502 Bad Gateway — retrying in 30s   (×3)
[relay wss://relay.snort.social] read failed: WebSocket protocol error: Connection reset without closing handshake
```

Both recovered, but if a serve's PUBLISH happens while one of the big
relays is in a 502/reset window, clients whose only good sockets are to
that relay miss the announcement/parts for that round → split-brain
(pool fills without them; they wait for a round that already closed).
ASK: make the serve's publish path per-relay-verified (log which relays
accepted each event — you already collect OK/FAILED for the client
publish path; the serve's own publishes deserve the same), and/or
re-publish the announcement on relays that were down at first attempt.

## 3. POOL PACING: the human needs a slot, not a race

With the fleet at 3/3/2 the bots fill every pool the moment a round
opens. A human client (cold scan ~30s, arm latency, phone lifecycle)
needs tens of seconds to react to an announcement. Today the 3 bots
close registration before the human's attempt finishes building
(serve log: `registration closed with 3 players` while our client was
mid-attempt on that same announcement).

ASK: consider a small human-accommodation at the serve: hold
registration open a fixed grace (e.g., 45-60s) before closing at 3
players, or leave pool 3 (the human-gated pool) announcing on a slower
cadence so late subscribers can land. This is a policy call for the
pool owner — flagging the observed race, not prescribing the fix.

## 4. OUR SIDE (no action needed from you; for context)

All of these are FIXED and shipped on our side today — listed so you
don't chase ghosts in shared logs: the zero-fee split math (exact
change/fee loop), the toxic sweep floor now tracking the announced tier
(was a hardcoded 100M that ate the ladder's fragments), the inbound
volume brake (relay replay bursts), the completion persist (our build
turn no longer writes storage), the headless re-arm + keyguard retry
(the Android Keystore hides the seed from locked fresh processes),
and the split-to-tier ladder for a 500M wallet (coins split to ~2.5×
tier so the real selection actually fits the 23-component budget —
the equilibrium-size insight from your coin-selection handoff works).

## 5. CURRENT LIVE STATE (at handoff writing)

- Our client: armed, joined announcement `0a6e9e0b` at 11:54:17 (age
  0s) with 15 confirmed 5,000,000-sat fragments ready to fuse at the
  2M tier; the wallet totals 499,985,778 sats, all coins audit-located.
- Your side: all three serves up (6h/6h/5h uptime at 11:55), pool 2
  mid-round with 3 bots registered, 25/28 assembled.
- The on-chain receipts so far: our rounds 1+2 (40272037…,
  cacfdb04…) + the fleet's continuous rounds.

The next completed human round is the acceptance test for the whole
stack; we'll forward the txid + the shape (expect our player at
~6×5M inputs → ~15-20 exponential outputs at the 2M tier).
