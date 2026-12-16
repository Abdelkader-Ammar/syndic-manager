use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

/// Shared application state managed by Tauri. One connection, serialized behind a mutex.
/// If the database could not be opened at startup, the error is kept and returned by every
/// command so the UI can show it, instead of the app crashing silently.
pub struct AppState {
    db: Result<Mutex<Connection>, String>,
    pub data_dir: PathBuf,
}

impl AppState {
    pub fn ready(conn: Connection, data_dir: PathBuf) -> Self {
        Self {
            db: Ok(Mutex::new(conn)),
            data_dir,
        }
    }

    pub fn failed(error: String, data_dir: PathBuf) -> Self {
        Self {
            db: Err(error),
            data_dir,
        }
    }

    pub fn conn(&self) -> AppResult<MutexGuard<'_, Connection>> {
        match &self.db {
            // A poisoned lock only means a previous command panicked; the connection is still usable.
            Ok(m) => Ok(m.lock().unwrap_or_else(|e| e.into_inner())),
            Err(e) => Err(AppError::Startup(e.clone())),
        }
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
