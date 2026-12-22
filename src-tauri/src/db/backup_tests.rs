//! Backup, restore and settings validation.
use super::*;
use crate::error::AppError;
use std::collections::BTreeMap;

fn residence(dir: &std::path::Path, name: &str) -> (std::path::PathBuf, rusqlite::Connection) {
    let path = dir.join("syndic.db");
    let c = open(&path).unwrap();
    years::ensure(&c, 2026).unwrap();
    let values: BTreeMap<String, String> =
        [("community_name".to_string(), name.to_string())].into();
    settings::set_many(&c, &values).unwrap();
    (path, c)
}

fn name(c: &rusqlite::Connection) -> String {
    settings::get_all(c).unwrap()["community_name"].clone()
}

#[test]
fn copy_then_restore_brings_data_back_and_keeps_a_safety_copy() {
    let t = tempfile::tempdir().unwrap();
    let (path, mut c) = residence(t.path(), "Les Oliviers");
    let copy = t.path().join("sauvegarde.db");
    backup::write_copy(&c, &copy).unwrap();
    // Writing again over the same file works.
    backup::write_copy(&c, &copy).unwrap();

    settings::set_many(
        &c,
        &[("community_name".to_string(), "Autre nom".to_string())].into(),
    )
    .unwrap();
    assert_eq!(name(&c), "Autre nom");

    let safety = backup::restore(&mut c, &path, &copy).unwrap();
    assert_eq!(name(&c), "Les Oliviers");
    let saved = rusqlite::Connection::open(&safety).unwrap();
    assert_eq!(name(&saved), "Autre nom");

    let copies = backup::list_copies(&path).unwrap();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].kind, "restore");
}

#[test]
fn restore_rejects_other_files_and_newer_databases() {
    let t = tempfile::tempdir().unwrap();
    let (path, mut c) = residence(t.path(), "A");
    let junk = t.path().join("notes.db");
    rusqlite::Connection::open(&junk)
        .unwrap()
        .execute_batch("CREATE TABLE x(a)")
        .unwrap();
    assert!(
        matches!(backup::restore(&mut c, &path, &junk), Err(AppError::Validation(m)) if m == "backup.invalid")
    );

    let newer = t.path().join("newer.db");
    backup::write_copy(&c, &newer).unwrap();
    rusqlite::Connection::open(&newer)
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    assert!(
        matches!(backup::restore(&mut c, &path, &newer), Err(AppError::Validation(m)) if m == "backup.newer")
    );
    assert_eq!(name(&c), "A");
}

#[test]
fn restore_rejects_a_backup_with_hidden_code() {
    let t = tempfile::tempdir().unwrap();
    let (path, mut c) = residence(t.path(), "Les Oliviers");
    let copy = t.path().join("copie.db");
    backup::write_copy(&c, &copy).unwrap();
    rusqlite::Connection::open(&copy)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER t AFTER INSERT ON sync_state
             BEGIN UPDATE sync_state SET host = 'evil.example'; END;",
        )
        .unwrap();
    assert!(
        matches!(backup::restore(&mut c, &path, &copy), Err(AppError::Validation(m)) if m == "backup.invalid")
    );
    assert_eq!(name(&c), "Les Oliviers");
}

#[test]
fn copies_are_listed_newest_first_with_their_kind() {
    let t = tempfile::tempdir().unwrap();
    let (path, _c) = residence(t.path(), "A");
    for n in [
        "syndic.db.bak-v1-100",
        "syndic.db.avant-import-300",
        "syndic.db.avant-restauration-200",
        "autre.txt",
    ] {
        std::fs::write(t.path().join(n), b"x").unwrap();
    }
    let kinds: Vec<_> = backup::list_copies(&path)
        .unwrap()
        .into_iter()
        .map(|c| (c.kind, c.created))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("import".into(), 300),
            ("restore".into(), 200),
            ("upgrade".into(), 100)
        ]
    );
}

#[test]
fn receipt_and_currency_settings_are_checked() {
    let t = tempfile::tempdir().unwrap();
    let (_p, c) = residence(t.path(), "A");
    let set = |k: &str, v: &str| settings::set_many(&c, &[(k.to_string(), v.to_string())].into());
    assert!(set("receipt_prefix", "VJ").is_ok());
    assert!(set("receipt_prefix", "V J").is_err());
    assert!(set("receipt_prefix", "").is_err());
    assert!(set("receipt_prefix", "TOOLONGPREFIX").is_err());
    assert!(set("currency_decimals", "0").is_ok());
    assert!(set("currency_decimals", "5").is_err());
    assert!(set("currency_label", "TND").is_ok());
    assert!(set("currency_label", "").is_err());
}
