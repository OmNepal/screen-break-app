import { useEffect, useRef, useState, type ReactNode } from "react";
import * as api from "../lib/api";
import {
  PRESETS,
  effectiveBlinkMinutes,
  formatMinutes,
  type MeetingDetection,
  type Settings,
} from "../lib/settings";

type SaveStatus = "idle" | "saving" | "saved" | "error";

export default function SettingsView() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [status, setStatus] = useState<SaveStatus>("idle");
  const [filePath, setFilePath] = useState("");
  const saveTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    api.getSettings().then(setSettings);
    api.settingsFilePath().then(setFilePath);
  }, []);

  if (!settings) return null;

  // Every change is saved automatically, a moment after the last edit.
  const update = (change: (draft: Settings) => void) => {
    const next = structuredClone(settings);
    change(next);
    setSettings(next);
    setStatus("saving");
    window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(async () => {
      try {
        setSettings(await api.saveSettings(next));
        setStatus("saved");
      } catch (e) {
        console.error(e);
        setStatus("error");
      }
    }, 300);
  };

  const { blink, break: brk, meeting, general } = settings;
  const session = blink.sessionMode;

  return (
    <main className="settings">
      <header className="settings-header">
        <h1>Settings</h1>
        <span className={`save-status ${status}`}>
          {status === "saving" && "Saving…"}
          {status === "saved" && "Saved"}
          {status === "error" && "Couldn't save"}
        </span>
      </header>

      <Section
        title="Blink reminders"
        description="A small popup in the corner that reminds you to blink slowly. It fades on its own."
        enabled={blink.enabled}
        onToggle={(v) => update((s) => { s.blink.enabled = v; })}
      >
        <fieldset className="presets" disabled={session.enabled}>
          <legend>How often</legend>
          {PRESETS.map((p) => (
            <label key={p.id} className={`preset ${blink.preset === p.id ? "selected" : ""}`}>
              <input
                type="radio"
                name="preset"
                checked={blink.preset === p.id}
                onChange={() =>
                  update((s) => {
                    s.blink.preset = p.id;
                    s.blink.intervalMinutes = p.minutes;
                  })
                }
              />
              <strong>{p.label}</strong>
              <span>every {p.minutes} min</span>
            </label>
          ))}
          <label className={`preset ${blink.preset === "custom" ? "selected" : ""}`}>
            <input
              type="radio"
              name="preset"
              checked={blink.preset === "custom"}
              onChange={() => update((s) => { s.blink.preset = "custom"; })}
            />
            <strong>Custom</strong>
            <span>
              every{" "}
              <NumberField
                value={blink.intervalMinutes}
                min={1}
                max={240}
                disabled={blink.preset !== "custom"}
                onCommit={(v) => update((s) => { s.blink.intervalMinutes = v; })}
              />{" "}
              min
            </span>
          </label>
        </fieldset>

        <Row label="Spread reminders across a session" hint="Pick a session length and how many reminders you want in it.">
          <Switch checked={session.enabled} onChange={(v) => update((s) => { s.blink.sessionMode.enabled = v; })} />
        </Row>
        {session.enabled && (
          <div className="session">
            <NumberField
              value={session.sessionMinutes}
              min={1}
              max={480}
              onCommit={(v) => update((s) => { s.blink.sessionMode.sessionMinutes = v; })}
            />{" "}
            min session with{" "}
            <NumberField
              value={session.reminderCount}
              min={1}
              max={session.sessionMinutes}
              onCommit={(v) => update((s) => { s.blink.sessionMode.reminderCount = v; })}
            />{" "}
            reminders = one every <strong>{formatMinutes(effectiveBlinkMinutes(blink))}</strong>
          </div>
        )}

        <Row label="Show each reminder for">
          <NumberField
            value={blink.reminderDurationSeconds}
            min={3}
            max={60}
            onCommit={(v) => update((s) => { s.blink.reminderDurationSeconds = v; })}
          />{" "}
          seconds
        </Row>
        <Row label="Gentle shake when it appears" hint="Computers can't vibrate, so the popup gives a quick shake instead.">
          <Switch checked={blink.nudge} onChange={(v) => update((s) => { s.blink.nudge = v; })} />
        </Row>
        <Row label="Play a sound" hint="A soft single chime.">
          <SoundControls
            checked={blink.sound}
            onChange={(v) => update((s) => { s.blink.sound = v; })}
            onTest={() => api.testSound("blink")}
          />
        </Row>
        <div className="preview-row">
          <button className="button" onClick={api.previewBlink}>
            Preview
          </button>
        </div>
      </Section>

      <Section
        title="Break reminders"
        description="Dims the whole screen after a stretch of screen time. You have to click to dismiss it."
        enabled={brk.enabled}
        onToggle={(v) => update((s) => { s.break.enabled = v; })}
      >
        <Row label="Remind me after" hint="Counts time the screen is on and unlocked, even if you're only watching.">
          <NumberField
            value={brk.intervalMinutes}
            min={5}
            max={480}
            onCommit={(v) => update((s) => { s.break.intervalMinutes = v; })}
          />{" "}
          minutes
        </Row>
        <Row label="Allow one snooze" hint="Lets you push a break back once, e.g. to finish a sentence.">
          <Switch checked={brk.snoozeAllowed} onChange={(v) => update((s) => { s.break.snoozeAllowed = v; })} />
        </Row>
        {brk.snoozeAllowed && (
          <Row label="Snooze length">
            <NumberField
              value={brk.snoozeMinutes}
              min={1}
              max={60}
              onCommit={(v) => update((s) => { s.break.snoozeMinutes = v; })}
            />{" "}
            minutes
          </Row>
        )}
        <Row label="Play a sound" hint="Two rising notes when the break screen appears.">
          <SoundControls
            checked={brk.sound}
            onChange={(v) => update((s) => { s.break.sound = v; })}
            onTest={() => api.testSound("break")}
          />
        </Row>
        <div className="preview-row">
          <button className="button" onClick={api.takeBreakNow}>
            Take a break now
          </button>
        </div>
      </Section>

      <Section
        title="Meeting mode"
        description="Turn it on from the tray menu to mute all reminders during calls and screen shares."
      >
        <Row
          label="When a meeting app opens"
          hint="Works for desktop apps. Meetings in a browser tab (like Google Meet) can't be detected, so use the tray menu for those."
        >
          <select
            value={meeting.detection}
            onChange={(e) => update((s) => { s.meeting.detection = e.target.value as MeetingDetection; })}
          >
            <option value="off">Do nothing</option>
            <option value="prompt">Ask me</option>
            <option value="auto">Turn on meeting mode</option>
          </select>
        </Row>
        {meeting.detection !== "off" && (
          <label className="apps">
            <span>Meeting apps to watch (one program name per line)</span>
            <AppsField
              apps={meeting.apps}
              onCommit={(apps) => update((s) => { s.meeting.apps = apps; })}
            />
          </label>
        )}
      </Section>

      <Section title="General">
        <Row label="Start when I log in" hint="Only takes effect in the installed app, not in dev mode.">
          <Switch
            checked={general.startAtLogin}
            onChange={(v) => update((s) => { s.general.startAtLogin = v; })}
          />
        </Row>
        <Row
          label="Count time away as a break after"
          hint="If the screen is locked or the computer sleeps this long, both timers start over."
        >
          <NumberField
            value={general.resetAfterAwayMinutes}
            min={1}
            max={120}
            onCommit={(v) => update((s) => { s.general.resetAfterAwayMinutes = v; })}
          />{" "}
          minutes
        </Row>
      </Section>

      <footer className="file-path">
        Settings file: <code>{filePath}</code>
      </footer>
    </main>
  );
}

