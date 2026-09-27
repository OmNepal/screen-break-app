//! The tray (Windows) / menu bar (macOS) icon and its menu.

use crate::{core::SharedCore, ui};
use std::sync::Mutex;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    App, AppHandle, Manager, Wry,
};

/// What the menu should currently show. Compared with the last one so the
/// menu is only touched when something actually changed.
#[derive(Clone, PartialEq, Default)]
pub struct TrayView {
    pub status: String,
    pub in_meeting: bool,
}

/// Menu items whose text or state changes while the app runs.
pub struct TrayState {
    status: MenuItem<Wry>,
    meeting: Submenu<Wry>,
    meeting_off: MenuItem<Wry>,
    last: Mutex<TrayView>,
}

pub fn create(app: &App) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Starting…", false, None::<&str>)?;
    let meeting_off = MenuItem::with_id(app, "meeting_off", "Turn off", false, None::<&str>)?;
    let meeting = Submenu::with_items(
        app,
        "Meeting mode",
        true,
        &[
            &MenuItem::with_id(app, "meeting_30", "For 30 minutes", true, None::<&str>)?,
            &MenuItem::with_id(app, "meeting_60", "For 1 hour", true, None::<&str>)?,
            &MenuItem::with_id(app, "meeting_120", "For 2 hours", true, None::<&str>)?,
            &MenuItem::with_id(app, "meeting_on", "Until I turn it off", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &meeting_off,
        ],
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &meeting,
            &MenuItem::with_id(app, "break_now", "Take a break now", true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", "Settings...", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?,
        ],
    )?;

    // macOS menu bar icons are black "template" images that macOS recolors
    // to suit a light or dark menu bar; Windows shows the colored app icon.
    let builder = if cfg!(target_os = "macos") {
        TrayIconBuilder::with_id("main")
            .icon(Image::from_bytes(include_bytes!("../icons/tray-template.png"))?)
            .icon_as_template(true)
    } else {
        TrayIconBuilder::with_id("main").icon(app.default_window_icon().expect("bundle icon missing").clone())
    };

    builder
        .tooltip("screen-break-app")
        .menu(&menu)
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .build(app)?;

    app.manage(TrayState { status, meeting, meeting_off, last: Mutex::new(TrayView::default()) });
    Ok(())
}

fn on_menu(app: &AppHandle, id: &str) {
    let core = app.state::<SharedCore>();
    match id {
        "meeting_30" | "meeting_60" | "meeting_120" | "meeting_on" => {
            let minutes = id.strip_prefix("meeting_").and_then(|m| m.parse().ok());
            core.lock().unwrap().start_meeting(minutes, None);
            ui::close_blink(app);
        }
        "meeting_off" => core.lock().unwrap().end_meeting(),
        "break_now" => {
            let reminder = core.lock().unwrap().start_break_now();
            if reminder.is_some() {
                ui::show_break(app);
            }
        }
        "settings" => ui::open_settings(app),
        "quit" => app.exit(0),
        _ => return,
    }
    refresh(app);
}

/// Re-reads the current state and updates the menu to match.
pub fn refresh(app: &AppHandle) {
    let view = app.state::<SharedCore>().lock().unwrap().tray_view();
    update(app, view);
}

/// Updates the menu (and tooltip), skipping the work if nothing changed.
pub fn update(app: &AppHandle, view: TrayView) {
    let tray = app.state::<TrayState>();
    let mut last = tray.last.lock().unwrap();
    if *last == view {
        return;
    }
    let _ = tray.status.set_text(&view.status);
    let _ = tray.meeting.set_text(if view.in_meeting { "Meeting mode (on)" } else { "Meeting mode" });
    let _ = tray.meeting_off.set_enabled(view.in_meeting);
    if let Some(icon) = app.tray_by_id("main") {
        let _ = icon.set_tooltip(Some(format!("screen-break-app: {}", view.status)));
    }
    *last = view;
}
