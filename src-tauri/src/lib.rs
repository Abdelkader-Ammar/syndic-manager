mod commands;
mod db;
mod domain;
mod error;
mod state;

use rusqlite::Connection;
use state::AppState;
use std::path::Path;
use tauri::Manager;

/// Folder name under %APPDATA% that holds the user's data.
const DATA_FOLDER: &str = "SyndicManager";
const DB_FILE: &str = "syndic.db";

/// Opens the user's database and makes sure the current calendar year exists.
fn open_database(data_dir: &Path) -> error::AppResult<Connection> {
    let conn = db::open(&data_dir.join(DB_FILE))?;
    let year = time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .year();
    db::years::ensure(&conn, year)?;
    Ok(conn)
}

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
            // Never crash on a bad database: keep the error so the UI can explain it.
            let state = match open_database(&data_dir) {
                Ok(conn) => AppState::ready(conn, data_dir),
                Err(e) => AppState::failed(e.to_string(), data_dir),
            };
            app.manage(state);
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
