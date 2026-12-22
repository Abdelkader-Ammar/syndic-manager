//! Tests for categories, owners, units, assets and fiscal-year repositories.
use super::*;
use crate::domain::units::parse_paste;
use crate::error::AppError;
use rusqlite::Connection;
use tempfile::TempDir;

fn fresh() -> (TempDir, Connection) {
    let t = tempfile::tempdir().unwrap();
    let c = open(&t.path().join("s.db")).unwrap();
    years::ensure(&c, 2026).unwrap();
    (t, c)
}

fn is_validation<T: std::fmt::Debug>(r: AppResult<T>) -> bool {
    matches!(r, Err(AppError::Validation(_)))
}

fn villas(c: &Connection) -> i64 {
    categories::create(c, "Villas", "#1F7A55").unwrap()
}

fn unit(code: &str, block: &str, category_id: i64) -> units::UnitInput {
    units::UnitInput {
        code: code.into(),
        block: block.into(),
        category_id,
        owner_id: None,
        active: true,
    }
}

#[test]
fn category_crud_and_fee() {
    let (_t, c) = fresh();
    let id = villas(&c);
    categories::set_fee(&c, 2026, id, 100_000).unwrap();
    let list = categories::list(&c, 2026).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Villas");
    assert_eq!(list[0].fee, Some(100_000));
    assert_eq!(list[0].unit_count, 0);

    categories::update(&c, id, "Villas isolées", "#0F6E7A").unwrap();
    assert_eq!(
        categories::list(&c, 2026).unwrap()[0].name,
        "Villas isolées"
    );
    assert_eq!(categories::list(&c, 2027).unwrap()[0].fee, None);

    categories::delete(&c, id).unwrap();
    assert!(categories::list(&c, 2026).unwrap().is_empty());
}

#[test]
fn category_duplicate_name_rejected() {
    let (_t, c) = fresh();
    villas(&c);
    assert!(is_validation(categories::create(&c, " villas ", "#000000")));
}

#[test]
fn category_delete_refused_when_used() {
    let (_t, c) = fresh();
    let id = villas(&c);
    units::create(&c, &unit("V-1", "", id)).unwrap();
    assert!(is_validation(categories::delete(&c, id)));
}

#[test]
fn fee_negative_rejected() {
    let (_t, c) = fresh();
    let id = villas(&c);
    assert!(is_validation(categories::set_fee(&c, 2026, id, -1)));
}

#[test]
fn unit_code_unique_and_trimmed() {
    let (_t, c) = fresh();
    let id = villas(&c);
    units::create(&c, &unit(" V-1 ", "", id)).unwrap();
    assert_eq!(units::list(&c).unwrap()[0].code, "V-1");
    assert!(is_validation(units::create(&c, &unit("v-1", "", id))));
    assert!(is_validation(units::create(&c, &unit("  ", "", id))));
}

#[test]
fn unit_block_derived_when_empty() {
    let (_t, c) = fresh();
    let id = villas(&c);
    units::create(&c, &unit("V-1", "", id)).unwrap();
    units::create(&c, &unit("V-2", "Nord", id)).unwrap();
    let list = units::list(&c).unwrap();
    assert_eq!(list.iter().find(|u| u.code == "V-1").unwrap().block, "V");
    assert_eq!(list.iter().find(|u| u.code == "V-2").unwrap().block, "Nord");
}

#[test]
fn owner_find_or_create_normalizes() {
    let (_t, c) = fresh();
    let a = owners::find_or_create(&c, "KARIM  Trabelsi ").unwrap();
    let b = owners::find_or_create(&c, "karim trabelsi").unwrap();
    assert_eq!(a, b);
    let list = owners::list(&c).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].full_name, "KARIM Trabelsi");
}

#[test]
fn owner_delete_unlinks_units() {
    let (_t, c) = fresh();
    let id = villas(&c);
    let o = owners::find_or_create(&c, "Karim Haddad").unwrap();
    units::create(
        &c,
        &units::UnitInput {
            owner_id: Some(o),
            ..unit("V-1", "", id)
        },
    )
    .unwrap();
    owners::delete(&c, o).unwrap();
    assert_eq!(units::list(&c).unwrap()[0].owner_id, None);
}

