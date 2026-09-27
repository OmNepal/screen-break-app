//! Meeting apps: friendly names for the process names we watch.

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
