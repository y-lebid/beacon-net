use leptos::{html, prelude::*};
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub const NY_SEEN_STORAGE_KEY: &str = "beacon.nyCelebrationSeenYear";
const TOTAL_DURATION_S: f64 = 6.8;

/// Returns the current local calendar year from the device clock (100% offline).
pub fn current_local_year() -> u32 {
    js_sys::Date::new_0().get_full_year()
}

/// Returns true on January 1 of any year using only the local system clock.
pub fn is_new_years_day() -> bool {
    let now = js_sys::Date::new_0();
    now.get_month() == 0 && now.get_date() == 1
}

#[derive(Clone, Copy)]
struct Rgb(u8, u8, u8);

impl Rgb {
    fn rgba(self, alpha: f64) -> String {
        let a = alpha.clamp(0.0, 1.0);
        format!("rgba({}, {}, {}, {:.3})", self.0, self.1, self.2, a)
    }
}

const PALETTES: [[Rgb; 4]; 3] = [
    // Beacon Sapphire & Arctic Ice
    [
        Rgb(96, 165, 250),
        Rgb(147, 197, 253),
        Rgb(224, 242, 254),
        Rgb(255, 255, 255),
    ],
    // Champagne Gold & Studio Ivory
    [
        Rgb(253, 224, 71),
        Rgb(252, 211, 77),
        Rgb(254, 243, 199),
        Rgb(255, 255, 255),
    ],
    // Aurora Cyan & Soft Violet
    [
        Rgb(125, 211, 252),
        Rgb(196, 181, 253),
        Rgb(165, 243, 252),
        Rgb(255, 255, 255),
    ],
];

struct RadarRing {
    x: f64,
    y: f64,
    age: f64,
    duration: f64,
    max_radius: f64,
    color: Rgb,
    line_width: f64,
}

struct Shell {
    launch_at: f64,
    launched: bool,
    exploded: bool,
    x: f64,
    y: f64,
    prev_x: f64,
    prev_y: f64,
    vx: f64,
    vy: f64,
    target_y: f64,
    palette: usize,
    spark_count: usize,
    spread: f64,
}

struct Spark {
    x: f64,
    y: f64,
    prev_x: f64,
    prev_y: f64,
    vx: f64,
    vy: f64,
    age: f64,
    life: f64,
    drag: f64,
    gravity: f64,
    size: f64,
    color: Rgb,
    twinkle_phase: f64,
    glitter: bool,
}

fn rand() -> f64 {
    js_sys::Math::random()
}

fn rand_range(min: f64, max: f64) -> f64 {
    min + rand() * (max - min)
}

fn build_choreography(w: f64, h: f64) -> Vec<Shell> {
    // Curated Apple-style asymmetrical sky cadence
    let specs: [(f64, f64, f64, usize, usize, f64); 7] = [
        (0.18, 0.50, 0.25, 0, 52, 1.05),
        (0.65, 0.27, 0.31, 1, 44, 0.92),
        (0.95, 0.74, 0.28, 2, 46, 0.95),
        (1.60, 0.38, 0.22, 0, 48, 1.00),
        (1.95, 0.64, 0.24, 1, 50, 1.02),
        (2.65, 0.22, 0.34, 2, 38, 0.86),
        (2.90, 0.52, 0.21, 1, 62, 1.18),
    ];

    specs
        .into_iter()
        .map(|(launch_at, fx, fy, palette, spark_count, spread)| {
            let target_x = w * fx;
            let target_y = h * fy;
            let start_x = target_x + rand_range(-42.0, 42.0);
            let start_y = h * 0.88;
            let flight_s = 0.52;
            let gravity = 280.0;
            let vx = (target_x - start_x) / flight_s;
            let vy = (target_y - start_y - 0.5 * gravity * flight_s * flight_s) / flight_s;
            Shell {
                launch_at,
                launched: false,
                exploded: false,
                x: start_x,
                y: start_y,
                prev_x: start_x,
                prev_y: start_y,
                vx,
                vy,
                target_y,
                palette,
                spark_count,
                spread,
            }
        })
        .collect()
}

