use crate::db;
use crate::error::AppResult;
use crate::state::AppState;
use serde::Serialize;
use std::collections::BTreeMap;
use tauri::State;

#[tauri::command(async)]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<BTreeMap<String, String>> {
    db::settings::get_all(&*state.conn()?)
}

#[tauri::command(async)]
pub fn update_settings(
    state: State<'_, AppState>,
    values: BTreeMap<String, String>,
) -> AppResult<BTreeMap<String, String>> {
    state.write(|c| {
        db::settings::set_many(c, &values)?;
        db::settings::get_all(c)
    })
}

#[derive(Serialize)]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    /// A test version, on invented data: shown on screen, and never updated.
    pub test: bool,
}

#[tauri::command(async)]
pub fn app_info(app: tauri::AppHandle, state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: state.data_dir.to_string_lossy().into_owned(),
        test: crate::test_mode(),
    }
}
