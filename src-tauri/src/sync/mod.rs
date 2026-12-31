//! Shared residence: several PCs working on the same data through an online copy (Turso).
//!
//! The local SQLite file stays the working copy, so reading never needs the network. The online
//! database holds the same tables plus a numbered log of changes:
//!
//! - **Saving** runs the change in a local transaction, collects the rows it touched and sends them
//!   as version `n + 1`. The online copy only accepts it when it is still at version `n`, i.e. when
//!   this PC had seen everything. Otherwise the change is undone, the news is fetched and the
//!   change runs again. The local transaction is committed only once the online copy has it. That is
//!   what keeps receipt numbers unique, and why saving needs the internet.
//! - **Fetching** applies the log entries this PC has not seen, or downloads everything again after
//!   a full replacement (restored backup, new schema) or when the log no longer reaches back.
//!
//! Online tables have no foreign keys or unique constraints: the rules are enforced locally, before
//! sending, on data known to be current.

pub mod http;
pub mod key;
pub mod remote;

use crate::db::{self, AppResult, now_iso};
use crate::error::AppError;
use remote::{Remote, RemoteError, Row, Rows, Stmt, Val};
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Shared tables and their primary keys.
const TABLES: &[(&str, &[&str])] = &[
    ("settings", &["key"]),
    ("assets", &["key"]),
    ("categories", &["id"]),
    ("owners", &["id"]),
    ("units", &["id"]),
    ("fiscal_years", &["year"]),
    ("year_fees", &["year", "category_id"]),
    ("unit_fee_overrides", &["year", "unit_id"]),
    ("payments", &["id"]),
    ("receipt_counters", &["year"]),
    ("expense_types", &["id"]),
    ("expenses", &["id"]),
    ("bank_readings", &["date"]),
];

/// Settings that belong to one PC: never sent, and ignored if the online copy holds them. Another PC
/// must not be able to choose where this one writes its documents.
const LOCAL_SETTINGS: &[&str] = &[
    "theme",
    "language",
    "ui_zoom",
    "sidebar_width",
    "sidebar_collapsed",
    "documents_dir",
    "setup_done",
];

/// Versions kept in the online log. A PC further behind downloads everything again.
const LOG_KEPT: i64 = 1000;
/// Log entries fetched one by one before a full download is the better choice.
const LOG_BATCH: i64 = 200;
const SCHEMA: i64 = db::migrations::LATEST as i64;

/// This PC's place in a shared residence (table `sync_state`, never sent).
#[derive(Debug, Clone)]
pub struct Shared {
    pub residence: String,
    pub host: String,
    pub device_id: String,
    pub device_name: String,
    pub version: i64,
    pub synced_at: String,
}

pub fn shared(conn: &Connection) -> AppResult<Option<Shared>> {
    Ok(conn
        .query_row(
            "SELECT residence, host, device_id, device_name, version, synced_at FROM sync_state",
            [],
            |r| {
                Ok(Shared {
                    residence: r.get(0)?,
                    host: r.get(1)?,
                    device_id: r.get(2)?,
                    device_name: r.get(3)?,
                    version: r.get(4)?,
                    synced_at: r.get(5)?,
                })
            },
        )
        .optional()?)
}

fn save_state(conn: &Connection, s: &Shared) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO sync_state(id, residence, host, device_id, device_name, version, synced_at)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
        params![s.residence, s.host, s.device_id, s.device_name, s.version, s.synced_at],
    )?;
    Ok(())
}

fn random_id(conn: &Connection) -> AppResult<String> {
    Ok(conn.query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))?)
}

fn error(key: &str) -> AppError {
    AppError::validation(key, &[])
}

impl From<RemoteError> for AppError {
    fn from(e: RemoteError) -> Self {
        match e {
            RemoteError::Offline => error("sync.offline"),
            RemoteError::Interrupted => error("sync.interrupted"),
            RemoteError::Refused => error("sync.refused"),
            RemoteError::Unknown => error("sync.missing"),
            RemoteError::Failed { message, .. } => {
                AppError::validation("sync.failed", &[("detail", &message)])
            }
        }
    }
}

