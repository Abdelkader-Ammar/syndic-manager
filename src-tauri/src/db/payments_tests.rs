//! Payments, ledger and previous-year tests.
use super::*;
use crate::domain::dues::Status;
use crate::error::AppError;
use rusqlite::Connection;
use tempfile::TempDir;

struct Fixture {
    _t: TempDir,
    c: Connection,
    villas: i64,
    v1: i64,
    v2: i64,
}

/// Residence: 2025 + 2026, category Villas (100 DT in 2026, 90 DT in 2025), units V-1 (Karim), V-2 (no owner).
fn fixture() -> Fixture {
    let t = tempfile::tempdir().unwrap();
    let c = open(&t.path().join("s.db")).unwrap();
    years::ensure(&c, 2025).unwrap();
    years::ensure(&c, 2026).unwrap();
    settings::set_many(
        &c,
        &[("receipt_prefix".to_string(), "VJ".to_string())].into(),
    )
    .unwrap();
    let villas = categories::create(&c, "Villas", "#000000").unwrap();
    categories::set_fee(&c, 2026, villas, 100_000).unwrap();
    categories::set_fee(&c, 2025, villas, 90_000).unwrap();
    let karim = owners::find_or_create(&c, "Karim Haddad").unwrap();
    let unit = |code: &str, owner_id| units::UnitInput {
        code: code.into(),
        block: String::new(),
        category_id: villas,
        owner_id,
        active: true,
    };
    let v1 = units::create(&c, &unit("V-1", Some(karim))).unwrap();
    let v2 = units::create(&c, &unit("V-2", None)).unwrap();
    Fixture {
        _t: t,
        c,
        villas,
        v1,
        v2,
    }
}

fn pay(unit_id: i64, year: i32, amount: i64) -> payments::PaymentInput {
    payments::PaymentInput {
        unit_id,
        fiscal_year: year,
        amount,
        paid_on: format!("{year}-03-01"),
        method: "Virement".into(),
        reference: None,
        note: None,
        payer_name: None,
    }
}

fn is_validation<T: std::fmt::Debug>(r: AppResult<T>, key: &str) -> bool {
    matches!(r, Err(AppError::Validation(ref m)) if m.starts_with(key))
}

#[test]
fn receipt_numbers_are_sequential_per_year_and_never_reused() {
    let f = fixture();
    let a = payments::create(&f.c, &pay(f.v1, 2026, 50_000)).unwrap();
    let b = payments::create(&f.c, &pay(f.v2, 2026, 50_000)).unwrap();
    assert_eq!(a.receipt_no, "VJ-2026-0001");
    assert_eq!(b.receipt_no, "VJ-2026-0002");
    payments::void(&f.c, b.id, "Erreur de saisie").unwrap();
    let c = payments::create(&f.c, &pay(f.v2, 2026, 10_000)).unwrap();
    assert_eq!(c.receipt_no, "VJ-2026-0003");
    let d = payments::create(&f.c, &pay(f.v1, 2025, 10_000)).unwrap();
    assert_eq!(d.receipt_no, "VJ-2025-0001");
}

#[test]
fn receipt_number_skips_one_already_taken() {
    let f = fixture();
    f.c.execute(
        "INSERT INTO payments(unit_id, fiscal_year, amount, paid_on, method, receipt_no, created_at, updated_at)
         VALUES (?1, 2026, 1000, '2026-01-01', 'Espèces', 'VJ-2026-0001', '', '')",
        [f.v1],
    )
    .unwrap();
    assert_eq!(
        payments::create(&f.c, &pay(f.v1, 2026, 1000))
            .unwrap()
            .receipt_no,
        "VJ-2026-0002"
    );
}