function Section(props: {
  title: string;
  description?: string;
  enabled?: boolean;
  onToggle?: (v: boolean) => void;
  children: ReactNode;
}) {
  const { title, description, enabled, onToggle, children } = props;
  return (
    <section className={`card ${enabled === false ? "off" : ""}`}>
      <div className="card-head">
        <div>
          <h2>{title}</h2>
          {description && <p className="muted">{description}</p>}
        </div>
        {onToggle && <Switch checked={!!enabled} onChange={onToggle} label={`Turn ${title.toLowerCase()} on or off`} />}
      </div>
      <div className="card-body">{children}</div>
    </section>
  );
}

function Row(props: { label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="row">
      <div>
        <div>{props.label}</div>
        {props.hint && <div className="muted small">{props.hint}</div>}
      </div>
      <div className="row-control">{props.children}</div>
    </div>
  );
}

function Switch(props: { checked: boolean; onChange: (v: boolean) => void; label?: string }) {
  return (
    <input
      type="checkbox"
      role="switch"
      className="switch"
      aria-label={props.label}
      checked={props.checked}
      onChange={(e) => props.onChange(e.target.checked)}
    />
  );
}

/** An on/off switch with a "Test sound" button next to it. */
function SoundControls(props: { checked: boolean; onChange: (v: boolean) => void; onTest: () => void }) {
  return (
    <div className="sound-controls">
      <button className="button small" onClick={props.onTest}>
        Test sound
      </button>
      <Switch checked={props.checked} onChange={props.onChange} />
    </div>
  );
}

/** A whole-number input that only saves when you leave the field or press Enter. */
function NumberField(props: {
  value: number;
  min: number;
  max: number;
  disabled?: boolean;
  onCommit: (v: number) => void;
}) {
  const { value, min, max, disabled, onCommit } = props;
  const [text, setText] = useState(String(value));
  useEffect(() => setText(String(value)), [value]);

  const commit = () => {
    const n = Math.round(Number(text));
    if (text.trim() === "" || Number.isNaN(n)) return setText(String(value));
    const clamped = Math.min(max, Math.max(min, n));
    setText(String(clamped));
    if (clamped !== value) onCommit(clamped);
  };

  return (
    <input
      className="number"
      inputMode="numeric"
      value={text}
      disabled={disabled}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && commit()}
    />
  );
}

function AppsField(props: { apps: string[]; onCommit: (apps: string[]) => void }) {
  const joined = props.apps.join("\n");
  const [text, setText] = useState(joined);
  useEffect(() => setText(joined), [joined]);
  return (
    <textarea
      rows={5}
      value={text}
      spellCheck={false}
      onChange={(e) => setText(e.target.value)}
      onBlur={() => props.onCommit(text.split("\n").map((a) => a.trim()).filter(Boolean))}
    />
  );
}
