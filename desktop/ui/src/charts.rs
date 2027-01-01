use crate::i18n::T;
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use wasm_bindgen::{JsCast, closure::Closure};

fn smooth_values(vals: &[f64]) -> Vec<f64> {
    if vals.len() < 3 {
        return vals.to_vec();
    }
    vals.iter()
        .enumerate()
        .map(|(i, &v)| {
            let prev = vals[i.saturating_sub(1)];
            let next = vals[(i + 1).min(vals.len() - 1)];
            prev * 0.25 + v * 0.5 + next * 0.25
        })
        .collect()
}

fn smooth_svg_path(points: &[(f64, f64)]) -> String {
    if points.is_empty() {
        return String::new();
    }
    if points.len() == 1 {
        return format!("M {:.2} {:.2}", points[0].0, points[0].1);
    }
    if points.len() == 2 {
        return format!(
            "M {:.2} {:.2} L {:.2} {:.2}",
            points[0].0, points[0].1, points[1].0, points[1].1
        );
    }

    let mut d = format!("M {:.2} {:.2}", points[0].0, points[0].1);
    for i in 0..points.len() - 1 {
        let p0 = points[i.saturating_sub(1)];
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = points[(i + 2).min(points.len() - 1)];

        let mut dy1 = (p2.1 - p0.1) / 6.0;
        let mut dy2 = (p3.1 - p1.1) / 6.0;
        if (p1.1 - p0.1) * (p2.1 - p1.1) <= 0.0 {
            dy1 = 0.0;
        }
        if (p2.1 - p1.1) * (p3.1 - p2.1) <= 0.0 {
            dy2 = 0.0;
        }

        let cp1x = p1.0 + (p2.0 - p1.0) / 3.0;
        let cp1y = p1.1 + dy1;
        let cp2x = p2.0 - (p2.0 - p1.0) / 3.0;
        let cp2y = p2.1 - dy2;

        d.push_str(&format!(
            " C {cp1x:.2} {cp1y:.2}, {cp2x:.2} {cp2y:.2}, {:.2} {:.2}",
            p2.0, p2.1
        ));
    }
    d
}

#[component]
pub fn MetricSparkline(
    #[prop(into)] values: Signal<Vec<usize>>,
    id: &'static str,
) -> impl IntoView {
    let paths = Memo::new(move |_| {
        let vals = values.get();
        let non_zero: Vec<f64> = vals.iter().copied().filter(|&v| v > 0).map(|v| v as f64).collect();
        let base: Vec<f64> = if non_zero.len() >= 4 {
            non_zero[non_zero.len().saturating_sub(14)..].to_vec()
        } else {
            vec![2.0, 3.0, 2.5, 4.0, 3.5, 5.0, 4.5]
        };
        let min = base.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = base.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let raw_series: Vec<f64> = if max - min < 1.0 {
            base.iter()
                .enumerate()
                .map(|(i, &v)| v + (i as f64 * 0.75).sin() * 0.5 + (i as f64 * 0.35).cos() * 0.3)
                .collect()
        } else {
            base
        };
        let series = smooth_values(&smooth_values(&raw_series));
        let s_min = series.iter().cloned().fold(f64::INFINITY, f64::min) - 0.5;
        let s_max = series.iter().cloned().fold(f64::NEG_INFINITY, f64::max) + 0.5;
        let denom = (series.len().saturating_sub(1)).max(1) as f64;
        let range = (s_max - s_min).max(1.0);
        let coords: Vec<(f64, f64)> = series
            .iter()
            .enumerate()
            .map(|(i, &v)| ((i as f64 / denom) * 64.0, 27.0 - ((v - s_min) / range) * 21.0))
            .collect();
        let line = smooth_svg_path(&coords);
        let area = format!("{line} L 64 30 L 0 30 Z");
        (line, area)
    });

    let grad_id = format!("spark-{id}");
    let fill_url = format!("url(#spark-{id})");

    view! {
        <svg class="metric-spark" viewBox="0 0 64 30" preserveAspectRatio="none" aria-hidden="true">
            <defs>
                <linearGradient id=grad_id x1="0" x2="0" y1="0" y2="1">
                    <stop offset="0%" stop-color="var(--tone)" stop-opacity="0.32" />
                    <stop offset="62%" stop-color="var(--tone)" stop-opacity="0.08" />
                    <stop offset="100%" stop-color="var(--tone)" stop-opacity="0" />
                </linearGradient>
            </defs>
            <path d=move || paths.get().1 fill=fill_url />
            <path
                class="metric-spark-line"
                d=move || paths.get().0
                fill="none"
                stroke="var(--tone)"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </svg>
    }
}

