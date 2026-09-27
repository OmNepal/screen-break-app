//! "Start when I log in", via tauri-plugin-autostart (a registry entry on
//! Windows, a LaunchAgent on macOS).

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// Makes the OS login item match the setting. Skipped in development
/// builds, which would otherwise register the temporary dev executable.
pub fn apply(app: &AppHandle, enabled: bool) {
    if cfg!(debug_assertions) {
        return;
    }
    let launcher = app.autolaunch();
    let result = match (enabled, launcher.is_enabled().unwrap_or(false)) {
        (true, false) => launcher.enable(),
        (false, true) => launcher.disable(),
        _ => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("failed to update start-at-login: {e}");
    }
}
