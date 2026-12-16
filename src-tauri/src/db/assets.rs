//! Binary assets stored inside the database (the community logo), so a backup is one file.

use super::AppResult;
use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension, params};

pub const LOGO_MIMES: &[&str] = &["image/png", "image/jpeg", "image/svg+xml"];
pub const LOGO_MAX_BYTES: usize = 2 * 1024 * 1024;

pub fn set_logo(conn: &Connection, mime: &str, data: &[u8]) -> AppResult<()> {
    if !LOGO_MIMES.contains(&mime) {
        return Err(AppError::Validation(
            "Format non pris en charge : utilisez PNG, JPEG ou SVG".into(),
        ));
    }
    if data.len() > LOGO_MAX_BYTES {
        return Err(AppError::Validation("Le logo dépasse 2 Mo".into()));
    }
    conn.execute(
        "INSERT INTO assets(key, mime, data) VALUES ('logo', ?1, ?2)
         ON CONFLICT(key) DO UPDATE SET mime = excluded.mime, data = excluded.data",
        params![mime, data],
    )?;
    Ok(())
}

pub fn get_logo(conn: &Connection) -> AppResult<Option<(String, Vec<u8>)>> {
    Ok(conn
        .query_row(
            "SELECT mime, data FROM assets WHERE key = 'logo'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}

pub fn clear_logo(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM assets WHERE key = 'logo'", [])?;
    Ok(())
}
