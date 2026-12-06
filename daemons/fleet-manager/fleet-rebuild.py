#!/usr/bin/env python3
"""THE FLEET REBUILD TOOL — part of the fleet manager (daemons/fleet-manager/);
mints the tier-scaled eCash Fusion liquidity fleet from a single funding UTXO.

WHAT THIS IS
============
The operator-side tool that mints the tier-scaled bot wallets that
guarantee EVERY announced tier carries liquidity for at least the pool
minimum (3 players) at all times — a human connecting at any tier never
waits for peers: every round completes from bots alone.

Companion: fleet-runner.py (same directory) — the per-pool runner loop
that launches the player harness each round and evolves the wallet
state from the receipts (spent UTXOs out, fresh per-UTXO-key fused
outputs in).

THE MATH (from the actual CashFusion client — Electron-Cash
fusion.py/plugin.py, reviewed 2026-12-06)
================================================================
A wallet of n coins at tier scale T with fraction f selects
    k ~ Bin(n, f) coins       (the fraction-based bucket selection)
spends S = k*T, and draws m ~ S/T exponentially-scaled outputs at the
tier scale.  The shape fits the round's component rules iff

    11 - k  <=  m  <=  23 - k
     ^floor      ^cap
(MIN_TX_COMPONENTS=11 obfuscation floor; the 23-component budget).

With coins AT the tier scale (c=1), m ~= k, so the fit band is
k in [6, 11].  Chosen shape:  n=10 coins, f=0.8:

    P(6 <= k <= 10) = 96.7% per attempt

and the player (src/live_player.rs) re-rolls the selection + draws
in-process up to 64x on a tier misfit (the real client skips to
another tier; with one tier per pool we re-roll within it) — so every
bot produces a fitting material every round, and every round at every
tier reaches the 3-player minimum from bots alone.

Post-fusion the exponential redistribution returns tier-shaped coins
under fresh per-UTXO keys (the receipts/evolution shape), so the
wallets SELF-SUSTAIN: decay is only fees (~1.4k sats/bot/round) plus
the fuzz excess (<= tier/1e6, capped 10,000).

THE FLEET SHAPE (as minted 2026-12-06)
======================================
    pool 1 (5,000,000-sat tier): 3 bots x 10 coins x 5M = 150,000,000
    pool 2 (2,000,000-sat tier): 3 bots x 10 coins x 2M =  60,000,000
    pool 3 (1,000,000-sat tier): 3 bots x 10 coins x 1M =  30,000,000
    mint 240,000,000 + fee; the remainder -> ONE reserve UTXV at a
    fresh fleet key (refills + the fee burn).

THE DISCIPLINE (the 2026-12-06 incident)
========================================
The previous fleet (417.5M sats) was BURNED by a "dry run" whose DRY
flag never reached the spend binary: the mint tx broadcast with
output keys that existed ONLY in process memory — confirmed (a9846063…,
block 1984), unrecoverable.  Rule enforced below, in code order:

    EVERY output key is written to disk (mode 600) BEFORE the mint
    transaction is built or broadcast.  No exceptions, ever again.

Also learned the hard way: this signet esplora fork's /tx status
carries {confirmed, block_height, ...} and NO 'confirmations' field —
wait loops must key on status.confirmed.

USAGE
=====
    python3 fleet-rebuild.py <funding-wallet.json>

where <funding-wallet.json> holds the funding key record:
    {"keyHex": "<32-byte hex>", "address": "tb1…"}
The tool: finds the funding UTXO on chain, waits for its confirmation,
generates + SAVES every key, broadcasts the mint (1 input -> 90 tier
coins + reserve), waits for the confirmation, verifies the output order
against the chain, and writes the three per-pool wallet files:

    ~/.secrets/fusion-pool{1,2,3}-wallet.json   (mode 600)

Then relaunch the runners (all pools now have exactly 3 bots):
    ops/fleet-runner.py <pool> <pin> 3 3 0.8
"""
import json, os, secrets, subprocess, sys, time, hashlib, urllib.request

# ---- pure-Python secp256k1 + bech32 (no deps on the VM) ----------------
P  = 2**256 - 2**32 - 977
N  = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
GX = 0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798
GY = 0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8
CHARSET = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"

