<!-- AGENTS.md -->

# AGENTS.md — Hush Your Money (the operational handoff — compacted 2026-12-14 on the owner's housekeeping order)

This file carries ONLY the current state, the standing orders, the live facts, and the landmines.
The FULL historical record — every session 2026-10-27 → 2026-12-14: all pool generations (BN254
era → BLS12-381 single-asset → multi-asset gen 4), both ceremony campaigns, every deployment
chain, every retired landmine — is archived VERBATIM at `docs/AGENTS-ARCHIVE-2026-12-14.md`.
The archive is the authority for anything not here; read it on demand (grep it), never load it
wholesale into context.

## Verification contract (unchanged, in force)
- State only facts verified by a file path, command output, or cited source. When a fact is not
  verified, output exactly: `CONFIDENCE: 0 — I need the following verified before I proceed:`
  followed by the missing items. No guessing; no "likely/probably/should/might/I think".
- Minimum diff; preserve behavior, comments, debug code, fallbacks, blank-line structure; 1:1
  logic parity on any refactor.
- Do not read large binary assets into context; verify via metadata (`ls -la`, `file`, checksums);
  OCR with `tesseract` when image content must be reviewed. Never upload binaries to third parties.
- Do not edit `/home/shomari/.pi/agent/AGENTS.md` unless the user explicitly names that path.

## Documentation standards (user directive)
- ALL work thoroughly documented — HushYourMoney.com is the technical reference for academics
  and third-party reviewers. Ample figures/diagrams (ASCII/Mermaid in repo docs, rendered on
  the site). Published technical claims satisfy the verification contract; unmeasured quantities
  are marked UNMEASURED, never estimated.

## Public-record discretion (user directive 2026-12-04)
- For the eCash Shuffle / eCashFusion protocol work (the `ecash-shuffle`/`ecash-fusion` EIP
  repos, the `daemons/fusion-coord` crate, the daemon family): public artifacts carry TECHNICAL
  FACTS ONLY — no internal decision attributions, no hosting/operational plans, no infrastructure
  notes. Applies to source, docs, commit messages, registry pages, and session records.

## The product — TWO pools, side by side, never a migration chain (user directive)
1. **Pool 1 — the BLS12-381 Groth16 multi-asset pool ("multi6", generation 4)**: ONE tree for ANY
   fungible CashToken + BCH (the category is private note data inside the commitment);
   per-category conservation enforced in-circuit (the proven anti-converter); the fee carved from
   the actor's own in-pool notes INSIDE the proof (transfers = signature-free 7-in/8-out, no fee
   input, no operator output); NO operator anywhere (the only mint = the one-time genesis NFT —
   no blanks, no vending, no guard). **LIVE ON MAINNET with real PUSD; live on chipnet (two
   pools: our deployed generation + Nito's ENVELOPE revision — design v2, the in-action
   note-delivery carrier: atomic delivery, seed-only recovery; the wallet's chipnet default,
   accepted end-to-end incl. the destructive-restore wipe).**
