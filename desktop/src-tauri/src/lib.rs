#[path = "../../src/monitor.rs"]
mod monitor;

use monitor::{HistoryRow, MonitorSnapshot, MonitorStore};
use std::sync::{Mutex, MutexGuard};
use tauri::{Manager, State};

struct AppState {
    monitor: Mutex<Option<MonitorStore>>,
    startup_error: Option<String>,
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

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<MonitorSnapshot, String> {
    let mut guard = state.lock()?;
    let monitor = guard.as_mut().ok_or_else(|| state.unavailable())?;
    Ok(monitor.snapshot())
}

#[tauri::command]
fn get_history(state: State<'_, AppState>) -> Result<Vec<HistoryRow>, String> {
    let guard = state.lock()?;
    let monitor = guard.as_ref().ok_or_else(|| state.unavailable())?;
    Ok(monitor.history().to_vec())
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

#[tauri::command]
fn get_trust_ledger(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let guard = state.lock()?;
    let monitor = guard.as_ref().ok_or_else(|| state.unavailable())?;
    let mut processes: Vec<_> = monitor.trusted().iter().cloned().collect();
    processes.sort();
    Ok(processes)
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
            let icon = tauri::image::Image::from_bytes(include_bytes!("../../public/beacon-taskbar-icon.png"))?;
            app.get_webview_window("main")
                .ok_or("Main window was not created")?
                .set_icon(icon)?;
            Ok(())
        })
        .manage(AppState {
            monitor: Mutex::new(monitor),
            startup_error,
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_history,
            set_process_trust,
            set_monitoring,
            get_trust_ledger
        ])
        .run(tauri::generate_context!())
        .expect("Beacon desktop runtime failed");
}
