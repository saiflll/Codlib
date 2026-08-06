mod app;
mod modules;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use modules::{db, fs, password, proxy, pty, secrets, ssh, tunnel};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    app::configure_app(tauri::Builder::default())
        .invoke_handler(tauri::generate_handler![
            pty::pty_open,
            pty::pty_write,
            pty::pty_resize,
            pty::pty_close,
            pty::pty_list,
            pty::pty_mark_private,
            pty::pty_unmark_private,
            pty::pty_is_private,
            proxy::get_proxy_port,
            proxy::get_proxy_logs,
            secrets::secrets_get,
            secrets::secrets_set,
            secrets::secrets_delete,
            secrets::secrets_get_all,
            // App password commands
            password::app_password_status,
            password::app_password_set,
            password::app_password_verify,
            password::app_password_remove,
            fs::workspace_set_root,
            fs::fs_list_dir,
            fs::fs_read_file,
            fs::fs_write_file,
            fs::fs_create_dir,
            fs::fs_delete,
            fs::fs_rename,
            fs::fs_exists,
            fs::fs_stat,
            fs::fs_search_files,
            fs::fs_search_contents,
            fs::sys_check_installed,
            fs::sys_run_diagnostics,
            fs::ssh_list_dir,
            fs::git_get_status,
            fs::git_commit,
            fs::git_stage_file,
            fs::git_unstage_file,
            fs::git_discard_file,
            fs::git_stage_all,
            fs::git_unstage_all,
            fs::git_init,
            fs::git_push,
            fs::git_pull,
            fs::git_sync,
            fs::git_diff_uncommitted,
            fs::git_remote_url,
            fs::git_log,
            // SSH + SFTP commands
            ssh::ssh_connect,
            ssh::ssh_disconnect,
            ssh::ssh_list_sessions,
            ssh::ssh_exec,
            ssh::sftp_list_dir,
            ssh::sftp_read_file,
            ssh::sftp_write_file,
            ssh::sftp_delete,
            ssh::sftp_mkdir,
            ssh::sftp_rename,
            ssh::sftp_download,
            ssh::sftp_upload,
            // Database commands
            db::db_connect,
            db::db_disconnect,
            db::db_list_connections,
            db::db_query,
            db::db_list_databases,
            db::db_list_tables,
            db::db_get_columns,
            // Cloudflare Tunnel + Access commands
            tunnel::tunnel_status,
            tunnel::tunnel_install,
            tunnel::tunnel_save_config,
            tunnel::tunnel_start,
            tunnel::tunnel_stop,
            tunnel::cf_verify_token,
            tunnel::cf_list_idps,
            tunnel::cf_create_app,
            tunnel::cf_create_policy,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
