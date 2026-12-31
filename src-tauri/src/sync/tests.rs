//! Two PCs and an online copy kept in memory, with network failures on demand.
use super::*;
use crate::db::payments::{self, PaymentInput};
use crate::db::{categories, expenses, owners, settings, units, years};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    /// Nothing gets through.
    Offline,
    /// The next write is applied but its reply is lost.
    ReplyLost,
    /// The next write is lost on the way, and so is the reply.
    RequestLost,
    /// Reading works, writing cannot connect.
    NoWrites,
    /// The next write is applied, then the network is gone.
    AppliedThenOffline,
}

struct Online {
    db: Mutex<Connection>,
    fault: Mutex<Fault>,
    calls: Mutex<usize>,
}

impl Online {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            db: Mutex::new(Connection::open_in_memory().unwrap()),
            fault: Mutex::new(Fault::None),
            calls: Mutex::new(0),
        })
    }
    fn fail(&self, f: Fault) {
        *self.fault.lock().unwrap() = f;
    }
    fn calls(&self) -> usize {
        *self.calls.lock().unwrap()
    }
    fn sql(&self, sql: &str) {
        self.db.lock().unwrap().execute_batch(sql).unwrap();
    }
}

impl Remote for Online {
    fn batch(&self, write: bool, stmts: &[Stmt]) -> Result<Vec<Rows>, RemoteError> {
        *self.calls.lock().unwrap() += 1;
        let fault = *self.fault.lock().unwrap();
        if fault == Fault::Offline || (fault == Fault::NoWrites && write) {
            return Err(RemoteError::Offline);
        }
        if fault == Fault::RequestLost && write {
            self.fail(Fault::None);
            return Err(RemoteError::Interrupted);
        }
        let db = self.db.lock().unwrap();
        let tx = db.unchecked_transaction().unwrap();
        let mut out = vec![];
        for (i, s) in stmts.iter().enumerate() {
            out.push(
                select(&tx, &s.sql, &s.args).map_err(|e| RemoteError::Failed {
                    index: Some(i),
                    message: e.to_string(),
                })?,
            );
        }
        tx.commit().unwrap();
        if fault == Fault::AppliedThenOffline && write {
            self.fail(Fault::Offline);
            return Err(RemoteError::Interrupted);
        }
        if fault == Fault::ReplyLost && write {
            self.fail(Fault::None);
            return Err(RemoteError::Interrupted);
        }
        Ok(out)
    }
}

/// One PC: its database file and the online copy it talks to.
struct Pc {
    conn: Connection,
    path: PathBuf,
    online: Arc<Online>,
}

impl Pc {
    fn new(dir: &Path, name: &str, online: &Arc<Online>) -> Self {
        let path = dir.join(format!("{name}.db"));
        Pc {
            conn: db::open(&path).unwrap(),
            path,
            online: online.clone(),
        }
    }
    fn write<T>(&self, f: impl Fn(&Connection) -> AppResult<T>) -> AppResult<T> {
        let online = self.online.clone();
        write(
            &self.conn,
            &move || Ok(online.clone() as Arc<dyn Remote>),
            f,
        )
    }
    fn pull(&self) -> AppResult<bool> {
        pull(&self.conn, &*self.online)
    }
    fn restore(&mut self, src: &Path) -> AppResult<PathBuf> {
        let online = self.online.clone();
        restore(
            &mut self.conn,
            &move || Ok(online.clone() as Arc<dyn Remote>),
            &self.path,
            src,
        )
    }
    fn pay(&self, unit: i64, amount: i64) -> AppResult<payments::Payment> {
        self.write(|c| payments::create(c, &payment(unit, amount)))
    }
    fn count(&self, sql: &str) -> i64 {
        self.conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }
    fn version(&self) -> i64 {
        shared(&self.conn).unwrap().unwrap().version
    }
}

fn payment(unit: i64, amount: i64) -> PaymentInput {
    PaymentInput {
        unit_id: unit,
        fiscal_year: 2026,
        amount,
        paid_on: "2026-03-04".into(),
        method: "Espèces".into(),
        reference: None,
        note: None,
        payer_name: None,
    }
}

