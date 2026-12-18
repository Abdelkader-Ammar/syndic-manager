//! Tests build synthetic databases with the exact schema of the old Python app.
use super::*;
use crate::db;
use crate::domain::dues::Status;
use crate::error::AppError;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct P<'a> {
    resident_id: i64,
    amount: f64,
    date: &'a str,
    method: &'a str,
    invoice: Option<&'a str>,
}

fn p<'a>(resident_id: i64, amount: f64, date: &'a str, invoice: Option<&'a str>) -> P<'a> {
    P {
        resident_id,
        amount,
        date,
        method: "Virement",
        invoice,
    }
}

const LEGACY_SCHEMA: &str = "
    CREATE TABLE residents (id INTEGER PRIMARY KEY AUTOINCREMENT, house_number TEXT UNIQUE NOT NULL,
        resident_name TEXT NOT NULL, house_type TEXT NOT NULL, created_date TEXT DEFAULT CURRENT_TIMESTAMP);
    CREATE TABLE payments (id INTEGER PRIMARY KEY AUTOINCREMENT, resident_id INTEGER NOT NULL, amount REAL NOT NULL,
        payment_date TEXT NOT NULL, payment_method TEXT NOT NULL, description TEXT, invoice_number TEXT UNIQUE,
        created_date TEXT DEFAULT CURRENT_TIMESTAMP, FOREIGN KEY (resident_id) REFERENCES residents (id));
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);";

fn legacy_db(
    dir: &Path,
    residents: &[(&str, &str, &str)],
    payments: &[P],
    settings: &[(&str, &str)],
) -> PathBuf {
    legacy_db_named(dir, "syndic_data.db", residents, payments, settings)
}

fn legacy_db_named(
    dir: &Path,
    name: &str,
    residents: &[(&str, &str, &str)],
    payments: &[P],
    settings: &[(&str, &str)],
) -> PathBuf {
    let path = dir.join(name);
    let c = Connection::open(&path).unwrap();
    c.execute_batch(LEGACY_SCHEMA).unwrap();
    // Python's sqlite3 never enforced foreign keys, so orphan payments can exist in real files.
    c.pragma_update(None, "foreign_keys", "OFF").unwrap();
    for (num, name, kind) in residents {
        c.execute(
            "INSERT INTO residents(house_number, resident_name, house_type) VALUES (?1, ?2, ?3)",
            [num, name, kind],
        )
        .unwrap();
    }
    for x in payments {
        c.execute(
            "INSERT INTO payments(resident_id, amount, payment_date, payment_method, description, invoice_number, created_date)
             VALUES (?1, ?2, ?3, ?4, 'Frais annuels de syndic', ?5, '2026-01-15 10:00:00')",
            rusqlite::params![x.resident_id, x.amount, x.date, x.method, x.invoice],
        )
        .unwrap();
    }
    for (k, v) in settings {
        c.execute("INSERT INTO settings(key, value) VALUES (?1, ?2)", [k, v])
            .unwrap();
    }
    path
}

const RESIDENTS: &[(&str, &str, &str)] = &[
    ("I-1", "KARIM HADDAD", "VILLAS ISOLEES"),
    ("J1/1", "SALMA BEN ALI", "VILLAS JUMELEES"),
    ("C-1", "karim  haddad", "LOCAL COMMERCIAL"),
    ("A-R-1", "NIZAR GHARBI", "LOGEMENT COLLECTIF"),
];

const SETTINGS: &[(&str, &str)] = &[
    ("community_name", "RESIDENCE TEST"),
    ("invoice_prefix", "VJ"),
    ("fee_villa", "100.00"),
    ("fee_apartment", "80.00"),
];

fn setup(payments: &[P]) -> (TempDir, Connection, Connection) {
    let t = tempfile::tempdir().unwrap();
    let path = legacy_db(t.path(), RESIDENTS, payments, SETTINGS);
    let src = open_source(&path).unwrap();
    let target = db::open(&t.path().join("app.db")).unwrap();
    (t, src, target)
}

fn standard_payments() -> Vec<P<'static>> {
    vec![
        p(1, 100.0, "2026-02-03", Some("VJ-202602-0001")),
        p(2, 80.0, "2026-03-01", Some("VJ-202603-0002")),
        p(3, 100.0, "2025-12-30", Some("VJ-202512-0003")),
    ]
}

