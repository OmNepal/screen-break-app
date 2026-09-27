// Typed wrappers around the Rust commands in src-tauri/src/commands.rs.
import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "./settings";

export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (settings: Settings) => invoke<Settings>("save_settings", { settings });
export const settingsFilePath = () => invoke<string>("settings_file_path");

export const previewBlink = () => invoke<void>("preview_blink");
export const testSound = (chime: "blink" | "break") => invoke<void>("test_sound", { chime });
export const dismissBlink = () => invoke<void>("dismiss_blink");

export interface BreakInfo {
  canSnooze: boolean;
  snoozeMinutes: number;
  screenMinutes: number;
}

export const takeBreakNow = () => invoke<void>("take_break_now");
export const getBreakInfo = () => invoke<BreakInfo>("get_break_info");
export const finishBreak = () => invoke<void>("finish_break");
export const snoozeBreak = () => invoke<void>("snooze_break");

export interface MeetingPromptInfo {
  appName: string;
}

export const getMeetingPrompt = () => invoke<MeetingPromptInfo | null>("get_meeting_prompt");
export const answerMeetingPrompt = (accept: boolean) => invoke<void>("answer_meeting_prompt", { accept });
