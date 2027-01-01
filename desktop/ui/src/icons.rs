use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct WinterModeCtx(pub ReadSignal<bool>);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Activity,
    AlertTriangle,
    ArrowDownRight,
    Check,
    ChevronDown,
    CircleHelp,
    Clock3,
    Copy,
    Cpu,
    Database,
    Download,
    Gauge,
    History,
    Languages,
    Layers,
    Link2,
    LockKeyhole,
    Maximize,
    Maximize2,
    Minimize,
    Minimize2,
    Minus,
    PanelLeftClose,
    PanelLeftOpen,
    PanelRightClose,
    PanelRightOpen,
    Pause,
    Radio,
    RefreshCw,
    Search,
    Settings,
    ShieldAlert,
    ShieldCheck,
    Snowflake,
    X,
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[prop(default = 16)] size: u32,
    #[prop(default = "1.8")] stroke_width: &'static str,
    #[prop(default = "")] class: &'static str,
) -> impl IntoView {
    let winter_ctx = use_context::<WinterModeCtx>();
    let is_winter = move || winter_ctx.map(|w| w.0.get()).unwrap_or(false);

    let svg_class = move || {
        if is_winter() {
            if class.is_empty() {
                "winter-icon".to_owned()
            } else {
                format!("{class} winter-icon")
            }
        } else {
            class.to_owned()
        }
    };

    view! {
        <svg
            class=svg_class
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width=stroke_width
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {move || {
                let winter = is_winter();
                match kind {
                    IconKind::Activity => view! {
                        <path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2" />
                        {winter.then(|| view! {
                            <g stroke="#E0F7FF" stroke-width="1.4" opacity="0.92">
                                <path d="M18.5 3.2v3.6M16.7 5h3.6M17.3 3.8l2.4 2.4M19.7 3.8l-2.4 2.4" />
                            </g>
                        })}
                    }.into_any(),
                    IconKind::AlertTriangle => view! {
                        <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" />
                        <path d="M12 9v4" />
                        <path d="M12 17h.01" />
                        {winter.then(|| view! {
                            <path d="M8.4 10.6Q12 8.8 15.6 10.6" stroke="#E0F7FF" stroke-width="1.3" opacity="0.85" />
                        })}
                    }.into_any(),
                    IconKind::ArrowDownRight => view! {
                        <path d="m7 7 10 10" />
                        <path d="M17 7v10H7" />
                        {winter.then(|| view! {
                            <path d="M5.5 16.5v3M4 18h3" stroke="#E0F7FF" stroke-width="1.4" opacity="0.85" />
                        })}
                    }.into_any(),
                    IconKind::Check => view! {
                        <path d="M20 6 9 17l-5-5" />
                    }.into_any(),
                    IconKind::ChevronDown => view! {
                        <path d="m6 9 6 6 6-6" />
                    }.into_any(),
                    IconKind::CircleHelp => view! {
                        <circle cx="12" cy="12" r="10" />
                        <path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3" />
                        <path d="M12 17h.01" />
                    }.into_any(),
                    IconKind::Clock3 => view! {
                        <circle cx="12" cy="12" r="10" />
                        <polyline points="12 6 12 12 16.5 12" />
                    }.into_any(),
                    IconKind::Copy => view! {
                        <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
                        <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
                    }.into_any(),
                    IconKind::Cpu => view! {
                        <rect width="16" height="16" x="4" y="4" rx="2" />
                        {if winter {
                            view! {
                                <path d="M12 8.5v7M8.5 12h7M9.6 9.6l4.8 4.8M14.4 9.6l-4.8 4.8" stroke="#E0F7FF" stroke-width="1.4" />
                            }.into_any()
                        } else {
                            view! { <rect width="6" height="6" x="9" y="9" rx="1" /> }.into_any()
                        }}
                        <path d="M15 2v2" /><path d="M15 20v2" /><path d="M2 15h2" /><path d="M2 9h2" />
                        <path d="M20 15h2" /><path d="M20 9h2" /><path d="M9 2v2" /><path d="M9 20v2" />
                    }.into_any(),
                    IconKind::Database => view! {
                        <ellipse cx="12" cy="5" rx="9" ry="3" />
                        <path d="M3 5V19A9 3 0 0 0 21 19V5" />
                        <path d="M3 12A9 3 0 0 0 21 12" />
                        {winter.then(|| view! {
                            <path d="M6.5 4.5Q12 2.4 17.5 4.5" stroke="#FFFFFF" stroke-width="1.4" opacity="0.9" />
                        })}
                    }.into_any(),
                    IconKind::Download => view! {
                        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                        <polyline points="7 10 12 15 17 10" />
                        <line x1="12" x2="12" y1="15" y2="3" />
                        {winter.then(|| view! {
                            <path d="M18 4.5v3M16.5 6h3" stroke="#E0F7FF" stroke-width="1.4" opacity="0.88" />
                        })}
                    }.into_any(),
                    IconKind::Gauge => view! {
                        <path d="m12 14 4-4" />
                        <path d="M3.34 19a10 10 0 1 1 17.32 0" />
                        {winter.then(|| view! {
                            <path d="M12 4.5v2.2M11 5.6h2" stroke="#E0F7FF" stroke-width="1.4" opacity="0.9" />
                        })}
                    }.into_any(),
                    IconKind::History => view! {
                        <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
                        <path d="M3 3v5h5" />
                        <path d="M12 7v5l4 2" />
                        {winter.then(|| view! {
                            <path d="M19.5 3.5v3M18 5h3" stroke="#E0F7FF" stroke-width="1.4" opacity="0.9" />
                        })}
                    }.into_any(),
                    IconKind::Languages => view! {
                        <path d="m5 8 6 6" />
                        <path d="m4 14 6-6 2-3" />
                        <path d="M2 5h12" />
                        <path d="M7 2h1" />
                        <path d="m22 22-5-10-5 10" />
                        <path d="M14 18h6" />
                        {winter.then(|| view! {
                            <path d="M19 3.5v3M17.5 5h3" stroke="#E0F7FF" stroke-width="1.4" opacity="0.88" />
                        })}
                    }.into_any(),
                    IconKind::Layers => view! {
                        <path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z" />
                        <path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65" />
                        <path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65" />
                        {winter.then(|| view! {
                            <path d="M12 5.3v3M10.5 6.8h3" stroke="#E0F7FF" stroke-width="1.35" opacity="0.9" />
                        })}
                    }.into_any(),
                    IconKind::Link2 => view! {
                        <path d="M9 17H7A5 5 0 0 1 7 7h2" />
                        <path d="M15 7h2a5 5 0 1 1 0 10h-2" />
                        <line x1="8" x2="16" y1="12" y2="12" />
                        {winter.then(|| view! {
                            <path d="M12 4.5v3M10.5 6h3M12 16.5v3M10.5 18h3" stroke="#E0F7FF" stroke-width="1.35" opacity="0.88" />
                        })}
                    }.into_any(),
                    IconKind::LockKeyhole => view! {
                        <circle cx="12" cy="16" r="1" />
                        <rect x="3" y="10" width="18" height="12" rx="2" />
                        <path d="M7 10V7a5 5 0 0 1 10 0v3" />
                        {winter.then(|| view! {
                            <path d="M6 10.2Q12 8.2 18 10.2" stroke="#E0F7FF" stroke-width="1.35" opacity="0.9" />
                        })}
                    }.into_any(),
                    IconKind::Maximize => view! {
                        <path d="M8 3H5a2 2 0 0 0-2 2v3" />
                        <path d="M21 8V5a2 2 0 0 0-2-2h-3" />
                        <path d="M3 16v3a2 2 0 0 0 2 2h3" />
                        <path d="M16 21h3a2 2 0 0 0 2-2v-3" />
                        {winter.then(|| view! {
                            <path d="M12 9.5v5M9.5 12h5" stroke="#E0F7FF" stroke-width="1.35" opacity="0.82" />
                        })}
                    }.into_any(),
                    IconKind::Maximize2 => view! {
                        <polyline points="15 3 21 3 21 9" />
                        <polyline points="9 21 3 21 3 15" />
                        <line x1="21" x2="14" y1="3" y2="10" />
                        <line x1="3" x2="10" y1="21" y2="14" />
                    }.into_any(),
                    IconKind::Minimize => view! {
                        <path d="M8 3v3a2 2 0 0 1-2 2H3" />
                        <path d="M21 8h-3a2 2 0 0 1-2-2V3" />
                        <path d="M3 16h3a2 2 0 0 1 2 2v3" />
                        <path d="M16 21v-3a2 2 0 0 1 2-2h3" />
                    }.into_any(),
                    IconKind::Minimize2 => view! {
                        <polyline points="4 14 10 14 10 20" />
                        <polyline points="20 10 14 10 14 4" />
                        <line x1="14" x2="21" y1="10" y2="3" />
                        <line x1="3" x2="10" y1="21" y2="14" />
                    }.into_any(),
                    IconKind::Minus => view! {
                        <path d="M5 12h14" />
                    }.into_any(),
                    IconKind::PanelLeftClose => view! {
                        <rect width="18" height="18" x="3" y="3" rx="2" />
                        <path d="M9 3v18" />
                        <path d="m16 15-3-3 3-3" />
                    }.into_any(),
                    IconKind::PanelLeftOpen => view! {
                        <rect width="18" height="18" x="3" y="3" rx="2" />
                        <path d="M9 3v18" />
                        <path d="m14 9 3 3-3 3" />
                    }.into_any(),
                    IconKind::PanelRightClose => view! {
                        <rect width="18" height="18" x="3" y="3" rx="2" />
                        <path d="M15 3v18" />
                        <path d="m8 9 3 3-3 3" />
                    }.into_any(),
                    IconKind::PanelRightOpen => view! {
                        <rect width="18" height="18" x="3" y="3" rx="2" />
                        <path d="M15 3v18" />
                        <path d="m10 15-3-3 3-3" />
                    }.into_any(),
                    IconKind::Pause => view! {
                        <rect x="14" y="4" width="4" height="16" rx="1" />
                        <rect x="6" y="4" width="4" height="16" rx="1" />
                    }.into_any(),
                    IconKind::Radio => view! {
                        <path d="M4.9 19.1C1 15.2 1 8.8 4.9 4.9" />
                        <path d="M7.8 16.2c-2.3-2.3-2.3-6.1 0-8.5" />
                        <circle cx="12" cy="12" r="2" />
                        <path d="M16.2 7.8c2.3 2.3 2.3 6.1 0 8.5" />
                        <path d="M19.1 4.9C23 8.8 23 15.1 19.1 19" />
                    }.into_any(),
                    IconKind::RefreshCw => view! {
                        <path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" />
                        <path d="M21 3v5h-5" />
                        <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
                        <path d="M8 16H3v5" />
                    }.into_any(),
                    IconKind::Search => view! {
                        <circle cx="11" cy="11" r="8" />
                        <path d="m21 21-4.3-4.3" />
                        {winter.then(|| view! {
                            <path d="M11 8.2v5.6M8.2 11h5.6M9.2 9.2l3.6 3.6M12.8 9.2l-3.6 3.6" stroke="#E0F7FF" stroke-width="1.25" opacity="0.88" />
                        })}
                    }.into_any(),
                    IconKind::Settings => {
                        if winter {
                            // Crystalline snowflake-gear in Winter Mode
                            view! {
                                <line x1="12" y1="2.5" x2="12" y2="21.5" />
                                <line x1="3.8" y1="7.2" x2="20.2" y2="16.8" />
                                <line x1="20.2" y1="7.2" x2="3.8" y2="16.8" />
                                <path d="m9.5 4.8 2.5 2.4 2.5-2.4M9.5 19.2 12 16.8l2.5 2.4" />
                                <path d="m4.8 10.6 3.2-.9-.9-3.2M19.2 13.4l-3.2.9.9 3.2" />
                                <path d="m19.2 10.6-3.2-.9.9-3.2M4.8 13.4l3.2.9-.9 3.2" />
                                <circle cx="12" cy="12" r="2.8" fill="var(--bg-sidebar, #0A1B2E)" />
                            }.into_any()
                        } else {
                            view! {
                                <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
                                <circle cx="12" cy="12" r="3" />
                            }.into_any()
                        }
                    }
                    IconKind::ShieldAlert => view! {
                        <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
                        <path d="M12 8v4" />
                        <path d="M12 16h.01" />
                        {winter.then(|| view! {
                            <path d="M6.5 6.8Q12 4.4 17.5 6.8" stroke="#E0F7FF" stroke-width="1.3" opacity="0.88" />
                        })}
                    }.into_any(),
                    IconKind::ShieldCheck => view! {
                        <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
                        <path d="m9 12 2 2 4-4" />
                        {winter.then(|| view! {
                            <path d="M6.5 6.8Q12 4.4 17.5 6.8" stroke="#E0F7FF" stroke-width="1.35" opacity="0.9" />
                        })}
                    }.into_any(),
                    IconKind::Snowflake => view! {
                        <line x1="2" x2="22" y1="12" y2="12" />
                        <line x1="12" x2="12" y1="2" y2="22" />
                        <path d="m20 16-4-4 4-4" />
                        <path d="m4 8 4 4-4 4" />
                        <path d="m16 4-4 4-4-4" />
                        <path d="m8 20 4-4 4 4" />
                    }.into_any(),
                    IconKind::X => view! {
                        <path d="M18 6 6 18" />
                        <path d="m6 6 12 12" />
                    }.into_any(),
                }
            }}
        </svg>
    }
}

