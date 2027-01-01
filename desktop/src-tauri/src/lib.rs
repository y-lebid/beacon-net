#[path = "../../src/monitor.rs"]
mod monitor;

use monitor::{DevTelemetry, HistoryRow, MonitorSnapshot, MonitorStore};
use serde::Serialize;
use std::sync::{
    Mutex, MutexGuard,
    atomic::{AtomicI16, AtomicU8, Ordering},
};
use tauri::{AppHandle, Manager, State, WebviewWindow, WindowEvent};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Clone, Serialize)]
struct WindowState {
    fullscreen: bool,
    maximized: bool,
}

struct AppState {
    monitor: Mutex<Option<MonitorStore>>,
    startup_error: Option<String>,
    pending_update: tauri::async_runtime::Mutex<Option<Update>>,
    update_progress: AtomicI16,
    last_window_state: AtomicU8,
}

impl AppState {
    fn lock(&self) -> Result<MutexGuard<'_, Option<MonitorStore>>, String> {
        self.monitor
            .lock()
            .map_err(|_| "Monitor state is unavailable".to_owned())
    }

    fn unavailable(&self) -> String {
        self.startup_error
            .clone()
            .unwrap_or_else(|| "Monitor state is unavailable".to_owned())
    }
}

fn pack_window_state(state: &WindowState) -> u8 {
    (state.fullscreen as u8) | ((state.maximized as u8) << 1)
}

fn read_window_state(window: &WebviewWindow) -> Result<WindowState, String> {
    let ws = WindowState {
        fullscreen: window.is_fullscreen().map_err(|e| e.to_string())?,
        maximized: window.is_maximized().map_err(|e| e.to_string())?,
    };
    window
        .state::<AppState>()
        .last_window_state
        .store(pack_window_state(&ws), Ordering::Relaxed);
    Ok(ws)
}

fn push_window_state_if_changed(window: &tauri::Window) {
    if window.label() != "main" {
        return;
    }
    let Ok(fullscreen) = window.is_fullscreen() else {
        return;
    };
    let Ok(maximized) = window.is_maximized() else {
        return;
    };
    let ws = WindowState {
        fullscreen,
        maximized,
    };
    let packed = pack_window_state(&ws);
    let state = window.state::<AppState>();
    if state.last_window_state.swap(packed, Ordering::Relaxed) != packed
        && let Some(webview) = window.app_handle().get_webview_window("main")
    {
        let js = format!(
            "window.dispatchEvent(new CustomEvent('beacon-window-state',{{detail:{{fullscreen:{fullscreen},maximized:{maximized}}}}}));"
        );
        let _ = webview.eval(&js);
    }
}

#[tauri::command]
fn get_platform() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        "other"
    }
}

#[tauri::command]
fn get_window_state(window: WebviewWindow) -> Result<WindowState, String> {
    read_window_state(&window)
}

#[tauri::command]
fn window_minimize(window: WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_toggle_maximize(window: WebviewWindow) -> Result<WindowState, String> {
    if window.is_fullscreen().map_err(|e| e.to_string())? {
        window.set_fullscreen(false).map_err(|e| e.to_string())?;
    } else if window.is_maximized().map_err(|e| e.to_string())? {
        window.unmaximize().map_err(|e| e.to_string())?;
    } else {
        window.maximize().map_err(|e| e.to_string())?;
    }
    read_window_state(&window)
}

#[tauri::command]
fn window_set_fullscreen(window: WebviewWindow, fullscreen: bool) -> Result<WindowState, String> {
    window
        .set_fullscreen(fullscreen)
        .map_err(|e| e.to_string())?;
    read_window_state(&window)
}

#[tauri::command]
fn window_close(window: WebviewWindow) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_start_dragging(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<MonitorSnapshot, String> {
    let mut guard = state.lock()?;
    let monitor = guard.as_mut().ok_or_else(|| state.unavailable())?;
    Ok(monitor.snapshot())
}

#[tauri::command]
fn get_history(state: State<'_, AppState>) -> Result<Vec<HistoryRow>, String> {
    let mut guard = state.lock()?;
    let monitor = guard.as_mut().ok_or_else(|| state.unavailable())?;
    Ok(monitor.history_fresh()?.to_vec())
}

#[tauri::command]
fn set_process_trust(
    process: String,
    trusted: bool,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let mut guard = state.lock()?;
    let monitor = guard.as_mut().ok_or_else(|| state.unavailable())?;
    let current = monitor.is_trusted(&process);
    if current != trusted {
        monitor.toggle_trust(&process)?;
    }
    Ok(monitor.is_trusted(&process))
}

#[tauri::command]
fn set_monitoring(enabled: bool, state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.lock()?;
    guard
        .as_mut()
        .ok_or_else(|| state.unavailable())?
        .set_monitoring(enabled);
    Ok(())
}

// Those who read the source deserve the internal radar telemetry.
const DEV_GATE_MASK: u8 = 0x5A;
const DEV_GATE_CIPHER: [u8; 11] = [
    0x18, 0x1F, 0x1B, 0x19, 0x15, 0x14, 0x77, 0x6D, 0x69, 0x69, 0x6B,
];

#[tauri::command]
fn verify_dev_code(code: String) -> bool {
    let normalized = code.trim().to_ascii_uppercase();
    let bytes = normalized.as_bytes();
    if bytes.len() != DEV_GATE_CIPHER.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&input, &expected) in bytes.iter().zip(DEV_GATE_CIPHER.iter()) {
        diff |= (input ^ DEV_GATE_MASK) ^ expected;
    }
    diff == 0
}

#[tauri::command]
fn get_dev_telemetry(state: State<'_, AppState>) -> Result<DevTelemetry, String> {
    let guard = state.lock()?;
    let monitor = guard.as_ref().ok_or_else(|| state.unavailable())?;
    Ok(monitor.dev_telemetry())
}

#[tauri::command]
fn dev_flush_history(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.lock()?;
    let monitor = guard.as_mut().ok_or_else(|| state.unavailable())?;
    monitor.flush_history()
}

#[tauri::command]
fn dev_clear_dns_cache(state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.lock()?;
    let monitor = guard.as_ref().ok_or_else(|| state.unavailable())?;
    monitor.clear_dns_cache();
    Ok(())
}

#[tauri::command]
fn dev_force_scan(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.lock()?;
    let monitor = guard.as_mut().ok_or_else(|| state.unavailable())?;
    monitor.force_scan();
    Ok(())
}

#[tauri::command]
fn get_trust_ledger(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let guard = state.lock()?;
    let monitor = guard.as_ref().ok_or_else(|| state.unavailable())?;
    let mut processes: Vec<_> = monitor.trusted().iter().cloned().collect();
    processes.sort();
    Ok(processes)
}

#[tauri::command]
async fn check_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    let version = update.as_ref().map(|u| u.version.clone());
    *state.pending_update.lock().await = update;
    Ok(version)
}

