//! The main window opens at once, where it was last closed and in the colour of the theme. The page
//! then loads into it behind the boot screen of index.html.

use serde::Deserialize;
use std::collections::HashMap;
use tauri::{AppHandle, Manager, Theme, WebviewWindow, WebviewWindowBuilder, window::Color};
use tauri_plugin_window_state::AppHandleExt;

/// What the window-state plugin saves, in physical pixels. `prev_*` is the position before maximizing.
#[derive(Deserialize)]
struct Place {
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    prev_x: i32,
    prev_y: i32,
    maximized: bool,
}

/// Creates the main window. The plugin could only move it once the web view exists, a third of a
/// second after it appears, so its saved place is applied here.
pub fn open(app: &AppHandle, theme: Option<&str>) -> tauri::Result<()> {
    let mut config = app.config().app.windows[0].clone();
    if crate::test_mode() {
        config.title += " — version de test";
    }
    let saved = saved_place(app, &config.label);
    // Centring would win over the saved position.
    config.center = saved.is_none();
    let dark = forced(theme).map_or_else(system_dark, |t| t == Theme::Dark);
    // The theme also reaches the web view before its first frame. Without it, a light app on a dark
    // Windows shows the web view's own dark page for a few frames.
    let mut builder = WebviewWindowBuilder::from_config(app, &config)?
        .theme(forced(theme))
        .background_color(color(dark));
    let Some(p) = saved else {
        builder.build()?;
        return Ok(());
    };
    let (x, y) = if p.maximized {
        (p.prev_x, p.prev_y)
    } else {
        (p.x, p.y)
    };
    let (middle_x, middle_y) = (
        f64::from(x) + f64::from(p.width) / 2.0,
        f64::from(y) + f64::from(p.height) / 2.0,
    );
    // No monitor there any more: open as the first time.
    let Ok(Some(monitor)) = app.monitor_from_point(middle_x, middle_y) else {
        builder.center().maximized(p.maximized).build()?;
        return Ok(());
    };
    let scale = monitor.scale_factor();
    builder = builder
        .position(f64::from(x) / scale, f64::from(y) / scale)
        .inner_size(f64::from(p.width) / scale, f64::from(p.height) / scale);
    if p.maximized {
        // Tauri would show the window at its normal size, then maximize it, and Windows would play
        // its opening animation twice. Created hidden, it is shown and maximized in one step.
        // No `maximized(true)` here: on a hidden window it sets the style without the size, and the
        // window then appears at its normal size first.
        show_maximized_when_created(config.title.clone());
        let window = builder.visible(false).build()?;
        without_blinking(&window, || {
            window.show()?;
            window.maximize()
        })?;
    } else {
        builder.build()?;
    }
    Ok(())
}

/// Shows this thread's window called `title` as soon as it exists: `build` only returns once the
/// web view is ready, a third of a second later.
#[cfg(windows)]
fn show_maximized_when_created(title: String) {
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumThreadWindows, GetWindowTextW, SW_SHOWMAXIMIZED, ShowWindowAsync,
    };
    use windows::core::BOOL;

    struct Search {
        title: Vec<u16>,
        found: Option<HWND>,
    }

    unsafe extern "system" fn check(hwnd: HWND, search: LPARAM) -> BOOL {
        // SAFETY: `search` is the `Search` given to EnumThreadWindows below, alive during the call.
        let search = unsafe { &mut *(search.0 as *mut Search) };
        let mut text = [0u16; 128];
        // SAFETY: plain query on a window handle given by Windows.
        let len = unsafe { GetWindowTextW(hwnd, &mut text) } as usize;
        if text[..len] == search.title[..] {
            search.found = Some(hwnd);
        }
        search.found.is_none().into()
    }

    // SAFETY: no preconditions.
    let main_thread = unsafe { GetCurrentThreadId() };
    std::thread::spawn(move || {
        let mut search = Search {
            title: title.encode_utf16().collect(),
            found: None,
        };
        for _ in 0..500 {
            // SAFETY: `check` matches the expected callback, and `search` outlives the call.
            unsafe {
                let _ =
                    EnumThreadWindows(main_thread, Some(check), LPARAM(&raw mut search as isize));
                if let Some(hwnd) = search.found {
                    let _ = ShowWindowAsync(hwnd, SW_SHOWMAXIMIZED);
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    });
}

#[cfg(not(windows))]
fn show_maximized_when_created(_title: String) {}

/// Runs `show` on a window that Windows already shows but Tauri still believes hidden. Tauri takes
/// the visible style off before showing a window, which would make this one vanish for a frame.
#[cfg(windows)]
fn without_blinking(
    window: &WebviewWindow,
    show: impl FnOnce() -> tauri::Result<()>,
) -> tauri::Result<()> {
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, IsWindowVisible, STYLESTRUCT, WM_STYLECHANGING, WS_VISIBLE,
    };

    const ID: usize = 1;

    unsafe extern "system" fn keep_visible(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        // SAFETY: Windows gives a valid STYLESTRUCT with WM_STYLECHANGING, meant to be changed here.
        unsafe {
            if message == WM_STYLECHANGING
                && wparam.0 as i32 == GWL_STYLE.0
                && IsWindowVisible(hwnd).as_bool()
            {
                (*(lparam.0 as *mut STYLESTRUCT)).styleNew |= WS_VISIBLE.0;
            }
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
    }

    let hwnd = window.hwnd()?;
    // SAFETY: this app's live window, on the thread that created it; `keep_visible` is removed below.
    unsafe {
        let _ = SetWindowSubclass(hwnd, Some(keep_visible), ID, 0);
        let shown = show();
        let _ = RemoveWindowSubclass(hwnd, Some(keep_visible), ID);
        shown
    }
}

#[cfg(not(windows))]
fn without_blinking(
    _window: &WebviewWindow,
    show: impl FnOnce() -> tauri::Result<()>,
) -> tauri::Result<()> {
    show()
}

fn saved_place(app: &AppHandle, label: &str) -> Option<Place> {
    let file = app.path().app_config_dir().ok()?.join(app.filename());
    let mut places: HashMap<String, Place> =
        serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    places.remove(label).filter(|p| p.width > 0 && p.height > 0)
}

/// The theme chosen in the app, or `None` to follow Windows.
fn forced(theme: Option<&str>) -> Option<Theme> {
    match theme {
        Some("light") => Some(Theme::Light),
        Some("dark") => Some(Theme::Dark),
        _ => None,
    }
}

/// Theme of the title bar, and colour behind the page while the window is being resized.
#[tauri::command]
pub fn window_theme(window: WebviewWindow, theme: String, dark: bool) {
    let _ = window.set_theme(forced(Some(&theme)));
    let _ = window.set_background_color(Some(color(dark)));
}

/// Same values as `--bg` in tokens.css.
fn color(dark: bool) -> Color {
    if dark {
        Color(0x14, 0x14, 0x15, 0xff)
    } else {
        Color(0xfa, 0xfa, 0xfa, 0xff)
    }
}

/// Whether Windows is set to dark apps.
#[cfg(windows)]
fn system_dark() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut light = 1u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: `light` and `size` outlive the call, and `size` is the size of `light`.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&mut size),
        )
    };
    read.is_ok() && light == 0
}

#[cfg(not(windows))]
fn system_dark() -> bool {
    false
}