#[test]
fn payer_defaults_to_current_owner_and_can_be_overridden() {
    let f = fixture();
    assert_eq!(
        payments::create(&f.c, &pay(f.v1, 2026, 1000))
            .unwrap()
            .payer_name
            .as_deref(),
        Some("Karim Haddad")
    );
    let mut input = pay(f.v1, 2026, 1000);
    input.payer_name = Some("Salma Ben Ali".into());
    assert_eq!(
        payments::create(&f.c, &input)
            .unwrap()
            .payer_name
            .as_deref(),
        Some("Salma Ben Ali")
    );
}

#[test]
fn invalid_payments_rejected() {
    let f = fixture();
    assert!(is_validation(
        payments::create(&f.c, &pay(f.v1, 2026, 0)),
        "payment.amount_positive"
    ));
    assert!(is_validation(
        payments::create(&f.c, &pay(f.v1, 2026, -5)),
        "payment.amount_positive"
    ));
    let mut bad_date = pay(f.v1, 2026, 1000);
    bad_date.paid_on = "2026-13-40".into();
    assert!(is_validation(
        payments::create(&f.c, &bad_date),
        "payment.invalid_date"
    ));
    assert!(is_validation(
        payments::create(&f.c, &pay(f.v1, 2030, 1000)),
        "payment.unknown_year"
    ));
}

#[test]
fn edit_keeps_receipt_number_and_void_blocks_edits() {
    let f = fixture();
    let p = payments::create(&f.c, &pay(f.v1, 2026, 50_000)).unwrap();
    let edited = payments::update(&f.c, p.id, &pay(f.v1, 2026, 60_000)).unwrap();
    assert_eq!(edited.receipt_no, p.receipt_no);
    assert_eq!(edited.amount, 60_000);
    let voided = payments::void(&f.c, p.id, "Doublon").unwrap();
    assert!(voided.voided);
    assert_eq!(voided.void_reason.as_deref(), Some("Doublon"));
    assert!(is_validation(
        payments::update(&f.c, p.id, &pay(f.v1, 2026, 1)),
        "payment.voided"
    ));
}

#[test]
fn balances_use_fees_overrides_and_skip_voided() {
    let f = fixture();
    payments::create(&f.c, &pay(f.v1, 2026, 40_000)).unwrap();
    let v = payments::create(&f.c, &pay(f.v1, 2026, 60_000)).unwrap();
    payments::void(&f.c, v.id, "x").unwrap();
    f.c.execute(
        "INSERT INTO unit_fee_overrides(year, unit_id, amount) VALUES (2026, ?1, 0)",
        [f.v2],
    )
    .unwrap();

    let b = ledger::unit_balances(&f.c, 2026).unwrap();
    let v1 = b.iter().find(|u| u.code == "V-1").unwrap();
    assert_eq!(
        (v1.due, v1.paid, v1.remaining, v1.status),
        (100_000, 40_000, 60_000, Status::Partial)
    );
    let v2 = b.iter().find(|u| u.code == "V-2").unwrap();
    assert_eq!((v2.due, v2.status), (0, Status::Exempt));
}

#[test]
fn inactive_unit_has_no_due() {
    let f = fixture();
    units::update(
        &f.c,
        f.v2,
        &units::UnitInput {
            code: "V-2".into(),
            block: String::new(),
            category_id: f.villas,
            owner_id: None,
            active: false,
        },
    )
    .unwrap();
    let b = ledger::unit_balances(&f.c, 2026).unwrap();
    assert_eq!(b.iter().find(|u| u.code == "V-2").unwrap().due, 0);
}

#[test]
fn arrears_accumulate_from_earlier_years() {
    let f = fixture();
    payments::create(&f.c, &pay(f.v1, 2025, 30_000)).unwrap(); // 60 DT unpaid in 2025
    let b = ledger::unit_balances(&f.c, 2026).unwrap();
    assert_eq!(b.iter().find(|u| u.code == "V-1").unwrap().arrears, 60_000);
    assert_eq!(b.iter().find(|u| u.code == "V-2").unwrap().arrears, 90_000);
    let b25 = ledger::unit_balances(&f.c, 2025).unwrap();
    assert_eq!(b25.iter().find(|u| u.code == "V-1").unwrap().arrears, 0);
}

