//! Payments and the read models built on them.

use crate::db::{ledger, payments, years};
use crate::error::AppResult;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn create_payment(
    state: State<'_, AppState>,
    input: payments::PaymentInput,
) -> AppResult<payments::Payment> {
    payments::create(&*state.conn()?, &input)
}

#[tauri::command]
pub fn update_payment(
    state: State<'_, AppState>,
    id: i64,
    input: payments::PaymentInput,
) -> AppResult<payments::Payment> {
    payments::update(&*state.conn()?, id, &input)
}

#[tauri::command]
pub fn void_payment(
    state: State<'_, AppState>,
    id: i64,
    reason: String,
) -> AppResult<payments::Payment> {
    payments::void(&*state.conn()?, id, &reason)
}

#[tauri::command]
pub fn list_payments(state: State<'_, AppState>, year: i32) -> AppResult<Vec<payments::Payment>> {
    payments::list_year(&*state.conn()?, year)
}

#[tauri::command]
pub fn list_unit_payments(
    state: State<'_, AppState>,
    unit_id: i64,
) -> AppResult<Vec<payments::Payment>> {
    payments::list_unit(&*state.conn()?, unit_id)
}

#[tauri::command]
pub fn unit_balances(state: State<'_, AppState>, year: i32) -> AppResult<Vec<ledger::UnitBalance>> {
    ledger::unit_balances(&*state.conn()?, year)
}

#[tauri::command]
pub fn owner_summaries(
    state: State<'_, AppState>,
    year: i32,
) -> AppResult<Vec<ledger::OwnerSummary>> {
    ledger::owner_summaries(&*state.conn()?, year)
}

#[tauri::command]
pub fn year_summary(state: State<'_, AppState>, year: i32) -> AppResult<ledger::YearSummary> {
    ledger::year_summary(&*state.conn()?, year)
}

#[tauri::command]
pub fn payment_history(state: State<'_, AppState>) -> AppResult<ledger::History> {
    ledger::history(&*state.conn()?)
}

#[tauri::command]
pub fn open_previous_year(state: State<'_, AppState>) -> AppResult<i32> {
    years::open_previous(&*state.conn()?)
}

#[tauri::command]
pub fn year_overview(state: State<'_, AppState>, year: i32) -> AppResult<ledger::Overview> {
    ledger::overview(&*state.conn()?, year)
}
