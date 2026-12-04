// daemons/fusion-coord/src/player.rs
//
// The PLAYER-SIDE obligations of the fusion protocol, in Rust for the
// v0.1 round simulation (the demo binary and the engine tests drive
// full rounds against the REAL coordinator engine). The wallets' own
// player code ports these rules into packages/shared/src/fusion/ next —
// where they join the verifier side behind the same golden vectors.
//
// Per player (CashFusion spec Phase 3, adapted):
//   • 23 components: inputs / outputs / blanks, each with a random salt;
//   • per-component commitments: Hash(Salt, component) + a Pedersen
//     commitment under a fresh nonce + a fresh communication key;
//   • the summed opening (k_total, excess fee) — the excess fee is the
//     player's declared total fee contribution above component fees;
//   • Hash(X) with the secret X kept for the blame phase;
//   • 23 blind-signature requests over Hash(Salt, component) — the
//     anti-stuffing tokens the covert announcements must carry.

use crate::crypto::{
    self, blind_message, commit_amount, component_commit_amount, scalar_hex, unblind_signature,
    BlindedChallenge, ComponentKind, FusionToken,
};
use crate::proof::{proof_plaintext, seal_proof, CommKeyPair, ProofEnvelope};
use crate::round::{
    component_salt_hash, CovertComponent, ComponentBody, ComponentCommitment, Registration,
    RoundParams,
};

/// A synthetic player's full round material.
pub struct PlayerMaterial {
    pub x: [u8; 32],
    pub registration: Registration,
    /// The per-component openings (salt, nonce, amount) — kept private.
    pub openings: Vec<Opening>,
    /// The blind requests, kept until the responses arrive.
    blinded: Vec<BlindedChallenge>,
    /// The unblinded tokens, parallel to the components.
    pub tokens: Vec<FusionToken>,
    /// The finished covert components (not yet submitted).
    pub components: Vec<CovertComponent>,
    /// The communication keys (for the blame phase).
    pub comm_keys: Vec<CommKeyPair>,
}

#[derive(Clone)]
pub struct Opening {
    pub salt: [u8; 32],
    pub nonce_hex: String,
    pub amount: i128,
}

/// Build a complete, honest player for the simulation: `inputs` are
/// (txid, vout, pubkey_hex, amount) UTXOs; the outputs spend
/// (input total − component fees − declared excess) across `n_outputs`
/// synthetic P2WPKH outputs; the rest of the 23-component budget is
/// blanks.
pub fn build_player(
    params: &RoundParams,
    inputs: &[([u8; 32], u32, String, u64)],
    n_outputs: usize,
    declared_excess: i64,
) -> PlayerMaterial {
    assert!(inputs.len() + n_outputs <= params.components_per_player);
    // The demo's synthetic output scripts (indexed placeholders).
    let scripts: Vec<String> = (0..n_outputs)
        .map(|i| format!("0014{}", hex::encode([0x42u8 + i as u8; 20])))
        .collect();
    build_player_scripts(params, inputs, &scripts, declared_excess)
}

/// Build a player with CALLER-SUPPLIED output scripts — the REAL-INPUT
/// mode: the scripts are fresh keys the live player generates (its own
/// addresses), so the fused outputs return to the player's wallet.
/// Amounts are split evenly across `output_scripts` (remainder to the
/// earlier outputs), dust-checked, with the same fee arithmetic.
pub fn build_player_scripts(
    params: &RoundParams,
    inputs: &[([u8; 32], u32, String, u64)],
    output_scripts: &[String],
    declared_excess: i64,
) -> PlayerMaterial {
    assert!(inputs.len() + output_scripts.len() <= params.components_per_player);
    assert!(inputs.len() >= 1 && !output_scripts.is_empty());
    // Fee arithmetic first: total in − declared excess − component fees
    // = what the outputs may spend (all ≥ dust).
    let input_total: u64 = inputs.iter().map(|i| i.3).sum();
    let fee_in = params.input_component_fee() as i128 * inputs.len() as i128;
    let fee_out = params.output_component_fee() as i128 * output_scripts.len() as i128;
    let spendable = input_total as i128 - declared_excess as i128 - fee_in - fee_out;
    assert!(spendable >= (DUST * output_scripts.len() as i128), "outputs fall below dust");

    // Even split (the SYNTHETIC shape — the demo and the tests; the
    // REAL-INPUT mode uses build_player_outputs with a varied,
    // denomination-mixed allocator instead: real fusion outputs are a
    // mix of round amounts and organic remainders, never clones).
    let n = output_scripts.len() as i128;
    let per_output = (spendable / n) as u64;
    let mut remainder = spendable - per_output as i128 * n;
    let outputs: Vec<(String, u64)> = output_scripts
        .iter()
        .map(|s| {
            let mut amount = per_output;
            if remainder > 0 {
                amount += 1;
                remainder -= 1;
            }
            (s.clone(), amount)
        })
        .collect();
    build_player_outputs(params, inputs, &outputs, declared_excess)
}

