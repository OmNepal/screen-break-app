# Project Journal: screen-break-app

This file is the story of how this app got built: what we used, why we used it, and every decision made along the way, written in plain language. It's meant to be read top to bottom by someone who has never built a desktop app before.

> **Placeholder name:** "screen-break-app" is a temporary name. When you pick the real name, see [Decision 5](#d5--placeholder-name-and-app-identifier) for exactly what needs to change.

---

## Contents

1. [What we're building](#1-what-were-building)
2. [How a tray app works (the mental model)](#2-how-a-tray-app-works-the-mental-model)
3. [The tools we use and why](#3-the-tools-we-use-and-why)
4. [How the project folder is organized](#4-how-the-project-folder-is-organized)
5. [Glossary: technical terms in plain English](#5-glossary-technical-terms-in-plain-english)
6. [The plan (roadmap)](#6-the-plan-roadmap)
7. [Decision log](#7-decision-log)
8. [Build log: what happened, step by step](#8-build-log-what-happened-step-by-step)
9. [How to run, test, and build it yourself](#9-how-to-run-test-and-build-it-yourself)

---

## 1. What we're building

A small app that lives in the corner of your screen (the **menu bar** on a Mac, the **system tray** on Windows, next to the clock) and does three things:

1. **Blink reminders.** Every 20 minutes (by default), a small, quiet popup appears in the corner saying "blink slowly a few times." It fades away on its own after about 12 seconds. It never blocks what you're doing.
2. **Break reminders.** After about 50 minutes of screen time, the whole screen goes dark with a box in the middle telling you to get up and move. You have to click a button to make it go away, so it can't be ignored.
3. **Meeting mode.** When you're on a call or sharing your screen, you don't want your screen to suddenly go dark. Meeting mode switches off all reminders for a while (for example, 1 hour) or until you turn it back on.

The full requirements are in the original spec file (`eye-break-reminder-app-spec.md`).

---

## 2. How a tray app works (the mental model)

Most apps you know have a main window. This one doesn't. It's closer to a little helper that runs in the background all day.

```
 ┌──────────────────────────────── your computer ────────────────────────────────┐
 │                                                                               │
 │   Tray icon (next to the clock)       Windows that appear only when needed    │
 │   ┌──────────────┐                    ┌──────────────┐  ┌─────────────────┐   │
 │   │  👁  menu:    │ ── "Settings…" ──▶ │   Settings   │  │  Blink toast    │   │
 │   │  - Settings… │                    │   window     │  │  (corner popup) │   │
 │   │  - Meeting ▸ │                    └──────────────┘  └─────────────────┘   │
 │   │  - Quit      │                                      ┌─────────────────┐   │
 │   └──────────────┘                                      │ Break overlay   │   │
 │                                                         │ (full screen)   │   │
 │          ▲                                              └─────────────────┘   │
 │          │                                                      ▲             │
 │   ┌──────┴──────────────────────────────────────────────────────┴──────────┐  │
 │   │  The "backend" (Rust): always running, invisible.                     │  │
 │   │  - a clock that ticks every second and counts your screen time        │  │
 │   │  - checks "is the screen locked?" / "did the computer sleep?"         │  │
 │   │  - decides when to show a reminder, and opens the right window        │  │
 │   │  - reads & writes the settings file on disk                           │  │
 │   └───────────────────────────────────────────────────────────────────────┘  │
 └───────────────────────────────────────────────────────────────────────────────┘
```

The app has two halves that talk to each other:

- **The backend** (written in Rust) is the brain. It runs the whole time, has no visible face, and makes all the decisions: when to remind you, whether you're in a meeting, whether the screen is locked.
- **The frontend** (written in React/TypeScript) is the face. It draws the settings window, the little blink popup, and the break screen. Each of those is a small web page shown inside a native window.

When the settings window needs your saved settings, the frontend asks the backend with a **command** (like a phone call: "give me the settings" / "here are new settings, save them"). See [Glossary: command](#glossary-command).

---

## 3. The tools we use and why

| Tool | What it is, in plain terms | Why we use it |
|---|---|---|
| **Tauri** (version 2) | A toolkit for building desktop apps. You write the look in web tech (HTML/CSS/JavaScript) and the brain in Rust, and Tauri packages it into a real app for Windows and macOS. | Small and light. A Tauri app is typically a few MB and uses little memory, which matters for something running 24/7. It has built-in support for tray icons on both Windows and macOS. The spec chose it. |
| **Rust** | A programming language. It's fast like C++ but catches many mistakes before the program runs. | Tauri's backend is written in Rust. Our timer, lock detection, and file saving live here. |
| **Cargo** | Rust's package manager and build tool. | Downloads Rust libraries ("crates") and compiles the backend. You rarely call it directly; Tauri calls it for you. |
| **React** | A popular JavaScript library for building user interfaces out of reusable pieces called *components*. | The spec said React or Svelte. React has the biggest community, the most tutorials, and shares knowledge with **React Native**, which the spec mentions for a future iPhone app. |
| **TypeScript** | JavaScript plus *types*: labels that say "this is a number" or "this is text". | Catches mistakes (like typing `intervalMinutes` as `intervalMinute`) while you write code instead of when the app crashes. |
| **Vite** | A development server and bundler for the frontend. | During development it shows your changes instantly without restarting. For the final app it squeezes all the frontend files into a small bundle. Tauri recommends it. |
| **Node.js / npm** | Node runs JavaScript outside the browser. npm is its package manager. | Needed to install React, Vite, and the Tauri command-line tool, and to run scripts like `npm run tauri dev`. |
| **WebView2** (Windows) / **WKWebView** (macOS) | The browser engine built into the operating system. | Tauri uses it to draw our web-based windows. Because it's already on the computer, we don't ship a whole browser (that's why Tauri apps are small and Electron apps are big). |
| **MSVC Build Tools + Windows SDK** | Microsoft's compiler toolchain and the files that describe Windows' built-in functions. | Rust on Windows needs these to produce a `.exe`. |
| **Git** | Version control: a system that remembers every saved version ("commit") of the project. | Lets us undo mistakes, see what changed and when, and back everything up. |
| **GitHub** | A website that hosts Git projects online. | Backup, history you can browse, and later, automatic builds for Mac and Windows. |

### Why Tauri instead of Electron?

Electron (used by Slack, Discord, VS Code) is the best-known alternative. Electron bundles an entire copy of the Chrome browser into every app, so even "hello world" is ~100 MB and uses a lot of memory. Tauri reuses the browser engine already in the operating system, so apps are around 5–10 MB. For an app that runs all day, every day, lighter is better.

---

## 4. How the project folder is organized

```
screen-break-app/
├── PROJECT_JOURNAL.md        ← this file
├── README.md                 ← short "how to run" guide
├── CLAUDE.md                 ← instructions for the AI assistant working on this repo
├── .github/workflows/build.yml ← the Windows + Mac build robot (D45)
├── package.json              ← list of frontend libraries + handy scripts (npm run …)
├── index.html                ← the single web page every window loads
├── vite.config.ts            ← settings for Vite (the frontend dev server)
├── tsconfig.json             ← settings for TypeScript
├── src/                      ← FRONTEND (React + TypeScript): what you see
│   ├── main.tsx              ← starting point: puts the React app on the page
│   ├── App.tsx               ← picks which screen to show, based on the window's label
│   ├── styles.css            ← all the styling
│   ├── lib/
│   │   ├── settings.ts       ← the settings "shape" + preset helpers (no Tauri code)
│   │   └── api.ts            ← small functions that call the Rust commands
│   └── views/                ← one file per screen
│       ├── SettingsView.tsx  ← the settings window
│       ├── BlinkToast.tsx    ← the small corner blink reminder
│       ├── BreakOverlay.tsx  ← the full-screen break reminder
│       └── MeetingPrompt.tsx ← "Zoom is running. Pause reminders?"
└── src-tauri/                ← BACKEND (Rust): the brain
    ├── Cargo.toml            ← list of Rust libraries (like package.json, for Rust)
    ├── tauri.conf.json       ← Tauri's settings: app name, identifier, version, icons…
    ├── capabilities/         ← security rules: what each window is allowed to do
    ├── icons/                ← app icons + the macOS menu bar icon
    └── src/
        ├── main.rs           ← starting point of the program (just calls lib.rs)
        ├── lib.rs            ← wires everything together at startup
        ├── settings.rs       ← the settings file: its shape, defaults, loading, saving
        ├── scheduler.rs      ← THE BRAIN: when is a reminder due? (pure logic + tests)
        ├── core.rs           ← the app's shared data: settings + scheduler + meeting mode
        ├── timer.rs          ← the background thread: ticks every second, scans apps
        ├── platform.rs       ← asks Windows/macOS "is the screen locked?"
        ├── meeting.rs        ← spots meeting apps starting and quitting
        ├── tray.rs           ← the tray icon and its menu
        ├── ui.rs             ← opens and closes windows (settings, toast, break, prompt)
        ├── commands.rs       ← functions the web pages are allowed to call
        └── autostart.rs      ← "start when I log in"
```

**How a blink reminder travels through these files:** `timer.rs` ticks → asks `platform.rs` if the screen is locked → tells `core.rs`, which asks `scheduler.rs` "anything due?" → "Blink!" → `ui.rs` opens the `blink` window → that window loads `index.html` → `App.tsx` sees the label `blink` → shows `BlinkToast.tsx` → which calls `get_settings` (in `commands.rs`) to learn how long to stay → `ui.rs` closes it when time's up.

---

## 5. Glossary: technical terms in plain English

- **Backend / frontend.** *Frontend* is the part you see and click. *Backend* is the behind-the-scenes logic. Here, the frontend is React (web tech) and the backend is Rust.
- **Tray / menu bar / tray icon.** The row of small icons next to the clock (Windows, bottom-right) or at the top-right of the screen (macOS). Clicking our icon opens a dropdown **menu**.
- **Window.** A rectangle on screen that the app owns. Our app creates windows only when needed: the settings window, the blink toast, the break overlay.
- **Webview.** A browser engine embedded inside a window, with no address bar or tabs. Each of our windows is a webview showing our React page.
- **Toast.** A small notification that slides in, stays briefly, and disappears on its own (like toast popping out of a toaster).
- **Overlay.** A window drawn on top of everything else. Our break overlay covers the whole screen.
<a id="glossary-command"></a>
- **Command (Tauri command).** A Rust function the frontend is allowed to call, like a phone line between the two halves. Example: the settings page calls `get_settings`, and Rust answers with the saved settings.
- **Event.** A one-way message ("hey, something happened"), as opposed to a command, which is a question with an answer.
- **JSON.** A simple text format for data, like `{ "intervalMinutes": 20 }`. Our settings file is JSON, so you can open it in Notepad and read it.
- **App-data directory.** The folder where each operating system expects apps to keep their files. On Windows it's `C:\Users\<you>\AppData\Roaming\com.screenbreak.desktop\`. On macOS it's `~/Library/Application Support/com.screenbreak.desktop/`.
- **Schema.** The *shape* of data: which fields exist, what type each is, what the defaults are. Like the column headers of a spreadsheet.
- **Serialize / deserialize.** Turning in-memory data into text (to save to a file) and back again. Rust's `serde` library does this for us.
- **Crate.** A Rust library (Rust's word for "package").
- **Package / dependency.** Code written by someone else that we download and use, like React or serde.
- **Compile / build.** Translating human-written code into a program the computer can run. Rust must be compiled; the first time is slow (a few minutes), later builds are fast.
- **Dev mode vs. release build.** *Dev mode* (`npm run tauri dev`) runs the app with instant reload and debugging info: fast to start, slower to run. A *release build* (`npm run tauri build`) is the optimized final app plus an installer.
- **Installer / bundle.** The file you'd give to someone else to install the app: `.msi` or `.exe` on Windows, `.dmg` or `.app` on macOS.
- **Thread.** A separate line of work running at the same time as the rest of the program. Our timer runs on its own thread so it can tick every second without freezing the menu.
- **Mutex (lock).** A "one at a time" gate around shared data, so the timer thread and a button click don't both change the settings at the same moment and corrupt them.
- **Unit test.** A tiny automatic check of one piece of logic, e.g. "after 20 minutes of screen time, a blink reminder is due." Run them with `cargo test`.
- **Linker.** The last step of compiling. It glues all the compiled pieces into one `.exe`. On Windows this is Microsoft's `link.exe`.
- **SDK (Software Development Kit).** A bundle of files needed to build software for a platform. The Windows SDK tells the compiler what Windows' built-in functions look like.
- **Git: repository / commit / push.** A *repository* ("repo") is a project folder tracked by Git. A *commit* is a saved snapshot with a message describing what changed. *Pushing* uploads your commits to GitHub.
- **CI (Continuous Integration).** Robots (here, GitHub Actions) that automatically build the app on fresh Windows and Mac machines to prove it compiles on both.
- **Polling.** Checking something repeatedly on a timer ("is the screen locked? …is it now? …now?") instead of waiting to be told.
- **Process.** A running program. "Zoom is running" means there's a Zoom process. Meeting auto-detection looks at the list of processes.
- **Clamp.** Force a number into an allowed range: anything below the minimum becomes the minimum, anything above the maximum becomes the maximum.
- **Atomic write.** Saving a file in a way that can't be interrupted halfway: write a temporary copy, then swap it in with one instant rename.
- **Debounce.** Wait until someone stops doing something (like typing) for a moment before reacting, instead of reacting to every tiny change.
- **Pure function / pure logic.** Code whose answer depends only on what you hand it: no clock, no files, no screen. Same input, same output, which makes it easy to test.
- **Off-by-one error.** A classic bug where something happens one step too early or too late (like counting fence posts vs. gaps).
- **Cross-compiling.** Building a program on one kind of computer (Windows) for a different kind (Mac).
- **Unix timestamp.** A moment in time written as "seconds since 1 January 1970". Computers use it because it's just one number with no time zones. `savedAt: 1790468467` is one.
- **Synchronous vs. asynchronous (async).** Synchronous: "do this and wait until it's finished." Asynchronous: "start this, and carry on with other things meanwhile."
- **Borderless / undecorated window.** A window without the usual title bar and frame (no ✕ button). The toast and the break screen are borderless.
- **Always on top.** A window setting that keeps it above all normal windows.
- **Primary monitor.** The main screen, the one with the taskbar/clock on Windows or the menu bar on macOS by default.
- **Plugin.** An optional add-on package for Tauri that provides one feature (like "start at login").
- **Registry (Windows).** Windows' big built-in settings database. The list of programs that start at login lives there.
- **Template image (macOS).** A black-and-transparent icon that macOS recolors to fit a light or dark menu bar.
- **Line endings (CRLF / LF).** The invisible characters that end each line of text. Windows traditionally uses two (CR+LF), Mac and Linux one (LF).
- **Release build.** The optimized, final version of the app (as opposed to the development version with extra debugging help).
- **Artifact (GitHub Actions).** A file produced by an automated build (like an installer) that GitHub keeps for you to download.
- **Code signing.** Attaching a verified digital signature to an app so the OS knows who made it. Without it, Windows and macOS show a warning the first time.
- **Bundle identifier.** An app's unique internal ID in reverse-domain style (`com.company.product`). The OS uses it to keep the app's settings folder separate from other apps'.
- **Sine wave.** The purest, smoothest kind of tone, like a tuning fork. Our chimes are sine waves that fade away over about a second.
- **Haptics.** Feedback you feel (vibration, taps). Phones have it, and some trackpads have a tiny version. Ordinary computers don't.
- **GitHub Release.** A download page attached to a specific version of a project on GitHub, with the installers as clickable files.
- **Draft release.** A release only you can see, until you press Publish.
- **Git tag.** A permanent label on one commit, like a bookmark named `v0.2.0`. Pushing one starts the Release workflow.
- **Universal binary (Mac).** One app that contains versions for both Apple Silicon and Intel processors.
- **Notarization (Mac).** Apple scanning a signed app and approving it, so macOS opens it without warnings.
- **Label (window label).** The internal name the app gives each window, like `settings` or `blink`. Not shown to you.
- **Capabilities / permissions (Tauri).** Security rules listing what each window's web page is allowed to ask the backend to do. It limits the damage if a page ever misbehaves.

---

## 6. The plan (roadmap)

We build in small steps. Each step ends with something that works and gets committed to GitHub.

| Phase | What | Status |
|---|---|---|
| 0 | **Shell:** project setup, tray icon with menu, empty settings window, settings file | ✅ Done |
| 1 | **Git + GitHub + this journal** | ✅ Done |
| 2 | **Settings for real:** the settings window reads and saves every option from the spec | ✅ Done |
| 3 | **Timer engine:** counts screen-on time, pauses when locked or asleep (the brain, with automatic tests) | ✅ Done |
| 4 | **Blink reminders:** the small corner toast that fades out | ✅ Done |
| 5 | **Break reminders:** the full-screen overlay with a dismiss button and one snooze | ✅ Done |
| 6 | **Meeting mode (manual):** tray submenu with durations, suppresses all reminders | ✅ Done |
| 7 | **Polish:** tray status line, only one copy running, start at login, hide Dock icon on Mac | ✅ Done |
| 8 | **Stretch (v1.5):** notice when Zoom/Teams/Webex starts and offer meeting mode | ✅ Done |
| 9 | **Cross-platform check + packaging:** GitHub builds on Windows and macOS, installers | ✅ Done |

**Not planned for v1** (per the spec): iPhone app, camera/microphone-based meeting detection, calendar integration, usage history.

---

## 7. Decision log

Every meaningful choice, with **what** we decided, **why**, and what else we could have done. Newest decisions are added at the bottom.

### D1 · Tauri for the app framework
- **Decision:** Build with Tauri 2 (Rust backend + web frontend).
- **Why:** The spec chose it. It's small (important for a 24/7 app), has native tray support on both Windows and macOS, and the web-based settings UI can later share logic with an iPhone app.
- **Alternatives:** Electron (much heavier, see [section 3](#why-tauri-instead-of-electron)). Fully native apps (Swift for Mac + C# for Windows) would mean writing everything twice.

### D2 · React (not Svelte) for the frontend
- **Decision:** React with TypeScript.
- **Why:** The spec allowed either. React has more learning material, and the spec's future iPhone app would use React Native, which uses the same ideas and can share plain TypeScript logic.
- **Alternatives:** Svelte is lovely and slightly smaller, but the shared-knowledge benefit with React Native tipped it.

### D3 · TypeScript instead of plain JavaScript
- **Decision:** All frontend code is TypeScript.
- **Why:** The settings have many fields. Types catch typos and wrong values while writing code, and keep the frontend's idea of the settings in step with the backend's.

### D4 · Vite as the frontend tool
- **Decision:** Use Vite, running on port 1420.
- **Why:** It's what Tauri's official templates use: fast reloads, simple config. Port 1420 is Tauri's convention, and `strictPort` makes it fail loudly instead of silently picking another port that Tauri wouldn't find.

### D5 · Placeholder name and app identifier
- **Decision:** Project name `screen-break-app`, app identifier `com.screenbreak.app`. *(Later changed to `com.screenbreak.desktop`, see D44.)*
- **Why:** You haven't picked a name yet, so we used an obvious placeholder instead of inventing one.
- **Important for later:** The **identifier** decides the settings folder location (`AppData\Roaming\com.screenbreak.app`). Once real users install the app, changing it makes the app "forget" their settings. **Change it before the first public release.** To rename, update:
  - `package.json` → `"name"`
  - `src-tauri/Cargo.toml` → `name`
  - `src-tauri/tauri.conf.json` → `productName` and `identifier`
  - The tray tooltip and window titles in `src-tauri/src/`
  - The GitHub repo name (GitHub → Settings → Rename)

### D6 · Project lives at `D:\screen-break-app`
- **Decision:** New folder at the root of the D: drive, next to your other projects (you chose this).

### D7 · Project files written by hand instead of the Tauri wizard
- **What happened:** Tauri's setup wizard (`create-tauri-app`) needs an interactive terminal, which the AI assistant doesn't have, so it crashed with "not a terminal."
- **Decision:** Create a standard Vite + React project, then add the Tauri files by hand, matching what the wizard would produce.
- **Why it's fine:** The result is the same as the official template, and every file is small and understood.

### D8 · No window at startup: it's a tray-only app
- **Decision:** The app opens no windows when it starts. It only puts an icon in the tray. Closing the settings window does **not** quit the app; only "Quit" in the tray menu does.
- **Why:** That's how tray apps behave. Normally, a Tauri app quits when its last window closes, so we explicitly block that (see `RunEvent::ExitRequested` in `lib.rs`).

### D9 · Clicking "Settings…" twice doesn't open two windows
- **Decision:** If the settings window is already open (or minimized), bring it to the front instead of opening another.
- **Why:** Two settings windows editing the same file could overwrite each other.

### D10 · One settings file in the app-data folder, with a version number
- **Decision:** `settings.json` in the OS app-data directory, with three parts:
  - `version`: which "shape" of the file this is, so future versions can upgrade old files.
  - `settings`: your choices (intervals, presets, snooze…).
  - `state`: what the app is tracking right now (screen locked? meeting mode until when? time since last reminders?).
- **Why:** The spec asked for a JSON file in the app-data directory, and for the "State to Track" fields. JSON is human-readable, so you can open it in Notepad to see what the app thinks.
- **Safety net:** If the file is ever corrupted or unreadable, the app renames it to `settings.json.bak` (so nothing is lost) and starts fresh with defaults.

### D11 · Placeholder answers for the spec's open questions
The spec left three things undecided. We picked reasonable defaults so the app works, and they're easy to change:

| Open question | Placeholder we picked | Reasoning |
|---|---|---|
| Break interval: 45 or 60 min? | **50 min** | Middle ground; common in eye-health and focus advice (e.g. 50/10 work cycles). Adjustable in settings. |
| Snooze on the break screen? | **One snooze of 5 minutes** | Zero snooze is frustrating when you're mid-sentence. Unlimited snooze makes the reminder pointless. One snooze is the compromise. |
| Blink visual: corner toast or edge glow? | **Corner toast** | Works identically on Windows and Mac. An edge glow needs see-through windows, which on macOS requires a "private API" setting that Apple doesn't allow in the Mac App Store. |

### D12 · Installing Rust and the Windows SDK with winget
- **What happened:** Rust wasn't installed, and later the build failed because the **Windows SDK** was missing (its folders existed but were empty).
- **Decision:** Install both with `winget`, Windows' built-in package installer: `Rustlang.Rustup` and `Microsoft.WindowsSDK.10.0.26100`.
- **Why:** winget installs official Microsoft/Rust packages silently and repeatably, with no clicking through installers.

### D13 · Run Rust builds from PowerShell, not Git Bash
- **What happened:** In Git Bash, the build failed with `link: extra operand`. Git Bash ships its own unrelated Unix tool called `link` that was found before Microsoft's `link.exe` (the linker).
- **Decision:** Run `npm run tauri dev` / `cargo` from **PowerShell** (or the VS Code terminal set to PowerShell).

### D14 · A private GitHub repository
- **Decision:** The GitHub repo `OmNepal/screen-break-app` is **private**.
- **Why:** Safer default: nothing is public until you decide. You can make it public anytime (GitHub → Settings → Change visibility).

### D15 · Every commit is authored by you
- **Decision:** All commits use your Git identity (`Om Nepal`), with no AI co-author line, and commit messages are written the way a person would write them.
- **Why:** You asked for it. It's your project.

### D16 · A temporary eye icon
- **Decision:** A simple generated eye picture for the app and tray icon, created with Tauri's `tauri icon` command (which makes all the sizes Windows and macOS need from one picture).
- **Why:** Tauri refuses to build without icons. Swap it for a real design later: replace the picture and re-run `npx tauri icon your-icon.png`.

<!-- New decisions go below this line -->

### D17 · Settings file, version 2: what changed and why
While building the real settings window we refined the file's shape (the "schema"):
- **Added on/off switches** for blink and break reminders, so you can use one without the other.
- **Added a `meeting` section** (what to do when a meeting app opens, and which apps count) and a **`general` section** (start at login, how long "away" counts as a break).
- **Removed `blink.style`** (toast vs. edge glow). We chose the toast (D11), and a setting that does nothing would only confuse.
- **Changed the tracked state** from "time of the last reminder" to **"seconds of screen time since the last reminder"** (`blinkElapsedSeconds`, `breakElapsedSeconds`). The spec says breaks count *screen-on* time, not clock time. If you lock your PC for 3 minutes, the clock moved 3 minutes but your screen time didn't, and a counter handles that correctly where a timestamp can't.
- **Why a version number helps:** the file says `"version": 2`. A future version of the app can see an old file and know how to upgrade it.

### D18 · The settings file is forgiving and crash-safe
- **Missing fields get defaults.** If the file is from an older version or you delete a line by hand, the app fills the gap with the default instead of refusing to start. (Tested automatically: an old version-1 file loads fine.)
- **Values are "clamped"** into safe ranges. A 0-minute interval would mean a reminder every second, so anything outside the allowed range is pulled to the nearest allowed value (e.g. breaks: 5–480 minutes).
- **Saving is "atomic".** The app writes to `settings.json.tmp` first and then swaps it into place in one step. If the computer crashes mid-save, you get either the old file or the new one, never a half-written mess.

### D19 · Settings save automatically (no Save button)
- **Decision:** Every change saves on its own, about 0.3 seconds after you stop changing things. A small "Saved" label confirms it.
- **Why:** This is how macOS and modern Windows settings work, and there's no way to forget to press Save.
- **Detail:** Number boxes save when you click away or press Enter, not on every keystroke. Otherwise, typing "15" would briefly save "1", which gets clamped to the minimum and fights your typing.

### D20 · One web page for every window
- **Decision:** The settings window, blink popup, break screen, and meeting prompt all load the same `index.html`. Each window has a **label** (its name, like `settings` or `blink`), and `App.tsx` shows the right screen for that label.
- **Why:** One build setup, shared styles, and shared code. The alternative (a separate HTML page per window) means more configuration for no real benefit at this size.

### D21 · How presets and "session mode" work
- **Presets** are shortcuts: clicking *Recommended* sets the interval to 20 minutes, *Frequent* to 10, *Light touch* to 30. *Custom* lets you type any number.
- **Session mode** ("30-minute session, 3 reminders → one every 10 minutes") is treated as another way of choosing the interval. The reminders repeat in the same rhythm after the session, rather than stopping. The spec's example only describes the spacing, and a reminder app that silently stops after 30 minutes would be surprising.

### D22 · A developer shortcut: `--open-settings`
- Starting the app with `--open-settings` opens the settings window immediately, which saves clicking the tray icon over and over during development: `npx.cmd tauri dev -- -- --open-settings`.
- **Gotcha we hit:** in PowerShell, `npm run …` silently drops the `--` separators, so use `npx.cmd` directly for this.

### D23 · The timer logic is "pure" and tested separately
- **Decision:** All the "when is a reminder due?" logic lives in `scheduler.rs` and knows nothing about windows, the operating system, or the real clock. Something else tells it the time and whether the screen is locked, and it answers "show a blink now", "show a break now", or "nothing".
- **Why:** Timers are hard to test by hand (who wants to wait 50 minutes to check a break fires?). Because the time is handed in, the tests can simulate hours of use, locks, sleeps, and meetings in a fraction of a second. There are 13 such tests.
- **Analogy:** It's like a referee with a stopwatch who only follows the rules. Someone else tells them when the whistle blows.

### D24 · How "screen-on time" is measured
The spec says the break timer counts **screen-on, unlocked time**, not keyboard/mouse activity, so it still counts while you watch a video. Here's how:
- A background **thread** wakes up **once a second** and asks the OS "is the screen locked?"
- **Unlocked** → add 1 second to both counters (blink and break).
- **Locked** → don't count. The time you started being away is noted.
- **Asleep** → while the computer sleeps, our program is frozen too, so it can't ask anything. Instead, it notices on wake-up: "my last tick was 2 hours ago, not 1 second ago!" Any gap longer than **30 seconds** is treated as sleep and not counted.
- **Short vs. long absence:** the spec says the timer "pauses when the screen locks or sleeps; resumes/resets on unlock." We decided:
  - Away **less than 5 minutes** (e.g. grabbed a coffee) → **resume** where you left off.
  - Away **5 minutes or more** → that *was* a break, so both timers **reset** to zero.
  - The 5 minutes is adjustable in Settings → General.

### D25 · How lock detection works on each OS
- **Windows:** we ask Windows' "Terminal Services" system (`WTSQuerySessionInformation`) about our login session. It reports a locked/unlocked flag. It only reads, never changes anything, and works on Windows 8 and later.
- **macOS:** we ask for the login session's info dictionary (`CGSessionCopyCurrentDictionary`), which contains `CGSSessionScreenIsLocked = true` while the lock screen is up.
- **Limitation:** if the display turns off by itself (power settings) without locking, it still counts as screen time. Most computers lock when the display sleeps, and on those this is covered.

### D26 · Rules for how reminders interact
- **Break beats blink:** if both are due at the same moment, only the break shows (a break covers blinking too), and the blink timer restarts.
- **While the break screen is up, the clock stands still.** Nothing else fires.
- **During meeting mode:** blink reminders that come due are silently **skipped**. A break that comes due **waits**, and when meeting mode ends it appears **2 minutes later** (the "grace period"), so the break screen doesn't slam down the instant you hang up.
- **Snooze:** one per break (D11). Snoozing sets the break to fire again in 5 minutes. The second time, the snooze button is gone. After you actually take the break, the next break allows a snooze again.
- **"Take a break now"** (coming in the tray menu) shows the break screen without a snooze option, because you asked for it.

### D27 · Timer progress survives restarts
- **Decision:** The counters are written to `settings.json` (the `state` section) every 30 seconds, and immediately whenever something important happens.
- **On startup:** if the app was closed for **less** than the "away" threshold (5 min), it continues where it left off. If longer (e.g. you shut down overnight), it starts fresh, since you obviously weren't staring at the screen.
- **Why not save every second?** Writing a file every second is wasteful for something that runs all day. Losing up to 30 seconds of progress in a crash doesn't matter.

### D28 · A status line at the top of the tray menu
- **Decision:** The first (greyed-out, not clickable) item in the tray menu says things like **"Next break in 34 min"**, "Paused while the screen is locked", or "On a break". Hovering the icon shows the same text.
- **Why:** It's reassuring to see the app is working, and very handy for testing.
- The tray code moved into its own file, `tray.rs`, and window-opening code into `ui.rs`, to keep `lib.rs` short.

### D29 · macOS code is checked on a real Mac later, not on this PC
- **What happened:** We tried to check the macOS code from Windows ("cross-compiling"). It failed because some Mac libraries contain small bits of Objective-C that need Apple's own compiler.
- **Decision:** In Phase 9, GitHub's free Mac build machines will compile and test the project on macOS.

### D30 · What the blink reminder looks like and where it appears
- **A small dark card** (340×92) with a blinking-eye icon, "Time to blink", a one-line tip, and a thin progress bar that shrinks until the card fades away.
- **Where:** bottom-right corner on Windows (next to the clock, where Windows shows its own notifications), top-right on macOS (under the menu bar, where macOS shows *its* notifications). It uses the **work area** (the screen minus the taskbar/menu bar), so it never hides behind the taskbar.
- **Which screen:** the main ("primary") monitor. Following your mouse between monitors could come later.
- **Always dark:** like the volume or brightness popups on your OS. That gives it good contrast on any background and avoids a white flash while it loads.
- **Doesn't steal focus:** it's created "unfocused", so if you're typing, your keystrokes keep going to your document. (Verified: the focused window stayed the same when the toast appeared.)
- **Click to dismiss** early, if you like.
- **Respects "reduce motion":** if you've turned on your OS's reduce-animations setting, the fade and eye animation are switched off.
- **Why not use the OS's built-in notifications?** System notifications can be silenced by Focus Assist / Do Not Disturb, get grouped away into the notification center, and look different on each OS. Our own small window behaves the same everywhere.

### D31 · Commands that open windows must be `async`
- **What happened:** The first version of the Preview button opened a toast window that stayed **completely blank**.
- **Why:** On Windows, if a window is created inside a *synchronous* (regular) command, the new window's web page can get stuck waiting on the thread that is busy running the command. This is a known Tauri/WebView2 limitation, and Tauri's documentation mentions it.
- **Fix:** Commands that open windows are declared `async`, so they run on a background worker and the main thread stays free to set up the webview.
- **Glossary tie-in:** *synchronous* = "wait for this to finish before doing anything else"; *asynchronous (async)* = "start this, and let other work continue meanwhile."

### D32 · The settings file tolerates an invisible "BOM" marker
- **What happened:** While testing, a PowerShell command saved `settings.json` with a hidden **BOM** (byte order mark: three invisible bytes some Windows tools put at the start of text files). The JSON reader rejects files that start with it.
- **Decision:** The app now ignores a BOM when reading, so hand-editing the file in older Notepad versions can't "corrupt" it.

### D33 · What the break screen looks like and how it behaves
- **Every monitor is covered**, one window per monitor, each sized to that monitor's exact pixels. (Your setup has two monitors, and both got covered in testing.)
- **A dark full-screen background** with a centered card: "Time for a break", how many minutes of screen time led to it, one random suggestion (stretch, look far away, refill water…), and the buttons.
- **Why dark and solid rather than a see-through dim?** See-through windows on macOS need a "private API" setting that Apple doesn't allow in the Mac App Store (same reason as D11). A solid dark screen also does the job better: you can't keep reading through it. A see-through dim could be added later on Windows only.
- **Buttons are disabled for the first 3 seconds.** If you're typing when the break appears, a stray Space or Enter could otherwise instantly press "I took a break" before you even saw it.
- **"I took a break"** closes all break windows and restarts both timers. **"Snooze 5 min"** appears only when allowed (D11/D26).
- **A small "On break for 0:42" clock** shows how long you've been away.
- **"Take a break now"** is in the tray menu and in Settings (useful to try it out, or to start a break early).
- **On macOS** the menu bar stays visible above the break screen. Covering it needs special window levels, and leaving it visible means the tray menu is always reachable.

### D34 · Alt+F4 on the break screen counts as "I took a break"
- **What happened:** During testing, the break screen appeared but its page failed to load. That was a mistake in the test setup, not the app. The page and its buttons never showed, and the first version *blocked* Alt+F4, so the only way out was killing the app from the terminal.
- **Why it mattered:** In real life a page could fail to load too (e.g. a webview crash), and trapping someone behind full-screen windows is unacceptable.
- **Decision:** Closing a break window by any means (Alt+F4) now counts as acknowledging the break and closes all of them. It's still a deliberate action, so the spec's "must acknowledge" holds, and there's always a way out.

### D35 · Undecorated windows on Windows and invisible borders
- **What happened:** The first break screen left an ~8-pixel strip of the desktop visible on the left edge.
- **Why:** On Windows, a borderless window that has a drop shadow keeps an invisible resize border, which shifts the visible part over.
- **Fix:** Break windows have the shadow turned off. The toast keeps its shadow, because that's what gives it rounded corners on Windows 11.

### D36 · Meeting mode lives in a tray submenu
- **Decision:** Tray menu → **Meeting mode ▸** with **For 30 minutes**, **For 1 hour**, **For 2 hours**, **Until I turn it off**, and **Turn off** (greyed out unless meeting mode is on).
- **Why a submenu:** The spec asks for "quick durations (e.g. 1 hour) or until turned off". A submenu keeps the main menu short while offering all of them in one click.
- **Feedback:** While it's on, the submenu reads "Meeting mode (on)", and the status line says "Meeting mode on: 42 min left" (or "until you turn it off"). The hover tooltip says the same.
- **Timed meeting mode turns itself off** when the time is up. The timer checks every second.
- **Turning it on also closes a blink toast** that happens to be on screen, since you're presumably about to share your screen.
- **It's remembered across restarts** (it's part of `state` in `settings.json`). If the app restarts mid-meeting, meeting mode is still on, and a timed one still ends at the right time.
- What happens to reminders during and after meeting mode is described in D26.

### D37 · Commit messages are written to a file first
- **What happened:** PowerShell 5 garbles quotation marks inside commit messages passed on the command line. One commit message ended up with `" Next break in 34 min\.` instead of `"Next break in 34 min".`
- **Decision:** Commit messages are now written to a temporary file and committed with `git commit -F <file>`, which keeps them exactly as written.
- **The garbled message is still in the history.** Fixing it would mean rewriting already-pushed history (a "force push"), which the assistant's safety settings blocked. That's reasonable: rewriting shared history is risky, and this is purely cosmetic. If you want it fixed, it's a two-minute job you can approve later.

### D38 · Only one copy of the app can run
- **Decision:** Uses Tauri's official **single-instance** plugin. If you start the app while it's already running (e.g. double-click it again), the new copy quits immediately and the running copy opens its Settings window.
- **Why:** Two copies would mean two tray icons and double reminders.
- **Verified:** launched twice. Still one process, and the Settings window appeared.

### D39 · "Start when I log in"
- **Decision:** Uses Tauri's official **autostart** plugin. On Windows it adds an entry to the list of programs that start at login (in the registry). On macOS it adds a "LaunchAgent" (a small file telling macOS to start the app).
- **Default: off.** Apps that silently add themselves to startup feel pushy. You turn it on in Settings → General.
- **Only in the installed app:** in dev mode the app skips this, because it would register the temporary development build, which disappears or changes all the time.

### D40 · Behaving like a proper macOS menu bar app
- **No Dock icon:** the app tells macOS it's an "accessory" app, so it lives only in the menu bar, like Dropbox or the battery indicator.
- **Menu bar icon as a "template" image:** a black eye shape on a transparent background. macOS automatically recolors template images white on dark menu bars and black on light ones. Windows keeps the colored eye icon, which is the norm there.

### D41 · Small consistency fixes
- **Line endings:** Windows and macOS mark the end of a line in text files differently (CRLF vs. LF). A `.gitattributes` file tells Git to store everything with LF, so the project looks identical on both systems. (This also silences the "LF will be replaced by CRLF" warnings.)
- **No browser right-click menu** (Back / Reload / Print) in the installed app, since it makes no sense in a settings window or break screen. Text boxes keep their copy/paste menu.

### D42 · How meeting apps are detected (the v1.5 stretch goal)
- **How:** every **5 seconds** the app looks at the list of running programs (using the `sysinfo` library) and checks whether any of them is on the watch list: Zoom, Microsoft Teams (new and classic), and Webex, with the right program names for Windows and macOS. You can edit the list in Settings.
- **What happens when one starts** depends on Settings → Meeting mode → "When a meeting app opens":
  - **Ask me** (default): a small card in the corner says "Zoom is running. Pause reminders until it closes?" with **Pause reminders** / **Not now**. It disappears by itself after a minute (same as "Not now").
  - **Turn on meeting mode:** it just turns on, with no question.
  - **Do nothing.**
- **"Until it closes":** meeting mode started this way is tied to the app. When the app quits, meeting mode turns off by itself, and the status line says "Meeting mode on while Zoom is open".
- **Apps already running when our app starts don't trigger the question.** Many people have Teams start at login, and being asked "Teams is running…" every morning would be annoying. Only apps that *start* while we're watching count.
- **"Not now" means not until that app is closed and reopened.** No nagging.
- **Honest limitation:** this detects that the *app* is open, not that you're *in a call*. Zoom or Teams may sit open all day. That's why the default is to ask rather than switch on automatically. Meetings in a browser tab (Google Meet, Zoom web) can't be seen this way at all, and the Settings page says so. Detecting the camera/microphone being in use would be more accurate, and the spec lists it as a v2 idea.
- **The card sits just above where the blink toast appears**, so the two never overlap.

### D43 · Where each check runs
- The once-a-second timer and the every-5-seconds app scan share one background thread. The app scan is skipped entirely when detection is "Do nothing" (unless meeting mode is currently tied to an app, since then we still need to notice it quitting).
- The program list is gathered *before* taking the shared-data lock, so the settings window never waits on it.

### D44 · The app identifier changed to `com.screenbreak.desktop`, and the version to 0.1.0
- **What happened:** The first release build warned that an identifier ending in `.app` "conflicts with the application bundle extension on macOS". On a Mac, apps are folders whose names end in `.app`, and the identifier ending the same way can confuse macOS tools.
- **Decision:** Changed to `com.screenbreak.desktop` now, while nobody has the app installed. Changing it later would make every existing user lose their settings (see D5). Your settings file was moved to the new folder, and the two old, now-unused folders were removed. Those held only our own test data: the old settings file (moved) and the webview's cache.
- **Version 0.1.0:** the first version with every v1 feature working. By the common convention, 0.x means "not officially released yet".

### D45 · Building for Mac from a Windows PC: GitHub Actions
- **The problem:** macOS apps can only be built on a Mac (D29).
- **Decision:** A GitHub Actions workflow (`.github/workflows/build.yml`) rents a fresh Windows machine and a fresh Mac from GitHub. On each it installs everything, type-checks the frontend, runs all Rust tests, builds the installers, and keeps them as downloadable files ("artifacts").
- **When it runs:** only when you start it (GitHub → Actions → Build → *Run workflow*) or when you push a version tag like `v0.1.0`. It doesn't run on every push, because private repos get limited free build minutes and Mac minutes count 10× (about 200 Mac minutes per month on the free plan).
- **The Mac build is "unsigned".** Apple wants apps signed with a paid developer certificate ($99/year). An unsigned app works, but the first launch needs right-click → Open (or System Settings → Privacy & Security → Open Anyway). The same goes for Windows: an unsigned installer shows a "Windows protected your PC" SmartScreen warning (More info → Run anyway). Signing is a later step for a public release.

### D46 · What the app costs in memory and disk
Measured on the release build:
- **Installer size:** 2.1 MB (setup .exe) / 3.2 MB (.msi). An Electron app would typically be 80–150 MB.
- **Memory when idle (no windows open):** about **33 MB**. When no window is open, the webview's helper processes shut down entirely.
- **While a window is open** (settings, toast, break screen), WebView2 starts helper processes, which is normal for any web-based UI. They go away again when the window closes.

### D47 · No vibration on computers, so a "nudge" instead (on by default)
- **You asked:** vibration by default, sound as an option.
- **The catch:** laptops and desktop PCs have no vibration motor, so there's nothing to vibrate. (Mac trackpads can do a small haptic "tap", but only while your finger is already resting on the trackpad, which is useless for an alert.) Vibration will make sense in the future iPhone app.
- **Decision (you chose this):** the silent default is a **visual nudge**. When the blink card appears it gives a quick buzz-like side-to-side shake, and its icon pulses outwards twice. That's the on-screen equivalent of a phone buzzing. It's a switch in Settings ("Gentle shake when it appears"), **on** by default, and it respects the OS "reduce motion" setting.

### D48 · Sounds: off by default, one switch each for blink and break
- **Decision (you chose this):** two separate switches, **Blink reminders → Play a sound** and **Break reminders → Play a sound**, both **off** by default. Blink reminders come every 20 minutes, so many people want sound only for breaks.
- **The sounds:** blink is one soft, high "ding". Break is two rising notes, a bit more noticeable. They're **generated by code** (a sine wave that fades like a small bell) instead of shipping sound files, which means nothing to license and nothing to download. They're deliberately quiet (35% of full scale), and your system volume still applies on top.
- **"Test sound" buttons** next to each switch play the chime even while the switch is off, so you can hear it before deciding.
- **Played by the Rust side, not the web page.** Browsers (and webviews) often block sound that starts without a click, and a reminder has no click. Playing natively (with the `rodio` audio library) avoids that. If there's no audio device, it quietly does nothing.
- **Meeting mode silences sounds too**, because reminders don't appear at all during meeting mode.
- **Old settings files** get the new fields automatically: nudge on, sounds off (tested).

### D49 · How other people get the app: installers on a GitHub Release
- **You asked:** do normal, non-technical people have to use the terminal?
- **Answer: no.** The terminal is only for us, the developers. The build already produces ordinary installers: a setup `.exe` for Windows (double-click → Next → Install) and a `.dmg` for Mac (drag into Applications). What was missing was a place to download them from.
- **Decision:** a new **Release** workflow (`.github/workflows/release.yml`). When we push a version tag (like `v0.2.0`), GitHub builds the installers on real Windows and Mac machines, runs all tests, and attaches the files to a **GitHub Release**: a download page with clickable files.
  - The release starts as a **draft**. Only you can see it until you press **Publish release**. Nothing goes public by accident.
  - The Mac installer is now **universal**: one `.dmg` that runs on both Apple Silicon (M1 and later) and older Intel Macs. The earlier build only ran on Apple Silicon.
  - The manual **Build** workflow stays for quick checks. Tags now go only to Release, so the same work doesn't run twice.
- **`INSTALL.md`:** a step-by-step guide written for non-technical people, including exactly what to click on the security warnings, where to find the eye icon, and how to uninstall. The release page links to it.
- **Version 0.2.0:** a new version number, because sounds and the nudge are new features.

### D50 · Two decisions only you can make before real people use it
**1. Where people download it from.** The repository is **private**, so its Releases page is visible only to you (and anyone you add as a collaborator). The options:

| Option | Cost | Notes |
|---|---|---|
| Make this repo **public** | Free | Simplest. Anyone can download, and anyone can also read the code (including this journal). |
| A separate **public "releases-only" repo** | Free | Code stays private; only installers are public. A bit more setup. |
| Your **own website** or a file-sharing link | Free–cheap | Upload the files from the release. Good for a landing page with the final name. |
| Just **send the file** to a few friends | Free | Download it from your draft release and share it via email, Google Drive, etc. Fine for testing. |

**2. Whether to pay for code signing** (removes the scary security warnings):

| Platform | Without signing | With signing |
|---|---|---|
| Windows | Blue "Windows protected your PC" box: More info → Run anyway | Microsoft's *Azure Trusted Signing* (about $10/month) or a traditional certificate. The warning fades as more people install. |
| macOS | "Apple cannot check it": System Settings → Privacy & Security → Open Anyway | *Apple Developer Program*, $99/year. The app is signed and "notarized" (scanned by Apple) and opens normally. |

For a handful of friends, unsigned is fine with INSTALL.md's instructions. For "normal people" at larger scale, signing matters a lot, especially on Mac, where the extra steps put many people off.

**Later, once downloads are public:** **automatic updates** (Tauri's updater plugin). The app would check the Releases page and offer "A new version is available", so people don't have to download each new version by hand. It needs a public download location first, which is why it waits for decision 1.

---

## 8. Build log: what happened, step by step

### Session 1: the shell
1. Read the spec. Confirmed Node.js was installed. **Rust wasn't**, so we installed it (D12).
2. Created the project: a Vite + React + TypeScript frontend, then added Tauri by hand (D7).
3. Wrote the backend:
   - `lib.rs`: puts the icon in the tray with a menu of **Settings…**, **Meeting mode** (does nothing yet), and **Quit**. Opens the settings window on demand (D8, D9).
   - `settings.rs`: defines the settings file's shape and creates it with defaults on first launch (D10, D11).
4. Tried to compile: failed because the **Windows SDK was missing**, and Git Bash's `link` got in the way (D12, D13).

### Session 2: making it real
1. Installed the Windows SDK. The project compiled (first build takes ~2 minutes because it compiles ~350 libraries; later builds take seconds).
2. Launched the app. It ran, and `settings.json` appeared in `AppData\Roaming\com.screenbreak.app\` with all the default values.
3. Set up Git and created the private GitHub repo (D14, D15). Wrote this journal.

<!-- New build-log entries go below this line -->

### Phase 2: a real settings window
1. Expanded the settings schema (D17) and made loading forgiving and saving crash-safe (D18). Added three automatic tests for this: old files still load, session mode math is right, bad values get clamped.
2. Added three **commands** the settings page can call: `get_settings`, `save_settings`, and `settings_file_path` (in `src-tauri/src/commands.rs`). Added `core.rs`, which holds the app's shared data behind a **mutex** (see glossary) so different parts of the app can safely use it.
3. Built the settings page (`src/views/SettingsView.tsx`) with four cards: Blink reminders, Break reminders, Meeting mode, General. It follows the system's light/dark mode.
4. **Bug found while testing:** a style rule meant to hide the preset radio buttons also hid the "Custom minutes" box. Fixed by making the rule target only radio buttons.
5. **Verified:** opened the window, clicked "Frequent", and confirmed `settings.json` changed to `"preset": "frequent", "intervalMinutes": 10`.

New files:
- `src/lib/settings.ts`: the settings "shape" in TypeScript, plus preset helpers (no Tauri code, so a future iPhone app could reuse it)
- `src/lib/api.ts`: small functions that call the Rust commands
- `src/views/SettingsView.tsx`: the settings screen
- `src/styles.css`: all the styling

### Phase 3: the timer engine
1. Wrote `scheduler.rs`, the pure timer logic (D23, D26), with 13 tests covering normal reminders, locks, sleep, meetings, snoozing, and restarts. A couple of tests first failed by **one second** (off-by-one timing when a meeting ends and on unlocking). We fixed the order of steps inside the scheduler and made the tests precise about that extra second.
2. Wrote `platform.rs`, which asks Windows or macOS whether the screen is locked (D25).
3. Wrote `timer.rs`, the once-a-second background thread (D24), and upgraded `core.rs` to own the scheduler and save its progress (D27).
4. Moved the tray into `tray.rs` and added the live status line (D28).
5. **Verified:** ran the app and read `settings.json` twice, 30 seconds apart. The counters went from 29 to 59 seconds, and `screenLocked` was `false`. All 16 automatic tests pass (`cargo test`).
6. Tried checking the macOS code from Windows. That doesn't work (D29), so it's deferred to Phase 9.

New files: `src-tauri/src/scheduler.rs`, `platform.rs`, `timer.rs`, `tray.rs`, `ui.rs`.

### Phase 4: blink reminders
1. `ui.rs` got `show_blink`: creates the small unfocused toast window in the corner, then closes it after the chosen number of seconds (D30). A "generation number" makes sure an old toast's close-timer can't close a newer toast.
2. New screen `src/views/BlinkToast.tsx` plus its styles. Added a **Preview** button in Settings → Blink reminders.
3. **Bug 1:** the toast was blank. Cause and fix in D31.
4. **Bug 2:** an earlier edit had garbled the "…" in "Saving…" (a text-encoding mix-up in a PowerShell command). Fixed, and all later edits use proper editing tools.
5. **Bug 3 (found while testing):** the BOM problem (D32).
6. **Verified:**
   - Clicked Preview: the toast appeared bottom-right with the right text and progress bar, and closed itself after 12 seconds.
   - Set the interval to 1 minute: the timer showed the toast by itself.
   - The window you were typing in kept keyboard focus.
   - Settings restored afterwards.

### Phase 5: break reminders
1. `ui.rs` got `show_break` / `close_break`: one borderless, always-on-top window per monitor (D33).
2. New commands: `take_break_now`, `get_break_info`, `finish_break`, `snooze_break`. New tray item: **Take a break now**. New screen: `src/views/BreakOverlay.tsx`.
3. **Safety fix:** snoozing is only accepted when this break allows it. Otherwise the windows would close while the app still thought a break was on screen, and reminders would stop forever.
4. **Bug:** thin uncovered strip at the screen edge (D35).
5. **Test-setup mistake that revealed a real risk:** launched the app without its page server, so the break screen showed an error page and couldn't be closed (D34). Fixed, and the testing approach changed: the page server (Vite) now runs separately so the app can be restarted quickly.
6. **Something the app did right that surprised us:** one re-test didn't show a break because ~10 minutes passed between setting the counter and restarting. The app correctly treated that as "away" and reset the timers (D27).
7. **Verified:**
   - Break appeared on both monitors and took focus.
   - Buttons unlocked after 3 s.
   - **Snooze** closed it and set the timer to fire again in 5 minutes.
   - **I took a break** closed it and reset the timers to 0.
   - **Alt+F4** closed the windows on both monitors and reset the timers.

### Phase 6: meeting mode
1. `core.rs` got `start_meeting` / `end_meeting`, and the once-a-second tick now switches a timed meeting mode off when it expires.
2. `tray.rs` was reorganized: a **Meeting mode** submenu, and one `update` function that refreshes the status line, submenu title, and "Turn off" item together, only when something changed.
3. New `meeting.rs` with friendly app names ("ms-teams" → "Microsoft Teams"), used now for the status line and in Phase 8 for auto-detection.
4. Added 3 tests for the core (timed meeting mode ends by itself, open-ended stays on, durations read naturally). Total: 19 tests.
5. **Verified by clicking the real tray menu:**
   - Opened the tray icon from the Windows 11 overflow area (^).
   - Saw "Next break in 50 min" tick down to 49.
   - Chose Meeting mode → For 1 hour: the status became "Meeting mode on: 1 h left", the submenu said "(on)", and `settings.json` showed `active: true` with an expiry one hour ahead.
   - Chose Turn off: `active: false`.

### Phase 7: polish
1. Added the single-instance and autostart plugins (D38, D39). New file `autostart.rs`. Saving settings now also applies the start-at-login switch.
2. macOS: accessory mode and a template menu bar icon, `icons/tray-template.png` (D40).
3. `.gitattributes` for line endings, and no right-click browser menu in the installed app (D41).
4. **Verified:** second launch → still one process, and Settings opened in the running copy. Start-at-login gets tested with the installed app in Phase 9.

### Phase 8: meeting app detection (stretch goal)
1. `meeting.rs` got a `Detector` that lists running programs and reports which watched apps started or stopped (D42). The "what changed" comparison is a small pure function with a test, and one more test scans the **real** process list and finds its own test program.
2. `core.rs` decides what to do per the setting (ask / auto / nothing), with 2 more tests. Total: **24 tests**.
3. New prompt window (`src/views/MeetingPrompt.tsx`) and two commands, `get_meeting_prompt` / `answer_meeting_prompt`.
4. Settings explains that browser-based meetings can't be detected.
5. **Verified with a stand-in "meeting app":** temporarily added Notepad to the watch list, launched our app, then opened Notepad:
   - Within 5 seconds the corner card said "notepad is running. Pause reminders until it closes?"
   - Clicked **Pause reminders**: `meetingMode` became `active: true, app: notepad`.
   - Closed Notepad: meeting mode turned itself **off**.
   - Removed Notepad from the list afterwards.
6. **Bug found in that test:** the card's camera icon was squashed because it inherited the blink toast's "blinking eye" animation. The animation now applies only to the blink toast.

### Phase 9: release build, installers, and the Mac check
1. **First release build** (`npm run tauri build`) worked. It produced a 2.1 MB setup .exe and a 3.2 MB .msi, plus the identifier warning (D44), which we then fixed.
2. **Tested the release app on its own** (no development server running):
   - Launching it twice gives one process, and Settings opens.
   - Settings page renders, with your settings carried over from the old folder.
   - Memory: ~33 MB when idle (D46).
   - **Start when I log in:** switching it on added `screen-break-app` to Windows' startup list (registry `HKCU\…\Run`), and switching it off removed it again. Left off.
3. Added the GitHub Actions build for Windows + macOS (D45) and started it.
4. **Result: both passed.** On a real Mac and a real Windows machine:
   - The frontend type-checked, and **all 24 tests passed on both**. That includes the macOS screen-lock code, which had never been compiled before (D29), and the test that scans the real list of running programs.
   - The installers built: a `.dmg` for Mac (~3.3 MB) and the `.msi` + setup `.exe` for Windows. You can download them from the run's **Artifacts** section on GitHub (they're kept for 90 days).
   - Run: https://github.com/OmNepal/screen-break-app/actions/runs/36284778525

### Phase 10: sound and the "nudge" (your first feature request)
1. You tried the app and asked for vibration by default plus optional sound. Vibration isn't possible on computers, so we agreed on a visual nudge plus two sound switches (D47, D48).
2. New file `src-tauri/src/sound.rs` generates and plays the chimes, with a test that checks they're soft and start and end without a "click". Total: **25 tests**.
3. New settings: `blink.nudge` (on), `blink.sound` (off), `break.sound` (off). New command `test_sound`. `ui.rs` plays the chime when a blink card or break screen appears.
4. Settings page: "Gentle shake when it appears", and "Play a sound" with a **Test sound** button in both cards.
5. **Verified:** tests pass and the frontend type-checks. Your running `npm run tauri dev` picked up the changes by itself. The chimes weren't checked by ear. You were working in another app, so the assistant stopped taking control of the mouse and screen and left the listening test to you.
6. Also fixed an outdated code comment that still said the break screen "can't be closed with Alt+F4" (it can since D34).

### Phase 11: making it installable by anyone
1. You asked whether non-technical people would need the terminal. They don't (D49).
2. Added the Release workflow (draft GitHub Release with installers, universal Mac build) and the end-user `INSTALL.md`. Bumped to version 0.2.0.
3. Tagged `v0.2.0` to produce the first draft release. **Result: success on both platforms** (tests passed on both). The draft release contains:
   - `screen-break-app_0.2.0_x64-setup.exe` (2.1 MB): the one to give Windows users
   - `screen-break-app_0.2.0_x64_en-US.msi` (3.2 MB): the same, for IT departments that prefer .msi
   - `screen-break-app_0.2.0_universal.dmg` (6.6 MB): the one to give Mac users. It's bigger because it holds both the Apple Silicon and Intel versions.
   - `screen-break-app_universal.app.tar.gz`: a compressed copy of the Mac app that the future auto-updater would use. Ordinary users can ignore it.
   - To see it: GitHub → your repo → **Releases** (right-hand side) → *screen-break-app v0.2.0 (Draft)*.
4. Wrote down the two decisions that are yours: where to publish, and whether to pay for signing (D50).

---

## 9. How to run, test, and build it yourself

Open **PowerShell** (not Git Bash, see D13) in `D:\screen-break-app`:

```powershell
npm install              # first time only: downloads frontend libraries
npm run tauri dev        # starts the app in dev mode (first run compiles for ~2 min)
```

Look for the eye icon next to the clock. On Windows 11 it may be hidden behind the **^** arrow; you can drag it onto the taskbar to keep it visible.

Other useful commands:

```powershell
cd src-tauri; cargo test; cd ..   # run the automatic tests of the timer logic
npm run tauri build               # build the final app + installer (in src-tauri\target\release\bundle)
```

Where your settings live: `%APPDATA%\com.screenbreak.desktop\settings.json` (paste that into File Explorer's address bar).

### Installing it like a normal app

After `npm run tauri build`, double-click `src-tauri\target\release\bundle\nsis\screen-break-app_0.1.0_x64-setup.exe`. Windows will warn "Windows protected your PC" because the app isn't signed (D45): click **More info → Run anyway**. For the Mac version, download the `.dmg` from the GitHub Actions run (Actions tab → latest *Build* run → *Artifacts*).

### Try every feature in 5 minutes

You don't have to wait 20–50 minutes to see things work:

| To see… | Do this |
|---|---|
| The tray menu | Click the eye icon (Windows 11: it may be under **^**). The top line shows "Next break in …". |
| A blink reminder | Settings → Blink reminders → **Preview**. It should appear bottom-right with a quick shake, not steal your typing, and fade after 12 s. |
| Sounds | Settings → **Test sound** next to either "Play a sound" switch. Turn a switch on, then Preview / Take a break now to hear it with the reminder. |
| A break screen | Tray → **Take a break now** (no snooze on manual breaks). The buttons unlock after 3 s. **Alt+F4** also ends it. |
| Snoozing | Settings → Breaks → set "Remind me after" to **5** minutes, wait 5 min, and click **Snooze 5 min**. The next one has no snooze button. Set it back to 50 afterwards. |
| Lock handling | Press **Win+L**, wait a moment, unlock. The tray status is unchanged (a short lock only pauses). Lock for 5+ minutes and it resets to "Next break in 50 min". |
| Meeting mode | Tray → Meeting mode → **For 30 minutes**. The status line shows the time left, and no reminders appear. Then **Turn off**. |
| Meeting detection | Open Zoom or Teams *after* the app is running. A corner card asks whether to pause reminders. |
| Only one copy | Start the app again while it's running. Settings opens instead of a second tray icon. |

### What's next (not done yet)

- **Pick the real name.** Then follow D5's checklist, and change the identifier *before* the first public release.
- **A real icon.** The eye is a placeholder. Replace it and run `npx tauri icon your-icon.png`.
- **Test on an actual Mac.** CI proves it builds and the tests pass on macOS, but nobody has clicked through it on a Mac yet (menu bar icon, top-right toast, break screen, lock detection).
- **Code signing** for Windows and macOS before sharing publicly (removes the security warnings).
- **Ideas from the spec for later:** camera/microphone-based meeting detection (v2), iPhone companion app, calendar integration, usage history.
- **Small ideas that came up while building:** show the blink toast on the monitor where your mouse is; a semi-transparent "dim" on Windows; a pause-all switch in the tray.
