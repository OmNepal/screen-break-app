import { useEffect, useState } from "react";
import * as api from "../lib/api";

/** "Zoom is running. Pause reminders until it closes?" in the corner. */
export default function MeetingPrompt() {
  const [prompt, setPrompt] = useState<api.MeetingPromptInfo | null>(null);

  useEffect(() => {
    api.getMeetingPrompt().then(setPrompt);
  }, []);

  if (!prompt) return null;

  return (
    <div className="toast prompt">
      <div className="toast-icon" aria-hidden>
        <svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" strokeWidth="1.8">
          <rect x="3" y="6" width="12" height="12" rx="2" />
          <path d="M15 10l6-3v10l-6-3" strokeLinejoin="round" />
        </svg>
      </div>
      <div className="toast-text">
        <strong>{prompt.appName} is running</strong>
        <span>Pause reminders until it closes?</span>
        <div className="prompt-actions">
          <button className="button primary small" onClick={() => api.answerMeetingPrompt(true)}>
            Pause reminders
          </button>
          <button className="button small ghost" onClick={() => api.answerMeetingPrompt(false)}>
            Not now
          </button>
        </div>
      </div>
    </div>
  );
}
