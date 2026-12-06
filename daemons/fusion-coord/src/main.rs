// daemons/fusion-coord/src/main.rs
//
// The daemon entrypoint. v0.1 ships two modes:
//
//   fusion-coord keygen   — generate a fresh coordinator identity key
//                            (the wallets' PIN is its public half).
//
//   fusion-coord demo     — run a FULL simulated fusion round through
//                            the real engine: 3 synthetic players, 23
//                            components each, blind-token issuance,
//                            homomorphic balance checks, covert
//                            component intake, shuffled assembly, the
//                            session hash, the OP_RETURN tx skeleton,
//                            the deterministic blame assignment, sealed
//                            proofs, and a full proof-verification pass.
//                            Exit 0 = the round completed clean.
//
//   fusion-coord serve    — the live coordinator loop over public
//                            Nostr relays: signed announcements, the
//                            gift-wrapped join/register/component
//                            intake, sealed replies, and the published
//                            round artifacts. Flags:
//                              --secret-file <path>   identity secret (required)
//                              --secret-env <name>   ...or read it from this
//                                                    environment variable
//                                                    (the container/Flux
//                                                    shape: the secret is
//                                                    materialized to a
//                                                    mode-600 temp file at
//                                                    boot; --secret-file
//                                                    and --secret-env are
//                                                    alternatives, last
//                                                    one wins)
//                              --relays <url,url,…>  default: the family's
//                                                    verified public set
//                              --network <id>        default: signet
//                              --tier <sats>         default: 100000000 (1 ECX)
//                              --kind <n>            announcement kind
//                                                    (default 21010, the
//                                                    v0.2 review band)
//
//   fusion-coord player   — a live player joining a serving
//                            coordinator over the real relays: the
//                            complete wire flow (join → register →
//                            components → the published round), with
//                            fresh-wrap retries and automatic
//                            re-joining on round rollover. Flags:
//                              --coordinator <hex>   the coordinator's CoordId (required)
//                              --relays <url,url,…>  default: the same set
//                              --network <id>        default: signet
//                              --players <n>        synthetic players
//                                                    (default 3 — a pool
//                                                    minimum)
//                              --excess <sats>      declared excess fee
//                                                    (default 45)

use fusion_coord::crypto;
use fusion_coord::identity::CoordinatorIdentity;
use fusion_coord::live_player::{WalletPlayer, WalletUtxo};
use fusion_coord::player::{build_player, describe_component};
use fusion_coord::round::{RoundCoordinator, RoundParams};
use fusion_coord::serve::{ServeConfig};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "demo".to_string());
    match mode.as_str() {
        "keygen" => {
            let id = CoordinatorIdentity::generate();
            println!("coordinator identity generated");
            println!("  public  (the CoordId — ship this in the wallets' trust list):");
            println!("    {}", id.public_hex);
            println!("  secret  (never leaves the daemon — store it now):");
            println!("    {}", crypto::scalar_hex(&id.secret));
        }
        "demo" => demo(),
        "serve" => serve(),
        "player" => player(),
        "spend" => spend(),
        other => {
            eprintln!("unknown mode: {other} (keygen | demo | serve | player | spend)");
            std::process::exit(2);
        }
    }
}

