pub mod git;
pub mod local;
pub mod remote;
pub mod search;
pub mod system;

use std::sync::{Arc, Mutex};

// Re-export type definitions
pub use git::{GitCommitEntry, GitStatusResult};
pub use local::FileEntry;
pub use search::SearchMatch;

/// Workspace root used for path validation.
#[derive(Default)]
pub struct WorkspaceState {
    pub root: Arc<Mutex<String>>,
}

impl WorkspaceState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_root(&self, root: String) {
        *self.root.lock().unwrap() = root;
    }

    pub fn get_workspace_root(&self) -> String {
        self.root.lock().unwrap().clone()
    }
}

#[tauri::command]
pub async fn workspace_set_root(
    state: tauri::State<'_, WorkspaceState>,
    root: String,
) -> Result<(), String> {
    state.set_root(root);
    Ok(())
}

// Tauri commands re-exported from submodules
#[allow(dead_code)]
#[tauri::command]
pub async fn get_initial_cwd() -> Result<String, String> {
    tokio::task::spawn_blocking(move || local::get_initial_cwd())
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_list_dir(path: String) -> Result<Vec<FileEntry>, String> {
    tokio::task::spawn_blocking(move || local::fs_list_dir(path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_read_file(path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || local::fs_read_file(path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_write_file(path: String, content: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || local::fs_write_file(path, content))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_create_dir(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || local::fs_create_dir(path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_delete(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || local::fs_delete(path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_rename(from: String, to: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || local::fs_rename(from, to))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_exists(path: String) -> Result<bool, String> {
    let exists = tokio::task::spawn_blocking(move || local::fs_exists(path))
        .await
        .unwrap_or(false);
    Ok(exists)
}

#[tauri::command]
pub async fn fs_stat(path: String) -> Result<FileEntry, String> {
    tokio::task::spawn_blocking(move || local::fs_stat(path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_search_files(
    path: String,
    query: String,
) -> Result<Vec<FileEntry>, String> {
    tokio::task::spawn_blocking(move || search::fs_search_files(path, query))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fs_search_contents(
    path: String,
    query: String,
    max_results: Option<usize>,
) -> Result<Vec<SearchMatch>, String> {
    tokio::task::spawn_blocking(move || search::fs_search_contents(path, query, max_results))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn sys_check_installed(cmd: String) -> bool {
    system::sys_check_installed(cmd).await
}

#[tauri::command]
pub async fn sys_run_diagnostics(cmd_type: String, directory: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || system::sys_run_diagnostics(cmd_type, directory))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn ssh_list_dir(username: String, host: String, port: u16) -> Result<String, String> {
    remote::ssh_list_dir(username, host, port).await
}

// Git commands
#[tauri::command]
pub async fn git_init(repo_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || git::git_init(repo_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_log(
    repo_path: String,
    max_count: Option<u32>,
) -> Result<Vec<GitCommitEntry>, String> {
    tokio::task::spawn_blocking(move || git::git_log(repo_path, max_count))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_push(
    repo_path: String,
    remote: Option<String>,
    branch: Option<String>,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || git::git_push(repo_path, remote, branch))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_pull(
    repo_path: String,
    remote: Option<String>,
    branch: Option<String>,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || git::git_pull(repo_path, remote, branch))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_sync(repo_path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || git::git_sync(repo_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_diff_uncommitted(repo_path: String, staged: bool) -> Result<String, String> {
    tokio::task::spawn_blocking(move || git::git_diff_uncommitted(repo_path, staged))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_remote_url(repo_path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || git::git_remote_url(repo_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_get_status(repo_path: String) -> Result<GitStatusResult, String> {
    tokio::task::spawn_blocking(move || git::git_get_status(repo_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_commit(repo_path: String, message: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || git::git_commit(repo_path, message))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_stage_file(repo_path: String, file_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || git::git_stage_file(repo_path, file_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_unstage_file(repo_path: String, file_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || git::git_unstage_file(repo_path, file_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_discard_file(repo_path: String, file_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || git::git_discard_file(repo_path, file_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_stage_all(repo_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || git::git_stage_all(repo_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn git_unstage_all(repo_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || git::git_unstage_all(repo_path))
        .await
        .map_err(|e| e.to_string())?
}
