//! Shared residence (Paramètres › Données): share, join, sync, leave.

use crate::db;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::sync::{self, http::HttpRemote, key};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub shared: bool,
    pub host: String,
    pub device_name: String,
    /// Last time this PC was known to be up to date (ISO 8601, UTC).
    pub synced_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResult {
    /// Data from another PC arrived: the pages must reload.
    pub changed: bool,
    pub status: SyncStatus,
}

fn status(state: &AppState) -> AppResult<SyncStatus> {
    Ok(match sync::shared(&*state.conn()?)? {
        Some(s) => SyncStatus {
            shared: true,
            host: s.host,
            device_name: s.device_name,
            synced_at: Some(s.synced_at),
        },
        None => SyncStatus {
            shared: false,
            host: String::new(),
            device_name: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()),
            synced_at: None,
        },
    })
}

fn device_name(name: &str) -> AppResult<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > 40 {
        return Err(AppError::validation("sync.device_name", &[]));
    }
    Ok(name)
}

#[tauri::command(async)]
pub fn sync_status(state: State<'_, AppState>) -> AppResult<SyncStatus> {
    status(&state)
}

/// Uploads this residence to an empty Turso database. The key goes to Windows Credential Manager.
#[tauri::command(async)]
pub fn sync_share(
    state: State<'_, AppState>,
    address: String,
    key: String,
    device: String,
) -> AppResult<SyncStatus> {
    let (host, secret, device) = (
        key::parse_host(&address)?,
        key::parse_key(&key)?,
        device_name(&device)?,
    );
    {
        let conn = state.conn()?;
        if sync::shared(&conn)?.is_some() {
            return Err(AppError::validation("sync.already_shared", &[]));
        }
        connect(&conn, &secret, |id| {
            db::snapshot(&conn, &state.data_dir.join(crate::DB_FILE), "avant-partage")?;
            sync::share(&conn, &HttpRemote::new(&host, &secret), &host, id, &device)
        })?;
    }
    status(&state)
}

/// Replaces this PC's data with the residence of an invitation code, after a safety copy.
#[tauri::command(async)]
pub fn sync_join(
    state: State<'_, AppState>,
    code: String,
    device: String,
) -> AppResult<SyncStatus> {
    let (host, secret) = key::parse_invite(&code)?;
    let device = device_name(&device)?;
    {
        let conn = state.conn()?;
        if sync::shared(&conn)?.is_some() {
            return Err(AppError::validation("sync.already_shared", &[]));
        }
        connect(&conn, &secret, |id| {
            let units: i64 = conn.query_row("SELECT count(*) FROM units", [], |r| r.get(0))?;
            if units > 0 {
                db::snapshot(&conn, &state.data_dir.join(crate::DB_FILE), "avant-partage")?;
            }
            sync::join(&conn, &HttpRemote::new(&host, &secret), &host, id, &device)
        })?;
    }
    status(&state)
}

/// Saves the key first (without it the link would be useless), and removes it if `f` fails.
fn connect(
    conn: &rusqlite::Connection,
    secret: &str,
    f: impl FnOnce(&str) -> AppResult<()>,
) -> AppResult<()> {
    let id = sync::new_device_id(conn)?;
    key::save(&id, secret)?;
    f(&id).inspect_err(|_| {
        let _ = key::delete(&id);
    })
}

/// Fetches what the other PCs saved. The database stays available during the network request.
#[tauri::command(async)]
pub fn sync_now(state: State<'_, AppState>) -> AppResult<SyncResult> {
    let mut changed = false;
    let shared = sync::shared(&*state.conn()?)?;
    if let Some(s) = shared {
        let remote = state.remote(&s)?;
        let news = sync::fetch(&*remote, &s)?;
        changed = sync::integrate(&*state.conn()?, &*remote, news)?;
        // The current year is created online, once, instead of on every PC at startup.
        let year = crate::current_year();
        if !db::years::list(&*state.conn()?)?.contains(&year) {
            state.write(|c| db::years::ensure(c, year))?;
            changed = true;
        }
    }
    Ok(SyncResult {
        changed,
        status: status(&state)?,
    })
}

/// The code another PC needs to join. It contains the key: whoever has it can change the data.
#[tauri::command(async)]
pub fn sync_invite(state: State<'_, AppState>) -> AppResult<String> {
    let s =
        sync::shared(&*state.conn()?)?.ok_or_else(|| AppError::validation("sync.missing", &[]))?;
    let secret =
        key::load(&s.device_id)?.ok_or_else(|| AppError::validation("sync.no_key", &[]))?;
    Ok(key::invite(&s.host, &secret))
}

/// Stops sharing on this PC only; the data stays here and online.
#[tauri::command(async)]
pub fn sync_leave(state: State<'_, AppState>) -> AppResult<SyncStatus> {
    {
        let conn = state.conn()?;
        if let Some(s) = sync::shared(&conn)? {
            sync::leave(&conn)?;
            key::delete(&s.device_id)?;
        }
    }
    state.forget_remote();
    status(&state)
}
