//! Payments: create (with receipt number), edit, void, list. Never deleted.

use super::{AppResult, now_iso};
use crate::domain::dues::receipt_number;
use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub unit_id: i64,
    pub fiscal_year: i32,
    /// Millimes, > 0.
    pub amount: i64,
    /// YYYY-MM-DD
    pub paid_on: String,
    pub method: String,
    pub reference: Option<String>,
    pub note: Option<String>,
    /// Empty = the unit's current owner.
    pub payer_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: i64,
    pub unit_id: i64,
    pub unit_code: String,
    pub fiscal_year: i32,
    pub amount: i64,
    pub paid_on: String,
    pub method: String,
    pub reference: Option<String>,
    pub note: Option<String>,
    pub payer_name: Option<String>,
    pub receipt_no: String,
    pub voided: bool,
    pub void_reason: Option<String>,
    pub created_at: String,
    /// PC the payment was recorded on, in a shared residence.
    pub recorded_by: Option<String>,
}

const SELECT: &str = "SELECT p.id, p.unit_id, u.code, p.fiscal_year, p.amount, p.paid_on, p.method, p.reference,
                             p.note, p.payer_name, p.receipt_no, p.voided_at IS NOT NULL, p.void_reason, p.created_at,
                             p.recorded_by
                      FROM payments p JOIN units u ON u.id = p.unit_id";

fn row(r: &Row) -> rusqlite::Result<Payment> {
    Ok(Payment {
        id: r.get(0)?,
        unit_id: r.get(1)?,
        unit_code: r.get(2)?,
        fiscal_year: r.get(3)?,
        amount: r.get(4)?,
        paid_on: r.get(5)?,
        method: r.get(6)?,
        reference: r.get(7)?,
        note: r.get(8)?,
        payer_name: r.get(9)?,
        receipt_no: r.get(10)?,
        voided: r.get(11)?,
        void_reason: r.get(12)?,
        created_at: r.get(13)?,
        recorded_by: r.get(14)?,
    })
}

pub(super) fn blank_to_none(v: &Option<String>) -> Option<String> {
    v.as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub(super) fn valid_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return false;
    };
    let (Ok(y), Ok(m), Ok(d)) = (y.parse::<i32>(), m.parse::<u8>(), d.parse::<u8>()) else {
        return false;
    };
    (1990..=2100).contains(&y)
        && time::Month::try_from(m)
            .ok()
            .and_then(|m| time::Date::from_calendar_date(y, m, d).ok())
            .is_some()
}

fn validate(conn: &Connection, input: &PaymentInput) -> AppResult<()> {
    if input.amount <= 0 {
        return Err(AppError::validation("payment.amount_positive", &[]));
    }
    if !valid_date(input.paid_on.trim()) {
        return Err(AppError::validation("payment.invalid_date", &[]));
    }
    let year_exists: bool = conn.query_row(
        "SELECT count(*) > 0 FROM fiscal_years WHERE year = ?1",
        [input.fiscal_year],
        |r| r.get(0),
    )?;
    if !year_exists {
        return Err(AppError::validation(
            "payment.unknown_year",
            &[("year", &input.fiscal_year.to_string())],
        ));
    }
    let unit_exists: bool = conn.query_row(
        "SELECT count(*) > 0 FROM units WHERE id = ?1",
        [input.unit_id],
        |r| r.get(0),
    )?;
    if !unit_exists {
        return Err(AppError::validation("payment.unknown_unit", &[]));
    }
    Ok(())
}

fn payer_or_owner(conn: &Connection, input: &PaymentInput) -> AppResult<Option<String>> {
    if let Some(p) = blank_to_none(&input.payer_name) {
        return Ok(Some(p));
    }
    Ok(conn
        .query_row(
            "SELECT o.full_name FROM units u JOIN owners o ON o.id = u.owner_id WHERE u.id = ?1",
            [input.unit_id],
            |r| r.get(0),
        )
        .optional()?)
}

