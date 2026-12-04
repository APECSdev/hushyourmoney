// daemons/fusion-coord/src/bip143.rs
//
// The ON-CHAIN TRANSACTION LAYER — the BIP-143 signature-verification
// tranche: consensus serialization, the v0 P2WPKH sighash, ECDSA
// signing + verification (RFC-6979 deterministic, low-S), witness
// assembly, the txid, the broadcast client, and the chain probe.
//
// Parity targets (both pinned byte-for-byte in tests/bip143_tests.rs):
//   • the official BIP-143 "Native P2WPKH" vector (the sighash, the
//     sub-hashes, and the signature under the published key);
//   • the WALLETS' golden vector — the @sidecoin/shared builder's
//     node-verified golden hex (testmempoolaccept-validated code
//     path): this module reproduces the wallets' signed bytes and
//     txid EXACTLY, so a fusion tx signed here is a tx the wallets'
//     code would produce.
//
// The fusion consensus constants (the fields every signer must agree
// on before any signature exists — the skeleton carries only the
// input/output LIST, so these are pinned protocol constants, documented
// in the EIP §5):
//   nVersion  = 2         (the wallets' builder default)
//   nSequence = 0xfffffffd (RBF, the wallets' enableRbf default)
//   nLockTime = 0         (the wallets' builder default; the eCash
//                          mainnet replay marker 499999998 is a
//                          deliberate per-network override there — NOT
//                          applied on signet, where the chain's own
//                          faucet tx is a plain version-2 transaction,
//                          measured 2026-12-05)
// Every player signs the identical transaction built from the
// published skeleton + these constants; the coordinator verifies
// each signature against that exact transaction, assembles the
// witnesses, and broadcasts.

use crate::round::TxSkeleton;
use k256::ecdsa::signature::hazmat::PrehashSigner;
use k256::ecdsa::signature::hazmat::PrehashVerifier;
use k256::ecdsa::{Signature, SigningKey, VerifyingKey};

/// The pinned consensus fields (see the module comment — EIP §5).
pub const TX_VERSION: u32 = 2;
pub const SEQUENCE_RBF: u32 = 0xffff_fffd;
pub const SIGHASH_ALL: u8 = 0x01;

// ---- hashing ------------------------------------------------------------

fn sha256d(bytes: &[u8]) -> [u8; 32] {
    let mid = {
        use sha2::Digest;
        let mut h = sha2::Sha256::new();
        h.update(bytes);
        h.finalize()
    };
    let mut h = sha2::Sha256::new();
    use sha2::Digest;
    h.update(mid);
    h.finalize().into()
}

/// hash160 — the P2WPKH witness program (ripemd160 ∘ sha256).
pub fn hash160(pubkey: &[u8]) -> [u8; 20] {
    // ripemd 0.1 and sha2 0.10 share the digest-0.10 `Digest` trait —
    // one import serves both hashers.
    use ripemd::{Digest, Ripemd160};
    let sha: [u8; 32] = {
        let mut h = sha2::Sha256::new();
        h.update(pubkey);
        h.finalize().into()
    };
    let mut h = Ripemd160::new();
    h.update(sha);
    h.finalize().into()
}

fn compact_size(n: usize) -> Vec<u8> {
    if n < 0xfd {
        vec![n as u8]
    } else if n <= 0xffff {
        let mut v = vec![0xfd];
        v.extend_from_slice(&(n as u16).to_le_bytes());
        v
    } else {
        let mut v = vec![0xfe];
        v.extend_from_slice(&(n as u32).to_le_bytes());
        v
    }
}

// ---- the transaction ----------------------------------------------------

/// One consensus-level input. `txid` is DISPLAY order (the order the
/// wire, explorers, and the component list use) — serialization
/// reverses it, the parity convention of every Bitcoin tool.
#[derive(Clone)]
pub struct CtxInput {
    pub txid: [u8; 32],
    pub vout: u32,
    pub amount: u64,
    /// The 33-byte compressed pubkey the component declared (the
    /// P2WPKH the input spends and the signature key).
    pub pubkey: Vec<u8>,
    pub sequence: u32,
    /// The DER signature + hashtype byte, set at signing.
    pub sig: Option<Vec<u8>>,
}

#[derive(Clone)]
pub struct CtxOutput {
    pub script: Vec<u8>,
    pub amount: u64,
}

#[derive(Clone)]
pub struct ConsensusTx {
    pub version: u32,
    pub inputs: Vec<CtxInput>,
    pub outputs: Vec<CtxOutput>,
    pub locktime: u32,
}

