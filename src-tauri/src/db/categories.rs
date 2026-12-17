//! Unit categories (house types) and their yearly fee.

use super::AppResult;
use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub sort_order: i64,
    /// Yearly fee in millimes for the requested year, if one is set.
    pub fee: Option<i64>,
    pub unit_count: i64,
    /// Units of this category are shown block by block (Bloc A, Bloc B…).
    pub group_by_block: bool,
}

/// Muted colours given to categories created implicitly (Excel paste, legacy import).
pub const PALETTE: &[&str] = &[
    "#2F7D4F", "#7B4FA0", "#C2621A", "#B23A35", "#0F6E7A", "#B7791F", "#475569", "#8A5A44",
];

pub fn list(conn: &Connection, year: i32) -> AppResult<Vec<Category>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.color, c.sort_order, f.amount,
                (SELECT count(*) FROM units u WHERE u.category_id = c.id), c.group_by_block
         FROM categories c
         LEFT JOIN year_fees f ON f.category_id = c.id AND f.year = ?1
         ORDER BY c.sort_order, c.id",
    )?;
    let rows = stmt.query_map([year], |r| {
        Ok(Category {
            id: r.get(0)?,
            name: r.get(1)?,
            color: r.get(2)?,
            sort_order: r.get(3)?,
            fee: r.get(4)?,
            unit_count: r.get(5)?,
            group_by_block: r.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn clean_name(conn: &Connection, name: &str, except: Option<i64>) -> AppResult<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(AppError::validation("category.name_required", &[]));
    }
    let clash: Option<i64> = conn
        .query_row(
            "SELECT id FROM categories WHERE lower(name) = lower(?1) AND id IS NOT ?2",
            params![name, except],
            |r| r.get(0),
        )
        .optional()?;
    if clash.is_some() {
        return Err(AppError::validation("category.exists", &[("name", &name)]));
    }
    Ok(name)
}

pub fn find_by_name(conn: &Connection, name: &str) -> AppResult<Option<i64>> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(conn
        .query_row(
            "SELECT id FROM categories WHERE lower(name) = lower(?1)",
            [name],
            |r| r.get(0),
        )
        .optional()?)
}

pub fn create(conn: &Connection, name: &str, color: &str) -> AppResult<i64> {
    let name = clean_name(conn, name, None)?;
    conn.execute(
        "INSERT INTO categories(name, color, sort_order)
         VALUES (?1, ?2, (SELECT coalesce(max(sort_order), -1) + 1 FROM categories))",
        params![name, color],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Colour for the next implicitly created category.
pub fn next_palette_color(conn: &Connection) -> AppResult<String> {
    let n: i64 = conn.query_row("SELECT count(*) FROM categories", [], |r| r.get(0))?;
    Ok(PALETTE[n as usize % PALETTE.len()].to_string())
}

pub fn update(conn: &Connection, id: i64, name: &str, color: &str) -> AppResult<()> {
    let name = clean_name(conn, name, Some(id))?;
    conn.execute(
        "UPDATE categories SET name = ?1, color = ?2 WHERE id = ?3",
        params![name, color, id],
    )?;
    Ok(())
}

pub fn set_group_by_block(conn: &Connection, id: i64, on: bool) -> AppResult<()> {
    conn.execute(
        "UPDATE categories SET group_by_block = ?1 WHERE id = ?2",
        params![on, id],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let used: i64 = conn.query_row(
        "SELECT count(*) FROM units WHERE category_id = ?1",
        [id],
        |r| r.get(0),
    )?;
    if used > 0 {
        return Err(AppError::validation(
            "category.in_use",
            &[("count", &used.to_string())],
        ));
    }
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM year_fees WHERE category_id = ?1", [id])?;
    tx.execute("DELETE FROM categories WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(())
}

pub fn set_fee(conn: &Connection, year: i32, category_id: i64, amount: i64) -> AppResult<()> {
    if amount < 0 {
        return Err(AppError::validation("fee.negative", &[]));
    }
    conn.execute(
        "INSERT INTO year_fees(year, category_id, amount) VALUES (?1, ?2, ?3)
         ON CONFLICT(year, category_id) DO UPDATE SET amount = excluded.amount",
        params![year, category_id, amount],
    )?;
    Ok(())
}
