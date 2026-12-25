#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod local_server;

use local_server::{LocalServerManager, LocalServerStatus};
use std::process::Command;
use tauri::Manager;

#[tauri::command]
fn get_local_server_status(state: tauri::State<'_, LocalServerManager>) -> LocalServerStatus {
    state.status()
}

#[tauri::command]
fn save_desktop_server_mode(
    state: tauri::State<'_, LocalServerManager>,
    mode: String,
    remote_url: String,
    allow_lan: bool,
) -> Result<LocalServerStatus, String> {
    state.save_mode(mode, remote_url, allow_lan)
}

#[tauri::command]
fn restart_local_server(
    state: tauri::State<'_, LocalServerManager>,
) -> Result<LocalServerStatus, String> {
    state.restart()
}

#[tauri::command]
fn list_system_printers() -> Vec<String> {
    let mut printers = Vec::new();

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(output) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-Printer | Select-Object -ExpandProperty Name",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if output.status.success() {
                for line in String::from_utf8_lossy(&output.stdout).lines() {
                    let name = line.trim();
                    if !name.is_empty() && !printers.contains(&name.to_string()) {
                        printers.push(name.to_string());
                    }
                }
            }
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        if let Ok(output) = Command::new("lpstat").arg("-p").output() {
            if output.status.success() {
                for line in String::from_utf8_lossy(&output.stdout).lines() {
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("printer ") {
                        if let Some(name) = rest.split_whitespace().next() {
                            if !name.is_empty() && !printers.contains(&name.to_string()) {
                                printers.push(name.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    printers
}

fn main() {
    #[cfg(target_os = "linux")]
    {
        // Prevent WebKitGTK DMABUF/EGL protocol crash (Error 71) on Wayland + NVIDIA/Nouveau
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()));
            let resource_dir = app.path().resource_dir().ok();
            let manager = LocalServerManager::new(exe_dir, resource_dir);
            manager.start_background();
            app.manage(manager);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_system_printers,
            get_local_server_status,
            save_desktop_server_mode,
            restart_local_server
        ])
        .build(tauri::generate_context!())
        .expect("Gagal menjalankan Reverside POS Desktop");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            if let Some(manager) = app_handle.try_state::<LocalServerManager>() {
                manager.stop_all();
            }
        }
    });
}
