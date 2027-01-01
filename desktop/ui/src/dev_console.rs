use crate::charts::MetricSparkline;
use crate::i18n::{APP_VERSION, Language};
use crate::icons::{Icon, IconKind};
use crate::tauri::{self, DevTelemetry};
use gloo_timers::future::TimeoutFuture;
use leptos::{prelude::*, task::spawn_local};
use serde::Serialize;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

#[derive(Serialize)]
struct UiDiagExport {
    fps: f64,
    frame_ms: f64,
    ipc_rtt_ms: f64,
    dom_nodes: usize,
    viewport: String,
    platform: String,
    language: &'static str,
    winter_mode: bool,
    fullscreen: bool,
}

#[derive(Serialize)]
struct DevDiagExport {
    app_version: &'static str,
    telemetry: DevTelemetry,
    ui: UiDiagExport,
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn format_uptime(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

fn measure_dom_nodes() -> usize {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector_all("*").ok())
        .map(|list| list.length() as usize)
        .unwrap_or(0)
}

fn measure_viewport() -> (i32, i32, f64) {
    web_sys::window()
        .map(|w| {
            let vw = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
            let vh = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
            let dpr = w.device_pixel_ratio();
            (vw, vh, dpr)
        })
        .unwrap_or((0, 0, 1.0))
}

#[component]
pub fn DevConsolePage(
    platform: ReadSignal<String>,
    language: ReadSignal<Language>,
    winter_mode: ReadSignal<bool>,
    fullscreen: ReadSignal<bool>,
    on_back: Callback<()>,
    on_lock: Callback<()>,
    on_replay_ny: Callback<()>,
    on_toast: Callback<String>,
) -> impl IntoView {
    let (telemetry, set_telemetry) = signal(Option::<DevTelemetry>::None);
    let (ipc_rtt_ms, set_ipc_rtt_ms) = signal(0.0f64);
    let (fps, set_fps) = signal(60.0f64);
    let (frame_ms, set_frame_ms) = signal(16.6f64);
    let (fps_history, set_fps_history) = signal(vec![60usize; 24]);
    let (dom_nodes, set_dom_nodes) = signal(measure_dom_nodes());
    let (viewport, set_viewport) = signal(measure_viewport());
    let (action_busy, set_action_busy) = signal(false);

    // Live UI FPS & frame-time sampler (only active while DevConsole is mounted)
    let fps_alive = Arc::new(AtomicBool::new(true));
    let fps_raf_id = Arc::new(AtomicI32::new(0));
    let fps_slot_holder =
        StoredValue::new_local(None::<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>);
    let fps_alive_cleanup = fps_alive.clone();
    let fps_raf_cleanup = fps_raf_id.clone();

    Effect::new(move |_| {
        let Some(win) = web_sys::window() else {
            return;
        };
        let win_clone = win.clone();
        let alive_ref = fps_alive.clone();
        let raf_ref = fps_raf_id.clone();
        let window_start = Rc::new(RefCell::new(0.0f64));
        let frame_count = Rc::new(RefCell::new(0u32));
        let last_ts = Rc::new(RefCell::new(0.0f64));
        let max_delta = Rc::new(RefCell::new(0.0f64));

        let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let cb_clone = cb.clone();

        *cb.borrow_mut() = Some(Closure::new(move |ts: f64| {
            if !alive_ref.load(Ordering::Relaxed) {
                *cb_clone.borrow_mut() = None;
                return;
            }
            let prev = *last_ts.borrow();
            *last_ts.borrow_mut() = ts;
            if prev > 0.0 {
                let d = (ts - prev).clamp(0.1, 250.0);
                let mut md = max_delta.borrow_mut();
                if d > *md {
                    *md = d;
                }
            }

            let mut start = window_start.borrow_mut();
            if *start <= 0.0 {
                *start = ts;
            }
            let mut count = frame_count.borrow_mut();
            *count += 1;

            let span = ts - *start;
            if span >= 500.0 {
                let measured_fps = (*count as f64) * 1000.0 / span;
                let avg_ms = span / (*count as f64);
                set_fps.set(measured_fps);
                set_frame_ms.set(avg_ms);
                set_fps_history.update(|hist| {
                    if hist.len() >= 24 {
                        hist.remove(0);
                    }
                    hist.push(measured_fps.round().clamp(1.0, 240.0) as usize);
                });
                *start = ts;
                *count = 0;
                *max_delta.borrow_mut() = 0.0;
            }

            if alive_ref.load(Ordering::Relaxed)
                && let Some(ref f) = *cb_clone.borrow()
                && let Ok(id) = win_clone.request_animation_frame(f.as_ref().unchecked_ref())
            {
                raf_ref.store(id, Ordering::Relaxed);
            }
        }));

        if let Some(ref f) = *cb.borrow()
            && let Ok(id) = win.request_animation_frame(f.as_ref().unchecked_ref())
        {
            fps_raf_id.store(id, Ordering::Relaxed);
        }
        fps_slot_holder.set_value(Some(cb));
    });

    on_cleanup(move || {
        fps_alive_cleanup.store(false, Ordering::Relaxed);
        let id = fps_raf_cleanup.swap(0, Ordering::Relaxed);
        if id != 0
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
        fps_slot_holder.update_value(|slot| {
            if let Some(rc) = slot.take() {
                *rc.borrow_mut() = None;
            }
        });
    });

    // Poll backend DevTelemetry every 1s while DevConsole is open
    let poll_alive = Arc::new(AtomicBool::new(true));
    let poll_alive_cleanup = poll_alive.clone();
    let refresh_now = Callback::new(move |_: ()| {
        spawn_local(async move {
            let started = web_sys::window()
                .and_then(|w| w.performance())
                .map(|p| p.now())
                .unwrap_or(0.0);
            if let Ok(data) = tauri::get_dev_telemetry().await {
                let ended = web_sys::window()
                    .and_then(|w| w.performance())
                    .map(|p| p.now())
                    .unwrap_or(started);
                set_ipc_rtt_ms.set((ended - started).max(0.0));
                set_telemetry.set(Some(data));
            }
            set_dom_nodes.set(measure_dom_nodes());
            set_viewport.set(measure_viewport());
        });
    });

    Effect::new(move |_| {
        let alive_flag = poll_alive.clone();
        spawn_local(async move {
            while alive_flag.load(Ordering::Relaxed) {
                refresh_now.run(());
                TimeoutFuture::new(1000).await;
            }
        });
    });
    on_cleanup(move || {
        poll_alive_cleanup.store(false, Ordering::Relaxed);
    });

    let on_flush = move |_| {
        set_action_busy.set(true);
        spawn_local(async move {
            match tauri::dev_flush_history().await {
                Ok(_) => on_toast.run("SQLite WAL flushed".to_owned()),
                Err(e) => on_toast.run(format!("Flush failed: {e}")),
            }
            set_action_busy.set(false);
            refresh_now.run(());
        });
    };

    let on_clear_dns = move |_| {
        set_action_busy.set(true);
        spawn_local(async move {
            match tauri::dev_clear_dns_cache().await {
                Ok(_) => on_toast.run("DNS cache cleared".to_owned()),
                Err(e) => on_toast.run(format!("DNS clear failed: {e}")),
            }
            set_action_busy.set(false);
            refresh_now.run(());
        });
    };

    let on_force_scan = move |_| {
        set_action_busy.set(true);
        spawn_local(async move {
            let _ = tauri::dev_force_scan().await;
            TimeoutFuture::new(120).await;
            set_action_busy.set(false);
            refresh_now.run(());
            on_toast.run("Immediate scan requested".to_owned());
        });
    };

    let on_copy_json = move |_| {
        if let Some(t) = telemetry.get_untracked() {
            let (vw, vh, dpr) = viewport.get_untracked();
            let payload = DevDiagExport {
                app_version: APP_VERSION,
                telemetry: t,
                ui: UiDiagExport {
                    fps: (fps.get_untracked() * 10.0).round() / 10.0,
                    frame_ms: (frame_ms.get_untracked() * 100.0).round() / 100.0,
                    ipc_rtt_ms: (ipc_rtt_ms.get_untracked() * 100.0).round() / 100.0,
                    dom_nodes: dom_nodes.get_untracked(),
                    viewport: format!("{vw}x{vh}@{dpr:.2}x"),
                    platform: platform.get_untracked(),
                    language: language.get_untracked().code(),
                    winter_mode: winter_mode.get_untracked(),
                    fullscreen: fullscreen.get_untracked(),
                },
            };
            if let Ok(js_val) = serde_wasm_bindgen::to_value(&payload)
                && let Ok(js_str) = js_sys::JSON::stringify_with_replacer_and_space(
                    &js_val,
                    &JsValue::NULL,
                    &JsValue::from_f64(2.0),
                )
                && let Some(json_str) = js_str.as_string()
            {
                spawn_local(async move {
                    if tauri::copy_to_clipboard(&json_str).await.is_ok() {
                        on_toast.run("Diagnostics JSON copied".to_owned());
                    } else {
                        on_toast.run("Clipboard unavailable".to_owned());
                    }
                });
            }
        }
    };

    view! {
        <div class="dev-console">
            <div class="dev-header-bar">
                <div class="dev-header-left">
                    <button type="button" class="button-secondary dev-back-btn" on:click=move |_| on_back.run(())>
                        "← Settings"
                    </button>
                    <span class="dev-badge">
                        <span class="dev-badge-dot" />
                        {format!("BEACON DEV · v{APP_VERSION}")}
                    </span>
                </div>
                <div class="dev-header-actions">
                    <button type="button" class="button-secondary" disabled=move || action_busy.get() on:click=on_force_scan>
                        <Icon kind=IconKind::RefreshCw size=13 />
                        "Force scan"
                    </button>
                    <button type="button" class="button-secondary" disabled=move || action_busy.get() on:click=on_flush>
                        <Icon kind=IconKind::Database size=13 />
                        "Flush SQLite"
                    </button>
                    <button type="button" class="button-secondary" disabled=move || action_busy.get() on:click=on_clear_dns>
                        <Icon kind=IconKind::Radio size=13 />
                        "Clear DNS"
                    </button>
                    <button type="button" class="button-secondary" on:click=move |_| on_replay_ny.run(())>
                        <Icon kind=IconKind::Snowflake size=13 />
                        "Pulse FX"
                    </button>
                    <button type="button" class="button-secondary" on:click=on_copy_json>
                        <Icon kind=IconKind::Copy size=13 />
                        "Copy JSON"
                    </button>
                    <button type="button" class="button-secondary dev-lock-btn" on:click=move |_| on_lock.run(())>
                        <Icon kind=IconKind::LockKeyhole size=13 />
                        "Lock"
                    </button>
                </div>
            </div>

            <section class="dev-kpi-grid">
                <article class="metric-card tone-safe">
                    <div class="metric-top">
                        <Icon kind=IconKind::Activity size=14 />
                        <span>"UI Frame Rate"</span>
                    </div>
                    <div class="metric-body">
                        <div class="metric-value">{move || format!("{:.0} fps", fps.get())}</div>
                        <MetricSparkline values=fps_history id="dev-fps" />
                    </div>
                    <div class="metric-note">{move || format!("{:.1} ms/frame · IPC {:.2} ms", frame_ms.get(), ipc_rtt_ms.get())}</div>
                </article>

                <article class="metric-card tone-ivory">
                    <div class="metric-top">
                        <Icon kind=IconKind::Gauge size=14 />
                        <span>"Scanner Latency"</span>
                    </div>
                    <div class="metric-body">
                        <div class="metric-value">
                            {move || telemetry.get().map(|t| format!("{:.2} ms", t.scan_ms_last)).unwrap_or_else(|| "—".to_owned())}
                        </div>
                    </div>
                    <div class="metric-note">
                        {move || telemetry.get().map(|t| format!("avg {:.2} · p95 {:.2} · max {:.2} ms", t.scan_ms_avg, t.scan_ms_p95, t.scan_ms_max)).unwrap_or_else(|| "Waiting…".to_owned())}
                    </div>
                </article>

                <article class="metric-card tone-ivory">
                    <div class="metric-top">
                        <Icon kind=IconKind::Cpu size=14 />
                        <span>"Process & Memory"</span>
                    </div>
                    <div class="metric-body">
                        <div class="metric-value">
                            {move || telemetry.get().and_then(|t| t.rss_kb).map(|kb| format!("{:.1} MB", kb as f64 / 1024.0)).unwrap_or_else(|| {
                                telemetry.get().map(|t| format!("PID {}", t.app_pid)).unwrap_or_else(|| "—".to_owned())
                            })}
                        </div>
                    </div>
                    <div class="metric-note">
                        {move || telemetry.get().map(|t| format!("PID {} · up {} · {}/{}", t.app_pid, format_uptime(t.uptime_secs), t.os, t.arch)).unwrap_or_else(|| "—".to_owned())}
                    </div>
                </article>

                <article class="metric-card tone-ivory">
                    <div class="metric-top">
                        <Icon kind=IconKind::Radio size=14 />
                        <span>"DNS Cache Hit Rate"</span>
                    </div>
                    <div class="metric-body">
                        <div class="metric-value">
                            {move || telemetry.get().map(|t| {
                                let total = t.dns_hits + t.dns_misses;
                                if total == 0 {
                                    "100%".to_owned()
                                } else {
                                    format!("{:.1}%", (t.dns_hits as f64 / total as f64) * 100.0)
                                }
                            }).unwrap_or_else(|| "—".to_owned())}
                        </div>
                    </div>
                    <div class="metric-note">
                        {move || telemetry.get().map(|t| format!("{}/{} cached · {} pending · {} workers", t.dns_cache_entries, t.dns_cache_capacity, t.dns_pending, t.dns_workers)).unwrap_or_else(|| "—".to_owned())}
                    </div>
                </article>
            </section>

            <section class="dev-cards-grid">
                <article class="page-panel dev-card">
                    <h3><Icon kind=IconKind::Gauge size=15 /> "Scanner Engine"</h3>
                    <div class="dev-kv-list">
                        <DevKv label="Worker status" value=Signal::derive(move || telemetry.get().map(|t| if t.scanner_online { if t.scan_inflight { "Online (scanning)" } else { "Online (idle)" } } else { "Offline" }.to_owned()).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Monitoring" value=Signal::derive(move || telemetry.get().map(|t| if t.monitoring { "Active" } else { "Paused" }.to_owned()).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Completed scans" value=Signal::derive(move || telemetry.get().map(|t| t.total_scans.to_string()).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Raw / Public rows / Sockets" value=Signal::derive(move || telemetry.get().map(|t| format!("{} / {} / {}", t.last_raw_sockets, t.active_rows, t.active_sockets)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Scan min / avg / p95 / max" value=Signal::derive(move || telemetry.get().map(|t| format!("{:.2} / {:.2} / {:.2} / {:.2} ms", t.scan_ms_min, t.scan_ms_avg, t.scan_ms_p95, t.scan_ms_max)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Last backend error" value=Signal::derive(move || telemetry.get().and_then(|t| t.last_error).unwrap_or_else(|| "None".to_owned())) />
                    </div>
                </article>

                <article class="page-panel dev-card">
                    <h3><Icon kind=IconKind::Database size=15 /> "SQLite & Local Storage"</h3>
                    <div class="dev-kv-list">
                        <DevKv label="history.db / WAL size" value=Signal::derive(move || telemetry.get().map(|t| format!("{} / {}", format_bytes(t.db_size_bytes), format_bytes(t.wal_size_bytes))).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Stored history rows" value=Signal::derive(move || telemetry.get().map(|t| format!("{} rows", t.db_row_count)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Pending batch buffer" value=Signal::derive(move || telemetry.get().map(|t| format!("{} entries ({}s since flush)", t.pending_history_entries, t.secs_since_flush)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="SQLite WAL flushes" value=Signal::derive(move || telemetry.get().map(|t| t.sqlite_flushes.to_string()).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="RAM baseline / Trust ledger" value=Signal::derive(move || telemetry.get().map(|t| format!("{} baseline · {} trusted", t.baseline_entries, t.trusted_count)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Config directory" value=Signal::derive(move || telemetry.get().map(|t| t.config_dir).unwrap_or_else(|| "—".to_owned())) />
                    </div>
                </article>

                <article class="page-panel dev-card">
                    <h3><Icon kind=IconKind::Radio size=15 /> "Reverse DNS Pool"</h3>
                    <div class="dev-kv-list">
                        <DevKv label="Worker pool" value=Signal::derive(move || telemetry.get().map(|t| format!("{} persistent threads", t.dns_workers)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Cache occupancy" value=Signal::derive(move || telemetry.get().map(|t| format!("{} / {}", t.dns_cache_entries, t.dns_cache_capacity)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Pending lookups" value=Signal::derive(move || telemetry.get().map(|t| t.dns_pending.to_string()).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="Cache hits / misses" value=Signal::derive(move || telemetry.get().map(|t| format!("{} / {}", t.dns_hits, t.dns_misses)).unwrap_or_else(|| "—".to_owned())) />
                        <DevKv label="PTR resolved / failed" value=Signal::derive(move || telemetry.get().map(|t| format!("{} / {}", t.dns_resolved, t.dns_failed)).unwrap_or_else(|| "—".to_owned())) />
                    </div>
                </article>

                <article class="page-panel dev-card">
                    <h3><Icon kind=IconKind::Layers size=15 /> "WebView & WASM Runtime"</h3>
                    <div class="dev-kv-list">
                        <DevKv label="FPS / Frame budget" value=Signal::derive(move || format!("{:.1} fps ({:.2} ms)", fps.get(), frame_ms.get())) />
                        <DevKv label="Tauri IPC round-trip" value=Signal::derive(move || format!("{:.2} ms", ipc_rtt_ms.get())) />
                        <DevKv label="DOM nodes" value=Signal::derive(move || dom_nodes.get().to_string()) />
                        <DevKv label="Viewport / DPR" value=Signal::derive(move || { let (vw, vh, dpr) = viewport.get(); format!("{vw}×{vh} @ {dpr:.2}x") }) />
                        <DevKv label="Runtime flags" value=Signal::derive(move || format!("{} · {} · winter={} · fs={}", platform.get(), language.get().code(), winter_mode.get(), fullscreen.get())) />
                    </div>
                </article>
            </section>
        </div>
    }
}

#[component]
fn DevKv(label: &'static str, value: Signal<String>) -> impl IntoView {
    view! {
        <div class="dev-kv-row">
            <span>{label}</span>
            <code title=move || value.get()>{move || value.get()}</code>
        </div>
    }
}
