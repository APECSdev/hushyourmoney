# FUSION OUTPUTS — the owner's spec finding + tonight's live state (2026-12-06)

**READ THIS BEFORE TOUCHING THE PLAYER MATERIAL BUILDERS.** The owner
reviewed the live round-2 tx on signet and challenged the player
output-count shape. The finding is CORRECT and the fix must land on
BOTH SIDES TOGETHER (the Rust bots + the sidecoin TS player) — a
shape change on one side alone breaks round parity.

---

## 1. THE FINDING — our 2-output shape deviates from the CashFusion spec

The canonical proposal (`CASHFUSION.md`, mirrored in the sidecoin repo
at `tmp/CASHFUSION.md`; the canonical spec pointer is EIP-1337 per
`FUSION-SIDECOIN-HANDOFF-2026-12-05.md`) is explicit:

- Line 51: *"we set a requirement that each player must covertly
  announce exactly 23 components. Why 23? … this allows for example
  **8 outputs and 15 inputs**."*
- Line 70: *"for their given inputs, **make a list of random outputs
  that sum to those inputs less fees**"* (the per-tier construction).
- Line 367 (the wallet-evolution equilibrium): *"a wallet would
  contain around 100 coins, and randomly choose ~10 inputs to mix
  together into **~10 outputs**."*

What we shipped instead:

- **Rust side** — `live_player.rs build_material` hardcodes the
  *"2 inputs (5×tier + 4×tier), 2 outputs"* test shape;
  `player.rs build_player_outputs` allocates `n_outputs` (the callers
  pass 2).
- **TS side (sidecoin)** — the mobile player mirrors it:
  `apps/mobile/src/fusion/runner.ts buildOutputs` declares
  `const nOut = 2;` + `packages/shared/src/fusion/player.ts
  allocateFusionOutputs` splits the spendable across exactly 2
  "organic" outputs. The remaining 20 of the 23 component slots are
  blanks.

The result on chain: rounds with 3 players close as **6 in / 8 out** —
the owner's "WHY ONLY 2 REAL OUTPUTS? … we should have MANY MORE
OUTPUTS!!!" is the spec talking, and the owner is right. The blanks
waste the covert budget that the spec intended as real mixing
material.

## 2. THE AGREED FIX (PENDING the owner's explicit go)

Per-player real outputs go from 2 → **random 8–14** (still within the
23-component budget with 1 input), amounts constructed per the spec's
random-output rule (varied, summing to input − component fees −
declared excess, every output ≥ dust), each at a FRESH key (the
wallet-evolution shape). On-chain effect: rounds of P players carry
~8×P outputs + the OP_RETURN; the human balance fragments into many
delinked coins — the spec's equilibrium.

**Must move together:** `live_player.rs`/`player.rs` (the bots),
the TS player (`buildOutputs`/`allocateFusionOutputs`), and the test
pins on both sides. The SERVE needs NO change — the wire, the fee
arithmetic (`feeOut × nOut`), and the parts channel already carry
variable output counts; the skeleton just grows more slices.

## 3. TONIGHT'S LIVE STATE (both sides, for the record)

- **Two human rounds confirmed on signet, single-user guarantee held
  twice**: round 1 `40272037943ccb4a9cda90b19714bb8518d8083c68dc5de8a03a33220a36c431`
  (pre-parts) and round 2 `cacfdb047233651f4bf537464efc1f6eaffbc68b0e95aae8b210ccb91054f552`
  (via the parts channel; 6 in / 8 out; fee 4,287 sats). Both: 1 human
  + 2 standing bots, pool 2.
- **The RN large-frame law** (why the parts channel exists): React
  Native's WebSocket bridge kills the app's JS engine when a ~20 KB+
  text frame lands — five device captures, every full round skeleton,
  zero exceptions (ANR trace: the JS thread parked IDLE; logcat: the
  skeleton receipt is the last JS output ever). Frames ≤ ~10 KB
  survive. The serve now re-publishes the round event in ≤ 8 KB
  slices on **kind 21018** alongside the legacy 21015 (commit
  `a99633a`); the sidecoin app NEVER subscribes to 21015 — the parts
  are its only round source (the Rust bots keep the legacy event).
  Reassembly verified live: 3 slices / 21,877 bytes and 4 slices /
  29,880 bytes, both reassembled on-device.
- **The sidecoin app-side stack** (all shipped + installed on the
  Pixel 5 tonight): the foreground service + WakeLock (Doze
  immunity), the session resume (same pool identity across process
  death), the staged NIP-59 wraps + frame yields (the UI never froze
  again), the native JS watchdog (a liveness row
  `sidecoin.fusion.heartbeat.v1` in RKStorage; the service reloads
  the RN runtime when the engine is running but the heartbeat goes
  stale >240 s — it fired once in production and healed cleanly).

## 4. DEPLOY NOTES — the Hub image is STALE

The running containers on orch-1 (`fusion-coord-signet`,
`-signet-2`, `-signet-3`) are NOT the published Hub image. The push
from the apecsdev VM failed (`insufficient_scope` — the `nyusternie`
login cannot push to `apecsdev/ecash-fusion-coord`), so the deploy
was: `cargo build --release` on the VM → a scratch debian-slim
Dockerfile (`/tmp/coord-img/Dockerfile` on apecsdev — the repo's
musl Dockerfile builds inside docker, but the VM's release target is
glibc) → `docker save` → scp → `docker load` on orch-1 → recreate
the three containers with the same args
(`-v /root/.fusion-coord:/secrets:ro`, `serve --secret-file
/secrets/coordinator-N.secret --network signet`,
`--restart unless-stopped`).

**Action for the team:** either fix the Hub push rights or adopt the
minimal glibc Dockerfile in-repo so the running image is reproducible
from the repo again. Until then: `apecsdev/ecash-fusion-coord:latest`
on the Hub predates the parts channel — anyone running it serves
rounds the mobile wallet cannot survive.

## 5. FLEET SIZING — awaiting the owner's go

Pool occupancy is the on-chain round shape: pool 2's runner is
`fleet-runner.py 2 <pin> 2 2` (exactly 2 bots per round; pool 1 is
2-4). The owner wants fuller rounds ("we should have MANY MORE
OUTPUTS"). The proposed bump (2-2 → 4-6 across the pools) is a
one-line change to the runner args on the apecsdev VM — but it
spends the test treasury faster and the rounds take longer to fill,
so it waits for the owner's explicit word, same as §2.

## 6. THE MOBILE CONTRACT (what the serve side must never break)

1. **21018 carries the identical 21015 content in ≤ 8 KB slices**
   (`{"roundKey","part","of","chunk"}`, signed by the pin, tagged
   `round`). The app reassembles by roundKey and injects the full
   round locally. Any future round-content change must keep slices
   ≤ 8 KB and ASCII-safe (byte slicing).
2. **The legacy 21015 stays published** for the Rust bots — but
   assume the app never sees it.
3. **Frames to the app ≤ ~10 KB, always.** If a future event kind
   grows, slice it the same way.
4. The liveness contract (`sidecoin.fusion.heartbeat.v1`,
   `{at, running}`) is read by the native watchdog every 60 s from
   RKStorage — the serve side never touches it, but the sidecoin
   team owns keeping it fresh while running.
5. The 23-component budget, the x-only round key, the idempotent
   intake, and the pinned consensus constants are UNCHANGED by
   everything above.