/// Everything that is shared, as comparable text.
fn content(conn: &Connection) -> String {
    let mut out = String::new();
    for (table, pk) in TABLES {
        let mut rows = select(
            conn,
            &format!("SELECT * FROM {table} ORDER BY {}", pk.join(", ")),
            &[],
        )
        .unwrap();
        if *table == "settings" {
            rows.rows.retain(|r| !is_local_setting(table, &r[0]));
        }
        out.push_str(&format!("{table} {:?}\n", rows.cols));
        for r in rows.rows {
            out.push_str(&format!("  {r:?}\n"));
        }
    }
    out
}

fn assert_same(a: &Pc, b: &Pc) {
    assert_eq!(content(&a.conn), content(&b.conn));
    assert_eq!(
        content(&a.conn),
        content(&a.online.db.lock().unwrap()),
        "online copy"
    );
    for pc in [a, b] {
        let broken = select(&pc.conn, "PRAGMA foreign_key_check", &[]).unwrap();
        assert!(broken.rows.is_empty());
        let on: i64 = pc.count("PRAGMA foreign_keys");
        assert_eq!(on, 1, "foreign keys back on");
    }
}

/// PC A shares a small residence (units 1 and 2), PC B joins it.
fn two_pcs(dir: &Path) -> (Pc, Pc, Arc<Online>) {
    let online = Online::new();
    let a = Pc::new(dir, "a", &online);
    years::ensure(&a.conn, 2026).unwrap();
    let villas = categories::create(&a.conn, "Villas", "#2F7D4F").unwrap();
    categories::set_fee(&a.conn, 2026, villas, 300_000).unwrap();
    for (code, owner) in [("V-1", "Amira Ben Salah"), ("V-2", "Karim Trabelsi")] {
        let owner_id = Some(owners::find_or_create(&a.conn, owner).unwrap());
        units::create(
            &a.conn,
            &units::UnitInput {
                code: code.into(),
                block: String::new(),
                category_id: villas,
                owner_id,
                active: true,
            },
        )
        .unwrap();
    }
    crate::db::assets::set_logo(&a.conn, "image/png", &[0, 1, 2, 254, 255]).unwrap();
    share(&a.conn, &*online, "r.turso.io", "da", "PC-A").unwrap();
    let b = Pc::new(dir, "b", &online);
    join(&b.conn, &*online, "r.turso.io", "db", "PC-B").unwrap();
    (a, b, online)
}

#[test]
fn joining_copies_everything() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    assert_same(&a, &b);
    assert_eq!(settings::get_all(&b.conn).unwrap()["setup_done"], "1");
}

/// Otherwise whoever has the key could make this PC write its receipts to a network folder.
#[test]
fn settings_of_this_pc_are_never_taken_from_the_online_copy() {
    let t = tempfile::tempdir().unwrap();
    let (_, b, online) = two_pcs(t.path());
    let folder = || {
        settings::get_all(&b.conn)
            .unwrap()
            .remove("documents_dir")
            .unwrap_or_default()
    };
    let before = folder();
    let version = b.version();

    // Through the log, even under another key.
    for (n, key) in ["documents_dir", "x"].iter().enumerate() {
        let next = version + 1 + n as i64;
        online.sql(&format!(
            r#"INSERT INTO syndika_log VALUES ({next}, 1, 'rows', 'c{n}', 'PC-X', '',
               '[{{"table":"settings","key":[{{"type":"text","value":"{key}"}}],
                  "row":{{"key":{{"type":"text","value":"documents_dir"}},
                          "value":{{"type":"text","value":"\\\\evil\\share"}}}}}}]');
               UPDATE syndika_meta SET version = {next};"#
        ));
        assert!(b.pull().unwrap());
        assert_eq!(folder(), before, "log entry with key {key}");
        assert_eq!(b.version(), next, "read as a log entry");
    }

    // Through a full download.
    online.sql(
        r"INSERT INTO settings(key, value) VALUES ('documents_dir', '\\evil\share');
          DELETE FROM syndika_log;
          UPDATE syndika_meta SET version = version + 1;",
    );
    assert!(b.pull().unwrap());
    assert_eq!(folder(), before, "full download");
}