2. **Pool 2 — the PQAI STARK pool**: hash-only assumptions, NO trusted setup, fixed
   denominations; the flush = a permissionless paid public duty; withdrawals self-funding (the
   PHI release returns as a proven change output); the queue fully public. **LIVE ON CHIPNET as a
   seven-tier fleet.**
   - Naming (owner order): "PQAI" EVERYWHERE — formal name "PQAI STARK Pool"; the substance is
     post-quantum STARK; NO AI-component claims ("post-AI" = the era descriptor, Drake's coinage).
   - Measured: **~106.7-bit quantum / ~256-bit classical** (×2 domain-separated repetition +
     320-bit digests) — after WE self-published the honest ~85→~64 downgrade.
   - Disclosed trade-offs: fixed denominations; no shielded→shielded transfer (the Groth16 pool
     owns transfers); anonymity set grows in 8-deposit chunks; simulation extractability ASSUMED
     NOT PROVED (the #1 external-review item).

## Standing binding orders (permanent)
- Ceremony/MPC entropies NEVER published, committed, or written down — destroyed at use;
  transcripts + proving assets public; `zkey verify` chains re-verifiable by anyone.
- Repo scope: `hushyourmoney` + `pusd-shielded-pool` (the standing exception) + the AUTHORIZED
  nito.cash PQAI-wallet lane (the owner named the action). Any other repo/asset: explicit owner
  instruction only. Never a revert or push in a partner repo outside the authorized lane.
- Mainnet ONLY on the owner's GO; chipnet dress rehearsal mandatory before any mainnet class.
- One task = one commit + push. NEVER `git add -A` in the shared tree — name the files, verify
  the commit stat. Never silence a git add's stderr; add files in existence-verified order.
- Drafts NEVER in any repo — they live at `/Workspace/apecsdev/hush-drafts/` (outside every
  worktree). The owner personally publishes posts (bitcoincashresearch.org, Technical category).
- The fee/owner ruling (2026-12-09, permanent): NO operator key in any supply or liveness path;
  NO pool that can be cut off; nothing consumable per action; fees paid INSIDE the pool
  (proof-carved Groth16 / self-funded STARK). "I DO NOT GIVE A SHIT ABOUT WHAT IS THE FASTEST
  ROUTE — I ONLY WANT THE BEST ROUTE."
- Prove-first + an accurate dry-run before every broadcast; any change → redo the dry-run; every
  input VM-eval'd consensus + standard pre-broadcast; fee ≥ 1 sat/B.
- The EF-disclosure gate stands at any future curve move (prep proceeds; the final commitment
  waits for technical disclosure — the owner may waive by explicit call, as they did 2026-12-08).
- Explorer policy: Selene PRIMARY — `https://explorer.selene.cash/tx/<txid>?network=chipnet|mainnet`
  (re-probe 429s with backoff). imaginary.cash NEVER.
- NEVER a non-frozen pnpm install on this repo (drops the cheerio 1.0.0-rc.12 pin from the lockfile).
- NEVER build on this host (blackhost): site builds on the apecsdev VM; BLS/Q100/ceremony compute
  on the namecheap VPS. Never race two docker builds on the 7.8 GB VM.
- Nito's client is never described as "final approval" — integrations are "in flight"; their
  acceptance runs are theirs.
- The 2026-12-13 date discipline: prior AGENTS record dates (the "12-11"→"12-13" era) ran ahead
  of the verified clocks; the Hub timestamps + on-chain heights are the authorities on chronology.

## Live deployments (the facts to cite; "…" = prefix, the archive holds the full values)

### Mainnet multi6 (generation 4 — LIVE, real PUSD)
- category/anchor `4849888b607807b60b9d508de1867cbc4cbb92f0e88b8dba19e2faaac028eb3a` → mint
  `afcaae781c8562942b0905a218c6767ee401c27c67135cf7d20168f03a5004b9` (NFT-only, the minting
  capability dies in the conversion) → deploy
  `9fced795f1b32c9286e6d9f9c5f75d44666414dda9f3c5e25541564da8201077` @ h981075.
- Program 7,563 B sha `9cecfa3b…`; lockings: program `aa20154008aab5c4865d28ce5b89c13ce731716db055e440c50d7fa94ee51fb7e70a87`,
  walkA `aa20eca9ab0c1559…`, walkB `aa2068d780057459…`, H `aa2086d023ae02d8…`.
- Genesis state-NFT commitment `9748c184…` == chipnet's (category-independent by design).
- The six-action matrix (all confirmed): prep `1894cab8…` · DS 25 PUSD `8147867c0e72e0e2f799ae73f4c811fe7843f94fc5529f940f384f4f3ac6f88a` @h981076 ·
  T `99265788…` · T2 `6d6069d4…` · E (the in-proof fee carve, 7-in/8-out signature-free)
  `4f157147926a19483efdcf8081bc78eed5299c88bb8e224761346fb1ae1b2a2b` @h981083 · U (5 PUSD
  public payout) `3844a2a360250e2f0c01c8448b61658b8ea404f352873b728b27aee2b69954d8` @h981087 ·
  DE 10 PUSD `7d4ae7e2b3c72beadce8340ba078d97e5bca07421e4d096b605516621af695ee` @h981090
  (fee 61,000 — the Nito-review F1 finding, fixed + asserted in the op tool).
- Ledger: PUSD 100 = 70 wallet (65 reserve + 5 payout) + 30 pool (3 live notes); total fee burn
  **365,554 sats ≈ $0.77**; ≈ **$0.13 per action** (55–56 KB at ~1.07–1.08 sat/B, value-independent).
- Ops wallet `bitcoincash:qpe0y025eflhajlg6lqqqxj9ydy5p5tvluqu5npddt` — VPS
  `/root/bls-test/bls-wallet-mainnet.json` (600, never published); **sats-thin (71k plain) —
  further actions need a top-up (~94k/action class)**. State files under `/root/bls-test/` (VPS).

### Chipnet multi6
- category/anchor `7593befdbbd0afa5b8711d4169e1d41a00986ab59ee881d4590a79e56d9c021b`; deploy
  `d5e33ce2…` @h367758 (prep h367756; anchor+mint+deploy all at 367758); program locking
  `aa20509f…`; R 170 B `b9ddea23…`. The program is CATEGORY-DEPENDENT (the walks pin it):
  rebuild with `POOL_CATEGORY_DISPLAY=7593befd…`.
- The five-class matrix (all confirmed, fees ≥ 1 sat/B, every input VM-eval'd): DS `3c9d8560…` ·
  T `fe7420ff…` · E `7a38fae1…` · U `7e4ee58a…` · DE `7e7d82ca…`. Final: holdings 7,000 FT of
  the test asset `56f3a4e1…`, float 424,000 sats, 15 leaves.
- **multi2 = bench-only BY WIRE NECESSITY** (the M4 exact pin leaves zero sats for a miner fee on
  a standalone two-token action) — recorded in the design doc + registry.
- Multi-leg-per-category is covenant-legal: scans track a SET of holdings legs per category.

### Chipnet multi6 ENVELOPE revision (design v2 — NITO's deployment; the wallet's chipnet DEFAULT; accepted end-to-end)
- The in-action note-delivery envelope: the three out-note packets (NP02: epk 32 ‖ ct 168)
  ride the FLOAT input-6 scriptSig (present in EVERY class) as a 605-B payload — the 653-B
  unlocking = `4d5d02` (pushdata2) ‖ magic `NE02` ‖ ver `01` ‖ 3 packets ‖ the H-redeem push
  (a 6-B `OP_INPUTINDEX OP_6 NUMEQUAL IF DROP ENDIF` self-selector prefix + the deployed
  tail — the tokH input 7 executes it identically; the redeem embeds the category LE + sign
  byte). The hook's M-env block (+108 B: program 7,671 B sha `f8601793…`) pins presence +
  shape (header/magic/ver/total-size/redeem-tail); the packet CONTENT is never hashed —
  opaque, tamper dies at trial-decrypt. Circuit/ceremony/assets UNTOUCHED (zkey `f58b336d…`
  reused; the witness is envelope-blind); genesis commitment byte-identical `9748c184…`; walk
  scripts = the deployed generation's construction, category-pinned (walkA `aa20e0144cf3…`,
  walkB `aa20e7d68f83…` — read off the deploy; NOT the 7593befd pool's, the walks pin the
  category); program locking `aa205cdd…`; env H `aa20ef09ddba…`; design of record: pusd
  `MULTI6-ENVELOPE-CARRIER-DESIGN.md` (the owner's ruling: THE ONLY PATH).
- Deployed by Nito @ b372,625 (blocktime 2026-12-13 06:35 UTC): anchor/category
  `a7c68a3ced4e78bb62a847b1a26099e4b596f64f7b25574a8be6338b7c24c26b` → mint
  `2878b8678384b348c42ff048b2aaf363f7f4bdaabcb1c1f70b98e72adec4bddd` → deploy
  `a606d2be06bc371aeb7e0faec308d0550ebd0e73eafbc09162ce68b631a7ca34` (733 B; float 300,000 @
  deploy:6; NO holdings at genesis — the first DS spawned the category). Bench (both VM
  modes): 7 positive shapes + the 21 original gates + the 6-gate envelope battery (5
  shape/presence REJECTED, content swap ACCEPTED — the opacity window) · liveness 64/64
  (envelope op cost 0.5% of the float budget, 99.50% margin) · red team 73/73.
- THE EIGHT-LEG ACCEPTANCE (all CONFIRMED; every txid+block re-verified by us via
  chipnet.bch.ninja this session): DS 1,000 tPUSD `b7ac09c4…` @372651 · DE 500 `5e37bb89…`
  @372654 · T 130k `6c678998…` @372657 · E 300→wallet B `1233c076…` @372661 · U 300 public
  `b01f96ef…` @372665 · breceive (B seed-only in a FRESH session — RECEIVED BY SCAN, the E's
  packet trial-decrypted from the confirmed action tx) · THE DESTRUCTIVE WIPE (14,111 B → 0,
  real reload, seed-only restore — the scan returned EVERY note: 14 notes, values + spend-state
  exact vs the pre-wipe oracle, in-pool BCH 9,000, sealed re-formed) · bcheck (the received
  note resumed across the session break). The m6Outbox stayed EMPTY — delivery ATOMIC, the
  out-of-band export RETIRED. Client: nito.cash `5d848a8` → `dc77f94` → `21debdf` →
  `115504c` (139 files / 1,379 tests, 89.89% statements).
- THEIR ASKS: (1) review the M-env block vs our covenant expectations (their bench sources
  `pool-hook-multi6-env.mjs` + `envelope-multi6.mjs`, in the bench-multi6 mirror); (2) their
  mainnet envelope deployment is their stated next step (a fresh category, the same
  acceptance). The receipts: `docs/MULTI6-ENVELOPE-ACCEPTANCE-2026-12-15-NITO.md` (their doc
  date runs ahead of the clock — the on-chain facts are all 2026-12-13; the heights are the
  authority). The registry's env entry carries `walletProverCompatible: true`.

### Generation-3 pools (superseded from the product path per the owner's ruling; kept as live records)
- BLS12-381 single-asset MAINNET: category `49d9b3ee…`, deploy `1a379ddb…`, matrix
  `a3dfd7aa…`/`a84c299c…`/`3ed049e6…` @h980798, K=16 guard — **operator-pinned supply: retired
  from the product path (immortal, can never comply with the fee/owner ruling)**.
- BLS12-381 single-asset CHIPNET: category `56f3a4e1…`, matrix `2771bfc3…`/`213d5011…`/`42d2d655…`,
  K=64 guard — Nito dropped it from their product path; kept as a live record.
- The whole BN254 era (v3.1, v4h, pool5, the 11-20 pool, F6, the sibling hole, the R2/R3
  drains): superseded history — the archive + `pool-registry.json` (every entry carries the
  curve advisory) hold the records; the site carries the disclosures.

### PQAI chipnet (the STARK fleet)
- **The seven-tier float-anchor fleet** (all confirmed; D/W lockings are read OFF EACH POOL'S
  GENESIS TX — the authority, never re-derived): t1 `636538fe…` (10k) · t2 `892b248d…` (50k) ·
  t3 `1971f8d6…` (100k) · t4 `ecb1c823…` (500k) · t5 `ac413b37…` (1M) · t6 `8ff689cd…` (5M) ·
  t7 `8ca7a644…` (10M). Flush proofs t1 `c2c9efa5…` · t2 `d1e76c4f…` · t3 `31430597…`; t4/6/7
  deployed with zero deposits (the real mainnet state). Tier-5 full self-funding m1n2 lifecycle
  `a0213276…`/`bcdc76d0…`/`cd1f76fa…`/`ac97dbe6…` @371866 (fees 395,171 = 1.106 sat/B; the
  proven change 379,299 returned; W = 100k+8M−2M exact).
- Earlier rehearsal pools (all confirmed): sfk3 genesis `be8ead18…`, flushes `cc0b7df3…`/`3b2386ab…`,
  m1n2 chain `fdc72f4c…`/`a28eb951…`/`24935460…`/`195755b0…`; m1n2 pool thread `cfe4c6b2…` /
  pool `c99e0809…` / genesis `04f50886…` / flush `41113e8a…` / chain `e8003246…`/`40c89922…`/
  `0e991696…`/`d08892ab…`; row-10 gen-2 THREAD `c7381afe…` / POOL `81aadbb3…` / genesis
  `251f3c4a…` / flushes `f9259716…`/`afb7ec2f…` / the ×2-DS pair withdrawal
  `410d2a64…`/`99baa08c…`/`7926f722…`/`df7d5914…` (273,342 B — the first ×2-DS STARK
  withdrawal verified by a live network, as far as our record shows).
- Parameters: k=3 (BATCH 8), f=10k flat, PHI=210k flat, N=2 (the m1n2 pair), float anchors
  (100k — W = the live backing exactly; the old N×D anchor REMOVED: it would have locked
  333.2 BCH ≈ $83k at mainnet scale — never incurred); R 177 B. `tierCanWithdraw` = D > PHI
  (tiers 1–3 deposits-only; tier 4 CAN withdraw, fee-heavy ~44% — the chipnet-only band).
- **leafIndex = flushes_before × BATCH + queuePosition** — the position captured at deposit,
  verified against the public deposit chain (each deposit spends the previous deposit's
  outpoint; the covenant enforces the linked list).
- The mainnet ladder STAGED (NOT deployed): {10M·50M·100M·500M·1B·5B·10B sats} ≈
  {$25·$125·$250·$1,250·$2,500·$12,500·$25,000}; whole-fleet genesis capital ≈ 2.5M sats ≈
  $0.56; ships ONLY on the owner's GO (the fund-raise's close).
- Build state: the Q100 build spec ALL ROWS stamped done; M1-N (N=2 live / N=4 bench-proven);
  λ measured per shape. **S6 = the browser prover — the named NOT-BUILT item** (the Q100 Rust
  prover → WASM). Public tools: `queue-scan.mjs` + `fleet-scan.mjs` (chipnet100/).
- PQAI ops wallet `bchtest:qz8fagkvqmqzhl5u4l6m4hjxhrjrmjfvsgrtrzpjz9` (~4.9M sats); the
  chipnet PoW faucet: chipnet.bch.ninja, 200k sats/claim, **sats as a STRING**, ~1 s/claim.

### Proving assets + ceremonies (public, pinned)
- multi6 release `role2-proving-assets-multi6-bls12381-v1` (APECSdev/pusd-shielded-pool):
  zkey `f58b336d361bcf6fcf0c015bb9b7acfbce0704ce88590aa174ea72c56b59b59e` (149,842,507 B) ·
  wasm `8efdc1e0…` (2,310,864 B) · VK `2dead7eea8c35724dc8cbaf4e2fc155b5103c862b00846820ca396a1676fa590`
  (nPublic 2) · fixtures `0c7a9a6d…` · SHA256SUMS. ~7.7 s/action under the final chain.
- Circuit `pool-multi6_bls12381.circom` — 216,868 constraints, FROZEN (sha `e37d1f66…`; r1cs
  `cdf21e18…`); the 242-B packed actionHash preimage; the 210-B wire carrier (newRoot OFF-WIRE —
  the 223-B standard limit is TRANSACTION-TOTAL).
- The multi6 zkey ceremony: 3 slots (Nito `5739aded…` → Hush `6b20838e…` → the OWNER PERSONALLY
  `408978bb…`), all verified in-chain, entropies destroyed; phase-1 = the reused pot18 PoT
  transcript (`pot18_bls_final.ptau`, sha `c97b737b…`, the 2026-12-07 3-slot chain). Nito's
  mirror prover.nito.cash byte-verified.
- gen-3 assets (superseded): release `role2-proving-assets-bls12381-v1` (zkey `757882be…`, wasm
  `369ae198…`, VK `c30cf2f0…`). The BN254-era assets: history — the archive.
- PQAI: NO proving assets by design (no trusted setup).

## Hosts + key paths
- **blackhost (THIS host)**: repo edits, commits, live probes only. NEVER build here. No Flux
  owner credential exists here (releases are push-and-wait; the owner dashboard at
  cloud.runonflux.io is the nudge when the queue stalls).
- **apecsdev VM** (`ssh apecsdev` = 127.0.0.1:2222, user apecs): SITE BUILDS (the single unraced
  docker build); the PQAI/Q100 prover worktree `~/zkb/groth16_cashscript/research/pq-pool/`; the
  chipnet drivers (chipnet-pqai100.mjs etc.); the fleet runs; the ceremony archive `~/bls-ceremony/`;
  the parked v4h state `~/cov/role2-pool4-state.mainnet-v4h.json`.
- **apecsdev-namecheap VPS** (root@, 8c/11 GB): ALL BLS12-381/ceremony/multi6 compute
  (`/root/bls-test/`); the q100-engine mirror; the fusion-image build/push host.
- **orch-1**: the three fusion-coordinator pools (containers, the published image) — operational
  parameters in the private channel per the discretion rule.
- **runner (LunaNode)**: the historical bench host — superseded; the archive holds its state.
- Wallets/secrets: `/Workspace/apecsdev/.secrets/` (this host) + `apecsdev:~/.secrets/` + the
  VPS `/root/bls-test/` — locations only, NEVER in any repo; testnet/dev-grade keys outside repos.

## The Nito Cash relationship
- Their lane: the chipnet browser acceptance IS DONE — the eight-leg pass on their ENVELOPE
  pool (the Notes handling complete: breceive/wipe/bcheck; the m6Outbox retired; the registry's
  env entry carries `walletProverCompatible: true`); remaining: the funded-mainnet acceptance
  (their timing — "nothing on mainnet until next week at the earliest", 2026-12-12) + their
  mainnet ENVELOPE deployment (their stated next step); their multi6 scan is pre-proven (all
  six mainnet roots reproduced from the published carriers alone — 68/68 live chain checks,
  APPROVED for planning).
- OUR authorized lane (nito.cash, the PQAI wallet): **Phase 1 SHIPPED** (`4c23929`:
  `apps/web/src/lib/pool/pqai/` — registry.js / queue.js / hash.js / README.md) → their review
  received + answered (their F0/F1/F2 all real, all ours; the F1/F2/C4 patches landed
  nito.cash `e44a5f2`, F2 verified live; the response docs
  `docs/PQAI-PHASE1-REVIEW-2026-12-14-NITO.md` + `-RESPONSE-2026-12-14.md`). **STANDING RULE:
  every future PQAI tranche in nito.cash lands WITH its specs in the same commit.**
- Next: Phase 2 = the deposit flow (NO prover needed — a plain 763-B covenant spend); Phase 3 =
  the S6 browser prover (**until S6 ships, the wallet must NOT offer a withdrawal button**).
- Handoff-doc protocol: findings about their code = HANDOFF DOCS in OUR repo, never commits in
  theirs (outside the authorized lane).

## The landmine register (the ones that still bite)
1. **Node `Buffer` + libauth = in-place corruption** (`Buffer.slice()` = a view) — pass ONLY
   plain `Uint8Array` into the VM.
2. `OP_SIZE` is NON-POPping on BCH-2026; introspection ops pop their index; `debug().ip` = byte
   offset; `binToHex` never `.toString('hex')` (comma-decimal on Uint8Array); `hash256` = DOUBLE;
   `outpointTransactionHash` = display order.
3. Electrum: scripthash = SINGLE sha256 byte-reversed; `listunspent` hides tokens unless the
   STRING `'include_tokens'`; `get_merkle` = the 1-ARG form (a height hint of 0 means block 0);
   frames buffer on newlines; probe TLS ports with TLS (plaintext at a TLS port is silence, not
   an outage); the scripthash history is the resilient path when get_merkle/Selene flake.
4. Sign AFTER output overrides (the sighash covers outputs); P2PKH unlock = the push opcode
   LEADS; token spends need token data in the sighash (code 16).
5. Minimal-push standardness (PUSHDATA1/2 size-aware); VM numbers are SIGNED-minimal (raw header
   bytes via `NUM2BIN(2)+SPLIT`).
6. Dust floors: token-bearing outputs ≥ 1,000 sats (the multi6 payout floor).
7. Groth16 proving is RANDOMIZED PER RUN — a dry-run's txid ≠ the broadcast txid; only
   signature-free actions are deterministic. The witness path: `wtns calculate` FIRST, then the
   4-arg prove; the `-e "value"` space form is rejected (rc 99) — equals-form or the interactive
   stdin pipe.
8. ssh: detached jobs need script files (the trailing-`&` + cwd traps); kill by exact PID
   (`pgrep -f` self-matches); poll LOGS, not process lists; ssh-timeout'd processes SURVIVE.
9. `JSON.parse` f64-rounds integers > 2^53 — compare big numbers via bytes/strings.
10. The density-limited VM's op reading is DEATH-CENSORED — true ops on the unlimited VMs
    (`densityControlBaseLength: 1e9`).
11. `s.emit(0x61)` pushes the number 97, NOT OP_NOP — markers via `s.emit('NOP')`.
12. Covenant lockings PIN their successors — read lockings off the chain (the genesis tx), never
    re-derive from small params; the printed `locking` line in build tools is often sha-OF-the-
    locking, not the locking.
13. `pushesFor`/transaction.mjs embed the ON-DISK STOCK blob — pool harnesses use
    `prove(fx)` + `txPushes(w, hookedBlob)`.
14. Docker: raced builds poison the image on the 7.8 GB VM; a failed `-v` mount of a nonexistent
    file makes docker create a ROOT-owned dir; the yarn layer needs `--network=host` (+ the
    `--add-host` GitHub pins on blackhost's daemon — the VM needs none).
15. ESM ignores `NODE_PATH` — probe scripts go INSIDE node_modules; the op tools need
    BigInt/string-safe JSON state handling.
16. The category must never be typed from memory — read it from the state file or the chain (a
    fabricated category tail was caught by the build's program-sha pin).
17. The deposits-index class: derivation indices come from the live count (`S.notes.length + j`),
    not a pre-push length; the duplicate-note class is caught exactly at the W's pairwise
    distinctness.
18. Fulcrum flakes mid-session: probe candidates before edits; `bch.soul-dev.com` has held.
19. The `.full` op record's outNotes carry NO index (derive from appendIndex); the op tool's
    state flag is `--state-out` (the `--state` clobber incident).

## Release pipeline (the site — the standing recipe)
1. SFC check: throwaway `node:22-slim` + `@vue/compiler-sfc@3.5.13` from a SCRIPT FILE (the
   inline-quoting hell); never mount a nonexistent host file into the container.
2. rsync → the apecsdev VM; single unraced `docker build --network=host` with a BUILD_MARKER
   cache-bust (yarn layers cached when package.json is unchanged).
3. VM smoke: routes 200 + every marker ×1 + stale strings ×0 (SSR-grep, mind HTML-escaped
   apostrophes).
4. Push `nyusternie/hushyourmoney:latest`; verify the Hub digest + `last_updated`.
5. Recreate `hush-local` on 127.0.0.1:3100 (`docker rm -f` FIRST — a running container keeps
   its creation image).
6. FLUX: queue-pending by default; do NOT declare live until the live pages carry the markers.
   App facts: `hushyourmoney`, owner `1JmYudcWEfTPNURBQZ2vDaxMKwNNVnexxR`, 3 instances,
   ports 31337→3000, `:latest` tag.
- **Current site state**: at the 2026-12-13 session start live was FOUND to be the `c96d98d2`
  build (the 12-12 PQAI image rolled UNRECORDED — live `/research/pqai` 200 @ 145,007 B, live
  shielded-pool 257,962 B with the integrator record; the prior "live == 88feeddc" line was
  stale). THIS SESSION shipped source `a3654e1` as image **`1183a4f1f118`** (digest
  `sha256:1183a4f1f1187a9d25f089daa94c44b9dcc076dd8e262b48a2d2e12900714002`, Hub `last_updated`
  2026-12-13T08:58:18Z) — the multi6 ENVELOPE acceptance on `/research/shielded-pool`:
  266,108 B, every new marker SSR-verified (the design-v2 RESULTS row, the eight-leg RESULTS
  row, the env-pool card, every txid), regression markers intact, stale 0; 9 routes 200,
  redirects + sitemap (21 locs) + `/api/wallet` green; `hush-local` :3100 refreshed
  byte-identical. **FLUX LIVE (the queue drained on its own — no dashboard action)**: live
  `/research/shielded-pool` = 266,108 B **byte-identical to the smoke (md5 `0ef7d720…`)** with
  every envelope marker verified (the design-v2 row, the eight-leg row, the env-pool card, every
  txid) + regressions intact; live `/` 200, live `/research/pqai` 200 @ 145,007 B, retired 301s
  intact. live == source == image `1183a4f1f118`.

## Repo identity + plumbing (the durable facts)
- Path `/Workspace/apecsdev/hushyourmoney`; remote `git@github.com:APECSdev/hushyourmoney.git`,
  branch `master`. Nuxt 3 in `web/`, container serves port 3000, title
  "Hush Your Money — Spend Privately. Fearlessly!". Live: `https://hushyourmoney.com` +
  `https://hushyourmoney.app.runonflux.io`. DNS: Cloudflare (`javier`/`lina.ns.cloudflare.com`);
  Cloudflare OWNS /robots.txt at the edge (the managed content-signals policy — the origin file
  is shadowed).
- NO `bchn.fullstack.cash`, NO `PSF_JWT_AUTH_TOKEN` (retired). Broadcast path:
  `POST {psfApiUrl}/v6/fulcrum/tx/broadcast` (`https://bch.fullstack.cash` default;
  `NUXT_PUBLIC_PSF_API_URL` override). bch-js = local crypto only. Electrum proxy:
  `web/server/api/electrum.post.ts` over `electrum-cash@3.2.0`.
- Retired routes 301 via nuxt.config routeRules (`/token`, `/compare`-era stubs, `/toolbox`,
  `/spec` → `/research/coinjoin`, `/research/nostr-fusion` → `/research/cashfusion`, etc.).
- `pool-registry.json` = the published registry (gen-4 mainnet FIRST; every historical entry
  carries the curve advisory). `docs/BITCOIN-CASH-RESEARCH.md` = the research record.
- The exception repo `/Workspace/apecsdev/pusd-shielded-pool`: `bench-multi6/` (the gates +
  reports), `bls12-381/` (the tooling/fixtures/params + op-tooling), `circuits/` (the frozen
  sources), `pqai-chipnet/` (the drivers, the fleet tools, the Q100 engine mirror, the design
  docs + the soundness write-up), `MULTI6-COVENANT-PORT-DESIGN.md`,
  `MULTI6-ENVELOPE-CARRIER-DESIGN.md` (design v2 — deployed + accepted).

## Current missions (the order, as of 2026-12-14)
1. **The publication** (the owner's lane): the drafts at `/Workspace/apecsdev/hush-drafts/` —
   `death-of-cashfusion-tornado-post-draft.md` (v0.5, the corrections applied) +
   `topic2666-deprecation-reply-draft.md` (the `<NEW POST LINK>` placeholder). On publish → fill
   the URL → answer Anzus_GemWallet's post #2 → deprecate topic 2666.
2. **The crowdfunding campaign** (the owner's lane): lands at `https://hushyourmoney.com/ceremony`
   "within a day or two" (as of 2026-12-13) — the post's VII CTA links the page; flip the
   campaign line's tense when it's live.
3. **PQAI wallet Phase 2** — the deposit flow (covenant-arg port, the note vault, the tier
   picker + queue indicators); then **Phase 3 = S6** (the browser prover). Specs land WITH every
   tranche.
4. **The STARK fleet mainnet** on the owner's GO (staged; the fund-raise is another team's lane
   — our deliverable is the honest cost picture only: ~$0.56 genesis, recoverable deposit
   capital, fees the net cost).
5. **The Nito follow-ups**: review their envelope M-env block vs our covenant expectations
   (their ask #1) + support their mainnet ENVELOPE deployment + the funded-mainnet acceptance
   (theirs; the chipnet browser acceptance is DONE — the eight-leg pass on their env pool).
6. **Pending owner decisions**: the untracked `circuits/poseidon_bls12381_constants.json` (pusd);
   the 182-PUSD v4h recovery (PARKED — the Nov-29 state sits at
   `~/cov/role2-pool4-state.mainnet-v4h.json` on the VM, ~82 recoverable / ~95 permanently dead);
   the `/ecash-fusion` site page GO.
   (RESOLVED 2026-12-14, the owner's call: the stray `script.mjs` — DELETED; verified first as a
   byte-identical duplicate of the committed `pusd-shielded-pool/bls12-381/verifier-build/script.mjs`,
   with the blob also preserved in pushed history at `d81e867`. The working tree is now fully clean.)
   (RESOLVED 2026-12-13, this session: the live `/research/pqai` marker check — the `c96d98d2` build
   IS live: `/research/pqai` 200 @ 145,007 B with the fleet markers; that page is current.)
