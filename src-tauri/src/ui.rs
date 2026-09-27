//! Creating and closing the app's windows.

use crate::{core::SharedCore, scheduler::Reminder};
use std::{
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::Duration,
};
use tauri::{window::Color, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const SETTINGS_WINDOW: &str = "settings";
pub const BLINK_WINDOW: &str = "blink";

const TOAST_WIDTH: f64 = 340.0;
const TOAST_HEIGHT: f64 = 92.0;
const TOAST_MARGIN: f64 = 16.0;

/// Bumped every time a toast opens, so an old toast's close timer can't
/// close a newer toast.
static TOAST_GENERATION: AtomicU64 = AtomicU64::new(0);

fn page() -> WebviewUrl {
    WebviewUrl::App("index.html".into())
}

/// Opens the settings window, or focuses it if it is already open.
pub fn open_settings(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SETTINGS_WINDOW) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let result = WebviewWindowBuilder::new(app, SETTINGS_WINDOW, page())
        .title("Settings")
        .inner_size(560.0, 720.0)
        .min_inner_size(440.0, 400.0)
        .build();
    if let Err(e) = result {
        eprintln!("failed to open settings window: {e}");
    }
}

pub fn show_reminder(app: &AppHandle, reminder: Reminder) {
    match reminder {
        Reminder::Blink => {
            let secs = app.state::<SharedCore>().lock().unwrap().file.settings.blink.reminder_duration_seconds;
            show_blink(app, secs as u64);
        }
        Reminder::Break { .. } => println!("break due (overlay not built yet)"),
    }
}

/// Shows the small blink toast in the corner, then closes it after `secs`.
/// It never takes keyboard focus, so it can't interrupt typing.
pub fn show_blink(app: &AppHandle, secs: u64) {
    close_blink(app);
    let Some((x, y)) = toast_position(app, TOAST_WIDTH, TOAST_HEIGHT) else {
        return;
    };
    let result = WebviewWindowBuilder::new(app, BLINK_WINDOW, page())
        .title("Blink reminder")
        .inner_size(TOAST_WIDTH, TOAST_HEIGHT)
        .position(x, y)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .background_color(Color(24, 25, 27, 255))        .build();
    if let Err(e) = result {
        eprintln!("failed to show blink reminder: {e}");
        return;
    }

    let generation = TOAST_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    thread::spawn(move || {
        // A little extra so the fade-out animation can finish.
        thread::sleep(Duration::from_secs(secs) + Duration::from_millis(600));
        if TOAST_GENERATION.load(Ordering::SeqCst) == generation {
            close_blink(&app);
        }
    });
}

pub fn close_blink(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(BLINK_WINDOW) {
        let _ = win.destroy();
    }
}

/// Where a toast of this size goes on the primary monitor, in logical pixels:
/// bottom-right on Windows (next to the tray), top-right on macOS (under
/// the menu bar, where macOS shows its own notifications).
fn toast_position(app: &AppHandle, width: f64, height: f64) -> Option<(f64, f64)> {
    let monitor = app.primary_monitor().ok().flatten()?;
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let left = area.position.x as f64 / scale;
    let top = area.position.y as f64 / scale;
    let right = left + area.size.width as f64 / scale;
    let bottom = top + area.size.height as f64 / scale;

    let x = right - width - TOAST_MARGIN;
    let y = if cfg!(target_os = "macos") { top + TOAST_MARGIN } else { bottom - height - TOAST_MARGIN };
    Some((x, y))
}