#[tauri::command]
fn get_update_progress(state: State<'_, AppState>) -> Option<u8> {
    let val = state.update_progress.load(Ordering::Relaxed);
    if val < 0 { None } else { Some(val as u8) }
}

#[tauri::command]
async fn install_update(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let update = state
        .pending_update
        .lock()
        .await
        .take()
        .ok_or_else(|| "No pending update available".to_owned())?;

    state.update_progress.store(0, Ordering::Relaxed);
    let mut downloaded: u64 = 0;

    let result = update
        .download_and_install(
            |chunk_length, content_length| {
                downloaded += chunk_length as u64;
                if let Some(total) = content_length
                    && total > 0
                {
                    let pct = ((downloaded.saturating_mul(100)) / total).min(100) as i16;
                    state.update_progress.store(pct, Ordering::Relaxed);
                }
            },
            || {
                state.update_progress.store(100, Ordering::Relaxed);
            },
        )
        .await;

    if let Err(err) = result {
        state.update_progress.store(-1, Ordering::Relaxed);
        return Err(err.to_string());
    }

    app.restart();
}

pub fn run() {
    let (monitor, startup_error) = match MonitorStore::open() {
        Ok(monitor) => (Some(monitor), None),
        Err(error) => (None, Some(error)),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            #[cfg(not(target_os = "macos"))]
            {
                let icon = tauri::image::Image::from_bytes(include_bytes!(
                    "../../public/beacon-taskbar-icon.png"
                ))?;
                app.get_webview_window("main")
                    .ok_or("Main window was not created")?
                    .set_icon(icon)?;
            }

            #[cfg(target_os = "macos")]
            {
                use tauri::menu::{MenuBuilder, SubmenuBuilder};
                let handle = app.handle();
                let app_submenu = SubmenuBuilder::new(handle, "Beacon")
                    .about(None)
                    .separator()
                    .services()
                    .separator()
                    .hide()
                    .hide_others()
                    .show_all()
                    .separator()
                    .quit()
                    .build()?;
                let edit_submenu = SubmenuBuilder::new(handle, "Edit")
                    .undo()
                    .redo()
                    .separator()
                    .cut()
                    .copy()
                    .paste()
                    .select_all()
                    .build()?;
                let window_submenu = SubmenuBuilder::new(handle, "Window")
                    .minimize()
                    .fullscreen()
                    .build()?;
                let menu = MenuBuilder::new(handle)
                    .items(&[&app_submenu, &edit_submenu, &window_submenu])
                    .build()?;
                app.set_menu(menu)?;
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Resized(_) | WindowEvent::Moved(_) | WindowEvent::Focused(_) => {
                push_window_state_if_changed(window);
            }
            WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed => {
                if let Ok(mut guard) = window.state::<AppState>().lock()
                    && let Some(monitor) = guard.as_mut()
                {
                    let _ = monitor.flush_history();
                }
            }
            _ => {}
        })
        .manage(AppState {
            monitor: Mutex::new(monitor),
            startup_error,
            pending_update: tauri::async_runtime::Mutex::new(None),
            update_progress: AtomicI16::new(-1),
            last_window_state: AtomicU8::new(u8::MAX),
        })
        .invoke_handler(tauri::generate_handler![
            get_platform,
            get_window_state,
            window_minimize,
            window_toggle_maximize,
            window_set_fullscreen,
            window_close,
            window_start_dragging,
            get_snapshot,
            get_history,
            set_process_trust,
            set_monitoring,
            get_trust_ledger,
            verify_dev_code,
            get_dev_telemetry,
            dev_flush_history,
            dev_clear_dns_cache,
            dev_force_scan,
            check_update,
            get_update_progress,
            install_update
        ])
        .run(tauri::generate_context!())
        .expect("Beacon desktop runtime failed");
}
