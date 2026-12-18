mod commands;
mod db;
mod domain;
mod error;
mod import;
mod pdf;
mod state;

use rusqlite::Connection;
use state::AppState;
use std::path::Path;
use tauri::Manager;

/// Folder name under %APPDATA% that holds the user's data.
/// Kept from the first release (when the app was called Syndic Manager) so existing data is found.
const DATA_FOLDER: &str = "SyndicManager";
pub(crate) const DB_FILE: &str = "syndic.db";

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
        .plugin(tauri_plugin_dialog::init())
        // Updates come from the latest GitHub release, checked against the public key in tauri.conf.json.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            // SYNDIC_DATA_DIR lets developers run against a throwaway folder instead of real data.
            let data_dir = match std::env::var_os("SYNDIC_DATA_DIR") {
                Some(dir) => std::path::PathBuf::from(dir),
                None => app.path().data_dir()?.join(DATA_FOLDER),
            };
            // Never crash on a bad database: keep the error so the UI can explain it.
            let state = match open_database(&data_dir) {
                Ok(conn) => AppState::ready(conn, data_dir),
                Err(e) => AppState::failed(e.to_string(), data_dir),
            };
            // Community logo as window icon from the first frame.
            if let Ok(conn) = state.conn()
                && let Ok(Some((mime, bytes))) = db::assets::get_logo(&conn)
            {
                commands::assets::apply_window_icon(app.handle(), Some((&mime, &bytes)));
            }
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::app_info,
            commands::years::list_years,
            commands::residence::list_categories,
            commands::residence::create_category,
            commands::residence::update_category,
            commands::residence::set_category_grouping,
            commands::residence::delete_category,
            commands::residence::set_category_fee,
            commands::residence::list_owners,
            commands::residence::create_owner,
            commands::residence::ensure_owner,
            commands::residence::update_owner,
            commands::residence::delete_owner,
            commands::residence::list_units,
            commands::residence::create_unit,
            commands::residence::update_unit,
            commands::residence::delete_unit,
            commands::residence::preview_paste,
            commands::residence::import_paste,
            commands::residence::list_fiscal_years,
            commands::residence::open_next_year,
            commands::residence::delete_fiscal_year,
            commands::residence::set_opening_balance,
            commands::residence::complete_setup,
            commands::assets::get_logo,
            commands::assets::set_logo,
            commands::assets::clear_logo,
            commands::import::inspect_legacy,
            commands::import::apply_legacy,
            commands::import::inspect_history,
            commands::import::apply_history,
            commands::payments::create_payment,
            commands::payments::update_payment,
            commands::payments::void_payment,
            commands::payments::list_payments,
            commands::payments::list_unit_payments,
            commands::payments::unit_balances,
            commands::payments::owner_summaries,
            commands::payments::year_summary,
            commands::payments::year_overview,
            commands::backup::create_backup,
            commands::backup::list_backups,
            commands::backup::restore_backup,
            commands::backup::receipt_preview,
            commands::documents::render_document,
            commands::documents::save_document,
            commands::documents::reveal_in_folder,
            commands::payments::payment_history,
            commands::payments::open_previous_year,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Syndika");
}
