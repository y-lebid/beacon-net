use crate::celebration::{
    NY_SEEN_STORAGE_KEY, NewYearCelebration, current_local_year, is_new_years_day,
};
use crate::charts::{ActivityChart, AnimatedNumber, EngineSparkline, MetricSparkline};
use crate::dev_console::DevConsolePage;
use crate::i18n::{
    APP_VERSION, Filter, LANGUAGE_OPTIONS, Language, T, translate_signal_reason, translations,
};
use crate::icons::{BeaconMascot, Icon, IconKind, LinuxBtnKind, LinuxWindowIcon, WinterModeCtx};

fn rubber_band(offset: f64, min: f64, max: f64) -> f64 {
    if offset < min {
        min - (min - offset).powf(0.72) * 0.45
    } else if offset > max {
        max + (offset - max).powf(0.72) * 0.45
    } else {
        offset
    }
}
use crate::smooth_scroll::use_smooth_scroll;
use crate::snow::SnowfallCanvas;
use crate::tauri::{self, Connection, HistoryRow, Snapshot};
use gloo_timers::future::TimeoutFuture;
use leptos::{html, prelude::*, task::spawn_local};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

#[derive(Clone, Debug)]
struct TableRow(Connection);

impl PartialEq for TableRow {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.0, &other.0);
        a.pid == b.pid
            && a.process == b.process
            && a.local_port == b.local_port
            && a.remote_ip == b.remote_ip
            && a.hostname == b.hostname
            && a.provider == b.provider
            && a.remote_port == b.remote_port
            && a.status == b.status
            && a.signal == b.signal
            && a.policy == b.policy
            && a.trusted == b.trusted
            && a.count == b.count
            && a.is_new == b.is_new
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Live,
    Connections,
    History,
    Trust,
    Settings,
    Dev,
}

impl Page {
    const ALL: [Page; 5] = [
        Page::Live,
        Page::Connections,
        Page::History,
        Page::Trust,
        Page::Settings,
    ];

    fn index(self) -> usize {
        match self {
            Page::Live => 0,
            Page::Connections => 1,
            Page::History => 2,
            Page::Trust => 3,
            Page::Settings | Page::Dev => 4,
        }
    }