#[test]
fn rejects_non_legacy_db() {
    let t = tempfile::tempdir().unwrap();
    let other = t.path().join("other.db");
    Connection::open(&other)
        .unwrap()
        .execute_batch("CREATE TABLE foo(x)")
        .unwrap();
    assert!(
        matches!(open_source(&other), Err(AppError::Validation(m)) if m == "import.not_legacy")
    );

    let text = t.path().join("notes.db");
    std::fs::write(
        &text,
        "pas une base de données, juste du texte assez long pour en avoir l'air",
    )
    .unwrap();
    assert!(matches!(open_source(&text), Err(AppError::Validation(_))));
}

#[test]
fn report_counts_units_owners_categories() {
    let (_t, src, target) = setup(&[]);
    let r = inspect(&src, &target).unwrap();
    assert_eq!(r.community_name, "RESIDENCE TEST");
    assert_eq!(r.unit_count, 4);
    assert_eq!(r.owners.len(), 3);
    assert_eq!(r.categories.len(), 4);
    let villas = r
        .categories
        .iter()
        .find(|c| c.name == "VILLAS ISOLEES")
        .unwrap();
    assert_eq!(villas.color, "#006E2E");
    assert_eq!(villas.proposed_fee, Some(100_000));
    let collectif = r
        .categories
        .iter()
        .find(|c| c.name == "LOGEMENT COLLECTIF")
        .unwrap();
    assert_eq!(collectif.proposed_fee, Some(80_000));
    assert!(r.blocking.is_none());
}

#[test]
fn report_merges_owner_spellings() {
    let (_t, src, target) = setup(&[]);
    let r = inspect(&src, &target).unwrap();
    let karim = r.owners.iter().find(|o| o.name == "KARIM HADDAD").unwrap();
    assert_eq!(karim.units, vec!["I-1".to_string(), "C-1".to_string()]);
}

#[test]
fn report_years_and_totals_match_legacy_sum() {
    let (_t, src, target) = setup(&standard_payments());
    let r = inspect(&src, &target).unwrap();
    assert_eq!(r.proposed_year, 2026);
    assert_eq!(
        r.dates_by_year,
        vec![
            YearTotal {
                year: 2025,
                count: 1,
                total: 100_000
            },
            YearTotal {
                year: 2026,
                count: 2,
                total: 180_000
            }
        ]
    );
    assert_eq!(r.legacy_total, 280_000);
    assert_eq!(r.excluded_total, 0);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
}

#[test]
fn report_flags_bad_dates_and_orphans_and_non_positive() {
    let (_t, src, target) = setup(&[
        p(1, 100.0, "n'importe quoi", Some("VJ-1")),
        p(99, 50.0, "2026-01-02", Some("VJ-2")),
        p(2, 0.0, "2026-01-03", Some("VJ-3")),
        p(4, 80.0, "05/04/2026", Some("VJ-4")),
    ]);
    let r = inspect(&src, &target).unwrap();
    assert_eq!(
        r.dates_by_year,
        vec![YearTotal {
            year: 2026,
            count: 2,
            total: 180_000
        }]
    );
    assert_eq!(r.excluded_total, 50_000);
    assert_eq!(r.warnings.len(), 3, "{:?}", r.warnings);
    assert!(r.warnings.iter().any(|w| w.contains("VJ-1")));
    assert!(r.warnings.iter().any(|w| w.contains("VJ-2")));
    assert!(r.warnings.iter().any(|w| w.contains("VJ-3")));
}

