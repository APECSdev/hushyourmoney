// daemons/fusion-coord/src/live_player.rs
//
// PLAYER MODE — a live player joining a serving coordinator over the
// REAL public relays (the first live end-to-end round). One process
// plays N synthetic players (default 3 — a pool minimum), each with a
// fresh session key, through the complete wire flow:
//
//   1. subscribe to the coordinator's announcements (kind 21010) and
//      round events (kind 21015), plus gift wraps addressed to the
//      players (kind 1059, #p = the players' keys);
//   2. wait for a FRESH, signature-verified, network-tag-matching
//      announcement (the coordinator re-announces every 120 s; rounds
//      roll every ~600 s when unstaffed — the player just waits for
//      the next one);
//   3. JOIN (a gift-wrapped rumor) → the coordinator replies 23 nonce
//      points sealed by the round key;
//   4. REGISTER (the full registration, blind requests against those
//      nonce points) → the coordinator replies the token responses;
//   5. submit the 23 covert components (23 gift wraps per player);
//   6. await the ROUND event (kind 21015) and verify it: signature
//      against the CoordId, the round key match, the session
//      hash, and that EVERY one of the players' components appears in
//      the published list.
//
// Robustness: every (re)send is a FRESH gift wrap (a new event id
// always delivers), re-sent on a retry interval until its reply lands
// (serve's intake is idempotent per sender — repeated JOINs re-send
// the same nonce points, repeated registrations re-send the stored
// token responses). If the round rolls over mid-attempt (a new
// announcement appears) or the deadline passes, the attempt restarts
// cleanly on the next announcement with fresh player material.
//
// This is the dev/test harness for the wire — the wallets' player
// code (TypeScript) ports the same obligations into
// packages/shared/src/fusion/ behind the same golden vectors.

use crate::bip143;
use crate::crypto::{point_hex_compressed, pubkey_x_only, random_scalar};
use crate::event::NostrEvent;
use crate::identity::verify_announcement;
use crate::nip59;
use crate::player::{build_player, build_player_outputs, PlayerMaterial};
use crate::relay::RelayPool;
use crate::round::{RoundParams, TxSkeleton, TxInput, TxOutput};
use crate::wire::{
    component_to_json, registration_to_json, sigs_content, verify_coordinator_event,
    SigEntry, FUSION_ANNOUNCE_KIND, FUSION_COMPONENT_KIND, FUSION_JOIN_KIND, FUSION_REGISTER_KIND,
    FUSION_REPLY_KIND, FUSION_ROUND_KIND, FUSION_SIGS_KIND, FUSION_TX_KIND,
};
use k256::ProjectivePoint;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_secs(15);
/// Skip announcements older than this — serve aborts unstaffed rounds
/// at 600 s; the attempt needs time for join + register + components.
const MAX_ANNOUNCE_AGE: u64 = 420;
/// Publish pacing between a player's component gift wraps.
const PACE: Duration = Duration::from_millis(120);

pub struct PlayerConfig {
    /// The coordinator identity key — the CoordId (x-only, 64 hex chars).
    pub coordinator_hex: String,
    pub relays: Vec<String>,
    pub network_id: String,
    pub players: usize,
    pub excess: i64,
    /// REAL-INPUT mode: one entry per player, each funding its round
    /// inputs with REAL on-chain UTXOs under its own key. When set,
    /// this overrides `players` (one player per entry) and — after the
    /// published skeleton verifies — each player signs its inputs
    /// (BIP-143 v0 P2WPKH) and submits the signatures (kind 21016)
    /// until the coordinator broadcasts and the tx confirms on chain.
    pub wallet: Option<Vec<WalletPlayer>>,
    /// The esplora-style chain API base (the tx confirmation poll:
    /// GET {url}/api/tx/{txid}). Default: the signet explorer.
    pub chain_url: String,
    /// When set, a completed REAL-mode round writes the structured
    /// receipts (per player: the spent UTXOs and the fresh output
    /// keys/amounts/vouts) to this path — the fleet runner's wallet-
    /// evolution input.
    pub receipts_file: Option<String>,
    /// Exit after ONE round attempt (success or end) — the fleet
    /// runner's mode: it relaunches per attempt so the random bot
    /// subset re-rolls every round.
    pub one_attempt: bool,
    /// THE REAL CLIENT'S MODE FRACTION (Electron-Cash plugin.py
    /// get_target_params_2): the per-bucket selection probability —
    /// normal 0.5 (the default; equilibrium ≈ 20 coins), fan-out 0.1
    /// (≈ 100 coins — the spec's line-367 equilibrium), consolidate
    /// 1.0 (merge down).
    pub fraction: f64,
}

/// One real player's wallet spec (the `--wallet` file's entries): the
/// funding key, its UTXO(s), an optional per-player excess fee, and an
/// optional output-component count (the real-world shape — players
/// arrive with varied input counts, varied excesses, and produce a
/// MIX of output denominations, never clones).
#[derive(Clone)]
pub struct WalletPlayer {
    /// The 32-byte private-key scalar hex (signs all this player's
    /// inputs; every input component declares this key's pubkey).
    pub key_hex: String,
    /// Per-player declared excess fee — falls back to the global
    /// `--excess` when None.
    pub excess: Option<i64>,
    /// Output-component count — when None, varied by player index
    /// (the 2/3/1/4 pattern).
    pub outputs: Option<usize>,
    pub utxos: Vec<WalletUtxo>,
}

#[derive(Clone)]
pub struct WalletUtxo {
    /// Display-order txid hex.
    pub txid_hex: String,
    pub vout: u32,
    pub amount: u64,
    /// Per-UTXO spending key — the fleet evolution shape: a bot's
    /// fused outputs arrive under FRESH keys, so each UTXO carries
    /// its own key (falling back to the entry's `key_hex` when None).
    pub key_hex: Option<String>,
}

/// One real player's funding UTXO + key (the simple `--real-utxo`/
/// `--real-key` form — one player per pair).
#[derive(Clone)]
pub struct RealUtxo {
    pub txid_hex: String,
    pub vout: u32,
    pub amount: u64,
    pub key_hex: String,
}

struct LivePlayer {
    secret: k256::Scalar,
    pub_x: [u8; 32],
    material: PlayerMaterial,
    nonce_points: Option<Vec<String>>,
    registered_sent: bool,
    last_join: Option<Instant>,
    last_register: Option<Instant>,
    tokens_ready: bool,
    components_sent: bool,
    components_resent: bool,
    components_at: Option<Instant>,
    /// Real mode: the funding key + UTXO + the fresh output keys the
    /// fused outputs return to (printed in the receipts — they hold
    /// real funds).
    real: Option<RealSpec>,
    sigs_acked: bool,
}

