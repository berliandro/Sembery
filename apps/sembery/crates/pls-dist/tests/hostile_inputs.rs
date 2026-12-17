//! Damaged-input sweeps for the untrusted distribution inputs: keyring JSON,
//! encrypted app packs and invite/master/base32 text decoders.

use pls_dist::{
    Keyring, KeyringEntry, b64_encode, decode_base32, decode_invite_key, decrypt_pack,
    encode_base32, encode_invite_key, encrypt_pack, parse_master, unwrap_pack_key, verify_keyring,
};
use pls_testkit::hostile::hammer;

#[test]
fn keyring_json_and_unlock_never_panic_on_damaged_input() {
    let keyring = Keyring {
        format: 1,
        version: "1.10.1".into(),
        pack_asset: "sembery-pack-v1.10.1-windows-x86_64.enc".into(),
        pack_sha256: "a".repeat(64),
        entries: vec![KeyringEntry {
            id: "recipient".into(),
            ephemeral_public_key: b64_encode(&[1u8; 32]),
            nonce: b64_encode(&[2u8; 12]),
            wrapped_key: b64_encode(&[3u8; 40]),
        }],
        signature: b64_encode(&[4u8; 64]),
    };
    let seed = serde_json::to_vec(&keyring).unwrap();
    hammer("keyring json", &seed, 600, |data| {
        if let Ok(parsed) = serde_json::from_slice::<Keyring>(data) {
            let _ = verify_keyring(&parsed);
            let _ = unwrap_pack_key("SMBR-INVALID-INVITE-KEY", &parsed);
        }
    });
}

#[test]
fn encrypted_pack_decryption_never_panics_on_damaged_input() {
    let key = [5u8; 32];
    let seed = encrypt_pack(&key, "1.10.1", b"zip payload bytes").unwrap();
    hammer("encrypted pack", &seed, 500, move |data| {
        let _ = decrypt_pack(&key, "1.10.1", data);
        let _ = decrypt_pack(&key, "0.0.0", data);
    });
}

#[test]
fn text_decoders_never_panic_on_damaged_input() {
    let invite = encode_invite_key(&[7u8; 20]);
    hammer("invite key", invite.as_bytes(), 400, |data| {
        let _ = decode_invite_key(&String::from_utf8_lossy(data));
    });

    let base32 = encode_base32(&[9u8; 32]);
    hammer("base32", base32.as_bytes(), 400, |data| {
        let _ = decode_base32(&String::from_utf8_lossy(data));
    });

    let master = "ab".repeat(32);
    hammer("master key", master.as_bytes(), 400, |data| {
        let _ = parse_master(&String::from_utf8_lossy(data));
    });
}
