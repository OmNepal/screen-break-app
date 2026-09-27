# screen-break-app (working title)

A small menu bar / system tray app for macOS and Windows that reminds you to **blink** and to **take screen breaks**, and stays quiet during meetings.

- **Blink reminders:** a small corner popup every 20 minutes (configurable) that fades on its own.
- **Break reminders:** after ~50 minutes of screen-on time, a full-screen break screen you have to acknowledge.
- **Meeting mode:** mutes all reminders for a set time, or until you turn it off.

Built with [Tauri 2](https://tauri.app) (Rust) and React + TypeScript.

New to the project? Read **[PROJECT_JOURNAL.md](PROJECT_JOURNAL.md)**. It explains the tools, the structure, and every decision in plain language.

## Requirements

- [Node.js](https://nodejs.org) 20+
- [Rust](https://rustup.rs) (stable)
- **Windows:** Visual Studio C++ Build Tools and the Windows 10/11 SDK. WebView2 ships with Windows 11.
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)

## Run

```sh
npm install
npm run tauri dev
```

On Windows, use PowerShell rather than Git Bash (Git Bash's `link` command shadows the MSVC linker).

## CI

The **Build** workflow (Actions tab → Build → Run workflow, or push a `v*` tag) tests and builds installers on Windows and macOS. Download them from the run's Artifacts. Builds are unsigned, so expect a SmartScreen / Gatekeeper warning on first launch.

## Test and build

```sh
cd src-tauri && cargo test     # timer logic tests
npm run tauri build            # release build + installer
```

Settings are stored at:

- Windows: `%APPDATA%\com.screenbreak.desktop\settings.json`
- macOS: `~/Library/Application Support/com.screenbreak.desktop/settings.json`
