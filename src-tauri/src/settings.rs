//! On-disk schema for `settings.json` in the OS app-data directory.
//! Mirrored by src/lib/settings.ts. Keep the two in sync.
//!
//! Every struct uses `#[serde(default)]`, so a file written by an older
//! version (missing newer fields) still loads, with defaults filled in.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

pub const SCHEMA_VERSION: u32 = 2;
pub const FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BlinkPreset {
    #[default]
    Recommended,
    Frequent,
    LightTouch,
    Custom,
}

impl BlinkPreset {
    /// Interval in minutes for the named presets; `None` for Custom.
    pub fn minutes(self) -> Option<u32> {
        match self {
            BlinkPreset::Recommended => Some(20),
            BlinkPreset::Frequent => Some(10),
            BlinkPreset::LightTouch => Some(30),
            BlinkPreset::Custom => None,
        }
    }
}

/// "30 min session, 3 reminders" means one reminder every 10 minutes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SessionMode {
    pub enabled: bool,
    pub session_minutes: u32,
    pub reminder_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BlinkSettings {
    pub enabled: bool,
    pub preset: BlinkPreset,
    /// Always matches the preset unless the preset is Custom.
    pub interval_minutes: u32,
    pub reminder_duration_seconds: u32,
    pub session_mode: SessionMode,
    /// A quick shake of the toast when it appears (desktops can't vibrate,
    /// so this is the silent attention cue).
    pub nudge: bool,
    pub sound: bool,
}