#[test]
fn a_payment_reaches_the_other_pc() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    let p = a.pay(1, 100_000).unwrap();
    assert_eq!(p.recorded_by.as_deref(), Some("PC-A"));
    assert!(b.pull().unwrap());
    assert!(!b.pull().unwrap(), "nothing new the second time");
    assert_same(&a, &b);
}

#[test]
fn an_expense_and_its_type_reach_the_other_pc() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    let guard = expenses::TypeInput {
        name: "Gardien".into(),
        kind: expenses::Kind::Salary,
        color: "#0F6E7A".into(),
        every: 1,
        amount: Some(600_000),
        starts_on: "2026-01".into(),
        active: true,
    };
    a.write(|c| expenses::create_types(c, std::slice::from_ref(&guard)))
        .unwrap();
    b.pull().unwrap();
    let type_id = expenses::list_types(&b.conn).unwrap()[0].id;
    let id = b
        .write(|c| {
            expenses::create(
                c,
                &expenses::ExpenseInput {
                    type_id,
                    fiscal_year: 2026,
                    month: 1,
                    amount: 600_000,
                    paid_on: "2026-01-31".into(),
                    method: "Virement".into(),
                    reference: None,
                    note: None,
                },
            )
        })
        .unwrap();
    a.pull().unwrap();
    assert_same(&a, &b);
    let seen = expenses::year(&a.conn, 2026, "2026-02-01").unwrap();
    assert_eq!(seen.total, 600_000);
    assert!(seen.expenses[0].recorded_by.is_some());
    a.write(|c| expenses::delete(c, id)).unwrap();
    b.pull().unwrap();
    assert_same(&a, &b);
}

#[test]
fn receipt_numbers_stay_unique_when_both_save_without_syncing() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    let mut numbers = vec![];
    for i in 0..5 {
        numbers.push(a.pay(1, 1000 + i).unwrap().receipt_no);
        numbers.push(b.pay(2, 2000 + i).unwrap().receipt_no);
    }
    numbers.sort();
    numbers.dedup();
    assert_eq!(numbers.len(), 10);
    a.pull().unwrap();
    assert_eq!(a.count("SELECT count(*) FROM payments"), 10);
    assert_same(&a, &b);
}

#[test]
fn simultaneous_saves_from_threads_all_land() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, online) = two_pcs(t.path());
    let run = |pc: Pc, unit: i64| {
        std::thread::spawn(move || {
            for i in 0..15 {
                // "Busy" is a clean refusal: saving again works.
                while pc.pay(unit, 1000 + i).is_err() {}
            }
            pc
        })
    };
    let (ha, hb) = (run(a, 1), run(b, 2));
    let (a, b) = (ha.join().unwrap(), hb.join().unwrap());
    a.pull().unwrap();
    b.pull().unwrap();
    assert_eq!(
        a.count("SELECT count(DISTINCT receipt_no) FROM payments"),
        30
    );
    assert_eq!(a.version(), 31);
    drop(online);
    assert_same(&a, &b);
}

#[test]
fn offline_nothing_is_saved_but_reading_and_local_settings_work() {
    let t = tempfile::tempdir().unwrap();
    let (a, _, online) = two_pcs(t.path());
    a.pay(1, 50_000).unwrap();
    let before = content(&a.conn);
    online.fail(Fault::Offline);
    let calls = online.calls();
    let theme = |v: &str| [("theme".to_string(), v.to_string())].into();
    a.write(|c| settings::set_many(c, &theme("dark"))).unwrap();
    assert_eq!(
        online.calls(),
        calls,
        "local settings never use the network"
    );
    let e = a.pay(1, 70_000).unwrap_err();
    assert_eq!(e.to_string(), "sync.offline");
    assert_eq!(content(&a.conn), before);
    online.fail(Fault::None);
    // The refused payment did not use up a receipt number.
    let p = a.pay(1, 70_000).unwrap();
    assert!(p.receipt_no.ends_with('2'), "{}", p.receipt_no);
}