    fn css_name(self) -> &'static str {
        match self {
            Page::Live => "live",
            Page::Connections => "connections",
            Page::History => "history",
            Page::Trust => "trust",
            Page::Settings => "settings",
            Page::Dev => "dev",
        }
    }

    fn icon(self) -> IconKind {
        match self {
            Page::Live => IconKind::Activity,
            Page::Connections => IconKind::Link2,
            Page::History => IconKind::History,
            Page::Trust => IconKind::ShieldCheck,
            Page::Settings => IconKind::Settings,
            Page::Dev => IconKind::Cpu,
        }
    }

    fn label(self, t: T) -> &'static str {
        match self {
            Page::Live => t.nav_live,
            Page::Connections => t.nav_connections,
            Page::History => t.nav_history,
            Page::Trust => t.nav_trust,
            Page::Settings => t.nav_settings,
            Page::Dev => t.dev_console_title(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SplashPhase {
    Visible,
    Leaving,
    Done,
}

fn detect_initial_platform() -> &'static str {
    let ua = web_sys::window()
        .map(|w| {
            let nav = w.navigator();
            nav.platform()
                .ok()
                .filter(|s| !s.is_empty())
                .or_else(|| nav.user_agent().ok())
                .unwrap_or_default()
        })
        .unwrap_or_default()
        .to_ascii_lowercase();
    if ua.contains("mac") {
        "macos"
    } else if ua.contains("linux") || ua.contains("x11") {
        "linux"
    } else {
        "windows"
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (platform, set_platform) = signal(detect_initial_platform().to_owned());
    let (sys_win_icons, set_sys_win_icons) = signal(tauri::SystemWindowIcons::default());
    let is_macos = Signal::derive(move || platform.get() == "macos");
    let is_linux = Signal::derive(move || platform.get() == "linux");
    let fullscreen_shortcut = Signal::derive(move || if is_macos.get() { "⌃⌘F" } else { "F11" });
    let search_shortcut = Signal::derive(move || if is_macos.get() { "⌘K" } else { "Ctrl K" });

    let (page, set_page) = signal(Page::Live);
    let (snapshot, set_snapshot) = signal(Option::<Snapshot>::None);
    let (history, set_history) = signal(Vec::<HistoryRow>::new());
    let (ledger, set_ledger) = signal(Vec::<String>::new());
    let (query, set_query) = signal(String::new());
    let (filter, set_filter) = signal(Filter::All);
    let (selected_key, set_selected_key) = signal(Option::<String>::None);
    let (toast, set_toast) = signal(String::new());
    let (backend_error, set_backend_error) = signal(String::new());
    let (pending_trust, set_pending_trust) = signal(Option::<Connection>::None);
    let (maximized, set_maximized) = signal(false);
    let (fullscreen, set_fullscreen) = signal(false);
    let (sidebar_collapsed, set_sidebar_collapsed) = signal(false);
    let (inspector_open, set_inspector_open) = signal(true);

    let initial_lang = tauri::storage_get("beacon.language")
        .as_deref()
        .and_then(Language::from_code)
        .unwrap_or(Language::En);
    let (language, set_language) = signal(initial_lang);
    let t = Signal::derive(move || translations(language.get()));

    let initial_winter = tauri::storage_get("beacon.winterMode").as_deref() == Some("true");
    let (winter_mode, set_winter_mode) = signal(initial_winter);
    provide_context(WinterModeCtx(winter_mode));

    let initial_dev = tauri::storage_get("beacon.devUnlocked").as_deref() == Some("true");
    let (dev_unlocked, set_dev_unlocked) = signal(initial_dev);

    let (pending_update, set_pending_update) = signal(Option::<String>::None);
    let (update_dismissed, set_update_dismissed) = signal(false);
    let (update_phase, set_update_phase) = signal(UpdatePhase::Idle);
    let (update_progress, set_update_progress) = signal(Option::<u8>::None);
    let (update_error, set_update_error) = signal(Option::<String>::None);
    let (splash_phase, set_splash_phase) = signal(SplashPhase::Visible);
    let (ny_celebration, set_ny_celebration) = signal(Option::<(u64, u32)>::None);
    let ny_run_seq = StoredValue::new_local(0u64);
    let mascot_tap_state = StoredValue::new_local((0u8, 0.0f64));

    let trigger_ny_celebration = Callback::new(move |_: ()| {
        let year = current_local_year();
        let next_id = ny_run_seq.with_value(|v| *v + 1);
        ny_run_seq.set_value(next_id);
        set_ny_celebration.set(Some((next_id, year)));
    });

    let on_mascot_click = move |ev: web_sys::MouseEvent| {
        ev.stop_propagation();
        let now = web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0);
        let fired = mascot_tap_state.with_value(|&(count, last_ms)| {
            if now - last_ms <= 2200.0 {
                count + 1
            } else {
                1
            }
        });
        if fired >= 5 {
            mascot_tap_state.set_value((0, 0.0));
            trigger_ny_celebration.run(());
        } else {
            mascot_tap_state.set_value((fired, now));
        }
    };

    let search_ref = NodeRef::<html::Input>::new();
    let main_pane_ref = NodeRef::<html::Main>::new();
    let nav_ref = NodeRef::<html::Nav>::new();
    let nav_pill_ref = NodeRef::<html::Span>::new();
    let (nav_dragging, set_nav_dragging) = signal(false);
    let (nav_drag_idx, set_nav_drag_idx) = signal(Option::<usize>::None);
    // (pointer_down, is_drag_started, nav_top, start_y, last_y)
    let nav_drag_meta = StoredValue::new_local((false, false, 0.0f64, 0.0f64, 0.0f64));
    use_smooth_scroll(main_pane_ref, is_macos, None);

    // Keep sidebar active pill synced whenever page changes (click, keyboard, or dev console)
    Effect::new(move |_| {
        let idx = page.get().index();
        if !nav_dragging.get_untracked()
            && let Some(pill) = nav_pill_ref.get_untracked()
        {
            let _ = web_sys::HtmlElement::style(&pill)
                .set_property("transform", &format!("translate3d(0, {}px, 0)", idx * 46));
        }
    });

    // Persist winterMode
    Effect::new(move |_| {
        tauri::storage_set("beacon.winterMode", if winter_mode.get() { "true" } else { "false" });
    });

    // Persist language & update <html lang, dir>
    Effect::new(move |_| {
        let lang = language.get();
        let code = lang.code();
        tauri::storage_set("beacon.language", code);
        if let Some(doc) = web_sys::window().and_then(|w| w.document())
            && let Some(el) = doc.document_element()
        {
            let _ = el.set_attribute("lang", code);
            let _ = el.set_attribute("dir", if lang.is_rtl() { "rtl" } else { "ltr" });
        }
    });

    // Authoritative platform detection from Rust backend
    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(p) = tauri::get_platform().await {
                set_platform.set(p);
            }
        });
    });

    // Splash sequence (1050ms leaving -> 1500ms done) + automatic Jan 1 celebration
    Effect::new(move |_| {
        spawn_local(async move {
            TimeoutFuture::new(1050).await;
            set_splash_phase.set(SplashPhase::Leaving);
            TimeoutFuture::new(450).await;
            set_splash_phase.set(SplashPhase::Done);

            if is_new_years_day() {
                let year = current_local_year();
                let year_str = year.to_string();
                if tauri::storage_get(NY_SEEN_STORAGE_KEY).as_deref() != Some(year_str.as_str()) {
                    tauri::storage_set(NY_SEEN_STORAGE_KEY, &year_str);
                    TimeoutFuture::new(220).await;
                    trigger_ny_celebration.run(());
                }
            }
        });
    });

    let apply_window_state = Callback::new(move |ws: tauri::WindowState| {
        set_fullscreen.set(ws.fullscreen);
        set_maximized.set(ws.maximized);
        tauri::storage_set(
            "beacon.fullscreen",
            if ws.fullscreen { "true" } else { "false" },
        );
    });

    let set_fullscreen_mode = Callback::new(move |next: bool| {
        spawn_local(async move {
            match tauri::window_set_fullscreen(next).await {
                Ok(ws) => {
                    apply_window_state.run(ws);
                    // On macOS, native fullscreen transitions animate asynchronously
                    // and finalize `is_fullscreen()` after `windowDidExitFullScreen:`.
                    TimeoutFuture::new(750).await;
                    if let Ok(settled) = tauri::get_window_state().await {
                        apply_window_state.run(settled);
                    }
                }
                Err(err) => set_backend_error.set(err),
            }
        });
    });

    let toggle_fullscreen = Callback::new(move |_: ()| {
        let next = !fullscreen.get_untracked();
        set_fullscreen_mode.run(next);
    });

    let toggle_maximize = Callback::new(move |_: ()| {
        spawn_local(async move {
            match tauri::window_toggle_maximize().await {
                Ok(ws) => {
                    apply_window_state.run(ws);
                    TimeoutFuture::new(750).await;
                    if let Ok(settled) = tauri::get_window_state().await {
                        apply_window_state.run(settled);
                    }
                }
                Err(err) => set_backend_error.set(err),
            }
        });
    });

    // Restore fullscreen & sync window state on resize and native Tauri window events
    let resize_closure = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::Event)>>);
    let window_state_closure = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::Event)>>);
    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(icons) = tauri::get_system_window_icons().await {
                set_sys_win_icons.set(icons);
            }
            if tauri::storage_get("beacon.fullscreen").as_deref() == Some("true") {
                let _ = tauri::window_set_fullscreen(true).await;
            }
            if let Ok(ws) = tauri::get_window_state().await {
                apply_window_state.run(ws);
            }
        });

        if let Some(win) = web_sys::window() {
            let cb = Closure::new(move |_: web_sys::Event| {
                spawn_local(async move {
                    if let Ok(ws) = tauri::get_window_state().await {
                        apply_window_state.run(ws);
                    }
                });
            });
            let _ = win.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            resize_closure.update_value(|slot| *slot = Some(cb));

            let native_cb = Closure::new(move |ev: web_sys::Event| {
                if let Ok(detail) = js_sys::Reflect::get(ev.as_ref(), &JsValue::from_str("detail"))
                    && !detail.is_undefined()
                    && !detail.is_null()
                {
                    let fs = js_sys::Reflect::get(&detail, &JsValue::from_str("fullscreen"))
                        .ok()
                        .and_then(|v| v.as_bool());
                    let max = js_sys::Reflect::get(&detail, &JsValue::from_str("maximized"))
                        .ok()
                        .and_then(|v| v.as_bool());
                    if let (Some(fullscreen), Some(maximized)) = (fs, max) {
                        apply_window_state.run(tauri::WindowState {
                            fullscreen,
                            maximized,
                        });
                    }
                }
            });
            let _ = win.add_event_listener_with_callback(
                "beacon-window-state",
                native_cb.as_ref().unchecked_ref(),
            );
            window_state_closure.update_value(|slot| *slot = Some(native_cb));
        }
    });
    on_cleanup(move || {
        resize_closure.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(win) = web_sys::window()
            {
                let _ = win.remove_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            }
        });
        window_state_closure.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(win) = web_sys::window()
            {
                let _ = win.remove_event_listener_with_callback(
                    "beacon-window-state",
                    cb.as_ref().unchecked_ref(),
                );
            }
        });
    });

    // Check for updates
    let check_for_updates = Callback::new(move |manual: bool| {
        if manual {
            set_update_phase.set(UpdatePhase::Checking);
            set_update_error.set(None);
        }
        spawn_local(async move {
            match tauri::check_update().await {
                Ok(Some(version)) => {
                    set_pending_update.set(Some(version));
                    set_update_dismissed.set(false);
                    set_update_phase.set(UpdatePhase::Available);
                    set_update_error.set(None);
                }
                Ok(None) => {
                    if manual {
                        set_update_phase.set(UpdatePhase::UpToDate);
                    }
                }
                Err(err) => {
                    if manual {
                        set_update_phase.set(UpdatePhase::Error);
                        set_update_error.set(Some(err));
                    }
                }
            }
        });
    });

    let install_update = Callback::new(move |_: ()| {
        if pending_update.get_untracked().is_none()
            || update_phase.get_untracked() == UpdatePhase::Downloading
        {
            return;
        }
        set_update_phase.set(UpdatePhase::Downloading);
        set_update_progress.set(Some(0));
        set_update_error.set(None);

        // Poll progress while download runs
        spawn_local(async move {
            loop {
                TimeoutFuture::new(150).await;
                if update_phase.get_untracked() != UpdatePhase::Downloading {
                    break;
                }
                if let Ok(pct) = tauri::get_update_progress().await {
                    set_update_progress.set(pct);
                }
            }
        });

        spawn_local(async move {
            if let Err(err) = tauri::install_update().await {
                set_update_phase.set(UpdatePhase::Error);
                set_update_error.set(Some(err));
            }
        });
    });

    // Auto-check updates 2.5s after mount
    Effect::new(move |_| {
        spawn_local(async move {
            TimeoutFuture::new(2500).await;
            check_for_updates.run(false);
        });
    });

    // Refresh snapshot/history/ledger loop (650ms active, 2500ms while window is hidden)
    let alive = Arc::new(AtomicBool::new(true));
    let alive_cleanup = alive.clone();
    Effect::new(move |_| {
        let alive_flag = alive.clone();
        spawn_local(async move {
            if let Ok(list) = tauri::get_trust_ledger().await {
                set_ledger.set(list);
            }
            while alive_flag.load(Ordering::Relaxed) {
                let is_hidden = web_sys::window()
                    .and_then(|w| w.document())
                    .map(|d| d.hidden())
                    .unwrap_or(false);
                match tauri::get_snapshot().await {
                    Ok(data) => {
                        set_snapshot.set(Some(data));
                        set_backend_error.set(String::new());
                        if !is_hidden {
                            let cur_page = page.get_untracked();
                            if cur_page == Page::History
                                && let Ok(rows) = tauri::get_history().await
                            {
                                set_history.set(rows);
                            }
                            if cur_page == Page::Trust
                                && let Ok(list) = tauri::get_trust_ledger().await
                            {
                                set_ledger.set(list);
                            }
                        }
                    }
                    Err(err) => set_backend_error.set(err),
                }
                TimeoutFuture::new(if is_hidden { 2500 } else { 650 }).await;
            }
        });
    });
    on_cleanup(move || {
        alive_cleanup.store(false, Ordering::Relaxed);
    });

    // Refresh history/trust immediately on tab switch
    Effect::new(move |_| {
        let cur = page.get();
        spawn_local(async move {
            if cur == Page::History
                && let Ok(rows) = tauri::get_history().await
            {
                set_history.set(rows);
            } else if cur == Page::Trust
                && let Ok(list) = tauri::get_trust_ledger().await
            {
                set_ledger.set(list);
            }
        });
    });

    // Global keyboard shortcuts (Ctrl/Cmd/Super+Q, Alt+F4, Ctrl/Cmd+K, F11/Ctrl+Cmd+F, Escape)
    let key_closure = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::KeyboardEvent)>>);
    Effect::new(move |_| {
        if let Some(win) = web_sys::window() {
            let cb = Closure::new(move |ev: web_sys::KeyboardEvent| {
                let key_lower = ev.key().to_ascii_lowercase();
                let code = ev.code();
                let is_mod = ev.ctrl_key() || ev.meta_key();
                if (is_mod && !ev.alt_key() && (key_lower == "q" || code == "KeyQ"))
                    || (!is_macos.get_untracked() && ev.alt_key() && ev.key() == "F4")
                {
                    ev.prevent_default();
                    spawn_local(async move {
                        let _ = tauri::window_close().await;
                    });
                    return;
                }
                if is_mod && !ev.alt_key() && (key_lower == "k" || code == "KeyK") {
                    ev.prevent_default();
                    if let Some(input) = search_ref.get_untracked() {
                        let _ = input.focus();
                    }
                    return;
                }
                let fs_pressed = if is_macos.get_untracked() {
                    ev.ctrl_key() && ev.meta_key() && (key_lower == "f" || code == "KeyF")
                } else {
                    ev.key() == "F11"
                };
                if fs_pressed {
                    ev.prevent_default();
                    toggle_fullscreen.run(());
                    return;
                }
                if ev.key() == "Escape" {
                    if pending_trust.get_untracked().is_some() {
                        set_pending_trust.set(None);
                    } else {
                        let active_is_input = web_sys::window()
                            .and_then(|w| w.document())
                            .and_then(|d| d.active_element())
                            .map(|el| el.dyn_ref::<web_sys::HtmlInputElement>().is_some())
                            .unwrap_or(false);
                        if !query.get_untracked().is_empty()
                            || selected_key.get_untracked().is_some()
                            || active_is_input
                        {
                            set_query.set(String::new());
                            set_selected_key.set(None);
                            if let Some(el) = web_sys::window()
                                .and_then(|w| w.document())
                                .and_then(|d| d.active_element())
                                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                            {
                                let _ = el.blur();
                            }
                        } else if fullscreen.get_untracked() {
                            set_fullscreen_mode.run(false);
                        }
                    }
                }
            });
            let _ = win.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            key_closure.update_value(|slot| *slot = Some(cb));
        }
    });
    on_cleanup(move || {
        key_closure.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(win) = web_sys::window()
            {
                let _ = win.remove_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            }
        });
    });

    // Derived state
    let selected = Memo::new(move |_| {
        let key = selected_key.get()?;
        let snap = snapshot.get()?;
        snap.connections.into_iter().find(|r| r.key() == key)
    });

    let visible_rows = Memo::new(move |_| {
        let q = query.get().trim().to_ascii_lowercase();
        let flt = filter.get();
        let Some(snap) = snapshot.get() else {
            return Vec::new();
        };
        snap.connections
            .into_iter()
            .filter(|row| {
                let filter_match = match flt {
                    Filter::All => true,
                    Filter::New => row.is_new,
                    _ => row.signal == flt.signal_code(),
                };
                let query_match = q.is_empty()
                    || row.process.to_ascii_lowercase().contains(&q)
                    || row.exe_path.to_ascii_lowercase().contains(&q)
                    || row.pid.to_string().contains(&q)
                    || row.remote_ip.to_ascii_lowercase().contains(&q)
                    || row.hostname.to_ascii_lowercase().contains(&q)
                    || row
                        .provider
                        .as_deref()
                        .map(|p| p.to_ascii_lowercase().contains(&q))
                        .unwrap_or(false)
                    || row.remote_port.to_string().contains(&q)
                    || row.local_port.to_string().contains(&q)
                    || row.status.to_ascii_lowercase().contains(&q)
                    || row.signal.to_ascii_lowercase().contains(&q);
                filter_match && query_match
            })
            .map(TableRow)
            .collect::<Vec<_>>()
    });

    let signal_counts = Memo::new(move |_| {
        snapshot
            .get()
            .map(|s| {
                let mut total = 0usize;
                let mut unknown = 0usize;
                let mut port_drift = 0usize;
                let mut locked = 0usize;
                let mut standby = 0usize;
                for r in &s.connections {
                    total += r.count;
                    match r.signal.as_str() {
                        "UNKNOWN" => unknown += r.count,
                        "PORT-DRIFT" => port_drift += r.count,
                        "LOCKED" => locked += r.count,
                        "STANDBY" => standby += r.count,
                        _ => {}
                    }
                }
                (total, unknown, port_drift, locked, standby)
            })
            .unwrap_or((0, 0, 0, 0, 0))
    });

    let total_sockets = Memo::new(move |_| signal_counts.get().0);

    let count_signal = move |sig: &'static str| -> usize {
        let (_, unknown, port_drift, locked, standby) = signal_counts.get();
        match sig {
            "UNKNOWN" => unknown,
            "PORT-DRIFT" => port_drift,
            "LOCKED" => locked,
            "STANDBY" => standby,
            _ => 0,
        }
    };

    let activity_values = Signal::derive(move || {
        snapshot.get().map(|s| s.activity).unwrap_or_default()
    });
    let monitoring_live = Signal::derive(move || {
        snapshot.get().map(|s| s.monitoring).unwrap_or(true)
    });

    let toggle_monitoring = move |_| {
        let enabled = !snapshot.get_untracked().map(|s| s.monitoring).unwrap_or(true);
        spawn_local(async move {
            if let Err(err) = tauri::set_monitoring(enabled).await {
                set_backend_error.set(err);
            } else if let Ok(data) = tauri::get_snapshot().await {
                set_snapshot.set(Some(data));
                set_backend_error.set(String::new());
            }
        });
    };

    let toggle_trust = Callback::new(move |process: String| {
        let proc_lower = process.to_ascii_lowercase();
        let currently_trusted = snapshot
            .get_untracked()
            .and_then(|s| {
                s.connections
                    .iter()
                    .find(|r| r.process.to_ascii_lowercase() == proc_lower)
                    .map(|r| r.trusted)
            })
            .unwrap_or_else(|| {
                ledger
                    .get_untracked()
                    .iter()
                    .any(|p| p.to_ascii_lowercase() == proc_lower)
            });
        let next_trusted = !currently_trusted;
        spawn_local(async move {
            match tauri::set_process_trust(process, next_trusted).await {
                Ok(_) => {
                    if let Ok(list) = tauri::get_trust_ledger().await {
                        set_ledger.set(list);
                    }
                    if let Ok(data) = tauri::get_snapshot().await {
                        set_snapshot.set(Some(data));
                        set_backend_error.set(String::new());
                    }
                }
                Err(err) => set_backend_error.set(err),
            }
        });
    });

    let copy_endpoint = Callback::new(move |row: Connection| {
        let endpoint = format!("{}:{}", row.remote_ip, row.remote_port);
        let tr = t.get_untracked();
        spawn_local(async move {
            let msg = if tauri::copy_to_clipboard(&endpoint).await.is_ok() {
                tr.endpoint_copied
            } else {
                tr.clipboard_unavailable
            };
            set_toast.set(msg.to_owned());
            TimeoutFuture::new(1800).await;
            set_toast.set(String::new());
        });
    });

    let show_toast = Callback::new(move |msg: String| {
        spawn_local(async move {
            set_toast.set(msg);
            TimeoutFuture::new(1800).await;
            set_toast.set(String::new());
        });
    });

    let select_row = Callback::new(move |key: String| {
        set_selected_key.set(Some(key));
        set_inspector_open.set(true);
    });

    let shell_class = move || {
        format!(
            "window-shell {} {} {} {} {} {} {} {}",
            if is_macos.get() { "is-macos" } else { "" },
            if is_linux.get() { "is-linux" } else { "" },
            if sidebar_collapsed.get() { "sidebar-is-collapsed" } else { "" },
            if inspector_open.get() { "inspector-is-open" } else { "" },
            if winter_mode.get() { "winter-mode" } else { "" },
            if maximized.get() { "is-maximized" } else { "" },
            if fullscreen.get() { "is-fullscreen" } else { "" },
            if splash_phase.get() == SplashPhase::Visible { "is-splashing" } else { "" },
        )
    };

    view! {
        <div class=shell_class>
            <Show when=move || winter_mode.get()>
                <SnowfallCanvas />
            </Show>

            {move || ny_celebration.get().map(|(run_id, year)| {
                let greeting = Signal::derive(move || t.get().happy_new_year().to_owned());
                let on_finish = Callback::new(move |_: ()| {
                    set_ny_celebration.update(|cur| {
                        if matches!(cur, Some((id, _)) if *id == run_id) {
                            *cur = None;
                        }
                    });
                });
                view! {
                    <NewYearCelebration year=year greeting=greeting on_finish=on_finish />
                }
            })}

            <div class="window-backdrop" aria-hidden="true">
                <img
                    src=move || if winter_mode.get() { "/background-winter.png?v=hd" } else { "/background.png?v=hd" }
                    alt=""
                    decoding="async"
                    class="window-bg-art"
                />
            </div>

            <div
                class="app-layout"
                data-tauri-drag-region=""
                on:mousedown=move |ev: web_sys::MouseEvent| {
                    if !fullscreen.get_untracked() && ev.button() == 0 {
                        let is_self_or_drag = ev
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            .map(|el| el.has_attribute("data-tauri-drag-region"))
                            .unwrap_or(false);
                        if is_self_or_drag {
                            ev.prevent_default();
                            spawn_local(async {
                                let _ = tauri::window_start_dragging().await;
                            });
                        }
                    }
                }
            >
                <aside class=move || if sidebar_collapsed.get() { "sidebar collapsed" } else { "sidebar" }>
                    <div
                        data-tauri-drag-region=""
                        class=move || if sidebar_collapsed.get() { "brand-lockup collapsed" } else { "brand-lockup" }
                        on:dblclick=move |_| toggle_maximize.run(())
                    >
                        <span
                            class="brand-mascot-trigger"
                            on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                            on:dblclick=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                            on:click=on_mascot_click
                        >
                            <BeaconMascot class="brand-logo" live=monitoring_live />
                        </span>
                        <Show when=move || !sidebar_collapsed.get()>
                            <div class="brand-copy" data-tauri-drag-region=""><b data-tauri-drag-region="">"Beacon"</b></div>
                        </Show>
                    </div>

                    <nav
                        node_ref=nav_ref
                        class=move || if nav_dragging.get() { "nav-jelly-dragging" } else { "" }
                        on:pointerdown=move |ev: web_sys::PointerEvent| {
                            if ev.button() != 0 {
                                return;
                            }
                            let Some(nav_el) = nav_ref.get_untracked() else {
                                return;
                            };
                            let rect_top = nav_el.get_bounding_client_rect().top();
                            let cy = ev.client_y() as f64;
                            // Wait for >= 6px drag movement before activating jelly drag mode
                            nav_drag_meta.set_value((true, false, rect_top, cy, cy));
                        }
                        on:pointermove=move |ev: web_sys::PointerEvent| {
                            let (down, started, rect_top, start_y, last_y) = nav_drag_meta.get_value();
                            if !down {
                                return;
                            }
                            let cy = ev.client_y() as f64;
                            if !started {
                                if (cy - start_y).abs() < 6.0 {
                                    return;
                                }
                                if let Some(nav_el) = nav_ref.get_untracked() {
                                    let _ = nav_el.set_pointer_capture(ev.pointer_id());
                                }
                                set_nav_dragging.set(true);
                            }
                            let vy = cy - last_y;
                            let step = 46.0;
                            let max_idx = Page::ALL.len() - 1;
                            let max_y = (max_idx as f64) * step;
                            let clamped = rubber_band((cy - rect_top) - 21.0, 0.0, max_y);
                            let idx = (clamped / step).round().clamp(0.0, max_idx as f64) as usize;
                            nav_drag_meta.set_value((true, true, rect_top, start_y, cy));
                            if nav_drag_idx.get_untracked() != Some(idx) {
                                set_nav_drag_idx.set(Some(idx));
                            }
                            if let Some(pill) = nav_pill_ref.get_untracked() {
                                let sy = 1.05 + (vy.abs() * 0.007).min(0.13);
                                let sx = 0.985 - (vy.abs() * 0.002).min(0.025);
                                let _ = web_sys::HtmlElement::style(&pill).set_property(
                                    "transform",
                                    &format!("translate3d(0, {clamped:.2}px, 0) scale({sx:.3}, {sy:.3})"),
                                );
                            }
                        }
                        on:pointerup=move |ev: web_sys::PointerEvent| {
                            let (down, started, rect_top, _, _) = nav_drag_meta.get_value();
                            if !down {
                                return;
                            }
                            nav_drag_meta.set_value((false, false, 0.0, 0.0, 0.0));
                            let max_idx = Page::ALL.len() - 1;
                            let local_y = (ev.client_y() as f64 - rect_top) - 21.0;
                            let idx = (local_y / 46.0).round().clamp(0.0, max_idx as f64) as usize;
                            let next_page = Page::ALL[idx];

                            if started {
                                if let Some(nav_el) = nav_ref.get_untracked() {
                                    let _ = nav_el.release_pointer_capture(ev.pointer_id());
                                }
                                set_nav_drag_idx.set(None);
                                set_nav_dragging.set(false);
                                // Defer target transform 1 frame so CSS spring transition re-enables after .is-jelly removal
                                let target_y = next_page.index() * 46;
                                spawn_local(async move {
                                    TimeoutFuture::new(16).await;
                                    if !nav_dragging.get_untracked()
                                        && let Some(pill) = nav_pill_ref.get_untracked()
                                    {
                                        let _ = web_sys::HtmlElement::style(&pill)
                                            .set_property("transform", &format!("translate3d(0, {target_y}px, 0)"));
                                    }
                                });
                            }
                            if page.get_untracked() != next_page {
                                set_page.set(next_page);
                            }
                        }
                        on:pointercancel=move |ev: web_sys::PointerEvent| {
                            let (_, started, _, _, _) = nav_drag_meta.get_value();
                            if started && let Some(nav_el) = nav_ref.get_untracked() {
                                let _ = nav_el.release_pointer_capture(ev.pointer_id());
                            }
                            nav_drag_meta.set_value((false, false, 0.0, 0.0, 0.0));
                            set_nav_drag_idx.set(None);
                            set_nav_dragging.set(false);
                            let target_y = page.get_untracked().index() * 46;
                            if let Some(pill) = nav_pill_ref.get_untracked() {
                                let _ = web_sys::HtmlElement::style(&pill)
                                    .set_property("transform", &format!("translate3d(0, {target_y}px, 0)"));
                            }
                        }
                    >
                        <span
                            node_ref=nav_pill_ref
                            class=move || if nav_dragging.get() { "nav-active-pill is-jelly" } else { "nav-active-pill" }
                            aria-hidden="true"
                            style:transform=move || format!("translate3d(0, {}px, 0)", page.get().index() * 46)
                        />
                        {Page::ALL.into_iter().map(|item| {
                            let item_idx = item.index();
                            view! {
                                <button
                                    type="button"
                                    title=move || item.label(t.get())
                                    class=move || {
                                        let active = match nav_drag_idx.get() {
                                            Some(di) => di == item_idx,
                                            None => page.get() == item,
                                        };
                                        if active { "nav-item active" } else { "nav-item" }
                                    }
                                    on:click=move |ev: web_sys::MouseEvent| {
                                        // Only handle keyboard activation (detail == 0); pointerup owns all mouse/touch
                                        if ev.detail() == 0 {
                                            set_page.set(item);
                                        }
                                    }
                                >
                                    <Icon kind=item.icon() size=19 />
                                    <span>{move || item.label(t.get())}</span>
                                    {(item == Page::Live).then(|| view! { <span class="nav-indicator" /> })}
                                </button>
                            }
                        }).collect_view()}
                    </nav>

                    <div class="sidebar-spacer" data-tauri-drag-region="" />

                    <div class="engine-card">
                        <div class="engine-card-head">
                            <span>
                                <i class=move || if snapshot.get().map(|s| s.scanner_online).unwrap_or(false) { "engine-dot online" } else { "engine-dot idle" } />
                                " "
                                {move || t.get().engine_label}
                            </span>
                            <b class=move || if snapshot.get().map(|s| s.scanner_online).unwrap_or(false) { "good" } else { "dim" }>
                                {move || if snapshot.get().map(|s| s.scanner_online).unwrap_or(false) { t.get().online } else { t.get().idle }}
                            </b>
                        </div>
                        <div class="engine-metric">
                            <strong>
                                {move || snapshot.get().map(|s| format!("{:.2}", s.scan_ms)).unwrap_or_else(|| "—".to_owned())}
                            </strong>
                            <span>{move || t.get().ms_scan}</span>
                        </div>
                        <EngineSparkline values=activity_values />
                        <div class="engine-method">
                            <Icon kind=IconKind::LockKeyhole size=14 />
                            <span>{move || t.get().engine_method}</span>
                        </div>
                    </div>

                    <div class="sidebar-footer">
                        <span class="local-label">{format!("Beacon v{APP_VERSION}")}</span>
                        <button
                            type="button"
                            class="icon-button sidebar-toggle"
                            title=move || if sidebar_collapsed.get() { t.get().expand_sidebar } else { t.get().collapse_sidebar }
                            aria-label=move || if sidebar_collapsed.get() { t.get().expand_sidebar } else { t.get().collapse_sidebar }
                            on:click=move |_| set_sidebar_collapsed.update(|c| *c = !*c)
                        >
                            {move || if sidebar_collapsed.get() {
                                view! { <Icon kind=IconKind::PanelLeftOpen size=15 /> }
                            } else {
                                view! { <Icon kind=IconKind::PanelLeftClose size=15 /> }
                            }}
                        </button>
                    </div>
                </aside>

                <div class="workspace-column">
                    <header
                        data-tauri-drag-region=""
                        class="titlebar"
                        on:dblclick=move |ev: web_sys::MouseEvent| {
                            let is_drag = ev
                                .target()
                                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                                .map(|el| el.has_attribute("data-tauri-drag-region"))
                                .unwrap_or(false);
                            if is_drag {
                                toggle_maximize.run(());
                            }
                        }
                    >
                        <div class="titlebar-center" data-tauri-drag-region="">
                            <label class="global-search">
                                <Icon kind=IconKind::Search size=15 />
                                <input
                                    id="global-search"
                                    node_ref=search_ref
                                    prop:value=move || query.get()
                                    on:input=move |ev| set_query.set(event_target_value(&ev))
                                    placeholder=move || t.get().search_placeholder
                                />
                                <kbd>{move || search_shortcut.get()}</kbd>
                            </label>
                        </div>

                        <div class="titlebar-actions">
                            <div class="glass-cluster status-cluster">
                                <button
                                    type="button"
                                    class=move || if snapshot.get().map(|s| s.monitoring).unwrap_or(false) { "live-toggle is-live" } else { "live-toggle is-paused" }
                                    on:click=toggle_monitoring
                                >
                                    {move || if snapshot.get().map(|s| s.monitoring).unwrap_or(false) {
                                        view! { <span class="pulse-dot" /> }.into_any()
                                    } else {
                                        view! { <Icon kind=IconKind::Pause size=13 /> }.into_any()
                                    }}
                                    {move || if snapshot.get().map(|s| s.monitoring).unwrap_or(false) { t.get().live } else { t.get().paused }}
                                </button>

                                <span class=move || if snapshot.get().map(|s| s.scanner_online).unwrap_or(false) { "engine-pill online" } else { "engine-pill offline" }>
                                    <span />
                                    {move || {
                                        let tr = t.get();
                                        if snapshot.get().map(|s| s.scanner_online).unwrap_or(false) {
                                            tr.rust_engine
                                        } else if !backend_error.get().is_empty() {
                                            tr.engine_error
                                        } else {
                                            tr.starting
                                        }
                                    }}
                                </span>
                            </div>

                            <div class="glass-cluster tool-cluster">
                                <button
                                    type="button"
                                    class=move || if inspector_open.get() { "icon-button glass-circle panel-toggle active" } else { "icon-button glass-circle panel-toggle" }
                                    title=move || if inspector_open.get() { t.get().hide_inspector } else { t.get().show_inspector }
                                    aria-label=move || if inspector_open.get() { t.get().hide_inspector } else { t.get().show_inspector }
                                    on:click=move |_| set_inspector_open.update(|o| *o = !*o)
                                >
                                    {move || if inspector_open.get() {
                                        view! { <Icon kind=IconKind::PanelRightClose size=16 /> }
                                    } else {
                                        view! { <Icon kind=IconKind::PanelRightOpen size=16 /> }
                                    }}
                                </button>

                                <button
                                    type="button"
                                    class=move || if fullscreen.get() { "icon-button glass-circle fullscreen-toggle active" } else { "icon-button glass-circle fullscreen-toggle" }
                                    title=move || {
                                        let sc = fullscreen_shortcut.get();
                                        if fullscreen.get() { t.get().exit_fullscreen(sc) } else { t.get().enter_fullscreen(sc) }
                                    }
                                    aria-label=move || {
                                        let sc = fullscreen_shortcut.get();
                                        if fullscreen.get() { t.get().exit_fullscreen(sc) } else { t.get().enter_fullscreen(sc) }
                                    }
                                    on:click=move |_| toggle_fullscreen.run(())
                                >
                                    {move || if fullscreen.get() {
                                        view! { <Icon kind=IconKind::Minimize size=15 /> }
                                    } else {
                                        view! { <Icon kind=IconKind::Maximize size=15 /> }
                                    }}
                                </button>
                            </div>

                            <Show when=move || !is_macos.get()>
                                <div class="window-actions">
                                    <button
                                        type="button"
                                        title=move || t.get().minimize
                                        aria-label=move || t.get().minimize
                                        on:click=move |_| spawn_local(async { let _ = tauri::window_minimize().await; })
                                    >
                                        {move || if is_linux.get() {
                                            if let Some(uri) = sys_win_icons.get().minimize {
                                                let mask = format!("url(\"{uri}\")");
                                                view! {
                                                    <span
                                                        class="sys-win-icon"
                                                        style:mask-image=mask.clone()
                                                        style:-webkit-mask-image=mask
                                                    />
                                                }.into_any()
                                            } else {
                                                view! { <LinuxWindowIcon kind=LinuxBtnKind::Minimize /> }.into_any()
                                            }
                                        } else {
                                            view! { <Icon kind=IconKind::Minus size=15 /> }.into_any()
                                        }}
                                    </button>
                                    <button
                                        type="button"
                                        title=move || if maximized.get() { t.get().restore } else { t.get().maximize }
                                        aria-label=move || if maximized.get() { t.get().restore } else { t.get().maximize }
                                        on:click=move |_| toggle_maximize.run(())
                                    >
                                        {move || {
                                            let max = maximized.get();
                                            if is_linux.get() {
                                                let icons = sys_win_icons.get();
                                                let uri = if max { icons.restore } else { icons.maximize };
                                                if let Some(uri) = uri {
                                                    let mask = format!("url(\"{uri}\")");
                                                    view! {
                                                        <span
                                                            class="sys-win-icon"
                                                            style:mask-image=mask.clone()
                                                            style:-webkit-mask-image=mask
                                                        />
                                                    }.into_any()
                                                } else {
                                                    view! { <LinuxWindowIcon kind=if max { LinuxBtnKind::Restore } else { LinuxBtnKind::Maximize } /> }.into_any()
                                                }
                                            } else if max {
                                                view! { <Icon kind=IconKind::Minimize2 size=13 /> }.into_any()
                                            } else {
                                                view! { <Icon kind=IconKind::Maximize2 size=13 /> }.into_any()
                                            }
                                        }}
                                    </button>
                                    <button
                                        type="button"
                                        class="close-button"
                                        title=move || t.get().close
                                        aria-label=move || t.get().close
                                        on:click=move |_| spawn_local(async { let _ = tauri::window_close().await; })
                                    >
                                        {move || if is_linux.get() {
                                            if let Some(uri) = sys_win_icons.get().close {
                                                let mask = format!("url(\"{uri}\")");
                                                view! {
                                                    <span
                                                        class="sys-win-icon"
                                                        style:mask-image=mask.clone()
                                                        style:-webkit-mask-image=mask
                                                    />
                                                }.into_any()
                                            } else {
                                                view! { <LinuxWindowIcon kind=LinuxBtnKind::Close /> }.into_any()
                                            }
                                        } else {
                                            view! { <Icon kind=IconKind::X size=16 /> }.into_any()
                                        }}
                                    </button>
                                </div>
                            </Show>
                        </div>
                    </header>

                    <div class="workspace-body">
                        <main node_ref=main_pane_ref class=move || format!("main-pane page-{}", page.get().css_name())>
                        <div class="page-heading" data-tauri-drag-region="">
                            <div data-tauri-drag-region="">
                                <h1 data-tauri-drag-region="">{move || page.get().label(t.get())}</h1>
                                <p data-tauri-drag-region="">{move || t.get().header_subtitle}</p>
                            </div>
                        </div>

                    <Show when=move || !backend_error.get().is_empty()>
                        <div class="error-banner">
                            <Icon kind=IconKind::AlertTriangle size=17 />
                            <div>
                                <b>{move || t.get().backend_unavailable}</b>
                                <small>{move || backend_error.get()}</small>
                            </div>
                        </div>
                    </Show>

                    <Show when=move || pending_update.get().is_some() && !update_dismissed.get()>
                        <div class="update-banner" role="status">
                            <div class="update-banner-copy">
                                <Icon kind=IconKind::Download size=16 />
                                <div>
                                    <strong>
                                        {move || t.get().update_available(&pending_update.get().unwrap_or_default())}
                                    </strong>
                                    <span>
                                        {move || {
                                            let tr = t.get();
                                            match update_phase.get() {
                                                UpdatePhase::Downloading => tr.downloading_progress(update_progress.get()),
                                                UpdatePhase::Error => match update_error.get() {
                                                    Some(e) => tr.update_failed_with_reason(&e),
                                                    None => tr.update_failed_generic.to_owned(),
                                                },
                                                _ => tr.update_ready.to_owned(),
                                            }
                                        }}
                                    </span>
                                </div>
                            </div>
                            <div class="update-banner-actions">
                                <button
                                    type="button"
                                    class="button-secondary"
                                    disabled=move || update_phase.get() == UpdatePhase::Downloading
                                    on:click=move |_| set_update_dismissed.set(true)
                                >
                                    {move || t.get().later}
                                </button>
                                <button
                                    type="button"
                                    class="button-primary"
                                    disabled=move || update_phase.get() == UpdatePhase::Downloading
                                    on:click=move |_| install_update.run(())
                                >
                                    {move || if update_phase.get() == UpdatePhase::Downloading {
                                        view! { <Icon kind=IconKind::RefreshCw size=13 class="spin" /> }
                                    } else {
                                        view! { <Icon kind=IconKind::RefreshCw size=13 /> }
                                    }}
                                    {move || if update_phase.get() == UpdatePhase::Downloading { t.get().installing } else { t.get().update_and_restart }}
                                </button>
                            </div>
                        </div>
                    </Show>

                    {move || match page.get() {
                        Page::Live => view! {
                            <div class="page-content">
                                <section class="metrics-grid">
                                    <MetricCard
                                        spark_id="sockets"
                                        icon=IconKind::Activity
                                        label=Signal::derive(move || t.get().active_sockets)
                                        value=Signal::derive(move || total_sockets.get() as f64)
                                        note=Signal::derive(move || t.get().current_snapshot)
                                        tone="ivory"
                                        spark=activity_values
                                    />
                                    <MetricCard
                                        spark_id="review"
                                        icon=IconKind::ShieldAlert
                                        label=Signal::derive(move || t.get().needs_review)
                                        value=Signal::derive(move || count_signal("UNKNOWN") as f64)
                                        note=Signal::derive(move || t.get().not_trusted)
                                        tone="warn"
                                        spark=activity_values
                                    />
                                    <MetricCard
                                        spark_id="drift"
                                        icon=IconKind::ArrowDownRight
                                        label=Signal::derive(move || t.get().port_drift)
                                        value=Signal::derive(move || count_signal("PORT-DRIFT") as f64)
                                        note=Signal::derive(move || t.get().non_standard)
                                        tone="muted"
                                        spark=activity_values
                                    />
                                    <MetricCard
                                        spark_id="trusted"
                                        icon=IconKind::ShieldCheck
                                        label=Signal::derive(move || t.get().trusted)
                                        value=Signal::derive(move || count_signal("LOCKED") as f64)
                                        note=Signal::derive(move || t.get().standard_ports)
                                        tone="ivory"
                                        spark=activity_values
                                    />
                                    <MetricCard
                                        spark_id="latency"
                                        icon=IconKind::Gauge
                                        label=Signal::derive(move || t.get().table_read)
                                        value=Signal::derive(move || snapshot.get().map(|s| s.scan_ms as f64).unwrap_or(0.0))
                                        decimals=1
                                        suffix=Signal::derive(move || format!(" {}", t.get().ms_unit))
                                        note=Signal::derive(move || t.get().tcp_table_rust)
                                        tone="ivory"
                                        spark=activity_values
                                    />
                                </section>

                                <div class="overview-grid">
                                    <section class="panel activity-panel">
                                        <PanelHeading
                                            title=Signal::derive(move || t.get().network_activity.to_owned())
                                            meta=Signal::derive(move || t.get().trace_60s.to_owned())
                                            icon=IconKind::Activity
                                        />
                                        <ActivityChart values=activity_values t=t />
                                    </section>
                                    <section class="panel signal-panel">
                                        <PanelHeading
                                            title=Signal::derive(move || t.get().signal_distribution.to_owned())
                                            meta=Signal::derive(move || t.get().sockets_count(total_sockets.get()))
                                            icon=IconKind::Radio
                                        />
                                        <SignalBar
                                            signal_class="unknown"
                                            label=Signal::derive(move || t.get().needs_review)
                                            value=Signal::derive(move || count_signal("UNKNOWN"))
                                            total=Signal::derive(move || total_sockets.get())
                                        />
                                        <SignalBar
                                            signal_class="portdrift"
                                            label=Signal::derive(move || t.get().port_drift)
                                            value=Signal::derive(move || count_signal("PORT-DRIFT"))
                                            total=Signal::derive(move || total_sockets.get())
                                        />
                                        <SignalBar
                                            signal_class="locked"
                                            label=Signal::derive(move || t.get().trusted)
                                            value=Signal::derive(move || count_signal("LOCKED"))
                                            total=Signal::derive(move || total_sockets.get())
                                        />
                                        <SignalBar
                                            signal_class="standby"
                                            label=Signal::derive(move || t.get().standby)
                                            value=Signal::derive(move || count_signal("STANDBY"))
                                            total=Signal::derive(move || total_sockets.get())
                                        />
                                    </section>
                                </div>

                                <ConnectionSection
                                    rows=visible_rows
                                    selected_key=selected_key
                                    on_select=select_row
                                    filter=filter
                                    set_filter=set_filter
                                    on_toggle_trust=toggle_trust
                                    t=t
                                    language=language
                                    is_macos=is_macos
                                />
                            </div>
                        }.into_any(),
                        Page::Connections => view! {
                            <div class="page-content">
                                <ConnectionSection
                                    rows=visible_rows
                                    selected_key=selected_key
                                    on_select=select_row
                                    filter=filter
                                    set_filter=set_filter
                                    on_toggle_trust=toggle_trust
                                    t=t
                                    language=language
                                    is_macos=is_macos
                                />
                            </div>
                        }.into_any(),
                        Page::History => view! {
                            <div class="page-content">
                                <HistoryPage rows=history t=t is_macos=is_macos />
                            </div>
                        }.into_any(),
                        Page::Trust => view! {
                            <div class="page-content">
                                <TrustPage processes=ledger on_remove=toggle_trust t=t />
                            </div>
                        }.into_any(),
                        Page::Settings => view! {
                            <div class="page-content">
                                <SettingsPage
                                    language=language
                                    set_language=set_language
                                    fullscreen=fullscreen
                                    fullscreen_shortcut=fullscreen_shortcut
                                    on_toggle_fullscreen=toggle_fullscreen
                                    winter_mode=winter_mode
                                    on_toggle_winter=Callback::new(move |_: ()| set_winter_mode.update(|w| *w = !*w))
                                    update_phase=update_phase
                                    update_error=update_error
                                    pending_version=pending_update
                                    on_check_updates=Callback::new(move |_: ()| check_for_updates.run(true))
                                    on_install_update=install_update
                                    dev_unlocked=dev_unlocked
                                    on_dev_unlocked=Callback::new(move |_: ()| {
                                        set_dev_unlocked.set(true);
                                        tauri::storage_set("beacon.devUnlocked", "true");
                                        set_page.set(Page::Dev);
                                    })
                                    on_open_dev=Callback::new(move |_: ()| set_page.set(Page::Dev))
                                    t=t
                                />
                            </div>
                        }.into_any(),
                        Page::Dev => view! {
                            <div class="page-content">
                                <DevConsolePage
                                    platform=platform
                                    language=language
                                    winter_mode=winter_mode
                                    fullscreen=fullscreen
                                    on_back=Callback::new(move |_: ()| set_page.set(Page::Settings))
                                    on_lock=Callback::new(move |_: ()| {
                                        set_dev_unlocked.set(false);
                                        tauri::storage_set("beacon.devUnlocked", "false");
                                        set_page.set(Page::Settings);
                                    })
                                    on_replay_ny=trigger_ny_celebration
                                    on_toast=show_toast
                                />
                            </div>
                        }.into_any(),
                    }}
                </main>

                <Show when=move || inspector_open.get()>
                    <aside class=move || if selected.get().is_some() { "inspector has-selection" } else { "inspector" }>
                        <div class="inspector-heading" data-tauri-drag-region="">
                            <div data-tauri-drag-region="">
                                <span class="eyebrow" data-tauri-drag-region="">{move || t.get().inspector_eyebrow}</span>
                                <h2 data-tauri-drag-region="">{move || t.get().inspector_title}</h2>
                            </div>
                            <button
                                type="button"
                                class="icon-button"
                                title=move || t.get().inspector_hide
                                on:click=move |_| set_inspector_open.set(false)
                            >
                                <Icon kind=IconKind::X size=15 />
                            </button>
                        </div>

                        {move || match selected.get() {
                            Some(row) => {
                                let row_for_trust = row.clone();
                                let row_for_copy = row.clone();
                                let restricted = row.exe_path.to_ascii_lowercase().contains("restricted")
                                    || row.process.to_ascii_lowercase().starts_with("restricted");
                                let exe_display = if row.exe_path.is_empty() {
                                    t.get().path_unavailable.to_owned()
                                } else {
                                    row.exe_path.clone()
                                };
                                view! {
                                    <div class="process-identity">
                                        <div class="process-icon">
                                            <Icon kind=IconKind::Cpu size=19 />
                                        </div>
                                        <div>
                                            <strong title=row.exe_path.clone()>{row.process.clone()}</strong>
                                            <span>
                                                {format!("PID {} ", row.pid)}
                                                <i>"·"</i>
                                                {format!(" {}", row.protocol)}
                                            </span>
                                            {restricted.then(|| view! {
                                                <small class="restricted-note" title=row.exe_path.clone()>
                                                    {move || t.get().restricted_note}
                                                </small>
                                            })}
                                        </div>
                                    </div>

                                    <SignalBadge signal=row.signal.clone() compact=false />

                                    <div class="signal-reason">
                                        <Icon kind=IconKind::CircleHelp size=14 />
                                        <span>{move || translate_signal_reason(&row.signal_reason, language.get()).to_owned()}</span>
                                    </div>

                                    <div class="detail-list">
                                        <DetailRow label=move || t.get().connection_state value=row.status.clone() />
                                        <DetailRow
                                            label=move || t.get().remote_endpoint
                                            value=if !row.hostname.is_empty() && row.hostname != row.remote_ip {
                                                format!("{} ({}:{})", row.hostname, row.remote_ip, row.remote_port)
                                            } else {
                                                format!("{}:{}", row.remote_ip, row.remote_port)
                                            }
                                        />
                                        {row.provider.clone().map(|prov| view! {
                                            <DetailRow label=move || t.get().provider value=prov />
                                        })}
                                        <DetailRow label=move || t.get().local_port value=row.local_port.to_string() />
                                        <DetailRow label=move || t.get().socket_count value=format!("×{}", row.count) />
                                        <DetailRow label=move || t.get().first_seen value=row.first_seen.clone() />
                                        <DetailRow label=move || t.get().last_seen value=row.last_seen.clone() />
                                    </div>

                                    <div class="path-block">
                                        <span>{move || t.get().executable_path}</span>
                                        <code title=row.exe_path.clone()>{exe_display}</code>
                                    </div>

                                    <div class="inspector-actions">
                                        <button
                                            type="button"
                                            class=if row.trusted { "button-secondary" } else { "button-primary" }
                                            on:click=move |_| {
                                                if row_for_trust.trusted {
                                                    toggle_trust.run(row_for_trust.process.clone());
                                                } else {
                                                    set_pending_trust.set(Some(row_for_trust.clone()));
                                                }
                                            }
                                        >
                                            {if row.trusted {
                                                view! { <Icon kind=IconKind::ShieldAlert size=15 /> {move || t.get().remove_trust} }.into_any()
                                            } else {
                                                view! { <Icon kind=IconKind::ShieldCheck size=15 /> {move || t.get().trust_process} }.into_any()
                                            }}
                                        </button>
                                        <button
                                            type="button"
                                            class="button-secondary"
                                            on:click=move |_| copy_endpoint.run(row_for_copy.clone())
                                        >
                                            <Icon kind=IconKind::Copy size=14 />
                                            {move || t.get().copy_endpoint}
                                        </button>
                                    </div>
                                }.into_any()
                            }
                            None => view! {
                                <div class="inspector-empty">
                                    <strong>{move || t.get().empty_title}</strong>
                                    <p>{move || t.get().empty_body}</p>
                                    <div class="inspector-summary">
                                        <div class="summary-tile">
                                            <span>{move || t.get().live_sockets}</span>
                                            <b>{move || total_sockets.get()}</b>
                                        </div>
                                        <div class="summary-tile">
                                            <span>{move || t.get().scan_latency}</span>
                                            <b>{move || format!("{:.2} {}", snapshot.get().map(|s| s.scan_ms).unwrap_or(0.0), t.get().ms_unit)}</b>
                                        </div>
                                    </div>
                                </div>
                            }.into_any(),
                        }}
                    </aside>
                </Show>
                    </div>
                </div>
            </div>

            <Show when=move || !toast.get().is_empty()>
                <div class="toast">
                    <Icon kind=IconKind::Check size=15 />
                    {move || toast.get()}
                </div>
            </Show>

            {move || pending_trust.get().map(|conn| {
                let proc_name = conn.process.clone();
                let proc_confirm = conn.process.clone();
                let exe = if conn.exe_path.is_empty() {
                    t.get().modal_unavailable.to_owned()
                } else {
                    conn.exe_path.clone()
                };
                let observed = !conn.first_seen.is_empty();
                view! {
                    <div
                        class="modal-backdrop"
                        role="presentation"
                        on:mousedown=move |ev: web_sys::MouseEvent| {
                            if ev.target() == ev.current_target() {
                                set_pending_trust.set(None);
                            }
                        }
                    >
                        <section class="trust-dialog" role="dialog" aria-modal="true" aria-labelledby="trust-title">
                            <span class="eyebrow">{move || t.get().modal_eyebrow}</span>
                            <h2 id="trust-title">{move || t.get().modal_title(&proc_name)}</h2>
                            <p>{move || t.get().modal_body}</p>
                            <div class="trust-path">
                                <span>{move || t.get().modal_exe_path}</span>
                                <code>{exe}</code>
                            </div>
                            <div class="trust-checks">
                                <span>{move || t.get().modal_signature} <b>{move || t.get().modal_not_checked}</b></span>
                                <span>{move || t.get().modal_sha256} <b>{move || t.get().modal_not_checked}</b></span>
                                <span>{move || t.get().modal_prev_observed} <b>{move || if observed { t.get().yes } else { t.get().no }}</b></span>
                            </div>
                            <div class="trust-dialog-actions">
                                <button type="button" class="button-secondary" on:click=move |_| set_pending_trust.set(None)>
                                    {move || t.get().cancel}
                                </button>
                                <button
                                    type="button"
                                    class="button-primary"
                                    on:click=move |_| {
                                        toggle_trust.run(proc_confirm.clone());
                                        set_pending_trust.set(None);
                                    }
                                >
                                    {move || t.get().confirm_trust}
                                </button>
                            </div>
                        </section>
                    </div>
                }
            })}

            <Show when=move || splash_phase.get() != SplashPhase::Done>
                <div class=move || if splash_phase.get() == SplashPhase::Leaving { "splash-screen leaving" } else { "splash-screen" }>
                    <div class="splash-art" />
                    <div class="splash-content">
                        <div class="mascot-radar-badge splash-badge" aria-hidden="true">
                            <span class="radar-ring ring-1" />
                            <span class="radar-ring ring-2" />
                            <BeaconMascot class="badge-mascot" live=Signal::derive(|| true) />
                        </div>
                        <strong>"BEACON"</strong>
                        <span>{move || t.get().splash_starting}</span>
                        <div class="splash-loader"><i /></div>
                    </div>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn MetricCard(
    spark_id: &'static str,
    icon: IconKind,
    #[prop(into)] label: Signal<&'static str>,
    #[prop(into)] value: Signal<f64>,
    #[prop(default = 0)] decimals: usize,
    #[prop(into, default = Signal::derive(|| String::new()))] suffix: Signal<String>,
    #[prop(into)] note: Signal<&'static str>,
    tone: &'static str,
    #[prop(into)] spark: Signal<Vec<usize>>,
) -> impl IntoView {
    view! {
        <article class=format!("metric-card tone-{tone}")>
            <div class="metric-top">
                <Icon kind=icon size=15 />
                <span>{move || label.get()}</span>
            </div>
            <div class="metric-body">
                <div class="metric-value">
                    <AnimatedNumber target=value decimals=decimals suffix=suffix />
                </div>
                <MetricSparkline values=spark id=spark_id />
            </div>
            <div class="metric-note">{move || note.get()}</div>
        </article>
    }
}

#[component]
fn PanelHeading(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] meta: Signal<String>,
    icon: IconKind,
) -> impl IntoView {
    view! {
        <div class="panel-heading">
            <div>
                <Icon kind=icon size=15 />
                <strong>{move || title.get()}</strong>
            </div>
            <span>{move || meta.get()}</span>
        </div>
    }
}

