//! La course miniature, en 3D : cinq karts sur un circuit avec vibreurs, lac, arbres,
//! tribune, plaques turbo et boîtes mystère, filmés par une caméra qui suit le joueur.
//! Un appui déclenche un turbo. Tout est calculé en Rust et dessiné en WebGL 2 ;
//! l'animation s'arrête quand la course n'est pas à l'écran.

use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use paquets::scene::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use super::three::{banners, daylight, on_screen, props, renderer, sky_dome_tinted, tire_wall};
use super::{all, document, on, reduced_motion};
use crate::kart3d::{Builder, Kart, textures};
use crate::{roster, toon};

const SAMPLES: usize = 480;
const LAPS: u32 = 3;
/// La demi-largeur de la piste, en mètres.
const ROAD: f32 = 3.4;

/// Le tracé du circuit `circuit` (un des 50), en mètres.
fn track(circuit: usize) -> Vec<Vector3> {
    roster::layout(circuit, SAMPLES)
        .into_iter()
        .map(|(x, z)| Vector3::new(x, 0.0, z))
        .collect()
}

/// Mélange deux couleurs (`f` de 0 à 1 vers `b`).
fn mix(a: u32, b: u32, f: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xff) as f32, ((b >> s) & 0xff) as f32);
        ((x + (y - x) * f).round() as u32).min(255)
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

struct Racer {
    kart: Kart,
    /// La position sur le circuit, en tours.
    s: f32,
    /// La vitesse de base, en tours par seconde.
    speed: f32,
    lane: f32,
    phase: f32,
    player: bool,
    /// Le cap affiché, lissé (radians).
    yaw: f32,
}

struct Particle {
    mesh: ObjectId,
    pos: Vector3,
    vel: Vector3,
    life: f32,
    max: f32,
}

struct Race {
    circuit: usize,
    scene: Scene,
    points: Vec<Vector3>,
    racers: Vec<Racer>,
    particles: Vec<Particle>,
    next: usize,
    boxes: Vec<(ObjectId, f32, f32)>,
    pads: Vec<ObjectId>,
    camera: PerspectiveCamera,
    cam_pos: Vector3,
    boost: f32,
    time: f32,
    lap: u32,
    position: usize,
    seed: u32,
}

