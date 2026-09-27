//! Noticing when a meeting app (Zoom, Teams, Webex…) starts or quits, by
//! looking at the list of running programs every few seconds.

use crate::settings::normalize_process_name;
use std::collections::BTreeSet;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Started(String),
    Stopped(String),
}

pub struct Detector {
    sys: System,
    /// Watched apps running at the last scan. `None` before the first scan.
    running: Option<BTreeSet<String>>,
}

impl Detector {
    pub fn new() -> Self {
        Self { sys: System::new(), running: None }
    }

    /// Looks at running programs and reports watched apps that started or
    /// stopped since the last scan. The first scan only records what's
    /// already running, so apps open at login don't trigger a prompt.
    pub fn scan(&mut self, watched: &[String]) -> Vec<Change> {
        self.sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
        let now: BTreeSet<String> = self
            .sys
            .processes()
            .values()
            .map(|p| normalize_process_name(&p.name().to_string_lossy()))
            .filter(|name| watched.contains(name))
            .collect();
        let changes = self.running.as_ref().map(|prev| diff(prev, &now)).unwrap_or_default();
        self.running = Some(now);
        changes
    }

    pub fn is_running(&self, app: &str) -> bool {
        self.running.as_ref().is_some_and(|r| r.contains(app))
    }
}

fn diff(prev: &BTreeSet<String>, now: &BTreeSet<String>) -> Vec<Change> {
    let started = now.difference(prev).cloned().map(Change::Started);
    let stopped = prev.difference(now).cloned().map(Change::Stopped);
    started.chain(stopped).collect()
}

/// "zoom" -> "Zoom", "ms-teams" -> "Microsoft Teams". Unknown names are shown as-is.
pub fn display_name(process: &str) -> String {
    let p = process.to_lowercase();
    let name = if p.contains("zoom") {
        "Zoom"
    } else if p.contains("teams") {
        "Microsoft Teams"
    } else if p.contains("webex") || p.contains("ciscocollab") {
        "Webex"
    } else {
        return process.to_string();
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn reports_apps_that_start_and_stop() {
        let changes = diff(&set(&["zoom"]), &set(&["ms-teams"]));
        assert_eq!(changes, vec![Change::Started("ms-teams".into()), Change::Stopped("zoom".into())]);
        assert!(diff(&set(&["zoom"]), &set(&["zoom"])).is_empty());
    }

    #[test]
    fn friendly_names() {
        assert_eq!(display_name("zoom.us"), "Zoom");
        assert_eq!(display_name("ms-teams"), "Microsoft Teams");
        assert_eq!(display_name("ciscocollabhost"), "Webex");
        assert_eq!(display_name("slack"), "slack");
    }

    #[test]
    fn scanning_finds_a_real_running_process() {
        // This test binary is itself a running process, so watching for its
        // name must find it. Exercises the real process list on each OS.
        let exe = std::env::current_exe().unwrap();
        let me = normalize_process_name(&exe.file_name().unwrap().to_string_lossy());
        let mut d = Detector::new();
        assert!(d.scan(&[me.clone()]).is_empty(), "first scan only records a baseline");
        assert!(d.is_running(&me));
    }
}
