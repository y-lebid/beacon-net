use js_sys::{Function, Object, Promise, Reflect};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Connection {
    pub protocol: String,
    pub pid: u32,
    pub process: String,
    pub exe_path: String,
    pub local_port: u16,
    pub remote_ip: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub provider: Option<String>,
    pub remote_port: u16,
    pub status: String,
    pub signal: String,
    pub signal_reason: String,
    pub policy: String,
    pub trusted: bool,
    pub count: usize,
    pub is_new: bool,
    pub first_seen: String,
    pub last_seen: String,
}

impl Connection {
    pub fn key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.pid, self.local_port, self.remote_ip, self.remote_port
        )
    }

    pub fn display_host(&self) -> &str {
        if self.hostname.is_empty() {
            &self.remote_ip
        } else {
            &self.hostname
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct HistoryRow {
    pub process: String,
    pub remote_ip: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub provider: Option<String>,
    pub remote_port: u16,
    pub signal: String,
    pub hits: i64,
    pub first_seen: String,
    pub last_seen: String,
}

impl HistoryRow {
    pub fn display_host(&self) -> &str {
        if self.hostname.is_empty() {
            &self.remote_ip
        } else {
            &self.hostname
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Snapshot {
    pub connections: Vec<Connection>,
    pub activity: Vec<usize>,
    pub scan_ms: f32,
    pub scanner_online: bool,
    pub monitoring: bool,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct WindowState {
    pub fullscreen: bool,
    pub maximized: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct SystemWindowIcons {
    pub minimize: Option<String>,
    pub maximize: Option<String>,
    pub restore: Option<String>,
    pub close: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct DevTelemetry {
    pub app_pid: u32,
    pub os: String,
    pub arch: String,
    pub uptime_secs: u64,
    pub rss_kb: Option<u64>,
    pub scanner_online: bool,
    pub scan_inflight: bool,
    pub monitoring: bool,
    pub total_scans: u64,
    pub scan_ms_last: f32,
    pub scan_ms_avg: f32,
    pub scan_ms_min: f32,
    pub scan_ms_max: f32,
    pub scan_ms_p95: f32,
    pub last_raw_sockets: usize,
    pub active_rows: usize,
    pub active_sockets: usize,
    pub dns_cache_entries: usize,
    pub dns_cache_capacity: usize,
    pub dns_pending: usize,
    pub dns_workers: usize,
    pub dns_hits: u64,
    pub dns_misses: u64,
    pub dns_resolved: u64,
    pub dns_failed: u64,
    pub db_size_bytes: u64,
    pub wal_size_bytes: u64,
    pub db_row_count: i64,
    pub pending_history_entries: usize,
    pub sqlite_flushes: u64,
    pub secs_since_flush: u64,
    pub baseline_entries: usize,
    pub trusted_count: usize,
    pub config_dir: String,
    pub last_error: Option<String>,
}

fn js_error_to_string(err: JsValue) -> String {
    if let Some(s) = err.as_string() {
        return s;
    }
    if let Ok(msg) = Reflect::get(&err, &JsValue::from_str("message"))
        && let Some(s) = msg.as_string()
    {
        return s;
    }
    js_sys::JSON::stringify(&err)
        .ok()
        .and_then(|s| s.as_string())
        .unwrap_or_else(|| format!("{err:?}"))
}

async fn invoke_raw(cmd: &str, args: JsValue) -> Result<JsValue, String> {
    let win = web_sys::window().ok_or_else(|| "window unavailable".to_owned())?;
    let internals = Reflect::get(&win, &JsValue::from_str("__TAURI_INTERNALS__"))
        .map_err(|_| "Tauri runtime unavailable".to_owned())?;
    if internals.is_undefined() || internals.is_null() {
        return Err("Tauri runtime unavailable".to_owned());
    }
    let invoke_fn = Reflect::get(&internals, &JsValue::from_str("invoke"))
        .map_err(js_error_to_string)?
        .dyn_into::<Function>()
        .map_err(|_| "Tauri invoke is not callable".to_owned())?;

    let promise_val = invoke_fn
        .call2(&internals, &JsValue::from_str(cmd), &args)
        .map_err(js_error_to_string)?;
    let promise: Promise = promise_val
        .dyn_into()
        .map_err(|_| "Tauri invoke did not return a Promise".to_owned())?;

    JsFuture::from(promise).await.map_err(js_error_to_string)
}

pub async fn invoke_no_args<T: DeserializeOwned>(cmd: &str) -> Result<T, String> {
    let val = invoke_raw(cmd, Object::new().into()).await?;
    serde_wasm_bindgen::from_value(val).map_err(|e| e.to_string())
}

pub async fn invoke<A: Serialize, T: DeserializeOwned>(cmd: &str, args: &A) -> Result<T, String> {
    let js_args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let val = invoke_raw(cmd, js_args).await?;
    serde_wasm_bindgen::from_value(val).map_err(|e| e.to_string())
}

pub async fn invoke_unit_no_args(cmd: &str) -> Result<(), String> {
    invoke_raw(cmd, Object::new().into()).await?;
    Ok(())
}

pub async fn invoke_unit<A: Serialize>(cmd: &str, args: &A) -> Result<(), String> {
    let js_args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    invoke_raw(cmd, js_args).await?;
    Ok(())
}

pub async fn get_platform() -> Result<String, String> {
    invoke_no_args("get_platform").await
}

pub async fn get_system_window_icons() -> Result<SystemWindowIcons, String> {
    invoke_no_args("get_system_window_icons").await
}

pub async fn get_window_state() -> Result<WindowState, String> {
    invoke_no_args("get_window_state").await
}

pub async fn window_minimize() -> Result<(), String> {
    invoke_unit_no_args("window_minimize").await
}

pub async fn window_toggle_maximize() -> Result<WindowState, String> {
    invoke_no_args("window_toggle_maximize").await
}

pub async fn window_set_fullscreen(fullscreen: bool) -> Result<WindowState, String> {
    #[derive(Serialize)]
    struct Args {
        fullscreen: bool,
    }
    invoke("window_set_fullscreen", &Args { fullscreen }).await
}

pub async fn window_close() -> Result<(), String> {
    invoke_unit_no_args("window_close").await
}

pub async fn window_start_dragging() -> Result<(), String> {
    invoke_unit_no_args("window_start_dragging").await
}

pub async fn get_snapshot() -> Result<Snapshot, String> {
    invoke_no_args("get_snapshot").await
}

pub async fn get_history() -> Result<Vec<HistoryRow>, String> {
    invoke_no_args("get_history").await
}

pub async fn get_trust_ledger() -> Result<Vec<String>, String> {
    invoke_no_args("get_trust_ledger").await
}

pub async fn verify_dev_code(code: String) -> Result<bool, String> {
    #[derive(Serialize)]
    struct Args {
        code: String,
    }
    invoke("verify_dev_code", &Args { code }).await
}

pub async fn get_dev_telemetry() -> Result<DevTelemetry, String> {
    invoke_no_args("get_dev_telemetry").await
}

pub async fn dev_flush_history() -> Result<(), String> {
    invoke_unit_no_args("dev_flush_history").await
}

pub async fn dev_clear_dns_cache() -> Result<(), String> {
    invoke_unit_no_args("dev_clear_dns_cache").await
}

pub async fn dev_force_scan() -> Result<(), String> {
    invoke_unit_no_args("dev_force_scan").await
}

pub async fn set_monitoring(enabled: bool) -> Result<(), String> {
    #[derive(Serialize)]
    struct Args {
        enabled: bool,
    }
    invoke_unit("set_monitoring", &Args { enabled }).await
}

pub async fn set_process_trust(process: String, trusted: bool) -> Result<bool, String> {
    #[derive(Serialize)]
    struct Args {
        process: String,
        trusted: bool,
    }
    invoke("set_process_trust", &Args { process, trusted }).await
}

pub async fn check_update() -> Result<Option<String>, String> {
    invoke_no_args("check_update").await
}

pub async fn get_update_progress() -> Result<Option<u8>, String> {
    invoke_no_args("get_update_progress").await
}

pub async fn install_update() -> Result<(), String> {
    invoke_unit_no_args("install_update").await
}

pub fn storage_get(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
}

pub fn storage_set(key: &str, value: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(key, value);
    }
}

pub async fn copy_to_clipboard(text: &str) -> Result<(), ()> {
    let win = web_sys::window().ok_or(())?;
    let clipboard = win.navigator().clipboard();
    let promise = clipboard.write_text(text);
    JsFuture::from(promise).await.map(|_| ()).map_err(|_| ())
}
