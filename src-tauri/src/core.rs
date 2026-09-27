//! The app's shared, mutable state. One instance lives behind a Mutex in
//! Tauri's managed state; the tray, commands and timer thread all use it.

use crate::settings::{self, SettingsFile};
use std::{path::PathBuf, sync::Mutex};

pub type SharedCore = Mutex<Core>;

pub struct Core {
    pub dir: PathBuf,
    pub file: SettingsFile,
}

impl Core {
    pub fn new(dir: PathBuf, file: SettingsFile) -> Self {
        Self { dir, file }
    }

    pub fn save(&self) {
        if let Err(e) = settings::save(&self.dir, &self.file) {
            eprintln!("failed to save settings: {e}");
        }
    }
}