impl Race {
    fn new(circuit: usize) -> Race {
        let circuit = circuit % 50;
        let world = roster::CIRCUITS[circuit].world;
        let palette = roster::PALETTES[world];
        let mut scene = Scene::new();
        sky_dome_tinted(
            &mut scene,
            140.0,
            Vector3::new(-0.6, 0.12, -1.0),
            mix(0xffffff, palette.sky, 0.55),
        );
        daylight(&mut scene, Vector3::new(20.0, 40.0, 14.0), 14.0);
        let tex = textures();
        let points = track(circuit);

        // L'herbe, la piste, les vibreurs, la ligne centrale.
        let grass = scene.add(Mesh::new(
            BoxGeometry::new(160.0, 0.2, 120.0),
            MeshStandardMaterial::new()
                .color(if world == 2 { 0xa8c29a } else { palette.ground })
                .roughness(1.0)
                .emissive(if world == 7 { 0x404050 } else { 0x000000 })
                .map(
                    if world == 2 {
                        tex.grass.clone()
                    } else {
                        tex.grain.clone()
                    }
                    .repeat(60.0, 45.0),
                ),
        ));
        scene[grass].position.y = -0.1;
        scene[grass].receive_shadow = true;
        let mut road = Builder::new();
        road.ribbon(&points, -ROAD, ROAD, 0.01, |_| true);
        let id = scene.add(Mesh::new(
            road.build(),
            MeshStandardMaterial::new()
                .color(mix(0xffffff, palette.road, 0.55))
                .roughness(0.92)
                .map(tex.asphalt.clone().repeat(0.25, 0.25))
                .normal_map(tex.asphalt_normal.clone().repeat(0.25, 0.25))
                .normal_scale(0.8, 0.8),
        ));
        scene[id].receive_shadow = true;
        for (color, parity) in [(palette.curb, 0usize), (0xffffff, 1)] {
            let mut curb = Builder::new();
            for (a, b) in [(-ROAD - 0.7, -ROAD), (ROAD, ROAD + 0.7)] {
                curb.ribbon(&points, a, b, 0.04, |i| (i / 4) % 2 == parity);
            }
            let id = scene.add(Mesh::new(
                curb.build(),
                MeshStandardMaterial::new().color(color).roughness(0.6),
            ));
            scene[id].receive_shadow = true;
        }
        let mut line = Builder::new();
        line.ribbon(&points, -0.08, 0.08, 0.03, |i| (i / 3) % 2 == 0);
        scene.add(Mesh::new(
            line.build(),
            MeshBasicMaterial::new().color(0xe8e4ff),
        ));
        // La ligne d'arrivée en damier.
        for (color, parity) in [(0x140a33, 0usize), (0xffffff, 1)] {
            let mut checker = Builder::new();
            for tile in 0..8 {
                let from = -ROAD + tile as f32 * ROAD / 4.0;
                checker.ribbon(&points, from, from + ROAD / 4.0, 0.035, |i| {
                    i < 2 && (i + tile) % 2 == parity
                });
            }
            scene.add(Mesh::new(
                checker.build(),
                MeshStandardMaterial::new().color(color).roughness(0.7),
            ));
        }
        // Le portique de départ.
        let n0 = points[1] - points[SAMPLES - 1];
        let side = Vector3::new(-n0.z, 0.0, n0.x).normalize();
        let mut gate = Builder::new();
        for k in [-1.0f32, 1.0] {
            let foot = points[0] + side * (k * (ROAD + 1.0));
            gate.tube(foot, foot + Vector3::new(0.0, 4.2, 0.0), 0.18, 10);
        }
        gate.tube(
            points[0] + side * (-(ROAD + 1.0)) + Vector3::new(0.0, 4.2, 0.0),
            points[0] + side * (ROAD + 1.0) + Vector3::new(0.0, 4.2, 0.0),
            0.35,
            12,
        );
        let id = scene.add(Mesh::new(
            gate.build(),
            MeshStandardMaterial::new()
                .color(0xff2e88)
                .roughness(0.4)
                .emissive(0x3a0820),
        ));
        scene[id].cast_shadow = true;

        // Le lac au milieu, les arbres et la tribune.
        let lake = scene.add(Mesh::new(CylinderGeometry::new(8.0, 8.0, 0.05, 48), {
            let (water, glow) = [
                (0x2fd0e0, 0x000000),
                (0xff2e88, 0x5a0a30),
                (0x3a8ad0, 0x000000),
                (0xd6f0ff, 0x101820),
                (0x2fb8ff, 0x000000),
                (0x9b5cff, 0x2a0a50),
                (0x2a2a30, 0x000000),
                (0xffffff, 0x303038),
                (0x6a3a1a, 0x000000),
                (0xff5a1a, 0xc02a00),
            ][world];
            MeshStandardMaterial::new()
                .color(water)
                .emissive(glow)
                .roughness(0.15)
                .metalness(0.2)
        }));
        scene[lake].scale = Vector3::new(1.0, 1.0, 0.42);
        // Pas de lac si la piste passe trop près du centre.
        let lake_free = points
            .iter()
            .all(|p| (p.x / (8.0 + ROAD + 1.5)).powi(2) + (p.z / (3.4 + ROAD + 1.5)).powi(2) > 1.0);
        scene[lake].visible = lake_free;
        scene[lake].position.y = 0.02;
        let mut rng = 11u32;
        let mut random = move || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            (rng % 10_000) as f32 / 10_000.0
        };
        let mut spots = Vec::new();
        while spots.len() < 90 {
            let x = random() * 160.0 - 80.0;
            let z = random() * 120.0 - 60.0;
            let p = Vector3::new(x, 0.0, z);
            let near = points
                .iter()
                .step_by(4)
                .any(|q| (*q - p).length() < ROAD + 4.5);
            let in_lake = (x / 8.0).powi(2) + (z / 3.4).powi(2) < 1.3;
            if near || in_lake {
                continue;
            }
            let size = 3.5 + random() * 4.0;
            spots.push((p, size, random() < 0.6));
        }
        props(&mut scene, world, &spots, palette);
        // Des murs de pneus à l'extérieur des virages, des banderoles le long des droites.
        let mut wall = Vec::new();
        let mut boards = Vec::new();
        for i in (0..SAMPLES).step_by(2) {
            let a = points[(i + SAMPLES - 4) % SAMPLES];
            let b = points[i];
            let c = points[(i + 4) % SAMPLES];
            let bend = (b - a).normalize().cross((c - b).normalize()).y;
            let d = (c - a).normalize();
            let side = Vector3::new(-d.z, 0.0, d.x);
            // L'extérieur du virage est du côté opposé à la courbure.
            let out = if bend > 0.0 { side * -1.0 } else { side };
            if bend.abs() > 0.012 {
                wall.push(b + out * (ROAD + 2.2));
            } else if i % 24 == 0 {
                let yaw = -(d.z.atan2(d.x));
                boards.push((b + out * (ROAD + 3.0), yaw));
            }
        }
        tire_wall(&mut scene, &wall);
        banners(&mut scene, &boards);
        // La tribune, le long de la ligne droite de départ, et son public coloré.
        let stand_at = points[0] + side * (ROAD + 14.0);
        let mut stand = Builder::new();
        let mut crowd = Builder::new();
        for step in 0..4 {
            let c = stand_at
                + side * (step as f32 * 1.2)
                + Vector3::new(0.0, 0.4 + step as f32 * 0.8, 0.0);
            let along = (points[6] - points[0]).normalize();
            for k in -6..=6 {
                let at = c + along * (k as f32 * 1.4);
                stand.cuboid(at, Vector3::new(0.7, 0.4 + step as f32 * 0.4, 0.6), 0.0);
                crowd.sphere(
                    at + Vector3::new(0.0, 0.85 + step as f32 * 0.4, 0.0),
                    0.32,
                    Vector3::new(1.0, 1.0, 1.0),
                    6,
                );
            }
        }
        let id = scene.add(Mesh::new(
            stand.build(),
            MeshStandardMaterial::new().color(0x9a9aa8).roughness(0.8),
        ));
        scene[id].cast_shadow = true;
        scene.add(Mesh::new(
            crowd.build(),
            MeshStandardMaterial::new()
                .color(0xffd23f)
                .roughness(0.6)
                .emissive(0x2a2000),
        ));