/// Build a player with CALLER-SUPPLIED output components — (script,
/// amount) pairs with EXPLICIT amounts. The real-input mode's allocator
/// (round denominations + the organic remainder) lands here; the amount
/// arithmetic is asserted EXACT: Σ inputs − declared excess − component
/// fees must equal Σ outputs (the engine's fee-arithmetic check, caught
/// at build time instead of assembly time).
pub fn build_player_outputs(
    params: &RoundParams,
    inputs: &[([u8; 32], u32, String, u64)],
    outputs: &[(String, u64)],
    declared_excess: i64,
) -> PlayerMaterial {
    assert!(inputs.len() + outputs.len() <= params.components_per_player);
    assert!(inputs.len() >= 1 && !outputs.is_empty());

    let input_total: u64 = inputs.iter().map(|i| i.3).sum();
    let fee_in = params.input_component_fee() as i128 * inputs.len() as i128;
    let fee_out = params.output_component_fee() as i128 * outputs.len() as i128;
    let spendable = input_total as i128 - declared_excess as i128 - fee_in - fee_out;
    let out_sum: i128 = outputs.iter().map(|o| o.1 as i128).sum();
    assert_eq!(
        out_sum, spendable,
        "outputs must spend inputs − excess − component fees exactly"
    );
    for (_, amount) in outputs {
        assert!(*amount as i128 >= DUST, "output {amount} below dust");
    }

    let n_outputs = outputs.len();
    let n_blanks = params.components_per_player - inputs.len() - n_outputs;
    let mut openings: Vec<Opening> = Vec::new();
    let mut commitments: Vec<ComponentCommitment> = Vec::new();
    let mut components: Vec<CovertComponent> = Vec::new();
    let mut comm_keys: Vec<CommKeyPair> = Vec::new();
    let push = |kind, value, comp, openings: &mut Vec<Opening>, commitments: &mut Vec<ComponentCommitment>, components: &mut Vec<CovertComponent>, comm_keys: &mut Vec<CommKeyPair>| {
        push_component(params, kind, value, comp, openings, commitments, components, comm_keys);
    };

    // Inputs
    for (txid, vout, pk, amount) in inputs {
        push(
            ComponentKind::Input,
            *amount,
            CovertComponent {
                salt: fresh_salt(),
                body: ComponentBody::Input {
                    txid: *txid,
                    vout: *vout,
                    pubkey_compressed_hex: pk.clone(),
                    amount: *amount,
                },
                token_blinded_point_hex: String::new(),
                token_signature_hex: String::new(),
            },
            &mut openings,
            &mut commitments,
            &mut components,
            &mut comm_keys,
        );
    }
    // Outputs: the caller's explicit (script, amount) components.
    for (script_hex, amount) in outputs {
        let script_hex = script_hex.clone();
        let amount = *amount;
        push(
            ComponentKind::Output,
            amount,
            CovertComponent {
                salt: fresh_salt(),
                body: ComponentBody::Output { script_hex, amount },
                token_blinded_point_hex: String::new(),
                token_signature_hex: String::new(),
            },
            &mut openings,
            &mut commitments,
            &mut components,
            &mut comm_keys,
        );
    }
    // Blanks
    for _ in 0..n_blanks {
        push(
            ComponentKind::Blank,
            0,
            CovertComponent {
                salt: fresh_salt(),
                body: ComponentBody::Blank,
                token_blinded_point_hex: String::new(),
                token_signature_hex: String::new(),
            },
            &mut openings,
            &mut commitments,
            &mut components,
            &mut comm_keys,
        );
    }

    // The summed opening: k_total = Σ nonces; the committed amount is
    // the declared excess fee (inputs−outputs−component fees).
    let total_nonce: k256::Scalar = openings
        .iter()
        .map(|o| crypto::scalar_from_hex(&o.nonce_hex).unwrap())
        .fold(k256::Scalar::ZERO, |a, b| a + b);

    PlayerMaterial {
        x: fresh_salt(), // any 32 random bytes serve as X
        registration: Registration {
            commitments,
            total_nonce_hex: scalar_hex(&total_nonce),
            total_amount: declared_excess,
            x_hash: crypto::sha256(&fresh_salt()), // fixed below
            nonce_points: Vec::new(),
            blind_requests: Vec::new(),
        },
        openings,
        blinded: Vec::new(),
        tokens: Vec::new(),
        components,
        comm_keys,
    }
    .with_x()
}

const DUST: i128 = 546;

