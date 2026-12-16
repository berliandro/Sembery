//! Invite-gated distribution primitives for Sembery Phase 1.
//!
//! Model:
//! - A long-lived 32-byte master secret (kept outside the repo and in CI
//!   secrets) derives (a) an Ed25519 key that signs the public keyring and
//!   (b) a per-version ChaCha20-Poly1305 pack key.
//! - Each recipient gets a random 160-bit invite key. Its derived X25519
//!   public key + opaque id live in the public `recipients.json`; the invite
//!   key itself is given only to the recipient.
//! - `keyring.json` (public, signed) contains the encrypted app-pack metadata
//!   and one envelope per active recipient, wrapping the pack key to that
//!   recipient's X25519 public key. Removing an envelope revokes that key.
//! - The app pack (`*.enc`) is a ChaCha20-Poly1305 encrypted zip; only a
//!   valid invite key can unwrap the pack key and decrypt it.

use std::fs;
use std::io::{Cursor, Read, Seek};
use std::path::{Component, Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use ed25519_dalek::{Signature, Signer, Verifier};
pub use ed25519_dalek::{SigningKey, VerifyingKey};
use hkdf::Hkdf;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret};

pub const FORMAT_VERSION: u32 = 1;
pub const PACK_MAGIC: &[u8; 15] = b"SEMBERY-PACK-V1";
pub const EMBEDDED_KEYRING_PUBLIC_KEY_B64: &str =
    include_str!("../../../distribution/keyring_public.key");
pub const DEFAULT_KEYRING_URL: &str =
    "https://github.com/berliandro/Sembery/releases/latest/download/keyring.json";
pub const DEFAULT_RELEASE_BASE: &str =
    "https://github.com/berliandro/Sembery/releases/latest/download";

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub fn b64_encode(data: &[u8]) -> String {
    B64.encode(data)
}

pub fn b64_decode(text: &str) -> Result<Vec<u8>, String> {
    B64.decode(text.trim())
        .map_err(|_| "Invalid base64 data.".to_string())
}

fn decode_array<const N: usize>(text: &str, what: &str) -> Result<[u8; N], String> {
    let bytes = b64_decode(text)?;
    bytes
        .try_into()
        .map_err(|_| format!("{what} must be {N} bytes."))
}

pub fn hex_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 2);
    for byte in data {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex_encode(&hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let data =
        fs::read(path).map_err(|error| format!("Could not read {}: {error}", path.display()))?;
    Ok(sha256_hex(&data))
}

// --- Crockford base32 & invite keys ----------------------------------------

pub fn encode_base32(data: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in data {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(CROCKFORD[((buffer >> bits) & 31) as usize] as char);
        }
        if bits == 0 {
            buffer = 0;
        } else {
            buffer &= (1 << bits) - 1;
        }
    }
    if bits > 0 {
        out.push(CROCKFORD[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    out
}

pub fn decode_base32(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for ch in text.chars() {
        let upper = ch.to_ascii_uppercase();
        let value = match upper {
            '0' | 'O' => 0u32,
            '1' | 'I' | 'L' => 1,
            '2'..='9' => upper as u32 - '0' as u32,
            'A'..='Z' => {
                let mapped = match upper {
                    'A' => 'A',
                    'B' => 'B',
                    'C' => 'C',
                    'D' => 'D',
                    'E' => 'E',
                    'F' => 'F',
                    'G' => 'G',
                    'H' => 'H',
                    'J' => 'J',
                    'K' => 'K',
                    'M' => 'M',
                    'N' => 'N',
                    'P' => 'P',
                    'Q' => 'Q',
                    'R' => 'R',
                    'S' => 'S',
                    'T' => 'T',
                    'V' => 'V',
                    'W' => 'W',
                    'X' => 'X',
                    'Y' => 'Y',
                    'Z' => 'Z',
                    _ => return Err("Invite key contains an invalid character.".into()),
                };
                CROCKFORD
                    .iter()
                    .position(|&symbol| symbol == mapped as u8)
                    .ok_or_else(|| "Invite key contains an invalid character.".to_string())?
                    as u32
            }
            _ => return Err("Invite key contains an invalid character.".into()),
        };
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xFF) as u8);
            if bits == 0 {
                buffer = 0;
            } else {
                buffer &= (1 << bits) - 1;
            }
        }
    }
    if bits > 0 && buffer != 0 {
        return Err("Invite key has invalid trailing bits.".into());
    }
    Ok(out)
}