#[test]
fn import_creates_then_updates_by_code() {
    let (_t, c) = fresh();
    let s = units::import(
        &c,
        &parse_paste("V-1\tKarim Haddad\tVillas\nV-2\tkarim haddad\tVillas").rows,
    )
    .unwrap();
    assert_eq!(
        (
            s.units_created,
            s.units_updated,
            s.owners_created,
            s.categories_created
        ),
        (2, 0, 1, 1)
    );

    let s = units::import(&c, &parse_paste("v-1\tSalma Ben Ali\t").rows).unwrap();
    assert_eq!(
        (
            s.units_created,
            s.units_updated,
            s.owners_created,
            s.categories_created
        ),
        (0, 1, 1, 0)
    );
    let list = units::list(&c).unwrap();
    assert_eq!(list.len(), 2);
    let v1 = list.iter().find(|u| u.code == "V-1").unwrap();
    assert_eq!(v1.owner_name.as_deref(), Some("Salma Ben Ali"));
    assert_eq!(v1.category_name, "Villas");
}

#[test]
fn import_new_unit_without_category_fails_atomically() {
    let (_t, c) = fresh();
    let r = units::import(&c, &parse_paste("V-1\tA\tVillas\nV-2\tB\t").rows);
    let Err(AppError::Validation(msg)) = r else {
        panic!("expected validation error")
    };
    assert!(msg.contains("V-2"), "{msg}");
    assert!(units::list(&c).unwrap().is_empty());
    assert!(categories::list(&c, 2026).unwrap().is_empty());
}

#[test]
fn unit_delete_refused_with_payments() {
    let (_t, c) = fresh();
    let id = villas(&c);
    let u = units::create(&c, &unit("V-1", "", id)).unwrap();
    c.execute(
        "INSERT INTO payments(unit_id, fiscal_year, amount, paid_on, method, receipt_no, created_at, updated_at)
         VALUES (?1, 2026, 1000, '2026-01-02', 'Espèces', 'R-1', '', '')",
        [u],
    )
    .unwrap();
    assert!(is_validation(units::delete(&c, u)));
}

#[test]
fn open_next_copies_fees() {
    let (_t, c) = fresh();
    let id = villas(&c);
    categories::set_fee(&c, 2026, id, 100_000).unwrap();
    assert_eq!(years::open_next(&c).unwrap(), 2027);
    assert_eq!(categories::list(&c, 2027).unwrap()[0].fee, Some(100_000));
    assert_eq!(years::open_next(&c).unwrap(), 2028);
    assert_eq!(years::list(&c).unwrap(), vec![2028, 2027, 2026]);
}

#[test]
fn opening_balance_roundtrip() {
    let (_t, c) = fresh();
    years::set_opening_balance(&c, 2026, 5_000).unwrap();
    let y = years::list_detailed(&c).unwrap();
    assert_eq!(y[0].opening_balance, 5_000);
    assert!(!y[0].closed);
}

#[test]
fn logo_roundtrip_and_size_limit() {
    let (_t, c) = fresh();
    assert!(assets::get_logo(&c).unwrap().is_none());
    assets::set_logo(&c, "image/png", &[1, 2, 3]).unwrap();
    assert_eq!(
        assets::get_logo(&c).unwrap(),
        Some(("image/png".to_string(), vec![1, 2, 3]))
    );
    let big = vec![0u8; 2 * 1024 * 1024 + 1];
    assert!(is_validation(assets::set_logo(&c, "image/png", &big)));
    assets::clear_logo(&c).unwrap();
    assert!(assets::get_logo(&c).unwrap().is_none());
}

#[test]
fn logo_rejects_unknown_mime() {
    let (_t, c) = fresh();
    assert!(is_validation(assets::set_logo(&c, "application/pdf", &[1])));
}

#[test]
fn block_grouping_is_off_by_default_and_set_per_category() {
    let (_t, c) = fresh();
    let flats = categories::create(&c, "Logement collectif", "#000000").unwrap();
    let villas = categories::create(&c, "Villas", "#000000").unwrap();
    assert!(
        categories::list(&c, 2026)
            .unwrap()
            .iter()
            .all(|x| !x.group_by_block)
    );
    categories::set_group_by_block(&c, flats, true).unwrap();
    let list = categories::list(&c, 2026).unwrap();
    assert!(list.iter().find(|x| x.id == flats).unwrap().group_by_block);
    assert!(!list.iter().find(|x| x.id == villas).unwrap().group_by_block);
    units::create(&c, &unit("A-1-1", "", flats)).unwrap();
    years::ensure(&c, 2026).unwrap();
    let b = &ledger::unit_balances(&c, 2026).unwrap()[0];
    assert!(b.group_by_block);
}
