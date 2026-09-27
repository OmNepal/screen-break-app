//! A background thread that ticks once a second and drives the scheduler.

use crate::{
    core::{unix_now, SharedCore},
    platform, tray, ui,
};
use std::{thread, time::Duration};
use tauri::{AppHandle, Manager};

pub fn start(app: AppHandle) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(1));
        tick(&app);
    });
}

fn tick(app: &AppHandle) {
    // Ask the OS before taking the lock, so the lock is held as briefly as possible.
    let locked = platform::is_screen_locked();
    let (reminder, status) = {
        let mut core = app.state::<SharedCore>().inner().lock().unwrap();
        let reminder = core.tick(unix_now(), locked);
        (reminder, core.status_line())
    };
    if let Some(reminder) = reminder {
        ui::show_reminder(app, reminder);
    }
    tray::set_status(app, &status);
}
