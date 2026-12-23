//! SQLite access: opening, migrating and backing up the single data file.

pub mod assets;
pub mod backup;
pub mod bank;
pub mod categories;
pub mod expenses;
pub mod ledger;
pub mod migrations;
pub mod owners;
pub mod payments;
pub mod settings;
pub mod units;
pub mod years;

#[cfg(test)]
mod backup_tests;
#[cfg(test)]
mod bank_tests;
#[cfg(test)]
mod expenses_tests;
#[cfg(test)]
mod payments_tests;
#[cfg(test)]
mod residence_tests;
#[cfg(test)]
mod tests;

pub use crate::error::AppResult;

use rusqlite::Connection;
use std::path::Path;

/// Opens (creating if needed) the database at `path` and brings it to the latest schema.
/// An existing database at an older schema version is copied to
/// `<file>.bak-v<old>-<unix_ts>` before any migration runs.
pub fn open(path: &Path) -> AppResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "WAL")?;

    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let has_tables: bool = conn.query_row(
        "SELECT count(*) > 0 FROM sqlite_master WHERE type = 'table'",
        [],
        |r| r.get(0),
    )?;
    if has_tables && (version as usize) < migrations::LATEST {
        backup(&conn, path, version)?;
    }

    migrations::migrations().to_latest(&mut conn)?;
    Ok(conn)
}

fn backup(conn: &Connection, path: &Path, version: i64) -> AppResult<()> {
    let ts = time::OffsetDateTime::now_utc().unix_timestamp();
    let name = format!(
        "{}.bak-v{version}-{ts}",
        path.file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default()
    );
    let target = path.with_file_name(name);
    conn.execute("VACUUM INTO ?1", [target.to_string_lossy()])?;
    Ok(())
}

/// Writes a consistent copy of the database next to it: `<file>.<tag>-<unix_ts>`. Returns its path.
pub fn snapshot(conn: &Connection, path: &Path, tag: &str) -> AppResult<std::path::PathBuf> {
    let ts = time::OffsetDateTime::now_utc().unix_timestamp();
    let name = format!(
        "{}.{tag}-{ts}",
        path.file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default()
    );
    let target = path.with_file_name(name);
    conn.execute("VACUUM INTO ?1", [target.to_string_lossy()])?;
    Ok(target)
}

/// Runs `f` inside a SAVEPOINT: atomic on its own, and safe to nest inside an open transaction.
pub fn savepoint<T>(conn: &Connection, f: impl FnOnce() -> AppResult<T>) -> AppResult<T> {
    conn.execute_batch("SAVEPOINT sp")?;
    match f() {
        Ok(v) => {
            conn.execute_batch("RELEASE sp")?;
            Ok(v)
        }
        Err(e) => {
            conn.execute_batch("ROLLBACK TO sp; RELEASE sp")?;
            Err(e)
        }
    }
}

/// Today in local time, YYYY-MM-DD.
pub fn today() -> String {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    now.date().to_string()
}

/// Current UTC time as an ISO-8601 string, used for created_at / updated_at columns.
pub fn now_iso() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}
