//! The balance follows the bank from the day it was typed.
use super::expenses::{self, ExpenseInput, Kind, TypeInput};
use super::*;
use rusqlite::params;
use tempfile::TempDir;

const TODAY: &str = "2027-06-01";

struct Fixture {
    _t: TempDir,
    c: Connection,
    unit: i64,
    guard: i64,
}

fn fixture() -> Fixture {
    let t = tempfile::tempdir().unwrap();
    let c = open(&t.path().join("s.db")).unwrap();
    years::ensure(&c, 2026).unwrap();
    years::ensure(&c, 2027).unwrap();
    let villas = categories::create(&c, "Villas", "#000000").unwrap();
    let input = units::UnitInput {
        code: "V-1".into(),
        block: String::new(),
        category_id: villas,
        owner_id: None,
        active: true,
    };
    let unit = units::create(&c, &input).unwrap();
    let input = TypeInput {
        name: "Gardien".into(),
        kind: Kind::Salary,
        color: "#0F6E7A".into(),
        every: 1,
        amount: None,
        starts_on: "2026-01".into(),
        active: true,
    };
    expenses::create_types(&c, &[input]).unwrap();
    let guard = expenses::list_types(&c).unwrap()[0].id;
    Fixture {
        _t: t,
        c,
        unit,
        guard,
    }
}

impl Fixture {
    fn receive(&self, fiscal_year: i32, paid_on: &str, amount: i64) -> i64 {
        let input = payments::PaymentInput {
            unit_id: self.unit,
            fiscal_year,
            amount,
            paid_on: paid_on.into(),
            method: "Virement".into(),
            reference: None,
            note: None,
            payer_name: None,
        };
        payments::create(&self.c, &input).unwrap().id
    }
    fn spend(&self, fiscal_year: i32, paid_on: &str, amount: i64) {
        let input = ExpenseInput {
            type_id: self.guard,
            fiscal_year,
            month: 12,
            amount,
            paid_on: paid_on.into(),
            method: "Virement".into(),
            reference: None,
            note: None,
        };
        expenses::create(&self.c, &input).unwrap();
    }
    fn at(&self, day: &str) -> Option<i64> {
        bank::balance(&self.c, day).unwrap()
    }
}

#[test]
fn without_a_reading_it_starts_at_zero_and_carries_on() {
    let f = fixture();
    f.receive(2026, "2026-03-01", 100);
    f.spend(2026, "2026-04-01", 30);
    f.receive(2027, "2027-01-10", 50);
    assert_eq!(f.at("2026-12-31"), Some(70));
    assert_eq!(f.at("2027-12-31"), Some(120));
}

/// A year of payments whose expenses were never recorded, then everything tracked from a day on.
#[test]
fn a_reading_makes_up_for_what_was_not_recorded_before_it() {
    let f = fixture();
    f.receive(2026, "2026-03-01", 9_000);
    f.receive(2026, "2026-12-23", 500);
    bank::set(&f.c, "2026-12-23", 4_000, TODAY).unwrap();
    assert_eq!(f.at("2026-12-23"), Some(4_000));
    // Paid the same day, after the balance was typed.
    f.spend(2026, "2026-12-23", 600);
    assert_eq!(f.at("2026-12-31"), Some(3_400));
    // A late payment for 2026 and an early one for 2028 both reach the bank in 2027.
    f.receive(2026, "2027-02-01", 100);
    years::ensure(&f.c, 2028).unwrap();
    f.receive(2028, "2027-12-20", 200);
    let voided = f.receive(2027, "2027-03-01", 5_000);
    payments::void(&f.c, voided, "Erreur").unwrap();
    let s = ledger::year_summary(&f.c, 2027).unwrap();
    assert_eq!((s.opening, s.balance), (Some(3_400), Some(3_700)));
    // Before the first reading nobody knows.
    assert_eq!(years::opening(&f.c, 2026).unwrap(), None);
}

#[test]
fn a_new_reading_corrects_from_its_day_and_leaves_the_past() {
    let f = fixture();
    bank::set(&f.c, "2026-12-31", 1_000, TODAY).unwrap();
    f.receive(2027, "2027-02-01", 100);
    bank::set(&f.c, "2027-03-01", 1_080, TODAY).unwrap();
    assert_eq!(f.at("2027-02-28"), Some(1_100));
    assert_eq!(f.at("2027-04-01"), Some(1_080));
    // Same day again: replaced.
    bank::set(&f.c, "2027-03-01", 1_090, TODAY).unwrap();
    assert_eq!(bank::readings(&f.c).unwrap().len(), 2);
    bank::delete(&f.c, "2027-03-01").unwrap();
    assert_eq!(f.at("2027-04-01"), Some(1_100));
}

#[test]
fn a_reading_cannot_be_in_the_future() {
    let f = fixture();
    assert!(bank::set(&f.c, "2027-06-02", 1, TODAY).is_err());
    assert!(bank::set(&f.c, "2027-13-01", 1, TODAY).is_err());
}

/// The opening balance of version 1.1 keeps the same figures.
#[test]
fn the_former_opening_balance_becomes_a_reading() {
    let mut c = Connection::open_in_memory().unwrap();
    let all = migrations::migrations();
    all.to_version(&mut c, 3).unwrap();
    for (year, opening) in [(2025, 5_000), (2026, 0)] {
        c.execute(
            "INSERT INTO fiscal_years(year, opening_balance, opened_at) VALUES (?1, ?2, '2025-01-01T00:00:00Z')",
            params![year, opening],
        )
        .unwrap();
    }
    all.to_latest(&mut c).unwrap();
    let r = bank::readings(&c).unwrap();
    assert_eq!(
        (r.len(), &*r[0].date, r[0].amount),
        (1, "2024-12-31", 5_000)
    );
    assert_eq!(years::opening(&c, 2026).unwrap(), Some(5_000));
}
