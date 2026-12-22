//! Community logo: stored in the DB, shown in the UI and used as the window icon when it is a PNG.

use crate::db::assets;
use crate::domain::data_url;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use tauri::{AppHandle, Manager, State};

#[tauri::command(async)]
pub fn get_logo(state: State<'_, AppState>) -> AppResult<Option<String>> {
    Ok(assets::get_logo(&*state.conn()?)?.map(|(mime, data)| data_url::encode(&mime, &data)))
}

#[tauri::command(async)]
pub fn set_logo(app: AppHandle, state: State<'_, AppState>, data_url: String) -> AppResult<()> {
    let (mime, bytes) =
        data_url::decode(&data_url).ok_or_else(|| AppError::validation("logo.unreadable", &[]))?;
    state.write(|c| assets::set_logo(c, &mime, &bytes))?;
    apply_window_icon(&app, Some((&mime, &bytes)));
    Ok(())
}

#[tauri::command(async)]
pub fn clear_logo(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    state.write(assets::clear_logo)?;
    apply_window_icon(&app, None);
    Ok(())
}

/// Sets the main window/taskbar icon from a PNG logo, or restores the app icon.
/// Best effort: a logo that cannot be decoded simply leaves the current icon.
pub fn apply_window_icon(app: &AppHandle, logo: Option<(&str, &[u8])>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    match logo {
        Some(("image/png", bytes)) => {
            if let Ok(img) = tauri::image::Image::from_bytes(bytes) {
                let _ = window.set_icon(img);
            }
        }
        Some(_) => {}
        None => {
            if let Some(icon) = app.default_window_icon() {
                let _ = window.set_icon(icon.clone());
            }
        }
    }
}
