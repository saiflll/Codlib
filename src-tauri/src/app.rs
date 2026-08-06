use std::sync::{Arc, Mutex};
use tauri::Manager;

use crate::modules::{db, fs, proxy, pty, secrets, ssh, tunnel};

pub fn configure_app(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    let proxy_state = Arc::new(Mutex::new(proxy::ProxyState::new(Arc::new(Mutex::new(
        Vec::new(),
    )))));
    proxy::start_proxy(&proxy_state);

    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .manage(pty::PtyManager::new())
        .manage(ssh::SshManager::new())
        .manage(db::DbManager::new())
        .manage(fs::WorkspaceState::new())
        .manage(secrets::SecretsState::default())
        .manage(tunnel::TunnelManager::new())
        .manage(proxy_state)
}
