//! Money in the bank: the balances read on a statement, and what was recorded since.
//! Movements count on the day the money moves, whatever fiscal year they belong to.

use super::payments::valid_date;
use super::{AppResult, now_iso};
use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

/// The balance of the account at the end of a day, as given by the bank.
#[derive(Debug, Serialize)]
pub struct Reading {
    /// YYYY-MM-DD
    pub date: String,
    pub amount: i64,
}

/// Most recent first.
pub fn readings(conn: &Connection) -> AppResult<Vec<Reading>> {
    let mut stmt = conn.prepare("SELECT date, amount FROM bank_readings ORDER BY date DESC")?;
    let rows = stmt.query_map([], |r| {
        Ok(Reading {
            date: r.get(0)?,
            amount: r.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Saves the balance of a day, replacing the one already given for it.
pub fn set(conn: &Connection, date: &str, amount: i64, today: &str) -> AppResult<()> {
    if !valid_date(date) || date > today {
        return Err(AppError::validation("payment.invalid_date", &[]));
    }
    conn.execute(
        "INSERT OR REPLACE INTO bank_readings(date, amount, created_at) VALUES (?1, ?2, ?3)",
        params![date, amount, now_iso()],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, date: &str) -> AppResult<()> {
    conn.execute("DELETE FROM bank_readings WHERE date = ?1", [date])?;
    Ok(())
}

/// Balance at the end of `day`: the latest reading and the movements since. Without any reading the
/// account starts at 0; before the first one the balance is unknown.
///
/// A movement of the very day of the reading counts if it was recorded after it.
pub fn balance(conn: &Connection, day: &str) -> AppResult<Option<i64>> {
    let reading: Option<(String, i64, String)> = conn
        .query_row(
            "SELECT date, amount, created_at FROM bank_readings WHERE date <= ?1 ORDER BY date DESC LIMIT 1",
            [day],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (since, start, recorded) = match reading {
        Some(r) => r,
        None if readings(conn)?.is_empty() => Default::default(),
        None => return Ok(None),
    };
    let moved: i64 = conn.query_row(
        "SELECT coalesce(sum(amount), 0) FROM (
             SELECT amount, paid_on, created_at FROM payments WHERE voided_at IS NULL
             UNION ALL
             SELECT -amount, paid_on, created_at FROM expenses)
         WHERE paid_on <= ?1 AND (paid_on > ?2 OR (paid_on = ?2 AND created_at > ?3))",
        params![day, since, recorded],
        |r| r.get(0),
    )?;
    Ok(Some(start + moved))
}