        // Les plaques turbo.
        let at = |s: f32| {
            let i = (s.rem_euclid(1.0) * SAMPLES as f32) as usize % SAMPLES;
            let d = points[(i + 1) % SAMPLES] - points[i];
            (points[i], d.z.atan2(d.x))
        };
        let mut pads = Vec::new();
        for s in [0.3f32, 0.8] {
            let (p, a) = at(s);
            let pad = scene.add(Group::new());
            scene[pad].position = p + Vector3::new(0.0, 0.05, 0.0);
            scene[pad].rotation.y = -a;
            for k in 0..3 {
                let mut chevron = Builder::new();
                let x = k as f32 * 1.1 - 1.1;
                chevron.cuboid(
                    Vector3::new(x, 0.0, 0.6),
                    Vector3::new(0.5, 0.02, 0.12),
                    0.0,
                );
                chevron.cuboid(
                    Vector3::new(x, 0.0, -0.6),
                    Vector3::new(0.5, 0.02, 0.12),
                    0.0,
                );
                let id = scene.add_to(
                    pad,
                    Mesh::new(chevron.build(), MeshBasicMaterial::new().color(0x2fe6ff)),
                );
                scene[id].rotation.y = 0.0;
            }
            pads.push(pad);
        }
        // Les boîtes mystère, qui tournent au-dessus de la piste.
        let mut boxes = Vec::new();
        for s in [0.18f32, 0.43, 0.68, 0.9] {
            let (p, _) = at(s);
            let id = scene.add(Mesh::new(
                BoxGeometry::new(1.0, 1.0, 1.0),
                MeshStandardMaterial::new()
                    .color(0xff2e88)
                    .roughness(0.3)
                    .emissive(0x401030),
            ));
            scene[id].position = p + Vector3::new(0.0, 1.0, 0.0);
            scene[id].cast_shadow = true;
            boxes.push((id, s, 0.0));
        }