fn spawn_burst(
    shell: &Shell,
    sparks: &mut Vec<Spark>,
    rings: &mut Vec<RadarRing>,
) {
    let pal = PALETTES[shell.palette % PALETTES.len()];

    // Subtle Beacon radar shockwave echo at detonation point
    rings.push(RadarRing {
        x: shell.x,
        y: shell.y,
        age: 0.0,
        duration: 1.15,
        max_radius: 105.0 * shell.spread,
        color: pal[0],
        line_width: 1.6,
    });

    // Primary chrysanthemum burst
    let base_angle = rand() * TAU;
    for i in 0..shell.spark_count {
        let frac = (i as f64) / (shell.spark_count as f64);
        let angle = base_angle + frac * TAU + rand_range(-0.07, 0.07);
        let tier = if i % 3 == 0 { 0.62 } else { 1.0 };
        let speed = rand_range(125.0, 235.0) * shell.spread * tier;
        let color = pal[(i + (rand() * 2.0) as usize) % pal.len()];

        sparks.push(Spark {
            x: shell.x,
            y: shell.y,
            prev_x: shell.x,
            prev_y: shell.y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            age: 0.0,
            life: rand_range(1.25, 2.05),
            drag: rand_range(2.1, 2.75),
            gravity: rand_range(58.0, 82.0),
            size: rand_range(1.4, 2.6),
            color,
            twinkle_phase: rand() * TAU,
            glitter: false,
        });
    }

    // Fine lingering micro-glitter dust
    for _ in 0..14 {
        let angle = rand() * TAU;
        let speed = rand_range(35.0, 110.0) * shell.spread;
        let color = pal[(rand() * pal.len() as f64) as usize % pal.len()];
        sparks.push(Spark {
            x: shell.x,
            y: shell.y,
            prev_x: shell.x,
            prev_y: shell.y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            age: 0.0,
            life: rand_range(1.8, 2.75),
            drag: 3.2,
            gravity: 28.0,
            size: rand_range(1.0, 1.8),
            color,
            twinkle_phase: rand() * TAU,
            glitter: true,
        });
    }
}