fn fresh_salt() -> [u8; 32] {
    let mut s = [0u8; 32];
    use rand_core::RngCore;
    rand_core::OsRng.fill_bytes(&mut s);
    s
}

impl PlayerMaterial {
    /// Fix up X (build_player generates it last so the closure stays
    /// simple): the material above sets a placeholder x_hash; here we
    /// bind the real X.
    fn with_x(mut self) -> Self {
        self.x = fresh_salt();
        self.registration.x_hash = crypto::sha256(&self.x);
        self
    }

    /// Prepare the 23 blind-signature requests against the issued
    /// nonce points (Message 3's requests). The token message for each
    /// component is hex(Hash(Salt, component)) — the binding the covert
    /// announcement carries.
    pub fn make_requests(&mut self, nonce_points: &[String], round_public_hex: &str) {
        assert_eq!(nonce_points.len(), self.components.len());
        self.registration.nonce_points = nonce_points.to_vec();
        for (i, comp) in self.components.iter().enumerate() {
            let message = hex::encode(component_salt_hash(comp));
            let blinded =
                blind_message(&message, &nonce_points[i], round_public_hex, None, None)
                    .expect("valid round key");
            self.registration.blind_requests.push(scalar_hex(&blinded.challenge));
            self.blinded.push(blinded);
        }
    }

    /// Unblind the coordinator's responses into the transferable tokens
    /// (Message 4 → the covert announcements carry them).
    pub fn unblind_tokens(&mut self, responses: &[String]) {
        assert_eq!(responses.len(), self.blinded.len());
        for (i, response_hex) in responses.iter().enumerate() {
            let response = crypto::scalar_from_hex(response_hex).expect("valid response");
            let token = unblind_signature(&self.blinded[i], &response);
            self.components[i].token_blinded_point_hex = token.blinded_point_hex.clone();
            self.components[i].token_signature_hex = scalar_hex(&token.signature_scalar);
            self.tokens.push(token);
        }
    }

    /// Make the blame-phase proof envelopes for the given assignment —
    /// each proof sealed to the assigned verifier's communication key.
    /// `assignment` is parallel to `self.components` (one target per
    /// component, from coordinator.verifier_targets_for).
    pub fn make_proofs(
        &self,
        component_list: &[CovertComponent],
        assignment: &[(usize, usize)],
        comm_pubs: &[&Vec<ComponentCommitment>],
    ) -> Vec<ProofEnvelope> {
        let mut out = Vec::with_capacity(assignment.len());
        for (i, (verifier_player, slot)) in assignment.iter().enumerate() {
            let comp = &self.components[i];
            let list_index = component_list
                .iter()
                .position(|c| c.salt == comp.salt)
                .expect("component present in the final list");
            let opening = &self.openings[i];
            let plaintext = proof_plaintext(
                list_index as u32,
                &opening.salt,
                &opening.nonce_hex,
                opening.amount as i64,
            )
            .expect("76-byte payload fits");
            let verifier_pub = comm_pubs[*verifier_player][*slot].comm_key_hex.clone();
            out.push(seal_proof(&verifier_pub, &plaintext).expect("valid comm key"));
        }
        out
    }
}

fn push_component(
    params: &RoundParams,
    kind: ComponentKind,
    value: u64,
    comp: CovertComponent,
    openings: &mut Vec<Opening>,
    commitments: &mut Vec<ComponentCommitment>,
    components: &mut Vec<CovertComponent>,
    comm_keys: &mut Vec<CommKeyPair>,
) {
    let nonce = crypto::random_scalar();
    let fee = match kind {
        ComponentKind::Input => params.input_component_fee(),
        ComponentKind::Output => params.output_component_fee(),
        ComponentKind::Blank => 0,
    };
    let amount = component_commit_amount(kind, value, fee);
    let commitment_point = commit_amount(&nonce, amount).expect("fresh nonce");
    let commitment_hex = crypto::point_hex_uncompressed(&commitment_point);
    let comm = CommKeyPair::generate();
    let salt_hash = component_salt_hash(&comp);
    openings.push(Opening { salt: comp.salt, nonce_hex: scalar_hex(&nonce), amount });
    commitments.push(ComponentCommitment {
        salt_hash,
        pedersen_hex: commitment_hex,
        comm_key_hex: comm.public_hex.clone(),
    });
    comm_keys.push(comm);
    components.push(comp);
}

/// Alias used by the demo to pretty-print components.
pub fn describe_component(c: &CovertComponent) -> String {
    match &c.body {
        ComponentBody::Input { amount, .. } => format!("input  {} sats", amount),
        ComponentBody::Output { amount, .. } => format!("output {} sats", amount),
        ComponentBody::Blank => "blank".to_string(),
    }
}