#[component]
pub fn BeaconMascot(
    #[prop(default = "")] class: &'static str,
    #[prop(into)] live: Signal<bool>,
) -> impl IntoView {
    let winter_ctx = use_context::<WinterModeCtx>();
    let is_winter = move || winter_ctx.map(|w| w.0.get()).unwrap_or(false);

    view! {
        <svg
            class=move || format!("beacon-mascot {} {}", if live.get() { "is-live" } else { "is-paused" }, class)
            viewBox="0 0 40 40"
            fill="none"
            aria-hidden="true"
        >
            <path
                d="M7 29 C7 15.5 28 15.5 28 29 L29 35.5 C29 37 27.6 38 26 38 L9 38 C7.4 38 6 37 6 35.5 Z"
                fill="var(--logo-color, #F5F6F8)"
            />
            <rect x="11.5" y="23.5" width="3.8" height="7" rx="1.9" fill="var(--bg-sidebar, #0E0F12)" />
            <rect x="19" y="23.5" width="3.8" height="7" rx="1.9" fill="var(--bg-sidebar, #0E0F12)" />
            <path
                d="M21 16.5 L24 12.5"
                stroke="var(--logo-color, #F5F6F8)"
                stroke-width="2.5"
                stroke-linecap="round"
            />
            {move || if is_winter() {
                view! {
                    // Full, cozy upright-tilted Arctic knit beanie with crisp clearance from the antenna
                    <g class="mascot-winter-hat">
                        <path
                            d="M6.4 20.6 C6.2 12.2 12.0 8.2 18.8 12.6 C19.8 13.4 20.2 14.8 19.6 16.0 C15.8 18.4 11.4 20.0 6.4 20.6 Z"
                            fill="#38BDF8"
                        />
                        <path
                            d="M8.8 15.6 C11.2 13.0 14.6 12.4 17.6 14.0"
                            stroke="#BAE6FD"
                            stroke-width="1.35"
                            stroke-linecap="round"
                        />
                        <path
                            d="M5.8 21.0 C10.4 20.0 15.4 18.4 20.2 15.6"
                            stroke="#F5FBFF"
                            stroke-width="3.4"
                            stroke-linecap="round"
                        />
                        <circle cx="10.4" cy="9.4" r="2.7" fill="#FFFFFF" />
                    </g>
                    <g class="mascot-orb">
                        <circle cx="25.4" cy="11.0" r="2.4" fill="#E0F7FF" />
                        <path d="M25.4 7.8v6.4M22.2 11.0h6.4M23.2 8.8l4.4 4.4M27.6 8.8l-4.4 4.4" stroke="#7DD3FC" stroke-width="1.15" stroke-linecap="round" />
                    </g>
                }.into_any()
            } else {
                view! {
                    <circle class="mascot-orb" cx="25" cy="11.2" r="2.8" fill="var(--radar-accent, #5B9BFF)" />
                }.into_any()
            }}
            <path
                class="mascot-arc arc-inner"
                d="M24 6.5 C27.8 5.4 31.4 7.5 32.8 11.4"
                stroke="var(--radar-accent, #5B9BFF)"
                stroke-width="2.4"
                stroke-linecap="round"
            />
            <path
                class="mascot-arc arc-outer"
                d="M23.2 2.8 C29.4 1.2 35.2 4.6 37 10.6"
                stroke="var(--radar-accent-soft, #93C5FD)"
                stroke-width="2.4"
                stroke-linecap="round"
            />
        </svg>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LinuxBtnKind {
    Minimize,
    Maximize,
    Restore,
    Close,
}

#[component]
pub fn LinuxWindowIcon(kind: LinuxBtnKind) -> impl IntoView {
    let body = match kind {
        LinuxBtnKind::Minimize => view! {
            <path d="M4 10.25h8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        }.into_any(),
        LinuxBtnKind::Maximize => view! {
            <rect x="4" y="4" width="8" height="8" rx="1.2" stroke="currentColor" stroke-width="1.45" />
        }.into_any(),
        LinuxBtnKind::Restore => view! {
            <path
                d="M6 5.25V4.5c0-.69.56-1.25 1.25-1.25h4.25c.69 0 1.25.56 1.25 1.25v4.25c0 .69-.56 1.25-1.25 1.25h-.75"
                stroke="currentColor"
                stroke-width="1.35"
                stroke-linecap="round"
            />
            <rect x="3.5" y="5.75" width="6.75" height="6.75" rx="1.1" stroke="currentColor" stroke-width="1.35" />
        }.into_any(),
        LinuxBtnKind::Close => view! {
            <path d="M4.75 4.75 11.25 11.25M11.25 4.75 4.75 11.25" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        }.into_any(),
    };

    view! {
        <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            {body}
        </svg>
    }
}