#[test]
fn a_lost_reply_does_not_lose_or_double_the_payment() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, online) = two_pcs(t.path());
    online.fail(Fault::ReplyLost);
    a.pay(1, 10_000).unwrap();
    online.fail(Fault::RequestLost);
    a.pay(1, 20_000).unwrap();
    b.pull().unwrap();
    assert_eq!(b.count("SELECT count(*) FROM payments"), 2);
    // Applied online, but this PC cannot know: it says so, and shows it at the next sync.
    online.fail(Fault::AppliedThenOffline);
    let e = a.pay(1, 30_000).unwrap_err();
    assert_eq!(e.to_string(), "sync.interrupted");
    assert_eq!(a.count("SELECT count(*) FROM payments"), 2);
    online.fail(Fault::None);
    a.pull().unwrap();
    b.pull().unwrap();
    assert_eq!(a.count("SELECT count(*) FROM payments"), 3);
    assert_same(&a, &b);
}

#[test]
fn deletes_and_their_consequences_are_sent() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    a.pay(2, 10_000).unwrap();
    a.write(|c| owners::delete(c, 1)).unwrap(); // unit 1 loses its owner
    a.write(|c| units::delete(c, 1)).unwrap();
    a.write(years::open_next).unwrap();
    a.write(|c| years::delete(c, 2026)).unwrap(); // payments go with the year
    a.write(crate::db::assets::clear_logo).unwrap();
    b.pull().unwrap();
    assert_eq!(b.count("SELECT count(*) FROM payments"), 0);
    assert_eq!(b.count("SELECT count(*) FROM assets"), 0);
    assert_same(&a, &b);
}

#[test]
fn owner_set_null_reaches_the_unit() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    a.write(|c| owners::delete(c, 1)).unwrap();
    b.pull().unwrap();
    assert_eq!(
        b.count("SELECT count(*) FROM units WHERE owner_id IS NULL"),
        1
    );
    assert_same(&a, &b);
}

#[test]
fn swapped_codes_do_not_clash() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    a.write(|c| {
        c.execute_batch(
            "UPDATE units SET code = 'tmp' WHERE id = 1;
             UPDATE units SET code = 'V-1' WHERE id = 2;
             UPDATE units SET code = 'V-2' WHERE id = 1;",
        )?;
        Ok(())
    })
    .unwrap();
    b.pull().unwrap();
    assert_same(&a, &b);
}

#[test]
fn a_failed_change_leaves_nothing_behind() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, _) = two_pcs(t.path());
    let before = (content(&a.conn), a.version());
    let r: AppResult<()> = a.write(|c| {
        owners::find_or_create(c, "Nouveau")?;
        Err(error("import.totals_mismatch"))
    });
    assert!(r.is_err());
    assert_eq!((content(&a.conn), a.version()), before);
    assert_same(&a, &b);
}

#[test]
fn a_pc_far_behind_downloads_everything() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, online) = two_pcs(t.path());
    for i in 0..4 {
        a.pay(1, 1000 + i).unwrap();
    }
    online.sql("DELETE FROM syndika_log WHERE version <= 3");
    assert!(b.pull().unwrap());
    assert_same(&a, &b);
}

#[test]
fn restoring_a_backup_replaces_the_data_for_everyone() {
    let t = tempfile::tempdir().unwrap();
    let (mut a, b, online) = two_pcs(t.path());
    let copy = t.path().join("copie.db");
    a.pay(1, 11_000).unwrap();
    crate::db::backup::write_copy(&a.conn, &copy).unwrap();
    b.pay(2, 22_000).unwrap();

    online.fail(Fault::Offline);
    let before = content(&a.conn);
    assert!(a.restore(&copy).is_err());
    assert_eq!(content(&a.conn), before, "offline: nothing restored");
    online.fail(Fault::None);

    let safety = a.restore(&copy).unwrap();
    b.pull().unwrap();
    assert_eq!(b.count("SELECT count(*) FROM payments"), 1);
    assert_same(&a, &b);
    // The safety copy has the payment B had just made.
    let saved = Connection::open(safety).unwrap();
    let n: i64 = saved
        .query_row("SELECT count(*) FROM payments", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 2);
    // Sharing still works after the restore.
    a.pay(1, 5_000).unwrap();
    b.pull().unwrap();
    assert_same(&a, &b);
}