impl BlinkSettings {
    /// Seconds between blink reminders, after applying session mode.
    pub fn effective_interval_secs(&self) -> u64 {
        if self.session_mode.enabled {
            self.session_mode.session_minutes as u64 * 60 / self.session_mode.reminder_count as u64
        } else {
            self.interval_minutes as u64 * 60
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BreakSettings {
    pub enabled: bool,
    /// Minutes of screen-on time between breaks.
    pub interval_minutes: u32,
    /// At most one snooze per break.
    pub snooze_allowed: bool,
    pub snooze_minutes: u32,
    pub sound: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum MeetingDetection {
    Off,
    /// Ask whether to turn on meeting mode when a meeting app starts.
    #[default]
    Prompt,
    /// Turn meeting mode on automatically while a meeting app runs.
    Auto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MeetingSettings {
    pub detection: MeetingDetection,
    /// Process names to watch, compared case-insensitively without ".exe".
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GeneralSettings {
    pub start_at_login: bool,
    /// Being locked or asleep at least this long counts as a break and
    /// restarts both timers. Shorter absences just pause them.
    pub reset_after_away_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub blink: BlinkSettings,
    #[serde(rename = "break")]
    pub break_: BreakSettings,
    pub meeting: MeetingSettings,
    pub general: GeneralSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct MeetingMode {
    pub active: bool,
    /// Unix seconds. `None` while active means "until turned off".
    pub expires_at: Option<u64>,
    /// Set when meeting mode is tied to a running app; it turns off when
    /// that app quits.
    pub app: Option<String>,
}

/// Runtime state from the spec's "State to Track". Saved so a restart
/// doesn't lose meeting mode or the progress toward the next reminder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AppState {
    pub screen_locked: bool,
    pub meeting_mode: MeetingMode,
    /// Screen-on seconds since the last blink reminder.
    pub blink_elapsed_seconds: u64,
    /// Screen-on seconds since the last break.
    pub break_elapsed_seconds: u64,
    /// Unix seconds when this state was last written.
    pub saved_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct SettingsFile {
    pub version: u32,
    pub settings: Settings,
    pub state: AppState,
}

impl Default for SessionMode {
    fn default() -> Self {
        Self { enabled: false, session_minutes: 30, reminder_count: 3 }
    }
}

impl Default for BlinkSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            preset: BlinkPreset::Recommended,
            interval_minutes: 20,
            reminder_duration_seconds: 12,
            session_mode: SessionMode::default(),
            nudge: true,
            sound: false,
        }
    }
}

impl Default for BreakSettings {
    fn default() -> Self {
        Self { enabled: true, interval_minutes: 50, snooze_allowed: true, snooze_minutes: 5, sound: false }
    }
}

impl Default for MeetingSettings {
    fn default() -> Self {
        let apps = [
            "zoom",            // Zoom (Windows)
            "zoom.us",         // Zoom (macOS)
            "ms-teams",        // Microsoft Teams (new, Windows)
            "msteams",         // Microsoft Teams (new, macOS)
            "teams",           // Microsoft Teams (classic)
            "webex",           // Webex (macOS)
            "ciscocollabhost", // Webex (Windows)
        ];
        Self { detection: MeetingDetection::Prompt, apps: apps.map(String::from).to_vec() }
    }
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self { start_at_login: false, reset_after_away_minutes: 5 }
    }
}

impl Settings {
    /// Clamps values into sane ranges so a bad edit (by hand or from the UI)
    /// can't make the app misbehave, e.g. a 0-minute interval.
    pub fn sanitize(&mut self) {
        let b = &mut self.blink;
        if let Some(m) = b.preset.minutes() {
            b.interval_minutes = m;
        }
        b.interval_minutes = b.interval_minutes.clamp(1, 240);
        b.reminder_duration_seconds = b.reminder_duration_seconds.clamp(3, 60);
        b.session_mode.session_minutes = b.session_mode.session_minutes.clamp(1, 480);
        b.session_mode.reminder_count =
            b.session_mode.reminder_count.clamp(1, b.session_mode.session_minutes);

        let br = &mut self.break_;
        br.interval_minutes = br.interval_minutes.clamp(5, 480);
        br.snooze_minutes = br.snooze_minutes.clamp(1, 60);

        let mut seen = std::collections::HashSet::new();
        self.meeting.apps = self
            .meeting
            .apps
            .iter()
            .map(|a| normalize_process_name(a))
            .filter(|a| !a.is_empty() && seen.insert(a.clone()))
            .collect();

        self.general.reset_after_away_minutes = self.general.reset_after_away_minutes.clamp(1, 120);
    }
}

/// "Zoom.exe" -> "zoom". Used for both the settings list and running processes.
pub fn normalize_process_name(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

/// Loads `dir/settings.json`, writing defaults if it is missing. An
/// unreadable or invalid file is kept as `settings.json.bak` and replaced.
pub fn load_or_init(dir: &Path) -> io::Result<SettingsFile> {
    fs::create_dir_all(dir)?;
    let path = dir.join(FILE_NAME);

    if let Ok(text) = fs::read_to_string(&path) {
        // Some editors (older Notepad, PowerShell 5) put an invisible BOM
        // marker at the start of the file, which the JSON parser rejects.
        let text = text.trim_start_matches('\u{feff}');
        match serde_json::from_str::<SettingsFile>(text) {
            Ok(mut file) => {
                file.version = SCHEMA_VERSION;
                file.settings.sanitize();
                return Ok(file);
            }
            Err(_) => fs::rename(&path, dir.join(format!("{FILE_NAME}.bak")))?,
        }
    }

    let file = SettingsFile { version: SCHEMA_VERSION, ..Default::default() };
    save(dir, &file)?;
    Ok(file)
}

/// Writes to a temporary file first and then swaps it in, so a crash
/// mid-write can never leave a half-written settings.json behind.
pub fn save(dir: &Path, file: &SettingsFile) -> io::Result<()> {
    let json = serde_json::to_string_pretty(file).map_err(io::Error::other)?;
    let tmp = dir.join(format!("{FILE_NAME}.tmp"));
    fs::write(&tmp, json)?;
    fs::rename(tmp, dir.join(FILE_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_v1_file_loads_with_new_fields_defaulted() {
        let v1 = r#"{"version":1,"settings":{"blink":{"preset":"frequent","intervalMinutes":10,
            "reminderDurationSeconds":12,"style":"toast",
            "sessionMode":{"enabled":false,"sessionMinutes":30,"reminderCount":3}},
            "break":{"intervalMinutes":45,"snoozeAllowed":false,"snoozeMinutes":5}},
            "state":{"screenLocked":false,"meetingMode":{"active":false,"expiresAt":null},
            "lastBlinkReminderAt":null,"lastBreakReminderAt":null}}"#;
        let file: SettingsFile = serde_json::from_str(v1).unwrap();
        assert_eq!(file.settings.blink.preset, BlinkPreset::Frequent);
        assert_eq!(file.settings.break_.interval_minutes, 45);
        assert!(file.settings.blink.enabled);
        assert_eq!(file.settings.meeting.detection, MeetingDetection::Prompt);
        // Added later: the nudge is on and sounds are off for existing users too.
        assert!(file.settings.blink.nudge);
        assert!(!file.settings.blink.sound && !file.settings.break_.sound);
    }

    #[test]
    fn session_mode_spaces_reminders_evenly() {
        let mut b = BlinkSettings::default();
        b.session_mode = SessionMode { enabled: true, session_minutes: 30, reminder_count: 3 };
        assert_eq!(b.effective_interval_secs(), 10 * 60);
    }

    #[test]
    fn sanitize_applies_preset_and_clamps() {
        let mut s = Settings::default();
        s.blink.preset = BlinkPreset::LightTouch;
        s.blink.interval_minutes = 3;
        s.break_.interval_minutes = 0;
        s.meeting.apps = vec!["Zoom.exe".into(), " ".into()];
        s.sanitize();
        assert_eq!(s.blink.interval_minutes, 30);
        assert_eq!(s.break_.interval_minutes, 5);
        assert_eq!(s.meeting.apps, vec!["zoom".to_string()]);
    }
}