#[component]
pub fn EngineSparkline(#[prop(into)] values: Signal<Vec<usize>>) -> impl IntoView {
    let paths = Memo::new(move |_| {
        let vals = values.get();
        let non_zero: Vec<f64> = vals.iter().copied().filter(|&v| v > 0).map(|v| v as f64).collect();
        let base: Vec<f64> = if non_zero.len() >= 4 {
            non_zero[non_zero.len().saturating_sub(18)..].to_vec()
        } else {
            vec![3.0, 4.5, 4.0, 5.5, 4.2, 6.0, 5.0, 5.6]
        };
        let min = base.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = base.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let raw_series: Vec<f64> = if max - min < 1.0 {
            base.iter()
                .enumerate()
                .map(|(i, &v)| v + (i as f64 * 0.7).sin() * 0.6 + (i as f64 * 0.3).cos() * 0.3)
                .collect()
        } else {
            base
        };
        let series = smooth_values(&smooth_values(&raw_series));
        let s_min = series.iter().cloned().fold(f64::INFINITY, f64::min) - 0.5;
        let s_max = series.iter().cloned().fold(f64::NEG_INFINITY, f64::max) + 0.5;
        let denom = (series.len().saturating_sub(1)).max(1) as f64;
        let range = (s_max - s_min).max(1.0);
        let coords: Vec<(f64, f64)> = series
            .iter()
            .enumerate()
            .map(|(i, &v)| ((i as f64 / denom) * 100.0, 17.0 - ((v - s_min) / range) * 13.0))
            .collect();
        let line = smooth_svg_path(&coords);
        let area = format!("{line} L 100 20 L 0 20 Z");
        (line, area)
    });

    view! {
        <svg class="engine-spark" viewBox="0 0 100 20" preserveAspectRatio="none" aria-hidden="true">
            <defs>
                <linearGradient id="engine-spark-fill" x1="0" x2="0" y1="0" y2="1">
                    <stop offset="0%" stop-color="var(--status-success)" stop-opacity="0.24" />
                    <stop offset="100%" stop-color="var(--status-success)" stop-opacity="0" />
                </linearGradient>
            </defs>
            <path d=move || paths.get().1 fill="url(#engine-spark-fill)" />
            <path d=move || paths.get().0 fill="none" stroke="var(--status-success)" stroke-opacity="0.82" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ActivityChart(
    #[prop(into)] values: Signal<Vec<usize>>,
    #[prop(into)] t: Signal<T>,
) -> impl IntoView {
    let stage_ref = NodeRef::<leptos::html::Div>::new();
    let (hover_idx, set_hover_idx) = signal(Option::<usize>::None);

    let chart_data = Memo::new(move |_| {
        let vals = values.get();
        let max = vals.iter().copied().max().unwrap_or(0).max(1);
        let denom = (vals.len().saturating_sub(1)).max(1) as f64;
        let raw_f64: Vec<f64> = vals.iter().map(|&v| v as f64).collect();
        let smoothed = smooth_values(&raw_f64);
        let coords: Vec<(f64, f64)> = smoothed
            .iter()
            .enumerate()
            .map(|(i, &v)| ((i as f64 / denom) * 100.0, 92.0 - (v / max as f64) * 76.0))
            .collect();
        let line = smooth_svg_path(&coords);
        let area = if coords.len() > 1 {
            format!("{line} L 100 94 L 0 94 Z")
        } else {
            String::new()
        };
        let last_pt = coords.last().copied();
        (max, vals, coords, line, area, last_pt)
    });

    let on_pointer_move = move |ev: web_sys::PointerEvent| {
        let Some(el) = stage_ref.get_untracked() else {
            return;
        };
        let rect = el.get_bounding_client_rect();
        if rect.width() <= 1.0 {
            return;
        }
        let len = chart_data.with_untracked(|d| d.1.len());
        if len < 2 {
            return;
        }
        let ratio = ((ev.client_x() as f64 - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let idx = (ratio * (len - 1) as f64).round() as usize;
        set_hover_idx.set(Some(idx.min(len - 1)));
    };

    view! {
        <div class="chart-wrap">
            <div class="chart-y">
                <span>{move || chart_data.get().0}</span>
                <span>{move || ((chart_data.get().0 as f64) / 2.0).round() as usize}</span>
                <span>"0"</span>
            </div>
            <div
                class="chart-stage"
                node_ref=stage_ref
                on:pointermove=on_pointer_move
                on:pointerleave=move |_| set_hover_idx.set(None)
            >
                <svg class="activity-chart" viewBox="0 0 100 100" preserveAspectRatio="none">
                    <defs>
                        <linearGradient id="activity-fill" x1="0" x2="0" y1="0" y2="1">
                            <stop offset="0%" stop-color="var(--chart-fill, #4B89FF)" stop-opacity="0.34" />
                            <stop offset="55%" stop-color="var(--chart-fill, #4B89FF)" stop-opacity="0.1" />
                            <stop offset="100%" stop-color="var(--chart-fill, #4B89FF)" stop-opacity="0" />
                        </linearGradient>
                        <linearGradient id="activity-stroke" x1="0" x2="1" y1="0" y2="0">
                            <stop offset="0%" stop-color="var(--chart-fill, #4B89FF)" stop-opacity="0.72" />
                            <stop offset="65%" stop-color="var(--radar-accent, #5B9BFF)" stop-opacity="0.96" />
                            <stop offset="100%" stop-color="var(--radar-accent-soft, #93C5FD)" stop-opacity="1" />
                        </linearGradient>
                    </defs>
                    <line x1="0" x2="100" y1="16" y2="16" class="chart-grid" stroke-dasharray="2 3" />
                    <line x1="0" x2="100" y1="54" y2="54" class="chart-grid" stroke-dasharray="2 3" />
                    <line x1="0" x2="100" y1="92" y2="92" class="chart-grid" />
                    {move || {
                        let (_, _, ref coords, ref line, ref area, _) = chart_data.get();
                        (coords.len() > 1).then(|| view! {
                            <path d=area.clone() fill="url(#activity-fill)" />
                            <path d=line.clone() class="chart-line" stroke="url(#activity-stroke)" />
                        })
                    }}
                </svg>

                {move || {
                    let (_, ref vals, ref coords, _, _, last_pt) = chart_data.get();
                    if let Some(idx) = hover_idx.get()
                        && let Some(&(x, y)) = coords.get(idx)
                        && let Some(&raw_val) = vals.get(idx)
                    {
                        let len = vals.len().max(1);
                        let secs_ago = len.saturating_sub(1).saturating_sub(idx);
                        let time_label = if secs_ago == 0 {
                            t.get().chart_now.to_owned()
                        } else {
                            format!("-{secs_ago}s")
                        };
                        let tooltip_x = x.clamp(12.0, 88.0);
                        view! {
                            <div class="chart-crosshair" style:left=format!("{x:.2}%") />
                            <div
                                class="chart-hover-dot"
                                style:left=format!("{x:.2}%")
                                style:top=format!("{y:.2}%")
                            />
                            <div
                                class="chart-tooltip"
                                style:left=format!("{tooltip_x:.2}%")
                            >
                                <b>{raw_val}</b>
                                <span>{time_label}</span>
                            </div>
                        }.into_any()
                    } else if let Some((lx, ly)) = last_pt {
                        view! {
                            <div
                                class="chart-live-dot"
                                style:left=format!("{lx:.2}%")
                                style:top=format!("{ly:.2}%")
                            />
                        }.into_any()
                    } else {
                        view! { <span /> }.into_any()
                    }
                }}
            </div>
            <div class="chart-x">
                <span>{move || t.get().chart_minus_60s}</span>
                <span>{move || t.get().chart_minus_30s}</span>
                <span>{move || t.get().chart_now}</span>
            </div>
        </div>
    }
}

#[component]
pub fn AnimatedNumber(
    #[prop(into)] target: Signal<f64>,
    #[prop(default = 0)] decimals: usize,
    #[prop(into, default = Signal::derive(|| String::new()))] suffix: Signal<String>,
) -> impl IntoView {
    let initial = target.get_untracked();
    let (display, set_display) = signal(initial);
    let current = Rc::new(RefCell::new(initial));
    let active_raf = Arc::new(AtomicI32::new(0));
    let active_cb = StoredValue::new_local(None::<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>);

    let cur_ref = current.clone();
    let raf_ref = active_raf.clone();

    Effect::new(move |_| {
        let end_val = target.get();
        let start_val = *cur_ref.borrow();
        if (end_val - start_val).abs() < 1e-6 {
            set_display.set(end_val);
            return;
        }
        let Some(win) = web_sys::window() else {
            *cur_ref.borrow_mut() = end_val;
            set_display.set(end_val);
            return;
        };
        let prev_id = raf_ref.swap(0, Ordering::Relaxed);
        if prev_id != 0 {
            let _ = win.cancel_animation_frame(prev_id);
        }
        // Break any previous rAF closure Rc cycle before starting a new tween.
        active_cb.update_value(|slot| {
            if let Some(prev_rc) = slot.take() {
                *prev_rc.borrow_mut() = None;
            }
        });

        let began = win.performance().map(|p| p.now()).unwrap_or(0.0);
        let cur_inner = cur_ref.clone();
        let raf_inner = raf_ref.clone();
        let win_clone = win.clone();

        let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let cb_clone = cb.clone();

        *cb.borrow_mut() = Some(Closure::new(move |now: f64| {
            let progress = ((now - began) / 360.0).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - progress).powi(3);
            let val = start_val + (end_val - start_val) * eased;
            set_display.set(val);
            if progress < 1.0 {
                if let Some(ref f) = *cb_clone.borrow() {
                    if let Ok(id) = win_clone.request_animation_frame(f.as_ref().unchecked_ref()) {
                        raf_inner.store(id, Ordering::Relaxed);
                    }
                }
            } else {
                *cur_inner.borrow_mut() = end_val;
                raf_inner.store(0, Ordering::Relaxed);
                *cb_clone.borrow_mut() = None;
            }
        }));

        if let Some(ref f) = *cb.borrow() {
            if let Ok(id) = win.request_animation_frame(f.as_ref().unchecked_ref()) {
                raf_ref.store(id, Ordering::Relaxed);
            }
        }
        active_cb.set_value(Some(cb));
    });

    on_cleanup(move || {
        let id = active_raf.swap(0, Ordering::Relaxed);
        if id != 0
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
        active_cb.update_value(|slot| {
            if let Some(rc) = slot.take() {
                *rc.borrow_mut() = None;
            }
        });
    });

    view! {
        {move || {
            let val = display.get();
            let suf = suffix.get();
            format!("{val:.prec$}{suf}", prec = decimals)
        }}
    }
}
