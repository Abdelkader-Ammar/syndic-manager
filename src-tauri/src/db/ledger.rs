//! Read models: what is due, paid and owed per unit, owner and year. All money in millimes.
//! Everything is derived from one matrix (units × fiscal years); residences are small.

use super::AppResult;
use crate::domain::dues::{Status, status};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

struct UnitInfo {
    id: i64,
    code: String,
    block: String,
    category_id: i64,
    category_name: String,
    category_color: String,
    owner_id: Option<i64>,
    owner_name: Option<String>,
    active: bool,
}

#[derive(Default, Clone)]
struct Cell {
    due: i64,
    paid: i64,
    dates: Vec<String>,
}

struct Matrix {
    years: Vec<i32>,
    units: Vec<UnitInfo>,
    cells: HashMap<(i64, i32), Cell>,
}

impl Matrix {
    fn cell(&self, unit: i64, year: i32) -> Cell {
        self.cells.get(&(unit, year)).cloned().unwrap_or_default()
    }

    fn arrears(&self, unit: i64, before: i32) -> i64 {
        self.years
            .iter()
            .filter(|y| **y < before)
            .map(|y| {
                let c = self.cell(unit, *y);
                (c.due - c.paid).max(0)
            })
            .sum()
    }
}

fn matrix(conn: &Connection) -> AppResult<Matrix> {
    let mut stmt = conn.prepare("SELECT year FROM fiscal_years ORDER BY year")?;
    let years = stmt
        .query_map([], |r| r.get(0))?
        .collect::<Result<Vec<i32>, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT u.id, u.code, u.block, u.category_id, c.name, c.color, u.owner_id, o.full_name, u.active
         FROM units u JOIN categories c ON c.id = u.category_id LEFT JOIN owners o ON o.id = u.owner_id
         ORDER BY c.sort_order, u.block, u.sort_order, u.code",
    )?;
    let units = stmt
        .query_map([], |r| {
            Ok(UnitInfo {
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
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut cells: HashMap<(i64, i32), Cell> = HashMap::new();
    // Due: override, else category fee; inactive units owe nothing.
    let mut stmt = conn.prepare(
        "SELECT u.id, y.year,
                CASE WHEN u.active = 0 THEN 0 ELSE coalesce(ov.amount, f.amount, 0) END
         FROM units u CROSS JOIN fiscal_years y
         LEFT JOIN unit_fee_overrides ov ON ov.unit_id = u.id AND ov.year = y.year
         LEFT JOIN year_fees f ON f.category_id = u.category_id AND f.year = y.year",
    )?;
    for r in stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i32>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })? {
        let (u, y, due) = r?;
        cells.entry((u, y)).or_default().due = due;
    }
    let mut stmt = conn.prepare(
        "SELECT unit_id, fiscal_year, amount, paid_on FROM payments WHERE voided_at IS NULL ORDER BY paid_on, id",
    )?;
    for r in stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i32>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, String>(3)?,
        ))
    })? {
        let (u, y, amount, date) = r?;
        let c = cells.entry((u, y)).or_default();
        c.paid += amount;
        c.dates.push(date);
    }
    Ok(Matrix {
        years,
        units,
        cells,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitBalance {
    pub unit_id: i64,
    pub code: String,
    pub block: String,
    pub category_id: i64,
    pub category_name: String,
    pub category_color: String,
    pub owner_id: Option<i64>,
    pub owner_name: Option<String>,
    pub active: bool,
    pub due: i64,
    pub paid: i64,
    pub remaining: i64,
    pub surplus: i64,
    pub status: Status,
    pub arrears: i64,
    pub last_paid_on: Option<String>,
}

pub fn unit_balances(conn: &Connection, year: i32) -> AppResult<Vec<UnitBalance>> {
    let m = matrix(conn)?;
    Ok(m.units
        .iter()
        .map(|u| {
            let c = m.cell(u.id, year);
            UnitBalance {
                unit_id: u.id,
                code: u.code.clone(),
                block: u.block.clone(),
                category_id: u.category_id,
                category_name: u.category_name.clone(),
                category_color: u.category_color.clone(),
                owner_id: u.owner_id,
                owner_name: u.owner_name.clone(),
                active: u.active,
                due: c.due,
                paid: c.paid,
                remaining: (c.due - c.paid).max(0),
                surplus: (c.paid - c.due).max(0),
                status: status(c.due, c.paid),
                arrears: m.arrears(u.id, year),
                last_paid_on: c.dates.last().cloned(),
            }
        })
        .collect())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerSummary {
    pub owner_id: i64,
    pub full_name: String,
    pub units: Vec<String>,
    pub due: i64,
    pub paid: i64,
    pub remaining: i64,
    pub status: Status,
    pub arrears: i64,
}

pub fn owner_summaries(conn: &Connection, year: i32) -> AppResult<Vec<OwnerSummary>> {
    let mut out: Vec<OwnerSummary> = vec![];
    for b in unit_balances(conn, year)? {
        let (Some(id), Some(name)) = (b.owner_id, b.owner_name) else {
            continue;
        };
        let entry = match out.iter_mut().find(|o| o.owner_id == id) {
            Some(e) => e,
            None => {
                out.push(OwnerSummary {
                    owner_id: id,
                    full_name: name,
                    units: vec![],
                    due: 0,
                    paid: 0,
                    remaining: 0,
                    status: Status::Exempt,
                    arrears: 0,
                });
                out.last_mut().expect("just pushed")
            }
        };
        entry.units.push(b.code);
        entry.due += b.due;
        entry.paid += b.paid;
        entry.remaining += b.remaining;
        entry.arrears += b.arrears;
    }
    for o in &mut out {
        o.status = status(o.due, o.paid);
    }
    out.sort_by_key(|o| o.full_name.to_lowercase());
    Ok(out)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YearSummary {
    pub year: i32,
    pub due: i64,
    pub collected: i64,
    pub outstanding: i64,
    pub arrears: i64,
    /// Opening balance of the first year + every payment up to this year (expenses: later module).
    pub balance: i64,
    pub units_paid: usize,
    pub units_partial: usize,
    pub units_unpaid: usize,
    pub units_exempt: usize,
}

pub fn year_summary(conn: &Connection, year: i32) -> AppResult<YearSummary> {
    let balances = unit_balances(conn, year)?;
    let count = |s: Status| balances.iter().filter(|b| b.status == s).count();
    let opening: i64 = conn
        .query_row(
            "SELECT opening_balance FROM fiscal_years ORDER BY year LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let collected_to_date: i64 = conn.query_row(
        "SELECT coalesce(sum(amount), 0) FROM payments WHERE voided_at IS NULL AND fiscal_year <= ?1",
        [year],
        |r| r.get(0),
    )?;
    Ok(YearSummary {
        year,
        due: balances.iter().map(|b| b.due).sum(),
        collected: balances.iter().map(|b| b.paid).sum(),
        outstanding: balances.iter().map(|b| b.remaining).sum(),
        arrears: balances.iter().map(|b| b.arrears).sum(),
        balance: opening + collected_to_date,
        units_paid: count(Status::Paid),
        units_partial: count(Status::Partial),
        units_unpaid: count(Status::Unpaid),
        units_exempt: count(Status::Exempt),
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryCell {
    pub year: i32,
    pub due: i64,
    pub paid: i64,
    pub status: Status,
    pub dates: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryRow {
    pub unit_id: i64,
    pub code: String,
    pub owner_name: Option<String>,
    pub category_color: String,
    pub cells: Vec<HistoryCell>,
}

#[derive(Debug, Serialize)]
pub struct History {
    pub years: Vec<i32>,
    pub rows: Vec<HistoryRow>,
}

/// Every unit × every fiscal year (oldest first): what was due, paid, when, and the status.
pub fn history(conn: &Connection) -> AppResult<History> {
    let m = matrix(conn)?;
    let rows = m
        .units
        .iter()
        .map(|u| HistoryRow {
            unit_id: u.id,
            code: u.code.clone(),
            owner_name: u.owner_name.clone(),
            category_color: u.category_color.clone(),
            cells: m
                .years
                .iter()
                .map(|y| {
                    let c = m.cell(u.id, *y);
                    HistoryCell {
                        year: *y,
                        due: c.due,
                        paid: c.paid,
                        status: status(c.due, c.paid),
                        dates: c.dates,
                    }
                })
                .collect(),
        })
        .collect();
    Ok(History {
        years: m.years,
        rows,
    })
}
