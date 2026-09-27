mod autostart;
mod commands;
mod core;
mod meeting;
mod platform;
mod scheduler;
mod settings;
mod sound;
mod timer;
mod tray;
mod ui;

use crate::core::Core;
use std::sync::Mutex;
use tauri::{Manager, RunEvent, WindowEvent};

pub fn run() {
    let app = tauri::Builder::default()
        // Must be the first plugin. Launching the app again while it's
        // already running just opens the settings window of the running copy.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| ui::open_settings(app)))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::settings_file_path,
            commands::preview_blink,
            commands::test_sound,
            commands::dismiss_blink,
            commands::take_break_now,
            commands::get_break_info,
            commands::finish_break,
            commands::snooze_break,
            commands::get_meeting_prompt,
            commands::answer_meeting_prompt,
        ])
        .on_window_event(|window, event| {
            // Closing one break screen (e.g. Alt+F4) counts as acknowledging the
            // break and closes all of them. This is also the escape hatch if the
            // page ever fails to load and its buttons never appear.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label().starts_with(ui::BREAK_WINDOW_PREFIX) {
                    api.prevent_close();
                    let app = window.app_handle();
                    app.state::<core::SharedCore>().lock().unwrap().finish_break();
                    ui::close_break(app);
                }
            }
        })
        .setup(|app| {
            // A menu bar app on macOS: no Dock icon, no app menu.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // Create settings.json with defaults on first run.
            let dir = app.path().app_data_dir()?;
            let file = settings::load_or_init(&dir)?;
            autostart::apply(app.handle(), file.settings.general.start_at_login);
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
