import { useEffect, useState, type CSSProperties } from "react";
import * as api from "../lib/api";
import type { BlinkSettings } from "../lib/settings";

/** The small corner popup. The Rust side closes the window when time is up. */
export default function BlinkToast() {
  const [blink, setBlink] = useState<BlinkSettings | null>(null);

  useEffect(() => {
    api.getSettings().then((s) => setBlink(s.blink));
  }, []);

  if (!blink) return null;
  const seconds = blink.reminderDurationSeconds;

  return (
    <div
      className={`toast ${blink.nudge ? "nudge" : ""}`}
      style={{ "--duration": `${seconds}s` } as CSSProperties}
      onClick={api.dismissBlink}
      title="Click to dismiss"
    >
      <div className="toast-icon" aria-hidden>
        <svg viewBox="0 0 24 24" width="26" height="26">
          <path
            className="eye"
            d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
          />
          <circle className="pupil" cx="12" cy="12" r="3" fill="currentColor" />
        </svg>
      </div>
      <div className="toast-text">
        <strong>Time to blink</strong>
        <span>Close your eyes gently, then blink slowly 5–10 times.</span>
      </div>
      <div className="toast-progress" />
    </div>
  );
}