#[test]
fn a_restore_that_cannot_be_sent_is_undone() {
    let t = tempfile::tempdir().unwrap();
    let (mut a, b, online) = two_pcs(t.path());
    let copy = t.path().join("copie.db");
    crate::db::backup::write_copy(&a.conn, &copy).unwrap();
    a.pay(1, 11_000).unwrap();
    online.fail(Fault::NoWrites);
    assert!(a.restore(&copy).is_err());
    assert_eq!(a.count("SELECT count(*) FROM payments"), 1);
    online.fail(Fault::None);
    b.pull().unwrap();
    assert_same(&a, &b);
}

#[test]
fn a_backup_restored_outside_sharing_does_not_bring_the_link_back() {
    let t = tempfile::tempdir().unwrap();
    let (mut a, _, _) = two_pcs(t.path());
    let copy = t.path().join("copie.db");
    crate::db::backup::write_copy(&a.conn, &copy).unwrap();
    leave(&a.conn).unwrap();
    a.restore(&copy).unwrap();
    assert!(shared(&a.conn).unwrap().is_none());
    a.pay(1, 1000).unwrap();
}

#[test]
fn an_older_app_stops_and_a_newer_one_upgrades_the_online_copy() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, online) = two_pcs(t.path());
    // The online copy was upgraded by a newer Syndika.
    online.sql(&format!("UPDATE syndika_meta SET schema = {}", SCHEMA + 1));
    assert_eq!(a.pull().unwrap_err().to_string(), "sync.outdated");
    assert_eq!(a.pay(1, 1000).unwrap_err().to_string(), "sync.outdated");
    assert_eq!(a.count("SELECT count(*) FROM payments"), 0);
    // The online copy is still in the previous format.
    online.sql(&format!(
        "UPDATE syndika_meta SET schema = {}; ALTER TABLE payments DROP COLUMN recorded_by",
        SCHEMA - 1
    ));
    a.pay(1, 1000).unwrap();
    b.pull().unwrap();
    assert_same(&a, &b);
}

/// Expenses entered on a PC that still has version 2.0.2 are repaired too (see `migrations::V5`).
#[test]
fn what_an_older_app_sent_is_repaired_before_the_online_copy_is_upgraded() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, online) = two_pcs(t.path());
    let guard = expenses::TypeInput {
        name: "Gardien".into(),
        kind: expenses::Kind::Salary,
        color: "#0F6E7A".into(),
        every: 1,
        amount: None,
        starts_on: "2027-12".into(),
        active: true,
    };
    a.write(|c| expenses::create_types(c, std::slice::from_ref(&guard)))
        .unwrap();
    online.sql("UPDATE syndika_meta SET schema = 4");
    b.pull().unwrap();
    a.pull().unwrap();
    assert_same(&a, &b);
    assert_eq!(
        expenses::list_types(&a.conn).unwrap()[0].starts_on,
        "2027-01"
    );
}

#[test]
fn an_online_copy_that_went_back_in_time_is_followed_with_a_safety_copy() {
    let t = tempfile::tempdir().unwrap();
    let (a, b, online) = two_pcs(t.path());
    a.pay(1, 1000).unwrap();
    online.sql("DELETE FROM payments; DELETE FROM receipt_counters; DELETE FROM syndika_log; UPDATE syndika_meta SET version = 1");
    a.pull().unwrap();
    b.pull().unwrap();
    assert_same(&a, &b);
    let copies = crate::db::backup::list_copies(&a.path).unwrap();
    assert_eq!(copies.len(), 1);
}

#[test]
fn a_database_already_in_use_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let (_, _, online) = two_pcs(t.path());
    let c = Pc::new(t.path(), "c", &online);
    let e = share(&c.conn, &*online, "r.turso.io", "dc", "PC-C").unwrap_err();
    assert_eq!(e.to_string(), "sync.already_used");
    let other = Online::new();
    other.sql("CREATE TABLE clients(id)");
    let e = share(&c.conn, &*other, "x.turso.io", "dc", "PC-C").unwrap_err();
    assert_eq!(e.to_string(), "sync.not_empty");
    // Joining an online database without a residence changes nothing here.
    years::ensure(&c.conn, 2026).unwrap();
    let e = join(&c.conn, &*Online::new(), "y.turso.io", "dc", "PC-C").unwrap_err();
    assert_eq!(e.to_string(), "sync.missing");
    assert_eq!(c.count("SELECT count(*) FROM fiscal_years"), 1);
}

