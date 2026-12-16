//! Legacy database import. The chosen file is copied to a temp file first and never modified.

use crate::error::AppResult;
use crate::import::legacy::{self, FeeChoice, ImportResult, LegacyReport};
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
) -> AppResult<ImportResult> {
    let target = state.conn()?;
    with_copy(&path, |src| legacy::apply(src, &target, &fees))
}
