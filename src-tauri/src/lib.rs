mod commands;
mod db;
mod error;
mod state;

use state::AppState;
use std::sync::Mutex;
use tauri::Manager;

/// Folder name under %APPDATA% that holds the user's data.
const DATA_FOLDER: &str = "SyndicManager";
const DB_FILE: &str = "syndic.db";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first: a second launch focuses the running window instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let data_dir = app.path().data_dir()?.join(DATA_FOLDER);
            let conn = db::open(&data_dir.join(DB_FILE))?;
            let year = time::OffsetDateTime::now_local()
                .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
                .year();
            db::years::ensure(&conn, year)?;
            app.manage(AppState {
                db: Mutex::new(conn),
                data_dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::app_info,
            commands::years::list_years,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Syndic Manager");
}
