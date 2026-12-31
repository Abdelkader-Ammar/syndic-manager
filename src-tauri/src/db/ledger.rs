//! Read models: what is due, paid and owed per unit, owner and year. All money in millimes.
//! Everything is derived from one matrix (units × fiscal years); residences are small.

use super::expenses::{self, ToPay, TypeTotal};
use super::{AppResult, bank, years};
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
    group_by_block: bool,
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
        "SELECT u.id, u.code, u.block, u.category_id, c.name, c.color, u.owner_id, o.full_name, u.active, c.group_by_block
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
                group_by_block: r.get(9)?,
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
    pub group_by_block: bool,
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
                group_by_block: u.group_by_block,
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
    pub spent: i64,
    /// Money in the bank on 1 January and at the end of the year (now, for the current year).
    /// `None` before the first balance given by the bank.
    pub opening: Option<i64>,
    pub balance: Option<i64>,
    pub units_paid: usize,
    pub units_partial: usize,
    pub units_unpaid: usize,
    pub units_exempt: usize,
}

pub fn year_summary(conn: &Connection, year: i32) -> AppResult<YearSummary> {
    let balances = unit_balances(conn, year)?;
    let count = |s: Status| balances.iter().filter(|b| b.status == s).count();
    Ok(YearSummary {
        year,
        due: balances.iter().map(|b| b.due).sum(),
        collected: balances.iter().map(|b| b.paid).sum(),
        outstanding: balances.iter().map(|b| b.remaining).sum(),
        arrears: balances.iter().map(|b| b.arrears).sum(),
        spent: expenses::total(conn, year)?,
        opening: years::opening(conn, year)?,
        balance: bank::balance(conn, &format!("{year}-12-31"))?,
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
    pub block: String,
    pub owner_name: Option<String>,
    pub category_name: String,
    pub category_color: String,
    pub group_by_block: bool,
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
            block: u.block.clone(),
            owner_name: u.owner_name.clone(),
            category_name: u.category_name.clone(),
            category_color: u.category_color.clone(),
            group_by_block: u.group_by_block,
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryProgress {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub units: usize,
    pub due: i64,
    pub collected: i64,
    pub remaining: i64,
    /// Units still owing something this year (unpaid or partial).
    pub unpaid: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Movement {
    /// Money coming in (a payment) or going out (an expense).
    pub incoming: bool,
    /// Payer, or type of expense.
    pub label: Option<String>,
    /// Unit code, or note of the expense.
    pub detail: Option<String>,
    pub amount: i64,
    pub date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowUp {
    pub unit_id: i64,
    pub code: String,
    pub owner_name: Option<String>,
    pub remaining: i64,
    pub arrears: i64,
}

/// Everything the Aperçu page and the reports show for one fiscal year.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub summary: YearSummary,
    /// Collected per calendar month (January first). Payments made before the year count in
    /// January, after it in December.
    pub monthly: Vec<i64>,
    /// Spent per month, by the month each expense is for.
    pub spent_monthly: Vec<i64>,
    pub categories: Vec<CategoryProgress>,
    /// In the order chosen by the user.
    pub expense_types: Vec<TypeTotal>,
    /// Latest payments and expenses together.
    pub recent: Vec<Movement>,
    /// Expected expenses not recorded yet, up to this month.
    pub to_pay: Vec<ToPay>,
    /// Largest amounts owed (this year + earlier years), at most `FOLLOW_UP_LIMIT`.
    pub to_follow: Vec<FollowUp>,
    pub to_follow_count: usize,
}

const RECENT_LIMIT: i64 = 11;
const FOLLOW_UP_LIMIT: usize = 6;

fn monthly(conn: &Connection, year: i32) -> AppResult<Vec<i64>> {
    let mut out = vec![0i64; 12];
    let mut stmt = conn.prepare(
        "SELECT paid_on, amount FROM payments WHERE voided_at IS NULL AND fiscal_year = ?1",
    )?;
    for r in stmt.query_map([year], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })? {
        let (date, amount) = r?;
        let y: i32 = date.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(year);
        let m: usize = date.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
        let index = match y.cmp(&year) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Greater => 11,
            std::cmp::Ordering::Equal => m.clamp(1, 12) - 1,
        };
        out[index] += amount;
    }
    Ok(out)
}

pub fn overview(conn: &Connection, year: i32, today: &str) -> AppResult<Overview> {
    let summary = year_summary(conn, year)?;
    let spending = expenses::year(conn, year, today)?;
    let balances = unit_balances(conn, year)?;

    let mut categories: Vec<CategoryProgress> = vec![];
    for b in &balances {
        let i = match categories.iter().position(|c| c.id == b.category_id) {
            Some(i) => i,
            None => {
                categories.push(CategoryProgress {
                    id: b.category_id,
                    name: b.category_name.clone(),
                    color: b.category_color.clone(),
                    units: 0,
                    due: 0,
                    collected: 0,
                    remaining: 0,
                    unpaid: 0,
                });
                categories.len() - 1
            }
        };
        let c = &mut categories[i];
        c.units += 1;
        c.due += b.due;
        c.collected += b.paid;
        c.remaining += b.remaining;
        if matches!(b.status, Status::Unpaid | Status::Partial) {
            c.unpaid += 1;
        }
    }

    let mut owing: Vec<FollowUp> = balances
        .iter()
        .filter(|b| b.remaining + b.arrears > 0)
        .map(|b| FollowUp {
            unit_id: b.unit_id,
            code: b.code.clone(),
            owner_name: b.owner_name.clone(),
            remaining: b.remaining,
            arrears: b.arrears,
        })
        .collect();
    owing.sort_by_key(|f| std::cmp::Reverse(f.remaining + f.arrears));
    let to_follow_count = owing.len();
    owing.truncate(FOLLOW_UP_LIMIT);

    let mut stmt = conn.prepare(
        "SELECT 1, p.payer_name, u.code, p.amount, p.paid_on AS day, p.created_at AS at
         FROM payments p JOIN units u ON u.id = p.unit_id
         WHERE p.voided_at IS NULL AND p.fiscal_year = ?1
         UNION ALL
         SELECT 0, t.name, e.note, e.amount, e.paid_on, e.created_at
         FROM expenses e JOIN expense_types t ON t.id = e.type_id
         WHERE e.fiscal_year = ?1
         ORDER BY day DESC, at DESC LIMIT ?2",
    )?;
    let recent = stmt
        .query_map(rusqlite::params![year, RECENT_LIMIT], |r| {
            Ok(Movement {
                incoming: r.get(0)?,
                label: r.get(1)?,
                detail: r.get(2)?,
                amount: r.get(3)?,
                date: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Overview {
        summary,
        monthly: monthly(conn, year)?,
        spent_monthly: spending.monthly,
        categories,
        expense_types: spending.by_type,
        recent,
        to_pay: spending.to_pay.into_iter().filter(|p| p.due).collect(),
        to_follow: owing,
        to_follow_count,
    })
}
