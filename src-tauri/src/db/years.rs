//! Fiscal years (exercices).

use super::{AppResult, bank, now_iso, savepoint};
use crate::error::AppError;
use rusqlite::Connection;

/// All fiscal years, most recent first.
pub fn list(conn: &Connection) -> AppResult<Vec<i32>> {
    let mut stmt = conn.prepare("SELECT year FROM fiscal_years ORDER BY year DESC")?;
    let years = stmt
        .query_map([], |r| r.get(0))?
        .collect::<Result<Vec<i32>, _>>()?;
    Ok(years)
}

/// Creates the fiscal year if it does not exist yet. Idempotent.
pub fn ensure(conn: &Connection, year: i32) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO fiscal_years(year, opened_at) VALUES (?1, ?2)",
        rusqlite::params![year, now_iso()],
    )?;
    Ok(())
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiscalYear {
    pub year: i32,
    /// Money in the bank on 1 January, if known.
    pub opening: Option<i64>,
    pub closed: bool,
    /// Payments recorded in the year (voided ones included) and their total, in millimes.
    pub payments: i64,
    pub total: i64,
}

pub fn list_detailed(conn: &Connection) -> AppResult<Vec<FiscalYear>> {
    let mut stmt = conn.prepare(
        "SELECT y.year, y.closed_at IS NOT NULL,
                (SELECT count(*) FROM payments p WHERE p.fiscal_year = y.year),
                (SELECT coalesce(sum(amount), 0) FROM payments p WHERE p.fiscal_year = y.year AND voided_at IS NULL)
         FROM fiscal_years y ORDER BY y.year DESC",
    )?;
    let mut years = stmt
        .query_map([], |r| {
            Ok(FiscalYear {
                year: r.get(0)?,
                opening: None,
                closed: r.get(1)?,
                payments: r.get(2)?,
                total: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for y in &mut years {
        y.opening = opening(conn, y.year)?;
    }
    Ok(years)
}

/// Money in the bank on 1 January, if known.
pub fn opening(conn: &Connection, year: i32) -> AppResult<Option<i64>> {
    bank::balance(conn, &format!("{}-12-31", year - 1))
}

/// Opens the year after the latest one and copies its fee table. Returns the new year.
pub fn open_next(conn: &Connection) -> AppResult<i32> {
    let latest: i32 = conn.query_row("SELECT max(year) FROM fiscal_years", [], |r| r.get(0))?;
    let next = latest + 1;
    savepoint(conn, || {
        ensure(conn, next)?;
        conn.execute(
            "INSERT OR IGNORE INTO year_fees(year, category_id, amount)
             SELECT ?1, category_id, amount FROM year_fees WHERE year = ?2",
            rusqlite::params![next, latest],
        )?;
        Ok(next)
    })
}

/// Adds the year before the earliest one, copying the earliest year's fees. Returns the new year.
pub fn open_previous(conn: &Connection) -> AppResult<i32> {
    let earliest: i32 = conn.query_row("SELECT min(year) FROM fiscal_years", [], |r| r.get(0))?;
    let previous = earliest - 1;
    super::savepoint(conn, || {
        ensure(conn, previous)?;
        conn.execute(
            "INSERT OR IGNORE INTO year_fees(year, category_id, amount)
             SELECT ?1, category_id, amount FROM year_fees WHERE year = ?2",
            rusqlite::params![previous, earliest],
        )?;
        Ok(previous)
    })
}

/// Deletes a fiscal year with everything recorded in it: payments (voided ones too), expenses, fees,
/// per-unit fee overrides and its receipt counter. The last remaining year cannot be deleted.
/// Returns the number of payments removed. Callers take a backup first.
pub fn delete(conn: &Connection, year: i32) -> AppResult<i64> {
    let years = list(conn)?;
    if !years.contains(&year) {
        return Err(AppError::validation(
            "year.unknown",
            &[("year", &year.to_string())],
        ));
    }
    if years.len() == 1 {
        return Err(AppError::validation("year.last", &[]));
    }
    savepoint(conn, || {
        let payments = conn.execute("DELETE FROM payments WHERE fiscal_year = ?1", [year])? as i64;
        conn.execute("DELETE FROM expenses WHERE fiscal_year = ?1", [year])?;
        conn.execute("DELETE FROM year_fees WHERE year = ?1", [year])?;
        conn.execute("DELETE FROM unit_fee_overrides WHERE year = ?1", [year])?;
        conn.execute("DELETE FROM receipt_counters WHERE year = ?1", [year])?;
        conn.execute("DELETE FROM fiscal_years WHERE year = ?1", [year])?;
        Ok(payments)
    })
}
