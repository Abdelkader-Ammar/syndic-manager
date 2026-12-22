//! Backups and restore (Paramètres › Données), and the receipt number preview.

use crate::db::backup::{self, SavedCopy};
use crate::domain::dues::receipt_number;
use crate::error::AppResult;
use crate::state::AppState;
use std::path::PathBuf;
use tauri::State;

fn db_path(state: &AppState) -> PathBuf {
    state.data_dir.join(crate::DB_FILE)
}

/// Writes a full copy of the database to the file the person picked.
#[tauri::command(async)]
pub fn create_backup(state: State<'_, AppState>, path: String) -> AppResult<String> {
    let target = PathBuf::from(path);
    backup::write_copy(&*state.conn()?, &target)?;
    Ok(target.display().to_string())
}

/// Copies the app made by itself (before upgrades, imports and restores), newest first.
#[tauri::command(async)]
pub fn list_backups(state: State<'_, AppState>) -> AppResult<Vec<SavedCopy>> {
    backup::list_copies(&db_path(&state))
}

/// Replaces the current data with a backup (for everyone in a shared residence); returns the safety copy of what was replaced.
#[tauri::command(async)]
pub fn restore_backup(state: State<'_, AppState>, path: String) -> AppResult<String> {
    let safety = state.restore(&db_path(&state), &PathBuf::from(path))?;
    Ok(safety.display().to_string())
}

/// The number the next receipt of `year` would get with `prefix`.
#[tauri::command(async)]
pub fn receipt_preview(state: State<'_, AppState>, prefix: String, year: i32) -> AppResult<String> {
    let last: i64 = state
        .conn()?
        .query_row(
            "SELECT last_seq FROM receipt_counters WHERE year = ?1",
            [year],
            |r| r.get(0),
        )
        .unwrap_or(0);
    Ok(receipt_number(prefix.trim(), year, last + 1))
}
