#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;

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

    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![list_system_printers])
        .run(tauri::generate_context!())
        .expect("Gagal menjalankan Reverside POS Desktop");
}
