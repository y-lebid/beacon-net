use leptos::{html, prelude::*};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::HtmlElement;

const SCROLL_SETTLE_MS: i32 = 180;

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

/// Attaches subpixel 60-144Hz wheel gliding (for notched mouse wheels on Linux
/// WebKitGTK / Windows WebView2) without touching native macOS / touchpad pixel
/// inertia, and notifies `set_scrolling` while scrolling is active so background
/// snapshots don't trigger mid-scroll layout jumps.
pub fn use_smooth_scroll<E>(
    el_ref: NodeRef<E>,
    is_macos: Signal<bool>,
    set_scrolling: Option<WriteSignal<bool>>,
) where
    E: html::ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    let wheel_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::WheelEvent)>>);
    let scroll_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::Event)>>);
    let mousedown_cb = StoredValue::new_local(None::<Closure<dyn FnMut(web_sys::MouseEvent)>>);
    let raf_slot_holder =
        StoredValue::new_local(None::<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>);
    let attached_el = StoredValue::new_local(None::<HtmlElement>);
    let raf_id = Arc::new(AtomicI32::new(0));
    let alive = Arc::new(AtomicBool::new(true));
    let settle_timer = Arc::new(AtomicI32::new(0));
    let scrolling_flag = Arc::new(AtomicBool::new(false));

    let raf_cleanup = raf_id.clone();
    let alive_cleanup = alive.clone();
    let settle_cleanup = settle_timer.clone();

    Effect::new(move |_| {
        let Some(node) = el_ref.get() else {
            return;
        };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            return;
        };
        if attached_el.with_value(|slot| slot.is_some()) {
            return;
        }
        let Some(win) = web_sys::window() else {
            return;
        };

        let reduced_motion = win
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        // Shared animation state (zero DOM layout reads inside rAF)
        let anim_running = Rc::new(RefCell::new(false));
        let target_y = Rc::new(RefCell::new(el.scroll_top() as f64));
        let current_y = Rc::new(RefCell::new(el.scroll_top() as f64));
        let cached_max_y = Rc::new(RefCell::new(0.0f64));
        let last_frame_ms = Rc::new(RefCell::new(0.0f64));
        let raf_slot: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));

        // Scroll activity tracker (deduplicated so Leptos isn't notified 60x/s)
        if let Some(set_sc) = set_scrolling {
            let settle_cb_slot: Rc<RefCell<Option<Closure<dyn FnMut()>>>> =
                Rc::new(RefCell::new(None));
            let settle_id = settle_timer.clone();
            let alive_s = alive.clone();
            let flag_s = scrolling_flag.clone();
            let cb = Closure::new(move |_: web_sys::Event| {
                if !alive_s.load(Ordering::Relaxed) {
                    return;
                }
                if !flag_s.swap(true, Ordering::Relaxed) {
                    set_sc.set(true);
                }
                if let Some(w) = web_sys::window() {
                    let prev = settle_id.swap(0, Ordering::Relaxed);
                    if prev != 0 {
                        w.clear_timeout_with_handle(prev);
                    }
                    let alive_t = alive_s.clone();
                    let settle_id_t = settle_id.clone();
                    let flag_t = flag_s.clone();
                    let timeout_cb = Closure::new(move || {
                        settle_id_t.store(0, Ordering::Relaxed);
                        flag_t.store(false, Ordering::Relaxed);
                        if alive_t.load(Ordering::Relaxed) {
                            set_sc.set(false);
                        }
                    });
                    if let Ok(id) = w.set_timeout_with_callback_and_timeout_and_arguments_0(
                        timeout_cb.as_ref().unchecked_ref(),
                        SCROLL_SETTLE_MS,
                    ) {
                        settle_id.store(id, Ordering::Relaxed);
                    }
                    *settle_cb_slot.borrow_mut() = Some(timeout_cb);
                }
            });
            let _ = el.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
            scroll_cb.set_value(Some(cb));
        }

        // Cancel wheel glide immediately when the user grabs the scrollbar
        {
            let anim_running_md = anim_running.clone();
            let raf_id_md = raf_id.clone();
            let cb = Closure::new(move |_: web_sys::MouseEvent| {
                *anim_running_md.borrow_mut() = false;
                let id = raf_id_md.swap(0, Ordering::Relaxed);
                if id != 0
                    && let Some(w) = web_sys::window()
                {
                    let _ = w.cancel_animation_frame(id);
                }
            });
            let _ = el.add_event_listener_with_callback("mousedown", cb.as_ref().unchecked_ref());
            mousedown_cb.set_value(Some(cb));
        }

        // Subpixel 60-144Hz wheel interpolation (zero layout reads per frame!)
        if !reduced_motion {
            let el_raf = el.clone();
            let anim_running_raf = anim_running.clone();
            let target_raf = target_y.clone();
            let current_raf = current_y.clone();
            let max_raf = cached_max_y.clone();
            let last_ms_raf = last_frame_ms.clone();
            let raf_slot_loop = raf_slot.clone();
            let raf_id_loop = raf_id.clone();
            let alive_raf = alive.clone();

            *raf_slot.borrow_mut() = Some(Closure::new(move |ts: f64| {
                if !alive_raf.load(Ordering::Relaxed) || !*anim_running_raf.borrow() {
                    raf_id_loop.store(0, Ordering::Relaxed);
                    return;
                }
                let prev = *last_ms_raf.borrow();
                let dt = if prev > 0.0 {
                    ((ts - prev) / 1000.0).clamp(0.001, 0.033)
                } else {
                    1.0 / 60.0
                };
                *last_ms_raf.borrow_mut() = ts;

                let max_scroll = *max_raf.borrow();
                let tgt = (*target_raf.borrow()).clamp(0.0, max_scroll);
                *target_raf.borrow_mut() = tgt;

                let mut cur = *current_raf.borrow();
                let diff = tgt - cur;
                if diff.abs() < 0.25 {
                    el_raf.scroll_to_with_x_and_y(0.0, tgt);
                    *current_raf.borrow_mut() = tgt;
                    *anim_running_raf.borrow_mut() = false;
                    raf_id_loop.store(0, Ordering::Relaxed);
                    return;
                }

                // Crisp critically-damped subpixel glide (~21/s)
                cur += diff * (1.0 - (-21.0 * dt).exp());
                *current_raf.borrow_mut() = cur;
                el_raf.scroll_to_with_x_and_y(0.0, cur);

                if let Some(w) = web_sys::window()
                    && let Some(cb) = raf_slot_loop.borrow().as_ref()
                    && let Ok(id) = w.request_animation_frame(cb.as_ref().unchecked_ref())
                {
                    raf_id_loop.store(id, Ordering::Relaxed);
                }
            }));

            let el_w = el.clone();
            let anim_running_w = anim_running.clone();
            let target_w = target_y.clone();
            let current_w = current_y.clone();
            let max_w = cached_max_y.clone();
            let last_ms_w = last_frame_ms.clone();
            let raf_slot_w = raf_slot.clone();
            let raf_id_w = raf_id.clone();

            let cb = Closure::new(move |ev: web_sys::WheelEvent| {
                // Never hijack zoom, horizontal scroll, or native macOS smooth inertia
                if ev.ctrl_key() || ev.meta_key() || ev.shift_key() || ev.delta_x().abs() > 0.5 {
                    return;
                }
                let mode = ev.delta_mode();
                let raw_dy = ev.delta_y();
                if raw_dy.abs() < 0.01 {
                    return;
                }

                // On macOS, native WKWebView inertia is already buttery — only smooth line-mode wheels
                if is_macos.get_untracked() && mode != 1 {
                    return;
                }

                // Distinguish discrete notched mouse wheel from continuous high-res touchpads
                let is_notched_wheel = mode == 1
                    || mode == 2
                    || (raw_dy.abs() >= 32.0 && raw_dy.fract().abs() < 0.01);
                if !is_notched_wheel {
                    return;
                }

                // Measure scroll bounds ONCE per wheel event (never inside rAF!)
                let client_h = el_w.client_height() as f64;
                let max_scroll = (el_w.scroll_height() as f64 - client_h).max(0.0);
                if max_scroll <= 1.0 {
                    return;
                }
                *max_w.borrow_mut() = max_scroll;

                let delta_px = match mode {
                    1 => raw_dy * 38.0,            // DOM_DELTA_LINE
                    2 => raw_dy * (client_h * 0.85), // DOM_DELTA_PAGE
                    _ => raw_dy,                   // DOM_DELTA_PIXEL
                };

                let actual_scroll = el_w.scroll_top() as f64;
                let base_target = if *anim_running_w.borrow() {
                    *target_w.borrow()
                } else {
                    *current_w.borrow_mut() = actual_scroll;
                    actual_scroll
                };

                // Allow wheel to chain naturally to parent container when already at scroll edge
                if (delta_px < 0.0 && base_target <= 0.5 && actual_scroll <= 0.5)
                    || (delta_px > 0.0
                        && base_target >= max_scroll - 0.5
                        && actual_scroll >= max_scroll - 0.5)
                {
                    return;
                }

                ev.prevent_default();
                let next_target = (base_target + delta_px).clamp(0.0, max_scroll);
                *target_w.borrow_mut() = next_target;

                if !*anim_running_w.borrow() {
                    *anim_running_w.borrow_mut() = true;
                    *last_ms_w.borrow_mut() = now_ms();
                    if let Some(w) = web_sys::window()
                        && let Some(raf_cb) = raf_slot_w.borrow().as_ref()
                        && let Ok(id) = w.request_animation_frame(raf_cb.as_ref().unchecked_ref())
                    {
                        raf_id_w.store(id, Ordering::Relaxed);
                    }
                }
            });

            let _ = el.add_event_listener_with_callback("wheel", cb.as_ref().unchecked_ref());
            wheel_cb.set_value(Some(cb));
            raf_slot_holder.set_value(Some(raf_slot));
        }

        attached_el.set_value(Some(el));
    });

    on_cleanup(move || {
        alive_cleanup.store(false, Ordering::Relaxed);
        let id = raf_cleanup.swap(0, Ordering::Relaxed);
        if id != 0
            && let Some(w) = web_sys::window()
        {
            let _ = w.cancel_animation_frame(id);
        }
        raf_slot_holder.update_value(|slot| {
            if let Some(rc) = slot.take() {
                *rc.borrow_mut() = None;
            }
        });
        let tid = settle_cleanup.swap(0, Ordering::Relaxed);
        if tid != 0
            && let Some(w) = web_sys::window()
        {
            w.clear_timeout_with_handle(tid);
        }
        attached_el.update_value(|el_slot| {
            if let Some(el) = el_slot.take() {
                wheel_cb.update_value(|cb| {
                    if let Some(c) = cb.take() {
                        let _ = el.remove_event_listener_with_callback("wheel", c.as_ref().unchecked_ref());
                    }
                });
                scroll_cb.update_value(|cb| {
                    if let Some(c) = cb.take() {
                        let _ = el.remove_event_listener_with_callback("scroll", c.as_ref().unchecked_ref());
                    }
                });
                mousedown_cb.update_value(|cb| {
                    if let Some(c) = cb.take() {
                        let _ = el.remove_event_listener_with_callback("mousedown", c.as_ref().unchecked_ref());
                    }
                });
            }
        });
    });
}
