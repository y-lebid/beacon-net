use leptos::{html, prelude::*};
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use wasm_bindgen::{JsCast, closure::Closure};

struct Flake {
    x: f64,
    y: f64,
    r: f64,
    vy: f64,
    vx: f64,
    phase: f64,
}

#[component]
pub fn SnowfallCanvas() -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let raf_id = Arc::new(AtomicI32::new(0));
    let active = Arc::new(AtomicBool::new(true));
    let raf_cleanup = raf_id.clone();
    let active_cleanup = active.clone();

    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(win) = web_sys::window() else {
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
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        let mut tiers: [Vec<Flake>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        let (init_w, init_h) = canvas
            .parent_element()
            .map(|p| (p.client_width().max(1) as f64, p.client_height().max(1) as f64))
            .unwrap_or((1200.0, 800.0));
        canvas.set_width(init_w as u32);
        canvas.set_height(init_h as u32);

        for i in 0..45usize {
            let tier = i % 3;
            tiers[tier].push(Flake {
                x: js_sys::Math::random() * init_w.max(1200.0),
                y: js_sys::Math::random() * init_h.max(800.0),
                r: 1.1 + (tier as f64) * 0.65,
                vy: 0.45 + js_sys::Math::random() * 0.75,
                vx: (js_sys::Math::random() - 0.5) * 0.28,
                phase: js_sys::Math::random() * TAU,
            });
        }

        let tier_styles = [
            "rgba(220, 238, 250, 0.32)",
            "rgba(220, 238, 250, 0.52)",
            "rgba(220, 238, 250, 0.76)",
        ];

        let state = Rc::new(RefCell::new(tiers));
        let raf_ref = raf_id.clone();
        let active_ref = active.clone();
        let win_clone = win.clone();
        let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let cb_clone = cb.clone();

        *cb.borrow_mut() = Some(Closure::new(move |t: f64| {
            if !active_ref.load(Ordering::Relaxed) {
                *cb_clone.borrow_mut() = None;
                return;
            }
            let (w, h) = canvas
                .parent_element()
                .map(|p| (p.client_width().max(1) as u32, p.client_height().max(1) as u32))
                .unwrap_or((1200, 800));
            if canvas.width() != w || canvas.height() != h {
                canvas.set_width(w);
                canvas.set_height(h);
            }
            let wf = w as f64;
            let hf = h as f64;
            ctx.clear_rect(0.0, 0.0, wf, hf);
            let sway_base = t * 0.001;

            let mut tiers = state.borrow_mut();
            for (tier_idx, flakes) in tiers.iter_mut().enumerate() {
                ctx.set_fill_style_str(tier_styles[tier_idx]);
                ctx.begin_path();
                for f in flakes.iter_mut() {
                    f.y += f.vy;
                    f.x += f.vx + (sway_base + f.phase).sin() * 0.22;
                    if f.y > hf + 6.0 {
                        f.y = -6.0;
                        f.x = js_sys::Math::random() * wf;
                    }
                    if f.x > wf + 6.0 {
                        f.x = -6.0;
                    }
                    if f.x < -6.0 {
                        f.x = wf + 6.0;
                    }
                    ctx.move_to(f.x + f.r, f.y);
                    let _ = ctx.arc(f.x, f.y, f.r, 0.0, TAU);
                }
                ctx.fill();
            }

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

        if let Some(ref f) = *cb.borrow() {
            if let Ok(id) = win.request_animation_frame(f.as_ref().unchecked_ref()) {
                raf_id.store(id, Ordering::Relaxed);
            }
        }
    });

    on_cleanup(move || {
        active_cleanup.store(false, Ordering::Relaxed);
        let id = raf_cleanup.swap(0, Ordering::Relaxed);
        if id != 0
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
    });

    view! {
        <canvas node_ref=canvas_ref class="winter-snow-canvas" aria-hidden="true" />
    }
}
