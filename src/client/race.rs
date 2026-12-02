//! La course miniature : cinq karts sur un circuit dessiné dans un `<canvas>`, avec
//! dérapages, étincelles, fumée, boîtes mystère qui tournent et un turbo à chaque appui.
//! Tout est calculé en Rust ; l'animation s'arrête quand la course n'est pas à l'écran.

use std::cell::{Cell, RefCell};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, IntersectionObserver,
    IntersectionObserverEntry,
};

use super::{all, document, on, reduced_motion, request_frame};

const W: f64 = 960.0;
const H: f64 = 600.0;
const SAMPLES: usize = 480;
const LAPS: u32 = 3;
const ROAD: f64 = 74.0;

struct Kart {
    color: &'static str,
    helmet: &'static str,
    /// Position sur le circuit, en tours (1.5 = mi-chemin du deuxième tour).
    s: f64,
    /// Vitesse de base, en tours par seconde.
    speed: f64,
    /// Décalage latéral sur la piste.
    lane: f64,
    phase: f64,
    player: bool,
}

struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    max: f64,
    size: f64,
    color: &'static str,
}

struct Race {
    points: Vec<(f64, f64)>,
    karts: Vec<Kart>,
    particles: Vec<Particle>,
    boxes: Vec<(f64, f64)>,
    boost: f64,
    shake: f64,
    time: f64,
    lap: u32,
    position: usize,
    seed: u32,
}

/// Le tracé : une boucle en forme de haricot.
fn track() -> Vec<(f64, f64)> {
    (0..SAMPLES)
        .map(|i| {
            let a = i as f64 / SAMPLES as f64 * TAU;
            let x = W / 2.0 + 360.0 * a.cos() * (1.0 + 0.12 * (2.0 * a).sin());
            let y =
                H / 2.0 + 205.0 * a.sin() * (1.0 + 0.16 * (3.0 * a).cos()) - 30.0 * (2.0 * a).cos();
            (x, y)
        })
        .collect()
}

