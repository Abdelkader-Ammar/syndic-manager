use super::*;
use crate::error::AppError;
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::path::Path;
use tempfile::TempDir;

fn tmp() -> TempDir {
    tempfile::tempdir().expect("tempdir")
}

fn backups_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".bak-"))
        .collect()
}

#[test]
fn open_creates_file_and_parent_dir() {
    let t = tmp();
    let path = t
        .path()
        .join("nested")
        .join("SyndicManager")
        .join("syndic.db");
    let _conn = open(&path).unwrap();
    assert!(path.exists());
}

#[test]
fn open_twice_is_idempotent_and_no_backup() {
    let t = tmp();
    let path = t.path().join("syndic.db");
    {
        let conn = open(&path).unwrap();
        settings::set_many(
            &conn,
            &BTreeMap::from([("community_name".into(), "Test".into())]),
        )
        .unwrap();
    }
    let conn = open(&path).unwrap();
    assert_eq!(settings::get_all(&conn).unwrap()["community_name"], "Test");
    assert!(backups_in(t.path()).is_empty());
}

#[test]
fn open_backs_up_older_version() {
    let t = tmp();
    let path = t.path().join("syndic.db");
    {
        let c = Connection::open(&path).unwrap();
        c.execute_batch("CREATE TABLE legacy(x INTEGER); INSERT INTO legacy VALUES (1);")
            .unwrap();
    }
    let _conn = open(&path).unwrap();
    let backups = backups_in(t.path());
    assert_eq!(backups.len(), 1, "{backups:?}");
    assert!(backups[0].starts_with("syndic.db.bak-v0-"));
}

#[test]
fn open_new_file_makes_no_backup() {
    let t = tmp();
    let _conn = open(&t.path().join("syndic.db")).unwrap();
    assert!(backups_in(t.path()).is_empty());
}

#[test]
fn schema_has_all_tables() {
    let t = tmp();
    let conn = open(&t.path().join("syndic.db")).unwrap();
    for table in [
        "settings",
        "assets",
        "categories",
        "owners",
        "units",
        "fiscal_years",
        "year_fees",
        "unit_fee_overrides",
        "payments",
        "receipt_counters",
    ] {
        let n: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1",
                [table],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1, "missing table {table}");
    }
    let v: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(v as usize, migrations::LATEST);
}

#[test]
fn payments_amount_must_be_positive() {
    let t = tmp();
    let conn = open(&t.path().join("syndic.db")).unwrap();
    years::ensure(&conn, 2026).unwrap();
    conn.execute(
        "INSERT INTO categories(name, color, sort_order) VALUES ('Villas', '#000000', 0)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO units(code, category_id, block, sort_order) VALUES ('V-1', 1, 'V', 0)",
        [],
    )
    .unwrap();
    let res = conn.execute(
        "INSERT INTO payments(unit_id, fiscal_year, amount, paid_on, method, receipt_no, created_at, updated_at)
         VALUES (1, 2026, 0, '2026-01-01', 'Espèces', 'R-1', '', '')",
        [],
    );
    assert!(res.is_err());
}

#[test]
fn settings_defaults_present() {
    let t = tmp();
    let conn = open(&t.path().join("syndic.db")).unwrap();
    let s = settings::get_all(&conn).unwrap();
    assert_eq!(s["accent_color"], "#2F55D4");
    assert_eq!(s["currency_decimals"], "3");
    assert_eq!(s["currency_label"], "DT");
    assert_eq!(s["theme"], "system");
    assert_eq!(s["community_name"], "");
    // Interface preferences: empty language = follow Windows.
    assert_eq!(s["language"], "");
    assert_eq!(s["ui_zoom"], "1");
    assert_eq!(s["sidebar_width"], "248");
    assert_eq!(s["sidebar_collapsed"], "0");
}

#[test]
fn settings_set_and_read_back() {
    let t = tmp();
    let conn = open(&t.path().join("syndic.db")).unwrap();
    let patch = BTreeMap::from([
        ("accent_color".to_string(), "#E8772E".to_string()),
        ("community_name".to_string(), "Résidence Test".to_string()),
    ]);
    settings::set_many(&conn, &patch).unwrap();
    let s = settings::get_all(&conn).unwrap();
    assert_eq!(s["accent_color"], "#E8772E");
    assert_eq!(s["community_name"], "Résidence Test");
}

#[test]
fn settings_reject_unknown_key() {
    let t = tmp();
    let conn = open(&t.path().join("syndic.db")).unwrap();
    let err =
        settings::set_many(&conn, &BTreeMap::from([("hack".into(), "x".into())])).unwrap_err();
    assert!(matches!(err, AppError::InvalidSetting(ref k) if k == "hack"));
    // nothing partially written
    assert!(!settings::get_all(&conn).unwrap().contains_key("hack"));
}

#[test]
fn years_ensure_is_idempotent_and_list_desc() {
    let t = tmp();
    let conn = open(&t.path().join("syndic.db")).unwrap();
    years::ensure(&conn, 2026).unwrap();
    years::ensure(&conn, 2027).unwrap();
    years::ensure(&conn, 2026).unwrap();
    assert_eq!(years::list(&conn).unwrap(), vec![2027, 2026]);
}

#[test]
fn snapshot_writes_a_named_copy_next_to_the_database() {
    let t = tmp();
    let path = t.path().join("syndic.db");
    let conn = open(&path).unwrap();
    settings::set_many(
        &conn,
        &BTreeMap::from([("community_name".into(), "Copie".into())]),
    )
    .unwrap();
    let copy = snapshot(&conn, &path, "avant-import").unwrap();
    assert!(
        copy.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("syndic.db.avant-import-")
    );
    let restored = Connection::open(&copy).unwrap();
    let name: String = restored
        .query_row(
            "SELECT value FROM settings WHERE key = 'community_name'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(name, "Copie");
}

/// Opens a real database copy: `SYNDIC_MIGRATE_DB=… cargo test migrate_real_copy -- --ignored`.
#[test]
#[ignore]
fn migrate_real_copy() {
    let path =
        std::path::PathBuf::from(std::env::var_os("SYNDIC_MIGRATE_DB").expect("SYNDIC_MIGRATE_DB"));
    open(&path).unwrap();
    let dir = path.parent().unwrap();
    println!("{:?}", backups_in(dir));
    assert_eq!(backups_in(dir).len(), 1);
}
