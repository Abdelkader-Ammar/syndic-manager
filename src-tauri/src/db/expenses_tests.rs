//! Expense types, expenses, what is left to pay and the year's figures.
use super::expenses::{self, ExpenseInput, Kind, TypeInput};
use super::*;
use crate::error::AppError;
use tempfile::TempDir;

const TODAY: &str = "2026-06-15";

fn fresh() -> (TempDir, Connection) {
    let t = tempfile::tempdir().unwrap();
    let c = open(&t.path().join("s.db")).unwrap();
    years::ensure(&c, 2025).unwrap();
    years::ensure(&c, 2026).unwrap();
    (t, c)
}

fn kind(name: &str, kind: Kind, every: i64, starts_on: &str) -> TypeInput {
    TypeInput {
        name: name.into(),
        kind,
        color: "#0F6E7A".into(),
        every,
        amount: (kind == Kind::Salary).then_some(600_000),
        starts_on: starts_on.into(),
        active: true,
    }
}

/// Creates a type and returns its id.
fn add(c: &Connection, input: TypeInput) -> i64 {
    expenses::create_types(c, &[input]).unwrap();
    expenses::list_types(c).unwrap().last().unwrap().id
}

fn spend(type_id: i64, year: i32, month: u32, amount: i64) -> ExpenseInput {
    ExpenseInput {
        type_id,
        fiscal_year: year,
        month,
        amount,
        paid_on: format!("{year}-{month:02}-05"),
        method: "Virement".into(),
        reference: None,
        note: Some("  ".into()),
    }
}

fn is_validation<T: std::fmt::Debug>(r: AppResult<T>, key: &str) -> bool {
    matches!(r, Err(AppError::Validation(m)) if m.starts_with(key))
}

/// Months still to pay for a type, with whether each has come.
fn waiting(c: &Connection, type_id: i64, year: i32) -> Vec<(u32, bool)> {
    let y = expenses::year(c, year, TODAY).unwrap();
    y.to_pay
        .iter()
        .filter(|p| p.type_id == type_id)
        .map(|p| (p.month, p.due))
        .collect()
}

#[test]
fn types_are_checked_and_created_together_or_not_at_all() {
    let (_t, c) = fresh();
    let twice = [
        kind("STEG", Kind::Bill, 2, "2026-01"),
        kind(" steg ", Kind::Bill, 2, "2026-01"),
    ];
    assert!(is_validation(
        expenses::create_types(&c, &twice),
        "expense.exists"
    ));
    assert!(expenses::list_types(&c).unwrap().is_empty());
    let bad = |input| is_validation(expenses::create_types(&c, &[input]), "payment.invalid_date");
    assert!(bad(kind("STEG", Kind::Bill, 2, "2026-13")));
    assert!(bad(kind("STEG", Kind::Bill, 13, "2026-01")));
    assert!(is_validation(
        expenses::create_types(&c, &[kind("  ", Kind::Bill, 2, "2026-01")]),
        "expense.name_required"
    ));
}

#[test]
fn a_type_with_expenses_cannot_be_deleted() {
    let (_t, c) = fresh();
    let id = add(&c, kind("Divers", Kind::Other, 0, "2026-01"));
    let e = expenses::create(&c, &spend(id, 2026, 3, 40_000)).unwrap();
    assert!(is_validation(
        expenses::delete_type(&c, id),
        "expense.type_in_use"
    ));
    expenses::delete(&c, e).unwrap();
    expenses::delete_type(&c, id).unwrap();
    assert!(expenses::list_types(&c).unwrap().is_empty());
}

#[test]
fn expenses_are_checked() {
    let (_t, c) = fresh();
    let id = add(&c, kind("Divers", Kind::Other, 0, "2026-01"));
    let refused = |input: ExpenseInput, key| is_validation(expenses::create(&c, &input), key);
    assert!(refused(spend(id, 2026, 3, 0), "payment.amount_positive"));
    assert!(refused(spend(id, 2030, 3, 1_000), "payment.unknown_year"));
    assert!(refused(spend(99, 2026, 3, 1_000), "expense.unknown_type"));
    assert!(refused(spend(id, 2026, 13, 1_000), "payment.invalid_date"));
}

#[test]
fn a_salary_is_waiting_every_month_until_paid() {
    let (_t, c) = fresh();
    let id = add(&c, kind("Gardien", Kind::Salary, 1, "2026-05"));
    let e = expenses::create(&c, &spend(id, 2026, 5, 600_000)).unwrap();
    assert_eq!(
        waiting(&c, id, 2026)[..2],
        [(6, true), (7, false)],
        "May is paid, June has come, July is planned"
    );
    assert!(waiting(&c, id, 2025).is_empty());
    expenses::delete(&c, e).unwrap();
    assert_eq!(waiting(&c, id, 2026)[0], (5, true));
}

