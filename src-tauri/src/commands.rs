//! Functions the frontend can call with `invoke("name", args)`.

use crate::{core::SharedCore, settings::Settings};
use tauri::State;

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