pub fn generate_invite_seed() -> [u8; 20] {
    let mut seed = [0u8; 20];
    rand::rng().fill_bytes(&mut seed);
    seed
}

/// Encodes a 20-byte seed as `SMBR-XXXX-XXXX-...` (8 groups of 4).
pub fn encode_invite_key(seed: &[u8; 20]) -> String {
    let encoded = encode_base32(seed);
    let mut parts = vec!["SMBR".to_string()];
    let chars: Vec<char> = encoded.chars().collect();
    for chunk in chars.chunks(4) {
        parts.push(chunk.iter().collect());
    }
    parts.join("-")
}

pub fn decode_invite_key(input: &str) -> Result<[u8; 20], String> {
    let upper: String = input.trim().to_ascii_uppercase();
    let stripped = upper.strip_prefix("SMBR").unwrap_or(&upper);
    let cleaned: String = stripped
        .chars()
        .filter(|ch| !ch.is_whitespace() && *ch != '-')
        .collect();
    if cleaned.len() != 32 {
        return Err("Invite key has the wrong length.".into());
    }
    let bytes = decode_base32(&cleaned)?;
    let seed: [u8; 20] = bytes
        .try_into()
        .map_err(|_| "Invite key is not valid.".to_string())?;
    Ok(seed)
}

fn hkdf32(salt: &[u8], ikm: &[u8], info: &[u8]) -> Result<[u8; 32], String> {
    let hkdf = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut out = [0u8; 32];
    hkdf.expand(info, &mut out)
        .map_err(|_| "Key derivation failed.".to_string())?;
    Ok(out)
}

pub fn recipient_secret(seed: &[u8; 20]) -> Result<[u8; 32], String> {
    hkdf32(b"sembery-invite-v1", seed, b"x25519-secret")
}

pub fn recipient_from_invite(invite_key: &str) -> Result<(String, [u8; 32], [u8; 32]), String> {
    let seed = decode_invite_key(invite_key)?;
    let secret_bytes = recipient_secret(&seed)?;
    let secret = StaticSecret::from(secret_bytes);
    let public = X25519PublicKey::from(&secret);
    let public_bytes = *public.as_bytes();
    let id = recipient_id(&public_bytes);
    Ok((id, secret_bytes, public_bytes))
}

pub fn recipient_id(public_key: &[u8; 32]) -> String {
    let hash = sha256_hex(public_key);
    hash[..16].to_string()
}

// --- Master key and signing -------------------------------------------------

pub fn parse_master(text: &str) -> Result<[u8; 32], String> {
    let trimmed = text.trim();
    if trimmed.len() == 64 && trimmed.chars().all(|ch| ch.is_ascii_hexdigit()) {
        let mut out = [0u8; 32];
        for (index, chunk) in trimmed.as_bytes().chunks_exact(2).enumerate() {
            let part = std::str::from_utf8(chunk).map_err(|_| "Invalid master key.".to_string())?;
            out[index] =
                u8::from_str_radix(part, 16).map_err(|_| "Invalid master key.".to_string())?;
        }
        return Ok(out);
    }
    let bytes =
        b64_decode(trimmed).map_err(|_| "Master key is not valid base64 or hex.".to_string())?;
    bytes
        .try_into()
        .map_err(|_| "Master key must be exactly 32 bytes.".to_string())
}

