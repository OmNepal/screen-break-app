// Mirrors src-tauri/src/settings.rs. Keep the two in sync.
// Plain TypeScript with no Tauri imports, so it can be reused by a future
// React Native (iOS) app.

export type BlinkPreset = "recommended" | "frequent" | "lightTouch" | "custom";
export type MeetingDetection = "off" | "prompt" | "auto";

export interface BlinkSettings {
  enabled: boolean;
  preset: BlinkPreset;
  intervalMinutes: number;
  reminderDurationSeconds: number;
  sessionMode: {
    enabled: boolean;
    sessionMinutes: number;
    reminderCount: number;
  };
  /** Quick shake when the toast appears: the silent stand-in for vibration. */
  nudge: boolean;
  sound: boolean;
}

export interface BreakSettings {
  enabled: boolean;
  intervalMinutes: number;
  snoozeAllowed: boolean;
  snoozeMinutes: number;
  sound: boolean;
}

export interface MeetingSettings {
  detection: MeetingDetection;
  apps: string[];
}

export interface GeneralSettings {
  startAtLogin: boolean;
  resetAfterAwayMinutes: number;
}

export interface Settings {
  blink: BlinkSettings;
  break: BreakSettings;
  meeting: MeetingSettings;
  general: GeneralSettings;
}

export const PRESETS: { id: Exclude<BlinkPreset, "custom">; label: string; minutes: number }[] = [
  { id: "recommended", label: "Recommended", minutes: 20 },
  { id: "frequent", label: "Frequent", minutes: 10 },
  { id: "lightTouch", label: "Light touch", minutes: 30 },
];

/** Minutes between blink reminders once session mode is taken into account. */
export function effectiveBlinkMinutes(blink: BlinkSettings): number {
  const { enabled, sessionMinutes, reminderCount } = blink.sessionMode;
  return enabled ? sessionMinutes / reminderCount : blink.intervalMinutes;
}

/** Formats minutes like "10 min" or "7.5 min". */
export function formatMinutes(minutes: number): string {
  return `${Number.isInteger(minutes) ? minutes : minutes.toFixed(1)} min`;
}
