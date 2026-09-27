import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./styles.css";

// In the installed app, hide the browser's right-click menu (Back, Reload,
// Print…), which makes no sense in these windows. Text fields keep theirs.
if (import.meta.env.PROD) {
  document.addEventListener("contextmenu", (e) => {
    const target = e.target as HTMLElement;
    if (!target.closest("input, textarea")) e.preventDefault();
  });
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