pub fn read_master(path: Option<&Path>) -> Result<[u8; 32], String> {
    if let Some(path) = path {
        let text = fs::read_to_string(path)
            .map_err(|error| format!("Could not read master key {}: {error}", path.display()))?;
        return parse_master(&text);
    }
    match std::env::var("SEMBERY_PACK_MASTER") {
        Ok(value) => parse_master(&value),
        Err(_) => Err("No master key: pass --master-file or set SEMBERY_PACK_MASTER.".into()),
    }
}

pub fn signing_seed(master: &[u8; 32]) -> Result<[u8; 32], String> {
    hkdf32(b"sembery-v1", master, b"keyring-signing-ed25519")
}

pub fn signing_key(master: &[u8; 32]) -> Result<SigningKey, String> {
    Ok(SigningKey::from_bytes(&signing_seed(master)?))
}

pub fn embedded_verifying_key() -> Result<VerifyingKey, String> {
    let bytes: [u8; 32] = decode_array(
        EMBEDDED_KEYRING_PUBLIC_KEY_B64.trim(),
        "Embedded keyring public key",
    )?;
    VerifyingKey::from_bytes(&bytes).map_err(|_| "Embedded keyring public key is invalid.".into())
}

pub fn pack_key(master: &[u8; 32], version: &str) -> Result<[u8; 32], String> {
    hkdf32(
        b"sembery-v1",
        master,
        format!("pack-v1:{version}").as_bytes(),
    )
}

pub fn check_master_matches_embedded(master: &[u8; 32]) -> Result<(), String> {
    let derived = signing_key(master)?.verifying_key();
    let embedded = embedded_verifying_key()?;
    if derived.to_bytes() != embedded.to_bytes() {
        return Err("Master key does not match the embedded keyring public key.".into());
    }
    Ok(())
}

// --- Recipients -------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Recipient {
    pub id: String,
    pub label: String,
    pub public_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecipientList {
    pub format: u32,
    pub recipients: Vec<Recipient>,
}

impl Default for RecipientList {
    fn default() -> Self {
        Self {
            format: FORMAT_VERSION,
            recipients: Vec::new(),
        }
    }
}

impl RecipientList {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
        let list: Self = serde_json::from_str(&text)
            .map_err(|error| format!("Invalid recipients file: {error}"))?;
        if list.format != FORMAT_VERSION {
            return Err("Unsupported recipients file format.".into());
        }
        Ok(list)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| format!("Could not encode recipients: {error}"))?;
        fs::write(path, format!("{text}\n"))
            .map_err(|error| format!("Could not write {}: {error}", path.display()))
    }

    pub fn add(&mut self, recipient: Recipient) -> Result<(), String> {
        if self
            .recipients
            .iter()
            .any(|existing| existing.label.eq_ignore_ascii_case(&recipient.label))
        {
            return Err(format!(
                "A recipient labelled '{}' already exists.",
                recipient.label
            ));
        }
        if self
            .recipients
            .iter()
            .any(|existing| existing.id == recipient.id)
        {
            return Err("This recipient already exists.".into());
        }
        self.recipients.push(recipient);
        self.recipients.sort_by(|a, b| a.label.cmp(&b.label));
        Ok(())
    }

    pub fn remove(&mut self, label_or_id: &str) -> Result<Recipient, String> {
        let position = self
            .recipients
            .iter()
            .position(|recipient| {
                recipient.label.eq_ignore_ascii_case(label_or_id) || recipient.id == label_or_id
            })
            .ok_or_else(|| format!("No recipient matches '{label_or_id}'."))?;
        Ok(self.recipients.remove(position))
    }
}