// ---------------------------------------------------------------- local side: which rows changed

/// A row as it is after the change (`None`: deleted).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Change {
    table: String,
    key: Vec<Val>,
    row: Option<Row>,
}

/// Starts recording the keys of the rows that change on this connection.
fn record(conn: &Connection) -> AppResult<()> {
    conn.execute_batch("CREATE TEMP TABLE IF NOT EXISTS sync_changes(tbl, k1, k2)")?;
    for (table, pk) in TABLES {
        let key = |side: &str| {
            let second = pk
                .get(1)
                .map_or("NULL".to_string(), |k| format!("{side}.{k}"));
            format!(
                "INSERT INTO sync_changes VALUES ('{table}', {side}.{}, {second});",
                pk[0]
            )
        };
        let (old, new) = (key("OLD"), key("NEW"));
        conn.execute_batch(&format!(
            "CREATE TEMP TRIGGER IF NOT EXISTS sync_{table}_i AFTER INSERT ON main.{table} BEGIN {new} END;
             CREATE TEMP TRIGGER IF NOT EXISTS sync_{table}_u AFTER UPDATE ON main.{table} BEGIN {old} {new} END;
             CREATE TEMP TRIGGER IF NOT EXISTS sync_{table}_d AFTER DELETE ON main.{table} BEGIN {old} END;"
        ))?;
    }
    conn.execute_batch("DELETE FROM temp.sync_changes")?;
    Ok(())
}

fn stop_recording(conn: &Connection) -> AppResult<()> {
    for (table, _) in TABLES {
        conn.execute_batch(&format!(
            "DROP TRIGGER IF EXISTS temp.sync_{table}_i;
             DROP TRIGGER IF EXISTS temp.sync_{table}_u;
             DROP TRIGGER IF EXISTS temp.sync_{table}_d;"
        ))?;
    }
    conn.execute_batch("DROP TABLE IF EXISTS temp.sync_changes")?;
    Ok(())
}

fn is_local_setting(table: &str, key: &Val) -> bool {
    table == "settings" && LOCAL_SETTINGS.contains(&key.text())
}

fn where_key(pk: &[&str]) -> String {
    pk.iter()
        .map(|k| format!("{k} = ?"))
        .collect::<Vec<_>>()
        .join(" AND ")
}

fn select(conn: &Connection, sql: &str, args: &[Val]) -> AppResult<Rows> {
    let mut stmt = conn.prepare(sql)?;
    let cols: Vec<String> = stmt.column_names().map(str::to_string).collect();
    let rows = stmt
        .query_map(params_from_iter(args), |r| {
            (0..cols.len()).map(|i| Ok(r.get_ref(i)?.into())).collect()
        })?
        .collect::<Result<_, _>>()?;
    Ok(Rows { cols, rows })
}

/// The current state of every row touched since [`record`].
fn changes(conn: &Connection) -> AppResult<Vec<Change>> {
    let mut out = vec![];
    for (table, pk) in TABLES {
        let keys = select(
            conn,
            "SELECT DISTINCT k1, k2 FROM temp.sync_changes WHERE tbl = ?1",
            &[(*table).into()],
        )?;
        for mut key in keys.rows {
            key.truncate(pk.len());
            if is_local_setting(table, &key[0]) {
                continue;
            }
            let found = select(
                conn,
                &format!("SELECT * FROM main.{table} WHERE {}", where_key(pk)),
                &key,
            )?;
            let row = found
                .rows
                .into_iter()
                .next()
                .map(|r| found.cols.into_iter().zip(r).collect());
            out.push(Change {
                table: table.to_string(),
                key,
                row,
            });
        }
    }
    Ok(out)
}

fn columns(conn: &Connection, table: &str) -> AppResult<Vec<String>> {
    let rows = select(
        conn,
        "SELECT name FROM pragma_table_info(?1) ORDER BY cid",
        &[table.into()],
    )?;
    Ok(rows.rows.iter().map(|r| r[0].text().to_string()).collect())
}

fn placeholders(n: usize) -> String {
    vec!["?"; n].join(", ")
}

