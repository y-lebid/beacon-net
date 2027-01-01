use leptos::{html, prelude::*};
use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_3, TAU};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement};

#[derive(Clone, Copy, PartialEq, Eq)]
enum FlakeKind {
    Far,
    Mid,
    Bokeh,
    Crystal,
}

struct Flake {
    x: f64,
    y: f64,
    z: f64, // depth 0.15 (far) .. 1.0 (near)
    size: f64,
    base_vy: f64,
    base_vx: f64,
    wake_vx: f64,
    wake_vy: f64,
    phase: f64,
    flutter_freq: f64,
    flutter_amp: f64,
    alpha: f64,
    shimmer_phase: f64,
    rotation: f64,
    spin: f64,
    kind: FlakeKind,
}

struct MouseState {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    active: bool,
}

fn rand() -> f64 {
    js_sys::Math::random()
}

fn rand_range(min: f64, max: f64) -> f64 {
    min + rand() * (max - min)
}

fn make_offscreen_canvas(doc: &Document, size: u32) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let el = doc.create_element("canvas").ok()?;
    let canvas: HtmlCanvasElement = el.dyn_into().ok()?;
    canvas.set_width(size);
    canvas.set_height(size);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    Some((canvas, ctx))
}

fn build_radial_sprite(
    doc: &Document,
    size: u32,
    stops: &[(f64, &str)],
) -> Option<HtmlCanvasElement> {
    let (canvas, ctx) = make_offscreen_canvas(doc, size)?;
    let half = (size as f64) * 0.5;
    let grad = ctx.create_radial_gradient(half, half, 0.0, half, half, half).ok()?;
    for &(offset, color) in stops {
        let _ = grad.add_color_stop(offset as f32, color);
    }
    ctx.set_fill_style_canvas_gradient(&grad);
    ctx.fill_rect(0.0, 0.0, size as f64, size as f64);
    Some(canvas)
}

fn build_crystal_sprite(doc: &Document, size: u32) -> Option<HtmlCanvasElement> {
    let (canvas, ctx) = make_offscreen_canvas(doc, size)?;
    let half = (size as f64) * 0.5;
    let arm = half * 0.80;

    // Soft icy halo behind the crystal
    if let Ok(grad) = ctx.create_radial_gradient(half, half, 0.0, half, half, half) {
        let _ = grad.add_color_stop(0.0, "rgba(235, 248, 255, 0.55)");
        let _ = grad.add_color_stop(0.45, "rgba(186, 230, 255, 0.16)");
        let _ = grad.add_color_stop(1.0, "rgba(186, 230, 255, 0.0)");
        ctx.set_fill_style_canvas_gradient(&grad);
        ctx.fill_rect(0.0, 0.0, size as f64, size as f64);
    }

    ctx.save();
    let _ = ctx.translate(half, half);
    ctx.set_stroke_style_str("rgba(242, 250, 255, 0.92)");
    ctx.set_line_cap("round");
    ctx.set_line_width(1.25);

    for i in 0..6 {
        ctx.save();
        let _ = ctx.rotate((i as f64) * FRAC_PI_3);
        ctx.begin_path();
        // Main spine
        ctx.move_to(0.0, 0.0);
        ctx.line_to(0.0, -arm);
        // Upper branches
        let b1 = arm * 0.64;
        let bl1 = arm * 0.28;
        ctx.move_to(0.0, -b1);
        ctx.line_to(-bl1 * 0.72, -(b1 + bl1 * 0.72));
        ctx.move_to(0.0, -b1);
        ctx.line_to(bl1 * 0.72, -(b1 + bl1 * 0.72));
        // Lower branches
        let b2 = arm * 0.38;
        let bl2 = arm * 0.22;
        ctx.move_to(0.0, -b2);
        ctx.line_to(-bl2 * 0.76, -(b2 + bl2 * 0.65));
        ctx.move_to(0.0, -b2);
        ctx.line_to(bl2 * 0.76, -(b2 + bl2 * 0.65));
        ctx.stroke();
        ctx.restore();
    }

    // Bright icy center core
    ctx.begin_path();
    let _ = ctx.arc(0.0, 0.0, 1.8, 0.0, TAU);
    ctx.set_fill_style_str("rgba(255, 255, 255, 0.95)");
    ctx.fill();
    ctx.restore();

    Some(canvas)
}

