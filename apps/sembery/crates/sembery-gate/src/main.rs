//! `sembery-gate` serves two roles:
//! - Installer helper: `check` / `unlock` validate an invite key against the
//!   signed live keyring, download and decrypt the app pack, install it, and
//!   store the invite key (DPAPI-protected) for in-app updates.
//! - Offline key administration for the maintainer: `issue`, `revoke`,
//!   `keyring`, and `pack`. Administrative commands that touch pack keys need
//!   the master secret file (outside the repo) or `SEMBERY_PACK_MASTER`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use pls_dist::{
    DEFAULT_KEYRING_URL, DEFAULT_RELEASE_BASE, Keyring, RecipientList, build_keyring,
    check_master_matches_embedded, create_recipient, decrypt_pack, encrypt_pack, extract_zip_bytes,
    pack_key, read_master, safe_asset_name, save_invite_key, sha256_file, unwrap_pack_key,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = match args.get(1).map(String::as_str) {
        Some("check") => cmd_check(&args[2..]),
        Some("unlock") => cmd_unlock(&args[2..]),
        Some("issue") => cmd_issue(&args[2..]),
        Some("revoke") => cmd_revoke(&args[2..]),
        Some("keyring") => cmd_keyring(&args[2..]),
        Some("pack") => cmd_pack(&args[2..]),
        _ => {
            eprintln!(
                "sembery-gate 1.5.0\n\nInstaller helper:\n  check --key-file <file> [--keyring-url <url>] [--message-file <file>]\n  unlock --key-file <file> --target <dir> [--keyring-url <url>] [--release-base <url>] [--message-file <file>]\n\nMaintainer key tool:\n  issue --label <name> [--recipients <file>] [--private-file <file>]\n  revoke --label <name> [--recipients <file>] [--private-file <file>]\n  keyring --version <v> --pack-asset <name> --pack-sha256 <hex> --recipients <file> --out <file> [--master-file <file>]\n  pack --version <v> --input-zip <file> --out <file> [--master-file <file>]"
            );
            64
        }
    };
    std::process::exit(code);
}

fn arg(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|item| item == flag)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn default_private_file() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        PathBuf::from(profile)
            .join(".sembery-distribution")
            .join("invite-keys.json")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home)
            .join(".sembery-distribution")
            .join("invite-keys.json")
    } else {
        PathBuf::from(".sembery-distribution/invite-keys.json")
    }
}

fn log(message: &str) {
    let dir = if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("Sembery").join("logs")
    } else {
        std::env::temp_dir().join("Sembery").join("logs")
    };
    let _ = fs::create_dir_all(&dir);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("sembery.log"))
    {
        let _ = writeln!(file, "[unix {secs}] [gate] {message}");
    }
}

fn write_message(path: Option<&str>, message: &str) {
    if let Some(path) = path {
        let _ = fs::write(path, message);
    }
    eprintln!("{message}");
}

fn curl_command() -> Command {
    let mut command = Command::new("curl");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn curl_stdout(url: &str, max_time: u64) -> Result<String, String> {
    let output = curl_command()
        .args([
            "-fsSL",
            "--connect-timeout",
            "8",
            "--max-time",
            &max_time.to_string(),
            "-A",
            "Sembery-Gate",
            url,
        ])
        .output()
        .map_err(|error| format!("Could not start curl: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Could not reach the activation service (curl exit {}).",
            output.status.code().unwrap_or(-1)
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| "Server returned invalid UTF-8.".into())
}

fn curl_to_file(url: &str, path: &Path, max_time: u64) -> Result<(), String> {
    let output = curl_command()
        .args([
            "-fsSL",
            "--retry",
            "2",
            "--connect-timeout",
            "10",
            "--max-time",
            &max_time.to_string(),
            "-A",
            "Sembery-Gate",
            "-o",
            &path.display().to_string(),
            url,
        ])
        .output()
        .map_err(|error| format!("Could not start curl: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Could not download the app pack (curl exit {}).",
            output.status.code().unwrap_or(-1)
        ));
    }
    Ok(())
}

fn read_key_file(path: &str) -> Result<String, String> {
    let key = fs::read_to_string(path)
        .map_err(|error| format!("Could not read the invite key file: {error}"))?;
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err("No invite key was entered.".into());
    }
    Ok(key)
}

