use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;

/// Shared application state managed by Tauri. One connection, serialized behind a mutex.
pub struct AppState {
    pub db: Mutex<Connection>,
    pub data_dir: PathBuf,
}

impl AppState {
    pub fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        // A poisoned lock only means a previous command panicked; the connection is still usable.
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
}
