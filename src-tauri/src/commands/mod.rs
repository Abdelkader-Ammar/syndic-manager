//! Thin IPC layer: no SQL here, only calls into `db` / `domain`.

pub mod assets;
pub mod backup;
pub mod documents;
pub mod expenses;
pub mod import;
pub mod payments;
pub mod residence;
pub mod settings;
pub mod sync;
pub mod window;
pub mod years;