/// Creates a new recipient keypair. Returns the public recipient record and
/// the invite key that must be handed to the recipient privately.
pub fn create_recipient(label: &str) -> Result<(Recipient, String), String> {
    let trimmed = label.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err("Label must be 1-64 characters.".into());
    }
    let seed = generate_invite_seed();
    let invite_key = encode_invite_key(&seed);
    let (id, _secret, public) = recipient_from_invite(&invite_key)?;
    let recipient = Recipient {
        id,
        label: trimmed.to_string(),
        public_key: b64_encode(&public),
    };
    Ok((recipient, invite_key))
}

// --- Keyring ----------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeyringEntry {
    pub id: String,
    pub ephemeral_public_key: String,
    pub nonce: String,
    pub wrapped_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Keyring {
    pub format: u32,
    pub version: String,
    pub pack_asset: String,
    pub pack_sha256: String,
    pub entries: Vec<KeyringEntry>,
    pub signature: String,
}

#[derive(Serialize)]
struct KeyringUnsigned<'a> {
    format: u32,
    version: &'a str,
    pack_asset: &'a str,
    pack_sha256: &'a str,
    entries: &'a [KeyringEntry],
}

impl Keyring {
    fn unsigned_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(&KeyringUnsigned {
            format: self.format,
            version: &self.version,
            pack_asset: &self.pack_asset,
            pack_sha256: &self.pack_sha256,
            entries: &self.entries,
        })
        .map_err(|error| format!("Could not encode keyring: {error}"))
    }

    pub fn validate_fields(&self) -> Result<(), String> {
        if self.format != FORMAT_VERSION {
            return Err("Unsupported keyring format.".into());
        }
        if self.version.trim().is_empty() {
            return Err("Keyring has no version.".into());
        }
        if !safe_asset_name(&self.pack_asset) {
            return Err("Keyring has an unsafe pack asset name.".into());
        }
        if self.pack_sha256.len() != 64
            || !self.pack_sha256.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            return Err("Keyring pack SHA-256 is invalid.".into());
        }
        if self.entries.is_empty() {
            return Err("Keyring has no active recipients.".into());
        }
        let mut ids = std::collections::HashSet::new();
        for entry in &self.entries {
            if !ids.insert(&entry.id) {
                return Err("Keyring has duplicate recipient entries.".into());
            }
            decode_array::<32>(&entry.ephemeral_public_key, "Ephemeral public key")?;
            decode_array::<12>(&entry.nonce, "Nonce")?;
            if b64_decode(&entry.wrapped_key)?.len() != 48 {
                return Err("Wrapped key has the wrong size.".into());
            }
        }
        Ok(())
    }
}

pub fn safe_asset_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.contains("..")
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
}

fn wrap_info(version: &str, id: &str) -> String {
    format!("pack-key-wrap-v1|{version}|{id}")
}

fn wrap_aad(version: &str, id: &str) -> String {
    format!("sembery-pack-key-v1|{version}|{id}")
}

/// Builds and signs a keyring using the derived master keys. Fails if the
/// master does not match the embedded public key.
pub fn build_keyring(
    master: &[u8; 32],
    version: &str,
    pack_asset: &str,
    pack_sha256: &str,
    recipients: &RecipientList,
) -> Result<Keyring, String> {
    check_master_matches_embedded(master)?;
    let signing = signing_key(master)?;
    let pack_key = pack_key(master, version)?;
    build_keyring_with_keys(
        &signing,
        &pack_key,
        version,
        pack_asset,
        pack_sha256,
        recipients,
    )
}