/// Next free receipt number for the year, advancing the counter (call inside a transaction).
fn next_receipt(conn: &Connection, year: i32) -> AppResult<String> {
    let prefix = super::settings::get_all(conn)?
        .get("receipt_prefix")
        .cloned()
        .unwrap_or_default();
    conn.execute(
        "INSERT OR IGNORE INTO receipt_counters(year, last_seq) VALUES (?1, 0)",
        [year],
    )?;
    loop {
        let seq: i64 = conn.query_row(
            "UPDATE receipt_counters SET last_seq = last_seq + 1 WHERE year = ?1 RETURNING last_seq",
            [year],
            |r| r.get(0),
        )?;
        let candidate = receipt_number(&prefix, year, seq);
        let taken: bool = conn.query_row(
            "SELECT count(*) > 0 FROM payments WHERE receipt_no = ?1",
            [&candidate],
            |r| r.get(0),
        )?;
        if !taken {
            return Ok(candidate);
        }
    }
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Payment> {
    Ok(conn.query_row(&format!("{SELECT} WHERE p.id = ?1"), [id], row)?)
}

pub fn create(conn: &Connection, input: &PaymentInput) -> AppResult<Payment> {
    validate(conn, input)?;
    let id = super::savepoint(conn, || {
        let receipt_no = next_receipt(conn, input.fiscal_year)?;
        let now = now_iso();
        conn.execute(
            "INSERT INTO payments(unit_id, fiscal_year, amount, paid_on, method, reference, note, payer_name,
                                  receipt_no, created_at, updated_at, recorded_by)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10, (SELECT device_name FROM sync_state))",
            params![
                input.unit_id,
                input.fiscal_year,
                input.amount,
                input.paid_on.trim(),
                input.method.trim(),
                blank_to_none(&input.reference),
                blank_to_none(&input.note),
                payer_or_owner(conn, input)?,
                receipt_no,
                now
            ],
        )?;
        Ok(conn.last_insert_rowid())
    })?;
    get(conn, id)
}

/// Edits a payment; the receipt number never changes. Voided payments cannot be edited, and the
/// fiscal year is fixed because it is part of the receipt number (void and record again instead).
pub fn update(conn: &Connection, id: i64, input: &PaymentInput) -> AppResult<Payment> {
    let current = get(conn, id)?;
    if current.voided {
        return Err(AppError::validation("payment.voided", &[]));
    }
    if current.fiscal_year != input.fiscal_year {
        return Err(AppError::validation("payment.year_locked", &[]));
    }
    validate(conn, input)?;
    conn.execute(
        "UPDATE payments SET unit_id = ?1, fiscal_year = ?2, amount = ?3, paid_on = ?4, method = ?5, reference = ?6,
                             note = ?7, payer_name = ?8, updated_at = ?9
         WHERE id = ?10",
        params![
            input.unit_id,
            input.fiscal_year,
            input.amount,
            input.paid_on.trim(),
            input.method.trim(),
            blank_to_none(&input.reference),
            blank_to_none(&input.note),
            payer_or_owner(conn, input)?,
            now_iso(),
            id
        ],
    )?;
    get(conn, id)
}

/// Cancels a payment: it stays in the database with its receipt number, excluded from totals.
pub fn void(conn: &Connection, id: i64, reason: &str) -> AppResult<Payment> {
    conn.execute(
        "UPDATE payments SET voided_at = ?1, void_reason = ?2, updated_at = ?1 WHERE id = ?3 AND voided_at IS NULL",
        params![now_iso(), reason.trim(), id],
    )?;
    get(conn, id)
}

pub fn list_year(conn: &Connection, year: i32) -> AppResult<Vec<Payment>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE p.fiscal_year = ?1 ORDER BY p.paid_on DESC, p.id DESC"
    ))?;
    Ok(stmt.query_map([year], row)?.collect::<Result<_, _>>()?)
}

pub fn list_unit(conn: &Connection, unit_id: i64) -> AppResult<Vec<Payment>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE p.unit_id = ?1 ORDER BY p.fiscal_year DESC, p.paid_on DESC, p.id DESC"
    ))?;
    Ok(stmt.query_map([unit_id], row)?.collect::<Result<_, _>>()?)
}