fn spawn_flake(w: f64, h: f64, kind: FlakeKind, random_y: bool) -> Flake {
    let (z, size, base_vy, alpha, flutter_amp, flutter_freq) = match kind {
        FlakeKind::Far => {
            let z = rand_range(0.16, 0.38);
            (
                z,
                rand_range(2.2, 4.4),
                rand_range(16.0, 32.0),
                rand_range(0.20, 0.42),
                rand_range(4.0, 10.0),
                rand_range(0.5, 1.0),
            )
        }
        FlakeKind::Mid => {
            let z = rand_range(0.38, 0.72);
            (
                z,
                rand_range(4.5, 8.2),
                rand_range(34.0, 62.0),
                rand_range(0.42, 0.74),
                rand_range(10.0, 22.0),
                rand_range(0.7, 1.35),
            )
        }
        FlakeKind::Bokeh => {
            let z = rand_range(0.75, 1.0);
            (
                z,
                rand_range(11.0, 20.0),
                rand_range(58.0, 92.0),
                rand_range(0.20, 0.38),
                rand_range(14.0, 28.0),
                rand_range(0.55, 1.05),
            )
        }
        FlakeKind::Crystal => {
            let z = rand_range(0.56, 0.92);
            (
                z,
                rand_range(10.0, 16.5),
                rand_range(28.0, 52.0),
                rand_range(0.34, 0.62),
                rand_range(14.0, 26.0),
                rand_range(0.65, 1.2),
            )
        }
    };

    Flake {
        x: rand() * w,
        y: if random_y { rand() * h } else { -size - rand_range(4.0, 36.0) },
        z,
        size,
        base_vy,
        base_vx: rand_range(-7.0, 7.0) * z,
        wake_vx: 0.0,
        wake_vy: 0.0,
        phase: rand() * TAU,
        flutter_freq,
        flutter_amp,
        alpha,
        shimmer_phase: rand() * TAU,
        rotation: rand() * TAU,
        spin: rand_range(-0.9, 0.9),
        kind,
    }
}

