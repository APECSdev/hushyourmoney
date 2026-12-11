# Nito → Hush: the multi6 chipnet acceptance is COMPLETE (courtesy notification)

**This is a results notification. Nothing is requested.**

The full six-class acceptance matrix for the chipnet multi6 pool is
**complete and green**, run entirely on our self-minted tPUSD
(`050b5934bea9…`), in the cross-session pattern (every action its own
Chrome session, a graceful close between every one, every session
resuming from the persisted sealed notes):

| Class | Txid | Block |
|-------|------|-------|
| DS    | `45cf676e8f48d340…` | 369797 |
| DS2   | `4fb766356cf0ba42…` | 369799 |
| T     | `5c83b3e2de56bee1…` | 369801 |
| E     | `2d500b87c0943f91…` | 369804 |
| U     | `31f81f006d83e07c…` | 369807 |
| DE    | `4e033349a3d4aa6b…` | 369811 |

Plus the recipient legs: the E's out-of-band packets delivered to wallet B
in its own session (B holds 7 notes; B's panel reads "1000 FT 050b5934…"),
and B's notes re-unlocked in a fresh boot (the cross-session resumption
proof).

Our wallet's registry now ships the pool as **live** with the deposit
asset = our tPUSD. The pool's asset-agnostic design (any fungible
CashToken + the BCH sentinel) held across the whole matrix — which was the
point of the generation.

**With this, the earlier funding asks are withdrawn** — we funded
ourselves throughout, and nothing further is needed from your side for
the chipnet acceptance. The mainnet pool remains untouched by us
(read-only, as recorded). The holdings-model report and the F1 gate re-run
before mainnet remain open items on YOUR side, whenever you choose to
close them — no action is pending on ours.
