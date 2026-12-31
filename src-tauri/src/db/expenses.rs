//! Expenses: their types (salary, bill, other), what is still to pay, and the year's figures.
//! Unlike payments, an expense has no receipt number: a mistake is simply deleted.

use super::payments::{blank_to_none, valid_date};
use super::{AppResult, now_iso, savepoint};
use crate::domain::expenses::{expected, is_high, month_index};
use crate::error::AppError;
use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Salary,
    Bill,
    Other,
}

impl Kind {
    fn code(self) -> &'static str {
        match self {
            Kind::Salary => "salary",
            Kind::Bill => "bill",
            Kind::Other => "other",
        }
    }
    fn from_code(code: &str) -> Self {
        match code {
            "salary" => Kind::Salary,
            "bill" => Kind::Bill,
            _ => Kind::Other,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeInput {
    pub name: String,
    pub kind: Kind,
    pub color: String,
    /// Months between two payments, 0 = occasional.
    pub every: i64,
    /// Usual amount in millimes, proposed when paying.
    pub amount: Option<i64>,
    /// First month a payment is expected, YYYY-MM.
    pub starts_on: String,
    pub active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseType {
    pub id: i64,
    pub name: String,
    pub kind: Kind,
    pub color: String,
    pub every: i64,
    pub amount: Option<i64>,
    pub starts_on: String,
    pub active: bool,
    /// Expenses recorded with this type, in every year.
    pub used: i64,
}

pub fn list_types(conn: &Connection) -> AppResult<Vec<ExpenseType>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.kind, t.color, t.every, t.amount, t.starts_on, t.active,
                (SELECT count(*) FROM expenses e WHERE e.type_id = t.id)
         FROM expense_types t ORDER BY t.sort_order, t.id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ExpenseType {
            id: r.get(0)?,
            name: r.get(1)?,
            kind: Kind::from_code(&r.get::<_, String>(2)?),
            color: r.get(3)?,
            every: r.get(4)?,
            amount: r.get(5)?,
            starts_on: r.get(6)?,
            active: r.get(7)?,
            used: r.get(8)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// `2026-03` as a [`month_index`].
fn parse_month(s: &str) -> Option<i64> {
    let (y, m) = s.split_once('-')?;
    let (y, m) = (y.parse::<i32>().ok()?, m.parse::<u32>().ok()?);
    ((1990..=2100).contains(&y) && (1..=12).contains(&m)).then(|| month_index(y, m))
}

/// Checks the input and returns the cleaned name.
fn validate_type(conn: &Connection, input: &TypeInput, except: Option<i64>) -> AppResult<String> {
    let name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(AppError::validation("expense.name_required", &[]));
    }
    let taken: bool = conn.query_row(
        "SELECT count(*) > 0 FROM expense_types WHERE lower(name) = lower(?1) AND id IS NOT ?2",
        params![name, except],
        |r| r.get(0),
    )?;
    if taken {
        return Err(AppError::validation("expense.exists", &[("name", &name)]));
    }
    if input.amount.is_some_and(|a| a <= 0) {
        return Err(AppError::validation("payment.amount_positive", &[]));
    }
    if !(0..=12).contains(&input.every) || parse_month(&input.starts_on).is_none() {
        return Err(AppError::validation("payment.invalid_date", &[]));
    }
    Ok(name)
}

/// Creates several types at once, or none.
pub fn create_types(conn: &Connection, inputs: &[TypeInput]) -> AppResult<()> {
    savepoint(conn, || {
        for input in inputs {
            let name = validate_type(conn, input, None)?;
            conn.execute(
                "INSERT INTO expense_types(name, kind, color, every, amount, starts_on, active, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, (SELECT coalesce(max(sort_order), -1) + 1 FROM expense_types))",
                params![
                    name,
                    input.kind.code(),
                    input.color,
                    input.every,
                    input.amount,
                    input.starts_on,
                    input.active
                ],
            )?;
        }
        Ok(())
    })
}

pub fn update_type(conn: &Connection, id: i64, input: &TypeInput) -> AppResult<()> {
    let name = validate_type(conn, input, Some(id))?;
    conn.execute(
        "UPDATE expense_types SET name = ?1, kind = ?2, color = ?3, every = ?4, amount = ?5, starts_on = ?6, active = ?7
         WHERE id = ?8",
        params![
            name,
            input.kind.code(),
            input.color,
            input.every,
            input.amount,
            input.starts_on,
            input.active,
            id
        ],
    )?;
    Ok(())
}

/// Puts the types in the order of `ids`. Every list of expenses follows it.
pub fn reorder_types(conn: &Connection, ids: &[i64]) -> AppResult<()> {
    savepoint(conn, || {
        for (i, id) in ids.iter().enumerate() {
            conn.execute(
                "UPDATE expense_types SET sort_order = ?1 WHERE id = ?2 AND sort_order <> ?1",
                params![i as i64, id],
            )?;
        }
        Ok(())
    })
}

/// A type with expenses stays: it can be made inactive instead.
pub fn delete_type(conn: &Connection, id: i64) -> AppResult<()> {
    let used: bool = conn.query_row(
        "SELECT count(*) > 0 FROM expenses WHERE type_id = ?1",
        [id],
        |r| r.get(0),
    )?;
    if used {
        return Err(AppError::validation("expense.type_in_use", &[]));
    }
    conn.execute("DELETE FROM expense_types WHERE id = ?1", [id])?;
    Ok(())
}

// ---------------------------------------------------------------- expenses

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseInput {
    pub type_id: i64,
    pub fiscal_year: i32,
    /// Month the expense is for (1–12): a December salary paid in January counts in December.
    pub month: u32,
    /// Millimes, > 0.
    pub amount: i64,
    /// YYYY-MM-DD
    pub paid_on: String,
    pub method: String,
    pub reference: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: i64,
    pub type_id: i64,
    pub type_name: String,
    pub color: String,
    pub fiscal_year: i32,
    pub month: u32,
    pub amount: i64,
    pub paid_on: String,
    pub method: String,
    pub reference: Option<String>,
    pub note: Option<String>,
    /// PC the expense was recorded on, in a shared residence.
    pub recorded_by: Option<String>,
    /// A bill unusually high next to the ones before.
    pub high: bool,
}

const SELECT: &str = "SELECT e.id, e.type_id, t.name, t.color, e.fiscal_year, e.month, e.amount, e.paid_on, e.method,
                             e.reference, e.note, e.recorded_by
                      FROM expenses e JOIN expense_types t ON t.id = e.type_id";

fn row(r: &Row) -> rusqlite::Result<Expense> {
    Ok(Expense {
        id: r.get(0)?,
        type_id: r.get(1)?,
        type_name: r.get(2)?,
        color: r.get(3)?,
        fiscal_year: r.get(4)?,
        month: r.get(5)?,
        amount: r.get(6)?,
        paid_on: r.get(7)?,
        method: r.get(8)?,
        reference: r.get(9)?,
        note: r.get(10)?,
        recorded_by: r.get(11)?,
        high: false,
    })
}

fn validate(conn: &Connection, input: &ExpenseInput) -> AppResult<()> {
    if input.amount <= 0 {
        return Err(AppError::validation("payment.amount_positive", &[]));
    }
    if !valid_date(input.paid_on.trim()) || !(1..=12).contains(&input.month) {
        return Err(AppError::validation("payment.invalid_date", &[]));
    }
    let (year_exists, type_exists): (bool, bool) = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM fiscal_years WHERE year = ?1), EXISTS(SELECT 1 FROM expense_types WHERE id = ?2)",
        params![input.fiscal_year, input.type_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if !year_exists {
        return Err(AppError::validation(
            "payment.unknown_year",
            &[("year", &input.fiscal_year.to_string())],
        ));
    }
    if !type_exists {
        return Err(AppError::validation("expense.unknown_type", &[]));
    }
    Ok(())
}

pub fn create(conn: &Connection, input: &ExpenseInput) -> AppResult<i64> {
    validate(conn, input)?;
    conn.execute(
        "INSERT INTO expenses(type_id, fiscal_year, month, amount, paid_on, method, reference, note,
                              created_at, updated_at, recorded_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, (SELECT device_name FROM sync_state))",
        params![
            input.type_id,
            input.fiscal_year,
            input.month,
            input.amount,
            input.paid_on.trim(),
            input.method.trim(),
            blank_to_none(&input.reference),
            blank_to_none(&input.note),
            now_iso()
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: &ExpenseInput) -> AppResult<()> {
    validate(conn, input)?;
    conn.execute(
        "UPDATE expenses SET type_id = ?1, fiscal_year = ?2, month = ?3, amount = ?4, paid_on = ?5, method = ?6,
                             reference = ?7, note = ?8, updated_at = ?9
         WHERE id = ?10",
        params![
            input.type_id,
            input.fiscal_year,
            input.month,
            input.amount,
            input.paid_on.trim(),
            input.method.trim(),
            blank_to_none(&input.reference),
            blank_to_none(&input.note),
            now_iso(),
            id
        ],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("DELETE FROM expenses WHERE id = ?1", [id])?;
    Ok(())
}

// ---------------------------------------------------------------- the year

/// An expected expense nobody has recorded yet.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToPay {
    pub type_id: i64,
    pub name: String,
    pub color: String,
    pub month: u32,
    pub amount: Option<i64>,
    /// How this type was paid last time.
    pub method: Option<String>,
    /// The month has come (a later one is only planned).
    pub due: bool,
}

/// The latest bills of one type, oldest first.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BillHistory {
    pub type_id: i64,
    pub name: String,
    pub color: String,
    pub bills: Vec<Bill>,
}

#[derive(Debug, Serialize)]
pub struct Bill {
    pub year: i32,
    pub month: u32,
    pub amount: i64,
    pub high: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeTotal {
    pub name: String,
    pub color: String,
    pub total: i64,
    /// January first.
    #[serde(skip)]
    pub monthly: [i64; 12],
}

/// Everything the Dépenses page and its report show for one fiscal year.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YearExpenses {
    pub total: i64,
    /// Average over the months that have expenses, in whole dinars.
    pub average: i64,
    /// January first, by the month each expense is for.
    pub monthly: Vec<i64>,
    /// In the order chosen by the user, like every list by type.
    pub by_type: Vec<TypeTotal>,
    pub to_pay: Vec<ToPay>,
    /// Latest month first.
    pub expenses: Vec<Expense>,
    pub bills: Vec<BillHistory>,
}

const BILLS_SHOWN: usize = 6;

/// Expected expenses of the year with nothing recorded for their period, January first.
fn to_pay(
    conn: &Connection,
    types: &[ExpenseType],
    year: i32,
    today: &str,
) -> AppResult<Vec<ToPay>> {
    let now = today.get(0..7).and_then(parse_month).unwrap_or(i64::MAX);
    let mut paid = conn.prepare(
        "SELECT EXISTS(SELECT 1 FROM expenses WHERE type_id = ?1 AND fiscal_year * 12 + month - 1 >= ?2
                                                AND fiscal_year * 12 + month - 1 < ?3)",
    )?;
    let mut out = vec![];
    for month in 1..=12 {
        for t in types.iter().filter(|t| t.active) {
            let start = parse_month(&t.starts_on).unwrap_or(i64::MAX);
            let Some(period) = expected(start, t.every, month_index(year, month)) else {
                continue;
            };
            if paid.query_row(params![t.id, period.start, period.end], |r| r.get(0))? {
                continue;
            }
            let method = conn
                .prepare_cached(
                    "SELECT method FROM expenses WHERE type_id = ?1 ORDER BY paid_on DESC, id DESC LIMIT 1",
                )?
                .query_map([t.id], |r| r.get(0))?
                .next()
                .transpose()?;
            out.push(ToPay {
                type_id: t.id,
                name: t.name.clone(),
                color: t.color.clone(),
                month,
                amount: t.amount,
                method,
                due: month_index(year, month) <= now,
            });
        }
    }
    Ok(out)
}

pub fn total(conn: &Connection, year: i32) -> AppResult<i64> {
    Ok(conn.query_row(
        "SELECT coalesce(sum(amount), 0) FROM expenses WHERE fiscal_year = ?1",
        [year],
        |r| r.get(0),
    )?)
}

/// `today` is YYYY-MM-DD.
pub fn year(conn: &Connection, year: i32, today: &str) -> AppResult<YearExpenses> {
    let types = list_types(conn)?;
    let mut expenses: Vec<Expense> = conn
        .prepare(&format!(
            "{SELECT} WHERE e.fiscal_year = ?1 ORDER BY e.month DESC, t.sort_order, t.id, e.paid_on DESC, e.id DESC"
        ))?
        .query_map([year], row)?
        .collect::<Result<_, _>>()?;

    let mut monthly = vec![0i64; 12];
    let mut by_type: Vec<TypeTotal> = vec![];
    for e in &expenses {
        let m = e.month as usize - 1;
        monthly[m] += e.amount;
        let i = match by_type.iter().position(|t| t.name == e.type_name) {
            Some(i) => i,
            None => {
                by_type.push(TypeTotal {
                    name: e.type_name.clone(),
                    color: e.color.clone(),
                    total: 0,
                    monthly: [0; 12],
                });
                by_type.len() - 1
            }
        };
        by_type[i].total += e.amount;
        by_type[i].monthly[m] += e.amount;
    }
    by_type.sort_by_key(|t| types.iter().position(|x| x.name == t.name));

    let mut bills = vec![];
    for t in types.iter().filter(|t| t.kind == Kind::Bill) {
        let mut all: Vec<(i64, Bill)> = conn
            .prepare_cached(
                "SELECT id, fiscal_year, month, amount FROM expenses WHERE type_id = ?1 AND fiscal_year <= ?2
                 ORDER BY fiscal_year, month, id",
            )?
            .query_map([t.id, i64::from(year)], |r| {
                Ok((
                    r.get(0)?,
                    Bill {
                        year: r.get(1)?,
                        month: r.get(2)?,
                        amount: r.get(3)?,
                        high: false,
                    },
                ))
            })?
            .collect::<Result<_, _>>()?;
        let amounts: Vec<i64> = all.iter().map(|(_, b)| b.amount).collect();
        for (i, (id, bill)) in all.iter_mut().enumerate() {
            bill.high = is_high(bill.amount, &amounts[..i]);
            if let Some(e) = expenses.iter_mut().find(|e| e.id == *id) {
                e.high = bill.high;
            }
        }
        if !all.is_empty() {
            let skip = all.len().saturating_sub(BILLS_SHOWN);
            bills.push(BillHistory {
                type_id: t.id,
                name: t.name.clone(),
                color: t.color.clone(),
                bills: all.into_iter().skip(skip).map(|(_, b)| b).collect(),
            });
        }
    }

    let total: i64 = monthly.iter().sum();
    let months = monthly.iter().filter(|m| **m > 0).count() as i64;
    Ok(YearExpenses {
        total,
        average: total.checked_div(months).unwrap_or(0) / 1000 * 1000,
        monthly,
        by_type,
        to_pay: to_pay(conn, &types, year, today)?,
        expenses,
        bills,
    })
}
