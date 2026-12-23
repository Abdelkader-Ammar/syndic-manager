//! Receipts and reports: render for the in-app preview, save a copy, show in Explorer.

use crate::db::today;
use crate::error::{AppError, AppResult};
use crate::pdf;
use crate::state::AppState;
use base64::Engine;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

/// Folder created next to the user's documents when no folder is set in Paramètres.
const DOCUMENTS_FOLDER: &str = "Syndika";

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DocRef {
    Receipt { id: i64 },
    Report { year: i32 },
    ExpenseReport { year: i32 },
    Summary { year: i32 },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedDoc {
    /// PDF bytes, base64.
    pub data: String,
    /// Suggested name for "Enregistrer sous…".
    pub file_name: String,
}

/// Characters Windows refuses in file names (old receipt numbers can hold a `/`).
fn file_safe(name: &str) -> String {
    name.chars()
        .map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c })
        .collect()
}

fn render(conn: &Connection, doc: &DocRef) -> AppResult<(Vec<u8>, String)> {
    match doc {
        DocRef::Receipt { id } => {
            let bytes = pdf::receipt(conn, *id)?;
            let no: String =
                conn.query_row("SELECT receipt_no FROM payments WHERE id = ?1", [id], |r| {
                    r.get(0)
                })?;
            Ok((bytes, file_safe(&format!("Reçu {no}.pdf"))))
        }
        DocRef::Report { year } => Ok((
            pdf::report(conn, *year, &today())?,
            format!("Rapport des cotisations {year}.pdf"),
        )),
        DocRef::ExpenseReport { year } => Ok((
            pdf::expense_report(conn, *year, &today())?,
            format!("Rapport des dépenses {year}.pdf"),
        )),
        DocRef::Summary { year } => Ok((
            pdf::summary(conn, *year, &today())?,
            format!("Bilan {year}.pdf"),
        )),
    }
}

fn documents_dir(app: &AppHandle, conn: &Connection) -> AppResult<PathBuf> {
    let custom: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'documents_dir'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_default();
    let dir = if custom.trim().is_empty() {
        app.path()
            .document_dir()
            .map_err(|e| AppError::Startup(e.to_string()))?
            .join(DOCUMENTS_FOLDER)
    } else {
        PathBuf::from(custom.trim())
    };
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// A file opened in a PDF reader can be locked: say so instead of a raw OS error.
fn write(path: &Path, bytes: &[u8]) -> AppResult<()> {
    std::fs::write(path, bytes).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(32) {
            AppError::validation("document.locked", &[("path", &path.display().to_string())])
        } else {
            AppError::Io(e)
        }
    })
}

/// Renders a document for the preview. Nothing is written to disk.
#[tauri::command(async)]
pub fn render_document(state: State<'_, AppState>, doc: DocRef) -> AppResult<RenderedDoc> {
    let (bytes, file_name) = render(&*state.conn()?, &doc)?;
    Ok(RenderedDoc {
        data: base64::engine::general_purpose::STANDARD.encode(&bytes),
        file_name,
    })
}

/// Where "Enregistrer sous…" opens: always the documents folder, so saving the same document
/// again offers to replace the previous file. Creates the folder if needed.
#[tauri::command(async)]
pub fn suggest_save_path(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: String,
) -> AppResult<String> {
    let dir = documents_dir(&app, &*state.conn()?)?;
    Ok(dir.join(file_safe(&file_name)).display().to_string())
}

/// "Enregistrer sous…": renders again and writes to the path the person picked.
#[tauri::command(async)]
pub fn save_document(state: State<'_, AppState>, doc: DocRef, path: String) -> AppResult<String> {
    let mut target = PathBuf::from(path);
    if target
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        != Some(true)
    {
        target.set_extension("pdf");
    }
    let (bytes, _) = render(&*state.conn()?, &doc)?;
    write(&target, &bytes)?;
    Ok(target.display().to_string())
}

/// Opens Explorer on the folder with the file selected.
#[tauri::command(async)]
pub fn reveal_in_folder(path: String) -> AppResult<()> {
    let path = PathBuf::from(path);
    if !path.is_file() {
        return Err(AppError::validation("document.missing", &[]));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()?;
    }
    #[cfg(not(windows))]
    {
        let dir = path.parent().unwrap_or(Path::new("."));
        std::process::Command::new("xdg-open").arg(dir).spawn()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_numbers_become_file_names() {
        assert_eq!(
            file_safe("Reçu VJ-2025-0003/2025.pdf"),
            "Reçu VJ-2025-0003-2025.pdf"
        );
    }
}