def _dbl(Pt):
    if Pt is None: return None
    X, Y, Z = Pt
    A = X*X % P; B = Y*Y % P; C = B*B % P
    D = 2*((X+B)*(X+B) - A - C) % P
    E = 3*A % P; F = E*E % P
    X3 = (F - 2*D) % P
    return (X3, (E*(D - X3) - 8*C) % P, 2*Y*Z % P)

def _add(P1, P2):
    if P1 is None: return P2
    if P2 is None: return P1
    X1, Y1, Z1 = P1; X2, Y2, Z2 = P2
    Z1Z1 = Z1*Z1 % P; Z2Z2 = Z2*Z2 % P
    U1 = X1*Z2Z2 % P; U2 = X2*Z1Z1 % P
    S1 = Y1*Z2*Z2Z2 % P; S2 = Y2*Z1*Z1Z1 % P
    if U1 == U2:
        return None if S1 != S2 else _dbl(P1)
    H = (U2-U1) % P; I = 4*H*H % P; J = H*I % P
    r = 2*(S2-S1) % P; V = U1*I % P
    X3 = (r*r - J - 2*V) % P
    return (X3, (r*(V-X3) - 2*S1*J) % P, 2*Z1*Z2*H % P)

def pmul(k, Pt):
    R = None
    for b in bin(k)[2:]:
        R = _dbl(R)
        if b == '1': R = _add(R, Pt)
    return R

def pub(k):
    X, Y, Z = pmul(k, (GX, GY, 1))
    zi = pow(Z, P-2, P)
    x = X*zi % P*zi % P; y = Y*zi % P*zi % P*zi % P
    return bytes([2 + (y & 1)]) + x.to_bytes(32, 'big')

def h160(b): return hashlib.new('ripemd160', hashlib.sha256(b).digest()).digest()

def bech32_polymod(vs):
    G = [0x3b6a57b2, 0x26508e6d, 0x1ea119fa, 0x3d4233dd, 0x2a1462b3]; c = 1
    for v in vs:
        b = c >> 25; c = (c & 0x1ffffff) << 5 ^ v
        for i in range(5): c ^= G[i] if ((b >> i) & 1) else 0
    return c

def bech32_encode(hrp, data):
    vs = [ord(x) >> 5 for x in hrp] + [0] + [ord(x) & 31 for x in hrp] + data
    pm = bech32_polymod(vs + [0]*6) ^ 1
    return hrp + '1' + ''.join(CHARSET[d] for d in data + [(pm >> 5*(5-i)) & 31 for i in range(6)])

def convertbits(d, f, t, pad=True):
    acc = 0; bits = 0; ret = []; mx = (1 << t) - 1
    for v in d:
        acc = (acc << f) | v; bits += f
        while bits >= t: bits -= t; ret.append((acc >> bits) & mx)
    if pad and bits: ret.append((acc << (t - bits)) & mx)
    return ret

def p2wpkh_script(k): return '0014' + h160(pub(k)).hex()
def p2wpkh_addr(k):  return bech32_encode('tb', [0] + convertbits(h160(pub(k)), 8, 5))

assert p2wpkh_addr(1) == 'tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx', 'bech32 self-test'
assert pub(1).hex() == '0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798', 'secp self-test'

# ---- configuration --------------------------------------------------------
BASE = 'https://explorer.signet.drivechain.info/api'
HOME = os.path.expanduser('~/.secrets')
BIN  = os.path.expanduser('~/build/hushyourmoney/daemons/fusion-coord/target/debug/fusion-coord')
POOLS = {1: 5_000_000, 2: 2_000_000, 3: 1_000_000}   # tier ladder == the live pools' --tier flags
BOTS, COINS, FEE = 3, 10, 5_000

def esplora(path):
    with urllib.request.urlopen(f'{BASE}{path}', timeout=30) as r:
        return json.load(r)

def wait_confirmed(txid, what):
    while True:
        st = esplora(f'/tx/{txid}')['status']
        if st.get('confirmed'):
            print(f'{what} CONFIRMED at block {st.get("block_height")}')
            return
        print(f'waiting for the {what} confirmation…')
        time.sleep(20)

def fresh():
    while True:
        b = secrets.token_bytes(32); k = int.from_bytes(b, 'big')
        if 0 < k < N: return b, k

