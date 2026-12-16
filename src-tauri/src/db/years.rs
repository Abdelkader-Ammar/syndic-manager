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