#[test]
fn owner_summary_sums_units() {
    let f = fixture();
    let karim =
        f.c.query_row("SELECT owner_id FROM units WHERE id = ?1", [f.v1], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap();
    units::update(
        &f.c,
        f.v2,
        &units::UnitInput {
            code: "V-2".into(),
            block: String::new(),
            category_id: f.villas,
            owner_id: Some(karim),
            active: true,
        },
    )
    .unwrap();
    payments::create(&f.c, &pay(f.v1, 2026, 100_000)).unwrap();
    let s = ledger::owner_summaries(&f.c, 2026).unwrap();
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].units, vec!["V-1".to_string(), "V-2".to_string()]);
    assert_eq!(
        (s[0].due, s[0].paid, s[0].status),
        (200_000, 100_000, Status::Partial)
    );
}

#[test]
fn year_summary_totals() {
    let f = fixture();
    years::set_opening_balance(&f.c, 2025, 5_000).unwrap();
    payments::create(&f.c, &pay(f.v1, 2025, 90_000)).unwrap();
    payments::create(&f.c, &pay(f.v1, 2026, 100_000)).unwrap();
    let s = ledger::year_summary(&f.c, 2026).unwrap();
    assert_eq!(s.collected, 100_000);
    assert_eq!(s.outstanding, 100_000); // V-2
    assert_eq!(s.arrears, 90_000); // V-2 in 2025
    assert_eq!(s.balance, 5_000 + 90_000 + 100_000);
    assert_eq!(
        (
            s.units_paid,
            s.units_partial,
            s.units_unpaid,
            s.units_exempt
        ),
        (1, 0, 1, 0)
    );
}

#[test]
fn history_grid_has_every_year_and_payment_dates() {
    let f = fixture();
    payments::create(&f.c, &pay(f.v1, 2025, 90_000)).unwrap();
    let h = ledger::history(&f.c).unwrap();
    assert_eq!(h.years, vec![2025, 2026]);
    let v1 = h.rows.iter().find(|r| r.code == "V-1").unwrap();
    assert_eq!(v1.cells[0].status, Status::Paid);
    assert_eq!(v1.cells[0].dates, vec!["2025-03-01".to_string()]);
    assert_eq!(v1.cells[1].status, Status::Unpaid);
}

#[test]
fn open_previous_adds_year_before_earliest_with_fees() {
    let f = fixture();
    assert_eq!(years::open_previous(&f.c).unwrap(), 2024);
    assert_eq!(categories::list(&f.c, 2024).unwrap()[0].fee, Some(90_000));
    assert_eq!(years::open_previous(&f.c).unwrap(), 2023);
    assert_eq!(years::list(&f.c).unwrap(), vec![2026, 2025, 2024, 2023]);
}

