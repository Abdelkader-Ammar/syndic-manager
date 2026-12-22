//! Categories, fees, owners, units and fiscal years.

use crate::db::{self, categories, owners, units, years};
use crate::domain::units::{PasteResult, parse_paste};
use crate::error::AppResult;
use crate::state::AppState;
use tauri::State;

#[tauri::command(async)]
pub fn list_categories(
    state: State<'_, AppState>,
    year: i32,
) -> AppResult<Vec<categories::Category>> {
    categories::list(&*state.conn()?, year)
}

#[tauri::command(async)]
pub fn create_category(state: State<'_, AppState>, name: String, color: String) -> AppResult<i64> {
    state.write(|c| categories::create(c, &name, &color))
}

#[tauri::command(async)]
pub fn set_category_grouping(state: State<'_, AppState>, id: i64, on: bool) -> AppResult<()> {
    state.write(|c| categories::set_group_by_block(c, id, on))
}

#[tauri::command(async)]
pub fn update_category(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    color: String,
) -> AppResult<()> {
    state.write(|c| categories::update(c, id, &name, &color))
}

#[tauri::command(async)]
pub fn delete_category(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.write(|c| categories::delete(c, id))
}

#[tauri::command(async)]
pub fn set_category_fee(
    state: State<'_, AppState>,
    year: i32,
    category_id: i64,
    amount: i64,
) -> AppResult<()> {
    state.write(|c| categories::set_fee(c, year, category_id, amount))
}

#[tauri::command(async)]
pub fn list_owners(state: State<'_, AppState>) -> AppResult<Vec<owners::Owner>> {
    owners::list(&*state.conn()?)
}

#[tauri::command(async)]
pub fn create_owner(state: State<'_, AppState>, input: owners::OwnerInput) -> AppResult<i64> {
    state.write(|c| owners::create(c, &input))
}

/// Returns the id of the owner with this name (accent/case/space-insensitive), creating it if needed.
#[tauri::command(async)]
pub fn ensure_owner(state: State<'_, AppState>, name: String) -> AppResult<i64> {
    state.write(|c| owners::find_or_create(c, &name))
}

#[tauri::command(async)]
pub fn update_owner(
    state: State<'_, AppState>,
    id: i64,
    input: owners::OwnerInput,
) -> AppResult<()> {
    state.write(|c| owners::update(c, id, &input))
}

#[tauri::command(async)]
pub fn delete_owner(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.write(|c| owners::delete(c, id))
}

#[tauri::command(async)]
pub fn list_units(state: State<'_, AppState>) -> AppResult<Vec<units::Unit>> {
    units::list(&*state.conn()?)
}

#[tauri::command(async)]
pub fn create_unit(state: State<'_, AppState>, input: units::UnitInput) -> AppResult<i64> {
    state.write(|c| units::create(c, &input))
}

#[tauri::command(async)]
pub fn update_unit(state: State<'_, AppState>, id: i64, input: units::UnitInput) -> AppResult<()> {
    state.write(|c| units::update(c, id, &input))
}

#[tauri::command(async)]
pub fn delete_unit(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.write(|c| units::delete(c, id))
}

#[tauri::command(async)]
pub fn preview_paste(text: String) -> PasteResult {
    parse_paste(&text)
}

#[tauri::command(async)]
pub fn import_paste(state: State<'_, AppState>, text: String) -> AppResult<units::ImportSummary> {
    state.write(|c| units::import(c, &parse_paste(&text).rows))
}

#[tauri::command(async)]
pub fn list_fiscal_years(state: State<'_, AppState>) -> AppResult<Vec<years::FiscalYear>> {
    years::list_detailed(&*state.conn()?)
}

#[tauri::command(async)]
pub fn open_next_year(state: State<'_, AppState>) -> AppResult<i32> {
    state.write(years::open_next)
}

#[tauri::command(async)]
pub fn set_opening_balance(state: State<'_, AppState>, year: i32, amount: i64) -> AppResult<()> {
    state.write(|c| years::set_opening_balance(c, year, amount))
}

#[tauri::command(async)]
pub fn complete_setup(
    state: State<'_, AppState>,
) -> AppResult<std::collections::BTreeMap<String, String>> {
    state.write(|c| {
        db::settings::set_many(c, &[("setup_done".to_string(), "1".to_string())].into())?;
        db::settings::get_all(c)
    })
}

/// Deletes a fiscal year and everything recorded in it, after saving a copy of the database
/// (`syndic.db.avant-suppression-<ts>`, listed under Paramètres › Données › Restaurer).
#[tauri::command(async)]
pub fn delete_fiscal_year(state: State<'_, AppState>, year: i32) -> AppResult<i64> {
    db::snapshot(
        &*state.conn()?,
        &state.data_dir.join(crate::DB_FILE),
        "avant-suppression",
    )?;
    state.write(|c| years::delete(c, year))
}
