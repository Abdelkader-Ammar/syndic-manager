//! Backups: a copy of the whole database (residence, units, owners, payments, logo, settings)
//! written where the person chooses, the automatic copies kept next to the database, and
//! restoring any of them into the open database.

use super::{AppResult, migrations, snapshot};
use crate::error::AppError;
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Writes a consistent copy of the open database to `dest` (replaced if it exists).
pub fn write_copy(conn: &Connection, dest: &Path) -> AppResult<()> {
    if dest.exists() {
        std::fs::remove_file(dest)?;
    }
    conn.execute("VACUUM INTO ?1", [dest.to_string_lossy()])?;
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedCopy {
    pub path: String,
    pub name: String,
    /// `upgrade` (before a new version), `import` (before an import), `restore` (before a restore),
    /// `delete` (before a fiscal year was deleted), `share` (before sharing or joining).
    pub kind: String,
    /// Unix seconds.
    pub created: i64,
    pub size: u64,
}

/// Automatic copies next to the database, newest first.
pub fn list_copies(db_path: &Path) -> AppResult<Vec<SavedCopy>> {
    let Some(dir) = db_path.parent() else {
        return Ok(vec![]);
    };
    let base = db_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut out = vec![];
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix(&format!("{base}.")) else {
            continue;
        };
        let kind = if rest.starts_with("bak-v") {
            "upgrade"
        } else if rest.starts_with("avant-import") {
            "import"
        } else if rest.starts_with("avant-restauration") {
            "restore"
        } else if rest.starts_with("avant-suppression") {
            "delete"
        } else if rest.starts_with("avant-partage") {
            "share"
        } else {
            continue;
        };
        let created = rest
            .rsplit('-')
            .next()
            .and_then(|ts| ts.parse().ok())
            .unwrap_or(0);
        out.push(SavedCopy {
            path: entry.path().display().to_string(),
            name,
            kind: kind.into(),
            created,
            size: entry.metadata()?.len(),
        });
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.created));
    Ok(out)
}

/// Opens `src` read-only and checks it is a Syndika database this version can read.
fn open_valid(src: &Path) -> AppResult<Connection> {
    let invalid = || AppError::validation("backup.invalid", &[]);
    let c = Connection::open_with_flags(src, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| invalid())?;
    let tables: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN ('settings', 'units', 'payments', 'fiscal_years')",
            [],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    // Syndika never stores triggers or views. In a file from someone else they would run code of
    // theirs on every later save, such as changing where the shared database is.
    let code: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type IN ('trigger', 'view')",
            [],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    if tables != 4 || code != 0 {
        return Err(invalid());
    }
    let version: i64 = c.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version as usize > migrations::LATEST {
        return Err(AppError::validation("backup.newer", &[]));
    }
    Ok(c)
}

/// Replaces the open database with `src`. The current data is first copied to
/// `<db>.avant-restauration-<ts>`; an older copy is upgraded to the current schema afterwards.
/// Returns the path of that safety copy.
pub fn restore(conn: &mut Connection, db_path: &Path, src: &Path) -> AppResult<PathBuf> {
    open_valid(src)?;
    let safety = snapshot(conn, db_path, "avant-restauration")?;
    overwrite(conn, src)?;
    Ok(safety)
}

/// Replaces the open database with `src`, without a safety copy.
pub fn overwrite(conn: &mut Connection, src: &Path) -> AppResult<()> {
    let source = open_valid(src)?;
    {
        let backup = rusqlite::backup::Backup::new(&source, conn)?;
        backup.run_to_completion(256, std::time::Duration::from_millis(0), None)?;
    }
    migrations::migrations().to_latest(conn)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(())
}