/// Lower-level builder used by tests and the keytool.
pub fn build_keyring_with_keys(
    signing: &SigningKey,
    pack_key: &[u8; 32],
    version: &str,
    pack_asset: &str,
    pack_sha256: &str,
    recipients: &RecipientList,
) -> Result<Keyring, String> {
    if !safe_asset_name(pack_asset) {
        return Err("Pack asset name contains unsafe characters.".into());
    }
    let mut entries = Vec::new();
    for recipient in &recipients.recipients {
        let public_bytes: [u8; 32] = decode_array(&recipient.public_key, "Recipient public key")?;
        let public = X25519PublicKey::from(public_bytes);
        let mut ephemeral_bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut ephemeral_bytes);
        let ephemeral_secret = StaticSecret::from(ephemeral_bytes);
        let ephemeral_public = X25519PublicKey::from(&ephemeral_secret);
        let shared = ephemeral_secret.diffie_hellman(&public);
        let wrap_key = hkdf32(
            public.as_bytes(),
            shared.as_bytes(),
            wrap_info(version, &recipient.id).as_bytes(),
        )?;
        let mut nonce = [0u8; 12];
        rand::rng().fill_bytes(&mut nonce);
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&wrap_key));
        let ciphertext = cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: pack_key,
                    aad: wrap_aad(version, &recipient.id).as_bytes(),
                },
            )
            .map_err(|_| "Could not wrap pack key.".to_string())?;
        entries.push(KeyringEntry {
            id: recipient.id.clone(),
            ephemeral_public_key: b64_encode(ephemeral_public.as_bytes()),
            nonce: b64_encode(&nonce),
            wrapped_key: b64_encode(&ciphertext),
        });
    }
    entries.sort_by(|a, b| a.id.cmp(&b.id));
    let mut keyring = Keyring {
        format: FORMAT_VERSION,
        version: version.to_string(),
        pack_asset: pack_asset.to_string(),
        pack_sha256: pack_sha256.to_ascii_lowercase(),
        entries,
        signature: String::new(),
    };
    keyring.validate_fields()?;
    let bytes = keyring.unsigned_bytes()?;
    let signature = signing.sign(&bytes);
    keyring.signature = b64_encode(&signature.to_bytes());
    Ok(keyring)
}

pub fn verify_keyring(keyring: &Keyring) -> Result<(), String> {
    let verifying = embedded_verifying_key()?;
    verify_keyring_with(keyring, &verifying)
}

pub fn verify_keyring_with(keyring: &Keyring, verifying: &VerifyingKey) -> Result<(), String> {
    keyring.validate_fields()?;
    let signature_bytes: [u8; 64] = decode_array(&keyring.signature, "Keyring signature")?;
    let signature = Signature::from_bytes(&signature_bytes);
    let bytes = keyring.unsigned_bytes()?;
    verifying
        .verify(&bytes, &signature)
        .map_err(|_| "Keyring signature is invalid.".to_string())
}

pub struct Unlocked {
    pub recipient_id: String,
    pub pack_key: [u8; 32],
}

pub fn unwrap_pack_key(invite_key: &str, keyring: &Keyring) -> Result<Unlocked, String> {
    let verifying = embedded_verifying_key()?;
    unwrap_pack_key_with(invite_key, keyring, &verifying)
}

pub fn unwrap_pack_key_with(
    invite_key: &str,
    keyring: &Keyring,
    verifying: &VerifyingKey,
) -> Result<Unlocked, String> {
    verify_keyring_with(keyring, verifying)?;
    let (id, secret_bytes, public_bytes) = recipient_from_invite(invite_key)?;
    let entry = keyring
        .entries
        .iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| {
            "This invite key is not valid for this release or has been revoked.".to_string()
        })?;
    let ephemeral_bytes: [u8; 32] =
        decode_array(&entry.ephemeral_public_key, "Ephemeral public key")?;
    let secret = StaticSecret::from(secret_bytes);
    let shared = secret.diffie_hellman(&X25519PublicKey::from(ephemeral_bytes));
    let wrap_key = hkdf32(
        &public_bytes,
        shared.as_bytes(),
        wrap_info(&keyring.version, &id).as_bytes(),
    )?;
    let nonce: [u8; 12] = decode_array(&entry.nonce, "Nonce")?;
    let ciphertext = b64_decode(&entry.wrapped_key)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&wrap_key));
    let plaintext = cipher
        .decrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: &ciphertext,
                aad: wrap_aad(&keyring.version, &id).as_bytes(),
            },
        )
        .map_err(|_| {
            "This invite key is not valid for this release or has been revoked.".to_string()
        })?;
    let pack_key: [u8; 32] = plaintext
        .try_into()
        .map_err(|_| "Unlocked pack key has the wrong size.".to_string())?;
    Ok(Unlocked {
        recipient_id: id,
        pack_key,
    })
}