        // Les karts : le joueur et quatre rivaux, chacun avec son pilote.
        let racers = [
            (0.205, 0.0),
            (0.2, -1.6),
            (0.198, 1.6),
            (0.196, -0.6),
            (0.194, 0.9),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (speed, lane))| {
            let player = i == 0;
            let kart = toon::build(
                &mut scene,
                (circuit * 3 + i * 11) % 50,
                (circuit * 7 + i * 9) % 50,
                if player { 14 } else { 10 },
            );
            Racer {
                kart,
                s: -(i as f32) * 0.012,
                speed: speed * 125.0 / (roster::length(circuit) / 8.0),
                lane,
                phase: i as f32 * 1.7,
                player,
                yaw: 0.0,
            }
        })
        .collect();

        // Une réserve de particules (étincelles, fumée, confettis).
        let particles = (0..48)
            .map(|k| {
                let mesh = scene.add(Mesh::new(
                    SphereGeometry::new(0.12, 6, 4),
                    MeshBasicMaterial::new().color(match k % 3 {
                        0 => 0xffd23f,
                        1 => 0xff8a1f,
                        _ => 0x2fe6ff,
                    }),
                ));
                scene[mesh].visible = false;
                Particle {
                    mesh,
                    pos: Vector3::ZERO,
                    vel: Vector3::ZERO,
                    life: 1.0,
                    max: 1.0,
                }
            })
            .collect();

        Race {
            circuit,
            scene,
            points,
            racers,
            particles,
            next: 0,
            boxes,
            pads,
            camera: PerspectiveCamera::new(52.0, 0.0, 0.05, 300.0),
            cam_pos: Vector3::new(0.0, 30.0, 40.0),
            boost: 0.0,
            time: 0.0,
            lap: 1,
            position: 1,
            seed: 7,
        }
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % 10_000) as f32 / 10_000.0
    }

    /// Le point du circuit et sa direction pour une position `s` (en tours).
    fn at(&self, s: f32) -> (Vector3, f32) {
        let f = s.rem_euclid(1.0) * SAMPLES as f32;
        let i = f.floor() as usize % SAMPLES;
        let j = (i + 1) % SAMPLES;
        let t = f - f.floor();
        let (a, b) = (self.points[i], self.points[j]);
        let d = b - a;
        (a.lerp(b, t), d.z.atan2(d.x))
    }

    /// Le virage autour de `s` : l'écart de cap sur un court tronçon.
    fn turn(&self, s: f32) -> f32 {
        let (_, a) = self.at(s - 0.01);
        let (_, b) = self.at(s + 0.01);
        let mut d = b - a;
        while d > PI {
            d -= TAU;
        }
        while d < -PI {
            d += TAU;
        }
        d
    }

    fn emit(&mut self, pos: Vector3, vel: Vector3, life: f32) {
        let k = self.next % self.particles.len();
        self.next += 1;
        let p = &mut self.particles[k];
        p.pos = pos;
        p.vel = vel;
        p.life = 0.0;
        p.max = life;
    }

    fn step(&mut self, dt: f32) {
        self.time += dt;
        self.boost = (self.boost - dt).max(0.0);
        let t = self.time;
        for k in 0..self.racers.len() {
            let (s, base, player, phase, lane) = {
                let r = &self.racers[k];
                (r.s, r.speed, r.player, r.phase, r.lane)
            };
            let turn = self.turn(s).abs();
            let wobble = 1.0 + 0.06 * (t * 0.9 + phase).sin();
            let mut speed = base * wobble * (1.0 - turn * 0.9);
            if player && self.boost > 0.0 {
                speed *= 1.55;
            }
            self.racers[k].s += speed * dt;
            let s = self.racers[k].s;
            let (p, a) = self.at(s);
            let side = Vector3::new(-a.sin(), 0.0, a.cos());
            let pos = p + side * lane;
            let heading = Vector3::new(a.cos(), 0.0, a.sin());
            // Le cap visible dérape un peu dans les virages.
            let drift = self.turn(s) * 2.4;
            let target = -a - drift;
            let mut dy = target - self.racers[k].yaw;
            while dy > PI {
                dy -= TAU;
            }
            while dy < -PI {
                dy += TAU;
            }
            self.racers[k].yaw += dy * (dt * 8.0).min(1.0);
            let racer = &self.racers[k];
            let (root, body, driver) = (racer.kart.root, racer.kart.body, racer.kart.driver);
            let yaw = racer.yaw;
            self.scene[root].position = pos;
            self.scene[root].rotation.y = yaw;
            self.scene[body].position.y = (t * 24.0 + phase).sin() * 0.012;
            self.scene[body].rotation.x = drift * 0.15;
            self.scene[driver].rotation.x = drift * 0.2;
            racer.kart.spin(&mut self.scene, s * 1100.0);
            racer.kart.steer(&mut self.scene, drift.clamp(-0.5, 0.5));
            let boosting = player && self.boost > 0.0;
            racer.kart.set_fx_visible(&mut self.scene, boosting);
            racer.kart.animate_fx(&mut self.scene, t);
            // Les étincelles du dérapage.
            if turn > 0.06 && self.random() < 0.5 {
                let (r1, r2) = (self.random(), self.random());
                let back = pos - heading * 0.9 + Vector3::new(0.0, 0.15, 0.0);
                self.emit(
                    back + side * ((r1 - 0.5) * 1.2),
                    Vector3::new((r1 - 0.5) * 3.0, 2.0 + r2 * 2.0, (r2 - 0.5) * 3.0)
                        - heading * 4.0,
                    0.45,
                );
            }
            if boosting {
                let r = self.random();
                self.emit(
                    pos - heading * 1.2 + Vector3::new(0.0, 0.5, 0.0),
                    heading * -8.0 + Vector3::new(0.0, r * 2.0, 0.0),
                    0.3,
                );
            }
            // Une boîte mystère ramassée éclate puis revient.
            for b in 0..self.boxes.len() {
                let (id, bs, gone) = self.boxes[b];
                if gone <= 0.0 && (s.rem_euclid(1.0) - bs).abs() < 0.003 && lane.abs() < 1.2 {
                    self.boxes[b].2 = 2.5;
                    self.scene[id].visible = false;
                    let center = self.scene[id].position;
                    for i in 0..12 {
                        let a = i as f32 / 12.0 * TAU;
                        self.emit(center, Vector3::new(a.cos() * 6.0, 4.0, a.sin() * 6.0), 0.6);
                    }
                }
            }
        }
        for b in &mut self.boxes {
            b.2 = (b.2 - dt).max(0.0);
        }
        for (k, &(id, _, gone)) in self.boxes.iter().enumerate() {
            let o = &mut self.scene[id];
            o.visible = gone <= 0.0;
            o.rotation.y = t * 1.8 + k as f32;
            o.rotation.x = t * 1.2;
            o.position.y = 1.1 + (t * 3.0 + k as f32).sin() * 0.2;
            let hue = (t * 0.25 + k as f32 * 0.25).fract();
            if let Some(mesh) = o.mesh_mut() {
                mesh.material.surface_mut().color = Color::hex(hsl(hue));
            }
        }
        for &pad in &self.pads {
            let glow = 0.6 + 0.4 * (t * 8.0).sin();
            self.scene[pad].scale = Vector3::new(1.0, 1.0, 0.85 + glow * 0.15);
        }
        for p in &mut self.particles {
            p.life += dt;
            let alive = p.life < p.max;
            p.vel += Vector3::new(0.0, -9.0 * dt, 0.0);
            p.pos += p.vel * dt;
            let o = &mut self.scene[p.mesh];
            o.visible = alive;
            if alive {
                o.position = p.pos;
                let s = 1.0 - p.life / p.max;
                o.scale = Vector3::new(s, s, s);
            }
        }
        // Après trois tours, tout le monde repart : la course boucle.
        let leader = self.racers.iter().map(|r| r.s).fold(f32::MIN, f32::max);
        if leader >= LAPS as f32 {
            for (i, r) in self.racers.iter_mut().enumerate() {
                r.s = -(i as f32) * 0.012;
            }
        }
        let player = self.racers.iter().find(|r| r.player).map_or(0.0, |r| r.s);
        self.lap = (player.max(0.0).floor() as u32 + 1).min(LAPS);
        self.position = 1 + self
            .racers
            .iter()
            .filter(|r| !r.player && r.s > player)
            .count();

        // La caméra suit le joueur, derrière et au-dessus.
        if let Some(r) = self.racers.iter().find(|r| r.player) {
            let (p, a) = self.at(r.s);
            let side = Vector3::new(-a.sin(), 0.0, a.cos());
            let at = p + side * r.lane;
            let heading = Vector3::new(a.cos(), 0.0, a.sin());
            let wanted = at - heading * 4.6 + Vector3::new(0.0, 1.7, 0.0);
            self.cam_pos = self.cam_pos.lerp(wanted, (dt * 7.0).min(1.0));
            self.camera.position = self.cam_pos;
            self.camera
                .look_at(at + heading * 3.0 + Vector3::new(0.0, 0.8, 0.0));
            self.camera.fov = 58.0
                + if self.boost > 0.0 {
                    10.0 * (self.boost / 1.4).min(1.0)
                } else {
                    0.0
                };
        }
    }
}