/// A real player's on-chain material.
struct RealSpec {
    key: [u8; 32],
    /// The UTXOs this player spends (txid display order, vout, amount).
    utxos: Vec<([u8; 32], u32, u64)>,
    /// Per-input spending keys — parallel to `utxos` (the per-UTXO
    /// wallet evolution: each input is signed by ITS OWN key).
    input_keys: Vec<[u8; 32]>,
    /// Per-input compressed-pubkey hex — parallel to `utxos` (each
    /// input component declares its own key's pubkey).
    input_pubkeys: Vec<String>,
    /// The entry's primary key (the receipts' walletKeyHex).
    pubkey_hex: String,
    /// The fresh output keys (private), parallel to `out_scripts` /
    /// `out_amounts`.
    out_keys: Vec<[u8; 32]>,
    out_scripts: Vec<String>,
    out_amounts: Vec<u64>,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn fresh_pubkey33() -> String {
    point_hex_compressed(&(ProjectivePoint::GENERATOR * random_scalar()))
}

fn random32() -> [u8; 32] {
    let mut b = [0u8; 32];
    use rand_core::RngCore;
    rand_core::OsRng.fill_bytes(&mut b);
    b
}

/// One player's synthetic wallet: 2 inputs (5×tier + 4×tier sats),
/// 2 outputs, the configured excess — the tier-100M shape the engine
/// tests use, sized to the announced pool class.
fn build_material(params: &RoundParams, excess: i64) -> PlayerMaterial {
    let tier = params.tier_sats;
    build_player(
        params,
        &[
            (random32(), 0, fresh_pubkey33(), tier * 5),
            (random32(), 1, fresh_pubkey33(), tier * 4),
        ],
        2,
        excess,
    )
}

/// One REAL player's material — the REAL-WORLD shape: ALL of the
/// player's funded UTXOs as input components (declared under the
/// wallet key's compressed pubkey), and the outputs as FRESH keys the
/// player generates, in a MIXED-DENOMINATION allocation (round amounts
/// at varied granularities + the organic remainder — real fusion
/// outputs are a mix, never clones). Returns the spec alongside the
/// engine material (the receipts print the output keys — they hold
/// real funds).
fn build_real_material(
    params: &RoundParams,
    entry: &WalletPlayer,
    fraction: f64,
    player_index: usize,
) -> Result<(PlayerMaterial, RealSpec), String> {
    if entry.utxos.is_empty() {
        return Err(format!("player {player_index}: no UTXOs in the wallet spec"));
    }
    // THE REAL INPUT SELECTION (Electron-Cash plugin.py
    // select_random_coins): fraction-based bucket sampling — linked
    // coins spend together, each bucket an independent `fraction`
    // chance (normal 0.5 / fan-out 0.1 / consolidate 1.0), the batch
    // capped at DEFAULT_MAX_COINS.
    let selected = select_random_coins(entry, fraction);
    let key: [u8; 32] = hex::decode(&entry.key_hex)
        .map_err(|_| "real key is not hex".to_string())?
        .try_into()
        .map_err(|_| "real key must be 32 bytes".to_string())?;
    let secret = crate::crypto::scalar_from_bytes_strict(&key)
        .ok_or("real key is not a valid secp256k1 scalar".to_string())?;
    let pubkey_hex = point_hex_compressed(&(ProjectivePoint::GENERATOR * secret));

    // Inputs: the SELECTED UTXOs — each under ITS OWN key (the entry
    // primary by default, or the UTXO's `key_hex` — the fleet
    // evolution shape: fused outputs return under fresh keys).
    let mut inputs: Vec<([u8; 32], u32, String, u64)> = Vec::with_capacity(selected.len());
    let mut utxos: Vec<([u8; 32], u32, u64)> = Vec::with_capacity(selected.len());
    let mut input_keys: Vec<[u8; 32]> = Vec::with_capacity(selected.len());
    let mut input_pubkeys: Vec<String> = Vec::with_capacity(selected.len());
    for u in &selected {
        let txid: [u8; 32] = hex::decode(&u.txid_hex)
            .map_err(|_| "real utxo txid is not hex".to_string())?
            .try_into()
            .map_err(|_| "real utxo txid must be 32 bytes".to_string())?;
        let ukey_hex = u.key_hex.as_deref().unwrap_or(&entry.key_hex);
        let ukey: [u8; 32] = hex::decode(ukey_hex)
            .map_err(|_| "real utxo key is not hex".to_string())?
            .try_into()
            .map_err(|_| "real utxo key must be 32 bytes".to_string())?;
        let usecret = crate::crypto::scalar_from_bytes_strict(&ukey)
            .ok_or("real utxo key is not a valid secp256k1 scalar")?;
        let upubkey_hex = point_hex_compressed(&(ProjectivePoint::GENERATOR * usecret));
        inputs.push((txid, u.vout, upubkey_hex.clone(), u.amount));
        utxos.push((txid, u.vout, u.amount));
        input_keys.push(ukey);
        input_pubkeys.push(upubkey_hex);
    }

    // Output count: per-player override, else the SPEC'S RANDOM RULE —
    // a random count in the 8–14 target range (the ~10-in/~10-out
    // equilibrium, CASHFusion.md lines 51/367), capped by the
    // 23-component budget and by what the spendable can fund.
    // THE FUZZ FEE (the real client's linkage randomization, verbatim
    // from fusion.py allocate_outputs): "To keep privacy at higher
    // tiers, we need to randomize our input-output linkage somehow" —
    // a uniform-random extra fee in [0, tier/10⁶], capped by the
    // client's MAX_EXCESS_FEE and the server's excess window, added
    // to the announced minimum. A pinned per-entry excess overrides
    // (the real client's 'custom' mode).
    let declared_excess = match entry.excess {
        Some(e) => {
            if e < params.min_excess_sats || e > params.max_excess_sats {
                return Err(format!(
                    "player {player_index}: pinned excess {e} outside the announced window [{}, {}]",
                    params.min_excess_sats, params.max_excess_sats
                ));
            }
            e
        }
        None => {
            let window = (params.max_excess_sats - params.min_excess_sats).max(0) as u64;
            let cap_client = (MAX_EXCESS_FEE - params.min_excess_sats).max(0) as u64;
            let fuzz_max = (params.tier_sats / 1_000_000)
                .min(window)
                .min(cap_client);
            let fuzz =
                u64::from_le_bytes(random32()[..8].try_into().unwrap()) % (fuzz_max + 1);
            params.min_excess_sats + fuzz as i64
        }
    };
    let input_total: u64 = inputs.iter().map(|i| i.3).sum();

    // THE OBFUSCATION FLOOR (the real client, fusion.py): "when there
    // are few distinct inputs we want to have many outputs" —
    // min_outputs = MIN_TX_COMPONENTS − distinct input keys.
    let mut distinct_keys: Vec<&str> = Vec::new();
    for u in &selected {
        let k = u.key_hex.as_deref().unwrap_or(&entry.key_hex);
        if !distinct_keys.contains(&k) {
            distinct_keys.push(k);
        }
    }
    let max_outputs = MAX_COMPONENTS
        .min(params.components_per_player)
        .saturating_sub(inputs.len())
        .max(1);
    let min_outputs = MIN_TX_COMPONENTS.saturating_sub(distinct_keys.len()).max(1);
    if max_outputs < min_outputs {
        return Err(format!(
            "player {player_index}: too few distinct inputs ({}; cannot satisfy the output floor {min_outputs} ≤ {max_outputs})",
            distinct_keys.len()
        ));
    }

    // The available amount after input fees and the declared excess
    // (the real client's avail_for_outputs).
    let input_fees = params.input_component_fee() as i128 * inputs.len() as i128;
    let avail = input_total as i128 - input_fees - declared_excess as i128;
    let fee_per_output = params.output_component_fee() as u64;
    let offset_per_output = MIN_OUTPUT + fee_per_output;
    if avail < offset_per_output as i128 {
        return Err(format!(
            "player {player_index}: selected inputs had too little value"
        ));
    }

    // THE TIER-SCALED EXPONENTIAL ALLOCATION (the real client's
    // random_outputs_for_tier): the announced tier IS the scale; the
    // output count EMERGES from the draws (≈ avail/scale).
    let drawn = random_outputs_for_tier(
        avail as u64,
        params.tier_sats,
        offset_per_output,
        max_outputs,
    )
    .ok_or_else(|| {
        format!(
            "player {player_index}: the announced tier {} does not fit this spend (too small or too large)",
            params.tier_sats
        )
    })?;
    if drawn.len() < min_outputs {
        return Err(format!(
            "player {player_index}: tier produced {} outputs < the obfuscation floor {min_outputs}",
            drawn.len()
        ));
    }
    // Subtract off the per-output fees the offsets provided for.
    let amounts: Vec<u64> = drawn.iter().map(|o| o - fee_per_output).collect();
    let n_out = amounts.len();
    let out_keys: Vec<[u8; 32]> = (0..n_out).map(|_| random32()).collect();
    let out_scripts: Vec<String> = out_keys
        .iter()
        .map(|k| {
            let secret = crate::crypto::scalar_from_bytes_strict(k).expect("fresh key is a valid scalar");
            let pub_hex = point_hex_compressed(&(ProjectivePoint::GENERATOR * secret));
            let pub_bytes = hex::decode(&pub_hex).expect("compressed hex");
            format!("0014{}", hex::encode(bip143::hash160(&pub_bytes)))
        })
        .collect();
    let outputs: Vec<(String, u64)> = out_scripts
        .iter()
        .cloned()
        .zip(amounts.iter().cloned())
        .collect();
    let material = build_player_outputs(params, &inputs, &outputs, declared_excess);
    let spec = RealSpec {
        key,
        utxos,
        input_keys,
        input_pubkeys,
        pubkey_hex,
        out_keys,
        out_scripts,
        out_amounts: amounts,
    };
    Ok((material, spec))
}

/// The varied, organic output allocation — round denominations + the
/// remainder: for n outputs, the first n−1 are ROUND amounts (a
/// decreasing share of the spendable at varied granularities — 10M,
/// 1M, 100k — so the outputs read like ordinary wallet activity), and
/// the LAST output carries the organic remainder with its odd sats.
/// All amounts are distinct by construction and dust-safe (the build
/// asserts the exact sum).
/// Natural log via exponent/mantissa decomposition + the atanh
/// series — dependency-free, ~1e-12 relative (ample for the draw).
fn ln_approx(x: f64) -> f64 {
    if x <= 0.0 {
        return f64::NAN;
    }
    let bits = x.to_bits();
    let e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let m = f64::from_bits((bits & !(0x7ffu64 << 52)) | (1023u64 << 52));
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    let mut term = z;
    let mut sum = 0.0;
    for i in 1..=12u32 {
        sum += term / (2.0 * i as f64 - 1.0);
        term *= z2;
    }
    e as f64 * std::f64::consts::LN_2 + 2.0 * sum
}

/// Uniform random in (0, 1).
fn uniform01() -> f64 {
    let u = u64::from_le_bytes(random32()[..8].try_into().unwrap());
    ((u >> 11) as f64 / (1u64 << 53) as f64).clamp(1e-12, 1.0 - 1e-12)
}

/// The exponential draw (the real client's `rng.expovariate`).
fn expovariate(lambd: f64) -> f64 {
    -ln_approx(1.0 - uniform01()) / lambd
}

/// THE REAL CLIENT'S OUTPUT ALLOCATION, ported verbatim from
/// Electron-Cash `electroncash_plugins/fusion/fusion.py`
/// `random_outputs_for_tier` (the 2026-12-06 owner order: implement
/// the ACTUAL CashFusion coin selection): up to `max_count` random
/// output values drawn from the EXPONENTIAL DISTRIBUTION scaled by
/// the TIER (`expovariate(1/scale)` — the tier IS the output scale,
/// exactly as the real server's tier ladder defines it), each
/// carrying the `offset` (MIN_OUTPUT + the output component fee),
/// renormalized in cumulative space so the sum is EXACT and the
/// rounding is distributed fairly. The COUNT EMERGES from the
/// draws (≈ spendable/scale) — it is not chosen upfront.
/// Returns None when the scale doesn't fit the amount (too small or
/// too large — the real client skips such tiers).
pub fn random_outputs_for_tier(
    spendable: u64,
    scale: u64,
    offset: u64,
    max_count: usize,
) -> Option<Vec<u64>> {
    if spendable < offset {
        return None;
    }
    let lambd = 1.0 / scale as f64;
    let mut remaining = spendable as i128;
    let mut values: Vec<f64> = Vec::new();
    let mut exhausted_early = false;
    for _ in 0..=max_count {
        let val = expovariate(lambd);
        // The ceil makes sure rounding errors can't put us over the top
        // (the real client's comment).
        remaining -= val.ceil() as i128 + offset as i128;
        if remaining < 0 {
            exhausted_early = true;
            break;
        }
        values.push(val);
    }
    if !exhausted_early {
        // We'd need more than max_count outputs — this tier doesn't fit
        // (the real client returns None; the change-output path is
        // abnormal and not ported).
        return None;
    }
    if values.is_empty() {
        // The first draw already exceeded the amount — scale too large.
        return None;
    }
    let desired_random_sum = spendable as i128 - values.len() as i128 * offset as i128;
    // Rescale and round in cumulative space so the sum is exact and
    // the rounding is distributed fairly (the real algorithm).
    let mut cumsum = 0.0;
    let cum: Vec<f64> = values
        .iter()
        .map(|v| {
            cumsum += v;
            cumsum
        })
        .collect();
    let rescale = desired_random_sum as f64 / cum[cum.len() - 1];
    let mut normed: Vec<i128> = cum
        .iter()
        .map(|c| (rescale * c).round() as i128)
        .collect();
    // Pin the final cumulative to the exact target (float safety —
    // the real client asserts this equality; we make it hold).
    let n = normed.len();
    normed[n - 1] = desired_random_sum;
    let mut result = Vec::with_capacity(n);
    let mut prev = 0i128;
    for v in &normed {
        result.push((v - prev + offset as i128) as u64);
        prev = *v;
    }
    debug_assert_eq!(result.iter().map(|r| *r as i128).sum::<i128>(), spendable as i128);
    Some(result)
}

/// THE REAL CLIENT'S SELF-IMPOSED FLOOR (Protocol.MIN_OUTPUT): "The
/// server only enforces dust limits, but clients should not make
/// outputs smaller than this" — 10,000 sats in the real client.
pub const MIN_OUTPUT: u64 = 10_000;
/// The real client's obfuscation floor (MIN_TX_COMPONENTS): "For
/// privacy reasons, don't submit less than this many distinct tx
/// components" — drives min_outputs = 11 − distinct inputs.
pub const MIN_TX_COMPONENTS: usize = 11;
/// The real client's max excess fee (MAX_EXCESS_FEE).
pub const MAX_EXCESS_FEE: i64 = 10_000;
/// The real client's batch cap (DEFAULT_MAX_COINS).
pub const DEFAULT_MAX_COINS: usize = 20;

/// THE REAL INPUT SELECTION — ported from Electron-Cash
/// `plugin.py select_random_coins`: bucket the coins by spending key
/// (the real client buckets by ADDRESS — linked coins always spend
/// together), shuffle, give each bucket an independent `fraction`
/// chance of joining (the modes: normal 0.5, fan-out 0.1,
/// consolidate 1.0 — the equilibrium coin count ≈ 10/fraction), cap
/// the batch at DEFAULT_MAX_COINS, and fall back to one bucket when
/// nothing was selected. (The real client's semi-linkage avoidance —
/// skipping address buckets whose txid history collides with
/// already-selected ones, KEEP_LINKED_PROBABILITY 0.1 — needs the
/// wallet's address history; that belongs to the real wallets — the
/// TS port must implement it. Not portable to the stateless harness.)
fn select_random_coins(entry: &WalletPlayer, fraction: f64) -> Vec<WalletUtxo> {
    // Bucket by key (stable order, first-seen).
    let mut buckets: Vec<(String, Vec<WalletUtxo>)> = Vec::new();
    for u in &entry.utxos {
        let key = u.key_hex.clone().unwrap_or_else(|| entry.key_hex.clone());
        match buckets.iter_mut().find(|(k, _)| *k == key) {
            Some((_, b)) => b.push(u.clone()),
            None => buckets.push((key, vec![u.clone()])),
        }
    }
    // Shuffle the buckets (the real client's random.shuffle).
    for i in (1..buckets.len()).rev() {
        let j = (u64::from_le_bytes(random32()[..8].try_into().unwrap())
            % (i as u64 + 1)) as usize;
        buckets.swap(i, j);
    }
    let mut result: Vec<WalletUtxo> = Vec::new();
    let mut num_coins = 0usize;
    for (_, b) in &buckets {
        if num_coins >= DEFAULT_MAX_COINS {
            break;
        } else if num_coins + b.len() > DEFAULT_MAX_COINS {
            continue;
        }
        // Each bucket gets a separate chance of joining.
        if uniform01() > fraction {
            continue;
        }
        num_coins += b.len();
        result.extend(b.iter().cloned());
    }
    if result.is_empty() {
        // The fallback: grab the first nonempty bucket.
        if let Some((_, b)) = buckets.iter().find(|(_, b)| !b.is_empty()) {
            result = b.clone();
        }
    }
    result
}

/// The component budget: exactly 23 components per player (inputs +
/// outputs + blanks — CASHFusion.md line 51).
pub const MAX_COMPONENTS: usize = crate::round::COMPONENTS_PER_PLAYER;

/// Run the live player until one round completes. Prints the receipts.
pub fn run_player(cfg: &PlayerConfig) -> Result<(), String> {
    let coord_id: [u8; 32] = hex::decode(&cfg.coordinator_hex)
        .map_err(|_| "the coordinator CoordId must be 64 hex chars".to_string())?
        .try_into()
        .map_err(|_| "the coordinator CoordId must be 32 bytes".to_string())?;

    let pool = RelayPool::new(cfg.relays.clone());

    // The session keys are stable across attempts within this process —
    // only the per-round material is rebuilt per announcement.
    let n_players = cfg.wallet.as_ref().map_or(cfg.players, |w| w.len());
    let keys: Vec<k256::Scalar> = (0..n_players).map(|_| random_scalar()).collect();
    let player_pubs: Vec<String> = keys.iter().map(|k| hex::encode(pubkey_x_only(k))).collect();

    pool.subscribe(
        "lp-announce",
        &json!({"kinds": [FUSION_ANNOUNCE_KIND], "authors": [cfg.coordinator_hex], "limit": 0}),
    );
    pool.subscribe(
        "lp-round",
        &json!({"kinds": [FUSION_ROUND_KIND, FUSION_TX_KIND], "authors": [cfg.coordinator_hex], "limit": 0}),
    );
    pool.subscribe(
        "lp-intake",
        &json!({"kinds": [nip59::GIFT_WRAP_KIND], "#p": player_pubs, "limit": 0}),
    );

    println!(
        "live player — {} player(s) joining coordinator {}…",
        n_players,
        &cfg.coordinator_hex[..16]
    );
    if cfg.wallet.is_some() {
        println!("  REAL-INPUT mode: each player funds its round input on-chain and signs (BIP-143)");
    }
    for (i, pub_hex) in player_pubs.iter().enumerate() {
        println!("  player {i} session key: {pub_hex}");
    }
    println!("  relays: {}", pool.urls().join(", "));
    println!("  waiting for a fresh {} announcement…", cfg.network_id);
    let mut seen_announcements: std::collections::HashSet<String> = std::collections::HashSet::new();

    loop {
        // 1. Wait for a fresh, verified, right-network announcement.
        let (announcement, content) = loop {
            let Some((_, frame)) = pool.recv_timeout(Duration::from_millis(500)) else {
                continue;
            };
            let Some(arr) = frame.as_array() else { continue };
            if arr.first().and_then(Value::as_str) != Some("EVENT") {
                continue;
            }
            let Some(ev) = arr.get(2) else { continue };
            if ev.get("kind").and_then(Value::as_u64) != Some(FUSION_ANNOUNCE_KIND) {
                continue;
            }
            let Some(id) = ev.get("id").and_then(Value::as_str) else { continue };
            if !seen_announcements.insert(id.to_string()) {
                continue;
            }
            if !verify_announcement(ev, &cfg.coordinator_hex) {
                println!("announcement failed signature verification — ignoring");
                continue;
            }
            let Ok(content) = serde_json::from_str::<Value>(
                ev.get("content").and_then(Value::as_str).unwrap_or(""),
            ) else {
                continue;
            };
            let network = ev["tags"]
                .as_array()
                .and_then(|t| t.iter().find(|t| t[0] == "network").cloned())
                .map(|t| t[1].as_str().unwrap_or("").to_string());
            if network.as_deref() != Some(cfg.network_id.as_str()) {
                println!(
                    "announcement network {} ≠ {} — ignoring",
                    network.as_deref().unwrap_or("(none)"),
                    cfg.network_id
                );
                continue;
            }
            let created_at = ev.get("created_at").and_then(Value::as_u64).unwrap_or(0);
            let age = unix_now().saturating_sub(created_at);
            if age > MAX_ANNOUNCE_AGE {
                println!("announcement is {age}s old — waiting for the next round");
                continue;
            }
            break (ev.clone(), content);
        };

        let round_key_hex = content["roundKey"].as_str().unwrap_or_default().to_string();
        if hex::decode(&round_key_hex).map(|b| b.len()).unwrap_or(0) != 33 {
            return Err("bad round key in the announcement".to_string());
        }
        println!(
            "joined round key {}… (announced {}s ago)",
            &round_key_hex[..16],
            unix_now().saturating_sub(announcement["created_at"].as_u64().unwrap_or(0))
        );

        // 2. Build this round's player material from the announced params.
        let mut params =
            RoundParams::tier_default(content["tierSats"].as_u64().unwrap_or(100_000_000));
        params.feerate_sat_per_vb =
            content["feerateSatPerVb"].as_u64().unwrap_or(params.feerate_sat_per_vb);
        params.min_excess_sats =
            content["minExcessSats"].as_i64().unwrap_or(params.min_excess_sats);
        params.max_excess_sats =
            content["maxExcessSats"].as_i64().unwrap_or(params.max_excess_sats);
        params.components_per_player =
            content["componentsPerPlayer"].as_u64().unwrap_or(23) as usize;
        params.network_id = Some(cfg.network_id.clone());
        if cfg.wallet.is_none()
            && (cfg.excess < params.min_excess_sats || cfg.excess > params.max_excess_sats)
        {
            return Err(format!(
                "excess {} outside the announced window [{}, {}]",
                cfg.excess, params.min_excess_sats, params.max_excess_sats
            ));
        }

        let mut players: Vec<LivePlayer> = keys
            .iter()
            .zip(player_pubs.iter())
            .enumerate()
            .map(|(i, (secret, pub_hex))| {
                let (material, real) = match (&cfg.wallet, i) {
                    (Some(wallet), _) if i < wallet.len() => {
                        let entry = &wallet[i];
                        // THE REAL CLIENT's try-tiers semantics: a tier
                        // misfit (scale/floor/count) is not an error —
                        // the client skips and tries again. With one
                        // announced tier per pool, we re-roll the
                        // fraction selection AND the exponential
                        // draws until the shape fits (a fresh
                        // Bernoulli + draw set each attempt — the
                        // same accept-if-fits distribution, sampled
                        // until acceptance).
                        let (m, spec) = {
                            let mut tries = 0u32;
                            loop {
                                tries += 1;
                                match build_real_material(&params, entry, cfg.fraction, i) {
                                    Ok(v) => break v,
                                    Err(e) if tries < 64 => continue,
                                    Err(e) => panic!(
                                        "real player {i} could not fit the announced tier in {tries} attempts: {e}"
                                    ),
                                }
                            }
                        };
                        (m, Some(spec))
                    }
                    _ => (build_material(&params, cfg.excess), None),
                };
                LivePlayer {
                    secret: secret.clone(),
                    pub_x: hex::decode(pub_hex).unwrap().try_into().unwrap(),
                    material,
                    nonce_points: None,
                    registered_sent: false,
                    last_join: None,
                    last_register: None,
                    tokens_ready: false,
                    components_sent: false,
                    components_resent: false,
                    components_at: None,
                    real,
                    sigs_acked: false,
                }
            })
            .collect();

        match attempt_round(&pool, &mut players, &round_key_hex, &coord_id, &announcement) {
            Ok(round) => {
                print_round_receipts(&round, &players, &round_key_hex, &coord_id);
                if cfg.wallet.is_some() {
                    // Real mode: sign the published skeleton, submit,
                    // await the broadcast, verify the txid on chain.
                    signature_phase(&pool, &mut players, &round, &round_key_hex, &coord_id, cfg)?;
                }
                return Ok(());
            }
            Err(reason) => {
                if cfg.one_attempt {
                    return Err(reason);
                }
                println!("attempt ended: {reason} — waiting for the next round");
            }
        }
    }
}

/// The REAL-mode signature phase: each player finds its UTXOs in the
/// published skeleton, signs them (BIP-143 v0 P2WPKH over the pinned
/// consensus tx), submits kind 21016 until acked, and then waits for
/// the broadcast — EITHER the coordinator's kind-21017 receipt (verified
/// against the CoordId, round key, and the locally computed txid) OR the
/// tx appearing on the chain API (polled directly — relays prune the
/// ephemeral band, so the chain is the durable signal).
fn signature_phase(
    pool: &RelayPool,
    players: &mut [LivePlayer],
    round: &NostrEvent,
    round_key_hex: &str,
    coord_id: &[u8; 32],
    cfg: &PlayerConfig,
) -> Result<(), String> {
    let content: Value = serde_json::from_str(&round.content).map_err(|e| e.to_string())?;
    let session_hash_hex = content["sessionHash"].as_str().ok_or("round event has no session hash")?.to_string();
    let skeleton = skeleton_from_round(&content)?;
    let mut tx = bip143::skeleton_to_tx(&skeleton);
    let expected_txid = tx.txid_hex();
    let fee = tx.fee_sats();
    println!("REAL MODE — signature phase");
    println!("  expected broadcast txid (computed from the skeleton): {expected_txid}");
    println!("  tx fee: {fee} sats");

    // Sign + build the per-player submission entries.
    let mut entries_by_player: Vec<Vec<SigEntry>> = Vec::with_capacity(players.len());
    for (i, p) in players.iter().enumerate() {
        let Some(real) = &p.real else {
            return Err(format!("player {i} has no real funding spec"));
        };
        let mut entries = Vec::new();
        // Collect our input indices first (immutable borrow), then sign.
        let ours: Vec<(usize, u64, Vec<u8>)> = tx
            .inputs
            .iter()
            .enumerate()
            .filter(|(_, input)| {
                real.utxos.iter().any(|(t, v, _)| input.txid == *t && input.vout == *v)
            })
            .map(|(idx, input)| (idx, input.amount, input.pubkey.clone()))
            .collect();
        for (idx, amount, pubkey) in ours {
            // The UTXO's own key — per-UTXO keys (the fleet evolution).
            let pos = real
                .utxos
                .iter()
                .position(|(t, v, _)| tx.inputs[idx].txid == *t && tx.inputs[idx].vout == *v)
                .expect("the filter matched");
            if amount != real.utxos[pos].2 {
                return Err(format!(
                    "player {i}: skeleton input amount {amount} ≠ wallet amount {}",
                    real.utxos[pos].2
                ));
            }
            if hex::encode(&pubkey) != real.input_pubkeys[pos] {
                return Err(format!("player {i}: skeleton input pubkey ≠ our declared pubkey"));
            }
            let sig = tx
                .sign_input(idx, &real.input_keys[pos])
                .map_err(|e| format!("player {i} signing input {idx}: {e}"))?;
            let ok = tx.verify_sig_at(idx, &sig);
            println!(
                "  player {i} signed skeleton input {idx} ({amount} sats) — local verify: {}",
                ok
            );
            if !ok {
                return Err(format!("player {i}: local signature verification failed"));
            }
            entries.push(SigEntry { index: idx, sig, pubkey });
        }
        if entries.is_empty() {
            return Err(format!("player {i}: our UTXO is not in the published skeleton"));
        }
        entries_by_player.push(entries);
    }

    // Submit (and resubmit on retry) until every player is acked.
    let coordinator_x: [u8; 32] = coord_id.clone();
    let mut last_submit = vec![None::<Instant>; players.len()];
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let sig_deadline = Instant::now() + Duration::from_secs(600);
    let mut last_chain_poll = Instant::now() - Duration::from_secs(10);
    loop {
        for (i, p) in players.iter_mut().enumerate() {
            if !p.sigs_acked && last_submit[i].map(|t| t.elapsed() >= RETRY).unwrap_or(true) {
                let content_str = sigs_content(&session_hash_hex, &entries_by_player[i]).to_string();
                send_gift_with_kind(pool, p, FUSION_SIGS_KIND, &content_str, &coordinator_x);
                last_submit[i] = Some(Instant::now());
            }
        }
        if let Some((_, frame)) = pool.recv_timeout(Duration::from_millis(300)) {
            if let Some(arr) = frame.as_array() {
                if arr.first().and_then(Value::as_str) == Some("EVENT") {
                    if let Some(ev) = arr.get(2) {
                        let id = ev.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                        if !id.is_empty() && seen.insert(id) {
                            match ev.get("kind").and_then(Value::as_u64).unwrap_or_default() {
                                k if k == FUSION_TX_KIND => {
                                    let Ok(receipt) = serde_json::from_value::<NostrEvent>(ev.clone()) else { continue };
                                    let Ok(rc) = serde_json::from_str::<Value>(&receipt.content) else { continue };
                                    if rc["roundKey"].as_str() == Some(round_key_hex)
                                        && rc["txid"].as_str() == Some(expected_txid.as_str())
                                        && verify_coordinator_event(&receipt, coord_id)
                                    {
                                        println!("  BROADCAST RECEIPT received (kind 21017, event id {})", receipt.id);
                                        print_real_receipts(&expected_txid, &fee, players, &cfg.network_id);
                                        write_receipts_file(cfg, &expected_txid, &fee, players, &skeleton);
                                        return Ok(());
                                    }
                                }
                                k if k == nip59::GIFT_WRAP_KIND => {
                                    if let Ok(gift) = serde_json::from_value::<NostrEvent>(ev.clone()) {
                                        handle_sig_gift(&gift, players, round_key_hex);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        // The durable signal: the chain itself (relays prune the
        // ephemeral band).
        if last_chain_poll.elapsed() >= Duration::from_secs(10) {
            if bip143::chain_has_tx(&cfg.chain_url, &expected_txid) {
                println!("  TX SEEN ON CHAIN (chain API poll)");
                print_real_receipts(&expected_txid, &fee, players, &cfg.network_id);
                write_receipts_file(cfg, &expected_txid, &fee, players, &skeleton);
                return Ok(());
            }
            last_chain_poll = Instant::now();
        }
        if Instant::now() > sig_deadline {
            // One final chain check — the broadcast may have landed even
            // if the receipt went unseen.
            if bip143::chain_has_tx(&cfg.chain_url, &expected_txid) {
                println!("  TX SEEN ON CHAIN (final poll)");
                print_real_receipts(&expected_txid, &fee, players, &cfg.network_id);
                write_receipts_file(cfg, &expected_txid, &fee, players, &skeleton);
                return Ok(());
            }
            return Err("signature phase timed out".to_string());
        }
    }
}

/// Parse the published skeleton (the round event's `tx` object) into
/// the engine's TxSkeleton shape.
fn skeleton_from_round(content: &Value) -> Result<TxSkeleton, String> {
    let tx_v = &content["tx"];
    let inputs = tx_v["inputs"]
        .as_array()
        .ok_or("round event has no tx.inputs")?
        .iter()
        .map(|i| {
            Ok(TxInput {
                txid: hex::decode(i["txid"].as_str().ok_or("bad input txid")?)
                    .map_err(|_| "input txid not hex".to_string())?
                    .try_into()
                    .map_err(|_| "input txid must be 32 bytes".to_string())?,
                vout: i["vout"].as_u64().ok_or("bad input vout")? as u32,
                pubkey_compressed_hex: i["pubkey"].as_str().ok_or("bad input pubkey")?.to_string(),
                amount: i["amount"].as_u64().ok_or("bad input amount")?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let outputs = tx_v["outputs"]
        .as_array()
        .ok_or("round event has no tx.outputs")?
        .iter()
        .map(|o| {
            Ok(TxOutput {
                script_hex: o["script"].as_str().ok_or("bad output script")?.to_string(),
                amount: o["amount"].as_u64().ok_or("bad output amount")?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(TxSkeleton { inputs, outputs })
}

/// A gift wrap carrying an explicit kind (the SIGS submission — 21016).
fn send_gift_with_kind(
    pool: &RelayPool,
    p: &LivePlayer,
    kind: u64,
    content: &str,
    coordinator_x: &[u8; 32],
) {
    let rumor = nip59::create_rumor(&p.pub_x, unix_now(), kind, json!([]), content);
    if let Ok(gift) = nip59::wrap_rumor(&rumor, &p.secret, &p.pub_x, coordinator_x, unix_now()) {
        pool.publish(&gift.to_json());
    }
}

/// Route a signature-phase gift wrap (the coordinator's 21014 ack or
/// error) to its player.
fn handle_sig_gift(gift: &NostrEvent, players: &mut [LivePlayer], round_key_hex: &str) {
    let Some(recipient) = gift
        .tags
        .as_array()
        .and_then(|t| t.first().cloned())
        .and_then(|t| t.get(1).cloned())
        .and_then(|v| v.as_str().map(|s| s.to_string()))
    else {
        return;
    };
    let Some(player) = players.iter().position(|p| hex::encode(p.pub_x) == recipient) else {
        return;
    };
    let player = &mut players[player];
    let Some(round_key_x) = hex::decode(round_key_hex)
        .ok()
        .and_then(|b| b.split_first().map(|(_, xs)| xs.to_vec()))
        .and_then(|xs: Vec<u8>| xs.try_into().ok())
    else {
        return;
    };
    if let Ok(unwrapped) = nip59::unwrap_gift_full(gift, &player.secret, Some(&round_key_x), unix_now()) {
        if let Ok(reply) = serde_json::from_str::<Value>(
            unwrapped.rumor.get("content").and_then(Value::as_str).unwrap_or(""),
        ) {
            if let Some(ack) = reply.get("sigAck") {
                let covered = ack["covered"].as_u64().unwrap_or(0);
                let total = ack["total"].as_u64().unwrap_or(0);
                println!(
                    "  player {}… signature ack: {covered}/{total} skeleton inputs covered",
                    &hex::encode(player.pub_x)[..8]
                );
                player.sigs_acked = true;
            } else if let Some(reason) = reply.get("error").and_then(Value::as_str) {
                println!(
                    "  coordinator rejected player {}… signatures: {}",
                    &hex::encode(player.pub_x)[..8],
                    reason
                );
            }
        }
    }
}

/// The real-mode completion receipts — the txid, the explorer link,
/// and the per-player material (the fresh output keys hold the
/// player's fused funds; the amounts show the mixed-denomination
/// shape).
/// Write the structured REAL-mode round receipts (the fleet runner's
/// wallet-evolution input): per player, the spent UTXOs and the fresh
/// outputs — each with its PRIVATE key, the txid, the matched vout
/// (by scriptPubKey against the published skeleton), and the amount.
fn write_receipts_file(
    cfg: &PlayerConfig,
    txid: &str,
    fee: &i128,
    players: &[LivePlayer],
    skeleton: &TxSkeleton,
) {
    let Some(path) = &cfg.receipts_file else { return };
    let mut ps: Vec<Value> = Vec::new();
    for p in players {
        let Some(real) = &p.real else { continue };
        let spent: Vec<Value> = real
            .utxos
            .iter()
            .map(|(t, v, a)| {
                json!({"txid": hex::encode(t), "vout": v, "amount": a})
            })
            .collect();
        let outs: Vec<Value> = real
            .out_keys
            .iter()
            .enumerate()
            .map(|(j, k)| {
                let vout = skeleton
                    .outputs
                    .iter()
                    .position(|o| o.script_hex == real.out_scripts[j]);
                json!({
                    "keyHex": hex::encode(k),
                    "scriptPubKey": real.out_scripts[j],
                    "amount": real.out_amounts[j],
                    "txid": txid,
                    "vout": vout,
                })
            })
            .collect();
        ps.push(json!({
            "walletKeyHex": hex::encode(real.key),
            "spentUtxos": spent,
            "newOutputs": outs,
        }));
    }
    let doc = json!({
        "txid": txid,
        "feeSats": fee,
        "players": ps,
    });
    if let Err(e) = std::fs::write(path, serde_json::to_string_pretty(&doc).unwrap_or_default()) {
        eprintln!("cannot write receipts file {path}: {e}");
    } else {
        println!("  receipts written: {path}");
    }
}

fn print_real_receipts(txid: &str, fee: &i128, players: &[LivePlayer], network: &str) {
    println!("FUSION TX BROADCAST — the round is complete");
    println!("  txid     : {txid}");
    println!("  fee      : {fee} sats");
    match network {
        "signet" => println!("  explorer : https://explorer.signet.drivechain.info/tx/{txid}"),
        other => println!("  explorer : (no link template for network {other})"),
    }
    for (i, p) in players.iter().enumerate() {
        if let Some(real) = &p.real {
            println!("  player {i}:");
            for (t, v, a) in &real.utxos {
                println!("    input  {}:{} — {a} sats", hex::encode(t), v);
            }
            for (j, k) in real.out_keys.iter().enumerate() {
                println!(
                    "    output {} — {} sats → key {} → script {}",
                    j,
                    real.out_amounts[j],
                    hex::encode(k),
                    real.out_scripts[j]
                );
            }
        }
    }
}

/// One full round attempt. Returns the verified ROUND event or the
/// reason the attempt ended (round rollover / deadline).
fn attempt_round(
    pool: &RelayPool,
    players: &mut Vec<LivePlayer>,
    round_key_hex: &str,
    coord_id: &[u8; 32],
    announcement: &Value,
) -> Result<NostrEvent, String> {
    // The gifts are addressed to the coordinator's identity (the CoordId).
    let coordinator_x: [u8; 32] = coord_id.clone();
    let created_at = announcement["created_at"].as_u64().unwrap_or(0);
    // serve closes registration at round-open + 600 s (or the pool cap)
    // and assembles immediately once all components are in — so the
    // ROUND event lands at ~+600 s. Give it a 90 s margin; a rollover
    // announcement arrives only AFTER the round event on every relay
    // (serve enqueues them in that order), so the wait is safe.
    let deadline = created_at + 690;

    // 3. JOIN every player immediately (fresh gift wraps).
    for p in players.iter_mut() {
        send_gift(pool, p, FUSION_JOIN_KIND, "", &coordinator_x);
        p.last_join = Some(Instant::now());
    }

    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    // Set when a foreign-round announcement arrives: the ROUND event
    // for OUR key may still be in flight — the merged channel
    // interleaves the per-relay orders, so the next round's
    // announcement can beat our round event. Grace keeps receiving;
    // if the event lands within the window, the round completes.
    let mut rollover_grace: Option<Instant> = None;
    loop {
        // Drive the phases: retries and advancement.
        for p in players.iter_mut() {
            if p.nonce_points.is_none() {
                if p.last_join.map(|t| t.elapsed() >= RETRY).unwrap_or(true) {
                    send_gift(pool, p, FUSION_JOIN_KIND, "", &coordinator_x);
                    p.last_join = Some(Instant::now());
                }
            } else if !p.registered_sent {
                let content = registration_to_json(&p.material.registration).to_string();
                send_gift(pool, p, FUSION_REGISTER_KIND, &content, &coordinator_x);
                p.registered_sent = true;
                p.last_register = Some(Instant::now());
            } else if !p.tokens_ready
                && p.last_register.map(|t| t.elapsed() >= RETRY).unwrap_or(true)
            {
                // Idempotent retry — serve re-sends the stored responses.
                let content = registration_to_json(&p.material.registration).to_string();
                send_gift(pool, p, FUSION_REGISTER_KIND, &content, &coordinator_x);
                p.last_register = Some(Instant::now());
            } else if p.tokens_ready && !p.components_sent {
                for comp in p.material.components.iter() {
                    let content = component_to_json(comp).to_string();
                    send_gift(pool, p, FUSION_COMPONENT_KIND, &content, &coordinator_x);
                    std::thread::sleep(PACE);
                }
                p.components_sent = true;
                p.components_at = Some(Instant::now());
            } else if p.components_sent
                && !p.components_resent
                && p
                    .components_at
                    .map(|t| t.elapsed() >= Duration::from_secs(25))
                    .unwrap_or(false)
            {
                // One loss-retry pass — the engine dedups by salt hash.
                for comp in p.material.components.iter() {
                    let content = component_to_json(comp).to_string();
                    send_gift(pool, p, FUSION_COMPONENT_KIND, &content, &coordinator_x);
                    std::thread::sleep(PACE);
                }
                p.components_resent = true;
            }
        }

        // Receive and route frames.
        if let Some((_, frame)) = pool.recv_timeout(Duration::from_millis(300)) {
            let Some(arr) = frame.as_array() else { continue };
            if arr.first().and_then(Value::as_str) != Some("EVENT") {
                continue;
            }
            let Some(ev) = arr.get(2) else { continue };
            let Some(id) = ev.get("id").and_then(Value::as_str) else { continue };
            if !seen.insert(id.to_string()) {
                continue;
            }
            match ev.get("kind").and_then(Value::as_u64).unwrap_or_default() {
                k if k == FUSION_ANNOUNCE_KIND => {
                    // A NEW announcement mid-attempt = the round rolled.
                    let same_round = ev
                        .get("content")
                        .and_then(Value::as_str)
                        .and_then(|c| serde_json::from_str::<Value>(c).ok())
                        .map(|c| c["roundKey"].as_str() == Some(round_key_hex))
                        .unwrap_or(false);
                    if !same_round && rollover_grace.is_none() {
                        println!("  rollover seen — awaiting our round event (grace)…");
                        rollover_grace = Some(Instant::now());
                    }
                    if rollover_grace
                        .map(|t| t.elapsed() >= Duration::from_secs(15))
                        .unwrap_or(false)
                    {
                        return Err("the round rolled over".to_string());
                    }
                }
                k if k == FUSION_ROUND_KIND => {
                    let Ok(round) = serde_json::from_value::<NostrEvent>(ev.clone()) else {
                        continue;
                    };
                    let Ok(content) = serde_json::from_str::<Value>(&round.content) else {
                        continue;
                    };
                    if content["roundKey"].as_str() == Some(round_key_hex) {
                        return Ok(round);
                    }
                }
                k if k == nip59::GIFT_WRAP_KIND => {
                    let Ok(gift) = serde_json::from_value::<NostrEvent>(ev.clone()) else {
                        continue;
                    };
                    handle_gift(&gift, players, round_key_hex);
                }
                _ => {}
            }
        }

        if unix_now() > deadline {
            return Err("the registration deadline passed".to_string());
        }
    }
}

/// A fresh gift wrap carrying `content` (kind 21011/21012/21013) from
/// this player to the coordinator — a new event id every time.
fn send_gift(
    pool: &RelayPool,
    p: &LivePlayer,
    kind: u64,
    content: &str,
    coordinator_x: &[u8; 32],
) {
    let rumor = nip59::create_rumor(&p.pub_x, unix_now(), kind, json!([]), content);
    if let Ok(gift) = nip59::wrap_rumor(&rumor, &p.secret, &p.pub_x, coordinator_x, unix_now()) {
        pool.publish(&gift.to_json());
    }
}

/// Route one gift wrap to its player (by p-tag) and process its reply
/// (sealed by the round key, rumor kind 21014).
fn handle_gift(
    gift: &NostrEvent,
    players: &mut [LivePlayer],
    round_key_hex: &str,
) {
    let Some(recipient) = gift
        .tags
        .as_array()
        .and_then(|t| t.first().cloned())
        .and_then(|t| t.get(1).cloned())
        .and_then(|v| v.as_str().map(|s| s.to_string()))
    else {
        return;
    };
    let Some(player) = players
        .iter_mut()
        .position(|p| hex::encode(p.pub_x) == recipient)
    else {
        println!("  intake: gift p-tag {recipient}… is not one of ours");
        return;
    };
    let player = &mut players[player];
    // The round key arrives as 33-byte compressed hex — the x-only
    // seal expectation is bytes [1..33] (drop the 02/03 prefix).
    let Some(round_key_x) = hex::decode(round_key_hex)
        .ok()
        .and_then(|b| b.split_first().map(|(_, xs)| xs.to_vec()))
        .and_then(|xs: Vec<u8>| xs.try_into().ok())
    else {
        return;
    };
    println!(
        "  intake: gift for player {recipient}… (id {}…)",
        &gift.id[..16.min(gift.id.len())]
    );
    match nip59::unwrap_gift_full(gift, &player.secret, Some(&round_key_x), unix_now()) {
        Ok(unwrapped) => {
            if let Err(reason) = process_reply(&unwrapped.rumor, player, round_key_hex) {
                println!("  intake: {reason}");
            }
        }
        Err(reason) => {
            println!(
                "  intake: unwrap FAILED: {reason} (gift age {}s, expected seal {}…)",
                unix_now().saturating_sub(gift.created_at),
                &hex::encode(round_key_x)[..16]
            );
        }
    }
}

/// Parse a verified reply rumor (kind 21014) and advance the player.
fn process_reply(
    rumor: &Value,
    player: &mut LivePlayer,
    round_key_hex: &str,
) -> Result<(), &'static str> {
    if rumor.get("kind").and_then(Value::as_u64) != Some(FUSION_REPLY_KIND) {
        return Err("reply rumor kind ≠ 21014");
    }
    let Ok(reply) = serde_json::from_str::<Value>(
        rumor.get("content").and_then(Value::as_str).unwrap_or(""),
    ) else {
        return Err("reply content is not JSON");
    };
    if let Some(points) = reply.get("noncePoints").and_then(Value::as_array) {
        if player.nonce_points.is_none() {
            let points: Vec<String> = points
                .iter()
                .filter_map(|p| p.as_str().map(|s| s.to_string()))
                .collect();
            if points.len() == player.material.components.len() {
                player.material.make_requests(&points, round_key_hex);
                player.nonce_points = Some(points.clone());
                println!(
                    "player {}… received {} nonce points",
                    &hex::encode(player.pub_x)[..8],
                    points.len()
                );
            }
        }
    } else if let Some(responses) = reply.get("tokenResponses").and_then(Value::as_array) {
        if player.nonce_points.is_some() && !player.tokens_ready {
            let responses: Vec<String> = responses
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            if responses.len() == player.material.components.len() {
                player.material.unblind_tokens(&responses);
                player.tokens_ready = true;
                println!(
                    "player {}… received its 23 token responses",
                    &hex::encode(player.pub_x)[..8]
                );
            }
        }
    } else if let Some(reason) = reply.get("error").and_then(Value::as_str) {
        println!(
            "coordinator rejected player {}…: {}",
            &hex::encode(player.pub_x)[..8],
            reason
        );
    }
    Ok(())
}

fn print_round_receipts(
    round: &NostrEvent,
    players: &[LivePlayer],
    round_key_hex: &str,
    coord_id: &[u8; 32],
) {
    let content: Value = serde_json::from_str(&round.content).unwrap_or(json!({}));
    let list = content["list"].as_array().cloned().unwrap_or_default();
    let session_hash = content["sessionHash"].as_str().unwrap_or_default().to_string();
    let tx = &content["tx"];
    let ours: std::collections::HashSet<String> = players
        .iter()
        .flat_map(|p| p.material.components.iter().map(|c| hex::encode(c.salt)))
        .collect();
    let present = list
        .iter()
        .filter(|c| ours.contains(c["salt"].as_str().unwrap_or_default()))
        .count();
    println!("ROUND EVENT RECEIVED — the live round completed end to end");
    println!("  event id: {}", round.id);
    println!("  round key: {}… (matches the announcement)", &round_key_hex[..16]);
    println!("  session hash: {}…", &session_hash[..16]);
    println!(
        "  published list: {} components — {}/{} of ours present",
        list.len(),
        present,
        ours.len()
    );
    println!(
        "  tx skeleton: {} inputs / {} outputs",
        tx["inputs"].as_array().map(|a| a.len()).unwrap_or(0),
        tx["outputs"].as_array().map(|a| a.len()).unwrap_or(0),
    );
    println!(
        "  signature verifies against the CoordId: {}",
        verify_coordinator_event(round, coord_id)
    );
}