#[component]
fn SignalBar(
    signal_class: &'static str,
    #[prop(into)] label: Signal<&'static str>,
    #[prop(into)] value: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
) -> impl IntoView {
    view! {
        <div class=format!("signal-row signal-{signal_class}")>
            <div>
                <span class="signal-label"><i />{move || label.get()}</span>
                <b>{move || value.get()}</b>
            </div>
            <div class="bar-track">
                <span style:width=move || {
                    let tot = total.get();
                    let pct = if tot > 0 { (value.get() as f64 / tot as f64) * 100.0 } else { 0.0 };
                    format!("{pct:.2}%")
                } />
            </div>
        </div>
    }
}

#[component]
fn SignalBadge(signal: String, #[prop(default = true)] compact: bool) -> impl IntoView {
    let icon = match signal.as_str() {
        "LOCKED" => IconKind::ShieldCheck,
        "UNKNOWN" => IconKind::ShieldAlert,
        "PORT-DRIFT" => IconKind::AlertTriangle,
        _ => IconKind::Clock3,
    };
    let cls_slug = signal.to_ascii_lowercase().replace('-', "");
    let cls = format!(
        "signal-badge signal-{cls_slug} {}",
        if compact { "compact" } else { "" }
    );
    view! {
        <span class=cls>
            <Icon kind=icon size=if compact { 12 } else { 14 } />
            {signal}
        </span>
    }
}

