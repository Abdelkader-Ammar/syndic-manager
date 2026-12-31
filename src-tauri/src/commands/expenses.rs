//! Expenses, their types, and the money in the bank.

use crate::db::expenses::{self, ExpenseInput, ExpenseType, TypeInput, YearExpenses};
use crate::db::{bank, today};
use crate::error::AppResult;
use crate::state::AppState;
use tauri::State;

#[tauri::command(async)]
pub fn list_expense_types(state: State<'_, AppState>) -> AppResult<Vec<ExpenseType>> {
    expenses::list_types(&*state.conn()?)
}

#[tauri::command(async)]
pub fn create_expense_types(state: State<'_, AppState>, inputs: Vec<TypeInput>) -> AppResult<()> {
    state.write(|c| expenses::create_types(c, &inputs))
}

#[tauri::command(async)]
pub fn update_expense_type(state: State<'_, AppState>, id: i64, input: TypeInput) -> AppResult<()> {
    state.write(|c| expenses::update_type(c, id, &input))
}

#[tauri::command(async)]
pub fn reorder_expense_types(state: State<'_, AppState>, ids: Vec<i64>) -> AppResult<()> {
    state.write(|c| expenses::reorder_types(c, &ids))
}

#[tauri::command(async)]
pub fn delete_expense_type(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.write(|c| expenses::delete_type(c, id))
}

#[tauri::command(async)]
pub fn create_expense(state: State<'_, AppState>, input: ExpenseInput) -> AppResult<i64> {
    state.write(|c| expenses::create(c, &input))
}

#[tauri::command(async)]
pub fn update_expense(state: State<'_, AppState>, id: i64, input: ExpenseInput) -> AppResult<()> {
    state.write(|c| expenses::update(c, id, &input))
}

#[tauri::command(async)]
pub fn delete_expense(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.write(|c| expenses::delete(c, id))
}

#[tauri::command(async)]
pub fn year_expenses(state: State<'_, AppState>, year: i32) -> AppResult<YearExpenses> {
    expenses::year(&*state.conn()?, year, &today())
}

#[tauri::command(async)]
pub fn list_bank_readings(state: State<'_, AppState>) -> AppResult<Vec<bank::Reading>> {
    bank::readings(&*state.conn()?)
}

#[tauri::command(async)]
pub fn set_bank_reading(state: State<'_, AppState>, date: String, amount: i64) -> AppResult<()> {
    state.write(|c| bank::set(c, &date, amount, &today()))
}

#[tauri::command(async)]
pub fn delete_bank_reading(state: State<'_, AppState>, date: String) -> AppResult<()> {
    state.write(|c| bank::delete(c, &date))
}
