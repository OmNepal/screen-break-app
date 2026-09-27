//! The app's shared, mutable state. One instance lives behind a Mutex in
//! Tauri's managed state; the tray, commands and timer thread all use it.

use crate::scheduler::{Config, Reminder, Scheduler};
use crate::tray::TrayView;
use crate::meeting::{Change, Detector};
use crate::settings::{self, MeetingDetection, MeetingMode, SettingsFile};
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

pub type SharedCore = Mutex<Core>;

/// How often the timer counters are written to disk (seconds).
const PERSIST_EVERY_SECS: u64 = 30;

#[derive(Debug, PartialEq, Eq)]
pub enum PromptAction {
    None,
    Show(String),
    Close,
}

pub struct Core {
    pub dir: PathBuf,
    pub file: SettingsFile,
    pub sched: Scheduler,
    /// Whether the break screen currently showing offers a snooze button.
    pub break_can_snooze: bool,
    /// The meeting app the "turn on meeting mode?" prompt is asking about.
    pub prompt_app: Option<String>,
    last_persist: u64,
}

pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Core {
    pub fn new(dir: PathBuf, file: SettingsFile) -> Self {
        let now = unix_now();
        let cfg = Config::from(&file.settings);
        let st = &file.state;
        let sched = Scheduler::restore(&cfg, st.blink_elapsed_seconds, st.break_elapsed_seconds, st.saved_at, now);
        Self { dir, file, sched, break_can_snooze: false, prompt_app: None, last_persist: now }
    }

    pub fn config(&self) -> Config {
        Config::from(&self.file.settings)
    }

    /// One step of the timer. Returns a reminder to show, if one is due.
    pub fn tick(&mut self, now: u64, locked: bool) -> Option<Reminder> {
        let meeting = &self.file.state.meeting_mode;
        if meeting.active && meeting.expires_at.is_some_and(|t| now >= t) {
            self.end_meeting();
        }

        let cfg = self.config();
        let in_meeting = self.file.state.meeting_mode.active;
        let reminder = self.sched.tick(&cfg, now, locked, in_meeting);

        if let Some(Reminder::Break { can_snooze }) = reminder {
            self.break_can_snooze = can_snooze;
        }

        let lock_changed = self.file.state.screen_locked != locked;
        self.file.state.screen_locked = locked;
        if lock_changed || reminder.is_some() || now.saturating_sub(self.last_persist) >= PERSIST_EVERY_SECS {
            self.save_at(now);
        }
        reminder
    }

    /// "Take a break now". Returns the reminder to show, or None if a break is already showing.
    pub fn start_break_now(&mut self) -> Option<Reminder> {
        let reminder = self.sched.start_break_now();
        if reminder.is_some() {
            self.break_can_snooze = false;
        }
        reminder
    }

    pub fn finish_break(&mut self) {
        self.sched.finish_break();
        self.save();
    }

    /// Returns false (and changes nothing) if this break doesn't allow snoozing.
    pub fn snooze_break(&mut self) -> bool {
        if !self.break_can_snooze || !self.sched.is_break_open() {
            return false;
        }
        let cfg = self.config();
        self.sched.snooze_break(&cfg);
        self.save();
        true
    }

    /// Turns meeting mode on. `minutes: None` means until turned off; `app`
    /// ties it to a running meeting app (it ends when that app quits).
    pub fn start_meeting(&mut self, minutes: Option<u64>, app: Option<String>) {
        self.file.state.meeting_mode = MeetingMode {
            active: true,
            expires_at: minutes.map(|m| unix_now() + m * 60),
            app,
        };
        self.save();
    }

    pub fn end_meeting(&mut self) {
        self.file.state.meeting_mode = MeetingMode::default();
        self.save();
    }

    pub fn in_meeting(&self) -> bool {
        self.file.state.meeting_mode.active
    }

    /// Reacts to a meeting app starting or quitting. Returns what the UI
    /// should do about the "turn on meeting mode?" prompt.
    pub fn on_meeting_app(&mut self, change: Change) -> PromptAction {
        match change {
            Change::Started(app) => {
                if self.in_meeting() {
                    return PromptAction::None;
                }
                match self.file.settings.meeting.detection {
                    MeetingDetection::Off => PromptAction::None,
                    MeetingDetection::Auto => {
                        self.start_meeting(None, Some(app));
                        PromptAction::None
                    }
                    MeetingDetection::Prompt => {
                        self.prompt_app = Some(app.clone());
                        PromptAction::Show(app)
                    }
                }
            }
            Change::Stopped(app) => {
                if self.file.state.meeting_mode.app.as_deref() == Some(app.as_str()) {
                    self.end_meeting();
                }
                if self.prompt_app.as_deref() == Some(app.as_str()) {
                    self.prompt_app = None;
                    return PromptAction::Close;
                }
                PromptAction::None
            }
        }
    }

    /// Meeting mode that's tied to an app ends if that app is gone, e.g.
    /// after a restart, or if it quit while detection was switched off.
    pub fn end_meeting_if_app_gone(&mut self, detector: &Detector) {
        if let Some(app) = &self.file.state.meeting_mode.app {
            if !detector.is_running(app) {
                self.end_meeting();
            }
        }
    }

    pub fn tray_view(&self) -> TrayView {
        TrayView { status: self.status_line(), in_meeting: self.in_meeting() }
    }

    /// The one-line status shown at the top of the tray menu.
    pub fn status_line(&self) -> String {
        let cfg = self.config();
        if self.file.state.screen_locked {
            return "Paused while the screen is locked".into();
        }
        if self.sched.is_break_open() {
            return "On a break".into();
        }
        let meeting = &self.file.state.meeting_mode;
        if meeting.active {
            return match (&meeting.app, meeting.expires_at) {
                (Some(app), _) => format!("Meeting mode on while {} is open", crate::meeting::display_name(app)),
                (None, Some(t)) => format!("Meeting mode on: {} left", format_duration(t.saturating_sub(unix_now()))),
                (None, None) => "Meeting mode on until you turn it off".into(),
            };
        }
        match self.sched.secs_until_break(&cfg) {
            Some(secs) => format!("Next break in {}", format_duration(secs)),
            None => "Break reminders are off".into(),
        }
    }

    pub fn save(&mut self) {
        self.save_at(unix_now());
    }

    fn save_at(&mut self, now: u64) {
        let state = &mut self.file.state;
        state.blink_elapsed_seconds = self.sched.blink_elapsed;
        state.break_elapsed_seconds = self.sched.break_elapsed;
        state.saved_at = now;
        self.last_persist = now;
        if let Err(e) = settings::save(&self.dir, &self.file) {
            eprintln!("failed to save settings: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core_in_temp_dir(name: &str) -> Core {
        let dir = std::env::temp_dir().join(format!("screen-break-app-test-{name}-{}", std::process::id()));
        let file = settings::load_or_init(&dir).unwrap();
        Core::new(dir, file)
    }

    #[test]
    fn timed_meeting_mode_ends_by_itself() {
        let mut core = core_in_temp_dir("meeting-expiry");
        core.start_meeting(Some(30), None);
        assert!(core.in_meeting());
        assert!(core.status_line().starts_with("Meeting mode on: 30 min left"));

        let now = unix_now();
        core.tick(now + 29 * 60, false);
        assert!(core.in_meeting());
        core.tick(now + 30 * 60 + 1, false);
        assert!(!core.in_meeting());
        let _ = std::fs::remove_dir_all(&core.dir);
    }

    #[test]
    fn open_ended_meeting_mode_stays_on() {
        let mut core = core_in_temp_dir("meeting-open");
        core.start_meeting(None, None);
        core.tick(unix_now() + 10 * 3600, false);
        assert!(core.in_meeting());
        assert_eq!(core.status_line(), "Meeting mode on until you turn it off");
        core.end_meeting();
        assert!(!core.in_meeting());
        let _ = std::fs::remove_dir_all(&core.dir);
    }

    #[test]
    fn meeting_app_detection_follows_the_setting() {
        let mut core = core_in_temp_dir("detection");
        let zoom = || Change::Started("zoom".into());

        core.file.settings.meeting.detection = MeetingDetection::Off;
        assert_eq!(core.on_meeting_app(zoom()), PromptAction::None);
        assert!(!core.in_meeting());

        core.file.settings.meeting.detection = MeetingDetection::Prompt;
        assert_eq!(core.on_meeting_app(zoom()), PromptAction::Show("zoom".into()));
        assert!(!core.in_meeting(), "prompt mode only asks");
        assert_eq!(core.on_meeting_app(Change::Stopped("zoom".into())), PromptAction::Close);

        core.file.settings.meeting.detection = MeetingDetection::Auto;
        core.on_meeting_app(zoom());
        assert!(core.in_meeting());
        assert_eq!(core.status_line(), "Meeting mode on while Zoom is open");
        core.on_meeting_app(Change::Stopped("zoom".into()));
        assert!(!core.in_meeting(), "ends when the app quits");
        let _ = std::fs::remove_dir_all(&core.dir);
    }

    #[test]
    fn app_quitting_does_not_end_manual_meeting_mode() {
        let mut core = core_in_temp_dir("manual-vs-app");
        core.start_meeting(Some(60), None);
        core.on_meeting_app(Change::Stopped("zoom".into()));
        assert!(core.in_meeting());
        let _ = std::fs::remove_dir_all(&core.dir);
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(format_duration(90), "2 min");
        assert_eq!(format_duration(3600), "1 h");
        assert_eq!(format_duration(3900), "1 h 5 min");
    }
}

/// 90 -> "2 min", 3900 -> "1 h 5 min". Rounds up so "0 min" never shows.
pub fn format_duration(secs: u64) -> String {
    let mins = secs.div_ceil(60);
    match (mins / 60, mins % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}
