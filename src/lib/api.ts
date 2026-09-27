// Typed wrappers around the Rust commands in src-tauri/src/commands.rs.
import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "./settings";

export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (settings: Settings) => invoke<Settings>("save_settings", { settings });
export const settingsFilePath = () => invoke<string>("settings_file_path");

export const previewBlink = () => invoke<void>("preview_blink");
export const dismissBlink = () => invoke<void>("dismiss_blink");