/// Une teinte vive, de 0 à 1, en couleur hexadécimale.
fn hsl(h: f32) -> u32 {
    // Saturation 0,9, luminosité 0,6.
    let (s, l) = (0.9f32, 0.6f32);
    let a = s * l.min(1.0 - l);
    let f = |n: f32| {
        let k = (n + h * 12.0) % 12.0;
        let c = l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (c.clamp(0.0, 1.0) * 255.0) as u32
    };
    (f(0.0) << 16) | (f(8.0) << 8) | f(4.0)
}

pub fn init() {
    let Some(canvas) = document()
        .get_element_by_id("race-canvas")
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let Some(mut renderer) = renderer(&canvas) else {
        return;
    };
    let frame = all(".race__frame").into_iter().next();
    if let Some(frame) = &frame {
        let _ = frame.class_list().add_1("is-live");
    }
    let chosen = |frame: &Option<HtmlElement>| {
        frame
            .as_ref()
            .and_then(|f| f.get_attribute("data-circuit"))
            .and_then(|c| c.parse::<usize>().ok())
            .unwrap_or(0)
    };
    let race = Rc::new(RefCell::new(Race::new(chosen(&frame))));
    let name_el = all(".race__name").into_iter().next();
    let lap_label = frame
        .as_ref()
        .and_then(|f| f.get_attribute("data-lap"))
        .unwrap_or_else(|| "Lap".into());
    let lap_el = all(".race__lap").into_iter().next();
    let pos_el = all(".race__pos").into_iter().next();

    // Un appui sur la piste : turbo !
    {
        let race = race.clone();
        let frame = frame.clone();
        on(&canvas, "pointerdown", move |_: web_sys::PointerEvent| {
            race.borrow_mut().boost = 1.4;
            if let Some(frame) = &frame {
                let list = frame.class_list();
                let _ = list.remove_1("is-boost");
                let _ = frame.offset_width();
                let _ = list.add_1("is-boost");
            }
        });
    }

    let visible = on_screen(&canvas);
    let still = reduced_motion();
    let mut last = None::<f64>;
    let mut shown = (0u32, 0usize);
    {
        let mut r = race.borrow_mut();
        r.step(0.016);
    }
    let looping = animation_loop(move |now| {
        if !visible.get() {
            last = None;
            return;
        }
        let dt = last.map_or(0.016, |l| ((now - l) / 1000.0).clamp(0.0, 0.05)) as f32;
        last = Some(now);
        // Un autre circuit a été choisi : la course recommence dessus.
        let wanted = chosen(&frame);
        if race.borrow().circuit != wanted {
            *race.borrow_mut() = Race::new(wanted);
            race.borrow_mut().step(0.016);
            if let Some(el) = &name_el {
                el.set_text_content(Some(roster::CIRCUITS[wanted].name));
            }
            shown = (0, 0);
        }
        let mut r = race.borrow_mut();
        if !still {
            r.step(dt);
        }
        let Race { scene, camera, .. } = &mut *r;
        renderer.render(scene, camera);
        if shown != (r.lap, r.position) {
            shown = (r.lap, r.position);
            if let Some(el) = &lap_el {
                el.set_text_content(Some(&format!("{lap_label} {}/{LAPS}", r.lap)));
            }
            if let Some(el) = &pos_el {
                el.set_text_content(Some(&format!("P{}", r.position)));
            }
        }
    });
    std::mem::forget(looping);
}

/// Fait rouler la course sur le circuit `index` et l'amène à l'écran.
pub fn select(index: usize) {
    if let Some(frame) = all(".race__frame").into_iter().next() {
        let _ = frame.set_attribute("data-circuit", &index.to_string());
        frame.scroll_into_view();
    }
}