def save_atomic(path, doc):
    tmp = path + '.tmp'
    with open(tmp, 'w') as f: json.dump(doc, f, indent=1)
    os.chmod(tmp, 0o600)
    os.replace(tmp, path)

def main():
    if len(sys.argv) != 2:
        print(__doc__); sys.exit(2)
    rec = json.load(open(sys.argv[1]))
    assert rec.get('keyHex') and rec.get('address'), 'the funding record needs keyHex + address'

    # 1. find the funding UTXO (exactly one, confirmed)
    us = esplora(f"/address/{rec['address']}/utxo")
    assert len(us) == 1, f'expected exactly 1 funding utxo, got {len(us)}'
    fund_txid, fund_vout, fund_amount = us[0]['txid'], us[0]['vout'], us[0]['value']
    print(f'funding: {fund_txid[:16]}…:{fund_vout} = {fund_amount:,} sats ({fund_amount/1e8:.2f} ECX)')
    wait_confirmed(fund_txid, 'funding')

    # 2. generate EVERY key — ALL SAVED TO DISK BEFORE ANY BROADCAST
    outs, wallets = [], {p: [] for p in POOLS}
    for p, tier in POOLS.items():
        for _ in range(BOTS):
            pk_b, _ = fresh()
            entry = {'keyHex': pk_b.hex(), 'utxos': []}
            for _ in range(COINS):
                ck, ck_i = fresh()
                outs.append((p2wpkh_script(ck_i), tier))
                entry['utxos'].append({'txid': None, 'vout': None,
                                       'amount': tier, 'keyHex': ck.hex()})
            wallets[p].append(entry)
    reserve_b, reserve_i = fresh()
    mint = sum(a for _, a in outs)
    reserve_amount = fund_amount - mint - FEE
    assert reserve_amount > 0, f'funding {fund_amount} too small for the {mint} mint + fee'
    outs.append((p2wpkh_script(reserve_i), reserve_amount))

    keys_doc = {'funding': {'txid': fund_txid, 'vout': fund_vout, 'amount': fund_amount},
                'fee': FEE, 'mint': mint,
                'reserve': {'keyHex': reserve_b.hex(), 'address': p2wpkh_addr(reserve_i),
                            'amount': reserve_amount, 'vout': len(outs)-1},
                'wallets': wallets}
    save_atomic(f'{HOME}/fleet-rebuild-keys.json', keys_doc)
    print(f'ALL KEYS SAVED FIRST: {HOME}/fleet-rebuild-keys.json (mode 600)')
    print(f'  mint {mint:,} (150M/60M/30M) + fee {FEE} + reserve {reserve_amount:,}')

    # 3. build + broadcast the mint (the funding key signs the single input)
    cmd = [BIN, 'spend', '--fee', str(FEE),
           '--utxo', f'{fund_txid}:{fund_vout}:{fund_amount}', '--key', rec['keyHex']]
    for script, amount in outs:
        cmd += ['--out', f'{script}:{amount}']
    r = subprocess.run(cmd, capture_output=True, text=True)
    print(r.stdout)
    if r.returncode != 0:
        print(r.stderr); sys.exit(1)
    txid = None
    for line in r.stdout.splitlines():
        if line.strip().startswith('txid :'):
            txid = line.split(':')[1].strip()
    assert txid, 'no txid from spend'
    wait_confirmed(txid, 'mint tx')

    # 4. verify the on-chain output order, then write the wallet files
    vout_scripts = [v['scriptPubKey']['hex'] for v in esplora(f'/tx/{txid}')['vout']]
    assert vout_scripts == [s for s, _ in outs], 'output order mismatch'
    idx = 0
    for p in POOLS:
        for entry in wallets[p]:
            for u in entry['utxos']:
                u['txid'] = txid
                u['vout'] = idx
                idx += 1
    assert idx == len(outs) - 1
    for p in POOLS:
        save_atomic(f'{HOME}/fusion-pool{p}-wallet.json', wallets[p])
        print(f'pool {p} wallet written: {BOTS} bots x {COINS} coins @ {POOLS[p]:,}')
    keys_doc['txid'] = txid
    save_atomic(f'{HOME}/fleet-rebuild-keys.json', keys_doc)
    print('keys file updated with the confirmed txid/vouts')
    print('REBUILD COMPLETE — relaunch the runners (select 3-3, fraction 0.8)')

if __name__ == '__main__':
    main()