// --- Encrypted app pack -----------------------------------------------------

fn pack_aad(version: &str) -> Vec<u8> {
    format!("sembery-pack-v1|{version}").into_bytes()
}

pub fn encrypt_pack(
    pack_key: &[u8; 32],
    version: &str,
    zip_plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let mut nonce = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(pack_key));
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: zip_plaintext,
                aad: &pack_aad(version),
            },
        )
        .map_err(|_| "Could not encrypt app pack.".to_string())?;
    let mut output = Vec::with_capacity(PACK_MAGIC.len() + nonce.len() + ciphertext.len());
    output.extend_from_slice(PACK_MAGIC);
    output.extend_from_slice(&nonce);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

pub fn decrypt_pack(pack_key: &[u8; 32], version: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let header = PACK_MAGIC.len() + 12;
    if data.len() <= header + 16 || &data[..PACK_MAGIC.len()] != PACK_MAGIC {
        return Err("Encrypted app pack is not in the Sembery format.".into());
    }
    let nonce = &data[PACK_MAGIC.len()..header];
    let ciphertext = &data[header..];
    let cipher = ChaCha20Poly1305::new(Key::from_slice(pack_key));
    cipher
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: ciphertext,
                aad: &pack_aad(version),
            },
        )
        .map_err(|_| {
            "Encrypted app pack could not be decrypted (wrong key or corrupted file).".to_string()
        })
}

// --- Safe zip extraction ----------------------------------------------------

const MAX_EXTRACT_BYTES: u64 = 350 * 1024 * 1024;

fn extract_archive<R: Read + Seek>(reader: R, destination: &Path) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|error| format!("App pack is not a valid zip archive: {error}"))?;
    let mut total: u64 = 0;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Could not read zip entry: {error}"))?;
        let Some(enclosed) = entry.enclosed_name() else {
            return Err("App pack contains an unsafe path.".into());
        };
        let relative: PathBuf = enclosed.to_path_buf();
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err("App pack contains an unsafe path.".into());
        }
        let output_path = destination.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&output_path)
                .map_err(|error| format!("Could not create folder: {error}"))?;
            continue;
        }
        total = total.saturating_add(entry.size());
        if total > MAX_EXTRACT_BYTES {
            return Err("App pack is larger than expected.".into());
        }
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create folder: {error}"))?;
        }
        let mut output = fs::File::create(&output_path)
            .map_err(|error| format!("Could not write extracted file: {error}"))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|error| format!("Could not extract app pack: {error}"))?;
    }
    Ok(())
}

pub fn extract_zip_file(zip_path: &Path, destination: &Path) -> Result<(), String> {
    let file =
        fs::File::open(zip_path).map_err(|error| format!("Could not open app archive: {error}"))?;
    extract_archive(file, destination)
}

pub fn extract_zip_bytes(zip_bytes: &[u8], destination: &Path) -> Result<(), String> {
    extract_archive(Cursor::new(zip_bytes), destination)
}

// --- DPAPI-protected invite key storage -------------------------------------

pub fn appdata_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("Sembery")
    } else {
        std::env::temp_dir().join("Sembery")
    }
}

pub fn invite_key_path() -> PathBuf {
    appdata_dir().join("invite.dat")
}

