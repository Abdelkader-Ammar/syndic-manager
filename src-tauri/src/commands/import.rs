//! Legacy database import. The chosen file is copied to a temp file first and never modified.

use crate::error::AppResult;
use crate::import::legacy::{
    self, FeeChoice, HistoryReport, HistoryResult, ImportResult, LegacyReport, YearChoice,
};
use crate::state::AppState;
use std::path::PathBuf;
use tauri::State;

/// Runs `f` on a read-only temp copy of `path`, then deletes the copy.
fn with_copy<T>(path: &str, f: impl FnOnce(&rusqlite::Connection) -> AppResult<T>) -> AppResult<T> {
    let copy = legacy::copy_to_temp(&PathBuf::from(path))?;
    let result = legacy::open_source(&copy).and_then(|src| {
        let r = f(&src);
        drop(src);
        r
    });
    legacy::remove_temp(&copy);
    result
}

#[tauri::command]
pub fn inspect_legacy(state: State<'_, AppState>, path: String) -> AppResult<LegacyReport> {
    let target = state.conn()?;
    with_copy(&path, |src| legacy::inspect(src, &target))
}

#[tauri::command]
pub fn apply_legacy(
    state: State<'_, AppState>,
    path: String,
    fees: Vec<FeeChoice>,
    years: Vec<YearChoice>,
) -> AppResult<ImportResult> {
    let target = state.conn()?;
    with_copy(&path, |src| legacy::apply(src, &target, &fees, &years))
}

#[tauri::command]
pub fn inspect_history(state: State<'_, AppState>, path: String) -> AppResult<HistoryReport> {
    let target = state.conn()?;
    with_copy(&path, |src| legacy::inspect_history(src, &target))
}

/// Attaches an old file to `year`. A copy of the database is saved first (`syndic.db.avant-import-…`).
#[tauri::command]
pub fn apply_history(
    state: State<'_, AppState>,
    path: String,
    year: i32,
    fees: Vec<FeeChoice>,
) -> AppResult<HistoryResult> {
    let target = state.conn()?;
    crate::db::snapshot(
        &target,
        &state.data_dir.join(crate::DB_FILE),
        "avant-import",
    )?;
    with_copy(&path, |src| {
        legacy::apply_history(src, &target, year, &fees)
    })
}