impl Race {
    fn new() -> Race {
        let karts = [
            ("#ff2e88", "#ffd23f", 0.205, 0.0, true),
            ("#2fb8ff", "#ffffff", 0.2, -18.0, false),
            ("#ffd23f", "#2b2d42", 0.198, 18.0, false),
            ("#c6ff3d", "#1b1446", 0.196, -6.0, false),
            ("#9b5cff", "#4de8ff", 0.194, 10.0, false),
        ]
        .iter()
        .enumerate()
        .map(|(i, &(color, helmet, speed, lane, player))| Kart {
            color,
            helmet,
            s: -(i as f64) * 0.025,
            speed,
            lane,
            phase: i as f64 * 1.7,
            player,
        })
        .collect();
        Race {
            points: track(),
            karts,
            particles: Vec::new(),
            boxes: vec![(0.18, 0.0), (0.43, 0.0), (0.68, 0.0), (0.9, 0.0)],
            boost: 0.0,
            shake: 0.0,
            time: 0.0,
            lap: 1,
            position: 1,
            seed: 7,
        }
    }

    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        f64::from(self.seed % 10_000) / 10_000.0
    }

    /// Le point du circuit et sa direction pour une position `s` (en tours).
    fn at(&self, s: f64) -> (f64, f64, f64) {
        let f = s.rem_euclid(1.0) * SAMPLES as f64;
        let i = f.floor() as usize % SAMPLES;
        let j = (i + 1) % SAMPLES;
        let t = f - f.floor();
        let (x0, y0) = self.points[i];
        let (x1, y1) = self.points[j];
        let angle = (y1 - y0).atan2(x1 - x0);
        (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, angle)
    }

    /// La courbure (le virage) autour de `s` : l'écart d'angle sur un court tronçon.
    fn turn(&self, s: f64) -> f64 {
        let (_, _, a) = self.at(s - 0.01);
        let (_, _, b) = self.at(s + 0.01);
        let mut d = b - a;
        while d > PI {
            d -= TAU;
        }
        while d < -PI {
            d += TAU;
        }
        d
    }

    fn step(&mut self, dt: f64) {
        self.time += dt;
        self.boost = (self.boost - dt).max(0.0);
        self.shake = (self.shake - dt * 3.0).max(0.0);
        let boosting = self.boost > 0.0;
        for k in 0..self.karts.len() {
            let (s, base, player, phase) = {
                let kart = &self.karts[k];
                (kart.s, kart.speed, kart.player, kart.phase)
            };
            let turn = self.turn(s).abs();
            let wobble = 1.0 + 0.06 * (self.time * 0.9 + phase).sin();
            let mut speed = base * wobble * (1.0 - turn * 0.9);
            if player && boosting {
                speed *= 1.55;
            }
            self.karts[k].s += speed * dt;
            let s = self.karts[k].s;
            let (x, y, angle) = self.at(s);
            let lane = self.karts[k].lane;
            let (nx, ny) = (-(angle.sin()), angle.cos());
            let (x, y) = (x + nx * lane, y + ny * lane);
            // Les étincelles du dérapage dans les virages serrés, la fumée sinon.
            if turn > 0.06 && self.random() < 0.7 {
                let colors = ["#ffd23f", "#ff8a1f", "#2fe6ff"];
                let color = colors[(self.random() * 3.0) as usize % 3];
                let (r1, r2) = (self.random(), self.random());
                self.particles.push(Particle {
                    x: x - angle.cos() * 16.0,
                    y: y - angle.sin() * 16.0,
                    vx: (r1 - 0.5) * 140.0 - angle.cos() * 60.0,
                    vy: (r2 - 0.5) * 140.0 - angle.sin() * 60.0,
                    life: 0.0,
                    max: 0.35,
                    size: 2.5,
                    color,
                });
            } else if self.random() < 0.18 {
                let r = self.random();
                self.particles.push(Particle {
                    x: x - angle.cos() * 18.0,
                    y: y - angle.sin() * 18.0,
                    vx: -angle.cos() * 20.0,
                    vy: -angle.sin() * 20.0 - 10.0,
                    life: 0.0,
                    max: 0.7 + r * 0.4,
                    size: 6.0,
                    color: "rgba(255,255,255,.5)",
                });
            }
            if player && boosting {
                for _ in 0..3 {
                    let (r1, r2) = (self.random(), self.random());
                    self.particles.push(Particle {
                        x: x - angle.cos() * 20.0,
                        y: y - angle.sin() * 20.0,
                        vx: -angle.cos() * 160.0 + (r1 - 0.5) * 60.0,
                        vy: -angle.sin() * 160.0 + (r2 - 0.5) * 60.0,
                        life: 0.0,
                        max: 0.3,
                        size: 5.0,
                        color: if r1 > 0.5 { "#ff8a1f" } else { "#ffd23f" },
                    });
                }
            }
            // Une boîte mystère ramassée disparaît puis revient.
            for b in 0..self.boxes.len() {
                let (pos, gone) = self.boxes[b];
                if gone <= 0.0 && (s.rem_euclid(1.0) - pos).abs() < 0.004 && lane.abs() < 12.0 {
                    self.boxes[b].1 = 2.5;
                    let (bx, by, _) = self.at(pos);
                    for i in 0..14 {
                        let a = i as f64 / 14.0 * TAU;
                        self.particles.push(Particle {
                            x: bx,
                            y: by,
                            vx: a.cos() * 120.0,
                            vy: a.sin() * 120.0,
                            life: 0.0,
                            max: 0.5,
                            size: 3.5,
                            color: ["#ff2e88", "#ffd23f", "#2fe6ff", "#c6ff3d"][i % 4],
                        });
                    }
                }
            }
        }
        for b in &mut self.boxes {
            b.1 = (b.1 - dt).max(0.0);
        }
        for p in &mut self.particles {
            p.life += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vx *= 0.96;
            p.vy *= 0.96;
        }
        self.particles.retain(|p| p.life < p.max);
        if self.particles.len() > 600 {
            let extra = self.particles.len() - 600;
            self.particles.drain(..extra);
        }
        // Après trois tours, tout le monde repart : la course boucle.
        let leader = self.karts.iter().map(|k| k.s).fold(f64::MIN, f64::max);
        if leader >= f64::from(LAPS) {
            for (i, kart) in self.karts.iter_mut().enumerate() {
                kart.s = -(i as f64) * 0.025;
            }
        }
        let player = self.karts.iter().find(|k| k.player).map_or(0.0, |k| k.s);
        self.lap = (player.max(0.0).floor() as u32 + 1).min(LAPS);
        self.position = 1 + self
            .karts
            .iter()
            .filter(|k| !k.player && k.s > player)
            .count();
    }

    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();
        if self.shake > 0.0 {
            let a = self.shake * 6.0;
            let _ = ctx.translate((self.time * 90.0).sin() * a, (self.time * 70.0).cos() * a);
        }
        // L'herbe, à rayures.
        ctx.set_fill_style_str("#2bb35a");
        ctx.fill_rect(-20.0, -20.0, W + 40.0, H + 40.0);
        ctx.set_fill_style_str("#33c466");
        let mut x = -20.0;
        while x < W + 20.0 {
            ctx.fill_rect(x, -20.0, 40.0, H + 40.0);
            x += 80.0;
        }
        // Les arbres et le lac, au milieu.
        ctx.set_fill_style_str("#2fb8ff");
        ellipse(ctx, W / 2.0, H / 2.0, 120.0, 54.0);
        ctx.set_fill_style_str("rgba(255,255,255,.35)");
        ellipse(ctx, W / 2.0 - 30.0, H / 2.0 - 12.0, 40.0, 8.0);
        for &(tx, ty, r) in &[
            (60.0, 60.0, 26.0),
            (900.0, 70.0, 30.0),
            (70.0, 540.0, 28.0),
            (890.0, 530.0, 24.0),
            (480.0, 40.0, 20.0),
            (480.0, 565.0, 22.0),
            (330.0, 300.0, 18.0),
            (630.0, 300.0, 18.0),
        ] {
            let sway = (self.time * 1.5 + tx).sin() * 2.0;
            ctx.set_fill_style_str("rgba(0,0,0,.18)");
            ellipse(ctx, tx + 6.0, ty + 8.0, r, r * 0.8);
            ctx.set_fill_style_str("#1d8a44");
            circle(ctx, tx + sway, ty, r);
            ctx.set_fill_style_str("#27a653");
            circle(ctx, tx + sway - r * 0.3, ty - r * 0.3, r * 0.55);
        }
        // La piste : bordures rouges et blanches, asphalte, ligne centrale.
        self.path(ctx, 0.0);
        ctx.set_line_join("round");
        ctx.set_line_width(ROAD + 16.0);
        ctx.set_stroke_style_str("#ffffff");
        ctx.stroke();
        let dash = js_sys::Array::of2(&JsValue::from_f64(22.0), &JsValue::from_f64(22.0));
        let _ = ctx.set_line_dash(&dash);
        ctx.set_stroke_style_str("#ff3d3d");
        ctx.stroke();
        let _ = ctx.set_line_dash(&js_sys::Array::new());
        ctx.set_line_width(ROAD);
        ctx.set_stroke_style_str("#3a3357");
        ctx.stroke();
        let dash = js_sys::Array::of2(&JsValue::from_f64(18.0), &JsValue::from_f64(20.0));
        let _ = ctx.set_line_dash(&dash);
        ctx.set_line_dash_offset(-self.time * 40.0);
        ctx.set_line_width(3.0);
        ctx.set_stroke_style_str("rgba(255,255,255,.35)");
        ctx.stroke();
        let _ = ctx.set_line_dash(&js_sys::Array::new());
        // La ligne d'arrivée en damier.
        let (sx, sy, sa) = self.at(0.0);
        ctx.save();
        let _ = ctx.translate(sx, sy);
        let _ = ctx.rotate(sa);
        for row in 0..2 {
            for col in 0..8 {
                let white = (row + col) % 2 == 0;
                ctx.set_fill_style_str(if white { "#ffffff" } else { "#140a33" });
                ctx.fill_rect(
                    -8.0 + f64::from(row) * 8.0,
                    -ROAD / 2.0 + f64::from(col) * ROAD / 8.0,
                    8.0,
                    ROAD / 8.0,
                );
            }
        }
        ctx.restore();
        // Les plaques turbo.
        for pos in [0.3, 0.8] {
            let (bx, by, ba) = self.at(pos);
            ctx.save();
            let _ = ctx.translate(bx, by);
            let _ = ctx.rotate(ba);
            let glow = 0.6 + 0.4 * (self.time * 8.0).sin();
            ctx.set_global_alpha(glow);
            ctx.set_fill_style_str("#2fe6ff");
            for i in 0..3 {
                let o = f64::from(i) * 12.0 - 12.0;
                ctx.begin_path();
                ctx.move_to(o - 6.0, -14.0);
                ctx.line_to(o + 6.0, 0.0);
                ctx.line_to(o - 6.0, 14.0);
                ctx.line_to(o - 2.0, 0.0);
                ctx.close_path();
                ctx.fill();
            }
            ctx.restore();
        }
        // Les boîtes mystère.
        for &(pos, gone) in &self.boxes {
            if gone > 0.0 {
                continue;
            }
            let (bx, by, _) = self.at(pos);
            let bob = (self.time * 4.0 + pos * 10.0).sin() * 3.0;
            ctx.save();
            let _ = ctx.translate(bx, by + bob);
            let _ = ctx.rotate(self.time * 1.8 + pos * 6.0);
            ctx.set_fill_style_str("rgba(0,0,0,.25)");
            ctx.fill_rect(-11.0, -7.0, 24.0, 24.0);
            let hue = ((self.time * 120.0 + pos * 360.0) % 360.0).round();
            ctx.set_fill_style_str(&format!("hsl({hue} 95% 62%)"));
            ctx.fill_rect(-12.0, -12.0, 24.0, 24.0);
            ctx.set_fill_style_str("#ffffff");
            ctx.set_font("900 18px Nunito, sans-serif");
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            let _ = ctx.fill_text("?", 0.0, 1.0);
            ctx.restore();
        }
        // Les particules sous les karts.
        for p in &self.particles {
            let fade = 1.0 - p.life / p.max;
            ctx.set_global_alpha(fade.clamp(0.0, 1.0));
            ctx.set_fill_style_str(p.color);
            circle(ctx, p.x, p.y, p.size * (0.5 + fade * 0.5));
        }
        ctx.set_global_alpha(1.0);
        // Les karts, du dernier au premier.
        let mut order: Vec<&Kart> = self.karts.iter().collect();
        order.sort_by(|a, b| a.s.total_cmp(&b.s));
        for kart in order {
            self.draw_kart(ctx, kart);
        }
        ctx.restore();
    }

    fn path(&self, ctx: &CanvasRenderingContext2d, offset: f64) {
        ctx.begin_path();
        for (i, &(x, y)) in self.points.iter().enumerate() {
            let y = y + offset;
            if i == 0 {
                ctx.move_to(x, y);
            } else {
                ctx.line_to(x, y);
            }
        }
        ctx.close_path();
    }

    fn draw_kart(&self, ctx: &CanvasRenderingContext2d, kart: &Kart) {
        let (x, y, angle) = self.at(kart.s);
        let (nx, ny) = (-(angle.sin()), angle.cos());
        let (x, y) = (x + nx * kart.lane, y + ny * kart.lane);
        let drift = self.turn(kart.s) * 2.2;
        ctx.save();
        let _ = ctx.translate(x, y);
        let _ = ctx.rotate(angle + drift);
        // L'ombre.
        ctx.set_fill_style_str("rgba(0,0,0,.3)");
        ellipse(ctx, 2.0, 5.0, 20.0, 12.0);
        // Les roues.
        ctx.set_fill_style_str("#140a33");
        for &(wx, wy) in &[(-11.0, -11.0), (-11.0, 11.0), (11.0, -10.0), (11.0, 10.0)] {
            ctx.fill_rect(wx - 5.0, wy - 3.0, 10.0, 6.0);
        }
        // La carrosserie.
        ctx.set_fill_style_str(kart.color);
        ctx.begin_path();
        ctx.move_to(-17.0, -9.0);
        ctx.line_to(12.0, -8.0);
        ctx.line_to(20.0, 0.0);
        ctx.line_to(12.0, 8.0);
        ctx.line_to(-17.0, 9.0);
        ctx.close_path();
        ctx.fill();
        ctx.set_stroke_style_str("rgba(20,10,51,.6)");
        ctx.set_line_width(2.0);
        ctx.stroke();
        // Le casque.
        ctx.set_fill_style_str(kart.helmet);
        circle(ctx, -3.0, 0.0, 6.5);
        ctx.set_fill_style_str("#140a33");
        ctx.fill_rect(0.0, -3.0, 4.0, 6.0);
        if kart.player {
            // Un repère au-dessus du joueur.
            let _ = ctx.rotate(-(angle + drift));
            let hop = (self.time * 6.0).sin() * 3.0;
            ctx.set_fill_style_str("#ffffff");
            ctx.begin_path();
            ctx.move_to(-7.0, -34.0 + hop);
            ctx.line_to(7.0, -34.0 + hop);
            ctx.line_to(0.0, -25.0 + hop);
            ctx.close_path();
            ctx.fill();
        }
        ctx.restore();
    }
}

