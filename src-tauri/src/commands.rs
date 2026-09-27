//! Functions the frontend can call with `invoke("name", args)`.

use crate::{
    core::SharedCore,
    settings::Settings,
    sound::{self, Chime},
    ui,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn get_settings(core: State<'_, SharedCore>) -> Settings {
    core.lock().unwrap().file.settings.clone()
}

/// Saves new settings and returns them after sanitizing, so the UI can
/// show any value that was clamped.
#[tauri::command]
pub fn save_settings(app: AppHandle, core: State<'_, SharedCore>, mut settings: Settings) -> Settings {
    settings.sanitize();
    {
        let mut core = core.lock().unwrap();
        core.file.settings = settings.clone();
        core.save();
    }
    crate::autostart::apply(&app, settings.general.start_at_login);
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
    ui::show_blink(&app);
}

/// "Test sound" buttons in settings. Plays even if the sound is switched off.
#[tauri::command]
pub fn test_sound(chime: Chime) {
    sound::play(chime);
}

/// Clicking the blink toast closes it early.
#[tauri::command]
pub fn dismiss_blink(app: AppHandle) {
    ui::close_blink(&app);
}

/// "Take a break now" button in settings (the tray has the same item).
#[tauri::command]
pub async fn take_break_now(app: AppHandle) {
    let reminder = app.state::<SharedCore>().lock().unwrap().start_break_now();
    if reminder.is_some() {
        ui::show_break(&app);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakInfo {
    can_snooze: bool,
    snooze_minutes: u32,
    /// Minutes of screen time that led to this break.
    screen_minutes: u64,
}

#[tauri::command]
pub fn get_break_info(core: State<'_, SharedCore>) -> BreakInfo {
    let core = core.lock().unwrap();
    BreakInfo {
        can_snooze: core.break_can_snooze,
        snooze_minutes: core.file.settings.break_.snooze_minutes,
        screen_minutes: core.sched.break_elapsed / 60,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingPrompt {
    /// Friendly name, e.g. "Zoom".
    app_name: String,
}

#[tauri::command]
pub fn get_meeting_prompt(core: State<'_, SharedCore>) -> Option<MeetingPrompt> {
    let core = core.lock().unwrap();
    core.prompt_app.as_deref().map(|app| MeetingPrompt { app_name: crate::meeting::display_name(app) })
}

// These close the very window that calls them, so they're async too.

/// "Pause reminders" (accept) or "Not now" on the meeting prompt.
#[tauri::command]
pub async fn answer_meeting_prompt(app: AppHandle, accept: bool) {
    {
        let core = app.state::<SharedCore>();
        let mut core = core.lock().unwrap();
        if let Some(meeting_app) = core.prompt_app.take() {
            if accept {
                core.start_meeting(None, Some(meeting_app));
                ui::close_blink(&app);
            }
        }
    }
    ui::close_meeting_prompt(&app);
    crate::tray::refresh(&app);
}

#[tauri::command]
pub async fn finish_break(app: AppHandle) {
    app.state::<SharedCore>().lock().unwrap().finish_break();
    ui::close_break(&app);
}

#[tauri::command]
pub async fn snooze_break(app: AppHandle) {
    let snoozed = app.state::<SharedCore>().lock().unwrap().snooze_break();
    if snoozed {
        ui::close_break(&app);
    }
}