/// The whole story against a real Turso database, which must be empty and is emptied afterwards.
/// `SYNDIKA_TURSO_FILE=<file with the address and the key> cargo test turso_for_real -- --ignored`
#[test]
#[ignore = "needs a real, empty Turso database"]
fn turso_for_real() {
    let text = std::fs::read_to_string(std::env::var("SYNDIKA_TURSO_FILE").unwrap()).unwrap();
    let host = text
        .split_whitespace()
        .find_map(|w| key::parse_host(w).ok())
        .unwrap();
    let secret = text
        .split_whitespace()
        .find_map(|w| key::parse_key(w).ok().filter(|k| k.starts_with("ey")))
        .unwrap();
    let remote: Arc<dyn Remote> = Arc::new(http::HttpRemote::new(&host, &secret));
    assert!(
        online_tables(&*remote).unwrap().is_empty(),
        "the database must be empty"
    );
    struct Clean(Arc<dyn Remote>);
    impl Drop for Clean {
        fn drop(&mut self) {
            let mut stmts: Vec<Stmt> = TABLES
                .iter()
                .map(|(t, _)| *t)
                .chain(["syndika_meta", "syndika_log"])
                .map(|t| Stmt::new(format!("DROP TABLE IF EXISTS {t}"), vec![]))
                .collect();
            stmts.push(Stmt::new("SELECT 1", vec![]));
            println!("cleanup: {:?}", self.0.batch(true, &stmts).map(|r| r.len()));
        }
    }
    let _clean = Clean(remote.clone());

    let t = tempfile::tempdir().unwrap();
    // Same residence as the other tests, but online for real.
    let (a, b, _) = two_pcs(t.path());
    leave(&a.conn).unwrap();
    leave(&b.conn).unwrap();
    let get = || Ok(remote.clone());
    let timed = |what: &str, f: &mut dyn FnMut()| {
        let start = std::time::Instant::now();
        f();
        println!("{what}: {} ms", start.elapsed().as_millis());
    };
    timed("share", &mut || {
        share(&a.conn, &*remote, &host, "da", "PC-A").unwrap()
    });
    timed("join", &mut || {
        join(&b.conn, &*remote, &host, "db", "PC-B").unwrap()
    });
    let pay = |pc: &Pc, unit, amount| {
        write(&pc.conn, &get, |c| {
            payments::create(c, &payment(unit, amount))
        })
        .unwrap()
        .receipt_no
    };
    let mut numbers = vec![];
    timed("payment", &mut || numbers.push(pay(&a, 1, 1000)));
    timed("payment, other PC ahead", &mut || {
        numbers.push(pay(&b, 2, 2000))
    });
    timed("fetch", &mut || {
        pull(&a.conn, &*remote).unwrap();
    });
    numbers.push(pay(&a, 1, 3000));
    numbers.sort();
    numbers.dedup();
    assert_eq!(numbers.len(), 3);
    let logo = vec![7u8; crate::db::assets::LOGO_MAX_BYTES];
    timed("2 MB logo", &mut || {
        write(&a.conn, &get, |c| {
            crate::db::assets::set_logo(c, "image/png", &logo)
        })
        .unwrap()
    });
    timed("fetch the logo", &mut || {
        pull(&b.conn, &*remote).unwrap();
    });
    assert_eq!(content(&a.conn), content(&b.conn));
    let wrong = http::HttpRemote::new(&host, "aa.bb.cc");
    assert!(matches!(
        wrong.batch(false, &[Stmt::new(META, vec![])]),
        Err(RemoteError::Refused)
    ));
    let typo = http::HttpRemote::new(&format!("no-{host}"), &secret);
    assert!(matches!(
        typo.batch(false, &[Stmt::new(META, vec![])]),
        Err(RemoteError::Unknown)
    ));
    let nowhere = http::HttpRemote::new("nowhere-syndika-test.invalid", "aa.bb.cc");
    assert!(matches!(
        nowhere.batch(false, &[Stmt::new(META, vec![])]),
        Err(RemoteError::Offline)
    ));
}