#[cfg(target_os = "windows")]
mod dpapi {
    use std::ffi::c_void;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(
            data_in: *const DataBlob,
            description: *const u16,
            entropy: *const DataBlob,
            reserved: *mut c_void,
            prompt: *const c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
        fn CryptUnprotectData(
            data_in: *const DataBlob,
            description: *mut *mut u16,
            entropy: *const DataBlob,
            reserved: *mut c_void,
            prompt: *const c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LocalFree(memory: isize) -> isize;
    }

    pub fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
        let input = DataBlob {
            cb_data: plain.len() as u32,
            pb_data: plain.as_ptr() as *mut u8,
        };
        let mut output = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null(),
                0x1, // CRYPTPROTECT_UI_FORBIDDEN
                &mut output,
            )
        };
        if ok == 0 {
            return Err("Windows could not protect the invite key.".into());
        }
        let bytes =
            unsafe { std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec() };
        unsafe {
            LocalFree(output.pb_data as isize);
        }
        Ok(bytes)
    }

    pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
        let input = DataBlob {
            cb_data: data.len() as u32,
            pb_data: data.as_ptr() as *mut u8,
        };
        let mut output = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null(),
                0x1, // CRYPTPROTECT_UI_FORBIDDEN
                &mut output,
            )
        };
        if ok == 0 {
            return Err("Windows could not unprotect the saved invite key.".into());
        }
        let bytes =
            unsafe { std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec() };
        unsafe {
            LocalFree(output.pb_data as isize);
        }
        Ok(bytes)
    }
}

#[cfg(not(target_os = "windows"))]
mod dpapi {
    pub fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
        Ok(plain.to_vec())
    }
    pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
        Ok(data.to_vec())
    }
}

pub fn protect_bytes(plain: &[u8]) -> Result<Vec<u8>, String> {
    dpapi::protect(plain)
}

pub fn unprotect_bytes(data: &[u8]) -> Result<Vec<u8>, String> {
    dpapi::unprotect(data)
}

pub fn save_invite_key(invite_key: &str) -> Result<(), String> {
    let normalized = invite_key.trim().to_ascii_uppercase();
    // Ensure the key decodes before storing it.
    decode_invite_key(&normalized)?;
    let path = invite_key_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
    }
    let protected = dpapi::protect(normalized.as_bytes())?;
    fs::write(&path, protected).map_err(|error| format!("Could not save invite key: {error}"))
}

