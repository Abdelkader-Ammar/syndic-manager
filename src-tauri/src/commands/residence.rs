//! Categories, fees, owners, units and fiscal years.

use crate::db::{self, categories, owners, units, years};
use crate::domain::units::{PasteResult, parse_paste};
use crate::error::AppResult;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn list_categories(
    state: State<'_, AppState>,
    year: i32,
) -> AppResult<Vec<categories::Category>> {
    categories::list(&*state.conn()?, year)
}

#[tauri::command]
pub fn create_category(state: State<'_, AppState>, name: String, color: String) -> AppResult<i64> {
    categories::create(&*state.conn()?, &name, &color)
}

#[tauri::command]
pub fn set_category_grouping(state: State<'_, AppState>, id: i64, on: bool) -> AppResult<()> {
    categories::set_group_by_block(&*state.conn()?, id, on)
}

#[tauri::command]
pub fn update_category(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    color: String,
) -> AppResult<()> {
    categories::update(&*state.conn()?, id, &name, &color)
}

#[tauri::command]
pub fn delete_category(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    categories::delete(&*state.conn()?, id)
}

#[tauri::command]
pub fn set_category_fee(
    state: State<'_, AppState>,
    year: i32,
    category_id: i64,
    amount: i64,
) -> AppResult<()> {
    categories::set_fee(&*state.conn()?, year, category_id, amount)
}

#[tauri::command]
pub fn list_owners(state: State<'_, AppState>) -> AppResult<Vec<owners::Owner>> {
    owners::list(&*state.conn()?)
}

#[tauri::command]
pub fn create_owner(state: State<'_, AppState>, input: owners::OwnerInput) -> AppResult<i64> {
    owners::create(&*state.conn()?, &input)
}

/// Returns the id of the owner with this name (accent/case/space-insensitive), creating it if needed.
#[tauri::command]
pub fn ensure_owner(state: State<'_, AppState>, name: String) -> AppResult<i64> {
    owners::find_or_create(&*state.conn()?, &name)
}

#[tauri::command]
pub fn update_owner(
    state: State<'_, AppState>,
    id: i64,
    input: owners::OwnerInput,
) -> AppResult<()> {
    owners::update(&*state.conn()?, id, &input)
}

#[tauri::command]
pub fn delete_owner(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    owners::delete(&*state.conn()?, id)
}

#[tauri::command]
pub fn list_units(state: State<'_, AppState>) -> AppResult<Vec<units::Unit>> {
    units::list(&*state.conn()?)
}

#[tauri::command]
pub fn create_unit(state: State<'_, AppState>, input: units::UnitInput) -> AppResult<i64> {
    units::create(&*state.conn()?, &input)
}

#[tauri::command]
pub fn update_unit(state: State<'_, AppState>, id: i64, input: units::UnitInput) -> AppResult<()> {
    units::update(&*state.conn()?, id, &input)
}

#[tauri::command]
pub fn delete_unit(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    units::delete(&*state.conn()?, id)
}

#[tauri::command]
pub fn preview_paste(text: String) -> PasteResult {
    parse_paste(&text)
}

#[tauri::command]
pub fn import_paste(state: State<'_, AppState>, text: String) -> AppResult<units::ImportSummary> {
    units::import(&*state.conn()?, &parse_paste(&text).rows)
}

#[tauri::command]
pub fn list_fiscal_years(state: State<'_, AppState>) -> AppResult<Vec<years::FiscalYear>> {
    years::list_detailed(&*state.conn()?)
}

#[tauri::command]
pub fn open_next_year(state: State<'_, AppState>) -> AppResult<i32> {
    years::open_next(&*state.conn()?)
}

#[tauri::command]
pub fn set_opening_balance(state: State<'_, AppState>, year: i32, amount: i64) -> AppResult<()> {
    years::set_opening_balance(&*state.conn()?, year, amount)
}

#[tauri::command]
pub fn complete_setup(
    state: State<'_, AppState>,
) -> AppResult<std::collections::BTreeMap<String, String>> {
    let conn = state.conn()?;
    db::settings::set_many(&conn, &[("setup_done".to_string(), "1".to_string())].into())?;
    db::settings::get_all(&conn)
}

/// Deletes a fiscal year and everything recorded in it, after saving a copy of the database
/// (`syndic.db.avant-suppression-<ts>`, listed under Paramètres › Données › Restaurer).
#[tauri::command]
pub fn delete_fiscal_year(state: State<'_, AppState>, year: i32) -> AppResult<i64> {
    let conn = state.conn()?;
    db::snapshot(
        &conn,
        &state.data_dir.join(crate::DB_FILE),
        "avant-suppression",
    )?;
    years::delete(&conn, year)
}
