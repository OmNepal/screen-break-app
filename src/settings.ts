// Mirrors src-tauri/src/settings.rs. Keep the two in sync.

export type BlinkPreset = "recommended" | "frequent" | "lightTouch" | "custom";
export type BlinkStyle = "toast" | "edgeGlow";

export interface BlinkSettings {
  preset: BlinkPreset;
  intervalMinutes: number;
  reminderDurationSeconds: number;
  style: BlinkStyle;
  sessionMode: {
    enabled: boolean;
    sessionMinutes: number;
    reminderCount: number;
  };
}

export interface BreakSettings {
  intervalMinutes: number;
  snoozeAllowed: boolean;
  snoozeMinutes: number;
}

export interface Settings {
  blink: BlinkSettings;
  break: BreakSettings;
}

export interface AppState {
  screenLocked: boolean;
  meetingMode: { active: boolean; expiresAt: number | null }; // unix ms; null = until turned off
  lastBlinkReminderAt: number | null; // unix ms
  lastBreakReminderAt: number | null; // unix ms
}

export interface SettingsFile {
  version: number;
  settings: Settings;
  state: AppState;
}
