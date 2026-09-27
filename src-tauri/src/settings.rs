//! On-disk schema for `settings.json` in the OS app-data directory.
//! Schema only: nothing reads these values to drive behavior yet.
//! Mirrored by src/settings.ts. Keep the two in sync.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

pub const SCHEMA_VERSION: u32 = 1;
pub const FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BlinkPreset {
    #[default]
    Recommended, // 20 min
    Frequent,    // 10 min
    LightTouch,  // 30 min
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BlinkStyle {
    #[default]
    Toast,
    EdgeGlow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMode {
    pub enabled: bool,
    pub session_minutes: u32,
    pub reminder_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlinkSettings {
    pub preset: BlinkPreset,
    pub interval_minutes: u32,
    pub reminder_duration_seconds: u32,
    /// Open decision in the spec: corner toast vs. edge glow.
    pub style: BlinkStyle,
    pub session_mode: SessionMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakSettings {
    /// Open decision in the spec: 45 vs. 60 minutes (placeholder value).
    pub interval_minutes: u32,
    /// Open decision in the spec: allow one snooze or none (placeholder values).
    pub snooze_allowed: bool,
    pub snooze_minutes: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub blink: BlinkSettings,
    #[serde(rename = "break")]
    pub break_: BreakSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MeetingMode {
    pub active: bool,
    /// Unix ms. `None` while active means "until turned off".
    pub expires_at: Option<i64>,
}

/// Runtime state from the spec's "State to Track". Elapsed time is stored as
/// the timestamp of the last reminder (unix ms) so it survives restarts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub screen_locked: bool,
    pub meeting_mode: MeetingMode,
    pub last_blink_reminder_at: Option<i64>,
    pub last_break_reminder_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsFile {
    pub version: u32,
    pub settings: Settings,
    pub state: AppState,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            blink: BlinkSettings {
                preset: BlinkPreset::Recommended,
                interval_minutes: 20,
                reminder_duration_seconds: 12,
                style: BlinkStyle::Toast,
                session_mode: SessionMode {
                    enabled: false,
                    session_minutes: 30,
                    reminder_count: 3,
                },
            },
            break_: BreakSettings {
                interval_minutes: 50,
                snooze_allowed: true,
                snooze_minutes: 5,
            },
        }
    }
}

impl Default for SettingsFile {
    fn default() -> Self {
        Self {
            version: SCHEMA_VERSION,
            settings: Settings::default(),
            state: AppState::default(),
        }
    }
}

/// Loads `dir/settings.json`, writing defaults if it is missing. An
/// unreadable or invalid file is kept as `settings.json.bak` and replaced.
pub fn load_or_init(dir: &Path) -> io::Result<SettingsFile> {
    fs::create_dir_all(dir)?;
    let path = dir.join(FILE_NAME);

    if let Ok(text) = fs::read_to_string(&path) {
        match serde_json::from_str::<SettingsFile>(&text) {
            Ok(file) => return Ok(file),
            Err(_) => fs::rename(&path, dir.join(format!("{FILE_NAME}.bak")))?,
        }
    }

    let file = SettingsFile::default();
    save(dir, &file)?;
    Ok(file)
}

pub fn save(dir: &Path, file: &SettingsFile) -> io::Result<()> {
    let json = serde_json::to_string_pretty(file).map_err(io::Error::other)?;
    fs::write(dir.join(FILE_NAME), json)
}
