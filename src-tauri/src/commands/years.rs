use crate::db;
use crate::error::AppResult;
use crate::state::AppState;
use tauri::State;

#[tauri::command(async)]
pub fn list_years(state: State<'_, AppState>) -> AppResult<Vec<i32>> {
    db::years::list(&*state.conn()?)
}
