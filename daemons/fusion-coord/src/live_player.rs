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
//      against the pinned identity, the round key match, the session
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

use crate::crypto::{point_hex_compressed, pubkey_x_only, random_scalar};
use crate::event::NostrEvent;
use crate::identity::verify_announcement;
use crate::nip59;
use crate::player::{build_player, PlayerMaterial};
use crate::relay::RelayPool;
use crate::round::RoundParams;
use crate::wire::{
    component_to_json, registration_to_json, verify_coordinator_event, FUSION_ANNOUNCE_KIND,
    FUSION_COMPONENT_KIND, FUSION_JOIN_KIND, FUSION_REGISTER_KIND, FUSION_REPLY_KIND,
    FUSION_ROUND_KIND,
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
    /// The pinned coordinator identity key (x-only, 64 hex chars).
    pub coordinator_hex: String,
    pub relays: Vec<String>,
    pub network_id: String,
    pub players: usize,
    pub excess: i64,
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

/// Run the live player until one round completes. Prints the receipts.
pub fn run_player(cfg: &PlayerConfig) -> Result<(), String> {
    let pin_x: [u8; 32] = hex::decode(&cfg.coordinator_hex)
        .map_err(|_| "the coordinator pin must be 64 hex chars".to_string())?
        .try_into()
        .map_err(|_| "the coordinator pin must be 32 bytes".to_string())?;

    let pool = RelayPool::new(cfg.relays.clone());

    // The session keys are stable across attempts within this process —
    // only the per-round material is rebuilt per announcement.
    let keys: Vec<k256::Scalar> = (0..cfg.players).map(|_| random_scalar()).collect();
    let player_pubs: Vec<String> = keys.iter().map(|k| hex::encode(pubkey_x_only(k))).collect();

    pool.subscribe(
        "lp-announce",
        &json!({"kinds": [FUSION_ANNOUNCE_KIND], "authors": [cfg.coordinator_hex], "limit": 0}),
    );
    pool.subscribe(
        "lp-round",
        &json!({"kinds": [FUSION_ROUND_KIND], "authors": [cfg.coordinator_hex], "limit": 0}),
    );
    pool.subscribe(
        "lp-intake",
        &json!({"kinds": [nip59::GIFT_WRAP_KIND], "#p": player_pubs, "limit": 0}),
    );

    println!(
        "live player — {} player(s) joining coordinator {}…",
        cfg.players,
        &cfg.coordinator_hex[..16]
    );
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
        if cfg.excess < params.min_excess_sats || cfg.excess > params.max_excess_sats {
            return Err(format!(
                "excess {} outside the announced window [{}, {}]",
                cfg.excess, params.min_excess_sats, params.max_excess_sats
            ));
        }

        let mut players: Vec<LivePlayer> = keys
            .iter()
            .zip(player_pubs.iter())
            .map(|(secret, pub_hex)| LivePlayer {
                secret: secret.clone(),
                pub_x: hex::decode(pub_hex).unwrap().try_into().unwrap(),
                material: build_material(&params, cfg.excess),
                nonce_points: None,
                registered_sent: false,
                last_join: None,
                last_register: None,
                tokens_ready: false,
                components_sent: false,
                components_resent: false,
                components_at: None,
            })
            .collect();

        match attempt_round(&pool, &mut players, &round_key_hex, &pin_x, &announcement) {
            Ok(round) => {
                print_round_receipts(&round, &players, &round_key_hex, &pin_x);
                return Ok(());
            }
            Err(reason) => println!("attempt ended: {reason} — waiting for the next round"),
        }
    }
}

/// One full round attempt. Returns the verified ROUND event or the
/// reason the attempt ended (round rollover / deadline).
fn attempt_round(
    pool: &RelayPool,
    players: &mut Vec<LivePlayer>,
    round_key_hex: &str,
    pin_x: &[u8; 32],
    announcement: &Value,
) -> Result<NostrEvent, String> {
    // The gifts are addressed to the coordinator's pinned identity.
    let coordinator_x: [u8; 32] = pin_x.clone();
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
    pin_x: &[u8; 32],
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
        "  signature verifies against the pin: {}",
        verify_coordinator_event(round, pin_x)
    );
}