impl ConsensusTx {
    /// The consensus core (no witness) — the txid preimage.
    pub fn serialize_core(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&compact_size(self.inputs.len()));
        for i in &self.inputs {
            let mut txid_le = i.txid; // display → wire LE
            txid_le.reverse();
            out.extend_from_slice(&txid_le);
            out.extend_from_slice(&i.vout.to_le_bytes());
            out.push(0x00); // empty scriptSig (native segwit)
            out.extend_from_slice(&i.sequence.to_le_bytes());
        }
        out.extend_from_slice(&compact_size(self.outputs.len()));
        for o in &self.outputs {
            out.extend_from_slice(&o.amount.to_le_bytes());
            out.extend_from_slice(&compact_size(o.script.len()));
            out.extend_from_slice(&o.script);
        }
        out.extend_from_slice(&self.locktime.to_le_bytes());
        out
    }

    /// The full signed serialization (marker + flag + witnesses).
    /// Unsigned inputs carry an EMPTY witness stack (0 items) — the
    /// same shape the BIP-143 example serializes its unsigned input.
    pub fn serialize_full(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.version.to_le_bytes());
        out.push(0x00); // segwit marker
        out.push(0x01); // segwit flag
        out.extend_from_slice(&compact_size(self.inputs.len()));
        for i in &self.inputs {
            let mut txid_le = i.txid;
            txid_le.reverse();
            out.extend_from_slice(&txid_le);
            out.extend_from_slice(&i.vout.to_le_bytes());
            out.push(0x00);
            out.extend_from_slice(&i.sequence.to_le_bytes());
        }
        out.extend_from_slice(&compact_size(self.outputs.len()));
        for o in &self.outputs {
            out.extend_from_slice(&o.amount.to_le_bytes());
            out.extend_from_slice(&compact_size(o.script.len()));
            out.extend_from_slice(&o.script);
        }
        for i in &self.inputs {
            match &i.sig {
                None => out.push(0x00), // empty witness stack
                Some(sig) => {
                    out.push(0x02); // two witness items
                    out.extend_from_slice(&compact_size(sig.len()));
                    out.extend_from_slice(sig);
                    out.extend_from_slice(&compact_size(i.pubkey.len()));
                    out.extend_from_slice(&i.pubkey);
                }
            }
        }
        out.extend_from_slice(&self.locktime.to_le_bytes());
        out
    }

    /// The txid — sha256d of the core, displayed little-endian (the
    /// consensus txid: witness data never enters it, so every player
    /// knows the broadcast txid from the skeleton alone).
    pub fn txid(&self) -> [u8; 32] {
        let mut id = sha256d(&self.serialize_core());
        id.reverse();
        id
    }

    pub fn txid_hex(&self) -> String {
        hex::encode(self.txid())
    }

    pub fn hex(&self) -> String {
        hex::encode(self.serialize_full())
    }

    /// The BIP-143 v0 P2WPKH sighash preimage for SIGHASH_ALL at
    /// `index` — public for cross-implementation vector regen and
    /// debugging (it is the documented BIP-143 field list, verbatim).
    pub fn sighash_v0_preimage(&self, index: usize) -> Vec<u8> {
        let mut prevouts = Vec::new();
        let mut sequences = Vec::new();
        for i in &self.inputs {
            let mut txid_le = i.txid;
            txid_le.reverse();
            prevouts.extend_from_slice(&txid_le);
            prevouts.extend_from_slice(&i.vout.to_le_bytes());
            sequences.extend_from_slice(&i.sequence.to_le_bytes());
        }
        let mut outputs = Vec::new();
        for o in &self.outputs {
            outputs.extend_from_slice(&o.amount.to_le_bytes());
            outputs.extend_from_slice(&compact_size(o.script.len()));
            outputs.extend_from_slice(&o.script);
        }
        let hash_prevouts = sha256d(&prevouts);
        let hash_sequence = sha256d(&sequences);
        let hash_outputs = sha256d(&outputs);
        let input = &self.inputs[index];
        // scriptCode = 0x1976a914{hash160(pubkey)}88ac
        let mut script_code = vec![0x19, 0x76, 0xa9, 0x14];
        script_code.extend_from_slice(&hash160(&input.pubkey));
        script_code.extend_from_slice(&[0x88, 0xac]);
        let mut preimage = Vec::new();
        preimage.extend_from_slice(&self.version.to_le_bytes());
        preimage.extend_from_slice(&hash_prevouts);
        preimage.extend_from_slice(&hash_sequence);
        let mut txid_le = input.txid;
        txid_le.reverse();
        preimage.extend_from_slice(&txid_le);
        preimage.extend_from_slice(&input.vout.to_le_bytes());
        preimage.extend_from_slice(&script_code);
        preimage.extend_from_slice(&input.amount.to_le_bytes());
        preimage.extend_from_slice(&input.sequence.to_le_bytes());
        preimage.extend_from_slice(&hash_outputs);
        preimage.extend_from_slice(&self.locktime.to_le_bytes());
        preimage.extend_from_slice(&[SIGHASH_ALL, 0x00, 0x00, 0x00]); // nHashType LE
        preimage
    }

    /// The BIP-143 v0 P2WPKH sighash for SIGHASH_ALL at `index`.
    pub fn sighash_v0(&self, index: usize) -> [u8; 32] {
        sha256d(&self.sighash_v0_preimage(index))
    }

    /// Sign input `index` with `secret` (32-byte scalar): RFC-6979
    /// deterministic, low-S, DER + the hashtype byte. Sets the input's
    /// witness signature.
    pub fn sign_input(&mut self, index: usize, secret: &[u8; 32]) -> Result<Vec<u8>, String> {
        let sighash = self.sighash_v0(index);
        let sk = SigningKey::from_bytes(secret.into()).map_err(|e| format!("bad key: {e}"))?;
        let raw: Signature = sk
            .sign_prehash(&sighash)
            .map_err(|e| format!("signing failed: {e}"))?;
        let sig = raw.normalize_s().unwrap_or(raw); // enforce low-S
        let mut der = sig.to_der().as_bytes().to_vec();
        der.push(SIGHASH_ALL);
        self.inputs[index].sig = Some(der.clone());
        Ok(der)
    }

    /// Verify a signature (DER + hashtype byte) against input `index`
    /// of THIS transaction — the coordinator's verification path. The
    /// pubkey must match the component's declared pubkey.
    pub fn verify_sig_at(&self, index: usize, sig_with_type: &[u8]) -> bool {
        let Some(input) = self.inputs.get(index) else { return false };
        if sig_with_type.len() < 9 || *sig_with_type.last().unwrap() != SIGHASH_ALL {
            return false;
        }
        let der = &sig_with_type[..sig_with_type.len() - 1];
        let Ok(sig) = Signature::from_der(der) else { return false };
        let Ok(vk) = VerifyingKey::from_sec1_bytes(&input.pubkey) else { return false };
        vk.verify_prehash(&self.sighash_v0(index), &sig).is_ok()
    }

    /// The total fee (inputs − outputs) in sats.
    pub fn fee_sats(&self) -> i128 {
        let total_in: i128 = self.inputs.iter().map(|i| i.amount as i128).sum();
        let total_out: i128 = self.outputs.iter().map(|o| o.amount as i128).sum();
        total_in - total_out
    }
}

