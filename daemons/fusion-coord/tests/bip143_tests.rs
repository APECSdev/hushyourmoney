// daemons/fusion-coord/tests/bip143_tests.rs
//
// The BIP-143 parity suite — TWO independent oracles pin this module
// byte-for-byte:
//
//   1. the OFFICIAL BIP-143 "Native P2WPKH" vector (the sighash, the
//      three sub-hashes, and the published signature under the
//      published key);
//   2. the WALLETS' GOLDEN VECTOR — @sidecoin/shared's
//      buildAndSignP2wpkhTransaction node-verified golden hex (locked
//      to the abandon-mnemonic fixture, validated through
//      bitcoin-cli decoderawtransaction + testmempoolaccept). This
//      suite reproduces the wallets' signed bytes and txid EXACTLY —
//      a fusion tx signed by this crate is byte-identical to one the
//      wallets' own builder would produce.
//
// The second oracle is the cross-language parity the whole protocol
// runs on: the wallets' builder is the on-chain reference; the Rust
// daemon now signs and verifies identically.

use fusion_coord::bip143::{CtxInput, CtxOutput, ConsensusTx};

/// The BIP document prints wire (little-endian) prevout hashes — our
/// struct holds display order, so reverse at construction.
fn wire_txid(hexstr: &str) -> [u8; 32] {
    let mut b = hex::decode(hexstr).unwrap();
    b.reverse();
    b.try_into().unwrap()
}

fn tx_from_fields(
    version: u32,
    inputs: Vec<([u8; 32], u32, u64, Vec<u8>, u32)>, // (txid display, vout, amount, pubkey, sequence)
    outputs: Vec<(&str, u64)>,                        // (script hex, amount)
    locktime: u32,
) -> ConsensusTx {
    ConsensusTx {
        version,
        locktime,
        inputs: inputs
            .into_iter()
            .map(|(txid, vout, amount, pubkey, sequence)| CtxInput {
                txid,
                vout,
                amount,
                pubkey,
                sequence,
                sig: None,
            })
            .collect(),
        outputs: outputs
            .into_iter()
            .map(|(script_hex, amount)| CtxOutput { script: hex::decode(script_hex).unwrap(), amount })
            .collect(),
    }
}

#[test]
fn official_bip143_native_p2wpkh_vector() {
    // The BIP-143 document's native P2WPKH example, transcribed
    // field-for-field. Input 1 spends a 6.0 BTC P2WPKH output under
    // private key 619c3350…6feb9 / pubkey 025476c2…6357.
    let tx = tx_from_fields(
        1,
        vec![
            (
                wire_txid("fff7f7881a8099afa6940d42d1e7f6362bec38171ea3edf433541db4e4ad969f"),
                0,
                625_000_000,
                hex::decode("03c9f4836b9a4f77fc0d81f7bcb01b7f1b35916864b9476c241ce9fc198bd25432")
                    .unwrap(),
                0xffff_ffee,
            ),
            (
                wire_txid("ef51e1b804cc89d182d279655c3aa89e815b1b309fe287d9b2b55d57b90ec68a"),
                1,
                600_000_000,
                hex::decode("025476c2e83188368da1ff3e292e7acafcdb3566bb0ad253f62fc70f07aeee6357")
                    .unwrap(),
                0xffff_ffff,
            ),
        ],
        vec![
            ("76a9148280b37df378db99f66f85c95a783a76ac7a6d5988ac", 0x06b22c20),
            ("76a9143bde42dbee7e4dbe6a21b2d50ce2f0167faa815988ac", 0x0d519390),
        ],
        17,
    );

    // The published sighash for input 1, SIGHASH_ALL.
    let sighash = tx.sighash_v0(1);
    assert_eq!(
        hex::encode(sighash),
        "c37af31116d1b27caf68aae9e3ac82f1477929014d5b917657d0eb49478cb670"
    );

    // The official signature verifies under our verification path.
    let official_sig = hex::decode(
        "304402203609e17b84f6a7d30c80bfa610b5b4542f32a8a0d5447a12fb1366d7f01cc44a0220573a954c4518331561406f90300e8f3358f51928d43c212a8caed02de67eebee01",
    )
    .unwrap();
    assert!(tx.verify_sig_at(1, &official_sig));

    // RFC-6979 determinism: our signer reproduces the official
    // signature byte-for-byte (same key, same sighash, low-S).
    let mut signed = tx.clone();
    let key: [u8; 32] =
        hex::decode("619c335025c7f4012e556c2a58b2506e30b8511b53ade95ea316fd8c3286feb9")
            .unwrap()
            .try_into()
            .unwrap();
    let ours = signed.sign_input(1, &key).unwrap();
    assert_eq!(hex::encode(&ours), hex::encode(&official_sig));

    // A tampered signature must fail.
    let mut bad = official_sig.clone();
    bad[10] ^= 0x01;
    assert!(!tx.verify_sig_at(1, &bad));
    // A signature at the WRONG index must fail.
    assert!(!tx.verify_sig_at(0, &official_sig));
}

