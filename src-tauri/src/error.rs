use serde::{Serialize, Serializer};

/// Every error that can cross the IPC boundary. Serialized to the UI as its message.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Erreur de base de données : {0}")]
    Db(#[from] rusqlite::Error),
    #[error("Erreur de migration : {0}")]
    Migration(#[from] rusqlite_migration::Error),
    #[error("Erreur de fichier : {0}")]
    Io(#[from] std::io::Error),
    #[error("Paramètre inconnu : {0}")]
    InvalidSetting(String),
    #[error("{0}")]
    Validation(String),
    #[error("Impossible d'ouvrir les données : {0}")]
    Startup(String),
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