#[test]
fn overview_months_categories_recent_and_follow_up() {
    let f = fixture();
    let mut p = pay(f.v1, 2026, 60_000);
    p.paid_on = "2026-02-10".into();
    payments::create(&f.c, &p).unwrap();
    let mut p = pay(f.v1, 2026, 40_000);
    p.paid_on = "2026-05-03".into();
    payments::create(&f.c, &p).unwrap();
    // Paid early for 2026 (December 2025): counted in January of the 2026 chart.
    let mut p = pay(f.v2, 2026, 30_000);
    p.paid_on = "2025-12-20".into();
    let early = payments::create(&f.c, &p).unwrap();
    // Voided payments never count.
    let gone = payments::create(&f.c, &pay(f.v2, 2026, 5_000)).unwrap();
    payments::void(&f.c, gone.id, "Erreur").unwrap();
    payments::create(&f.c, &pay(f.v1, 2025, 90_000)).unwrap();

    let o = ledger::overview(&f.c, 2026).unwrap();
    assert_eq!(o.monthly.len(), 12);
    assert_eq!(o.monthly[0], 30_000);
    assert_eq!(o.monthly[1], 60_000);
    assert_eq!(o.monthly[4], 40_000);
    assert_eq!(o.monthly.iter().sum::<i64>(), o.summary.collected);

    let prev = o.previous.expect("2025 exists");
    assert_eq!(prev.year, 2025);
    assert_eq!(prev.due, 180_000);
    assert_eq!(prev.monthly[2], 90_000);

    assert_eq!(o.categories.len(), 1);
    let c = &o.categories[0];
    assert_eq!(
        (c.id, c.units, c.due, c.collected, c.remaining, c.unpaid),
        (f.villas, 2, 200_000, 130_000, 70_000, 1)
    );

    assert_eq!(o.recent.len(), 3);
    assert_eq!(o.recent[0].paid_on, "2026-05-03");
    assert_eq!(o.recent[2].receipt_no, early.receipt_no);

    // V-2 owes 70 DT this year and 90 DT from 2025.
    assert_eq!(o.to_follow_count, 1);
    assert_eq!(o.to_follow[0].code, "V-2");
    assert_eq!(
        (o.to_follow[0].remaining, o.to_follow[0].arrears),
        (70_000, 90_000)
    );
}

#[test]
fn overview_of_first_year_has_no_previous() {
    let f = fixture();
    assert!(ledger::overview(&f.c, 2025).unwrap().previous.is_none());
}

#[test]
fn edit_cannot_move_a_payment_to_another_year() {
    let f = fixture();
    let p = payments::create(&f.c, &pay(f.v1, 2026, 50_000)).unwrap();
    assert!(is_validation(
        payments::update(&f.c, p.id, &pay(f.v1, 2025, 50_000)),
        "payment.year_locked"
    ));
    assert!(payments::update(&f.c, p.id, &pay(f.v1, 2026, 60_000)).is_ok());
}

#[test]
fn deleting_a_year_removes_everything_recorded_in_it() {
    let f = fixture();
    let kept = payments::create(&f.c, &pay(f.v1, 2026, 50_000)).unwrap();
    payments::create(&f.c, &pay(f.v1, 2025, 90_000)).unwrap();
    let voided = payments::create(&f.c, &pay(f.v2, 2025, 10_000)).unwrap();
    payments::void(&f.c, voided.id, "Erreur").unwrap();

    assert_eq!(years::delete(&f.c, 2025).unwrap(), 2);
    assert_eq!(years::list(&f.c).unwrap(), vec![2026]);
    assert!(payments::list_year(&f.c, 2025).unwrap().is_empty());
    assert_eq!(payments::list_year(&f.c, 2026).unwrap()[0].id, kept.id);
    let fees: i64 =
        f.c.query_row(
            "SELECT count(*) FROM year_fees WHERE year = 2025",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(fees, 0);
    let counters: i64 =
        f.c.query_row(
            "SELECT count(*) FROM receipt_counters WHERE year = 2025",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(counters, 0);
}

#[test]
fn deleting_the_earliest_year_keeps_its_opening_balance() {
    let f = fixture();
    years::set_opening_balance(&f.c, 2025, 1_500_000).unwrap();
    years::delete(&f.c, 2025).unwrap();
    let d = years::list_detailed(&f.c).unwrap();
    assert_eq!((d[0].year, d[0].opening_balance), (2026, 1_500_000));
}

#[test]
fn the_last_year_and_unknown_years_cannot_be_deleted() {
    let f = fixture();
    assert!(is_validation(years::delete(&f.c, 2019), "year.unknown"));
    years::delete(&f.c, 2025).unwrap();
    assert!(is_validation(years::delete(&f.c, 2026), "year.last"));
    assert_eq!(years::list(&f.c).unwrap(), vec![2026]);
}
