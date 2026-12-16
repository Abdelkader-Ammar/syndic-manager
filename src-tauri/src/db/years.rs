//! Fiscal years (exercices).

use super::{AppResult, now_iso};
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
        "INSERT OR IGNORE INTO fiscal_years(year, opening_balance, opened_at) VALUES (?1, 0, ?2)",
        rusqlite::params![year, now_iso()],
    )?;
    Ok(())
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiscalYear {
    pub year: i32,
    pub opening_balance: i64,
    pub closed: bool,
}

pub fn list_detailed(conn: &Connection) -> AppResult<Vec<FiscalYear>> {
    let mut stmt = conn.prepare(
        "SELECT year, opening_balance, closed_at IS NOT NULL FROM fiscal_years ORDER BY year DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(FiscalYear {
            year: r.get(0)?,
            opening_balance: r.get(1)?,
            closed: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Opens the year after the latest one and copies its fee table. Returns the new year.
pub fn open_next(conn: &Connection) -> AppResult<i32> {
    let latest: i32 = conn.query_row("SELECT max(year) FROM fiscal_years", [], |r| r.get(0))?;
    let next = latest + 1;
    let tx = conn.unchecked_transaction()?;
    ensure(&tx, next)?;
    tx.execute(
        "INSERT OR IGNORE INTO year_fees(year, category_id, amount)
         SELECT ?1, category_id, amount FROM year_fees WHERE year = ?2",
        rusqlite::params![next, latest],
    )?;
    tx.commit()?;
    Ok(next)
}

pub fn set_opening_balance(conn: &Connection, year: i32, amount: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE fiscal_years SET opening_balance = ?1 WHERE year = ?2",
        rusqlite::params![amount, year],
    )?;
    Ok(())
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
