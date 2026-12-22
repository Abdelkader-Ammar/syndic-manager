use crate::error::{AppError, AppResult};
use crate::sync::{self, Shared, http::HttpRemote, key, remote::Remote};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// Shared application state managed by Tauri. One connection, serialized behind a mutex.
/// If the database could not be opened at startup, the error is kept and returned by every
/// command so the UI can show it, instead of the app crashing silently.
pub struct AppState {
    db: Result<Mutex<Connection>, String>,
    pub data_dir: PathBuf,
    /// Connection to the shared database, with the device id it was opened for.
    remote: Mutex<Option<(String, Arc<dyn Remote>)>>,
}

impl AppState {
    pub fn ready(conn: Connection, data_dir: PathBuf) -> Self {
        Self {
            db: Ok(Mutex::new(conn)),
            data_dir,
            remote: Mutex::new(None),
        }
    }

    pub fn failed(error: String, data_dir: PathBuf) -> Self {
        Self {
            db: Err(error),
            data_dir,
            remote: Mutex::new(None),
        }
    }

    pub fn conn(&self) -> AppResult<MutexGuard<'_, Connection>> {
        match &self.db {
            // A poisoned lock only means a previous command panicked; the connection is still usable.
            Ok(m) => Ok(m.lock().unwrap_or_else(|e| e.into_inner())),
            Err(e) => Err(AppError::Startup(e.clone())),
        }
    }

    /// Every change to the data goes through here: saved in one transaction, and in a shared
    /// residence saved online too, or not at all. `f` can run more than once.
    pub fn write<T>(&self, f: impl Fn(&Connection) -> AppResult<T>) -> AppResult<T> {
        let conn = self.conn()?;
        sync::write(&conn, &self.connector(&conn)?, f)
    }

    pub fn restore(&self, db_path: &Path, src: &Path) -> AppResult<PathBuf> {
        let mut conn = self.conn()?;
        let connector = self.connector(&conn)?;
        sync::restore(&mut conn, &connector, db_path, src)
    }

    /// Opens the online database only when it is needed: local changes work without the key.
    fn connector(
        &self,
        conn: &Connection,
    ) -> AppResult<impl Fn() -> AppResult<Arc<dyn Remote>> + use<'_>> {
        let shared = sync::shared(conn)?;
        Ok(move || match &shared {
            Some(s) => self.remote(s),
            None => Err(AppError::validation("sync.missing", &[])),
        })
    }

    pub fn remote(&self, s: &Shared) -> AppResult<Arc<dyn Remote>> {
        let mut cached = self.remote.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((device, remote)) = &*cached
            && *device == s.device_id
        {
            return Ok(remote.clone());
        }
        let secret =
            key::load(&s.device_id)?.ok_or_else(|| AppError::validation("sync.no_key", &[]))?;
        // Checked again: the address comes from the database file, which a restored backup replaces.
        let host = key::parse_host(&s.host)?;
        let remote: Arc<dyn Remote> = Arc::new(HttpRemote::new(&host, &secret));
        *cached = Some((s.device_id.clone(), remote.clone()));
        Ok(remote)
    }

    pub fn forget_remote(&self) {
        *self.remote.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conn_reports_startup_error_instead_of_panicking() {
        let state = AppState::failed("fichier verrouillé".into(), PathBuf::from("C:/x"));
        let Err(err) = state.conn() else {
            panic!("must be an error")
        };
        assert!(err.to_string().contains("fichier verrouillé"));
    }

    #[test]
    fn conn_works_when_opened() {
        let state = AppState::ready(Connection::open_in_memory().unwrap(), PathBuf::from("C:/x"));
        assert!(state.conn().is_ok());
    }
}