#[component]
pub fn NewYearCelebration(
    year: u32,
    greeting: Signal<String>,
    on_finish: Callback<()>,
) -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let active = Arc::new(AtomicBool::new(true));
    let raf_id = Arc::new(AtomicI32::new(0));
    let active_cleanup = active.clone();
    let raf_cleanup = raf_id.clone();
    let (pill_leaving, set_pill_leaving) = signal(false);
    let raf_slot_holder =
        StoredValue::new_local(None::<Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>>);

    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(win) = web_sys::window() else {
            return;
        };
        let Ok(Some(ctx_val)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_val.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };

        let reduced_motion = win
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        let resize_canvas = |canvas: &HtmlCanvasElement, ctx: &CanvasRenderingContext2d| -> (f64, f64) {
            let w = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1400.0)
                .max(320.0);
            let h = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(900.0)
                .max(240.0);
            let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
            canvas.set_width((w * dpr).round() as u32);
            canvas.set_height((h * dpr).round() as u32);
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
            (w, h)
        };

        let (init_w, init_h) = resize_canvas(&canvas, &ctx);
        let dims = Rc::new(RefCell::new((init_w, init_h)));

        // Initial Beacon radar pulse waves radiating from upper center
        let mut initial_rings = vec![
            RadarRing {
                x: init_w * 0.50,
                y: init_h * 0.25,
                age: 0.0,
                duration: 2.0,
                max_radius: init_w.max(init_h) * 0.52,
                color: Rgb(96, 165, 250),
                line_width: 2.0,
            },
            RadarRing {
                x: init_w * 0.50,
                y: init_h * 0.25,
                age: -0.28,
                duration: 2.1,
                max_radius: init_w.max(init_h) * 0.58,
                color: Rgb(147, 197, 253),
                line_width: 1.4,
            },
            RadarRing {
                x: init_w * 0.50,
                y: init_h * 0.25,
                age: -0.58,
                duration: 2.2,
                max_radius: init_w.max(init_h) * 0.64,
                color: Rgb(253, 224, 71),
                line_width: 1.2,
            },
        ];
        if !reduced_motion {
            initial_rings.push(RadarRing {
                x: init_w * 0.52,
                y: init_h * 0.21,
                age: -3.45,
                duration: 2.3,
                max_radius: init_w.max(init_h) * 0.56,
                color: Rgb(125, 211, 252),
                line_width: 1.5,
            });
        }

        let shells = Rc::new(RefCell::new(if reduced_motion {
            Vec::new()
        } else {
            build_choreography(init_w, init_h)
        }));
        let sparks = Rc::new(RefCell::new(Vec::<Spark>::with_capacity(400)));
        let rings = Rc::new(RefCell::new(initial_rings));

        let start_ms = win.performance().map(|p| p.now()).unwrap_or(0.0);
        let last_ms = Rc::new(RefCell::new(start_ms));
        let duration_s = if reduced_motion { 4.6 } else { TOTAL_DURATION_S };
        let pill_fade_at = duration_s - 0.85;
        let pill_faded = Rc::new(RefCell::new(false));

        let raf_slot: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_slot_loop = raf_slot.clone();
        let active_loop = active.clone();
        let raf_id_loop = raf_id.clone();

        *raf_slot.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
            if !active_loop.load(Ordering::Relaxed) {
                return;
            }
            let elapsed_s = ((now_ms - start_ms) / 1000.0).max(0.0);
            let dt = {
                let mut prev = last_ms.borrow_mut();
                let delta = ((now_ms - *prev) / 1000.0).clamp(0.001, 0.05);
                *prev = now_ms;
                delta
            };

            if elapsed_s >= pill_fade_at && !*pill_faded.borrow() {
                *pill_faded.borrow_mut() = true;
                set_pill_leaving.set(true);
            }

            let (w, h) = *dims.borrow();
            ctx.clear_rect(0.0, 0.0, w, h);

            let global_fade = if elapsed_s > duration_s - 1.1 {
                ((duration_s - elapsed_s) / 1.1).clamp(0.0, 1.0)
            } else {
                1.0
            };

            let _ = ctx.set_global_composite_operation("lighter");

            // 1. Expanding Beacon radar signal rings
            {
                let mut ring_list = rings.borrow_mut();
                for ring in ring_list.iter_mut() {
                    ring.age += dt;
                    if ring.age < 0.0 || ring.age > ring.duration {
                        continue;
                    }
                    let t = (ring.age / ring.duration).clamp(0.0, 1.0);
                    let eased = 1.0 - (1.0 - t).powi(3);
                    let radius = 14.0 + ring.max_radius * eased;
                    let fade_in = (t * 8.0).min(1.0);
                    let fade_out = (1.0 - t).powf(1.8);
                    let alpha = 0.42 * fade_in * fade_out * global_fade;
                    if alpha <= 0.004 {
                        continue;
                    }

                    ctx.begin_path();
                    let _ = ctx.arc(ring.x, ring.y, radius, 0.0, TAU);
                    ctx.set_stroke_style_str(&ring.color.rgba(alpha));
                    ctx.set_line_width(ring.line_width * (1.0 - t * 0.45));
                    ctx.stroke();

                    // Soft wide halo around the radar pulse
                    ctx.begin_path();
                    let _ = ctx.arc(ring.x, ring.y, radius, 0.0, TAU);
                    ctx.set_stroke_style_str(&ring.color.rgba(alpha * 0.25));
                    ctx.set_line_width(ring.line_width * 4.5);
                    ctx.stroke();
                }
                ring_list.retain(|r| r.age <= r.duration);
            }

            // 2. Rising signal shells
            {
                let mut shell_list = shells.borrow_mut();
                let mut spark_list = sparks.borrow_mut();
                let mut ring_list = rings.borrow_mut();
                for shell in shell_list.iter_mut() {
                    if shell.exploded || elapsed_s < shell.launch_at {
                        continue;
                    }
                    shell.launched = true;
                    shell.prev_x = shell.x;
                    shell.prev_y = shell.y;
                    shell.vy += 280.0 * dt;
                    shell.x += shell.vx * dt;
                    shell.y += shell.vy * dt;

                    let pal = PALETTES[shell.palette % PALETTES.len()];
                    ctx.begin_path();
                    ctx.move_to(shell.prev_x, shell.prev_y);
                    ctx.line_to(shell.x, shell.y);
                    ctx.set_stroke_style_str(&pal[1].rgba(0.65 * global_fade));
                    ctx.set_line_width(2.0);
                    ctx.set_line_cap("round");
                    ctx.stroke();

                    ctx.begin_path();
                    let _ = ctx.arc(shell.x, shell.y, 2.6, 0.0, TAU);
                    ctx.set_fill_style_str(&Rgb(255, 255, 255).rgba(0.9 * global_fade));
                    ctx.fill();

                    if shell.y <= shell.target_y || shell.vy >= -15.0 {
                        shell.exploded = true;
                        spawn_burst(shell, &mut spark_list, &mut ring_list);
                    }
                }
            }

            // 3. Burst sparks & micro-glitter
            {
                let mut spark_list = sparks.borrow_mut();
                ctx.set_line_cap("round");
                for sp in spark_list.iter_mut() {
                    sp.age += dt;
                    if sp.age >= sp.life {
                        continue;
                    }
                    sp.prev_x = sp.x;
                    sp.prev_y = sp.y;
                    let damp = (-sp.drag * dt).exp();
                    sp.vx *= damp;
                    sp.vy = sp.vy * damp + sp.gravity * dt;
                    sp.x += sp.vx * dt;
                    sp.y += sp.vy * dt;

                    let progress = (sp.age / sp.life).clamp(0.0, 1.0);
                    let twinkle = if sp.glitter {
                        0.45 + 0.55 * (elapsed_s * 16.0 + sp.twinkle_phase).sin().abs()
                    } else if progress > 0.58 {
                        0.68 + 0.32 * (elapsed_s * 14.0 + sp.twinkle_phase).sin()
                    } else {
                        1.0
                    };
                    let alpha = (1.0 - progress).powf(1.55) * twinkle * global_fade;
                    if alpha <= 0.01 {
                        continue;
                    }

                    if !sp.glitter {
                        // Crisp glowing velocity streak
                        let tail_x = sp.x - (sp.x - sp.prev_x) * 3.4;
                        let tail_y = sp.y - (sp.y - sp.prev_y) * 3.4;
                        ctx.begin_path();
                        ctx.move_to(tail_x, tail_y);
                        ctx.line_to(sp.x, sp.y);
                        ctx.set_stroke_style_str(&sp.color.rgba(alpha * 0.78));
                        ctx.set_line_width(sp.size);
                        ctx.stroke();
                    }

                    // Soft optical halo
                    ctx.begin_path();
                    let _ = ctx.arc(sp.x, sp.y, sp.size * 2.4, 0.0, TAU);
                    ctx.set_fill_style_str(&sp.color.rgba(alpha * 0.16));
                    ctx.fill();

                    // Luminous core
                    ctx.begin_path();
                    let _ = ctx.arc(sp.x, sp.y, sp.size * 0.72, 0.0, TAU);
                    ctx.set_fill_style_str(&Rgb(255, 255, 255).rgba(alpha * 0.92));
                    ctx.fill();
                }
                spark_list.retain(|sp| sp.age < sp.life);
            }

            let _ = ctx.set_global_composite_operation("source-over");

            if elapsed_s >= duration_s {
                ctx.clear_rect(0.0, 0.0, w, h);
                active_loop.store(false, Ordering::Relaxed);
                raf_id_loop.store(0, Ordering::Relaxed);
                *raf_slot_loop.borrow_mut() = None;
                on_finish.run(());
                return;
            }

            if let Some(w_obj) = web_sys::window()
                && let Some(cb) = raf_slot_loop.borrow().as_ref()
                && let Ok(id) = w_obj.request_animation_frame(cb.as_ref().unchecked_ref())
            {
                raf_id_loop.store(id, Ordering::Relaxed);
            }
        }));

        if let Some(cb) = raf_slot.borrow().as_ref()
            && let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref())
        {
            raf_id.store(id, Ordering::Relaxed);
        }
        raf_slot_holder.set_value(Some(raf_slot));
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
    });

    view! {
        <div class="ny-celebration-layer" aria-hidden="true">
            <canvas node_ref=canvas_ref class="ny-celebration-canvas" />
            <div class=move || if pill_leaving.get() { "ny-celebration-pill leaving" } else { "ny-celebration-pill" }>
                <span class="ny-pill-beacon" />
                <span class="ny-pill-text">{move || greeting.get()}</span>
                <span class="ny-pill-year">{year}</span>
            </div>
        </div>
    }
}
