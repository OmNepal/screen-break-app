# Notes for AI assistants working in this repo

- **Keep `PROJECT_JOURNAL.md` up to date.** The owner is new to desktop app development. Every meaningful decision gets a numbered entry in the Decision log (what / why / alternatives), in plain language. Each work session gets a Build log entry. Update the roadmap table. Explain any new technical term in the Glossary.
- **Commits:** authored by the repo owner's git identity only. Do NOT add `Co-Authored-By` or any AI attribution to commits or PRs. Write natural, human-style commit messages (imperative subject, short body explaining why). Commit and push significant, working changes.
- **The app name is a placeholder** (`screen-break-app`, identifier `com.screenbreak.desktop`). Don't invent a final name.
- **Windows builds:** run `cargo` / `npm run tauri dev` from PowerShell, not Git Bash (Git Bash's `/usr/bin/link` shadows MSVC `link.exe`).
- Frontend types in `src/lib/settings.ts` mirror `src-tauri/src/settings.rs`. Keep them in sync.
- Timer logic lives in `src-tauri/src/scheduler.rs` as a pure state machine with unit tests. Keep OS/UI code out of it.
