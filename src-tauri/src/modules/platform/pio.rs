use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

#[derive(Serialize, Deserialize, Debug)]
pub struct PioStatus {
    pub installed: bool,
    pub version: Option<String>,
    pub python: Option<String>,
    pub pio_path: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PioResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

/// Try to find a working way to execute PlatformIO commands.
/// Returns (executable, base_args) or None if not found.
async fn find_python_on_windows() -> Option<String> {
    if cfg!(target_os = "windows") {
        // 1. Check if "python" in PATH works
        if let Ok(output) = Command::new("python").arg("--version").output().await {
            if output.status.success() {
                return Some("python".to_string());
            }
        }
        // 2. Look in AppData\Local\Programs\Python\Python3*
        if let Ok(user_profile) = std::env::var("USERPROFILE") {
            let python_dir = format!("{}\\AppData\\Local\\Programs\\Python", user_profile);
            if let Ok(entries) = std::fs::read_dir(&python_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let exe_path = path.join("python.exe");
                        if exe_path.exists() {
                            return Some(exe_path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
        // 3. Look in Program Files
        for program_files in &["C:\\Program Files", "C:\\Program Files (x86)"] {
            if let Ok(entries) = std::fs::read_dir(program_files) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("Python3") {
                        let exe_path = entry.path().join("python.exe");
                        if exe_path.exists() {
                            return Some(exe_path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

async fn get_python_cmd() -> String {
    for py in &["python", "python3", "py"] {
        if let Ok(output) = Command::new(py).arg("--version").output().await {
            if output.status.success() {
                let stdout_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
                let stderr_str = String::from_utf8_lossy(&output.stderr).trim().to_string();
                let ver = if !stdout_str.is_empty() {
                    stdout_str
                } else {
                    stderr_str
                };
                if !ver.is_empty() {
                    return py.to_string();
                }
            }
        }
    }
    if cfg!(target_os = "windows") {
        if let Some(path) = find_python_on_windows().await {
            return path;
        }
    }
    "python".to_string()
}

async fn find_pio() -> Option<(String, Vec<String>)> {
    // 1. Try direct `pio` binary via PATH
    if let Ok(output) = Command::new("pio").arg("--version").output().await {
        if output.status.success() {
            return Some(("pio".to_string(), vec![]));
        }
    }

    // 2. Try direct `platformio` binary via PATH
    if let Ok(output) = Command::new("platformio").arg("--version").output().await {
        if output.status.success() {
            return Some(("platformio".to_string(), vec![]));
        }
    }

    // 3. Try `python -m platformio` using the detected python cmd
    let py = get_python_cmd().await;
    if let Ok(output) = Command::new(&py)
        .args(["-m", "platformio", "--version"])
        .output()
        .await
    {
        if output.status.success() {
            return Some((py, vec!["-m".to_string(), "platformio".to_string()]));
        }
    }

    None
}

#[allow(dead_code)]
async fn run_pio_sync(args: &[&str]) -> Result<std::process::Output, String> {
    let (exe, base_args) = find_pio().await.ok_or_else(|| {
        "PlatformIO not found. Install it with: pip install platformio".to_string()
    })?;

    let mut cmd = Command::new(&exe);
    for arg in &base_args {
        cmd.arg(arg);
    }
    for arg in args {
        cmd.arg(arg);
    }
    cmd.output()
        .await
        .map_err(|e| format!("Failed to run pio: {}", e))
}

async fn run_pio_async(args: Vec<String>) -> Result<std::process::Output, String> {
    let (exe, base_args) = find_pio().await.ok_or_else(|| {
        "PlatformIO not found. Install it with: pip install platformio".to_string()
    })?;

    let mut cmd = Command::new(&exe);

    for arg in &base_args {
        cmd.arg(arg);
    }

    for arg in &args {
        cmd.arg(arg);
    }

    cmd.output()
        .await
        .map_err(|e| format!("Failed to run pio: {}", e))
}

#[tauri::command]
pub async fn pio_detect() -> Result<PioStatus, String> {
    let mut status = PioStatus {
        installed: false,
        version: None,
        python: None,
        pio_path: None,
    };

    match find_pio().await {
        Some((ref exe, ref base_args)) => {
            let mut cmd = Command::new(exe);
            for arg in base_args {
                cmd.arg(arg);
            }
            cmd.arg("--version");

            if let Ok(output) = cmd.output().await {
                if output.status.success() {
                    status.installed = true;
                    status.pio_path = Some(if base_args.is_empty() {
                        exe.clone()
                    } else {
                        format!("{} {}", exe, base_args.join(" "))
                    });
                    status.version =
                        Some(String::from_utf8_lossy(&output.stdout).trim().to_string());
                }
            }
        }
        None => {}
    }

    // Check python version (needed for pip install)
    let py = get_python_cmd().await;
    if let Ok(output) = Command::new(&py).arg("--version").output().await {
        let stdout_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let stderr_str = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let ver = if !stdout_str.is_empty() {
            stdout_str
        } else {
            stderr_str
        };
        if !ver.is_empty() {
            status.python = Some(ver);
        }
    }

    Ok(status)
}

#[tauri::command]
pub async fn pio_install() -> Result<PioResult, String> {
    let py = get_python_cmd().await;

    let result = Command::new(&py)
        .args(["-m", "pip", "install", "platformio"])
        .output()
        .await
        .map_err(|e| format!("Failed to run pip: {}", e))?;

    Ok(PioResult {
        success: result.status.success(),
        output: String::from_utf8_lossy(&result.stdout).to_string(),
        error: if result.status.success() {
            None
        } else {
            Some(String::from_utf8_lossy(&result.stderr).to_string())
        },
    })
}

#[tauri::command]
pub async fn pio_init(path: String, board: Option<String>) -> Result<PioResult, String> {
    let mut args = vec![
        "project".to_string(),
        "init".to_string(),
        "-d".to_string(),
        path,
    ];

    if let Some(b) = board {
        args.extend(["-b".to_string(), b]);
    }

    let output = run_pio_async(args).await?;

    Ok(PioResult {
        success: output.status.success(),
        output: String::from_utf8_lossy(&output.stdout).to_string(),
        error: if output.status.success() {
            None
        } else {
            Some(String::from_utf8_lossy(&output.stderr).to_string())
        },
    })
}

#[tauri::command]
pub async fn pio_run(target: String, directory: String) -> Result<PioResult, String> {
    let args = vec![
        "run".to_string(),
        "-d".to_string(),
        directory,
        "-t".to_string(),
        target,
    ];
    let output = run_pio_async(args).await?;

    Ok(PioResult {
        success: output.status.success(),
        output: String::from_utf8_lossy(&output.stdout).to_string(),
        error: if output.status.success() {
            None
        } else {
            Some(String::from_utf8_lossy(&output.stderr).to_string())
        },
    })
}

/// Open PlatformIO Home, the same web UI embedded by the VS Code extension.
/// Keep it in a child process because `pio home` is a long-running server.
#[tauri::command]
pub async fn pio_home(directory: Option<String>) -> Result<(), String> {
    let (exe, base_args) = find_pio()
        .await
        .ok_or_else(|| "PlatformIO not found. Install PlatformIO Core first.".to_string())?;

    let mut cmd = Command::new(exe);
    for arg in base_args {
        cmd.arg(arg);
    }
    cmd.arg("home");

    if let Some(dir) = directory.filter(|d| !d.trim().is_empty()) {
        cmd.current_dir(dir);
    }

    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to spawn pio home: {}", e))
}

#[tauri::command]
pub async fn pio_list_boards(search: Option<String>) -> Result<Vec<String>, String> {
    let args = vec!["boards".to_string()];
    let output = run_pio_async(args).await?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    let out = String::from_utf8_lossy(&output.stdout);
    let mut boards: Vec<String> = Vec::new();

    for line in out.lines().skip(2) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(ref search_term) = search {
            if line.to_lowercase().contains(&search_term.to_lowercase()) {
                boards.push(line.to_string());
            }
        } else {
            boards.push(line.to_string());
        }
    }

    Ok(boards)
}
