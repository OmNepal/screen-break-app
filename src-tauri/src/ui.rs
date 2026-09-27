//! Creating and closing the app's windows.

use crate::scheduler::Reminder;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const SETTINGS_WINDOW: &str = "settings";

/// Opens the settings window, or focuses it if it is already open.
pub fn open_settings(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SETTINGS_WINDOW) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let result = WebviewWindowBuilder::new(app, SETTINGS_WINDOW, WebviewUrl::App("index.html".into()))
        .title("Settings")
        .inner_size(560.0, 720.0)
        .min_inner_size(440.0, 400.0)
        .build();
    if let Err(e) = result {
        eprintln!("failed to open settings window: {e}");
    }
}

pub fn show_reminder(_app: &AppHandle, reminder: Reminder) {
    // Windows for these come next; for now, just log.
    println!("reminder due: {reminder:?}");
}
