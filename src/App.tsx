import { getCurrentWindow } from "@tauri-apps/api/window";
import BlinkToast from "./views/BlinkToast";
import BreakOverlay from "./views/BreakOverlay";
import MeetingPrompt from "./views/MeetingPrompt";
import SettingsView from "./views/SettingsView";

// Every window loads this same page; the window's label decides what it shows.
export default function App() {
  const label = getCurrentWindow().label;
  if (label === "blink") return <BlinkToast />;
  if (label === "meeting-prompt") return <MeetingPrompt />;
  if (label.startsWith("break-")) return <BreakOverlay />;
  return <SettingsView />;
}
