//! Units (logements) and the Excel paste import.

use super::{AppResult, categories, owners};
use crate::domain::units::{PasteRow, derive_block};
use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub id: i64,
    pub code: String,
    pub block: String,
    pub category_id: i64,
    pub category_name: String,
    pub category_color: String,
    pub owner_id: Option<i64>,
    pub owner_name: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitInput {
    pub code: String,
    /// Empty = derived from the code.
    pub block: String,
    pub category_id: i64,
    pub owner_id: Option<i64>,
    pub active: bool,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub units_created: usize,
    pub units_updated: usize,
    pub owners_created: usize,
    pub categories_created: usize,
}

pub fn list(conn: &Connection) -> AppResult<Vec<Unit>> {
    let mut stmt = conn.prepare(
        "SELECT u.id, u.code, u.block, u.category_id, c.name, c.color, u.owner_id, o.full_name, u.active
         FROM units u
         JOIN categories c ON c.id = u.category_id
         LEFT JOIN owners o ON o.id = u.owner_id
         ORDER BY c.sort_order, u.block, u.sort_order, u.code",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Unit {
            id: r.get(0)?,
            code: r.get(1)?,
            block: r.get(2)?,
            category_id: r.get(3)?,
            category_name: r.get(4)?,
            category_color: r.get(5)?,
            owner_id: r.get(6)?,
            owner_name: r.get(7)?,
            active: r.get(8)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn find_by_code(conn: &Connection, code: &str) -> AppResult<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM units WHERE lower(code) = lower(?1)",
            [code.trim()],
            |r| r.get(0),
        )
        .optional()?)
}

fn validate(
    conn: &Connection,
    input: &UnitInput,
    except: Option<i64>,
) -> AppResult<(String, String)> {
    let code = input.code.trim().to_string();
    if code.is_empty() {
        return Err(AppError::Validation(
            "Le code du logement est obligatoire".into(),
        ));
    }
    if let Some(id) = find_by_code(conn, &code)?
        && Some(id) != except
    {
        return Err(AppError::Validation(format!(
            "Le logement {code} existe déjà"
        )));
    }
    let block = match input.block.trim() {
        "" => derive_block(&code),
        b => b.to_string(),
    };
    Ok((code, block))
}

pub fn create(conn: &Connection, input: &UnitInput) -> AppResult<i64> {
    let (code, block) = validate(conn, input, None)?;
    conn.execute(
        "INSERT INTO units(code, block, category_id, owner_id, active, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, (SELECT coalesce(max(sort_order), -1) + 1 FROM units))",
        params![code, block, input.category_id, input.owner_id, input.active],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: &UnitInput) -> AppResult<()> {
    let (code, block) = validate(conn, input, Some(id))?;
    conn.execute(
        "UPDATE units SET code = ?1, block = ?2, category_id = ?3, owner_id = ?4, active = ?5 WHERE id = ?6",
        params![code, block, input.category_id, input.owner_id, input.active, id],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let paid: i64 = conn.query_row(
        "SELECT count(*) FROM payments WHERE unit_id = ?1",
        [id],
        |r| r.get(0),
    )?;
    if paid > 0 {
        return Err(AppError::Validation(
            "Ce logement a des paiements enregistrés : désactivez-le au lieu de le supprimer"
                .into(),
        ));
    }
    conn.execute("DELETE FROM unit_fee_overrides WHERE unit_id = ?1", [id])?;
    conn.execute("DELETE FROM units WHERE id = ?1", [id])?;
    Ok(())
}

/// Creates or updates units from pasted rows, in one transaction. Existing codes are updated
/// (owner/category only when given). Unknown categories are created. A new unit without a
/// category fails the whole import.
pub fn import(conn: &Connection, rows: &[PasteRow]) -> AppResult<ImportSummary> {
    let tx = conn.unchecked_transaction()?;
    let mut s = ImportSummary::default();
    for row in rows {
        let category_id = match row.category.trim() {
            "" => None,
            name => Some(match categories::find_by_name(&tx, name)? {
                Some(id) => id,
                None => {
                    s.categories_created += 1;
                    let color = categories::next_palette_color(&tx)?;
                    categories::create(&tx, name, &color)?
                }
            }),
        };
        let owner_id = match row.owner.trim() {
            "" => None,
            name => {
                let (id, created) = owners::find_or_create_tracked(&tx, name)?;
                s.owners_created += usize::from(created);
                Some(id)
            }
        };
        match find_by_code(&tx, &row.code)? {
            Some(id) => {
                tx.execute(
                    "UPDATE units SET category_id = coalesce(?1, category_id),
                                      owner_id = coalesce(?2, owner_id) WHERE id = ?3",
                    params![category_id, owner_id, id],
                )?;
                s.units_updated += 1;
            }
            None => {
                let Some(category_id) = category_id else {
                    return Err(AppError::Validation(format!(
                        "Ligne {} : indiquez la catégorie du nouveau logement {}",
                        row.line, row.code
                    )));
                };
                create(
                    &tx,
                    &UnitInput {
                        code: row.code.clone(),
                        block: String::new(),
                        category_id,
                        owner_id,
                        active: true,
                    },
                )?;
                s.units_created += 1;
            }
        }
    }
    tx.commit()?;
    Ok(s)
}
