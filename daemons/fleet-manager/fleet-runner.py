#!/usr/bin/env python3
"""The signet liquidity fleet runner — one process per pool.

The liquidity model (AGENTS 2026-12-05): the coordinator daemon is
NEVER the liquidity (liveness-only, never custody). The fleet is a set
of ordinary REAL-INPUT player bots under OUR keys, funded from the
test treasury. The wire is covert, so the bots cannot see who joined —
they join every fresh announcement, market-maker style.

Per round attempt this runner:
  1. selects a random subset of the pool's bots (SELECT_MIN..SELECT_MAX),
  2. launches the player harness once (--one-attempt --receipts-file),
  3. on a COMPLETED round, evolves the pool's wallet state from the
     receipts — the spent UTXOs out, the fresh per-UTXO-key outputs in
     (the fleet's wallet evolution: fused outputs return under fresh
     keys, so every evolved UTXO carries its own keyHex),
  4. relaunches (a fresh random subset every round).

Usage: fleet-runner.py <pool#> <coord-id-hex> <select-min> <select-max>
State: ~/.secrets/fusion-pool<N>-wallet.json  (mode 600 — real keys)
"""
import json
import os
import random
import subprocess
import sys
import time

POOL = sys.argv[1]
COORD_ID = sys.argv[2]
SELECT_MIN, SELECT_MAX = int(sys.argv[3]), int(sys.argv[4])
# THE REAL CLIENT'S MODE FRACTION (Electron-Cash plugin.py): normal
# 0.5, fan-out 0.1, consolidate 1.0 — the selection probability per
# coin bucket; the wallet equilibrium ≈ 10/fraction coins.
FRACTION = float(sys.argv[5]) if len(sys.argv) > 5 else 0.5
HOME = os.path.expanduser("~")
STATE = f"{HOME}/.secrets/fusion-pool{POOL}-wallet.json"
GEN = f"/tmp/fusion-pool{POOL}-gen.json"
RECEIPTS = f"/tmp/fusion-pool{POOL}-receipts.json"
BIN = f"{HOME}/build/hushyourmoney/daemons/fusion-coord/target/debug/fusion-coord"

print(f"[pool {POOL}] fleet runner: CoordId {COORD_ID[:12]}… select {SELECT_MIN}-{SELECT_MAX} fraction {FRACTION}", flush=True)
while True:
    try:
        bots = json.load(open(STATE))
        n = random.randint(SELECT_MIN, min(SELECT_MAX, len(bots)))
        subset = random.sample(bots, n)
        with open(GEN, "w") as f:
            json.dump(subset, f)
        os.chmod(GEN, 0o600)
        t0 = time.time()
        r = subprocess.run(
            [BIN, "player", "--coordinator", COORD_ID, "--network", "signet",
             "--wallet", GEN, "--receipts-file", RECEIPTS, "--one-attempt",
             "--fraction", str(FRACTION)],
            capture_output=True, text=True, timeout=1500,
        )
        dur = int(time.time() - t0)
        if r.returncode == 0 and os.path.exists(RECEIPTS):
            rc = json.load(open(RECEIPTS))
            os.rename(RECEIPTS, RECEIPTS + ".last")
            bykey = {b["keyHex"]: b for b in bots}
            for p in rc["players"]:
                b = bykey[p["walletKeyHex"]]
                spent = {(u["txid"], u["vout"]) for u in p["spentUtxos"]}
                b["utxos"] = [u for u in b["utxos"]
                              if (u["txid"], u["vout"]) not in spent]
                for o in p["newOutputs"]:
                    assert o["vout"] is not None, \
                        f"unmatched output script {o['scriptPubKey']}"
                    b["utxos"].append({"txid": o["txid"], "vout": o["vout"],
                                       "amount": o["amount"], "keyHex": o["keyHex"]})
            tmp = STATE + ".tmp"
            with open(tmp, "w") as f:
                json.dump(bots, f, indent=1)
            os.chmod(tmp, 0o600)
            os.replace(tmp, STATE)
            print(f"[pool {POOL}] ROUND COMPLETE {rc['txid'][:16]}… "
                  f"fee {rc['feeSats']} · {dur}s · {n} bots — state evolved",
                  flush=True)
        else:
            tail = (r.stdout or r.stderr or "?").strip().splitlines()[-1:]
            print(f"[pool {POOL}] attempt ended ({dur}s, {n} bots): "
                  f"{tail[-1][:100]}", flush=True)
    except Exception as e:  # keep the runner alive no matter what
        print(f"[pool {POOL}] runner exception: {e}", flush=True)
    time.sleep(5)