fn fetch_keyring(url: &str) -> Result<Keyring, String> {
    let text = curl_stdout(url, 20)?;
    let keyring: Keyring = serde_json::from_str(&text)
        .map_err(|_| "The activation keyring is not valid JSON.".to_string())?;
    Ok(keyring)
}

fn default_keyring_url() -> String {
    std::env::var("SEMBERY_KEYRING_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_KEYRING_URL.to_string())
}

fn default_release_base() -> String {
    std::env::var("SEMBERY_RELEASE_BASE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_RELEASE_BASE.to_string())
}

fn cmd_check(args: &[String]) -> i32 {
    let message_file = arg(args, "--message-file");
    let Some(key_file) = arg(args, "--key-file") else {
        write_message(message_file.as_deref(), "Missing --key-file.");
        return 2;
    };
    let keyring_url = arg(args, "--keyring-url").unwrap_or_else(default_keyring_url);
    let key = match read_key_file(&key_file) {
        Ok(key) => key,
        Err(error) => {
            write_message(message_file.as_deref(), &error);
            return 1;
        }
    };
    let keyring = match fetch_keyring(&keyring_url) {
        Ok(keyring) => keyring,
        Err(error) => {
            write_message(message_file.as_deref(), &error);
            return 2;
        }
    };
    match unwrap_pack_key(&key, &keyring) {
        Ok(_) => 0,
        Err(error) => {
            write_message(message_file.as_deref(), &error);
            1
        }
    }
}

fn cmd_unlock(args: &[String]) -> i32 {
    let message_file = arg(args, "--message-file");
    let Some(key_file) = arg(args, "--key-file") else {
        write_message(message_file.as_deref(), "Missing --key-file.");
        return 2;
    };
    let Some(target) = arg(args, "--target") else {
        write_message(message_file.as_deref(), "Missing --target.");
        return 2;
    };
    let keyring_url = arg(args, "--keyring-url").unwrap_or_else(default_keyring_url);
    let release_base = arg(args, "--release-base").unwrap_or_else(default_release_base);
    let key = match read_key_file(&key_file) {
        Ok(key) => key,
        Err(error) => {
            write_message(message_file.as_deref(), &error);
            return 1;
        }
    };
    let keyring = match fetch_keyring(&keyring_url) {
        Ok(keyring) => keyring,
        Err(error) => {
            write_message(message_file.as_deref(), &error);
            return 2;
        }
    };
    let unlocked = match unwrap_pack_key(&key, &keyring) {
        Ok(unlocked) => unlocked,
        Err(error) => {
            write_message(message_file.as_deref(), &error);
            return 1;
        }
    };
    if !safe_asset_name(&keyring.pack_asset) {
        write_message(
            message_file.as_deref(),
            "The keyring contains an unsafe pack asset name.",
        );
        return 2;
    }
    let temp_dir = std::env::temp_dir();
    let pack_path = temp_dir.join(format!("sembery-pack-{}.enc", std::process::id()));
    let _ = fs::remove_file(&pack_path);
    let pack_url = format!(
        "{}/{}",
        release_base.trim_end_matches('/'),
        keyring.pack_asset
    );
    if let Err(error) = curl_to_file(&pack_url, &pack_path, 300) {
        log(&format!("unlock failed for v{}: {error}", keyring.version));
        write_message(message_file.as_deref(), &error);
        return 2;
    }
    let actual_hash = match sha256_file(&pack_path) {
        Ok(hash) => hash,
        Err(error) => {
            let _ = fs::remove_file(&pack_path);
            write_message(message_file.as_deref(), &error);
            return 2;
        }
    };
    if !actual_hash.eq_ignore_ascii_case(&keyring.pack_sha256) {
        let _ = fs::remove_file(&pack_path);
        let message =
            "The downloaded app pack did not match the signed SHA-256 checksum.".to_string();
        log(&format!(
            "unlock failed for v{}: {message}",
            keyring.version
        ));
        write_message(message_file.as_deref(), &message);
        return 2;
    }
    let encrypted = match fs::read(&pack_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            let _ = fs::remove_file(&pack_path);
            write_message(
                message_file.as_deref(),
                &format!("Could not read the app pack: {error}"),
            );
            return 2;
        }
    };
    let _ = fs::remove_file(&pack_path);
    let zip_bytes = match decrypt_pack(&unlocked.pack_key, &keyring.version, &encrypted) {
        Ok(bytes) => bytes,
        Err(error) => {
            log(&format!("unlock failed for v{}: {error}", keyring.version));
            write_message(message_file.as_deref(), &error);
            return 2;
        }
    };
    let target_path = PathBuf::from(&target);
    if let Err(error) = fs::create_dir_all(&target_path) {
        let message = format!("Could not create the install folder: {error}");
        write_message(message_file.as_deref(), &message);
        return 2;
    }
    if let Err(error) = extract_zip_bytes(&zip_bytes, &target_path) {
        log(&format!("extract failed for v{}: {error}", keyring.version));
        write_message(message_file.as_deref(), &error);
        return 2;
    }
    for required in ["sembery.exe", "sembery-gui.exe"] {
        if !target_path.join(required).is_file() {
            let message = format!("The app pack did not contain {required}.");
            write_message(message_file.as_deref(), &message);
            return 2;
        }
    }
    if let Err(error) = save_invite_key(&key) {
        let message = format!(
            "Sembery was installed but the invite key could not be saved for updates: {error}"
        );
        log(&message);
        write_message(message_file.as_deref(), &message);
        return 2;
    }
    log(&format!(
        "installed v{} for recipient {} into {}",
        keyring.version,
        unlocked.recipient_id,
        target_path.display()
    ));
    0
}

// --- Maintainer commands ----------------------------------------------------

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct PrivateStore {
    #[serde(default)]
    format: u32,
    #[serde(default)]
    keys: Vec<PrivateKey>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct PrivateKey {
    label: String,
    id: String,
    invite_key: String,
}

fn load_private(path: &Path) -> Result<PrivateStore, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|error| format!("Invalid private key file: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(PrivateStore {
            format: 1,
            keys: Vec::new(),
        }),
        Err(error) => Err(format!("Could not read {}: {error}", path.display())),
    }
}