/// SPEND MODE — a minimal multi-input P2WPKH spender, the on-chain
/// exercise of the BIP-143 layer: build, sign, and (unless --dry)
/// broadcast a real transaction. This is the split/sweep tool for the
/// fusion rounds (N funded UTXOs under M keys → N player UTXOs — the
/// real-world redistribution shape) and doubles as the on-chain proof
/// of the signer before a live round: if a split confirms, the same
/// code path signs the fusion tx correctly. `--utxo` and `--key` are
/// REPEATABLE and pair one-to-one in order (input i is signed by key i).
///
///   fusion-coord spend --utxo txid:vout:amount --key <hex> [--utxo … --key …] \
///                     --fee <sats> --out <scripthex>:<amount [--out …] \
///                     [--url <esplora base>] [--dry]
fn spend() {
    let args: Vec<String> = std::env::args().skip(2).collect();
    let mut utxos: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    let mut fee: u64 = 0;
    let mut outs: Vec<(String, u64)> = Vec::new();
    let mut url = "https://explorer.signet.drivechain.info".to_string();
    let mut dry = false;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let value = |i: &mut usize| -> Option<String> {
            *i += 1;
            args.get(*i).cloned()
        };
        match arg.as_str() {
            "--utxo" => utxos.push(value(&mut i).expect("--utxo needs txid:vout:amount")),
            "--key" => keys.push(value(&mut i).expect("--key needs a 32-byte hex")),
            "--fee" => fee = value(&mut i).expect("--fee needs sats").parse().expect("--fee must be a number"),
            "--out" => {
                let o = value(&mut i).expect("--out needs scripthex:amount");
                let (script, amount) = o.rsplit_once(':').expect("--out needs scripthex:amount");
                outs.push((script.to_string(), amount.parse().expect("--out amount must be a number")));
            }
            "--url" => url = value(&mut i).expect("--url needs a base URL"),
            "--dry" => dry = true,
            other => {
                eprintln!("unknown spend flag: {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    if utxos.is_empty() || outs.is_empty() {
        eprintln!("spend: at least one --utxo and one --out are required");
        std::process::exit(2);
    }
    if utxos.len() != keys.len() {
        eprintln!("spend: --utxo and --key must pair one-to-one (got {} / {})", utxos.len(), keys.len());
        std::process::exit(2);
    }
    let mut inputs = Vec::with_capacity(utxos.len());
    let mut key_bytes: Vec<[u8; 32]> = Vec::with_capacity(keys.len());
    let mut total_in: u64 = 0;
    for (u, k) in utxos.iter().zip(keys.iter()) {
        let parts: Vec<&str> = u.split(':').collect();
        if parts.len() != 3 {
            eprintln!("spend: --utxo must be txid:vout:amount (got {u})");
            std::process::exit(2);
        }
        let key: [u8; 32] = hex::decode(k.trim_start_matches("0x"))
            .expect("key is hex")
            .try_into()
            .expect("key must be 32 bytes");
        let secret = crypto::scalar_from_bytes_strict(&key).expect("key is a valid secp256k1 scalar");
        let pubkey_hex = crypto::point_hex_compressed(&(k256::ProjectivePoint::GENERATOR * secret));
        let amount: u64 = parts[2].parse().expect("utxo amount must be a number");
        total_in += amount;
        key_bytes.push(key);
        inputs.push(fusion_coord::bip143::CtxInput {
            txid: hex::decode(parts[0]).expect("txid is hex").try_into().expect("txid must be 32 bytes"),
            vout: parts[1].parse().expect("vout must be a number"),
            amount,
            pubkey: hex::decode(&pubkey_hex).expect("pubkey hex"),
            sequence: fusion_coord::bip143::SEQUENCE_RBF,
            sig: None,
        });
    }
    let outs_sum: u64 = outs.iter().map(|(_, a)| *a).sum();
    if outs_sum + fee != total_in {
        eprintln!("spend: inputs {total_in} ≠ outputs {outs_sum} + fee {fee} (off by {})", total_in as i128 - outs_sum as i128 - fee as i128);
        std::process::exit(2);
    }
    let mut tx = fusion_coord::bip143::ConsensusTx {
        version: fusion_coord::bip143::TX_VERSION,
        locktime: 0,
        inputs,
        outputs: outs
            .into_iter()
            .map(|(script_hex, amount)| fusion_coord::bip143::CtxOutput {
                script: hex::decode(&script_hex).expect("output script is hex"),
                amount,
            })
            .collect(),
    };
    for (idx, key) in key_bytes.iter().enumerate() {
        let sig = tx.sign_input(idx, key).expect("signing");
        assert!(tx.verify_sig_at(idx, &sig), "self-verification");
    }
    let raw = tx.hex();
    println!("spend tx built and signed:");
    println!("  txid : {}", tx.txid_hex());
    println!("  inputs: {} · fee: {} sats · {} B", tx.inputs.len(), tx.fee_sats(), raw.len() / 2);
    if dry {
        println!("  raw  : {raw}");
        return;
    }
    match fusion_coord::bip143::broadcast(&raw, &url) {
        Ok(resp) => println!("  chain: {resp}"),
        Err(e) => {
            eprintln!("spend: broadcast failed: {e}");
            std::process::exit(1);
        }
    }
}

fn serve() {
    let args: Vec<String> = std::env::args().skip(2).collect();
    let mut cfg = ServeConfig::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let value = |i: &mut usize| -> Option<String> {
            *i += 1;
            args.get(*i).cloned()
        };
        match arg.as_str() {
            "--secret-file" => cfg.secret_file = value(&mut i).expect("--secret-file needs a path"),
            "--secret-env" => {
                let var = value(&mut i).expect("--secret-env needs a variable name");
                let secret = std::env::var(&var)
                    .unwrap_or_else(|_| panic!("serve: --secret-env: environment variable {var} is not set"));
                // Materialize the env secret to a mode-600 temp file — the
                // container shape (Flux enterprise secrets arrive as env
                // vars; nothing else may persist the key).
                let path = std::env::temp_dir()
                    .join(format!("fusion-coord-secret-{}", std::process::id()));
                {
                    use std::io::Write;
                    use std::os::unix::fs::OpenOptionsExt;
                    let mut f = std::fs::OpenOptions::new()
                        .write(true)
                        .create(true)
                        .truncate(true)
                        .mode(0o600)
                        .open(&path)
                        .unwrap_or_else(|e| panic!("serve: cannot create {}: {e}", path.display()));
                    f.write_all(secret.trim().as_bytes())
                        .unwrap_or_else(|e| panic!("serve: cannot write {}: {e}", path.display()));
                }
                cfg.secret_file = path.display().to_string();
            }
            "--relays" => {
                cfg.relays = value(&mut i)
                    .expect("--relays needs a comma list")
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "--network" => cfg.network_id = value(&mut i).expect("--network needs an id"),
            "--tier" => {
                cfg.tier_sats = value(&mut i)
                    .expect("--tier needs a sat amount")
                    .parse()
                    .expect("--tier must be a number")
            }
            "--kind" => {
                cfg.announce_kind = value(&mut i)
                    .expect("--kind needs a number")
                    .parse()
                    .expect("--kind must be a number")
            }
            "--min-players" => {
                cfg.min_players = value(&mut i)
                    .expect("--min-players needs a number")
                    .parse()
                    .expect("--min-players must be a number")
            }
            "--max-players" => {
                cfg.max_players = value(&mut i)
                    .expect("--max-players needs a number")
                    .parse()
                    .expect("--max-players must be a number")
            }
            other => {
                eprintln!("unknown serve flag: {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    if cfg.secret_file.is_empty() {
        eprintln!("serve: --secret-file <path> is required (fusion-coord keygen output)");
        std::process::exit(2);
    }
    if let Err(e) = fusion_coord::serve::serve(&cfg) {
        eprintln!("serve: {e}");
        std::process::exit(1);
    }
}

fn player() {
    let args: Vec<String> = std::env::args().skip(2).collect();
    let mut cfg = fusion_coord::live_player::PlayerConfig {
        coordinator_hex: String::new(),
        relays: fusion_coord::serve::DEFAULT_RELAYS.iter().map(|s| s.to_string()).collect(),
        network_id: "signet".to_string(),
        players: 3,
        excess: 45,
        wallet: None,
        chain_url: "https://explorer.signet.drivechain.info".to_string(),
        receipts_file: None,
        one_attempt: false,
        fraction: 0.5,
    };
    // REAL-INPUT mode: repeatable --real-utxo/--real-key pairs (one
    // player per pair, funding its round input on-chain).
    let mut real_utxos: Vec<String> = Vec::new();
    let mut real_keys: Vec<String> = Vec::new();
    let mut wallet_file: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let value = |i: &mut usize| -> Option<String> {
            *i += 1;
            args.get(*i).cloned()
        };
        match arg.as_str() {
            "--coordinator" => {
                cfg.coordinator_hex = value(&mut i).expect("--coordinator needs the CoordId")
            }
            "--relays" => {
                cfg.relays = value(&mut i)
                    .expect("--relays needs a comma list")
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "--network" => cfg.network_id = value(&mut i).expect("--network needs an id"),
            "--players" => {
                cfg.players = value(&mut i)
                    .expect("--players needs a number")
                    .parse()
                    .expect("--players must be a number")
            }
            "--excess" => {
                cfg.excess = value(&mut i)
                    .expect("--excess needs a sat amount")
                    .parse()
                    .expect("--excess must be a number")
            }
            "--real-utxo" => real_utxos.push(value(&mut i).expect("--real-utxo needs txid:vout:amount")),
            "--real-key" => real_keys.push(value(&mut i).expect("--real-key needs a 32-byte key hex")),
            "--wallet" => wallet_file = Some(value(&mut i).expect("--wallet needs a path")),
            "--receipts-file" => {
                cfg.receipts_file = Some(value(&mut i).expect("--receipts-file needs a path"))
            }
            "--one-attempt" => cfg.one_attempt = true,
            "--fraction" => {
                cfg.fraction = value(&mut i)
                    .expect("--fraction needs a probability")
                    .parse()
                    .expect("--fraction must be a number in [0, 1]")
            }
            "--chain-url" => cfg.chain_url = value(&mut i).expect("--chain-url needs a base URL"),
            other => {
                eprintln!("unknown player flag: {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    if !real_utxos.is_empty() {
        if real_utxos.len() != real_keys.len() {
            eprintln!("player: --real-utxo and --real-key must pair one-to-one (got {} / {})", real_utxos.len(), real_keys.len());
            std::process::exit(2);
        }
        let mut wallet = Vec::with_capacity(real_utxos.len());
        for (utxo, key) in real_utxos.iter().zip(real_keys.iter()) {
            let parts: Vec<&str> = utxo.split(':').collect();
            if parts.len() != 3 {
                eprintln!("player: --real-utxo must be txid:vout:amount (got {utxo})");
                std::process::exit(2);
            }
            wallet.push(WalletPlayer {
                key_hex: key.trim_start_matches("0x").to_string(),
                excess: None,
                outputs: None,
                utxos: vec![WalletUtxo {
                    txid_hex: parts[0].to_string(),
                    vout: parts[1].parse().expect("vout must be a number"),
                    amount: parts[2].parse().expect("amount must be a number"),
                    key_hex: None,
                }],
            });
        }
        cfg.wallet = Some(wallet);
    }
    // The --wallet file: the full real-world spec — per-player keys,
    // UTXO lists, excesses, and output counts.
    if let Some(path) = wallet_file {
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("player: cannot read --wallet {path}: {e}");
            std::process::exit(2);
        });
        let entries: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap_or_else(|e| {
            eprintln!("player: --wallet must be a JSON array of player objects: {e}");
            std::process::exit(2);
        });
        let mut wallet = Vec::with_capacity(entries.len());
        for (i, e) in entries.iter().enumerate() {
            let utxos: Vec<WalletUtxo> = e["utxos"]
                .as_array()
                .unwrap_or_else(|| panic!("player {i}: no utxos array"))
                .iter()
                .map(|u| WalletUtxo {
                    txid_hex: u["txid"].as_str().expect("utxo txid").to_string(),
                    vout: u["vout"].as_u64().expect("utxo vout") as u32,
                    amount: u["amount"].as_u64().expect("utxo amount"),
                    key_hex: u["keyHex"]
                        .as_str()
                        .map(|k| k.trim_start_matches("0x").to_string()),
                })
                .collect();
            wallet.push(WalletPlayer {
                key_hex: e["keyHex"].as_str().expect("keyHex").trim_start_matches("0x").to_string(),
                excess: e["excess"].as_i64(),
                outputs: e["outputs"].as_u64().map(|o| o as usize),
                utxos,
            });
        }
        cfg.wallet = Some(wallet);
    }
    if cfg.coordinator_hex.is_empty() {
        eprintln!("player: --coordinator <coord-id-hex> is required");
        std::process::exit(2);
    }
    if let Err(e) = fusion_coord::live_player::run_player(&cfg) {
        eprintln!("player: {e}");
        std::process::exit(1);
    }
}

fn demo() {
    println!("eCash Fusion coordinator daemon v0.1 — synthetic round demo");
    println!();

    let params = RoundParams::tier_default(100_000_000); // the 1 ECX tier
    let identity = CoordinatorIdentity::generate();
    let mut coord = RoundCoordinator::new(params.clone(), identity.clone());

    // Phase 1: the signed announcement (the CoordId, fresh round key).
    let announcement = coord.announcement(1_797_000_000);
    println!("announcement event id: {}", announcement["id"].as_str().unwrap());
    println!("  round key: {}", coord.round_keypair.public_hex);
    assert!(fusion_coord::identity::verify_announcement(
        &announcement,
        &identity.public_hex
    ));
    println!("  announcement verifies against the CoordId ✓");
    println!();

    // Three honest players.
    let mut players = Vec::new();
    for i in 0..3u8 {
        let inputs = vec![
            (
                [0x11 * (i + 1); 32],
                0u32,
                crypto::point_hex_compressed(&(k256::ProjectivePoint::GENERATOR
                    * crypto::random_scalar())),
                500_000_000u64,
            ),
            (
                [0x22 * (i + 1); 32],
                1u32,
                crypto::point_hex_compressed(&(k256::ProjectivePoint::GENERATOR
                    * crypto::random_scalar())),
                400_000_000u64,
            ),
        ];
        players.push(build_player(&params, &inputs, 7, 45));
    }
    println!("built {} players × {} components each", players.len(), params.components_per_player);

    // Phase 2+3: nonce issuance → requests → registration → responses.
    for p in players.iter_mut() {
        let nonce_points = coord.issue_nonces(params.components_per_player);
        p.make_requests(&nonce_points, &coord.round_keypair.public_hex);
    }
    for i in 0..players.len() {
        let responses = {
            let reg = &players[i].registration;
            coord
                .register(reg)
                .unwrap_or_else(|e| panic!("player {i} rejected: {e:?}"))
        };
        players[i].unblind_tokens(&responses);
    }
    println!("registered {} players — homomorphic balance checks passed, {} tokens issued",
        3, 3 * params.components_per_player);

    // Phase 5: covert announcements.
    let mut announced = 0usize;
    for p in &players {
        for c in &p.components {
            let accepted = coord.accept_component(c).expect("honest component accepted");
            if accepted {
                announced += 1;
            }
        }
    }
    println!("covert announcements accepted: {announced}");

    // Phase 6: assembly.
    let list = coord.finalize_components().expect("assembly clean");
    let skeleton = coord.tx_skeleton().expect("skeleton");
    let session_hash = coord.session_hash.unwrap();
    println!("session hash: {}", hex::encode(session_hash));
    println!(
        "tx skeleton: {} inputs, {} outputs (OP_RETURN anchor first), fee = component fees + declared excess",
        skeleton.inputs.len(),
        skeleton.outputs.len() - 1
    );
    println!("  shuffled list, first 5: ");
    for c in list.iter().take(5) {
        println!("    {}", describe_component(c));
    }

    // Phase 9: blame machinery — assignment, sealed proofs, verification.
    let comm_pubs: Vec<&Vec<fusion_coord::round::ComponentCommitment>> = vec![
        &players[0].registration.commitments,
        &players[1].registration.commitments,
        &players[2].registration.commitments,
    ];
    let mut proofs_ok = 0usize;
    let mut envelopes_total = 0usize;
    for (prover_index, p) in players.iter().enumerate() {
        let assignment = coord.verifier_targets_for(prover_index, &p.x);
        assert_eq!(assignment.len(), params.components_per_player);
        let envelopes = p.make_proofs(&list, &assignment, &comm_pubs);
        // Every assigned verifier opens (with the key at ITS slot) and
        // checks each proof against the prover's commitments.
        for (slot, ((verifier_player, verifier_slot), envelope)) in
            assignment.iter().zip(envelopes.iter()).enumerate()
        {
            let verifier_key = &players[*verifier_player].comm_keys[*verifier_slot].secret;
            let opened = fusion_coord::proof::open_proof(verifier_key, envelope)
                .expect("honest proof opens");
            let parsed = fusion_coord::proof::parse_proof_plaintext(&opened).expect("well-formed");
            coord
                .check_proof(prover_index, slot, &parsed, &list)
                .unwrap_or_else(|e| panic!("honest proof failed: {e}"));
            proofs_ok += 1;
        }
        envelopes_total += envelopes.len();
    }
    println!(
        "blame machinery: {envelopes_total} sealed proofs, {proofs_ok} verified clean"
    );
    println!();
    println!("ROUND COMPLETE — the engine verified every player blindly (Pedersen),");
    println!("every component (tokens + salt hashes), and every proof (ECDH envelopes).");
}
