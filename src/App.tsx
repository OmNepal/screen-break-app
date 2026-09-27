import { getCurrentWindow } from "@tauri-apps/api/window";
import SettingsView from "./views/SettingsView";

// Every window loads this same page; the window's label decides what it shows.
export default function App() {
  const label = getCurrentWindow().label;
  switch (label) {
    default:
      return <SettingsView />;
  }
}
