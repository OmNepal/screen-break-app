mod commands;
mod core;
mod platform;
mod scheduler;
mod settings;
mod timer;
mod tray;
mod ui;

use crate::core::Core;
use std::sync::Mutex;
use tauri::{Manager, RunEvent};

pub fn run() {
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::settings_file_path,
            commands::preview_blink,
            commands::dismiss_blink,
        ])
        .setup(|app| {
            // Create settings.json with defaults on first run.
            let dir = app.path().app_data_dir()?;
            let file = settings::load_or_init(&dir)?;
            app.manage(Mutex::new(Core::new(dir, file)));

            tray::create(app)?;
            timer::start(app.handle().clone());

            // Handy during development: `npx.cmd tauri dev -- -- --open-settings`
            if std::env::args().any(|a| a == "--open-settings") {
                ui::open_settings(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app, event| {
        // Tray-only app: closing the settings window must not quit the app.
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}