/// Build the consensus transaction from the published skeleton under
/// the pinned consensus constants — the exact transaction every
/// player signs and the coordinator assembles. The inputs' declared
/// pubkeys + amounts (from the component list) are the sighash
/// material; the skeleton's output order is the published list order
/// (OP_RETURN session-hash anchor first).
pub fn skeleton_to_tx(skeleton: &TxSkeleton) -> ConsensusTx {
    ConsensusTx {
        version: TX_VERSION,
        locktime: 0,
        inputs: skeleton
            .inputs
            .iter()
            .map(|i| CtxInput {
                txid: i.txid,
                vout: i.vout,
                amount: i.amount,
                pubkey: hex::decode(&i.pubkey_compressed_hex).unwrap_or_default(),
                sequence: SEQUENCE_RBF,
                sig: None,
            })
            .collect(),
        outputs: skeleton
            .outputs
            .iter()
            .map(|o| CtxOutput {
                script: hex::decode(&o.script_hex).unwrap_or_default(),
                amount: o.amount,
            })
            .collect(),
    }
}

/// Broadcast a signed raw tx to an esplora-style API
/// (`POST {url}/api/tx`, body = the raw hex). Returns the response
/// body (the txid on success).
pub fn broadcast(raw_hex: &str, base_url: &str) -> Result<String, String> {
    let url = format!("{}/api/tx", base_url.trim_end_matches('/'));
    let resp = ureq::post(&url)
        .set("Content-Type", "text/plain")
        .timeout(std::time::Duration::from_secs(30))
        .send_string(raw_hex)
        .map_err(|e| format!("broadcast request failed: {e}"))?;
    if resp.status() >= 400 {
        return Err(format!("broadcast rejected: HTTP {} — {}", resp.status(),
            resp.into_string().unwrap_or_default()));
    }
    resp.into_string().map_err(|e| format!("broadcast response unreadable: {e}"))
}

/// Does the chain API know this txid yet? (GET {url}/api/tx/{txid}.)
pub fn chain_has_tx(base_url: &str, txid_hex: &str) -> bool {
    let url = format!("{}/api/tx/{}", base_url.trim_end_matches('/'), txid_hex);
    match ureq::get(&url).timeout(std::time::Duration::from_secs(20)).call() {
        Ok(resp) => resp.status() < 400,
        Err(_) => false,
    }
}
