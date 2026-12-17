//! Receipts and the syndic report: render for the in-app preview, save a copy, show in Explorer.

use crate::error::{AppError, AppResult};
use crate::pdf;
use crate::state::AppState;
use base64::Engine;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

/// Folder created next to the user's documents when no folder is set in Paramètres.
const DOCUMENTS_FOLDER: &str = "Syndic Manager";

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DocRef {
    Receipt { id: i64 },
    Report { year: i32 },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedDoc {
    /// PDF bytes, base64.
    pub data: String,
    /// Where the file was written (the report is kept on disk; receipts are not).
    pub path: Option<String>,
    /// Suggested name for "Enregistrer sous…".
    pub file_name: String,
}

fn today() -> String {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    format!(
        "{:04}-{:02}-{:02}",
        now.year(),
        u8::from(now.month()),
        now.day()
    )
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
            format!("Rapport du syndic {year}.pdf"),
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

/// Renders a document for the preview. The report is also written to the documents folder,
/// replacing the previous copy for that year, so there is one file per year.
#[tauri::command]
pub fn render_document(
    app: AppHandle,
    state: State<'_, AppState>,
    doc: DocRef,
) -> AppResult<RenderedDoc> {
    let conn = state.conn()?;
    let (bytes, file_name) = render(&conn, &doc)?;
    let path = match doc {
        DocRef::Report { .. } => {
            let path = documents_dir(&app, &conn)?.join(&file_name);
            write(&path, &bytes)?;
            Some(path.display().to_string())
        }
        DocRef::Receipt { .. } => None,
    };
    Ok(RenderedDoc {
        data: base64::engine::general_purpose::STANDARD.encode(&bytes),
        path,
        file_name,
    })
}

/// "Enregistrer sous…": renders again and writes to the path the person picked.
#[tauri::command]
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
#[tauri::command]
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
