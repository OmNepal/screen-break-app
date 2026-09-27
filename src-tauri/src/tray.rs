//! The tray (Windows) / menu bar (macOS) icon and its menu.

use crate::{core::SharedCore, ui};
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    App, AppHandle, Manager, Wry,
};

/// Menu items whose text changes while the app runs.
pub struct TrayState {
    status: MenuItem<Wry>,
    last_status: Mutex<String>,
}

pub fn create(app: &App) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Starting…", false, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "break_now", "Take a break now", true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", "Settings...", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?,
        ],
    )?;

    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().expect("bundle icon missing").clone())
        .tooltip("screen-break-app")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "break_now" => {
                let reminder = app.state::<SharedCore>().lock().unwrap().start_break_now();
                if reminder.is_some() {
                    ui::show_break(app);
                }
            }
            "settings" => ui::open_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    app.manage(TrayState { status, last_status: Mutex::new(String::new()) });
    Ok(())
}

/// Updates the status line (and tooltip), skipping the work if nothing changed.
pub fn set_status(app: &AppHandle, text: &str) {
    let tray = app.state::<TrayState>();
    let mut last = tray.last_status.lock().unwrap();
    if *last == text {
        return;
    }
    *last = text.to_string();
    let _ = tray.status.set_text(text);
    if let Some(icon) = app.tray_by_id("main") {
        let _ = icon.set_tooltip(Some(format!("screen-break-app: {text}")));
    }
}