#[test]
fn report_blocks_when_target_not_empty() {
    let (_t, src, target) = setup(&[]);
    let cat = db::categories::create(&target, "Villa", "#000000").unwrap();
    db::units::create(
        &target,
        &db::units::UnitInput {
            code: "X".into(),
            block: String::new(),
            category_id: cat,
            owner_id: None,
            active: true,
        },
    )
    .unwrap();
    assert!(inspect(&src, &target).unwrap().blocking.is_some());
    assert!(matches!(
        apply(&src, &target, &[], &[]),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn apply_preserves_receipt_numbers_and_amounts() {
    let (_t, src, target) = setup(&[
        p(1, 100.0, "2026-02-03", Some("VJ-202602-0001")),
        p(4, 80.0, "2026-03-01", None),
    ]);
    let res = apply(&src, &target, &[], &[]).unwrap();
    assert_eq!(
        (res.units, res.owners, res.categories, res.payments),
        (4, 3, 4, 2)
    );

    let rows: Vec<(String, i64, String, String, Option<String>, i64)> = target
        .prepare(
            "SELECT p.receipt_no, p.amount, p.paid_on, u.code, p.payer_name, p.fiscal_year
             FROM payments p JOIN units u ON u.id = p.unit_id ORDER BY p.legacy_id",
        )
        .unwrap()
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows[0],
        (
            "VJ-202602-0001".into(),
            100_000,
            "2026-02-03".into(),
            "I-1".into(),
            Some("KARIM HADDAD".into()),
            2026
        )
    );
    assert_eq!(rows[1].0, "ANCIEN-2");

    let units = db::units::list(&target).unwrap();
    let j = units.iter().find(|u| u.code == "J1/1").unwrap();
    assert_eq!(j.block, "J1");
    let c1 = units.iter().find(|u| u.code == "C-1").unwrap();
    assert_eq!(c1.owner_name.as_deref(), Some("KARIM HADDAD"));
}

#[test]
fn apply_sets_counters_years_fees_settings() {
    let (_t, src, target) = setup(&standard_payments());
    db::settings::set_many(
        &target,
        &[("accent_color".to_string(), "#E8772E".to_string())].into(),
    )
    .unwrap();
    let fees = [FeeChoice {
        category: "VILLAS ISOLEES".into(),
        year: 2026,
        amount: 100_000,
    }];
    apply(&src, &target, &fees, &[]).unwrap();

    // The payment dated 2025-12-30 is an advance payment: it counts in 2026 with the others.
    assert_eq!(db::years::list(&target).unwrap(), vec![2026]);
    let cats = db::categories::list(&target, 2026).unwrap();
    assert_eq!(
        cats.iter()
            .find(|c| c.name == "VILLAS ISOLEES")
            .unwrap()
            .fee,
        Some(100_000)
    );
    let counter: i64 = target
        .query_row(
            "SELECT last_seq FROM receipt_counters WHERE year = 2026",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(counter, 3);
    let s = db::settings::get_all(&target).unwrap();
    assert_eq!(s["community_name"], "RESIDENCE TEST");
    assert_eq!(s["receipt_prefix"], "VJ");
    assert_eq!(s["accent_color"], "#E8772E");
    assert_eq!(s["setup_done"], "1");
}

#[test]
fn apply_keeps_existing_community_name() {
    let (_t, src, target) = setup(&[]);
    db::settings::set_many(
        &target,
        &[("community_name".to_string(), "Mon nom".to_string())].into(),
    )
    .unwrap();
    apply(&src, &target, &[], &[]).unwrap();
    assert_eq!(
        db::settings::get_all(&target).unwrap()["community_name"],
        "Mon nom"
    );
}

#[test]
fn apply_maps_methods() {
    let mk = |method| P {
        resident_id: 1,
        amount: 10.0,
        date: "2026-01-01",
        method,
        invoice: None,
    };
    let (_t, src, target) = setup(&[
        mk("Versement en espèces"),
        mk("VIREMENT"),
        mk("Chèque"),
        mk("Versement"),
        mk("Autre"),
    ]);
    apply(&src, &target, &[], &[]).unwrap();
    let methods: Vec<String> = target
        .prepare("SELECT method FROM payments ORDER BY legacy_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        methods,
        vec!["Espèces", "Virement", "Chèque", "Versement", "Autre"]
    );
}

#[test]
fn apply_twice_refused() {
    let (_t, src, target) = setup(&standard_payments());
    apply(&src, &target, &[], &[]).unwrap();
    assert!(matches!(
        apply(&src, &target, &[], &[]),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn apply_rounds_real_amounts() {
    let (_t, src, target) = setup(&[
        p(1, 79.9999999, "2026-01-01", Some("A")),
        p(2, 1300.0, "2026-01-01", Some("B")),
    ]);
    apply(&src, &target, &[], &[]).unwrap();
    let total: i64 = target
        .query_row("SELECT sum(amount) FROM payments", [], |r| r.get(0))
        .unwrap();
    assert_eq!(total, 80_000 + 1_300_000);
}

#[test]
fn copy_to_temp_leaves_original_untouched() {
    let t = tempfile::tempdir().unwrap();
    let path = legacy_db(t.path(), RESIDENTS, &standard_payments(), SETTINGS);
    let before = std::fs::read(&path).unwrap();
    let mtime = std::fs::metadata(&path).unwrap().modified().unwrap();
    let copy = copy_to_temp(&path).unwrap();
    {
        let src = open_source(&copy).unwrap();
        let target = db::open(&t.path().join("app.db")).unwrap();
        apply(&src, &target, &[], &[]).unwrap();
    }
    assert_ne!(copy, path);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), mtime);
    let _ = std::fs::remove_file(copy);
}

/// Dry run on a real legacy file, never committed: run with
/// `SYNDIC_LEGACY_DB=<copy of syndic_data.db> cargo test real_legacy_db_dry_run -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_legacy_db_dry_run() {
    let path = PathBuf::from(std::env::var("SYNDIC_LEGACY_DB").expect("set SYNDIC_LEGACY_DB"));
    let t = tempfile::tempdir().unwrap();
    let copy = copy_to_temp(&path).unwrap();
    let src = open_source(&copy).unwrap();
    let target = db::open(&t.path().join("app.db")).unwrap();
    let r = inspect(&src, &target).unwrap();
    println!(
        "units={} owners={} categories={}",
        r.unit_count,
        r.owners.len(),
        r.categories.len()
    );
    for c in &r.categories {
        println!(
            "  category {:<28} units={:>3} fee={:?} color={}",
            c.name, c.unit_count, c.proposed_fee, c.color
        );
    }
    for o in r.owners.iter().filter(|o| o.units.len() > 1) {
        println!("  owner with {} units: {:?}", o.units.len(), o.units);
    }
    println!(
        "dates_by_year={:?} proposed_year={} legacy_total={} excluded={} warnings={:?}",
        r.dates_by_year, r.proposed_year, r.legacy_total, r.excluded_total, r.warnings
    );
    let res = apply(&src, &target, &[], &[]).unwrap();
    println!(
        "applied: units={} owners={} categories={} payments={}",
        res.units, res.owners, res.categories, res.payments
    );
    drop(src);
    remove_temp(&copy);
}

// ---------------------------------------------------------------- history import (§8.1)

/// A residence already imported from a 2026 file (one payment for I-1), plus a 2025 file to attach.
fn history_setup(
    file_2025: &[P],
    residents_2025: &[(&str, &str, &str)],
) -> (TempDir, Connection, Connection) {
    let t = tempfile::tempdir().unwrap();
    let p2026 = legacy_db_named(
        t.path(),
        "2026.db",
        RESIDENTS,
        &[p(1, 100.0, "2026-02-03", Some("VJ-202602-0001"))],
        SETTINGS,
    );
    let target = db::open(&t.path().join("app.db")).unwrap();
    apply(&open_source(&p2026).unwrap(), &target, &[], &[]).unwrap();
    let p2025 = legacy_db_named(
        t.path(),
        "2025.db",
        residents_2025,
        file_2025,
        &[("community_name", "AUTRE NOM"), ("fee_villa", "90")],
    );
    let src = open_source(&p2025).unwrap();
    (t, src, target)
}

#[test]
fn history_proposes_most_frequent_year() {
    let (_t, src, target) = history_setup(
        &[
            p(1, 90.0, "2025-02-01", Some("A-1")),
            p(2, 90.0, "2025-03-01", Some("A-2")),
            p(3, 80.0, "2026-01-05", Some("A-3")),
        ],
        RESIDENTS,
    );
    let r = inspect_history(&src, &target).unwrap();
    assert_eq!(r.proposed_year, 2025);
    assert_eq!(r.payments, 3);
    assert_eq!(r.total, 260_000);
}

#[test]
fn history_matches_units_and_creates_missing() {
    let mut residents = RESIDENTS.to_vec();
    residents.push(("V-9", "NOUVEAU VOISIN", "VILLAS ISOLEES"));
    let (_t, src, target) = history_setup(&[p(5, 90.0, "2025-02-01", Some("A-9"))], &residents);
    let r = inspect_history(&src, &target).unwrap();
    assert_eq!(r.units_matched, 4);
    assert_eq!(r.units_new, vec!["V-9".to_string()]);
    let res = apply_history(&src, &target, 2025, &[]).unwrap();
    assert_eq!((res.units_created, res.payments), (1, 1));
    let units = db::units::list(&target).unwrap();
    assert_eq!(units.len(), 5);
    assert_eq!(
        units
            .iter()
            .find(|u| u.code == "V-9")
            .unwrap()
            .owner_name
            .as_deref(),
        Some("NOUVEAU VOISIN")
    );
}

#[test]
fn history_reports_owner_changes_and_keeps_current_owner() {
    let mut residents = RESIDENTS.to_vec();
    residents[0] = ("I-1", "SALMA ANCIENNE", "VILLAS ISOLEES");
    let (_t, src, target) = history_setup(&[p(1, 90.0, "2025-02-01", Some("A-1"))], &residents);
    let r = inspect_history(&src, &target).unwrap();
    assert_eq!(r.owner_changes.len(), 1);
    assert_eq!(r.owner_changes[0].code, "I-1");
    assert_eq!(r.owner_changes[0].in_file, "SALMA ANCIENNE");
    assert_eq!(r.owner_changes[0].current.as_deref(), Some("KARIM HADDAD"));
    apply_history(&src, &target, 2025, &[]).unwrap();
    let units = db::units::list(&target).unwrap();
    assert_eq!(
        units
            .iter()
            .find(|u| u.code == "I-1")
            .unwrap()
            .owner_name
            .as_deref(),
        Some("KARIM HADDAD")
    );
    let payer: String = target
        .query_row(
            "SELECT payer_name FROM payments WHERE fiscal_year = 2025",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(payer, "SALMA ANCIENNE");
}

#[test]
fn history_second_run_imports_nothing() {
    let (_t, src, target) = history_setup(
        &[
            p(1, 90.0, "2025-02-01", Some("A-1")),
            p(2, 90.0, "2025-02-02", Some("A-2")),
        ],
        RESIDENTS,
    );
    assert_eq!(apply_history(&src, &target, 2025, &[]).unwrap().payments, 2);
    let r = inspect_history(&src, &target).unwrap();
    assert_eq!(r.payments, 0);
    assert_eq!(r.duplicates.len(), 2);
    assert_eq!(apply_history(&src, &target, 2025, &[]).unwrap().payments, 0);
}

#[test]
fn history_renumbers_same_receipt_with_different_payment() {
    // The old app edited payments in place: same receipt number, other year's data.
    let (_t, src, target) = history_setup(
        &[p(1, 90.0, "2025-02-03", Some("VJ-202602-0001"))],
        RESIDENTS,
    );
    let r = inspect_history(&src, &target).unwrap();
    assert_eq!(r.renumbered, vec!["VJ-202602-0001".to_string()]);
    apply_history(&src, &target, 2025, &[]).unwrap();
    let rn: String = target
        .query_row(
            "SELECT receipt_no FROM payments WHERE fiscal_year = 2025",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rn, "VJ-202602-0001/2025");
}

#[test]
fn history_creates_year_sets_fees_and_leaves_settings() {
    let (_t, src, target) = history_setup(&[p(1, 90.0, "2024-05-01", Some("A-1"))], RESIDENTS);
    let before = db::settings::get_all(&target).unwrap();
    let fees = [FeeChoice {
        category: "VILLAS ISOLEES".into(),
        year: 2024,
        amount: 90_000,
    }];
    apply_history(&src, &target, 2024, &fees).unwrap();
    assert!(db::years::list(&target).unwrap().contains(&2024));
    let cats = db::categories::list(&target, 2024).unwrap();
    assert_eq!(
        cats.iter()
            .find(|c| c.name == "VILLAS ISOLEES")
            .unwrap()
            .fee,
        Some(90_000)
    );
    assert_eq!(db::settings::get_all(&target).unwrap(), before);
    let b = db::ledger::unit_balances(&target, 2024).unwrap();
    assert_eq!(
        b.iter().find(|u| u.code == "I-1").unwrap().status,
        Status::Paid
    );
}

fn fiscal_year_of(target: &Connection, receipt: &str) -> i32 {
    target
        .query_row(
            "SELECT fiscal_year FROM payments WHERE receipt_no = ?1",
            [receipt],
            |r| r.get(0),
        )
        .unwrap()
}

#[test]
fn advance_payments_count_in_the_main_year_by_default() {
    let (_t, src, target) = setup(&standard_payments());
    let res = apply(&src, &target, &[], &[]).unwrap();
    assert_eq!(fiscal_year_of(&target, "VJ-202512-0003"), 2026);
    assert_eq!(
        res.years,
        vec![YearTotal {
            year: 2026,
            count: 3,
            total: 280_000
        }]
    );
}

#[test]
fn each_date_year_can_go_to_a_chosen_fiscal_year() {
    let (_t, src, target) = setup(&standard_payments());
    let choices = [
        YearChoice {
            date_year: 2025,
            fiscal_year: 2025,
        },
        YearChoice {
            date_year: 2026,
            fiscal_year: 2026,
        },
    ];
    let res = apply(&src, &target, &[], &choices).unwrap();
    assert_eq!(fiscal_year_of(&target, "VJ-202512-0003"), 2025);
    assert_eq!(fiscal_year_of(&target, "VJ-202602-0001"), 2026);
    assert_eq!(res.years.len(), 2);
}

#[test]
fn an_impossible_fiscal_year_is_refused() {
    let (_t, src, target) = setup(&standard_payments());
    let choices = [YearChoice {
        date_year: 2025,
        fiscal_year: 25,
    }];
    assert!(matches!(
        apply(&src, &target, &[], &choices),
        Err(AppError::Validation(m)) if m.starts_with("import.bad_year")
    ));
    assert_eq!(db::years::list(&target).unwrap(), Vec::<i32>::new());
}