/// Runs `f` in a transaction with foreign keys off: rows arrive in any order and are already valid.
fn without_checks(
    conn: &Connection,
    f: impl FnOnce(&Connection) -> AppResult<()>,
) -> AppResult<()> {
    conn.pragma_update(None, "foreign_keys", "OFF")?;
    let result = (|| {
        let tx = conn.unchecked_transaction()?;
        f(&tx)?;
        tx.commit()?;
        Ok(())
    })();
    conn.pragma_update(None, "foreign_keys", "ON")?;
    result
}

fn insert_row(conn: &Connection, table: &str, known: &[String], row: &Row) -> AppResult<()> {
    if row.get("key").is_some_and(|k| is_local_setting(table, k)) {
        return Ok(());
    }
    // Columns this version does not have are ignored; columns missing online take their default.
    let cols: Vec<&String> = known.iter().filter(|c| row.contains_key(*c)).collect();
    let names = cols
        .iter()
        .map(|c| c.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    conn.execute(
        &format!(
            "INSERT INTO main.{table}({names}) VALUES ({})",
            placeholders(cols.len())
        ),
        params_from_iter(cols.iter().map(|c| &row[*c])),
    )?;
    Ok(())
}

/// Applies changes made on other PCs. Deletes first, so swapped unique values never clash.
fn apply(conn: &Connection, changes: &[Change]) -> AppResult<()> {
    let pk_of = |t: &str| TABLES.iter().find(|(name, _)| *name == t);
    for c in changes {
        if c.key.first().is_some_and(|k| is_local_setting(&c.table, k)) {
            continue;
        }
        if let Some((table, pk)) = pk_of(&c.table) {
            conn.execute(
                &format!("DELETE FROM main.{table} WHERE {}", where_key(pk)),
                params_from_iter(&c.key),
            )?;
        }
    }
    for c in changes {
        if let (Some((table, _)), Some(row)) = (pk_of(&c.table), &c.row) {
            insert_row(conn, table, &columns(conn, table)?, row)?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- online side

struct Meta {
    residence: String,
    schema: i64,
    version: i64,
}

const META: &str = "SELECT residence, schema, version FROM syndika_meta WHERE id = 1";

fn meta(rows: &Rows) -> AppResult<Meta> {
    let r = rows.rows.first().ok_or_else(|| error("sync.missing"))?;
    Ok(Meta {
        residence: r[0].text().into(),
        schema: r[1].int(),
        version: r[2].int(),
    })
}

/// Names of the tables in the online database.
fn online_tables(remote: &dyn Remote) -> Result<Vec<String>, RemoteError> {
    let rows = remote.batch(
        false,
        &[Stmt::new(
            "SELECT name FROM sqlite_master WHERE type = 'table'
             AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '_litestream%' AND name NOT LIKE 'libsql_%'",
            vec![],
        )],
    )?;
    Ok(rows[0]
        .rows
        .iter()
        .map(|r| r[0].text().to_string())
        .collect())
}

/// First statement of every write: fails unless the online copy is exactly where this PC left it.
fn log_entry(s: &Shared, base_schema: i64, kind: &str, id: &str, changes: &str) -> Stmt {
    Stmt::new(
        "INSERT INTO syndika_log(version, guard, kind, change_id, device, at, changes)
         VALUES (?, (SELECT 1 FROM syndika_meta WHERE id = 1 AND residence = ? AND schema = ? AND version = ?), ?, ?, ?, ?, ?)",
        vec![
            (s.version + 1).into(),
            s.residence.as_str().into(),
            base_schema.into(),
            s.version.into(),
            kind.into(),
            id.into(),
            s.device_name.as_str().into(),
            now_iso().as_str().into(),
            changes.into(),
        ],
    )
}

fn close_entry(version: i64) -> [Stmt; 2] {
    [
        Stmt::new(
            "UPDATE syndika_meta SET version = ?, schema = ? WHERE id = 1",
            vec![version.into(), SCHEMA.into()],
        ),
        Stmt::new(
            "DELETE FROM syndika_log WHERE version <= ?",
            vec![(version - LOG_KEPT).into()],
        ),
    ]
}

enum Sent {
    Done,
    /// Another PC saved something in the meantime.
    Behind,
}

/// Sends one transaction whose first statement is a [`log_entry`].
///
/// When the reply is lost, looks the entry up to know whether it went through, and sends again if
/// it did not. Sending twice is safe: the second copy is refused if the first one landed.
fn send(remote: &dyn Remote, id: &str, stmts: &[Stmt]) -> AppResult<Sent> {
    let landed = || -> Result<bool, RemoteError> {
        let look = Stmt::new(
            "SELECT 1 FROM syndika_log WHERE change_id = ?",
            vec![id.into()],
        );
        Ok(!remote.batch(false, &[look])?[0].rows.is_empty())
    };
    let mut unsure = false;
    for attempt in 0..4 {
        if attempt > 0 {
            let pause = if cfg!(test) { 1 } else { 700 };
            std::thread::sleep(std::time::Duration::from_millis(pause));
        }
        if unsure {
            match landed() {
                Ok(true) => return Ok(Sent::Done),
                Ok(false) => {}
                Err(_) => continue,
            }
        }
        match remote.batch(true, stmts) {
            Ok(_) => return Ok(Sent::Done),
            Err(RemoteError::Interrupted) => unsure = true,
            // Lost after a first attempt that may have landed: keep looking.
            Err(RemoteError::Offline) if unsure => {}
            Err(RemoteError::Failed { index, message }) => {
                let behind = match index {
                    Some(0) => message.contains("constraint"),
                    // Another PC was writing at that very moment.
                    None => message.contains("locked") || message.contains("BUSY"),
                    _ => false,
                };
                if !behind {
                    return Err(RemoteError::Failed { index, message }.into());
                }
                if unsure {
                    match landed() {
                        Ok(true) => return Ok(Sent::Done),
                        Ok(false) => {}
                        Err(_) => continue,
                    }
                }
                return Ok(Sent::Behind);
            }
            Err(e) => return Err(e.into()),
        }
    }
    Err(RemoteError::Interrupted.into())
}

/// Statements that recreate the online tables from this PC's data.
fn full_copy(conn: &Connection) -> AppResult<Vec<Stmt>> {
    let mut out = vec![];
    for (table, pk) in TABLES {
        let info = select(
            conn,
            "SELECT name, type FROM pragma_table_info(?1) ORDER BY cid",
            &[(*table).into()],
        )?;
        let cols = info
            .rows
            .iter()
            .map(|r| format!("{} {}", r[0].text(), r[1].text()))
            .collect::<Vec<_>>()
            .join(", ");
        out.push(Stmt::new(format!("DROP TABLE IF EXISTS {table}"), vec![]));
        out.push(Stmt::new(
            format!(
                "CREATE TABLE {table}({cols}, PRIMARY KEY ({}))",
                pk.join(", ")
            ),
            vec![],
        ));
        let mut data = select(conn, &format!("SELECT * FROM main.{table}"), &[])?;
        if *table == "settings" {
            let k = data.cols.iter().position(|c| c == "key").unwrap_or(0);
            data.rows.retain(|r| !is_local_setting(table, &r[k]));
        }
        let one = format!("({})", placeholders(data.cols.len()));
        for chunk in data.rows.chunks(50) {
            out.push(Stmt::new(
                format!(
                    "INSERT INTO {table}({}) VALUES {}",
                    data.cols.join(", "),
                    vec![one.as_str(); chunk.len()].join(", ")
                ),
                chunk.concat(),
            ));
        }
    }
    Ok(out)
}

/// Replaces the online copy with this PC's data (restored backup, new schema).
fn replace_online(
    conn: &Connection,
    remote: &dyn Remote,
    s: &mut Shared,
    base_schema: i64,
) -> AppResult<Sent> {
    let id = random_id(conn)?;
    let mut stmts = vec![log_entry(s, base_schema, "full", &id, "[]")];
    stmts.extend(full_copy(conn)?);
    stmts.extend(close_entry(s.version + 1));
    let sent = send(remote, &id, &stmts)?;
    if let Sent::Done = sent {
        s.version += 1;
        s.synced_at = now_iso();
        save_state(conn, s)?;
    }
    Ok(sent)
}

/// Replaces this PC's data with the online copy, keeping the settings that belong to the PC.
fn download(conn: &Connection, remote: &dyn Remote, s: &mut Shared) -> AppResult<()> {
    let present = online_tables(remote)?;
    if !present.iter().any(|t| t == "syndika_meta") {
        return Err(error("sync.missing"));
    }
    let tables: Vec<&str> = TABLES
        .iter()
        .map(|(t, _)| *t)
        .filter(|t| present.iter().any(|p| p == t))
        .collect();
    let mut stmts = vec![Stmt::new(META, vec![])];
    stmts.extend(
        tables
            .iter()
            .map(|t| Stmt::new(format!("SELECT * FROM {t}"), vec![])),
    );
    let mut results = remote.batch(false, &stmts)?;
    let data = results.split_off(1);
    let m = meta(&results[0])?;
    if m.schema > SCHEMA {
        return Err(error("sync.outdated"));
    }
    let mut next = s.clone();
    next.residence = m.residence;
    next.version = m.version;
    next.synced_at = now_iso();
    without_checks(conn, |tx| {
        for (table, _) in TABLES {
            if *table == "settings" {
                tx.execute(
                    &format!(
                        "DELETE FROM main.settings WHERE key NOT IN ({})",
                        placeholders(LOCAL_SETTINGS.len())
                    ),
                    params_from_iter(LOCAL_SETTINGS),
                )?;
            } else {
                tx.execute(&format!("DELETE FROM main.{table}"), [])?;
            }
        }
        for (table, rows) in tables.iter().zip(data) {
            let known = columns(tx, table)?;
            for r in rows.rows {
                let row: Row = rows.cols.iter().cloned().zip(r).collect();
                insert_row(tx, table, &known, &row)?;
            }
        }
        save_state(tx, &next)
    })?;
    *s = next;
    Ok(())
}

// ---------------------------------------------------------------- fetching

/// What the online copy has that this PC has not seen.
pub struct News {
    since: i64,
    meta: Meta,
    log: Vec<(i64, String, String)>,
}

/// Network part of a sync: does not touch the local database, so the app stays usable meanwhile.
pub fn fetch(remote: &dyn Remote, s: &Shared) -> AppResult<News> {
    let results = remote
        .batch(
            false,
            &[
                Stmt::new(META, vec![]),
                Stmt::new(
                    format!(
                        "SELECT version, kind, changes FROM syndika_log WHERE version > ? ORDER BY version LIMIT {LOG_BATCH}"
                    ),
                    vec![s.version.into()],
                ),
            ],
        )
        .map_err(|e| match e {
            RemoteError::Failed { ref message, .. } if message.contains("no such table") => {
                error("sync.missing")
            }
            e => e.into(),
        })?;
    Ok(News {
        since: s.version,
        meta: meta(&results[0])?,
        log: results[1]
            .rows
            .iter()
            .map(|r| (r[0].int(), r[1].text().into(), r[2].text().into()))
            .collect(),
    })
}

/// Local part of a sync. Returns whether the data changed. Does nothing if this PC saved something
/// since the news was fetched: the next sync picks it up.
pub fn integrate(conn: &Connection, remote: &dyn Remote, news: News) -> AppResult<bool> {
    let Some(mut s) = shared(conn)? else {
        return Ok(false);
    };
    if news.since != s.version {
        return Ok(false);
    }
    let m = &news.meta;
    if m.residence != s.residence {
        return Err(error("sync.other_residence"));
    }
    if m.schema > SCHEMA {
        return Err(error("sync.outdated"));
    }
    let mut changed = false;
    if m.version != s.version {
        let complete = m.version - s.version == news.log.len() as i64
            && news
                .log
                .iter()
                .enumerate()
                .all(|(i, (v, kind, _))| *v == s.version + 1 + i as i64 && kind == "rows");
        let parsed: Option<Vec<Vec<Change>>> = complete
            .then(|| {
                news.log
                    .iter()
                    .map(|(_, _, c)| serde_json::from_str(c).ok())
                    .collect()
            })
            .flatten();
        match parsed {
            Some(entries) => {
                let mut next = s.clone();
                next.version = m.version;
                next.synced_at = now_iso();
                without_checks(conn, |tx| {
                    for e in &entries {
                        apply(tx, e)?;
                    }
                    save_state(tx, &next)
                })?;
                s = next;
            }
            None => {
                // The online copy went back in time (restored on Turso): keep what this PC had.
                if m.version < s.version {
                    safety_copy(conn)?;
                }
                download(conn, remote, &mut s)?;
            }
        }
        changed = true;
    } else {
        s.synced_at = now_iso();
        save_state(conn, &s)?;
    }
    // This PC was updated first: bring the online copy to the new schema.
    if m.schema < SCHEMA {
        // What was just fetched comes from an older app: it needs the same repair as this PC's data.
        if m.schema < 5 {
            conn.execute_batch(db::migrations::V5)?;
        }
        replace_online(conn, remote, &mut s, m.schema)?;
    }
    Ok(changed)
}

fn safety_copy(conn: &Connection) -> AppResult<()> {
    if let Some(path) = conn.path().filter(|p| !p.is_empty()) {
        db::snapshot(conn, std::path::Path::new(path), "avant-restauration")?;
    }
    Ok(())
}

fn pull(conn: &Connection, remote: &dyn Remote) -> AppResult<bool> {
    match shared(conn)? {
        Some(s) => integrate(conn, remote, fetch(remote, &s)?),
        None => Ok(false),
    }
}

// ---------------------------------------------------------------- saving

/// Runs a change and saves it here and online, or nowhere. `f` may run several times (each time on
/// fresher data) and must only touch the database. Changes that concern this PC only (theme,
/// window) are saved without the network.
pub fn write<T>(
    conn: &Connection,
    remote: &dyn Fn() -> AppResult<Arc<dyn Remote>>,
    f: impl Fn(&Connection) -> AppResult<T>,
) -> AppResult<T> {
    for _ in 0..6 {
        let Some(mut s) = shared(conn)? else {
            return db::savepoint(conn, || f(conn));
        };
        record(conn)?;
        let tx = conn.unchecked_transaction()?;
        let out = f(&tx)?;
        let changes = changes(&tx)?;
        if changes.is_empty() {
            tx.commit()?;
            return Ok(out);
        }
        let remote = remote()?;
        let id = random_id(&tx)?;
        let json = serde_json::to_string(&changes)
            .map_err(|e| AppError::validation("sync.failed", &[("detail", &e.to_string())]))?;
        let mut stmts = vec![log_entry(&s, SCHEMA, "rows", &id, &json)];
        for c in &changes {
            stmts.push(mirror(c));
        }
        stmts.extend(close_entry(s.version + 1));
        match send(&*remote, &id, &stmts)? {
            Sent::Done => {
                s.version += 1;
                s.synced_at = now_iso();
                save_state(&tx, &s)?;
                tx.commit()?;
                return Ok(out);
            }
            Sent::Behind => {
                drop(tx);
                pull(conn, &*remote)?;
            }
        }
    }
    Err(error("sync.busy"))
}

/// The same change on the online tables.
fn mirror(c: &Change) -> Stmt {
    match &c.row {
        Some(row) => {
            let names = row.keys().cloned().collect::<Vec<_>>().join(", ");
            Stmt::new(
                format!(
                    "INSERT OR REPLACE INTO {}({names}) VALUES ({})",
                    c.table,
                    placeholders(row.len())
                ),
                row.values().cloned().collect(),
            )
        }
        None => {
            let pk = TABLES
                .iter()
                .find(|(t, _)| *t == c.table)
                .map_or(&[][..], |(_, pk)| pk);
            Stmt::new(
                format!("DELETE FROM {} WHERE {}", c.table, where_key(pk)),
                c.key.clone(),
            )
        }
    }
}

// ---------------------------------------------------------------- sharing, joining, leaving

/// Uploads this residence to an empty online database.
pub fn share(
    conn: &Connection,
    remote: &dyn Remote,
    host: &str,
    device_id: &str,
    device_name: &str,
) -> AppResult<()> {
    let present = online_tables(remote)?;
    if present.iter().any(|t| t == "syndika_meta") {
        return Err(error("sync.already_used"));
    }
    if !present.is_empty() {
        return Err(error("sync.not_empty"));
    }
    let s = Shared {
        residence: random_id(conn)?,
        host: host.into(),
        device_id: device_id.into(),
        device_name: device_name.into(),
        version: 1,
        synced_at: now_iso(),
    };
    let mut stmts = vec![
        Stmt::new(
            "CREATE TABLE syndika_meta(id INTEGER PRIMARY KEY, residence TEXT NOT NULL, schema INTEGER NOT NULL, version INTEGER NOT NULL)",
            vec![],
        ),
        Stmt::new(
            "CREATE TABLE syndika_log(version INTEGER PRIMARY KEY, guard INTEGER NOT NULL, kind TEXT NOT NULL,
                                      change_id TEXT NOT NULL, device TEXT NOT NULL, at TEXT NOT NULL, changes TEXT NOT NULL)",
            vec![],
        ),
        Stmt::new(
            "INSERT INTO syndika_meta(id, residence, schema, version) VALUES (1, ?, ?, 1)",
            vec![s.residence.as_str().into(), SCHEMA.into()],
        ),
    ];
    stmts.extend(full_copy(conn)?);
    match remote.batch(true, &stmts) {
        Ok(_) => {}
        Err(RemoteError::Interrupted) => {
            let there = remote.batch(false, &[Stmt::new(META, vec![])]);
            if !there.is_ok_and(|r| meta(&r[0]).is_ok_and(|m| m.residence == s.residence)) {
                return Err(RemoteError::Interrupted.into());
            }
        }
        Err(e) => return Err(e.into()),
    }
    save_state(conn, &s)
}

/// Replaces this PC's data with a shared residence.
pub fn join(
    conn: &Connection,
    remote: &dyn Remote,
    host: &str,
    device_id: &str,
    device_name: &str,
) -> AppResult<()> {
    let mut s = Shared {
        residence: String::new(),
        host: host.into(),
        device_id: device_id.into(),
        device_name: device_name.into(),
        version: 0,
        synced_at: String::new(),
    };
    download(conn, remote, &mut s)?;
    conn.execute(
        "INSERT OR REPLACE INTO settings(key, value) VALUES ('setup_done', '1')",
        [],
    )?;
    Ok(())
}

/// Stops sharing on this PC. Its data stays, and so does the online copy.
pub fn leave(conn: &Connection) -> AppResult<()> {
    stop_recording(conn)?;
    conn.execute("DELETE FROM sync_state", [])?;
    Ok(())
}

/// Restores a backup. In a shared residence it replaces the data for everyone, or nothing changes.
pub fn restore(
    conn: &mut Connection,
    remote: &dyn Fn() -> AppResult<Arc<dyn Remote>>,
    db_path: &std::path::Path,
    src: &std::path::Path,
) -> AppResult<std::path::PathBuf> {
    let Some(_) = shared(conn)? else {
        let safety = db::backup::restore(conn, db_path, src)?;
        // A backup made while sharing must not bring the link back.
        leave(conn)?;
        return Ok(safety);
    };
    let remote = remote()?;
    pull(conn, &*remote)?;
    let mut s = shared(conn)?.ok_or_else(|| error("sync.missing"))?;
    stop_recording(conn)?;
    let safety = db::backup::restore(conn, db_path, src)?;
    let sent = save_state(conn, &s).and_then(|()| replace_online(conn, &*remote, &mut s, SCHEMA));
    match sent {
        Ok(Sent::Done) => Ok(safety),
        other => {
            db::backup::overwrite(conn, &safety)?;
            other?;
            Err(error("sync.busy"))
        }
    }
}

pub fn new_device_id(conn: &Connection) -> AppResult<String> {
    random_id(conn)
}

#[cfg(test)]
mod tests;
