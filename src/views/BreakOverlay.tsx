import { useEffect, useState } from "react";
import * as api from "../lib/api";

const TIPS = [
  "Stand up, stretch, and walk around for a few minutes.",
  "Look at something at least 20 feet (6 m) away and let your eyes relax.",
  "Refill your water and take a short walk.",
  "Roll your shoulders, stretch your neck, and rest your eyes.",
  "Step away from the desk. Look out a window if you can.",
];

/** Buttons stay disabled briefly so a keypress mid-typing can't dismiss the break. */
const BUTTON_DELAY_MS = 3000;

/** The full-screen break reminder. One of these covers each monitor. */
export default function BreakOverlay() {
  const [info, setInfo] = useState<api.BreakInfo | null>(null);
  const [tip] = useState(() => TIPS[Math.floor(Math.random() * TIPS.length)]);
  const [armed, setArmed] = useState(false);
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    api.getBreakInfo().then(setInfo);
    const arm = window.setTimeout(() => setArmed(true), BUTTON_DELAY_MS);
    const started = Date.now();
    const clock = window.setInterval(() => setElapsed(Math.floor((Date.now() - started) / 1000)), 1000);
    return () => {
      window.clearTimeout(arm);
      window.clearInterval(clock);
    };
  }, []);

  if (!info) return <div className="break-screen" />;

  return (
    <div className="break-screen">
      <div className="break-card">
        <div className="break-icon" aria-hidden>
          <svg viewBox="0 0 24 24" width="34" height="34" fill="none" stroke="currentColor" strokeWidth="1.8">
            <circle cx="13" cy="4" r="2" />
            <path d="M7 21l3-6 2.5 2V22M10 15l1-5-3 1.5L7 14M11 10l3 2.5 3 .5" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
        </div>
        <h1>Time for a break</h1>
        {info.screenMinutes > 0 && (
          <p className="break-lead">
            You've had {info.screenMinutes} {info.screenMinutes === 1 ? "minute" : "minutes"} of screen time.
          </p>
        )}
        <p className="break-tip">{tip}</p>

        <div className="break-actions">
          <button className="button primary big" disabled={!armed} onClick={api.finishBreak}>
            I took a break
          </button>
          {info.canSnooze && (
            <button className="button big ghost" disabled={!armed} onClick={api.snoozeBreak}>
              Snooze {info.snoozeMinutes} min
            </button>
          )}
        </div>
        <p className="break-clock">On break for {formatClock(elapsed)}</p>
      </div>
    </div>
  );
}

function formatClock(secs: number): string {
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${m}:${String(s).padStart(2, "0")}`;
}