fn save_private(path: &Path, store: &PrivateStore) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(store)
        .map_err(|error| format!("Could not encode private keys: {error}"))?;
    fs::write(path, format!("{text}\n"))
        .map_err(|error| format!("Could not write {}: {error}", path.display()))
}

fn cmd_issue(args: &[String]) -> i32 {
    let Some(label) = arg(args, "--label") else {
        eprintln!("issue needs --label <name>.");
        return 2;
    };
    let recipients_path = PathBuf::from(
        arg(args, "--recipients").unwrap_or_else(|| "distribution/recipients.json".into()),
    );
    let private_path = arg(args, "--private-file")
        .map(PathBuf::from)
        .unwrap_or_else(default_private_file);
    let mut recipients = match RecipientList::load(&recipients_path) {
        Ok(list) => list,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let (recipient, invite_key) = match create_recipient(&label) {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    if let Err(error) = recipients.add(recipient.clone()) {
        eprintln!("{error}");
        return 2;
    }
    if let Err(error) = recipients.save(&recipients_path) {
        eprintln!("{error}");
        return 2;
    }
    let mut store = match load_private(&private_path) {
        Ok(store) => store,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    store.format = 1;
    store.keys.retain(|key| key.label != recipient.label);
    store.keys.push(PrivateKey {
        label: recipient.label.clone(),
        id: recipient.id.clone(),
        invite_key: invite_key.clone(),
    });
    if let Err(error) = save_private(&private_path, &store) {
        eprintln!("{error}");
        return 2;
    }
    println!("label: {}", recipient.label);
    println!("recipient_id: {}", recipient.id);
    println!("invite_key: {invite_key}");
    println!("private_file: {}", private_path.display());
    println!("recipients_file: {}", recipients_path.display());
    0
}

fn cmd_revoke(args: &[String]) -> i32 {
    let Some(label) = arg(args, "--label") else {
        eprintln!("revoke needs --label <name>.");
        return 2;
    };
    let recipients_path = PathBuf::from(
        arg(args, "--recipients").unwrap_or_else(|| "distribution/recipients.json".into()),
    );
    let private_path = arg(args, "--private-file")
        .map(PathBuf::from)
        .unwrap_or_else(default_private_file);
    let mut recipients = match RecipientList::load(&recipients_path) {
        Ok(list) => list,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let removed = match recipients.remove(&label) {
        Ok(removed) => removed,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    if let Err(error) = recipients.save(&recipients_path) {
        eprintln!("{error}");
        return 2;
    }
    if let Ok(mut store) = load_private(&private_path) {
        store.keys.retain(|key| key.id != removed.id);
        let _ = save_private(&private_path, &store);
    }
    println!("revoked: {} ({})", removed.label, removed.id);
    0
}

fn cmd_keyring(args: &[String]) -> i32 {
    let Some(version) = arg(args, "--version") else {
        eprintln!("keyring needs --version.");
        return 2;
    };
    let Some(pack_asset) = arg(args, "--pack-asset") else {
        eprintln!("keyring needs --pack-asset.");
        return 2;
    };
    let Some(pack_sha256) = arg(args, "--pack-sha256") else {
        eprintln!("keyring needs --pack-sha256.");
        return 2;
    };
    let Some(recipients_path) = arg(args, "--recipients") else {
        eprintln!("keyring needs --recipients.");
        return 2;
    };
    let Some(out) = arg(args, "--out") else {
        eprintln!("keyring needs --out.");
        return 2;
    };
    let master_path = arg(args, "--master-file").map(PathBuf::from);
    let master = match read_master(master_path.as_deref()) {
        Ok(master) => master,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let recipients = match RecipientList::load(Path::new(&recipients_path)) {
        Ok(list) => list,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let keyring = match build_keyring(&master, &version, &pack_asset, &pack_sha256, &recipients) {
        Ok(keyring) => keyring,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let text = match serde_json::to_string_pretty(&keyring) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Could not encode keyring: {error}");
            return 2;
        }
    };
    if let Some(parent) = Path::new(&out).parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(error) = fs::write(&out, format!("{text}\n")) {
        eprintln!("Could not write {out}: {error}");
        return 2;
    }
    println!(
        "keyring written: {} entries for version {} ({} bytes)",
        keyring.entries.len(),
        keyring.version,
        text.len()
    );
    0
}

fn cmd_pack(args: &[String]) -> i32 {
    let Some(version) = arg(args, "--version") else {
        eprintln!("pack needs --version.");
        return 2;
    };
    let Some(input) = arg(args, "--input-zip") else {
        eprintln!("pack needs --input-zip.");
        return 2;
    };
    let Some(out) = arg(args, "--out") else {
        eprintln!("pack needs --out.");
        return 2;
    };
    let master_path = arg(args, "--master-file").map(PathBuf::from);
    let master = match read_master(master_path.as_deref()) {
        Ok(master) => master,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    if let Err(error) = check_master_matches_embedded(&master) {
        eprintln!("{error}");
        return 2;
    }
    let key = match pack_key(&master, &version) {
        Ok(key) => key,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let zip = match fs::read(&input) {
        Ok(zip) => zip,
        Err(error) => {
            eprintln!("Could not read {input}: {error}");
            return 2;
        }
    };
    let encrypted = match encrypt_pack(&key, &version, &zip) {
        Ok(encrypted) => encrypted,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    if let Some(parent) = Path::new(&out).parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(error) = fs::write(&out, &encrypted) {
        eprintln!("Could not write {out}: {error}");
        return 2;
    }
    println!(
        "pack written: {out} ({} bytes, sha256={})",
        encrypted.len(),
        pls_dist::sha256_hex(&encrypted)
    );
    0
}
