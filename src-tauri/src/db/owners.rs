//! Owners (propriétaires). One person can own several units.

use super::{AppResult, now_iso};
use crate::domain::units::normalize_name;
use crate::error::AppError;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Owner {
    pub id: i64,
    pub full_name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub unit_count: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerInput {
    pub full_name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
}

fn tidy(name: &str) -> AppResult<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(AppError::Validation(
            "Le nom du propriétaire est obligatoire".into(),
        ));
    }
    Ok(name)
}

fn blank_to_none(v: &Option<String>) -> Option<String> {
    v.as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn list(conn: &Connection) -> AppResult<Vec<Owner>> {
    let mut stmt = conn.prepare(
        "SELECT o.id, o.full_name, o.phone, o.email,
                (SELECT count(*) FROM units u WHERE u.owner_id = o.id)
         FROM owners o ORDER BY o.full_name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Owner {
            id: r.get(0)?,
            full_name: r.get(1)?,
            phone: r.get(2)?,
            email: r.get(3)?,
            unit_count: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn create(conn: &Connection, input: &OwnerInput) -> AppResult<i64> {
    let now = now_iso();
    conn.execute(
        "INSERT INTO owners(full_name, phone, email, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
        params![tidy(&input.full_name)?, blank_to_none(&input.phone), blank_to_none(&input.email), now],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: &OwnerInput) -> AppResult<()> {
    conn.execute(
        "UPDATE owners SET full_name = ?1, phone = ?2, email = ?3, updated_at = ?4 WHERE id = ?5",
        params![
            tidy(&input.full_name)?,
            blank_to_none(&input.phone),
            blank_to_none(&input.email),
            now_iso(),
            id
        ],
    )?;
    Ok(())
}

/// Deletes the owner; their units stay, without an owner.
pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("DELETE FROM owners WHERE id = ?1", [id])?;
    Ok(())
}

/// Returns the owner whose normalized name matches, creating them if needed.
/// Second value is true when the owner was created.
pub fn find_or_create_tracked(conn: &Connection, name: &str) -> AppResult<(i64, bool)> {
    let key = normalize_name(name);
    let mut stmt = conn.prepare("SELECT id, full_name FROM owners")?;
    let existing = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    if let Some((id, _)) = existing.into_iter().find(|(_, n)| normalize_name(n) == key) {
        return Ok((id, false));
    }
    let id = create(
        conn,
        &OwnerInput {
            full_name: name.to_string(),
            phone: None,
            email: None,
        },
    )?;
    Ok((id, true))
}

#[cfg(test)]
pub fn find_or_create(conn: &Connection, name: &str) -> AppResult<i64> {
    Ok(find_or_create_tracked(conn, name)?.0)
}
