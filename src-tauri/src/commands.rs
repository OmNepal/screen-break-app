//! Functions the frontend can call with `invoke("name", args)`.

use crate::{core::SharedCore, settings::Settings, ui};
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn get_settings(core: State<'_, SharedCore>) -> Settings {
    core.lock().unwrap().file.settings.clone()
}

/// Saves new settings and returns them after sanitizing, so the UI can
/// show any value that was clamped.
#[tauri::command]
pub fn save_settings(core: State<'_, SharedCore>, mut settings: Settings) -> Settings {
    settings.sanitize();
    let mut core = core.lock().unwrap();
    core.file.settings = settings.clone();
    core.save();
    settings
}

#[tauri::command]
pub fn settings_file_path(core: State<'_, SharedCore>) -> String {
    let core = core.lock().unwrap();
    core.dir.join(crate::settings::FILE_NAME).display().to_string()
}

// Commands that open windows are `async`: creating a window from a
// synchronous command can deadlock the webview on Windows.

/// "Preview" button in settings.
#[tauri::command]
pub async fn preview_blink(app: AppHandle) {
    let secs = app.state::<SharedCore>().lock().unwrap().file.settings.blink.reminder_duration_seconds;
    ui::show_blink(&app, secs as u64);
}

/// Clicking the blink toast closes it early.
#[tauri::command]
pub fn dismiss_blink(app: AppHandle) {
    ui::close_blink(&app);
}