#[test]
fn a_bill_paid_anywhere_in_its_period_covers_it_even_across_years() {
    let (_t, c) = fresh();
    let id = add(&c, kind("SONEDE", Kind::Bill, 3, "2025-11"));
    assert_eq!(waiting(&c, id, 2025), [(11, true)]);
    // The November–January bill, recorded in January.
    expenses::create(&c, &spend(id, 2026, 1, 95_000)).unwrap();
    assert!(waiting(&c, id, 2025).is_empty());
    assert_eq!(
        waiting(&c, id, 2026),
        [(2, true), (5, true), (8, false), (11, false)]
    );
}

#[test]
fn inactive_and_occasional_types_are_never_waiting() {
    let (_t, c) = fresh();
    let garden = add(&c, kind("Jardinage", Kind::Other, 0, "2026-01"));
    let mut input = kind("Gardien", Kind::Salary, 1, "2026-01");
    let guard = add(&c, input.clone());
    input.active = false;
    expenses::update_type(&c, guard, &input).unwrap();
    assert!(waiting(&c, garden, 2026).is_empty());
    assert!(waiting(&c, guard, 2026).is_empty());
}

#[test]
fn year_figures_and_bill_check() {
    let (_t, c) = fresh();
    let guard = add(&c, kind("Gardien", Kind::Salary, 1, "2026-01"));
    let water = add(&c, kind("SONEDE", Kind::Bill, 3, "2026-01"));
    expenses::create(&c, &spend(water, 2025, 12, 95_000)).unwrap();
    expenses::create(&c, &spend(water, 2026, 3, 120_000)).unwrap();
    let high = expenses::create(&c, &spend(water, 2026, 6, 140_000)).unwrap();
    expenses::create(&c, &spend(guard, 2026, 6, 600_000)).unwrap();

    let y = expenses::year(&c, 2026, TODAY).unwrap();
    assert_eq!(y.total, 860_000);
    assert_eq!(y.average, 430_000);
    assert_eq!((y.monthly[2], y.monthly[5]), (120_000, 740_000));
    let types: Vec<_> = y
        .by_type
        .iter()
        .map(|t| (t.name.as_str(), t.total, t.monthly[5]))
        .collect();
    assert_eq!(
        types,
        [("Gardien", 600_000, 600_000), ("SONEDE", 260_000, 140_000)]
    );
    assert_eq!(y.expenses[0].note, None);

    // 140 against 95 and 120, last year's bill included.
    let bills: Vec<_> = y.bills[0].bills.iter().map(|b| (b.month, b.high)).collect();
    assert_eq!(bills, [(12, false), (3, false), (6, true)]);
    let flagged: Vec<i64> = y.expenses.iter().filter(|e| e.high).map(|e| e.id).collect();
    assert_eq!(flagged, [high]);
}

#[test]
fn an_empty_year_has_no_average() {
    let (_t, c) = fresh();
    let y = expenses::year(&c, 2026, TODAY).unwrap();
    assert_eq!((y.total, y.average, y.expenses.len()), (0, 0, 0));
}

#[test]
fn deleting_a_year_deletes_its_expenses() {
    let (_t, c) = fresh();
    let id = add(&c, kind("Divers", Kind::Other, 0, "2025-01"));
    expenses::create(&c, &spend(id, 2025, 2, 300_000)).unwrap();
    expenses::create(&c, &spend(id, 2026, 2, 50_000)).unwrap();
    years::delete(&c, 2025).unwrap();
    assert_eq!(expenses::list_types(&c).unwrap()[0].used, 1);
}

#[test]
fn overview_mixes_both_sides() {
    let (_t, c) = fresh();
    let villas = categories::create(&c, "Villas", "#000000").unwrap();
    let unit = units::create(
        &c,
        &units::UnitInput {
            code: "V-1".into(),
            block: String::new(),
            category_id: villas,
            owner_id: None,
            active: true,
        },
    )
    .unwrap();
    payments::create(
        &c,
        &payments::PaymentInput {
            unit_id: unit,
            fiscal_year: 2026,
            amount: 100_000,
            paid_on: "2026-06-04".into(),
            method: "Virement".into(),
            reference: None,
            note: None,
            payer_name: None,
        },
    )
    .unwrap();
    let guard = add(&c, kind("Gardien", Kind::Salary, 1, "2026-05"));
    expenses::create(&c, &spend(guard, 2026, 5, 600_000)).unwrap();
    expenses::create(&c, &spend(guard, 2026, 6, 600_000)).unwrap();

    let o = ledger::overview(&c, 2026, "2026-07-01").unwrap();
    assert_eq!((o.monthly[5], o.spent_monthly[5]), (100_000, 600_000));
    let recent: Vec<_> = o
        .recent
        .iter()
        .map(|m| (m.incoming, m.date.as_str()))
        .collect();
    assert_eq!(
        recent,
        [
            (false, "2026-06-05"),
            (true, "2026-06-04"),
            (false, "2026-05-05")
        ]
    );
    // Only July: the following months have not come yet.
    let to_pay: Vec<u32> = o.to_pay.iter().map(|p| p.month).collect();
    assert_eq!(to_pay, [7]);
}
