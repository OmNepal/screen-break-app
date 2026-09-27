mod settings;

use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
};

const SETTINGS_WINDOW: &str = "settings";

/// Opens the settings window, or focuses it if it is already open.
fn open_settings(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SETTINGS_WINDOW) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let result = WebviewWindowBuilder::new(app, SETTINGS_WINDOW, WebviewUrl::App("index.html".into()))
        .title("Settings")
        .inner_size(520.0, 640.0)
        .build();
    if let Err(e) = result {
        eprintln!("failed to open settings window: {e}");
    }
}

pub fn run() {
    let app = tauri::Builder::default()
        .setup(|app| {
            // Create settings.json with defaults on first run.
            let dir = app.path().app_data_dir()?;
            settings::load_or_init(&dir)?;

            let settings_item = MenuItem::with_id(app, "settings", "Settings...", true, None::<&str>)?;
            // Placeholder: toggling does nothing yet.
            let meeting_item = CheckMenuItem::with_id(app, "meeting", "Meeting mode", true, false, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[&settings_item, &meeting_item, &PredefinedMenuItem::separator(app)?, &quit_item],
            )?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("bundle icon missing").clone())
                .tooltip("screen-break-app")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "settings" => open_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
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