#[component]
pub fn SnowfallCanvas() -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let raf_id = Arc::new(AtomicI32::new(0));
    let active = Arc::new(AtomicBool::new(true));
    let raf_cleanup = raf_id.clone();
    let active_cleanup = active.clone();
    let mouse_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::MouseEvent)>>);
    let resize_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::Event)>>);
    let visibility_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::Event)>>);
    let raf_slot_holder =
        StoredValue::new_local(None::<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>);

    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(win) = web_sys::window() else {
            return;
        };
        let Some(doc) = win.document() else {
            return;
        };
        if let Ok(Some(mql)) = win.match_media("(prefers-reduced-motion: reduce)")
            && mql.matches()
        {
            return;
        }
        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };

        // Pre-render soft optical sprites once (zero per-frame gradient allocations)
        let Some(far_sprite) = build_radial_sprite(
            &doc,
            16,
            &[
                (0.0, "rgba(232, 245, 255, 0.95)"),
                (0.42, "rgba(205, 232, 252, 0.55)"),
                (1.0, "rgba(186, 224, 250, 0.0)"),
            ],
        ) else {
            return;
        };
        let Some(mid_sprite) = build_radial_sprite(
            &doc,
            24,
            &[
                (0.0, "rgba(255, 255, 255, 1.0)"),
                (0.32, "rgba(232, 246, 255, 0.85)"),
                (0.65, "rgba(180, 224, 252, 0.28)"),
                (1.0, "rgba(160, 215, 250, 0.0)"),
            ],
        ) else {
            return;
        };
        let Some(bokeh_sprite) = build_radial_sprite(
            &doc,
            40,
            &[
                (0.0, "rgba(240, 249, 255, 0.65)"),
                (0.45, "rgba(210, 236, 255, 0.42)"),
                (0.76, "rgba(175, 220, 252, 0.14)"),
                (1.0, "rgba(155, 210, 250, 0.0)"),
            ],
        ) else {
            return;
        };
        let Some(crystal_sprite) = build_crystal_sprite(&doc, 40) else {
            return;
        };

        let measure_canvas = |canvas: &HtmlCanvasElement,
                              ctx: &CanvasRenderingContext2d,
                              w_obj: &web_sys::Window|
         -> (f64, f64, f64) {
            let dpr = w_obj.device_pixel_ratio().clamp(1.0, 2.0);
            let (css_w, css_h) = canvas
                .parent_element()
                .map(|p| (p.client_width().max(1) as f64, p.client_height().max(1) as f64))
                .unwrap_or((1400.0, 900.0));
            let target_w = (css_w * dpr).round() as u32;
            let target_h = (css_h * dpr).round() as u32;
            if canvas.width() != target_w || canvas.height() != target_h {
                canvas.set_width(target_w);
                canvas.set_height(target_h);
            }
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
            (css_w, css_h, dpr)
        };

        let (init_w, init_h, init_dpr) = measure_canvas(&canvas, &ctx, &win);
        let dims = Rc::new(RefCell::new((init_w, init_h, init_dpr)));

        {
            let dims_r = dims.clone();
            let canvas_r = canvas.clone();
            let ctx_r = ctx.clone();
            let win_r = win.clone();
            let cb = Closure::new(move |_: web_sys::Event| {
                *dims_r.borrow_mut() = measure_canvas(&canvas_r, &ctx_r, &win_r);
            });
            let _ = win.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            resize_cb.update_value(|slot| *slot = Some(cb));
        }

        let mut flakes = Vec::with_capacity(118);
        for _ in 0..50 {
            flakes.push(spawn_flake(init_w, init_h, FlakeKind::Far, true));
        }
        for _ in 0..42 {
            flakes.push(spawn_flake(init_w, init_h, FlakeKind::Mid, true));
        }
        for _ in 0..12 {
            flakes.push(spawn_flake(init_w, init_h, FlakeKind::Crystal, true));
        }
        for _ in 0..14 {
            flakes.push(spawn_flake(init_w, init_h, FlakeKind::Bokeh, true));
        }

        // Subtle cursor air-wake tracking
        let mouse = Rc::new(RefCell::new(MouseState {
            x: -1000.0,
            y: -1000.0,
            vx: 0.0,
            vy: 0.0,
            active: false,
        }));
        {
            let mouse_ref = mouse.clone();
            let cb = Closure::new(move |ev: web_sys::MouseEvent| {
                let mut m = mouse_ref.borrow_mut();
                let nx = ev.client_x() as f64;
                let ny = ev.client_y() as f64;
                if m.active {
                    m.vx = ((nx - m.x) * 2.4).clamp(-160.0, 160.0);
                    m.vy = ((ny - m.y) * 2.4).clamp(-120.0, 120.0);
                }
                m.x = nx;
                m.y = ny;
                m.active = true;
            });
            let _ = win.add_event_listener_with_callback("mousemove", cb.as_ref().unchecked_ref());
            mouse_cb.update_value(|slot| *slot = Some(cb));
        }

        let state = Rc::new(RefCell::new((flakes, 0.0f64)));
        let raf_ref = raf_id.clone();
        let active_ref = active.clone();
        let win_clone = win.clone();
        let doc_loop = doc.clone();
        let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let cb_clone = cb.clone();

        let dims_loop = dims.clone();
        let state_loop = state.clone();
        *cb.borrow_mut() = Some(Closure::new(move |t_ms: f64| {
            if !active_ref.load(Ordering::Relaxed) {
                *cb_clone.borrow_mut() = None;
                return;
            }
            if doc_loop.hidden() {
                raf_ref.store(0, Ordering::Relaxed);
                return;
            }

            let (css_w, css_h, _dpr) = *dims_loop.borrow();
            ctx.clear_rect(0.0, 0.0, css_w, css_h);

            let (mut flakes_guard, last_t) = {
                let mut guard = state_loop.borrow_mut();
                let prev = guard.1;
                guard.1 = t_ms;
                (guard, prev)
            };

            let dt = if last_t <= 0.0 {
                1.0 / 60.0
            } else {
                ((t_ms - last_t) / 1000.0).clamp(0.001, 0.05)
            };
            let t = t_ms * 0.001;

            // Multi-octave organic wind field with occasional gentle winter gusts
            let base_breeze = 10.0 + 14.0 * (t * 0.17).sin() + 7.0 * (t * 0.41 + 1.3).sin();
            let gust_wave = ((t * 0.23 - 0.6).sin()).max(0.0).powi(3);
            let wind_x = base_breeze + gust_wave * 48.0;
            let gust_lift = gust_wave * 8.0;

            let (mx, my, mvx, mvy, m_active) = {
                let mut m = mouse.borrow_mut();
                let snapshot = (m.x, m.y, m.vx, m.vy, m.active);
                // Decay cursor velocity smoothly each frame
                let decay = (-dt * 8.0).exp();
                m.vx *= decay;
                m.vy *= decay;
                snapshot
            };

            let wake_drag = (-dt * 2.8).exp();

            for f in flakes_guard.0.iter_mut() {
                // Organic two-frequency fluttering drift
                let flutter_x = (t * f.flutter_freq + f.phase).sin() * f.flutter_amp
                    + (t * f.flutter_freq * 2.13 + f.phase * 1.7).cos() * (f.flutter_amp * 0.35);
                let flutter_y = (t * f.flutter_freq * 1.35 + f.phase).cos() * (f.flutter_amp * 0.22);

                // Subtle mouse air-wake for mid/foreground flakes
                if m_active && f.z > 0.35 && (mvx.abs() > 3.0 || mvy.abs() > 3.0) {
                    let dx = f.x - mx;
                    let dy = f.y - my;
                    let dist_sq = dx * dx + dy * dy;
                    let radius = 105.0 * f.z;
                    if dist_sq < radius * radius && dist_sq > 1.0 {
                        let falloff = 1.0 - (dist_sq.sqrt() / radius);
                        let impulse = falloff * falloff * f.z * dt * 2.6;
                        f.wake_vx = (f.wake_vx + mvx * impulse).clamp(-110.0, 110.0);
                        f.wake_vy = (f.wake_vy + mvy * impulse).clamp(-70.0, 70.0);
                    }
                }
                f.wake_vx *= wake_drag;
                f.wake_vy *= wake_drag;

                let vx = f.base_vx + wind_x * (0.28 + 0.85 * f.z) + flutter_x + f.wake_vx;
                let vy = (f.base_vy - gust_lift * (1.0 - f.z * 0.4) + flutter_y + f.wake_vy).max(8.0);

                f.x += vx * dt;
                f.y += vy * dt;
                f.rotation += (f.spin + wind_x * 0.008 * f.z) * dt;

                // Respawn / wrap cleanly outside edges
                let margin = f.size + 18.0;
                if f.y > css_h + margin {
                    let kind = f.kind;
                    *f = spawn_flake(css_w, css_h, kind, false);
                    // Bias spawn slightly upwind when gusting so left edge never looks empty
                    if wind_x > 16.0 && rand() < 0.25 {
                        f.x = -f.size - rand_range(2.0, 20.0);
                        f.y = rand() * css_h * 0.75;
                    }
                } else if f.x > css_w + margin {
                    f.x = -margin;
                } else if f.x < -margin {
                    f.x = css_w + margin;
                }

                // Soft fade-in at top and fade-out at bottom
                let edge_fade = (f.y / 36.0).clamp(0.0, 1.0)
                    * ((css_h - f.y) / 48.0).clamp(0.0, 1.0);
                let shimmer = if f.kind == FlakeKind::Crystal {
                    0.82 + 0.18 * (t * 2.1 + f.shimmer_phase).sin()
                } else {
                    0.92 + 0.08 * (t * 1.4 + f.shimmer_phase).sin()
                };
                let draw_alpha = (f.alpha * edge_fade * shimmer).clamp(0.0, 1.0);
                if draw_alpha <= 0.01 {
                    continue;
                }

                ctx.set_global_alpha(draw_alpha);
                let half = f.size * 0.5;
                match f.kind {
                    FlakeKind::Far => {
                        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                            &far_sprite,
                            f.x - half,
                            f.y - half,
                            f.size,
                            f.size,
                        );
                    }
                    FlakeKind::Mid => {
                        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                            &mid_sprite,
                            f.x - half,
                            f.y - half,
                            f.size,
                            f.size,
                        );
                    }
                    FlakeKind::Bokeh => {
                        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                            &bokeh_sprite,
                            f.x - half,
                            f.y - half,
                            f.size,
                            f.size,
                        );
                    }
                    FlakeKind::Crystal => {
                        ctx.save();
                        let _ = ctx.translate(f.x, f.y);
                        let _ = ctx.rotate(f.rotation);
                        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                            &crystal_sprite,
                            -half,
                            -half,
                            f.size,
                            f.size,
                        );
                        ctx.restore();
                    }
                }
            }

            ctx.set_global_alpha(1.0);

            if active_ref.load(Ordering::Relaxed) {
                if let Some(ref f) = *cb_clone.borrow() {
                    if let Ok(id) = win_clone.request_animation_frame(f.as_ref().unchecked_ref()) {
                        raf_ref.store(id, Ordering::Relaxed);
                    }
                }
            } else {
                *cb_clone.borrow_mut() = None;
            }
        }));

        // Pause snowfall while the window is hidden/minimized and resume cleanly on focus.
        {
            let doc_v = doc.clone();
            let win_v = win.clone();
            let active_v = active.clone();
            let raf_v = raf_id.clone();
            let cb_v = cb.clone();
            let state_v = state.clone();
            let vis_cb = Closure::new(move |_: web_sys::Event| {
                if !active_v.load(Ordering::Relaxed) {
                    return;
                }
                if doc_v.hidden() {
                    let id = raf_v.swap(0, Ordering::Relaxed);
                    if id != 0 {
                        let _ = win_v.cancel_animation_frame(id);
                    }
                } else if raf_v.load(Ordering::Relaxed) == 0 {
                    state_v.borrow_mut().1 = 0.0;
                    if let Some(ref f) = *cb_v.borrow()
                        && let Ok(id) = win_v.request_animation_frame(f.as_ref().unchecked_ref())
                    {
                        raf_v.store(id, Ordering::Relaxed);
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback(
                "visibilitychange",
                vis_cb.as_ref().unchecked_ref(),
            );
            visibility_cb.update_value(|slot| *slot = Some(vis_cb));
        }

        if !doc.hidden()
            && let Some(ref f) = *cb.borrow()
            && let Ok(id) = win.request_animation_frame(f.as_ref().unchecked_ref())
        {
            raf_id.store(id, Ordering::Relaxed);
        }
        raf_slot_holder.set_value(Some(cb));
    });

    on_cleanup(move || {
        active_cleanup.store(false, Ordering::Relaxed);
        let id = raf_cleanup.swap(0, Ordering::Relaxed);
        if id != 0
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
        raf_slot_holder.update_value(|slot| {
            if let Some(rc) = slot.take() {
                *rc.borrow_mut() = None;
            }
        });
        mouse_cb.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(win) = web_sys::window()
            {
                let _ = win.remove_event_listener_with_callback(
                    "mousemove",
                    cb.as_ref().unchecked_ref(),
                );
            }
        });
        resize_cb.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(win) = web_sys::window()
            {
                let _ = win.remove_event_listener_with_callback(
                    "resize",
                    cb.as_ref().unchecked_ref(),
                );
            }
        });
        visibility_cb.update_value(|slot| {
            if let Some(cb) = slot.take()
                && let Some(doc) = web_sys::window().and_then(|w| w.document())
            {
                let _ = doc.remove_event_listener_with_callback(
                    "visibilitychange",
                    cb.as_ref().unchecked_ref(),
                );
            }
        });
    });

    view! {
        <canvas node_ref=canvas_ref class="winter-snow-canvas" aria-hidden="true" />
    }
}