pub fn load_invite_key() -> Option<String> {
    let data = fs::read(invite_key_path()).ok()?;
    let plain = dpapi::unprotect(&data).ok()?;
    let text = String::from_utf8(plain).ok()?;
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_recipients() -> (RecipientList, String, String, SigningKey, VerifyingKey) {
        let (recipient_a, invite_a) = create_recipient("alpha").unwrap();
        let (recipient_b, invite_b) = create_recipient("beta").unwrap();
        let mut list = RecipientList::default();
        list.add(recipient_a).unwrap();
        list.add(recipient_b).unwrap();
        let seed = [7u8; 32];
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        (list, invite_a, invite_b, signing, verifying)
    }

    #[test]
    fn invite_key_roundtrip_and_normalization() {
        let seed = [0xABu8; 20];
        let key = encode_invite_key(&seed);
        assert!(key.starts_with("SMBR-"));
        assert_eq!(decode_invite_key(&key).unwrap(), seed);
        let lower = key.to_lowercase().replace('-', " ");
        assert_eq!(decode_invite_key(&lower).unwrap(), seed);
        assert!(decode_invite_key("SMBR-0000-0000").is_err());
        assert!(decode_invite_key("SMBR-UUUU-UUUU-UUUU-UUUU-UUUU-UUUU-UUUU-UUUU").is_err());
        let (recipient, invite) = create_recipient("test").unwrap();
        let (id, _secret, public) = recipient_from_invite(&invite).unwrap();
        assert_eq!(recipient.id, id);
        assert_eq!(recipient.public_key, b64_encode(&public));
    }

    #[test]
    fn keyring_wraps_pack_key_only_for_active_recipients() {
        let (mut recipients, invite_a, invite_b, signing, verifying) = test_recipients();
        let pack_key = [42u8; 32];
        let version = "9.9.9";
        let keyring = build_keyring_with_keys(
            &signing,
            &pack_key,
            version,
            "sembery-pack-v9.9.9-windows-x86_64.enc",
            &sha256_hex(b"fake pack"),
            &recipients,
        )
        .unwrap();
        verify_keyring_with(&keyring, &verifying).unwrap();
        let unlocked_a = unwrap_pack_key_with(&invite_a, &keyring, &verifying).unwrap();
        assert_eq!(unlocked_a.pack_key, pack_key);
        let unlocked_b = unwrap_pack_key_with(&invite_b, &keyring, &verifying).unwrap();
        assert_eq!(unlocked_b.pack_key, pack_key);

        // Tampering with the pack hash breaks the signature.
        let mut tampered = keyring.clone();
        tampered.pack_sha256 = "0".repeat(64);
        assert!(verify_keyring_with(&tampered, &verifying).is_err());

        // Revoking beta removes its envelope.
        recipients.remove("beta").unwrap();
        let revoked = build_keyring_with_keys(
            &signing,
            &pack_key,
            version,
            "sembery-pack-v9.9.9-windows-x86_64.enc",
            &sha256_hex(b"fake pack"),
            &recipients,
        )
        .unwrap();
        assert!(unwrap_pack_key_with(&invite_b, &revoked, &verifying).is_err());
        assert!(unwrap_pack_key_with(&invite_a, &revoked, &verifying).is_ok());

        // A random invite key is rejected.
        let (_other, stranger_invite) = create_recipient("stranger").unwrap();
        assert!(unwrap_pack_key_with(&stranger_invite, &keyring, &verifying).is_err());
    }

    #[test]
    fn pack_encrypt_decrypt_roundtrip_and_wrong_inputs() {
        let key = [9u8; 32];
        let payload = b"zip bytes here";
        let encrypted = encrypt_pack(&key, "1.5.0", payload).unwrap();
        assert_eq!(&encrypted[..PACK_MAGIC.len()], PACK_MAGIC);
        assert_eq!(decrypt_pack(&key, "1.5.0", &encrypted).unwrap(), payload);
        assert!(decrypt_pack(&[8u8; 32], "1.5.0", &encrypted).is_err());
        assert!(decrypt_pack(&key, "1.4.0", &encrypted).is_err());
        let mut corrupted = encrypted.clone();
        let last = corrupted.len() - 1;
        corrupted[last] ^= 1;
        assert!(decrypt_pack(&key, "1.5.0", &corrupted).is_err());
        assert!(decrypt_pack(&key, "1.5.0", b"not a pack").is_err());
    }

    #[test]
    fn zip_extraction_is_safe_for_regular_packs() {
        let root = std::env::temp_dir().join(format!("sembery-dist-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let zip_path = root.join("pack.zip");
        {
            use std::io::Write;
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file("sembery-gui.exe", options).unwrap();
            writer.write_all(b"gui").unwrap();
            writer.start_file("nested/file.txt", options).unwrap();
            writer.write_all(b"ok").unwrap();
            writer.finish().unwrap();
        }
        let destination = root.join("out");
        fs::create_dir_all(&destination).unwrap();
        extract_zip_file(&zip_path, &destination).unwrap();
        assert_eq!(
            fs::read(destination.join("sembery-gui.exe")).unwrap(),
            b"gui"
        );
        assert_eq!(
            fs::read(destination.join("nested/file.txt")).unwrap(),
            b"ok"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn secret_protection_roundtrips() {
        let secret = b"SMBR-TEST-SECRET";
        let protected = protect_bytes(secret).unwrap();
        if cfg!(target_os = "windows") {
            assert_ne!(protected.as_slice(), secret.as_slice());
        }
        assert_eq!(unprotect_bytes(&protected).unwrap(), secret);
    }

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