fn circle(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64) {
    ctx.begin_path();
    let _ = ctx.arc(x, y, r.max(0.1), 0.0, TAU);
    ctx.fill();
}

fn ellipse(ctx: &CanvasRenderingContext2d, x: f64, y: f64, rx: f64, ry: f64) {
    ctx.begin_path();
    let _ = ctx.ellipse(x, y, rx, ry, 0.0, 0.0, TAU);
    ctx.fill();
}

pub fn init() {
    let Some(canvas) = document()
        .get_element_by_id("race-canvas")
        .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
    else {
        return;
    };
    let Some(ctx) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return;
    };
    let race = Rc::new(RefCell::new(Race::new()));
    let frame = all(".race__frame").into_iter().next();
    if let Some(frame) = &frame {
        let _ = frame.class_list().add_1("is-live");
    }
    if reduced_motion() {
        let mut r = race.borrow_mut();
        r.step(0.5);
        r.draw(&ctx);
        return;
    }
    let lap_label = frame
        .as_ref()
        .and_then(|f| f.get_attribute("data-lap"))
        .unwrap_or_else(|| "Lap".into());
    let lap_el: Option<HtmlElement> = all(".race__lap").into_iter().next();
    let pos_el: Option<HtmlElement> = all(".race__pos").into_iter().next();

    // Un appui sur la piste : turbo !
    {
        let race = race.clone();
        let frame = frame.clone();
        on(&canvas, "pointerdown", move |_: web_sys::PointerEvent| {
            let mut r = race.borrow_mut();
            r.boost = 1.4;
            r.shake = 0.6;
            if let Some(frame) = &frame {
                let list = frame.class_list();
                let _ = list.remove_1("is-boost");
                let _ = frame.offset_width();
                let _ = list.add_1("is-boost");
            }
        });
    }

    // L'animation ne tourne que quand la course est visible.
    let visible = Rc::new(Cell::new(false));
    let running = Rc::new(Cell::new(false));
    let start = {
        let race = race.clone();
        let ctx = ctx.clone();
        let visible = visible.clone();
        let running = running.clone();
        move || {
            if running.replace(true) {
                return;
            }
            let race = race.clone();
            let visible = visible.clone();
            let running = running.clone();
            let ctx = ctx.clone();
            let last = Cell::new(None::<f64>);
            let shown = Cell::new((0u32, 0usize));
            let lap_el = lap_el.clone();
            let pos_el = pos_el.clone();
            let lap_label = lap_label.clone();
            request_frame(move |now| {
                if !visible.get() {
                    running.set(false);
                    return false;
                }
                let dt = last
                    .get()
                    .map_or(0.016, |l| ((now - l) / 1000.0).clamp(0.0, 0.05));
                last.set(Some(now));
                let mut r = race.borrow_mut();
                r.step(dt);
                r.draw(&ctx);
                if shown.get() != (r.lap, r.position) {
                    shown.set((r.lap, r.position));
                    if let Some(el) = &lap_el {
                        el.set_text_content(Some(&format!("{lap_label} {}/{LAPS}", r.lap)));
                    }
                    if let Some(el) = &pos_el {
                        el.set_text_content(Some(&format!("P{}", r.position)));
                    }
                }
                true
            });
        }
    };
    {
        let mut r = race.borrow_mut();
        r.step(0.016);
        r.draw(&ctx);
    }
    let callback = Closure::<dyn Fn(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for entry in entries.iter() {
            if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                visible.set(entry.is_intersecting());
                if entry.is_intersecting() {
                    start();
                }
            }
        }
    });
    if let Ok(io) = IntersectionObserver::new(callback.as_ref().unchecked_ref()) {
        io.observe(&canvas);
    }
    callback.forget();
}
