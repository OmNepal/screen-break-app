//! A background thread that ticks once a second and drives the scheduler.

use crate::{
    core::{unix_now, PromptAction, SharedCore},
    meeting::Detector,
    platform,
    settings::MeetingDetection,
    tray, ui,
};
use std::{thread, time::Duration};
use tauri::{AppHandle, Manager};

/// Listing every running program costs a little CPU, so do it every few seconds.
const MEETING_SCAN_EVERY_TICKS: u64 = 5;

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut detector = Detector::new();
        for n in 0u64.. {
            thread::sleep(Duration::from_secs(1));
            tick(&app);
            if n % MEETING_SCAN_EVERY_TICKS == 0 {
                scan_meeting_apps(&app, &mut detector);
            }
        }
    });
}

fn tick(app: &AppHandle) {
    // Ask the OS before taking the lock, so the lock is held as briefly as possible.
    let locked = platform::is_screen_locked();
    let (reminder, view) = {
        let mut core = app.state::<SharedCore>().inner().lock().unwrap();
        let reminder = core.tick(unix_now(), locked);
        (reminder, core.tray_view())
    };
    if let Some(reminder) = reminder {
        ui::show_reminder(app, reminder);
    }
    tray::update(app, view);
}

fn scan_meeting_apps(app: &AppHandle, detector: &mut Detector) {
    let core = app.state::<SharedCore>();
    let (watched, needed) = {
        let core = core.lock().unwrap();
        let meeting = &core.file.settings.meeting;
        let needed = meeting.detection != MeetingDetection::Off || core.file.state.meeting_mode.app.is_some();
        (meeting.apps.clone(), needed)
    };
    if !needed {
        return;
    }

    let changes = detector.scan(&watched);
    let actions: Vec<PromptAction> = {
        let mut core = core.lock().unwrap();
        let actions = changes.into_iter().map(|c| core.on_meeting_app(c)).collect();
        core.end_meeting_if_app_gone(detector);
        actions
    };
    for action in actions {
        match action {
            PromptAction::Show(_) => ui::show_meeting_prompt(app),
            PromptAction::Close => ui::close_meeting_prompt(app),
            PromptAction::None => {}
        }
    }
    tray::refresh(app);
}
