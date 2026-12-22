//! Import from the old Python app's `syndic_data.db` (spec §8).
//!
//! `inspect` builds a report without writing anything; `apply` writes everything in one
//! transaction into an empty residence and checks the per-year totals before committing.
//! The user's file is never opened directly: callers copy it with [`copy_to_temp`] first.

use crate::db::{AppResult, categories, now_iso, owners, units};
use crate::domain::units::normalize_name;
use crate::error::{AppError, msg};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

const NOT_LEGACY: &str = "import.not_legacy";
const NOT_EMPTY: &str = "import.not_empty";

/// Category colours used by the old app, reused when the names match.
const OLD_COLORS: &[(&str, &str)] = &[
    ("VILLAS ISOLEES", "#006E2E"),
    ("VILLAS JUMELEES", "#8E44AD"),
    ("LOGEMENT COLLECTIF", "#D35400"),
    ("LOGEMENT SEMI COLLECTIF", "#C0392B"),
    ("LOCAL COMMERCIAL", "#7F8C8D"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct YearTotal {
    pub year: i32,
    pub count: usize,
    /// Millimes.
    pub total: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerGroup {
    pub name: String,
    pub units: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryPreview {
    pub name: String,
    pub color: String,
    pub unit_count: usize,
    /// Fee suggested from the old `fee_villa` / `fee_apartment` settings, in millimes.
    pub proposed_fee: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyReport {
    pub community_name: String,
    pub unit_count: usize,
    pub owners: Vec<OwnerGroup>,
    pub categories: Vec<CategoryPreview>,
    /// Payments that will be imported, grouped by the year of their date.
    pub dates_by_year: Vec<YearTotal>,
    /// Fiscal year every group goes to unless the user says otherwise: the most frequent payment
    /// year. The old app kept one year per file, so payments dated the year before are usually
    /// paid in advance (e.g. December 2025 for 2026).
    pub proposed_year: i32,
    /// Sum of every payment in the old database, in millimes.
    pub legacy_total: i64,
    /// Part of `legacy_total` that will not be imported (see warnings).
    pub excluded_total: i64,
    pub warnings: Vec<String>,
    /// Set when the import cannot run; the UI shows it instead of the import button.
    pub blocking: Option<String>,
}

/// The fiscal year chosen for the payments dated in `date_year`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YearChoice {
    pub date_year: i32,
    pub fiscal_year: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeeChoice {
    pub category: String,
    pub year: i32,
    pub amount: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub units: usize,
    pub owners: usize,
    pub categories: usize,
    pub payments: usize,
    pub years: Vec<YearTotal>,
}

// ---------------------------------------------------------------- source access

/// Copies the legacy file (and its WAL, if any) to a fresh temp file so it is never modified.
pub fn copy_to_temp(path: &Path) -> AppResult<PathBuf> {
    let ts = time::OffsetDateTime::now_utc().unix_timestamp_nanos();
    let dest = std::env::temp_dir().join(format!("syndic-import-{ts}.db"));
    std::fs::copy(path, &dest)?;
    let wal = PathBuf::from(format!("{}-wal", path.display()));
    if wal.exists() {
        std::fs::copy(&wal, format!("{}-wal", dest.display()))?;
    }
    Ok(dest)
}

/// Removes a temp copy made by [`copy_to_temp`]. Best effort.
pub fn remove_temp(path: &Path) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(format!("{}-wal", path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", path.display()));
}

/// Opens a legacy database read-only and checks it has the old app's tables.
pub fn open_source(path: &Path) -> AppResult<Connection> {
    let not_legacy = || AppError::Validation(NOT_LEGACY.into());
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| not_legacy())?;
    let required: &[(&str, &[&str])] = &[
        (
            "residents",
            &["id", "house_number", "resident_name", "house_type"],
        ),
        (
            "payments",
            &[
                "id",
                "resident_id",
                "amount",
                "payment_date",
                "payment_method",
                "description",
                "invoice_number",
            ],
        ),
        ("settings", &["key", "value"]),
    ];
    for (table, cols) in required {
        let have = columns(&conn, table).map_err(|_| not_legacy())?;
        if cols.iter().any(|c| !have.iter().any(|h| h == c)) {
            return Err(not_legacy());
        }
    }
    Ok(conn)
}

fn columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT name FROM pragma_table_info(?1)")?;
    stmt.query_map([table], |r| r.get(0))?.collect()
}

struct Resident {
    id: i64,
    code: String,
    name: String,
    kind: String,
}

struct Payment {
    id: i64,
    resident_id: i64,
    amount: i64,
    date: String,
    method: String,
    note: Option<String>,
    invoice: Option<String>,
    created: Option<String>,
}

struct Source {
    residents: Vec<Resident>,
    payments: Vec<Payment>,
    settings: HashMap<String, String>,
}

fn read_source(src: &Connection) -> AppResult<Source> {
    let mut stmt = src.prepare(
        "SELECT id, trim(house_number), trim(resident_name), trim(house_type) FROM residents ORDER BY id",
    )?;
    let residents = stmt
        .query_map([], |r| {
            Ok(Resident {
                id: r.get(0)?,
                code: r.get(1)?,
                name: r.get(2)?,
                kind: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let created = if columns(src, "payments")?
        .iter()
        .any(|c| c == "created_date")
    {
        "created_date"
    } else {
        "NULL"
    };
    let sql = format!(
        "SELECT id, resident_id, CAST(amount AS REAL), CAST(payment_date AS TEXT), payment_method,
                description, invoice_number, {created}
         FROM payments ORDER BY id"
    );
    let mut stmt = src.prepare(&sql)?;
    let payments = stmt
        .query_map([], |r| {
            Ok(Payment {
                id: r.get(0)?,
                resident_id: r.get(1)?,
                amount: to_millimes(r.get::<_, f64>(2)?),
                date: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                method: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                note: r
                    .get::<_, Option<String>>(5)?
                    .filter(|s| !s.trim().is_empty()),
                invoice: r
                    .get::<_, Option<String>>(6)?
                    .filter(|s| !s.trim().is_empty()),
                created: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = src.prepare("SELECT key, value FROM settings")?;
    let settings = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<HashMap<_, _>, _>>()?;
    Ok(Source {
        residents,
        payments,
        settings,
    })
}

// ---------------------------------------------------------------- pure helpers

fn to_millimes(amount: f64) -> i64 {
    (amount * 1000.0).round() as i64
}

/// `YYYY-MM-DD` (optionally followed by a time) or `DD/MM/YYYY` → ISO date and year.
fn parse_date(raw: &str) -> Option<(String, i32)> {
    let s = raw.trim();
    let (y, m, d): (i32, u8, u8) =
        if s.len() >= 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' {
            (
                s.get(0..4)?.parse().ok()?,
                s.get(5..7)?.parse().ok()?,
                s.get(8..10)?.parse().ok()?,
            )
        } else {
            let mut it = s.split('/');
            let d = it.next()?.trim().parse().ok()?;
            let m = it.next()?.trim().parse().ok()?;
            let y = it.next()?.trim().parse().ok()?;
            (y, m, d)
        };
    let date = time::Date::from_calendar_date(y, time::Month::try_from(m).ok()?, d).ok()?;
    Some((format!("{:04}-{:02}-{:02}", date.year(), m, d), date.year()))
}

fn map_method(raw: &str) -> String {
    let l = raw.to_lowercase();
    if l.contains("esp") {
        "Espèces".into()
    } else if l.contains("vir") {
        "Virement".into()
    } else if l.contains("vers") {
        "Versement".into()
    } else if l.contains("chèque") || l.contains("cheque") {
        "Chèque".into()
    } else if raw.trim().is_empty() {
        "Non précisé".into()
    } else {
        raw.trim().to_string()
    }
}

fn receipt_label(p: &Payment) -> String {
    p.invoice.clone().unwrap_or_else(|| format!("#{}", p.id))
}

fn current_year() -> i32 {
    time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .year()
}

/// A payment ready to be written.
struct Planned<'a> {
    source: &'a Payment,
    paid_on: String,
    year: i32,
}

struct Plan<'a> {
    payments: Vec<Planned<'a>>,
    warnings: Vec<String>,
    excluded_total: i64,
    legacy_total: i64,
}

fn plan(src: &Source) -> Plan<'_> {
    let known: std::collections::HashSet<i64> = src.residents.iter().map(|r| r.id).collect();
    let mut out = Plan {
        payments: vec![],
        warnings: vec![],
        excluded_total: 0,
        legacy_total: 0,
    };
    for p in &src.payments {
        out.legacy_total += p.amount;
        let label = receipt_label(p);
        if !known.contains(&p.resident_id) {
            out.excluded_total += p.amount;
            out.warnings.push(msg(
                "import.warn_orphan",
                &[("receipt", &label), ("amount", &p.amount.to_string())],
            ));
            continue;
        }
        if p.amount <= 0 {
            out.excluded_total += p.amount;
            out.warnings
                .push(msg("import.warn_non_positive", &[("receipt", &label)]));
            continue;
        }
        let (paid_on, year) = match parse_date(&p.date) {
            Some(d) => d,
            None => {
                let fallback = p
                    .created
                    .as_deref()
                    .and_then(parse_date)
                    .unwrap_or_else(|| (now_iso()[..10].to_string(), current_year()));
                out.warnings.push(msg(
                    "import.warn_bad_date",
                    &[
                        ("receipt", &label),
                        ("raw", p.date.trim()),
                        ("date", &fallback.0),
                    ],
                ));
                fallback
            }
        };
        out.payments.push(Planned {
            source: p,
            paid_on,
            year,
        });
    }
    out
}

/// Most frequent year among the payments (the later one on a tie); `fallback` when there are none.
fn main_year(planned: &[Planned], fallback: i32) -> i32 {
    by_date_year(planned)
        .iter()
        .max_by_key(|y| (y.count, y.year))
        .map(|y| y.year)
        .unwrap_or(fallback)
}

/// Fiscal year for each payment: the user's choice for its date year, else the file's main year.
fn fiscal_years(planned: &[Planned], choices: &[YearChoice]) -> AppResult<Vec<i32>> {
    for c in choices {
        if !(1990..=2100).contains(&c.fiscal_year) {
            return Err(AppError::validation(
                "import.bad_year",
                &[("year", &c.fiscal_year.to_string())],
            ));
        }
    }
    let default = main_year(planned, current_year());
    Ok(planned
        .iter()
        .map(|p| {
            choices
                .iter()
                .find(|c| c.date_year == p.year)
                .map_or(default, |c| c.fiscal_year)
        })
        .collect())
}

/// Count and total per year for `(year, amount)` pairs, oldest year first.
fn totals(items: impl IntoIterator<Item = (i32, i64)>) -> Vec<YearTotal> {
    let mut by_year: BTreeMap<i32, (usize, i64)> = BTreeMap::new();
    for (year, amount) in items {
        let e = by_year.entry(year).or_default();
        e.0 += 1;
        e.1 += amount;
    }
    by_year
        .into_iter()
        .map(|(year, (count, total))| YearTotal { year, count, total })
        .collect()
}

/// Payments grouped by the year of their date.
fn by_date_year(planned: &[Planned]) -> Vec<YearTotal> {
    totals(planned.iter().map(|p| (p.year, p.source.amount)))
}

fn proposed_fee(kind: &str, settings: &HashMap<String, String>) -> Option<i64> {
    let key = if normalize_name(kind).contains("villa") {
        "fee_villa"
    } else {
        "fee_apartment"
    };
    let v: f64 = settings.get(key)?.trim().replace(',', ".").parse().ok()?;
    (v >= 0.0).then(|| to_millimes(v))
}

fn category_previews(src: &Source) -> Vec<CategoryPreview> {
    let mut out: Vec<CategoryPreview> = vec![];
    for r in &src.residents {
        if let Some(c) = out
            .iter_mut()
            .find(|c| normalize_name(&c.name) == normalize_name(&r.kind))
        {
            c.unit_count += 1;
            continue;
        }
        let color = OLD_COLORS
            .iter()
            .find(|(n, _)| normalize_name(n) == normalize_name(&r.kind))
            .map(|(_, c)| c.to_string())
            .unwrap_or_else(|| {
                categories::PALETTE[out.len() % categories::PALETTE.len()].to_string()
            });
        out.push(CategoryPreview {
            name: r.kind.clone(),
            color,
            unit_count: 1,
            proposed_fee: proposed_fee(&r.kind, &src.settings),
        });
    }
    out
}

fn owner_groups(src: &Source) -> Vec<OwnerGroup> {
    let mut groups: Vec<(String, OwnerGroup)> = vec![];
    for r in &src.residents {
        let key = normalize_name(&r.name);
        if key.is_empty() {
            continue;
        }
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, g)) => g.units.push(r.code.clone()),
            None => groups.push((
                key,
                OwnerGroup {
                    name: r.name.split_whitespace().collect::<Vec<_>>().join(" "),
                    units: vec![r.code.clone()],
                },
            )),
        }
    }
    let mut out: Vec<OwnerGroup> = groups.into_iter().map(|(_, g)| g).collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

fn target_is_empty(target: &Connection) -> AppResult<bool> {
    let n: i64 = target.query_row(
        "SELECT (SELECT count(*) FROM units) + (SELECT count(*) FROM payments)",
        [],
        |r| r.get(0),
    )?;
    Ok(n == 0)
}

// ---------------------------------------------------------------- public API

pub fn inspect(src: &Connection, target: &Connection) -> AppResult<LegacyReport> {
    let source = read_source(src)?;
    let plan = plan(&source);
    Ok(LegacyReport {
        community_name: source
            .settings
            .get("community_name")
            .cloned()
            .unwrap_or_default(),
        unit_count: source.residents.len(),
        owners: owner_groups(&source),
        categories: category_previews(&source),
        dates_by_year: by_date_year(&plan.payments),
        proposed_year: main_year(&plan.payments, current_year()),
        legacy_total: plan.legacy_total,
        excluded_total: plan.excluded_total,
        warnings: plan.warnings,
        blocking: (!target_is_empty(target)?).then(|| NOT_EMPTY.to_string()),
    })
}

pub fn apply(
    src: &Connection,
    target: &Connection,
    fees: &[FeeChoice],
    years: &[YearChoice],
) -> AppResult<ImportResult> {
    crate::db::savepoint(target, || apply_all(src, target, fees, years))
}

fn apply_all(
    src: &Connection,
    target: &Connection,
    fees: &[FeeChoice],
    years: &[YearChoice],
) -> AppResult<ImportResult> {
    if !target_is_empty(target)? {
        return Err(AppError::Validation(NOT_EMPTY.into()));
    }
    let source = read_source(src)?;
    let plan = plan(&source);
    let fiscal = fiscal_years(&plan.payments, years)?;
    let expected = totals(
        plan.payments
            .iter()
            .zip(&fiscal)
            .map(|(p, y)| (*y, p.source.amount)),
    );
    let previews = category_previews(&source);

    let tx = target;
    let mut result = ImportResult {
        units: 0,
        owners: 0,
        categories: 0,
        payments: 0,
        years: expected.clone(),
    };

    // Categories
    let mut category_ids: HashMap<String, i64> = HashMap::new();
    for c in &previews {
        let id = match categories::find_by_name(tx, &c.name)? {
            Some(id) => id,
            None => {
                result.categories += 1;
                categories::create(tx, &c.name, &c.color)?
            }
        };
        category_ids.insert(normalize_name(&c.name), id);
    }

    // Owners and units
    let mut unit_ids: HashMap<i64, (i64, String)> = HashMap::new();
    for r in &source.residents {
        let owner_id = if normalize_name(&r.name).is_empty() {
            None
        } else {
            let (id, created) = owners::find_or_create_tracked(tx, &r.name)?;
            result.owners += usize::from(created);
            Some(id)
        };
        let unit_id = units::create(
            tx,
            &units::UnitInput {
                code: r.code.clone(),
                block: String::new(),
                category_id: category_ids[&normalize_name(&r.kind)],
                owner_id,
                active: true,
            },
        )?;
        unit_ids.insert(r.id, (unit_id, r.name.clone()));
        result.units += 1;
    }

    // Fiscal years and fees
    for y in expected
        .iter()
        .map(|y| y.year)
        .chain(fees.iter().map(|f| f.year))
    {
        crate::db::years::ensure(tx, y)?;
    }
    for f in fees {
        let id = category_ids
            .get(&normalize_name(&f.category))
            .ok_or_else(|| {
                AppError::validation("import.unknown_category", &[("name", &f.category)])
            })?;
        categories::set_fee(tx, f.year, *id, f.amount)?;
    }

    // Payments, receipt numbers kept verbatim
    let now = now_iso();
    for (p, fiscal_year) in plan.payments.iter().zip(&fiscal) {
        let s = p.source;
        let (unit_id, payer) = &unit_ids[&s.resident_id];
        let receipt_no = s
            .invoice
            .clone()
            .unwrap_or_else(|| format!("ANCIEN-{}", s.id));
        let created = s.created.clone().unwrap_or_else(|| now.clone());
        tx.execute(
            "INSERT INTO payments(unit_id, fiscal_year, amount, paid_on, method, note, payer_name, receipt_no,
                                  created_at, updated_at, legacy_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, ?10)",
            params![unit_id, fiscal_year, s.amount, p.paid_on, map_method(&s.method), s.note, payer, receipt_no, created, s.id],
        )?;
        result.payments += 1;
    }
    for y in &expected {
        tx.execute(
            "INSERT INTO receipt_counters(year, last_seq) VALUES (?1, ?2)
             ON CONFLICT(year) DO UPDATE SET last_seq = max(last_seq, excluded.last_seq)",
            params![y.year, y.count as i64],
        )?;
    }

    // Settings: only fill what the user has not set yet.
    let current = crate::db::settings::get_all(tx)?;
    let mut patch: BTreeMap<String, String> = BTreeMap::new();
    for (old, new) in [
        ("community_name", "community_name"),
        ("community_address", "address"),
        ("community_city", "city"),
        ("community_phone", "phone"),
        ("invoice_prefix", "receipt_prefix"),
    ] {
        if let Some(v) = source
            .settings
            .get(old)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
            && current
                .get(new)
                .is_none_or(|c| c.trim().is_empty() || (new == "receipt_prefix" && c == "REC"))
        {
            patch.insert(new.into(), v.into());
        }
    }
    patch.insert("setup_done".into(), "1".into());
    crate::db::settings::set_many(tx, &patch)?;

    // Cross-check before committing: what is in the database must equal the report.
    let mut stmt =
        tx.prepare("SELECT fiscal_year, count(*), sum(amount) FROM payments GROUP BY fiscal_year ORDER BY fiscal_year")?;
    let written = stmt
        .query_map([], |r| {
            Ok(YearTotal {
                year: r.get(0)?,
                count: r.get::<_, i64>(1)? as usize,
                total: r.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);
    if written != expected {
        return Err(AppError::validation("import.totals_mismatch", &[]));
    }
    Ok(result)
}

// ---------------------------------------------------------------- history import (spec §8.1)
//
// Attaches an old file to an existing residence for one fiscal year chosen by the user.
// Units are matched by code, owners by normalized name; nothing in settings changes.

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerChange {
    pub code: String,
    /// Name in the old file (kept as the payer of that year's payments).
    pub in_file: String,
    /// Owner currently recorded in the app (kept).
    pub current: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryReport {
    pub community_name: String,
    /// Most frequent year among the file's payment dates.
    pub proposed_year: i32,
    /// Payments by the year of their date, for information.
    pub dates_by_year: Vec<YearTotal>,
    /// Payments that will be imported, and their total in millimes.
    pub payments: usize,
    pub total: i64,
    /// Receipt numbers already in the app with the same payment: skipped.
    pub duplicates: Vec<String>,
    /// Receipt numbers already used by another payment: imported as `<n°>/<year>`.
    pub renumbered: Vec<String>,
    pub units_matched: usize,
    pub units_new: Vec<String>,
    pub categories: Vec<CategoryPreview>,
    pub categories_new: Vec<String>,
    pub owner_changes: Vec<OwnerChange>,
    pub legacy_total: i64,
    pub excluded_total: i64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryResult {
    pub year: i32,
    pub units_created: usize,
    pub owners_created: usize,
    pub categories_created: usize,
    pub payments: usize,
    pub duplicates: usize,
    pub renumbered: usize,
    pub total: i64,
}

enum Fate {
    New(String),
    Duplicate,
    Renumber(String),
}

fn receipt_of(p: &Payment) -> String {
    p.invoice
        .clone()
        .unwrap_or_else(|| format!("ANCIEN-{}", p.id))
}

/// Decides what happens to one old payment: new, already there, or same number for another payment.
fn fate(target: &Connection, p: &Planned, code: &str, year: i32) -> AppResult<Fate> {
    let same = |rn: &str| -> AppResult<Option<bool>> {
        let row: Option<(String, i64, String)> = target
            .query_row(
                "SELECT p.paid_on, p.amount, u.code FROM payments p JOIN units u ON u.id = p.unit_id
                 WHERE p.receipt_no = ?1",
                [rn],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        Ok(row.map(|(date, amount, unit)| {
            date == p.paid_on && amount == p.source.amount && unit.eq_ignore_ascii_case(code)
        }))
    };
    let rn = receipt_of(p.source);
    match same(&rn)? {
        None => return Ok(Fate::New(rn)),
        Some(true) => return Ok(Fate::Duplicate),
        Some(false) => {}
    }
    let mut candidate = format!("{rn}/{year}");
    let mut n = 2;
    loop {
        match same(&candidate)? {
            None => return Ok(Fate::Renumber(candidate)),
            Some(true) => return Ok(Fate::Duplicate),
            Some(false) => {
                candidate = format!("{rn}/{year}-{n}");
                n += 1;
            }
        }
    }
}

fn find_unit(target: &Connection, code: &str) -> AppResult<Option<(i64, Option<String>)>> {
    Ok(target
        .query_row(
            "SELECT u.id, o.full_name FROM units u LEFT JOIN owners o ON o.id = u.owner_id
             WHERE lower(u.code) = lower(?1)",
            [code.trim()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}

pub fn inspect_history(src: &Connection, target: &Connection) -> AppResult<HistoryReport> {
    let source = read_source(src)?;
    let plan = plan(&source);
    let dates_by_year = by_date_year(&plan.payments);
    let proposed_year = main_year(&plan.payments, current_year() - 1);

    let code_of: HashMap<i64, &str> = source
        .residents
        .iter()
        .map(|r| (r.id, r.code.as_str()))
        .collect();
    let mut report = HistoryReport {
        community_name: source
            .settings
            .get("community_name")
            .cloned()
            .unwrap_or_default(),
        proposed_year,
        dates_by_year,
        payments: 0,
        total: 0,
        duplicates: vec![],
        renumbered: vec![],
        units_matched: 0,
        units_new: vec![],
        categories: category_previews(&source),
        categories_new: vec![],
        owner_changes: vec![],
        legacy_total: plan.legacy_total,
        excluded_total: plan.excluded_total,
        warnings: plan.warnings.clone(),
    };
    for c in &report.categories {
        if categories::find_by_name(target, &c.name)?.is_none() {
            report.categories_new.push(c.name.clone());
        }
    }
    for r in &source.residents {
        match find_unit(target, &r.code)? {
            None => report.units_new.push(r.code.clone()),
            Some((_, current)) => {
                report.units_matched += 1;
                let differs =
                    current.as_deref().map(normalize_name) != Some(normalize_name(&r.name));
                if differs && !normalize_name(&r.name).is_empty() {
                    report.owner_changes.push(OwnerChange {
                        code: r.code.clone(),
                        in_file: r.name.clone(),
                        current,
                    });
                }
            }
        }
    }
    for p in &plan.payments {
        match fate(target, p, code_of[&p.source.resident_id], proposed_year)? {
            Fate::Duplicate => report.duplicates.push(receipt_of(p.source)),
            Fate::Renumber(_) => {
                report.renumbered.push(receipt_of(p.source));
                report.payments += 1;
                report.total += p.source.amount;
            }
            Fate::New(_) => {
                report.payments += 1;
                report.total += p.source.amount;
            }
        }
    }
    Ok(report)
}

pub fn apply_history(
    src: &Connection,
    target: &Connection,
    year: i32,
    fees: &[FeeChoice],
) -> AppResult<HistoryResult> {
    crate::db::savepoint(target, || apply_history_all(src, target, year, fees))
}

fn apply_history_all(
    src: &Connection,
    target: &Connection,
    year: i32,
    fees: &[FeeChoice],
) -> AppResult<HistoryResult> {
    let source = read_source(src)?;
    let plan = plan(&source);
    let previews = category_previews(&source);
    let tx = target;
    let mut res = HistoryResult {
        year,
        units_created: 0,
        owners_created: 0,
        categories_created: 0,
        payments: 0,
        duplicates: 0,
        renumbered: 0,
        total: 0,
    };

    crate::db::years::ensure(tx, year)?;

    let mut category_ids: HashMap<String, i64> = HashMap::new();
    for c in &previews {
        let id = match categories::find_by_name(tx, &c.name)? {
            Some(id) => id,
            None => {
                res.categories_created += 1;
                categories::create(tx, &c.name, &c.color)?
            }
        };
        category_ids.insert(normalize_name(&c.name), id);
    }

    let mut unit_ids: HashMap<i64, (i64, String, String)> = HashMap::new();
    for r in &source.residents {
        let unit_id = match find_unit(tx, &r.code)? {
            Some((id, _)) => id,
            None => {
                let owner_id = if normalize_name(&r.name).is_empty() {
                    None
                } else {
                    let (id, created) = owners::find_or_create_tracked(tx, &r.name)?;
                    res.owners_created += usize::from(created);
                    Some(id)
                };
                res.units_created += 1;
                units::create(
                    tx,
                    &units::UnitInput {
                        code: r.code.clone(),
                        block: String::new(),
                        category_id: category_ids[&normalize_name(&r.kind)],
                        owner_id,
                        active: true,
                    },
                )?
            }
        };
        unit_ids.insert(r.id, (unit_id, r.name.clone(), r.code.clone()));
    }

    for f in fees {
        let id = category_ids
            .get(&normalize_name(&f.category))
            .ok_or_else(|| {
                AppError::validation("import.unknown_category", &[("name", &f.category)])
            })?;
        crate::db::years::ensure(tx, f.year)?;
        categories::set_fee(tx, f.year, *id, f.amount)?;
    }

    let sum_year = |c: &Connection| -> AppResult<i64> {
        Ok(c.query_row(
            "SELECT coalesce(sum(amount), 0) FROM payments WHERE fiscal_year = ?1",
            [year],
            |r| r.get(0),
        )?)
    };
    let before = sum_year(tx)?;
    let now = now_iso();
    for p in &plan.payments {
        let s = p.source;
        let (unit_id, payer, code) = &unit_ids[&s.resident_id];
        let receipt_no = match fate(tx, p, code, year)? {
            Fate::Duplicate => {
                res.duplicates += 1;
                continue;
            }
            Fate::Renumber(rn) => {
                res.renumbered += 1;
                rn
            }
            Fate::New(rn) => rn,
        };
        let created = s.created.clone().unwrap_or_else(|| now.clone());
        tx.execute(
            "INSERT INTO payments(unit_id, fiscal_year, amount, paid_on, method, note, payer_name, receipt_no,
                                  created_at, updated_at, legacy_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, ?10)",
            params![unit_id, year, s.amount, p.paid_on, map_method(&s.method), s.note, payer, receipt_no, created, s.id],
        )?;
        res.payments += 1;
        res.total += s.amount;
    }

    // Cross-check before committing: the year grew by exactly what was imported.
    if sum_year(tx)? - before != res.total {
        return Err(AppError::validation("import.totals_mismatch", &[]));
    }
    Ok(res)
}

#[cfg(test)]
#[path = "legacy_tests.rs"]
mod tests;
