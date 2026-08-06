//! App unlock password with salted SHA-256 hashing.
//!
//! The hash is stored in a small JSON file inside the app config directory:
//! `passwd.json` containing `{ "salt": "<hex>", "hash": "<hex>" }`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tauri::Manager;

#[derive(Serialize, Deserialize)]
struct StoredPassword {
    salt: String,
    hash: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PasswordStatus {
    pub enabled: bool,
}

fn store_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("passwd.json"))
}

fn read_store(app: &tauri::AppHandle) -> Result<Option<StoredPassword>, String> {
    let path = store_path(app)?;
    if !path.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    serde_json::from_slice::<StoredPassword>(&bytes)
        .map(Some)
        .map_err(|e| e.to_string())
}

fn write_store(app: &tauri::AppHandle, stored: &StoredPassword) -> Result<(), String> {
    let path = store_path(app)?;
    let bytes = serde_json::to_vec(stored).map_err(|e| e.to_string())?;

    #[cfg(target_os = "linux")]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let tmp = path.with_extension("json.tmp");
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        f.write_all(&bytes).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }

    #[cfg(not(target_os = "linux"))]
    {
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn hash_password(salt: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(password.as_bytes());
    hex_encode(&hasher.finalize())
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

fn random_salt() -> String {
    use rand::RngCore;
    let mut buf = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut buf);
    hex_encode(&buf)
}

/// Whether an app password has been configured.
#[tauri::command]
pub async fn app_password_status(app: tauri::AppHandle) -> Result<PasswordStatus, String> {
    let enabled = read_store(&app)?.is_some();
    Ok(PasswordStatus { enabled })
}

/// Set (or change) the app unlock password.
#[tauri::command]
pub async fn app_password_set(app: tauri::AppHandle, password: String) -> Result<(), String> {
    if password.len() < 4 {
        return Err("Password must be at least 4 characters".to_string());
    }
    let salt = random_salt();
    let hash = hash_password(&salt, &password);
    write_store(&app, &StoredPassword { salt, hash })
}

/// Verify a password attempt against the stored hash.
#[tauri::command]
pub async fn app_password_verify(app: tauri::AppHandle, password: String) -> Result<bool, String> {
    match read_store(&app)? {
        Some(stored) => {
            let attempt = hash_password(&stored.salt, &password);
            Ok(attempt == stored.hash)
        }
        None => Ok(true), // no password configured → always unlocked
    }
}

/// Remove the app password (disable lock).
#[tauri::command]
pub async fn app_password_remove(app: tauri::AppHandle) -> Result<(), String> {
    let path = store_path(&app)?;
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}
