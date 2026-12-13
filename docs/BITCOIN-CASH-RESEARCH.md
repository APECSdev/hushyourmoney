<!-- docs/BITCOIN-CASH-RESEARCH.md -->

Title:
Hush Your Money: Introducing Shielded Stablecoin Payments for Bitcoin

Category:
Technical

Optional tags (verified against the forum's tag set — tags.json, 2026-11-27):
- applications
- bch-native
- contracts
- audits

--------------------------------------------------------------------------------

STATUS: READY TO POST (TEMP links) — the three mainnet lifecycle links are
TEMPORARY for the hackathon deadline; the permanent pool will replace them
(no verbiage changes in the meantime, per the user ruling). The permanent-pool
checklist + the verification ledger live in BITCOIN-CASH-RESEARCH-NOTES.md.
Everything below this line is the post.

**Hush Your Money (https://hushyourmoney.com) has delivered a NEW Unique Value Proposition (UVP) for Bitcoin with a BRAND NEW Shielded Stablecoin Payments protocol, tentatively titled "The Hush Protocol"**

### ParyonUSD (PUSD) — a CashToken stablecoin on Bitcoin Cash — running shielded.

### Mainnet Preview v0.

---

**PAYMENTS is the operative word.**

This is NOT a privacy pool like Tornado Cash, where you deposit and withdraw.
This IS a privacy pool like Zcash, where you send shielded payments to other
people — but with a stablecoin.

To our knowledge, as NATIVE private stablecoins, ONLY 2 OTHERS EXIST IN THE
WORLD:

- **USDCx on Aleo (Circle)** — "one of the first private, programmable,
  dollar-denominated stablecoins," backed 1:1 by USDC in Circle xReserve,
  live on mainnet (https://aleo.org/usdcx/)
- **Freedom Dollar (FUSD) on Zano** — *"A private stablecoin. Send dollars
  without anyone knowing how much, to whom, or when."*
  (https://freedomdollar.com)

(General-purpose protocols you can shield a stablecoin through also exist —
RAILGUN on EVM chains, Namada over IBC — but natively private stablecoins are
what this list counts.)

And now **PUSD on Bitcoin Cash**.

## The research is EXTENSIVE

The research behind this protocol is EXTENSIVE — six years of it — and perhaps
inappropriate to try and fit into a post.

It started at BCHDEVCON3 in 2020
(https://github.com/BCHDEVCON3/hush-your-money). Bitcoin.com pledged to
integrate the technology into their flagship wallet after the event — their
legal department intervened before launch (first-hand account; there was no
public news coverage). Since then: CashShuffle, CashFusion, coordinator-free
fusion over Nostr — and now this.

If you're inclined to LEARN how it all works, I would advise you to set your
favorite clanker(s) on stun and point them to:

**https://hushyourmoney.com/research**

If you click on ONE link, let it be:

**https://hushyourmoney.com/compare**

If you click on a 2ND link, please let it be our Nito Cash hackathon BUIDL —
and if you like what you see, VOTE for it:

**https://dorahacks.io/build/49513**

## See it LIVE ON MAINNET

If you want to see it LIVE ON MAINNET, then these are the links for you:

- **SHIELDING**: 627013caa09b2e42ae4229bbd15bc2f53561911d1ccb0e09d260af937c012403
  (https://explorer.selene.cash/tx/627013caa09b2e42ae4229bbd15bc2f53561911d1ccb0e09d260af937c012403?network=mainnet)
- **TRANSFER**: 4fda8a8b63ff2ef82cc1f5a9ad89bdcbbc86fec254e9c08bb1b874312f6b544f
  (https://explorer.selene.cash/tx/4fda8a8b63ff2ef82cc1f5a9ad89bdcbbc86fec254e9c08bb1b874312f6b544f?network=mainnet)
- **UNSHIELDING**: 998a04748b6db7845cd06ef37ab0a51c26b685c0a458a59f7700df873215734d
  (https://explorer.selene.cash/tx/998a04748b6db7845cd06ef37ab0a51c26b685c0a458a59f7700df873215734d?network=mainnet)

Every action is a single transaction, and every input was evaluated on the
BCH-2026 VM in both consensus and standard mode before broadcast. Fees are
BARE, ~1 sat/B; an action is ≈45 KB.

### Nito Cash is the FIRST implementation — TRY IT

**Nito Cash** (https://nito.cash) is the first wallet implementation, and it is
the easiest way to try shielded stablecoin payments on Bitcoin Cash:

1. **swap BCH for PUSD**,
2. **SHIELD your PUSD**,
3. **TRANSFER it to another Nito Cash wallet**.

Vote for the BLAZE Hackathon BUIDL while you're there:

**https://dorahacks.io/build/49513**

## DISCLAIMER

This is a PREVIEW V0 POOL
AND IT IS NOT SAFE!

Mainnet ONLY exists for your convenience, so that you can play with REAL
ParyonUSD, as there is no Chipnet version of this stablecoin.

Do not put value through it that you are not prepared to lose. The audit and
the full public ceremony (below) are still ahead of it.

## What is actually running (the short version)

- **A shielded pool with a payment action.** SHIELD in, TRANSFER onward,
  UNSHIELD out — arbitrary amounts, not fixed denominations.
- **The rules live INSIDE the verifier.** No separate covenant, no step fleet,
  no trusted server: every pool rule is enforced by a hook inside an
  independently reviewed on-chain Groth16 verifier program — **BLS12-381
  since the 2026-12-06 EF security warning ended BN254**: every deployed
  BN254 pool is superseded and none should receive value; the stack was fully
  migrated within one week (both proving ceremonies re-run — three slots each,
  Nito → Hush → the owner personally, entropies destroyed). Actions are
  signature-free; the wallet proves locally; the chain checks everything.
- **The circuit (generation 4, the multi-asset pool):** 216,868 constraints,
  2 public inputs. Poseidon(6) notes carry the full 256-bit category limbs,
  per-slot value conservation with the zero-flow relaxation, and **the fee
  lives inside the proof** — a BCH-sentinel note carves the miner fee
  in-circuit, so transfer-class actions carry no fee input UTXO at all. It
  proves the joinsplit AND the note-tree append, enforces distinct
  nullifiers, and ships a deposit path — new users enter against an EMPTY
  tree, with no bootstrap seed notes.
- **A real nullifier set, on-chain.** Every action carries two "walk" inputs
  that traverse a SHA256 sparse Merkle tree in Bitcoin Cash script; a spent
  nullifier is rejected at consensus.
- **Fees:** carved inside the proof on transfer-class actions (no fee input
  UTXO, no lock tx, no signature); ~1 sat/B on the signed deposit classes.
- **Gates under the current verifying key:** acceptance 28/28, extended red
  team 68/68 (0 accepted), funded liveness sweep 64/64 — then the five-class
  matrix confirmed on chipnet AND on mainnet with real PUSD (2026-12-12,
  conservation exact on every action). The first third-party
  wallet-integrated action set ran on the chipnet pool (the nito.cash
  client's four-action demo, self-funded, conservation exact — a second
  category live in the same vault, the multi-asset property demonstrated
  by an integrator), and its scan finding is now the documented
  integration rule: holdings are the live UTXO set at the H-locking,
  never the tip transaction's outputs.
- **The wallet's NOTES HANDLING is now complete — accepted on chain.** The
  note-delivery ENVELOPE revision (design v2: every action's three
  encrypted out-note packets ride the BCH-float input's scriptSig inside
  the action transaction itself — presence + shape enforced by the hook's
  M-env block, packet content never hashed, opaque; the circuit, the
  ceremony and the proving assets untouched — the witness is
  envelope-blind) is deployed as a second chipnet pool and passed the
  eight-leg acceptance: the five action classes, a seed-only receive BY
  SCAN in a fresh session, **the destructive-restore wipe** — the whole
  store wiped to zero, a seed-only restore brought EVERY note back
  (values and spend-state exact against the pre-wipe oracle) — and the
  cross-session resume. Delivery is atomic in the action transaction
  (zero reveal lag); recovery is seed-only by scan; the out-of-band
  note export is retired. The pool is the Nito wallet's chipnet default;
  every txid and block re-verified on chain by us.
- **It runs on BCH mainnet now:** the current generation's five-class matrix
  (DS → T → E → U → DE) is confirmed on mainnet with real PUSD; the earlier
  generations' mainnet records and the full generational history are on the
  research page.

One action, end to end — a single transaction, five inputs, signature-free:

```
 in0   fuel UTXO    sats ride here (fees) — the FT deposit, if any
 in1   fuel UTXO    sats ride here (fees)
 in2   state NFT    the pool state (noteRoot ‖ nullSetRoot)
 in3   walkA UTXO   inserts nf0 into the on-chain nullifier set
 in4   walkB UTXO   inserts nf1 into the on-chain nullifier set
 ────────────────────────────────────────────────────────────────
 out0  OP_RETURN    201-B carrier (nf0 nf1 cm0 cm1 cm2 newRoot pv sign)
 out1  state NFT    new state (newRoot ‖ finalNullRoot)
 out2  payout       UNSHIELD only — pv FT to the recipient
```

Every measurement, every transcript, and every finding we disclosed on the way
here lives at:

**https://hushyourmoney.com/research/shielded-pool**

### The second pool — the PQAI STARK pool (chipnet rehearsal live; mainnet on Q100)

Two pools by design — complementary offerings, never one replacing the other. The
post-quantum pool rests on hash-only assumptions: a STARK (no trusted setup, no
ceremony, no proving-key distribution of any kind) verified on chain by a 118-byte
engine, with deposit/withdrawal covenants and a 4-worker flush that computes 41
Poseidon2-Goldilocks compressions IN SCRIPT. Its **full dress rehearsal is
confirmed on public chipnet** (2026-12-10): genesis → 2×16 deposits → 2 flushes →
2 withdrawals against 2 ring roots, each withdrawal a real M1 STARK proof
(74,800 B) verified by consensus, conservation exact, every fee ≥ 1 sat/B.

Its **honest quantum level is adjudicated at ~64-bit** against a quantum adversary
(128-bit classical): the circulating ~85-bit figure was the BHT collision CEILING on
the 256-bit digests — an upper bound, not the level. The generation-2 **Q100 build**
is therefore DELIVERED AND GATED OFF-CHAIN: route 2 — ×2 domain-separated parallel
repetition plus every binding digest widened to a 320-bit SHA-256 composite
(~106.7-bit quantum, ~256-bit classical) — with prover steps 1–7 of the 10-step
build spec green (the width-12 Poseidon2 permutation, the 5-element digest family,
the width-25 M1 AIR, the Q128 configuration with the domain-separated challenger,
the ×2 emission through the lane-digested wire, the λ re-measure gate — measured
λ_IOP 128.06, λ^Q ≈ 106.7, no PoW bump — and step 7's model layer: the digest-32
regression byte-identical, the Q100 pair acceptance green on all four official
pair vectors, the honest cost 179,477 B/proof, the AIR-at-OOD divergence
root-caused to a one-line Pop width default). **ROW 8 — BOTH ACTION HALVES GREEN:**
the withdrawal pair plan (ONE R, FOUR SLOTS — the 4-tx A/B plan with the DS derived
at runtime from the thread token; THE RECEIPT CHAIN as the on-chain A=B binding
forcing two forgeries; the negative controls biting: the statement mix, proof A
twice; measured 273,336 B over 4 txs ≈ $0.68 at $250/BCH, cheaper than two
separate withdrawals at 358,954 B), the in-script width-12 Poseidon2-Goldilocks
(the 22 partial rounds as one OP_BEGIN/UNTIL loop over an rc blob — pinned
504/504 against the prover's own witness dumps), and the deposit side — the D
covenant at digest 40 (the 65-B commitment unchanged: the queue and depHash are
SHA-256 digests, only the inputs widened), the flush over SIX workers balanced at
7 compressions each (the live 8-compression worker measured 100.18% of the op
budget — over), the 73-case acceptance battery green (17 flushes / 272 deposits,
every root = the offline tree, the epoch-16 ring wraparound proven, the latent
ring-walk liveness bug found and fixed — the 32-B sibling splits would fail-closed
on real 40-B ring roots; all four pair vectors re-graded green post-fix).
Measured: deposit 675 B at ~5.8% of budget, flush 66.4 KB over 8 covenant inputs.
**ROW 10 — THE CHIPNET RE-REHEARSAL CONFIRMED ON PUBLIC CHIPNET (the generation-2
build live end-to-end): genesis (D + W born empty) → 32 deposits → 2 flushes (66,377 B
each, every root = the offline tree) → THE PAIR WITHDRAWAL — a fresh ds=0/ds=1 proof
pair against the real note and root, the 4-tx receipt-chain plan, 273,342 B, every input
VM-verified before broadcast, all four txs merkle-confirmed, the 65,000-sat payout
executed publicly — the first ×2 domain-separated withdrawal verified by a live network.**
**M1-N — MULTI-NOTE WITHDRAWALS (N = 2, 4) — COMPLETE AND LIVE ON CHIPNET
(built, gated, dry-green, and the real rehearsal CONFIRMED end-to-end):
the sequential-blocks M1N100Air (the sketch's one-hot interleaving rejected with cause
— the shipped layout keeps the 15-column periodic table untouched and the same 8
quotient chunks), the proofs at m1n2 106,746 B / m1n4 107,938 B with the exhaustive
mutation sweeps 75,776 + 172,032 cases 100% caught, the λ re-check (m1n2 λ_IOP 127.92
query-bound, m1n4 126.66 — the BHT 320-bit bound still binding at 106.67, so the
≥ 100-bit quantum posture holds for every M1-N shape), the engine fit (the death-censoring
discovery — the density-limited VM's op reading is censored at the budget; the
unlimited-VM true-op instrument + the sized pads buy the budget at ~799 op/B; both
grades green: 344,203 B / 360,147 B over 4 txs; the N=1 shapes byte-identical), and the
W covenant's N-insert branch (N chained SMT absence walks — the chain itself rejects a
duplicated key on chain; the pairwise NF checks; the battery green at N=2 and N=4; the
pair gates with the live W: 358,692 / 366,246 B), and THE DRIVER + THE REAL REHEARSAL
(the deposits-index bug found by the dry — the row-10 notes were degenerate; fixed, distinct this
time): a fresh N=2 pool (thread `cfe4c6b2…`, pool `c99e0809…`), genesis
`04f508869d5f7625c17dcf2b2ab8242adb0593374dd305f4585664204c8ec47f` @370869, 16 distinct
deposits @370872, the flush `41113e8a…` (66,577 B) @370874, then **the first N=2 domain-separated
post-quantum STARK withdrawal on a live network** — the m1n2 pair proved in 231 s, the 4-tx chain
`e8003246…` → `40c89922…` → `0e991696…` → `d08892ab…` (358,724 B + the fund), CONFIRMED @370887,
2 payouts of 65,000 sats executed publicly, the W N-insert advanced on chain with both nullifier
keys, the receipt chain complete — both proofs verified by the network.** ~64-bit describes
the zero-value testnet rehearsal pool ONLY — **mainnet ships on the Q100 build, on the
owner's go.** The record is at
**https://hushyourmoney.com/research/pqai**.

**The chipnet record since (2026-12-12/13, all confirmed):** the SELF-FUNDING fee
model landed — PHI = 210,000/note prepaid (payout = D − PHI; the withdrawal chain's
fees come out of the note's own prepaid fee, the balance returned as a proven change
output — net withdrawer cost = the miner fees exactly, no operator subsidy anywhere);
the k=3 fleet decision (8-deposit flush chunks; k=2 measured impossible on the
six-worker shape); and **THE SEVEN-TIER FLEET — the product shape, LIVE**: seven pools
at seven baked denominations on one driver, three tiers flush-proven with the per-tier
value dispatch visible on chain, and tier 5 (D=1M) running the full self-funding
lifecycle under the FLOAT anchor (the covenant enforces no genesis value floor — the
old N×D anchor would have permanently locked ~333 BCH at the mainnet ladder; the float
ruling, source-verified and dry-gated, removed it). The public queue is verifiable from
the two published lockings per tier alone — no server, no operator. **CHIPNET IS 100%
READY FOR THE NITO CASH WALLET**: the wallet-side foundation is delivered (the
nito.cash `apps/web/src/lib/pool/pqai/` lib — the registry with the genesis-verbatim
lockings, the public queue indicator, the note crypto family), the deposits are plain
covenant spends (no prover needed), and the named remaining gap is the S6 browser
prover (the wallet's withdrawal button), which is the Nito team's implementation lane.
The canonical fleet entry is the first pool in `pool-registry.json`; the full record is
in the pusd-shielded-pool PQAI docs (build-spec rows 12–15).

## What we disclosed on the way here

Honesty first — three drain-class findings were demonstrated against earlier
generations of this pool, all published:

- **R2-NULLIFIER-DOUBLING** — one note spent as both inputs; the honest prover
  itself produces the draining proof. Closed in the current generation:
  distinct-nullifier constraint + the on-chain nullifier set.
- **R3-FREE-NEWROOT** — the new Merkle root was a free witness input; two
  ordinary proofs could drain any pool. Closed in the current generation: the
  append is proven in-circuit.
- **F6 + the sibling hole** — the upstream verifier our first generation used
  was withdrawn by its author, and the old covenant never pinned its verifier
  input. Closed in the current generation: the rules moved inside an
  independently reviewed verifier, with nothing unpinned beside it.

The pools that ran before v3 were demo-grade. This one is a PREVIEW — see the
disclaimer above.

## The trusted setup — feedback wanted

Groth16 needs a circuit-specific trusted setup. Whoever holds the toxic waste
can forge proofs for that circuit — the setup IS the security boundary, not a
formality. One honest contributor is enough to make the key sound; every
additional contributor strengthens the social guarantee.

Where we are:

- Every pool before the current generation ran a disclosed single-party
  (1-of-1) demo setup.
- The current generation just ran a two-party mini-MPC — one contribution from
  the Nito Cash team, one from ours, both entropies unpublished — and the final
  key verifies against the public transcript. The Mainnet Preview v0 pool runs
  under that final verifying key.
- Phase 1 is the public Perpetual Powers-of-Tau transcript (`ppot_0080_18`),
  which transitively includes my own #0023_shomari_response.
- The production bar remains a full public multi-party ceremony: many
  contributors, a published transcript, and a verification recipe anyone can
  replay.

The Tornado Cash trusted setup drew
[1,114 contributions](https://web.archive.org/web/20220125175849/https://docs.tornado.cash/).
I'm all but certain that Bitcoin Cash can outdo that.

We are raising funds to run the ceremony properly — audits, ceremony prep, and
contributor tooling; the budget breakdown is on the campaign page:

**https://fundme.cash/campaign/180**

And we want your feedback on the design before we run it. Comment below:

1. Contributor UX — browser or CLI?
2. Scheduling and coordination — how do we maximize independent participation?
3. Transcript hosting and third-party verification tooling.
4. Contributor incentives.

## Related reading on this forum

- ECDH Stealth Addresses on Bitcoin Cash — Implementation & Code:
  https://bitcoincashresearch.org/t/1773
- 94 percent of all BCH transacted since July 2020 is now a descendant of a
  CashFusion transaction: https://bitcoincashresearch.org/t/752
- Is there interest in a Red Team analysis of CashFusion?:
  https://bitcoincashresearch.org/t/525

## Links

- The ONE link: **https://hushyourmoney.com/compare**
- Research hub: **https://hushyourmoney.com/research**
- The shielded-pool record: **https://hushyourmoney.com/research/shielded-pool**
- Ceremony: **https://hushyourmoney.com/ceremony**
- Nito Cash (first implementation): **https://nito.cash**
- Vote for the hackathon BUIDL: **https://dorahacks.io/build/49513**
- Campaign: **https://fundme.cash/campaign/180**
- Circuit + hook source: **https://github.com/APECSdev/pusd-shielded-pool**
- Site + registry: **https://github.com/APECSdev/hushyourmoney**

## Disclosure

- This is a PREVIEW V0 POOL and it is NOT SAFE — see the disclaimer above.
- No independent audit yet.
- The ceremony is pending: the current key is a two-party mini-MPC
  (demo-scale); production waits for the full public ceremony.
- Treat any PUSD you route through the Preview as disposable.

## 2027

2027 will be the year that Bitcoin Cash regains its TOP10 status,
not ONLY as the leading Layer 1 network,
but now as the leading private payments solution for EVERYONE!