#[component]
fn DetailRow(label: impl Fn() -> &'static str + Send + Sync + 'static, value: String) -> impl IntoView {
    view! {
        <div class="detail-row">
            <span>{label}</span>
            <b>{value}</b>
        </div>
    }
}

#[component]
fn ConnectionSection(
    rows: Memo<Vec<TableRow>>,
    selected_key: ReadSignal<Option<String>>,
    on_select: Callback<String>,
    filter: ReadSignal<Filter>,
    set_filter: WriteSignal<Filter>,
    on_toggle_trust: Callback<String>,
    #[prop(into)] t: Signal<T>,
    language: ReadSignal<Language>,
    is_macos: Signal<bool>,
) -> impl IntoView {
    let pills_ref = NodeRef::<html::Div>::new();
    let slider_ref = NodeRef::<html::Span>::new();
    let table_scroll_ref = NodeRef::<html::Div>::new();
    let (table_scrolling, set_table_scrolling) = signal(false);
    let (slider_rect, set_slider_rect) = signal((0i32, 0i32, 0i32, 0i32, false));
    let (filter_dragging, set_filter_dragging) = signal(false);
    let (filter_drag_item, set_filter_drag_item) = signal(Option::<Filter>::None);
    // (pointer_down, is_drag_started, rect_left, start_x, last_x, min_x, max_right, buttons)
    let filter_drag_meta = StoredValue::new_local((
        false,
        false,
        0.0f64,
        0.0f64,
        0.0f64,
        0.0f64,
        0.0f64,
        Vec::<(f64, f64, f64, f64, Filter)>::new(),
    ));

    use_smooth_scroll(table_scroll_ref, is_macos, Some(set_table_scrolling));

    let displayed_rows = Memo::new(move |prev: Option<&Vec<TableRow>>| {
        let next = rows.get();
        if table_scrolling.get()
            && let Some(prev_rows) = prev
        {
            return prev_rows.clone();
        }
        next
    });

    let measure_slider = move || {
        let Some(container) = pills_ref.get_untracked() else {
            return;
        };
        if let Ok(Some(el)) = container.query_selector("button.selected")
            && let Ok(btn) = el.dyn_into::<web_sys::HtmlElement>()
        {
            let (lx, ly, lw, lh) = (
                btn.offset_left(),
                btn.offset_top(),
                btn.offset_width(),
                btn.offset_height(),
            );
            set_slider_rect.set((lx, ly, lw, lh, true));
            if !filter_dragging.get_untracked()
                && let Some(slider) = slider_ref.get_untracked()
            {
                let s = web_sys::HtmlElement::style(&slider);
                let _ = s.set_property("width", &format!("{lw}px"));
                let _ = s.set_property("height", &format!("{lh}px"));
                let _ = s.set_property("transform", &format!("translate3d({lx}px, {ly}px, 0)"));
            }
        }
    };

    let slider_raf_cb = StoredValue::new_local(None::<Closure<dyn FnMut()>>);
    let slider_raf_id = StoredValue::new_local(0i32);

    Effect::new(move |_| {
        let _ = filter.get();
        let _ = language.get();
        set_table_scrolling.set(false);
        // Wait one animation frame so DOM classes & text widths have settled (zero leak).
        if let Some(win) = web_sys::window() {
            let prev = slider_raf_id.get_value();
            if prev != 0 {
                let _ = win.cancel_animation_frame(prev);
            }
            let cb = Closure::new(move || {
                slider_raf_id.set_value(0);
                measure_slider();
            });
            if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                slider_raf_id.set_value(id);
            }
            slider_raf_cb.set_value(Some(cb));
        }
    });

    let resize_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::Event)>>);
    Effect::new(move |_| {
        if let Some(win) = web_sys::window() {
            let cb = Closure::new(move |_: web_sys::Event| {
                measure_slider();
            });
            let _ = win.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            resize_cb.update_value(|slot| *slot = Some(cb));
        }
    });
    on_cleanup(move || {
        let prev = slider_raf_id.get_value();
        if prev != 0
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(prev);
        }
        slider_raf_cb.set_value(None);
        resize_cb.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(win) = web_sys::window()
            {
                let _ = win.remove_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            }
        });
    });

    view! {
        <section class="connections-panel">
            <div class="connection-toolbar">
                <div class="toolbar-title">
                    <Icon kind=IconKind::Layers size=18 />
                    <h2>{move || t.get().table_title}</h2>
                </div>
                <div
                    class=move || if filter_dragging.get() { "filter-pills is-jelly-dragging" } else { "filter-pills" }
                    node_ref=pills_ref
                    on:pointerdown=move |ev: web_sys::PointerEvent| {
                        if ev.button() != 0 {
                            return;
                        }
                        let Some(container) = pills_ref.get_untracked() else {
                            return;
                        };
                        let mut buttons = Vec::new();
                        if let Ok(list) = container.query_selector_all("button") {
                            for (idx, item) in Filter::ALL_ITEMS.iter().copied().enumerate() {
                                if let Some(node) = list.item(idx as u32)
                                    && let Ok(btn) = node.dyn_into::<web_sys::HtmlElement>()
                                {
                                    buttons.push((
                                        btn.offset_left() as f64,
                                        btn.offset_top() as f64,
                                        btn.offset_width() as f64,
                                        btn.offset_height() as f64,
                                        item,
                                    ));
                                }
                            }
                        }
                        if buttons.is_empty() {
                            return;
                        }
                        let rect_left = container.get_bounding_client_rect().left();
                        let cx = ev.client_x() as f64;
                        let min_x = buttons.iter().map(|b| b.0).fold(f64::INFINITY, f64::min);
                        let max_right = buttons.iter().map(|b| b.0 + b.2).fold(f64::NEG_INFINITY, f64::max);
                        // Do NOT jump or disable transition on pointerdown — wait for >= 6px drag
                        filter_drag_meta.set_value((true, false, rect_left, cx, cx, min_x, max_right, buttons));
                    }
                    on:pointermove=move |ev: web_sys::PointerEvent| {
                        let (down, started, rect_left, start_x, last_x, min_x, max_right, buttons) =
                            filter_drag_meta.get_value();
                        if !down || buttons.is_empty() {
                            return;
                        }
                        let cx = ev.client_x() as f64;
                        if !started {
                            if (cx - start_x).abs() < 6.0 {
                                return;
                            }
                            if let Some(container) = pills_ref.get_untracked() {
                                let _ = container.set_pointer_capture(ev.pointer_id());
                            }
                            set_filter_dragging.set(true);
                        }
                        let vx = cx - last_x;
                        let local_x = cx - rect_left;
                        let nearest = buttons
                            .iter()
                            .min_by(|a, b| {
                                let da = ((a.0 + a.2 * 0.5) - local_x).abs();
                                let db = ((b.0 + b.2 * 0.5) - local_x).abs();
                                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .copied()
                            .unwrap_or(buttons[0]);
                        let px = rubber_band(local_x - nearest.2 * 0.5, min_x, (max_right - nearest.2).max(min_x));
                        filter_drag_meta.set_value((true, true, rect_left, start_x, cx, min_x, max_right, buttons));
                        if filter_drag_item.get_untracked() != Some(nearest.4) {
                            set_filter_drag_item.set(Some(nearest.4));
                        }
                        if let Some(slider) = slider_ref.get_untracked() {
                            let sx = 1.07 + (vx.abs() * 0.008).min(0.16);
                            let sy = 0.94 - (vx.abs() * 0.004).min(0.06);
                            let s = web_sys::HtmlElement::style(&slider);
                            let _ = s.set_property("width", &format!("{:.1}px", nearest.2));
                            let _ = s.set_property(
                                "transform",
                                &format!("translate3d({px:.2}px, {:.2}px, 0) scale({sx:.3}, {sy:.3})", nearest.1),
                            );
                        }
                    }
                    on:pointerup=move |ev: web_sys::PointerEvent| {
                        let (down, started, rect_left, _, _, _, _, buttons) = filter_drag_meta.get_value();
                        if !down {
                            return;
                        }
                        filter_drag_meta.set_value((false, false, 0.0, 0.0, 0.0, 0.0, 0.0, Vec::new()));
                        let mut target_btn = None;
                        if !buttons.is_empty() {
                            let local_x = ev.client_x() as f64 - rect_left;
                            if let Some(&nearest) = buttons.iter().min_by(|a, b| {
                                let da = ((a.0 + a.2 * 0.5) - local_x).abs();
                                let db = ((b.0 + b.2 * 0.5) - local_x).abs();
                                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                            }) {
                                target_btn = Some(nearest);
                                set_filter.set(nearest.4);
                            }
                        }
                        if started {
                            if let Some(container) = pills_ref.get_untracked() {
                                let _ = container.release_pointer_capture(ev.pointer_id());
                            }
                            set_filter_drag_item.set(None);
                            set_filter_dragging.set(false);
                            let target = target_btn
                                .map(|b| (b.0 as i32, b.1 as i32, b.2 as i32, b.3 as i32))
                                .unwrap_or_else(|| {
                                    let r = slider_rect.get_untracked();
                                    (r.0, r.1, r.2, r.3)
                                });
                            set_slider_rect.set((target.0, target.1, target.2, target.3, true));
                            spawn_local(async move {
                                TimeoutFuture::new(16).await;
                                if !filter_dragging.get_untracked()
                                    && let Some(slider) = slider_ref.get_untracked()
                                {
                                    let s = web_sys::HtmlElement::style(&slider);
                                    let _ = s.set_property("width", &format!("{}px", target.2));
                                    let _ = s.set_property("height", &format!("{}px", target.3));
                                    let _ = s.set_property(
                                        "transform",
                                        &format!("translate3d({}px, {}px, 0)", target.0, target.1),
                                    );
                                }
                            });
                        }
                    }
                    on:pointercancel=move |ev: web_sys::PointerEvent| {
                        let (_, started, _, _, _, _, _, _) = filter_drag_meta.get_value();
                        if started && let Some(container) = pills_ref.get_untracked() {
                            let _ = container.release_pointer_capture(ev.pointer_id());
                        }
                        filter_drag_meta.set_value((false, false, 0.0, 0.0, 0.0, 0.0, 0.0, Vec::new()));
                        set_filter_drag_item.set(None);
                        set_filter_dragging.set(false);
                        if let Some(slider) = slider_ref.get_untracked() {
                            let r = slider_rect.get_untracked();
                            let s = web_sys::HtmlElement::style(&slider);
                            let _ = s.set_property("width", &format!("{}px", r.2));
                            let _ = s.set_property("transform", &format!("translate3d({}px, {}px, 0)", r.0, r.1));
                        }
                    }
                >
                    <span
                        node_ref=slider_ref
                        class=move || {
                            match (slider_rect.get().4, filter_dragging.get()) {
                                (true, true) => "filter-pill-slider ready is-jelly",
                                (true, false) => "filter-pill-slider ready",
                                (false, true) => "filter-pill-slider is-jelly",
                                (false, false) => "filter-pill-slider",
                            }
                        }
                        aria-hidden="true"
                        style:width=move || format!("{}px", slider_rect.get().2)
                        style:height=move || format!("{}px", slider_rect.get().3)
                        style:transform=move || format!("translate3d({}px, {}px, 0)", slider_rect.get().0, slider_rect.get().1)
                    />
                    {Filter::ALL_ITEMS.into_iter().map(|item| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    let sel = match filter_drag_item.get() {
                                        Some(di) => di == item,
                                        None => filter.get() == item,
                                    };
                                    if sel { "selected" } else { "" }
                                }
                                on:click=move |ev: web_sys::MouseEvent| {
                                    if ev.detail() == 0 {
                                        set_filter.set(item);
                                    }
                                }
                            >
                                {move || t.get().filter_label(item)}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            <div class="table-scroll" node_ref=table_scroll_ref>
                <table class="connection-table">
                    <thead>
                        <tr>
                            <th>{move || t.get().col_process}</th>
                            <th>{move || t.get().col_pid}</th>
                            <th>{move || t.get().col_remote_target}</th>
                            <th>{move || t.get().col_sockets}</th>
                            <th>{move || t.get().col_state}</th>
                            <th>{move || t.get().col_signal}</th>
                            <th>{move || t.get().col_policy}</th>
                        </tr>
                    </thead>
                    <tbody class="table-body-animated">
                        <For
                            each=move || displayed_rows.get()
                            key=|item| {
                                let row = &item.0;
                                format!(
                                    "{}:{}:{}:{}:{}:{}:{}",
                                    row.key(),
                                    row.count,
                                    row.status,
                                    row.signal,
                                    row.trusted,
                                    row.hostname,
                                    row.provider.as_deref().unwrap_or("")
                                )
                            }
                            children=move |TableRow(row)| {
                                let row_key = row.key();
                                let row_key_cls = row_key.clone();
                                let row_key_click = row_key.clone();
                                let proc_trust = row.process.clone();
                                let is_new = row.is_new;
                                let display_host = row.display_host().to_owned();
                                let endpoint_title = if !row.hostname.is_empty() && row.hostname != row.remote_ip {
                                    format!("{} ({}:{})", row.hostname, row.remote_ip, row.remote_port)
                                } else {
                                    format!("{}:{}", row.remote_ip, row.remote_port)
                                };
                                let provider = row.provider.clone();
                                view! {
                                    <tr
                                        class=move || format!(
                                            "{} {}",
                                            if selected_key.get().as_deref() == Some(row_key_cls.as_str()) { "selected-row" } else { "" },
                                            if is_new { "row-new" } else { "" }
                                        )
                                        on:click=move |_| on_select.run(row_key_click.clone())
                                    >
                                        <td>
                                            <div class="process-cell" title=row.process.clone()>
                                                <span class="process-dot" />
                                                <span class="process-name">{row.process.clone()}</span>
                                            </div>
                                        </td>
                                        <td class="mono muted-cell">{row.pid}</td>
                                        <td class="endpoint-cell" title=endpoint_title>
                                            <div class="endpoint-wrap">
                                                <span class="endpoint-host">
                                                    {display_host}
                                                    <span class="endpoint-port">{format!(":{}", row.remote_port)}</span>
                                                </span>
                                                {provider.map(|p| view! { <span class="provider-pill">{p}</span> })}
                                            </div>
                                        </td>
                                        <td class="mono">{format!("×{}", row.count)}</td>
                                        <td><span class="state-label">{row.status.clone()}</span></td>
                                        <td><SignalBadge signal=row.signal.clone() compact=true /></td>
                                        <td>
                                            <button
                                                type="button"
                                                class=if row.trusted { "trust-chip trusted" } else { "trust-chip" }
                                                on:click=move |ev: web_sys::MouseEvent| {
                                                    ev.stop_propagation();
                                                    on_toggle_trust.run(proc_trust.clone());
                                                }
                                            >
                                                {row.policy.clone()}
                                            </button>
                                        </td>
                                    </tr>
                                }
                            }
                        />
                    </tbody>
                </table>

                <Show when=move || rows.get().is_empty()>
                    <div class="table-empty">
                        <div><Icon kind=IconKind::Search size=18 /></div>
                        <span>{move || t.get().no_matches_badge}</span>
                        <strong>{move || t.get().no_matches_title}</strong>
                        <p>{move || t.get().no_matches_body}</p>
                    </div>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn HistoryPage(
    rows: ReadSignal<Vec<HistoryRow>>,
    #[prop(into)] t: Signal<T>,
    is_macos: Signal<bool>,
) -> impl IntoView {
    let table_scroll_ref = NodeRef::<html::Div>::new();
    let (table_scrolling, set_table_scrolling) = signal(false);
    use_smooth_scroll(table_scroll_ref, is_macos, Some(set_table_scrolling));

    let displayed_rows = Memo::new(move |prev: Option<&Vec<HistoryRow>>| {
        let next = rows.get();
        if table_scrolling.get()
            && let Some(prev_rows) = prev
        {
            return prev_rows.clone();
        }
        next
    });

    view! {
        <section class="page-panel">
            <PanelHeading
                title=Signal::derive(move || t.get().history_title.to_owned())
                meta=Signal::derive(move || t.get().records_count(rows.get().len()))
                icon=IconKind::Database
            />
            <div class="table-scroll" node_ref=table_scroll_ref>
                <table class="connection-table">
                    <thead>
                        <tr>
                            <th>{move || t.get().hist_col_process}</th>
                            <th>{move || t.get().hist_col_remote}</th>
                            <th>{move || t.get().hist_col_signal}</th>
                            <th>{move || t.get().hist_col_obs}</th>
                            <th>{move || t.get().hist_col_first}</th>
                            <th>{move || t.get().hist_col_last}</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || displayed_rows.get()
                            key=|r| format!(
                                "{}:{}:{}:{}:{}:{}:{}",
                                r.process,
                                r.remote_ip,
                                r.remote_port,
                                r.hostname,
                                r.signal,
                                r.hits,
                                r.last_seen
                            )
                            children=move |row| {
                                let display_host = row.display_host().to_owned();
                                let endpoint_title = if !row.hostname.is_empty() && row.hostname != row.remote_ip {
                                    format!("{} ({}:{})", row.hostname, row.remote_ip, row.remote_port)
                                } else {
                                    format!("{}:{}", row.remote_ip, row.remote_port)
                                };
                                let provider = row.provider.clone();
                                view! {
                                    <tr>
                                        <td>{row.process}</td>
                                        <td class="endpoint-cell" title=endpoint_title>
                                            <div class="endpoint-wrap">
                                                <span class="endpoint-host">
                                                    {display_host}
                                                    <span class="endpoint-port">{format!(":{}", row.remote_port)}</span>
                                                </span>
                                                {provider.map(|p| view! { <span class="provider-pill">{p}</span> })}
                                            </div>
                                        </td>
                                        <td><SignalBadge signal=row.signal compact=true /></td>
                                        <td class="mono">{row.hits}</td>
                                        <td class="muted-cell">{row.first_seen}</td>
                                        <td class="muted-cell">{row.last_seen}</td>
                                    </tr>
                                }
                            }
                        />
                    </tbody>
                </table>
                <Show when=move || rows.get().is_empty()>
                    <div class="table-empty">
                        <span>{move || t.get().hist_empty_badge}</span>
                        <strong>{move || t.get().hist_empty_title}</strong>
                        <p>{move || t.get().hist_empty_body}</p>
                    </div>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn TrustPage(
    processes: ReadSignal<Vec<String>>,
    on_remove: Callback<String>,
    #[prop(into)] t: Signal<T>,
) -> impl IntoView {
    view! {
        <section class="page-panel">
            <PanelHeading
                title=Signal::derive(move || t.get().trust_title.to_owned())
                meta=Signal::derive(move || t.get().processes_count(processes.get().len()))
                icon=IconKind::ShieldCheck
            />
            <p class="page-description">{move || t.get().trust_desc}</p>
            <Show
                when=move || !processes.get().is_empty()
                fallback=move || view! {
                    <div class="table-empty">
                        <span>{move || t.get().trust_empty_badge}</span>
                        <strong>{move || t.get().trust_empty_title}</strong>
                        <p>{move || t.get().trust_empty_body}</p>
                    </div>
                }
            >
                <div class="ledger-list">
                    <For
                        each=move || processes.get()
                        key=|p| p.clone()
                        children=move |proc_name| {
                            let proc_click = proc_name.clone();
                            view! {
                                <div class="ledger-row">
                                    <Icon kind=IconKind::ShieldCheck size=16 />
                                    <span>{proc_name}</span>
                                    <button
                                        type="button"
                                        class="button-secondary"
                                        on:click=move |_| on_remove.run(proc_click.clone())
                                    >
                                        {move || t.get().trust_remove}
                                    </button>
                                </div>
                            }
                        }
                    />
                </div>
            </Show>
        </section>
    }
}

#[component]
fn SettingsPage(
    language: ReadSignal<Language>,
    set_language: WriteSignal<Language>,
    fullscreen: ReadSignal<bool>,
    fullscreen_shortcut: Signal<&'static str>,
    on_toggle_fullscreen: Callback<()>,
    winter_mode: ReadSignal<bool>,
    on_toggle_winter: Callback<()>,
    update_phase: ReadSignal<UpdatePhase>,
    update_error: ReadSignal<Option<String>>,
    pending_version: ReadSignal<Option<String>>,
    on_check_updates: Callback<()>,
    on_install_update: Callback<()>,
    dev_unlocked: ReadSignal<bool>,
    on_dev_unlocked: Callback<()>,
    on_open_dev: Callback<()>,
    #[prop(into)] t: Signal<T>,
) -> impl IntoView {
    let (lang_open, set_lang_open) = signal(false);
    let (dev_prompt_open, set_dev_prompt_open) = signal(false);
    let (dev_code_input, set_dev_code_input) = signal(String::new());
    let (dev_code_error, set_dev_code_error) = signal(false);
    let picker_ref = NodeRef::<html::Div>::new();
    let dev_input_ref = NodeRef::<html::Input>::new();

    let submit_dev_code = Callback::new(move |_: ()| {
        let code = dev_code_input.get_untracked();
        if code.trim().is_empty() {
            set_dev_code_error.set(true);
            return;
        }
        spawn_local(async move {
            match tauri::verify_dev_code(code).await {
                Ok(true) => {
                    set_dev_code_error.set(false);
                    set_dev_code_input.set(String::new());
                    set_dev_prompt_open.set(false);
                    on_dev_unlocked.run(());
                }
                _ => {
                    set_dev_code_error.set(true);
                }
            }
        });
    });

    // Close language popover on outside click or Escape
    let down_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::MouseEvent)>>);
    let esc_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::KeyboardEvent)>>);

    Effect::new(move |_| {
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document() {
                let cb = Closure::new(move |ev: web_sys::MouseEvent| {
                    if !lang_open.get_untracked() {
                        return;
                    }
                    let inside = picker_ref
                        .get_untracked()
                        .and_then(|el| {
                            ev.target()
                                .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                                .map(|n| el.contains(Some(&n)))
                        })
                        .unwrap_or(false);
                    if !inside {
                        set_lang_open.set(false);
                    }
                });
                let _ = doc.add_event_listener_with_callback("mousedown", cb.as_ref().unchecked_ref());
                down_cb.update_value(|slot| *slot = Some(cb));
            }
            let cb_key = Closure::new(move |ev: web_sys::KeyboardEvent| {
                if lang_open.get_untracked() && ev.key() == "Escape" {
                    ev.stop_propagation();
                    set_lang_open.set(false);
                }
            });
            let _ = win.add_event_listener_with_callback_and_bool(
                "keydown",
                cb_key.as_ref().unchecked_ref(),
                true,
            );
            esc_cb.update_value(|slot| *slot = Some(cb_key));
        }
    });
    on_cleanup(move || {
        if let Some(win) = web_sys::window() {
            down_cb.update_value(|slot| {
                if let Some(cb) = slot.take()
                    && let Some(doc) = win.document()
                {
                    let _ = doc.remove_event_listener_with_callback("mousedown", cb.as_ref().unchecked_ref());
                }
            });
            esc_cb.update_value(|slot| {
                if let Some(cb) = slot.take() {
                    let _ = win.remove_event_listener_with_callback_and_bool(
                        "keydown",
                        cb.as_ref().unchecked_ref(),
                        true,
                    );
                }
            });
        }
    });

    let status_text = move || {
        let tr = t.get();
        match update_phase.get() {
            UpdatePhase::Checking => tr.checking.to_owned(),
            UpdatePhase::UpToDate => tr.up_to_date(),
            UpdatePhase::Available => match pending_version.get() {
                Some(v) => tr.ready_to_install(&v),
                None => tr.current_version(),
            },
            UpdatePhase::Downloading => tr.downloading.to_owned(),
            UpdatePhase::Error => match update_error.get() {
                Some(e) => tr.check_error_with_reason(&e),
                None => tr.check_error_generic.to_owned(),
            },
            UpdatePhase::Idle => tr.current_version(),
        }
    };

    view! {
        <section class="page-panel settings-page">
            <PanelHeading
                title=Signal::derive(move || t.get().settings_title.to_owned())
                meta=Signal::derive(move || t.get().settings_meta.to_owned())
                icon=IconKind::Settings
            />

            <div class="setting-row">
                <div>
                    <strong><Icon kind=IconKind::Languages size=14 class="inline-icon" /> {move || t.get().language_title}</strong>
                    <span>{move || t.get().language_desc}</span>
                </div>
                <div class="language-picker" node_ref=picker_ref>
                    <button
                        type="button"
                        class=move || if lang_open.get() { "language-trigger open" } else { "language-trigger" }
                        aria-haspopup="listbox"
                        aria-expanded=move || if lang_open.get() { "true" } else { "false" }
                        on:click=move |_| set_lang_open.update(|o| *o = !*o)
                    >
                        <span>{move || language.get().label()}</span>
                        <Icon kind=IconKind::ChevronDown size=14 class="language-chevron" />
                    </button>
                    <Show when=move || lang_open.get()>
                        <div class="language-popover" role="listbox" aria-label=move || t.get().language_title>
                            {LANGUAGE_OPTIONS.iter().map(|opt| {
                                let id = opt.id;
                                let label = opt.label;
                                let code = opt.code;
                                view! {
                                    <button
                                        type="button"
                                        role="option"
                                        aria-selected=move || if language.get() == id { "true" } else { "false" }
                                        class=move || if language.get() == id { "language-option selected" } else { "language-option" }
                                        on:click=move |_| {
                                            set_language.set(id);
                                            set_lang_open.set(false);
                                        }
                                    >
                                        <span class="language-option-copy">
                                            <span>{label}</span>
                                            <small>{code}</small>
                                        </span>
                                        <Show when=move || language.get() == id>
                                            <Icon kind=IconKind::Check size=14 />
                                        </Show>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </Show>
                </div>
            </div>

            <div class="setting-row">
                <div>
                    <strong><Icon kind=IconKind::Maximize size=14 class="inline-icon" /> {move || t.get().fullscreen_title}</strong>
                    <span>{move || t.get().fullscreen_desc(fullscreen_shortcut.get())}</span>
                </div>
                <SegmentedSwitch
                    checked=fullscreen
                    off_label=Signal::derive(move || t.get().off)
                    on_label=Signal::derive(move || t.get().on)
                    label=Signal::derive(move || t.get().fullscreen_title)
                    on_toggle=on_toggle_fullscreen
                />
            </div>

            <div class="setting-row">
                <div>
                    <strong><Icon kind=IconKind::Download size=14 class="inline-icon" /> {move || t.get().updates_title}</strong>
                    <span>{status_text}</span>
                </div>
                {move || if pending_version.get().is_some() {
                    view! {
                        <button
                            type="button"
                            class="button-primary"
                            disabled=move || update_phase.get() == UpdatePhase::Downloading
                            on:click=move |_| on_install_update.run(())
                        >
                            {move || t.get().update_and_restart}
                        </button>
                    }.into_any()
                } else {
                    view! {
                        <button
                            type="button"
                            class="button-secondary"
                            disabled=move || update_phase.get() == UpdatePhase::Checking
                            on:click=move |_| on_check_updates.run(())
                        >
                            {move || if update_phase.get() == UpdatePhase::Checking {
                                view! { <Icon kind=IconKind::RefreshCw size=13 class="spin" /> }
                            } else {
                                view! { <Icon kind=IconKind::RefreshCw size=13 /> }
                            }}
                            {move || if update_phase.get() == UpdatePhase::Checking { t.get().checking_btn } else { t.get().check_now }}
                        </button>
                    }.into_any()
                }}
            </div>

            <div class="setting-row">
                <div>
                    <strong><Icon kind=IconKind::Snowflake size=14 class="inline-icon" /> {move || t.get().winter_title}</strong>
                    <span>{move || t.get().winter_desc}</span>
                </div>
                <SegmentedSwitch
                    checked=winter_mode
                    off_label=Signal::derive(move || t.get().off)
                    on_label=Signal::derive(move || t.get().on)
                    label=Signal::derive(move || t.get().winter_title)
                    on_toggle=on_toggle_winter
                />
            </div>

            <div class="setting-row">
                <div>
                    <strong>{move || t.get().scanner_engine_title}</strong>
                    <span>{move || t.get().scanner_engine_desc}</span>
                </div>
                <b>"RUST"</b>
            </div>
            <div class="setting-row">
                <div>
                    <strong>{move || t.get().history_storage_title}</strong>
                    <span>{move || t.get().history_storage_desc}</span>
                </div>
                <b>"SQLITE"</b>
            </div>
            <div class="setting-row">
                <div>
                    <strong>{move || t.get().network_privacy_title}</strong>
                    <span>{move || t.get().network_privacy_desc}</span>
                </div>
                <b>{move || t.get().local_only_badge}</b>
            </div>

            <div class="setting-row">
                <div>
                    <strong><Icon kind=IconKind::Cpu size=14 class="inline-icon" /> {move || t.get().dev_console_title()}</strong>
                    <span>{move || t.get().dev_console_desc()}</span>
                </div>
                {move || if dev_unlocked.get() {
                    view! {
                        <button
                            type="button"
                            class="button-secondary"
                            on:click=move |_| on_open_dev.run(())
                        >
                            {move || t.get().dev_open_btn()}
                        </button>
                    }.into_any()
                } else if dev_prompt_open.get() {
                    view! {
                        <div class="dev-unlock-box">
                            <Show when=move || dev_code_error.get()>
                                <span class="dev-code-error">{move || t.get().dev_code_invalid()}</span>
                            </Show>
                            <input
                                type="password"
                                node_ref=dev_input_ref
                                class=move || if dev_code_error.get() { "dev-code-input is-error" } else { "dev-code-input" }
                                prop:value=move || dev_code_input.get()
                                placeholder=move || t.get().dev_code_placeholder()
                                on:input=move |ev| {
                                    set_dev_code_input.set(event_target_value(&ev));
                                    set_dev_code_error.set(false);
                                }
                                on:keydown=move |ev: web_sys::KeyboardEvent| {
                                    if ev.key() == "Enter" {
                                        ev.prevent_default();
                                        submit_dev_code.run(());
                                    } else if ev.key() == "Escape" {
                                        ev.stop_propagation();
                                        set_dev_prompt_open.set(false);
                                        set_dev_code_error.set(false);
                                    }
                                }
                            />
                            <button
                                type="button"
                                class="button-primary"
                                on:click=move |_| submit_dev_code.run(())
                            >
                                {move || t.get().dev_unlock_btn()}
                            </button>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <button
                            type="button"
                            class="button-secondary"
                            on:click=move |_| {
                                set_dev_code_error.set(false);
                                set_dev_prompt_open.set(true);
                                spawn_local(async move {
                                    TimeoutFuture::new(30).await;
                                    if let Some(el) = dev_input_ref.get_untracked() {
                                        let _ = el.focus();
                                    }
                                });
                            }
                        >
                            <Icon kind=IconKind::LockKeyhole size=13 />
                            {move || t.get().dev_unlock_btn()}
                        </button>
                    }.into_any()
                }}
            </div>
        </section>
    }
}

#[component]
fn SegmentedSwitch(
    checked: ReadSignal<bool>,
    #[prop(into)] off_label: Signal<&'static str>,
    #[prop(into)] on_label: Signal<&'static str>,
    #[prop(into)] label: Signal<&'static str>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let track_ref = NodeRef::<html::Div>::new();
    let thumb_ref = NodeRef::<html::Span>::new();
    let (dragging, set_dragging) = signal(false);
    // (pointer_down, is_drag_started, rect_left, rect_width, half, start_x, last_x, rtl)
    let drag_meta = StoredValue::new_local((false, false, 0.0f64, 0.0f64, 60.0f64, 0.0f64, 0.0f64, false));

    let is_rtl = || {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .and_then(|el| el.get_attribute("dir"))
            .as_deref()
            == Some("rtl")
    };

    view! {
        <div
            node_ref=track_ref
            class=move || {
                match (checked.get(), dragging.get()) {
                    (true, true) => "segmented-control is-on is-jelly-dragging",
                    (true, false) => "segmented-control is-on",
                    (false, true) => "segmented-control is-jelly-dragging",
                    (false, false) => "segmented-control",
                }
            }
            role="switch"
            aria-checked=move || if checked.get() { "true" } else { "false" }
            aria-label=move || label.get()
            tabindex="0"
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                if ev.key() == " " || ev.key() == "Enter" {
                    ev.prevent_default();
                    on_toggle.run(());
                }
            }
            on:pointerdown=move |ev: web_sys::PointerEvent| {
                if ev.button() != 0 {
                    return;
                }
                let Some(el) = track_ref.get_untracked() else {
                    return;
                };
                let rect = el.get_bounding_client_rect();
                let rect_left = rect.left();
                let rect_w = rect.width().max(1.0);
                let half = (rect_w - 6.0).max(1.0) * 0.5;
                let rtl = is_rtl();
                let cx = ev.client_x() as f64;
                // Wait for >= 6px drag movement before entering jelly drag mode so clicks glide smoothly!
                drag_meta.set_value((true, false, rect_left, rect_w, half, cx, cx, rtl));
            }
            on:pointermove=move |ev: web_sys::PointerEvent| {
                let (down, started, rect_left, rect_w, half, start_x, last_x, rtl) =
                    drag_meta.get_value();
                if !down {
                    return;
                }
                let cx = ev.client_x() as f64;
                if !started {
                    if (cx - start_x).abs() < 6.0 {
                        return;
                    }
                    if let Some(el) = track_ref.get_untracked() {
                        let _ = el.set_pointer_capture(ev.pointer_id());
                    }
                    set_dragging.set(true);
                }
                let vx = cx - last_x;
                let local_x = cx - rect_left;
                let pos = if rtl {
                    rubber_band(local_x - rect_w + half * 0.5, -half, 0.0)
                } else {
                    rubber_band(local_x - 3.0 - half * 0.5, 0.0, half)
                };
                drag_meta.set_value((true, true, rect_left, rect_w, half, start_x, cx, rtl));
                if let Some(thumb) = thumb_ref.get_untracked() {
                    let sx = 1.09 + (vx.abs() * 0.009).min(0.18);
                    let sy = 0.92 - (vx.abs() * 0.004).min(0.06);
                    let _ = web_sys::HtmlElement::style(&thumb).set_property(
                        "transform",
                        &format!("translate3d({pos:.2}px, 0, 0) scale({sx:.3}, {sy:.3})"),
                    );
                }
            }
            on:pointerup=move |ev: web_sys::PointerEvent| {
                let (down, started, rect_left, rect_w, half, _, _, rtl) =
                    drag_meta.get_value();
                if !down {
                    return;
                }
                drag_meta.set_value((false, false, 0.0, 0.0, half, 0.0, 0.0, rtl));

                let rel = ev.client_x() as f64 - rect_left;
                let want_on = if rtl {
                    rel < rect_w * 0.5
                } else {
                    rel >= rect_w * 0.5
                };

                if started {
                    if let Some(el) = track_ref.get_untracked() {
                        let _ = el.release_pointer_capture(ev.pointer_id());
                    }
                    set_dragging.set(false);
                    spawn_local(async move {
                        TimeoutFuture::new(16).await;
                        if !dragging.get_untracked()
                            && let Some(thumb) = thumb_ref.get_untracked()
                        {
                            let _ = web_sys::HtmlElement::style(&thumb).remove_property("transform");
                        }
                    });
                }

                if want_on != checked.get_untracked() {
                    on_toggle.run(());
                }
            }
            on:pointercancel=move |ev: web_sys::PointerEvent| {
                let (_, started, _, _, _, _, _, _) = drag_meta.get_value();
                if started && let Some(el) = track_ref.get_untracked() {
                    let _ = el.release_pointer_capture(ev.pointer_id());
                }
                if let Some(thumb) = thumb_ref.get_untracked() {
                    let _ = web_sys::HtmlElement::style(&thumb).remove_property("transform");
                }
                drag_meta.set_value((false, false, 0.0, 0.0, 60.0, 0.0, 0.0, false));
                set_dragging.set(false);
            }
        >
            <span
                node_ref=thumb_ref
                class=move || if dragging.get() { "segmented-thumb is-jelly" } else { "segmented-thumb" }
                aria-hidden="true"
            />
            <button
                type="button"
                tabindex="-1"
                class=move || if !checked.get() { "active" } else { "" }
            >
                {move || off_label.get()}
            </button>
            <button
                type="button"
                tabindex="-1"
                class=move || if checked.get() { "active" } else { "" }
            >
                {move || on_label.get()}
            </button>
        </div>
    }
}