#[test]
fn wallets_golden_vector_byte_exact() {
    // @sidecoin/shared's golden vector (tx-p2wpkh.test.ts): the fixture
    // input a162…fc9c:0 (200,000 sats) under BIP84 key 0 of the
    // abandon mnemonic → 50,000 to key 1's P2WPKH + 148,000 change,
    // fee 282, RBF sequence. The wallets' builder produced this exact
    // hex (node-verified via decoderawtransaction + testmempoolaccept).
    let tx = tx_from_fields(
        2,
        vec![(
            hex::decode("a162ece6d72d0c0414965e6a22d807bcb5fc96c715fc0363bf21fb972ff7fc9c")
                .unwrap()
                .try_into()
                .unwrap(),
            0,
            200_000,
            // key0's compressed pubkey (BIP84 m/84'/1'/0'/0/0 of the
            // abandon mnemonic) — matches the golden witness.
            hex::decode("02e7ab2537b5d49e970309aae06e9e49f36ce1c9febbd44ec8e0d1cca0b4f9c319")
                .unwrap(),
            0xffff_fffd,
        )],
        vec![
            ("00146fa016500a3c6a737ebb260e2ddca78ba9234558", 50_000),
            ("0014d0c4a3ef09e997b6e99e397e518fe3e41a118ca1", 149_718),
        ],
        0,
    );

    let key0: [u8; 32] =
        hex::decode("a9c4134b73560f43fc5c081e5c1daa7ce068adc806d80e1f37cb658e0fea4c8d")
            .unwrap()
            .try_into()
            .unwrap();
    let mut signed = tx.clone();
    signed.sign_input(0, &key0).unwrap();

    const GOLDEN_SIGNED_HEX: &str = "020000000001019cfcf72f97fb21bf6303fc15c796fcb5bc07d8226a5e9614040c2dd7e6ec62a10000000000fdffffff0250c30000000000001600146fa016500a3c6a737ebb260e2ddca78ba9234558d648020000000000160014d0c4a3ef09e997b6e99e397e518fe3e41a118ca1024730440220273efc630dc41f0cc4804c3906648e42506d6d263651942b3f68eaa384aead92022066b4894105a38d600c0b284b07e8496d74a5cf54690da22d051d1f40fbe34dcd012102e7ab2537b5d49e970309aae06e9e49f36ce1c9febbd44ec8e0d1cca0b4f9c31900000000";
    assert_eq!(signed.hex(), GOLDEN_SIGNED_HEX);

    const GOLDEN_TXID: &str = "102432cd73834bd5676c6cff93e3c7848a6b5b85c64cae11b403cc4722bbcf69";
    assert_eq!(signed.txid_hex(), GOLDEN_TXID);

    // Fee accounting + the signature verifies against our own check.
    assert_eq!(signed.fee_sats(), 282);
    assert!(signed.verify_sig_at(0, &hex::decode("30440220273efc630dc41f0cc4804c3906648e42506d6d263651942b3f68eaa384aead92022066b4894105a38d600c0b284b07e8496d74a5cf54690da22d051d1f40fbe34dcd01").unwrap()));
}

#[test]
fn unsigned_skeleton_txid_is_final_txid() {
    // The consensus txid excludes witnesses: the txid computed from
    // the unsigned skeleton IS the broadcast txid — the property the
    // players use to verify the coordinator's broadcast event before
    // it even lands. Sign the same tx twice with fresh builds: the
    // txid never moves; only the (wtxid-level) witness differs if the
    // key were different — same key, so identical bytes here.
    let tx = tx_from_fields(
        2,
        vec![(
            [0x11u8; 32],
            0,
            100_000,
            hex::decode("02e7ab2537b5d49e970309aae06e9e49f36ce1c9febbd44ec8e0d1cca0b4f9c319")
                .unwrap(),
            0xffff_fffd,
        )],
        vec![("0014d0c4a3ef09e997b6e99e397e518fe3e41a118ca1", 99_000)],
        0,
    );
    let before = tx.txid_hex();
    let mut signed = tx.clone();
    let key: [u8; 32] =
        hex::decode("a9c4134b73560f43fc5c081e5c1daa7ce068adc806d80e1f37cb658e0fea4c8d")
            .unwrap()
            .try_into()
            .unwrap();
    signed.sign_input(0, &key).unwrap();
    assert_eq!(signed.txid_hex(), before);
    assert!(signed.verify_sig_at(0, signed.inputs[0].sig.as_ref().unwrap()));
}
