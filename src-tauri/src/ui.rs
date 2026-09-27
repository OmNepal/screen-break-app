//! Creating and closing the app's windows.

use crate::{
    core::SharedCore,
    scheduler::Reminder,
    sound::{self, Chime},
};
use std::{
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::Duration,
};
use tauri::{window::Color, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const SETTINGS_WINDOW: &str = "settings";
pub const BLINK_WINDOW: &str = "blink";
/// One break window per monitor: "break-0", "break-1", …
pub const BREAK_WINDOW_PREFIX: &str = "break-";

const TOAST_WIDTH: f64 = 340.0;
const TOAST_HEIGHT: f64 = 92.0;
const TOAST_MARGIN: f64 = 16.0;

pub const MEETING_PROMPT_WINDOW: &str = "meeting-prompt";
const PROMPT_WIDTH: f64 = 360.0;
const PROMPT_HEIGHT: f64 = 124.0;
const PROMPT_TIMEOUT_SECS: u64 = 60;

/// Bumped every time a toast opens, so an old toast's close timer can't
/// close a newer toast. Same idea for the meeting prompt.
static TOAST_GENERATION: AtomicU64 = AtomicU64::new(0);
static PROMPT_GENERATION: AtomicU64 = AtomicU64::new(0);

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

/// Must be called without holding the core lock.
pub fn show_reminder(app: &AppHandle, reminder: Reminder) {
    match reminder {
        Reminder::Blink => show_blink(app),
        Reminder::Break { .. } => show_break(app),
    }
}

/// Covers every monitor with a break screen, and plays the break chime if
/// that's switched on. Closing any of the windows (e.g. Alt+F4) counts as
/// taking the break (see `lib.rs`). Must be called without holding the core lock.
pub fn show_break(app: &AppHandle) {
    close_blink(app);
    close_break(app);
    if app.state::<SharedCore>().lock().unwrap().file.settings.break_.sound {
        sound::play(Chime::Break);
    }

    let monitors = app.available_monitors().unwrap_or_default();
    let primary_pos = app.primary_monitor().ok().flatten().map(|m| *m.position());

    for (i, monitor) in monitors.iter().enumerate() {
        let is_primary = primary_pos.map_or(i == 0, |p| p == *monitor.position());
        let scale = monitor.scale_factor();
        let pos = monitor.position().to_logical::<f64>(scale);
        let size = monitor.size().to_logical::<f64>(scale);

        let result = WebviewWindowBuilder::new(app, format!("{BREAK_WINDOW_PREFIX}{i}"), page())
            .title("Time for a break")
            .position(pos.x, pos.y)
            .inner_size(size.width, size.height)
            .decorations(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible_on_all_workspaces(true)
            // On Windows a shadow adds an invisible resize border, which
            // left a thin strip of the desktop uncovered.
            .shadow(false)
            .focused(is_primary)
            .background_color(Color(13, 17, 23, 255))
            .build();
        match result {
            Ok(win) => {
                // Snap to the monitor's exact pixels, in case scaling rounded anything.
                let _ = win.set_position(*monitor.position());
                let _ = win.set_size(*monitor.size());
                if is_primary {
                    let _ = win.set_focus();
                }
            }
            Err(e) => eprintln!("failed to show break screen on monitor {i}: {e}"),
        }
    }

    // No monitor info at all (very unusual): still show something rather than nothing.
    if monitors.is_empty() {
        let _ = WebviewWindowBuilder::new(app, format!("{BREAK_WINDOW_PREFIX}0"), page())
            .title("Time for a break")
            .maximized(true)
            .decorations(false)
            .always_on_top(true)
            .build();
    }
}

pub fn close_break(app: &AppHandle) {
    for (label, win) in app.webview_windows() {
        if label.starts_with(BREAK_WINDOW_PREFIX) {
            let _ = win.destroy();
        }
    }
}

/// Shows the small blink toast in the corner (plus the chime, if switched
/// on), then closes it after the configured number of seconds. It never
/// takes keyboard focus, so it can't interrupt typing. Must be called
/// without holding the core lock.
pub fn show_blink(app: &AppHandle) {
    let (secs, play_sound) = {
        let core = app.state::<SharedCore>();
        let core = core.lock().unwrap();
        let blink = &core.file.settings.blink;
        (blink.reminder_duration_seconds as u64, blink.sound)
    };
    close_blink(app);
    if play_sound {
        sound::play(Chime::Blink);
    }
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

/// Asks "Zoom is running. Pause reminders until it closes?" in the corner.
/// Sits just above where the blink toast goes, so the two never overlap.
/// Goes away by itself after a minute (counts as "Not now"). The page asks
/// the core which app it's about (`Core::prompt_app`).
pub fn show_meeting_prompt(app: &AppHandle) {
    close_meeting_prompt(app);
    let Some((x, y)) = toast_position(app, PROMPT_WIDTH, PROMPT_HEIGHT) else {
        return;
    };
    let offset = TOAST_HEIGHT + TOAST_MARGIN / 2.0;
    let y = if cfg!(target_os = "macos") { y + offset } else { y - offset };
    let result = WebviewWindowBuilder::new(app, MEETING_PROMPT_WINDOW, page())
        .title("Meeting detected")
        .inner_size(PROMPT_WIDTH, PROMPT_HEIGHT)
        .position(x, y)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .background_color(Color(24, 25, 27, 255))
        .build();
    if let Err(e) = result {
        eprintln!("failed to show meeting prompt: {e}");
        return;
    }

    let generation = PROMPT_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(PROMPT_TIMEOUT_SECS));
        if PROMPT_GENERATION.load(Ordering::SeqCst) == generation {
            app.state::<SharedCore>().lock().unwrap().prompt_app = None;
            close_meeting_prompt(&app);
        }
    });
}

pub fn close_meeting_prompt(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(MEETING_PROMPT_WINDOW) {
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
