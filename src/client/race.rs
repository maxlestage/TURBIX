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

const SAMPLES: usize = 1200;
const LAPS: u32 = 3;
use roster::ROAD;
/// La demi-largeur du passage secret.
const LANE: f32 = ROAD * 0.8;

fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Le tracé du circuit `circuit` (un des 50), en mètres, avec le dos d'âne du pont.
fn track(circuit: usize) -> Vec<Vector3> {
    roster::layout(circuit, SAMPLES)
        .into_iter()
        .enumerate()
        .map(|(i, (x, z))| v(x, roster::height(circuit, i as f32 / SAMPLES as f32), z))
        .collect()
}

/// Le sol vallonné autour de la piste : il suit le relief de la piste et s'aplatit
/// au loin. Sous la piste, il reste un peu en dessous pour ne pas la traverser.
struct Terrain {
    /// Des points de la piste (x, relief, z), sans le dos d'âne du pont.
    pts: Vec<Vector3>,
    lo: (f32, f32),
    hi: (f32, f32),
}

impl Terrain {
    fn new(circuit: usize) -> Terrain {
        let pts: Vec<Vector3> = roster::layout(circuit, 240)
            .into_iter()
            .enumerate()
            .map(|(i, (x, z))| v(x, roster::elevation(circuit, i as f32 / 240.0), z))
            .collect();
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for p in &pts {
            lo = (lo.0.min(p.x), lo.1.min(p.z));
            hi = (hi.0.max(p.x), hi.1.max(p.z));
        }
        Terrain { pts, lo, hi }
    }

    /// La hauteur du sol en `(x, z)`.
    fn height(&self, x: f32, z: f32) -> f32 {
        let (mut sum, mut weight, mut near) = (0.0, 0.0, f32::MAX);
        for p in &self.pts {
            let d2 = (p.x - x).powi(2) + (p.z - z).powi(2);
            let w = 1.0 / (d2 + 4.0).powi(2);
            sum += w * p.y;
            weight += w;
            near = near.min(d2);
        }
        let near = near.sqrt();
        let smooth = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let fade = 1.0 - smooth((near - ROAD - 3.0) / 45.0);
        let under = 0.14 * (1.0 - smooth((near - ROAD - 0.8) / 3.0));
        sum / weight.max(1e-9) * fade - under
    }

    fn at(&self, x: f32, z: f32) -> Vector3 {
        v(x, self.height(x, z), z)
    }

    /// La demi-étendue du décor, autour de l'origine.
    fn reach(&self) -> f32 {
        self.lo
            .0
            .abs()
            .max(self.hi.0)
            .max(self.lo.1.abs())
            .max(self.hi.1)
    }
}

/// Le passage secret, prêt pour la course : ses points, leurs distances cumulées, et
/// les fractions de tour où il quitte et rejoint la piste.
struct Shortcut {
    path: Vec<Vector3>,
    along: Vec<f32>,
    from: f32,
    to: f32,
}

impl Shortcut {
    fn new(circuit: usize, ground: &Terrain) -> Shortcut {
        let sec = roster::secret(circuit);
        let path: Vec<Vector3> = sec.path.iter().map(|&(x, z)| ground.at(x, z)).collect();
        let mut along = vec![0.0];
        for w in path.windows(2) {
            along.push(along.last().copied().unwrap_or(0.0) + (w[1] - w[0]).length());
        }
        Shortcut {
            path,
            along,
            from: sec.from,
            to: sec.to,
        }
    }

    fn length(&self) -> f32 {
        self.along.last().copied().unwrap_or(1.0)
    }

    /// Le point et le cap à `d` mètres du début.
    fn at(&self, d: f32) -> (Vector3, f32) {
        let d = d.clamp(0.0, self.length());
        let k = self
            .along
            .partition_point(|&a| a <= d)
            .clamp(1, self.path.len() - 1);
        let (a, b) = (self.path[k - 1], self.path[k]);
        let t = (d - self.along[k - 1]) / (self.along[k] - self.along[k - 1]).max(1e-4);
        let dir = b - a;
        (a.lerp(b, t), dir.z.atan2(dir.x))
    }
}

/// La couleur de l'eau (et sa lueur) de chaque monde.
const WATER: [(u32, u32); 10] = [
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
];

/// Ajoute un objet et son contour de dessin animé.
/// Renvoie l'objet et le groupe de son contour.
fn inked(
    scene: &mut Scene,
    b: &Builder,
    material: impl Into<Material>,
    thick: f32,
) -> (ObjectId, ObjectId) {
    let id = scene.add(Mesh::new(b.build(), material));
    scene[id].cast_shadow = true;
    let group = scene.add(Group::new());
    toon::ink(scene, group, b, thick);
    (id, group)
}

/// La colline du passage secret : ses bosses, son tunnel, et les contours à cacher
/// quand la caméra passe dedans.
struct Hill {
    bumps: Vec<(Vector3, f32)>,
    tube: Vec<Vector3>,
    radius: f32,
    hulls: Vec<ObjectId>,
}

impl Hill {
    fn contains(&self, p: Vector3) -> bool {
        self.tube
            .iter()
            .any(|q| (*q - p).length() < self.radius + 1.0)
            || self.bumps.iter().any(|&(c, r)| (c - p).length() < r + 0.5)
    }
}

fn standard(color: u32, roughness: f32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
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
    /// Les mètres parcourus dans le passage secret, s'il y est.
    detour: Option<f32>,
    /// L'inclinaison affichée, lissée (radians).
    pitch: f32,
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
    shortcut: Shortcut,
    hill: Hill,
    /// La longueur réelle du tracé 3D, en mètres.
    track_len: f32,
    /// Vrai quand le joueur vient d'entrer dans le passage secret.
    found: bool,
}

impl Race {
    fn new(circuit: usize) -> Race {
        let circuit = circuit % 50;
        let world = roster::CIRCUITS[circuit].world;
        let palette = roster::PALETTES[world];
        let mut scene = Scene::new();
        let ground = Terrain::new(circuit);
        let reach = ground.reach();
        sky_dome_tinted(
            &mut scene,
            reach + 330.0,
            Vector3::new(-0.6, 0.12, -1.0),
            mix(0xffffff, palette.sky, 0.55),
        );
        daylight(&mut scene, Vector3::new(20.0, 40.0, 14.0), 14.0);
        let tex = textures();
        let points = track(circuit);

        // L'herbe, la piste, les vibreurs, la ligne centrale.
        let grass_material = |repeat: f32| {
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
                    .repeat(repeat, repeat),
                )
        };
        // Le sol vallonné autour de la piste (cases de 3 m), qui retombe au bord.
        let (cell, margin) = (3.0, 60.0);
        let (x0, z0) = (ground.lo.0 - margin, ground.lo.1 - margin);
        let cols = ((ground.hi.0 - ground.lo.0 + 2.0 * margin) / cell).ceil() as usize;
        let rows = ((ground.hi.1 - ground.lo.1 + 2.0 * margin) / cell).ceil() as usize;
        let (x1, z1) = (x0 + cols as f32 * cell, z0 + rows as f32 * cell);
        let mut hills = Builder::new();
        hills.heightfield((x0, z0), (cols, rows), cell, |x, z| {
            let edge = (x - x0).min(x1 - x).min(z - z0).min(z1 - z);
            let h = ground.height(x, z);
            if edge < 9.0 {
                h * (edge / 9.0) - 0.3 * (1.0 - edge / 9.0)
            } else {
                h
            }
        });
        let id = scene.add(Mesh::new(hills.build(), grass_material(0.37)));
        scene[id].receive_shadow = true;
        // Plus loin, une grande plaine.
        let grass = scene.add(Mesh::new(
            BoxGeometry::new(reach * 2.0 + 600.0, 0.2, reach * 2.0 + 600.0),
            grass_material((reach * 2.0 + 600.0) / 2.7),
        ));
        scene[grass].position.y = -0.4;
        scene[grass].receive_shadow = true;
        let mut road = Builder::new();
        road.ribbon(&points, -ROAD, ROAD, 0.05, |_| true);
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
                curb.ribbon(&points, a, b, 0.08, |i| (i / 4) % 2 == parity);
            }
            let id = scene.add(Mesh::new(
                curb.build(),
                MeshStandardMaterial::new().color(color).roughness(0.6),
            ));
            scene[id].receive_shadow = true;
        }
        let mut line = Builder::new();
        line.ribbon(&points, -0.08, 0.08, 0.075, |i| (i / 3) % 2 == 0);
        scene.add(Mesh::new(
            line.build(),
            MeshBasicMaterial::new().color(0xe8e4ff),
        ));
        // La ligne d'arrivée en damier.
        for (color, parity) in [(0x140a33, 0usize), (0xffffff, 1)] {
            let mut checker = Builder::new();
            for tile in 0..8 {
                let from = -ROAD + tile as f32 * ROAD / 4.0;
                checker.ribbon(&points, from, from + ROAD / 4.0, 0.08, |i| {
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
        let shortcut = Shortcut::new(circuit, &ground);
        let lake = scene.add(Mesh::new(CylinderGeometry::new(8.0, 8.0, 0.05, 48), {
            let (water, glow) = WATER[world];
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
            .chain(&shortcut.path)
            .all(|p| (p.x / (8.0 + ROAD + 1.5)).powi(2) + (p.z / (3.4 + ROAD + 1.5)).powi(2) > 1.0);
        let lake_free = lake_free && ground.height(0.0, 0.0).abs() < 0.3;
        scene[lake].visible = lake_free;
        scene[lake].position.y = ground.height(0.0, 0.0) + 0.04;
        let mut rng = 11u32;
        let mut random = move || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            (rng % 10_000) as f32 / 10_000.0
        };
        let bridge = bridge(&mut scene, circuit, &points, &shortcut, &ground, palette);
        let mound = secret_passage(&mut scene, world, &points, &shortcut, palette);
        landmarks(&mut scene, world, palette, reach);
        let flat = |q: &Vector3| v(q.x, 0.0, q.z);
        let free = |p: Vector3, road: f32| {
            let p = flat(&p);
            !(points
                .iter()
                .step_by(6)
                .any(|q| (flat(q) - p).length() < ROAD + road)
                || shortcut
                    .path
                    .iter()
                    .step_by(2)
                    .any(|q| (flat(q) - p).length() < LANE + 4.0)
                || mound
                    .bumps
                    .iter()
                    .any(|&(c, r)| (flat(&c) - p).length() < r + 2.0)
                || bridge.river.iter().any(|q| (flat(q) - p).length() < 5.0)
                || (lake_free && (p.x / 8.0).powi(2) + (p.z / 3.4).powi(2) < 1.3))
        };
        let mut spots = Vec::new();
        // Une haie de décor le long de la piste, des deux côtés, avec des trous.
        for i in (0..SAMPLES).step_by(SAMPLES / 90) {
            let (p, q) = (points[i], points[(i + 3) % SAMPLES]);
            let d = (q - p).normalize();
            let side = v(-d.z, 0.0, d.x);
            for e in [-1.0f32, 1.0] {
                if random() < 0.35 {
                    continue;
                }
                let at = flat(&p) + side * (e * (ROAD + 6.0 + random() * 5.0));
                if free(at, 5.5) {
                    let size = 2.6 + random() * 2.2;
                    spots.push((ground.at(at.x, at.z), size, random() < 0.6));
                }
            }
        }
        // Et un peu partout, jusqu'à l'horizon.
        let mut tries = 0;
        let span = reach + 50.0;
        while spots.len() < 260 && tries < 6000 {
            tries += 1;
            let x = (random() * 2.0 - 1.0) * span;
            let z = (random() * 2.0 - 1.0) * span * 0.8;
            if !free(v(x, 0.0, z), 4.5) {
                continue;
            }
            let size = 3.5 + random() * 4.5;
            spots.push((ground.at(x, z), size, random() < 0.6));
        }
        props(&mut scene, world, &spots, palette);
        // Des murs de pneus à l'extérieur des virages, des banderoles le long des droites.
        let mut wall = Vec::new();
        let mut boards = Vec::new();
        let mut chevrons = Vec::new();
        for i in (0..SAMPLES).step_by(3) {
            let a = points[(i + SAMPLES - 8) % SAMPLES];
            let b = points[i];
            let c = points[(i + 8) % SAMPLES];
            let bend = (b - a).normalize().cross((c - b).normalize()).y;
            let d = (c - a).normalize();
            let side = Vector3::new(-d.z, 0.0, d.x);
            // L'extérieur du virage est du côté opposé à la courbure.
            let out = if bend > 0.0 { side * -1.0 } else { side };
            let spot = b + out * (ROAD + 2.2);
            let blocks = shortcut
                .path
                .iter()
                .any(|q| (flat(&spot) - flat(q)).length() < LANE + 2.5);
            if bridge.span.contains(&i) || blocks {
                continue;
            }
            if bend.abs() > 0.03 {
                wall.push(b + out * (ROAD + 2.2));
                if i % 15 == 0 {
                    chevrons.push((b + out * (ROAD + 3.6), -(d.z.atan2(d.x)), bend > 0.0));
                }
            } else if i % 60 == 0 {
                let yaw = -(d.z.atan2(d.x));
                boards.push((b + out * (ROAD + 3.0), yaw));
            }
        }
        tire_wall(&mut scene, &wall);
        banners(&mut scene, &boards);
        chevron_boards(&mut scene, &chevrons);
        bunting(&mut scene, &points, &shortcut, &bridge);
        // La tribune, le long de la ligne droite de départ, du côté où elle a la place,
        // et son public coloré.
        let along = (points[8] - points[0]).normalize();
        let along = v(along.x, 0.0, along.z).normalize();
        let flat = |q: Vector3| v(q.x, 0.0, q.z);
        let fits = |dir: Vector3| {
            (0..=6).all(|step| {
                (-4..=4).all(|k| {
                    let q = flat(points[0])
                        + dir * (ROAD + 9.0 + step as f32)
                        + along * (k as f32 * 2.5);
                    points
                        .iter()
                        .step_by(2)
                        .all(|p| (flat(*p) - q).length() > ROAD + 2.0)
                        && shortcut.path.iter().all(|p| (*p - q).length() > LANE + 2.0)
                        && mound.bumps.iter().all(|&(c, r)| (c - q).length() > r + 1.0)
                })
            })
        };
        if let Some(dir) = [side * -1.0, side].into_iter().find(|&d| fits(d)) {
            let base = flat(points[0]) + dir * (ROAD + 10.0);
            let mut stand = Builder::new();
            let mut crowd = [
                Builder::new(),
                Builder::new(),
                Builder::new(),
                Builder::new(),
            ];
            for step in 0..4 {
                let h = 0.45 + step as f32 * 0.55;
                let c = base + dir * (step as f32 * 1.3) + v(0.0, h, 0.0);
                stand.sweep_flat(
                    &[c - along * 10.0, c + along * 10.0],
                    &[(h, 0.66), (h, 0.66)],
                    10.0,
                    8,
                );
                for k in -9..=9 {
                    let at = c + along * (k as f32 * 1.0 + (step % 2) as f32 * 0.5);
                    crowd[(k + step * 3i32).rem_euclid(4) as usize].sphere(
                        at + v(0.0, h + 0.35, 0.0),
                        0.3,
                        v(1.0, 1.1, 1.0),
                        8,
                    );
                }
            }
            // Le toit rayé, sur ses poteaux.
            let top = base + dir * 2.0 + v(0.0, 5.2, 0.0);
            for k in [-10.0f32, 0.0, 10.0] {
                let foot = base + dir * 4.6 + along * k;
                stand.tube(foot, foot + v(0.0, 5.6, 0.0), 0.16, 8);
            }
            inked(&mut scene, &stand, standard(0xe8e4f4, 0.7), 0.05);
            let mut roof = Builder::new();
            roof.sweep_flat(
                &[top - along * 10.5, top + along * 10.5],
                &[(0.12, 3.2), (0.12, 3.2)],
                6.0,
                8,
            );
            inked(&mut scene, &roof, standard(palette.curb, 0.5), 0.05);
            for (b, color) in crowd.iter().zip([0xffd23f, 0xff2e88, 0x2fe6ff, 0x9b5cff]) {
                scene.add(Mesh::new(
                    b.build(),
                    standard(color, 0.6).emissive(mix(color, 0, 0.85)),
                ));
            }
        }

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
            scene[pad].position = p + Vector3::new(0.0, 0.1, 0.0);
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
                BoxGeometry::new(1.1, 1.1, 1.1),
                MeshStandardMaterial::new()
                    .color(0xffffff)
                    .roughness(0.25)
                    .metalness(0.1)
                    .emissive(0x202028)
                    .map(tex.mystery.clone()),
            ));
            scene[id].position = p + Vector3::new(0.0, 1.2, 0.0);
            scene[id].cast_shadow = true;
            boxes.push((id, s, 0.0));
        }

        let track_len: f32 = (0..SAMPLES)
            .map(|i| (points[(i + 1) % SAMPLES] - points[i]).length())
            .sum();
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
                speed: speed * 125.0 / track_len,
                lane,
                phase: i as f32 * 1.7,
                player,
                yaw: 0.0,
                detour: None,
                pitch: 0.0,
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
            camera: PerspectiveCamera::new(52.0, 0.0, 0.25, reach * 2.0 + 700.0),
            cam_pos: Vector3::new(0.0, 30.0, 40.0),
            boost: 0.0,
            time: 0.0,
            lap: 1,
            position: 1,
            seed: 7,
            shortcut,
            hill: mound,
            track_len,
            found: false,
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

    /// La position (avec le décalage de file) et le cap du kart `k`, sur la piste ou dans
    /// le passage secret.
    fn place(&self, k: usize) -> (Vector3, f32) {
        let r = &self.racers[k];
        let (p, a, lane) = match r.detour {
            Some(d) => {
                let (p, a) = self.shortcut.at(d);
                (p, a, r.lane * 0.45)
            }
            None => {
                let (p, a) = self.at(r.s);
                (p, a, r.lane)
            }
        };
        (p + Vector3::new(-a.sin(), 0.0, a.cos()) * lane, a)
    }

    /// La pente sous le kart `k` (radians, positive quand ça monte).
    fn slope(&self, k: usize) -> f32 {
        let r = &self.racers[k];
        let (a, b, run) = match r.detour {
            Some(d) => (
                self.shortcut.at(d - 1.5).0,
                self.shortcut.at(d + 1.5).0,
                3.0,
            ),
            None => {
                let ds = 1.5 / self.track_len;
                (self.at(r.s - ds).0, self.at(r.s + ds).0, 3.0)
            }
        };
        (b.y - a.y).atan2(run)
    }

    /// Le virage que prend le kart `k`.
    fn bend(&self, k: usize) -> f32 {
        let r = &self.racers[k];
        match r.detour {
            Some(d) => {
                let (_, a) = self.shortcut.at(d - 2.0);
                let (_, b) = self.shortcut.at(d + 2.0);
                let mut d = b - a;
                while d > PI {
                    d -= TAU;
                }
                while d < -PI {
                    d += TAU;
                }
                d * 0.5
            }
            None => self.turn(r.s),
        }
    }

    /// Le virage autour de `s` : l'écart de cap sur un court tronçon.
    fn turn(&self, s: f32) -> f32 {
        // Sur environ 7 m, quelle que soit la longueur du circuit.
        let ds = 3.5 / self.track_len;
        let (_, a) = self.at(s - ds);
        let (_, b) = self.at(s + ds);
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
            let (_, base, player, phase, lane) = {
                let r = &self.racers[k];
                (r.s, r.speed, r.player, r.phase, r.lane)
            };
            let turn = self.bend(k).abs();
            let wobble = 1.0 + 0.06 * (t * 0.9 + phase).sin();
            let mut speed = base * wobble * (1.0 - turn * 0.9);
            if player && self.boost > 0.0 {
                speed *= 1.55;
            }
            let length = self.track_len;
            let sc = &self.shortcut;
            let (from, to, sc_len) = (sc.from, sc.to, sc.length());
            match self.racers[k].detour {
                Some(d) => {
                    // Dans le passage secret : on avance en mètres, et la position en tours
                    // glisse du point de départ au point d'arrivée.
                    let d = d + speed * length * dt;
                    let lap = self.racers[k].s.floor();
                    if d >= sc_len {
                        self.racers[k].detour = None;
                        self.racers[k].s = lap + to;
                    } else {
                        self.racers[k].detour = Some(d);
                        self.racers[k].s = lap + from + (to - from) * d / sc_len;
                    }
                }
                None => {
                    let before = self.racers[k].s;
                    let after = before + speed * dt;
                    let lap = before.floor();
                    // Le joueur connaît le passage dès le deuxième tour ; les rivaux le
                    // prennent une fois sur deux.
                    let takes = if player {
                        lap >= 1.0
                    } else {
                        roster::hash(k * 7 + self.circuit, lap as u32 + 1) < 0.5
                    };
                    if before >= 0.0 && before - lap < from && after - lap >= from && takes {
                        self.racers[k].s = lap + from;
                        self.racers[k].detour = Some(0.0);
                        if player {
                            self.found = true;
                        }
                    } else {
                        self.racers[k].s = after;
                    }
                }
            }
            let s = self.racers[k].s;
            let (pos, a) = self.place(k);
            let side = Vector3::new(-a.sin(), 0.0, a.cos());
            let heading = Vector3::new(a.cos(), 0.0, a.sin());
            // Le cap visible dérape un peu dans les virages.
            let drift = self.bend(k) * 2.4;
            let target = -a - drift;
            let mut dy = target - self.racers[k].yaw;
            while dy > PI {
                dy -= TAU;
            }
            while dy < -PI {
                dy += TAU;
            }
            self.racers[k].yaw += dy * (dt * 8.0).min(1.0);
            // Le kart suit la pente : le nez monte dans les côtes.
            let pitch = self.slope(k);
            let r = &mut self.racers[k];
            r.pitch += (pitch - r.pitch) * (dt * 10.0).min(1.0);
            let racer = &self.racers[k];
            let (root, body, driver) = (racer.kart.root, racer.kart.body, racer.kart.driver);
            let yaw = racer.yaw;
            self.scene[root].position = pos + Vector3::new(0.0, 0.04, 0.0);
            self.scene[root].rotation.y = yaw;
            self.scene[root].rotation.z = racer.pitch;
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
                let on_track = self.racers[k].detour.is_none();
                if on_track
                    && gone <= 0.0
                    && (s.rem_euclid(1.0) - bs).abs() < 0.003
                    && lane.abs() < 1.2
                {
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
                r.detour = None;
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
        if let Some(k) = self.racers.iter().position(|r| r.player) {
            let (at, a) = self.place(k);
            let heading = Vector3::new(a.cos(), 0.0, a.sin());
            // Dans le tunnel, la caméra se rapproche et colle au kart.
            let inside = self.racers[k].detour.is_some();
            let (back, high, rate) = if inside {
                (3.4, 1.3, 16.0)
            } else {
                (4.6, 1.7, 7.0)
            };
            let wanted = at - heading * back + Vector3::new(0.0, high, 0.0);
            self.cam_pos = self.cam_pos.lerp(wanted, (dt * rate).min(1.0));
            self.camera.position = self.cam_pos;
            // Dans le tunnel, les contours de la colline cacheraient tout.
            let inside = self.hill.contains(self.cam_pos);
            for &h in &self.hill.hulls {
                self.scene[h].visible = !inside;
            }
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

/// Le pont : les points de la piste qu'il porte et le lit de la rivière qu'il enjambe.
struct Bridge {
    span: Vec<usize>,
    river: Vec<Vector3>,
}

/// Le pont en dos d'âne, ses piliers, ses parapets et la rivière qui passe dessous.
fn bridge(
    scene: &mut Scene,
    circuit: usize,
    points: &[Vector3],
    shortcut: &Shortcut,
    ground: &Terrain,
    palette: roster::Palette,
) -> Bridge {
    let world = roster::CIRCUITS[circuit].world;
    let (center, half) = roster::bridge(circuit);
    let n = points.len();
    let first = ((center - half) * n as f32).floor() as usize;
    let last = ((center + half) * n as f32).ceil() as usize;
    let span: Vec<usize> = (first..=last.min(n - 1)).collect();
    let deck: Vec<Vector3> = span.iter().map(|&i| points[i]).collect();
    let side = |k: usize| {
        let d = deck[(k + 1).min(deck.len() - 1)] - deck[k.saturating_sub(1)];
        let d = v(d.x, 0.0, d.z).normalize();
        v(-d.z, 0.0, d.x)
    };
    // Le tablier, épais et arrondi, sous la route.
    let mut body = Builder::new();
    let under: Vec<Vector3> = deck.iter().map(|&p| p - v(0.0, 0.32, 0.0)).collect();
    body.sweep_flat(&under, &vec![(0.3, ROAD + 0.9); under.len()], 6.0, 12);
    // Les piliers, là où le pont est haut.
    for k in (2..deck.len() - 2).step_by(5) {
        if deck[k].y > 1.0 {
            for e in [-1.0f32, 1.0] {
                let foot = deck[k] + side(k) * (e * (ROAD + 0.2));
                let base = ground.height(foot.x, foot.z) - 0.3;
                body.tube(v(foot.x, base, foot.z), foot - v(0.0, 0.3, 0.0), 0.42, 12);
            }
        }
    }
    inked(
        scene,
        &body,
        standard(mix(0xd8c8b0, palette.prop2, 0.15), 0.85),
        0.06,
    );
    // Les parapets, à la couleur des vibreurs, avec des pommeaux dorés.
    let mut rails = Builder::new();
    let mut knobs = Builder::new();
    for e in [-1.0f32, 1.0] {
        let edge: Vec<Vector3> = (0..deck.len())
            .map(|k| deck[k] + side(k) * (e * (ROAD + 0.55)) + v(0.0, 0.42, 0.0))
            .collect();
        rails.sweep_flat(&edge, &vec![(0.42, 0.16); edge.len()], 4.0, 10);
        for p in [edge[0], edge[edge.len() - 1]] {
            knobs.tube(p, p + v(0.0, 0.7, 0.0), 0.22, 10);
            knobs.sphere(p + v(0.0, 0.95, 0.0), 0.3, v(1.0, 1.0, 1.0), 12);
        }
    }
    inked(scene, &rails, standard(palette.curb, 0.6), 0.05);
    inked(
        scene,
        &knobs,
        standard(0xffc83a, 0.35).metalness(0.3).emissive(0x3a2a00),
        0.05,
    );
    // La rivière, en travers, tant qu'elle ne touche pas une autre partie de la piste.
    let mid = deck.len() / 2;
    let (c, across) = (v(deck[mid].x, 0.0, deck[mid].z), side(mid));
    let free = |q: Vector3| {
        points
            .iter()
            .enumerate()
            .filter(|(i, _)| !span.contains(i))
            .all(|(_, p)| (v(p.x, 0.0, p.z) - q).length() > ROAD + 4.0)
            && shortcut
                .path
                .iter()
                .all(|p| (v(p.x, 0.0, p.z) - q).length() > LANE + 14.0)
            && (q.x / 13.0).powi(2) + (q.z / 8.0).powi(2) > 1.0
    };
    let mut river = vec![v(c.x, ground.height(c.x, c.z), c.z)];
    for dir in [-1.0f32, 1.0] {
        for k in 1..=24 {
            let q = c + across * (dir * k as f32 * 1.0);
            let q = v(q.x, ground.height(q.x, q.z), q.z);
            if !free(v(q.x, 0.0, q.z)) {
                break;
            }
            if dir < 0.0 {
                river.insert(0, q);
            } else {
                river.push(q);
            }
        }
    }
    if river.len() > 3 {
        let (water, glow) = WATER[world];
        let mut bed = Builder::new();
        bed.strip(&river, -2.8, 2.8, 0.04);
        let id = scene.add(Mesh::new(
            bed.build(),
            MeshStandardMaterial::new()
                .color(water)
                .emissive(glow)
                .roughness(0.12)
                .metalness(0.2),
        ));
        scene[id].receive_shadow = true;
        let mut banks = Builder::new();
        banks.strip(&river, -3.8, -2.8, 0.025);
        banks.strip(&river, 2.8, 3.8, 0.025);
        scene.add(Mesh::new(
            banks.build(),
            standard(mix(palette.ground, 0xfff0c8, 0.5), 1.0),
        ));
        // Des galets ronds sur les berges.
        let mut stones = Builder::new();
        for (k, q) in river.iter().enumerate().step_by(3) {
            let e = if k % 2 == 0 { 1.0 } else { -1.0 };
            let along = (river[river.len() - 1] - river[0]).normalize();
            let off = v(-along.z, 0.0, along.x) * (e * 3.4);
            stones.sphere(*q + off, 0.35 + (k % 3) as f32 * 0.12, v(1.3, 0.6, 1.0), 8);
        }
        inked(scene, &stones, standard(0xb8b4c8, 0.9), 0.04);
    }
    Bridge { span, river }
}

/// Le passage secret : un chemin doré qui file sous une colline par un tunnel éclairé,
/// derrière un portail caché dans les buissons. Renvoie les bosses de la colline
/// (centre, rayon), pour que le décor les évite.
fn secret_passage(
    scene: &mut Scene,
    world: usize,
    points: &[Vector3],
    sc: &Shortcut,
    palette: roster::Palette,
) -> Hill {
    let path = &sc.path;
    let mut hulls = Vec::new();
    let m = path.len();
    let side = |k: usize| {
        let d = path[(k + 1).min(m - 1)] - path[k.saturating_sub(1)];
        let d = v(d.x, 0.0, d.z).normalize();
        v(-d.z, 0.0, d.x)
    };
    let clearance = |q: Vector3| {
        points
            .iter()
            .map(|p| (v(p.x, 0.0, p.z) - v(q.x, 0.0, q.z)).length())
            .fold(f32::MAX, f32::min)
    };
    let tex = textures();
    // Le chemin, couleur sable doré, et ses bordures violettes et or.
    let mut road = Builder::new();
    // Sous la piste aux deux bouts, pour que l'embranchement reste net.
    road.strip(path, -LANE, LANE, 0.025);
    let id = scene.add(Mesh::new(
        road.build(),
        MeshStandardMaterial::new()
            .color(mix(0xd2703c, palette.road, 0.2))
            .roughness(0.95)
            .map(tex.grain.clone().repeat(0.3, 0.3)),
    ));
    scene[id].receive_shadow = true;
    let mut gold = Builder::new();
    let mut violet = Builder::new();
    for k in 1..m - 2 {
        if clearance(path[k]) < ROAD + LANE + 0.8 || clearance(path[k + 1]) < ROAD + LANE + 0.8 {
            continue;
        }
        let seg = &path[k..=k + 1];
        let b = if (k / 2) % 2 == 0 {
            &mut gold
        } else {
            &mut violet
        };
        b.strip(seg, -LANE - 0.6, -LANE, 0.06);
        b.strip(seg, LANE, LANE + 0.6, 0.06);
    }
    scene.add(Mesh::new(
        gold.build(),
        standard(0xffc83a, 0.5).emissive(0x302000),
    ));
    scene.add(Mesh::new(violet.build(), standard(0x8a4dff, 0.5)));
    // Des flèches lumineuses sur le chemin.
    let mut arrows = Builder::new();
    for k in (8..m - 8).step_by(6) {
        if clearance(path[k]) < ROAD + 2.0 {
            continue;
        }
        let (p, d) = (path[k], (path[k + 1] - path[k - 1]).normalize());
        let s = side(k);
        for e in [-1.0f32, 1.0] {
            let tip = p + d * 0.7 + v(0.0, 0.07, 0.0);
            let wing = p - d * 0.3 + s * (e * 1.0) + v(0.0, 0.07, 0.0);
            arrows.strip(&[wing, tip], -0.16, 0.16, 0.0);
        }
    }
    scene.add(Mesh::new(
        arrows.build(),
        MeshBasicMaterial::new().color(0xfff1a8),
    ));

    // Le tunnel : autour du milieu du chemin, tant qu'il reste loin de la piste.
    let r = LANE + 0.7;
    let roomy = |k: usize| clearance(path[k]) > ROAD + r + 1.4;
    let t0 = (m / 5..m / 2).find(|&k| roomy(k)).unwrap_or(m / 2 - 4);
    let t1 = (m / 2..m * 4 / 5)
        .rev()
        .find(|&k| roomy(k))
        .unwrap_or(m / 2 + 4);
    let tube = &path[t0..=t1];
    let mut inner = Builder::new();
    inner.vault(tube, r, 18, true);
    scene.add(Mesh::new(
        inner.build(),
        MeshStandardMaterial::new()
            .color(mix(0x8a7a9a, palette.prop2, 0.2))
            .emissive(0x4a3a5a)
            .roughness(0.9)
            .map(tex.grain.clone().repeat(1.0, 4.0)),
    ));
    let mut outer = Builder::new();
    outer.vault(tube, r + 0.4, 18, false);
    hulls.push(inked(scene, &outer, standard(0x9a8ea8, 0.9), 0.06).1);
    // Les lampes au plafond.
    let mut lamps = Builder::new();
    for k in (t0 + 2..t1).step_by(4) {
        lamps.sphere(path[k] + v(0.0, r - 0.25, 0.0), 0.28, v(1.0, 0.6, 1.0), 10);
    }
    scene.add(Mesh::new(
        lamps.build(),
        MeshBasicMaterial::new().color(0xfff1a8),
    ));
    // Des néons le long des murs.
    for (e, color) in [(-1.0f32, 0x2fe6ff), (1.0, 0xff2e88)] {
        let mut neon = Builder::new();
        let line: Vec<Vector3> = (t0..=t1)
            .map(|k| path[k] + side(k) * (e * (r - 0.35)) + v(0.0, 0.9, 0.0))
            .collect();
        neon.pipe(&line, &vec![0.09; line.len()], 6);
        scene.add(Mesh::new(
            neon.build(),
            MeshBasicMaterial::new().color(color),
        ));
    }
    // Les portails en pierre, aux deux bouts.
    let mut portals = Builder::new();
    for k in [t0, t1] {
        let s = side(k);
        let arc: Vec<Vector3> = (0..=24)
            .map(|q| {
                let a = q as f32 / 24.0 * PI;
                path[k] + s * ((r + 0.25) * a.cos()) + v(0.0, (r + 0.25) * a.sin(), 0.0)
            })
            .collect();
        portals.pipe(&arc, &[0.55; 25], 10);
        // La clé de voûte, dorée.
        portals.sphere(path[k] + v(0.0, r + 0.8, 0.0), 0.5, v(1.0, 1.0, 1.0), 12);
    }
    hulls.push(inked(scene, &portals, standard(0xc8bcd8, 0.8), 0.06).1);

    // La colline par-dessus, faite de bosses rondes qui ne débordent pas sur la piste.
    let mut hill = Builder::new();
    let mut bumps = Vec::new();
    let (a0, a1) = (sc.along[t0], sc.along[t1]);
    for k in (t0..=t1).step_by(2) {
        let c = path[k];
        let room = clearance(c) - ROAD - 1.2;
        if room < r + 0.8 {
            continue;
        }
        let rad = room.min(9.0);
        let (from_start, to_end) = (sc.along[k] - a0, a1 - sc.along[k]);
        if from_start < rad * 0.95 || to_end < rad * 0.95 {
            continue;
        }
        let wobble = 1.0 + 0.12 * ((k as f32) * 1.7).sin();
        hill.sphere(c, rad, v(1.0, 0.95 * wobble, 1.0), 20);
        bumps.push((c, rad));
    }
    if bumps.is_empty() {
        let c = path[m / 2];
        let rad = (clearance(c) - ROAD - 1.2).clamp(r + 0.8, 9.0);
        hill.sphere(c, rad, v(1.0, 0.95, 1.0), 20);
        bumps.push((c, rad));
    }
    let ground = [
        0x5ac85a, 0x3a3f7a, 0x4aa050, 0xf4f8ff, 0xe8c070, 0x8ad0a0, 0x8a8a96, 0xffffff, 0xff9ad0,
        0x4a2a2a,
    ][world];
    hulls.extend(<[ObjectId; 2]>::from(inked(
        scene,
        &hill,
        MeshStandardMaterial::new()
            .color(mix(ground, palette.ground, 0.35))
            .roughness(1.0)
            .map(tex.grain.clone().repeat(3.0, 3.0)),
        0.12,
    )));
    // Un drapeau doré au sommet.
    let top = bumps
        .iter()
        .map(|&(c, rad)| c + v(0.0, rad * 0.95, 0.0))
        .fold(v(0.0, -1.0, 0.0), |a, b| if b.y > a.y { b } else { a });
    let mut pole = Builder::new();
    pole.tube(top - v(0.0, 0.5, 0.0), top + v(0.0, 3.2, 0.0), 0.08, 8);
    inked(scene, &pole, standard(0xf4f0ff, 0.4), 0.04);
    let mut flag = Builder::new();
    flag.sweep_flat(
        &[
            top + v(0.0, 2.7, 0.0),
            top + v(0.7, 2.6, 0.2),
            top + v(1.4, 2.75, 0.0),
        ],
        &[(0.45, 0.04), (0.38, 0.04), (0.3, 0.04)],
        4.0,
        6,
    );
    inked(
        scene,
        &flag,
        standard(0xffc83a, 0.4).emissive(0x403000),
        0.04,
    );

    // Le portail d'entrée, à l'écart de la piste, à moitié caché dans les buissons.
    let gate = (6..m / 4)
        .find(|&k| {
            let s = side(k);
            [-1.0f32, 1.0]
                .iter()
                .all(|e| clearance(path[k] + s * (e * (LANE + 0.6))) > ROAD + 0.6)
        })
        .unwrap_or(m / 4 - 1);
    let s = side(gate);
    let mut frame = Builder::new();
    let w = LANE + 0.6;
    for e in [-1.0f32, 1.0] {
        let foot = path[gate] + s * (e * w);
        frame.tube(foot, foot + v(0.0, 3.6, 0.0), 0.2, 10);
        frame.sphere(foot + v(0.0, 3.75, 0.0), 0.3, v(1.0, 1.0, 1.0), 10);
    }
    frame.tube(
        path[gate] + s * (-w) + v(0.0, 3.3, 0.0),
        path[gate] + s * w + v(0.0, 3.3, 0.0),
        0.22,
        10,
    );
    inked(
        scene,
        &frame,
        standard(0x8a4dff, 0.4).emissive(0x1a0838),
        0.05,
    );
    let mut sign = Builder::new();
    sign.sphere(path[gate] + v(0.0, 3.3, 0.0), 0.75, v(1.0, 1.0, 0.35), 16);
    inked(
        scene,
        &sign,
        standard(0xffc83a, 0.35).emissive(0x4a3500),
        0.05,
    );
    let mut bushes = Builder::new();
    for k in [gate.saturating_sub(3), gate, gate + 3] {
        let s = side(k);
        for e in [-1.0f32, 1.0] {
            let at = path[k] + s * (e * (LANE + 1.7));
            if clearance(at) > ROAD + 1.6 {
                bushes.sphere(at + v(0.0, 0.5, 0.0), 1.1, v(1.0, 0.85, 1.0), 12);
            }
        }
    }
    if !bushes.is_empty() {
        inked(
            scene,
            &bushes,
            standard(mix(0x3aa84a, palette.prop, 0.3), 0.9),
            0.06,
        );
    }
    Hill {
        bumps,
        tube: tube.to_vec(),
        radius: r,
        hulls,
    }
}

/// Le monument géant du monde, à l'horizon, et une ceinture de collines.
fn landmarks(scene: &mut Scene, world: usize, palette: roster::Palette, reach: f32) {
    let up = |y: f32| v(0.0, y, 0.0);
    let one = v(1.0, 1.0, 1.0);
    // Les collines lointaines, tout autour.
    let mut hills = Builder::new();
    for k in 0..26 {
        let a = k as f32 / 26.0 * TAU + 0.13;
        let d = reach + 90.0 + 30.0 * ((k * 7 % 5) as f32 / 4.0);
        let rad = 30.0 + 18.0 * ((k * 3 % 4) as f32 / 3.0);
        hills.sphere(
            v(a.cos() * d, -rad * 0.35, a.sin() * d),
            rad,
            v(1.0, 0.7, 1.0),
            16,
        );
    }
    let far = mix(palette.ground, palette.horizon, 0.45);
    let id = scene.add(Mesh::new(hills.build(), standard(far, 1.0)));
    scene[id].cast_shadow = false;
    // Le monument, derrière la ligne droite du fond.
    let at = v(-20.0, 0.0, -(reach + 100.0));
    let mut a = Builder::new();
    let mut b = Builder::new();
    let mut c = Builder::new();
    let (ca, cb, cc, glow): (u32, u32, u32, u32);
    match world {
        // Un phare rayé sur son rocher.
        0 => {
            a.sphere(at, 16.0, v(1.3, 0.5, 1.0), 16);
            for k in 0..6 {
                let y = 6.0 + k as f32 * 5.0;
                let r = 4.2 - k as f32 * 0.35;
                if k % 2 == 0 { &mut b } else { &mut c }.pipe(
                    &[at + up(y), at + up(y + 5.0)],
                    &[r, r - 0.35],
                    20,
                );
            }
            b.sphere(at + up(37.0), 3.2, one, 16);
            (ca, cb, cc, glow) = (0x8a8a7a, 0xff3d5a, 0xffffff, 0x401010);
        }
        // Des gratte-ciel néon.
        1 => {
            for k in 0..7 {
                let x = (k as f32 - 3.0) * 14.0;
                let h = 30.0 + ((k * 5 % 7) as f32) * 9.0;
                let p = at + v(x, 0.0, (k % 3) as f32 * 8.0);
                a.pipe(&[p, p + up(h)], &[5.0, 4.2], 4);
                b.pipe(&[p + up(h), p + up(h + 1.2)], &[4.6, 4.6], 4);
                c.tube(p + up(h + 1.2), p + up(h + 9.0), 0.3, 6);
            }
            (ca, cb, cc, glow) = (0x5a64b0, 0x2fe6ff, 0xff2e88, 0x2fe6ff);
        }
        // Un arbre géant.
        2 => {
            a.pipe(
                &[at, at + v(0.8, 22.0, 0.0), at + v(0.0, 44.0, 0.0)],
                &[8.0, 5.0, 3.0],
                16,
            );
            for k in 0..7 {
                let ang = k as f32 / 7.0 * TAU;
                b.sphere(
                    at + v(
                        ang.cos() * 14.0,
                        46.0 + (k % 2) as f32 * 6.0,
                        ang.sin() * 10.0,
                    ),
                    13.0,
                    v(1.0, 0.8, 1.0),
                    16,
                );
            }
            b.sphere(at + up(58.0), 16.0, v(1.0, 0.8, 1.0), 16);
            (ca, cb, cc, glow) = (0x7a4a2a, 0x3aa84a, 0xffd23f, 0x000000);
        }
        // Des montagnes de glace.
        3 => {
            for (k, (x, h)) in [(-40.0, 60.0), (0.0, 85.0), (38.0, 55.0)]
                .iter()
                .enumerate()
            {
                let p = at + v(*x, 0.0, (k as f32 - 1.0).abs() * 15.0);
                a.pipe(&[p, p + up(*h)], &[34.0, 0.5], 9);
                b.pipe(&[p + up(h * 0.62), p + up(*h + 0.6)], &[13.5, 0.6], 9);
            }
            (ca, cb, cc, glow) = (0x9ac8f0, 0xffffff, 0xffffff, 0x101828);
        }
        // Des pyramides.
        4 => {
            for (x, s) in [(-35.0f32, 30.0f32), (8.0, 42.0), (45.0, 24.0)] {
                let p = at + v(x, 0.0, 0.0);
                a.pipe(&[p, p + up(s * 1.1)], &[s, 0.3], 4);
                b.pipe(&[p + up(s * 0.88), p + up(s * 1.12)], &[s * 0.21, 0.3], 4);
            }
            (ca, cb, cc, glow) = (0xe8b860, 0xffe08a, 0xffffff, 0x201000);
        }
        // Un château de conte.
        5 => {
            a.pipe(&[at, at + up(18.0)], &[22.0, 22.0], 8);
            for (x, z, h) in [(-18.0, 0.0, 34.0), (18.0, 0.0, 34.0), (0.0, -6.0, 48.0)] {
                let p = at + v(x, 0.0, z);
                a.pipe(&[p, p + up(h)], &[6.0, 6.0], 16);
                b.pipe(&[p + up(h), p + up(h + 16.0)], &[7.5, 0.3], 16);
                c.sphere(p + up(h + 17.0), 1.2, one, 10);
            }
            (ca, cb, cc, glow) = (0xf4e8ff, 0x8a4dff, 0xffd23f, 0x2a1040);
        }
        // Des cheminées d'usine qui fument.
        6 => {
            for k in 0..4 {
                let p = at + v((k as f32 - 1.5) * 16.0, 0.0, (k % 2) as f32 * 8.0);
                let h = 40.0 + (k % 2) as f32 * 12.0;
                a.pipe(&[p, p + up(h)], &[5.0, 3.6], 16);
                b.pipe(&[p + up(h * 0.7), p + up(h * 0.78)], &[4.1, 4.0], 16);
                for q in 0..4 {
                    c.sphere(
                        p + v(q as f32 * 3.0, h + 4.0 + q as f32 * 5.0, 0.0),
                        3.5 + q as f32 * 1.4,
                        one,
                        12,
                    );
                }
            }
            (ca, cb, cc, glow) = (0xb05a3a, 0xffffff, 0xe8e4f0, 0x000000);
        }
        // Des îles flottantes.
        7 => {
            for (k, (x, y, r)) in [(-35.0, 34.0, 12.0), (5.0, 50.0, 16.0), (40.0, 28.0, 10.0)]
                .iter()
                .enumerate()
            {
                let p = at + v(*x, *y, k as f32 * 6.0);
                a.pipe(&[p, p - up(r * 1.6)], &[*r, 0.5], 12);
                b.sphere(p, *r, v(1.0, 0.25, 1.0), 16);
                c.sphere(p + v(r * 0.3, r * 0.5, 0.0), r * 0.35, one, 12);
            }
            (ca, cb, cc, glow) = (0xa07850, 0x6ad06a, 0xffffff, 0x000000);
        }
        // Un cupcake géant et sa cerise.
        8 => {
            a.pipe(&[at, at + up(22.0)], &[20.0, 26.0], 24);
            for k in 0..4 {
                let r = 26.0 - k as f32 * 6.0;
                b.sphere(at + up(24.0 + k as f32 * 8.0), r, v(1.0, 0.45, 1.0), 20);
            }
            c.sphere(at + up(60.0), 6.0, one, 16);
            (ca, cb, cc, glow) = (0xff9ad0, 0xfff4fa, 0xff2e4a, 0x200810);
        }
        // Un volcan qui crache sa lave.
        _ => {
            a.pipe(&[at, at + up(70.0)], &[70.0, 14.0], 20);
            b.pipe(&[at + up(69.0), at + up(71.0)], &[13.0, 13.0], 20);
            for q in 0..5 {
                c.sphere(
                    at + v((q as f32 - 2.0) * 3.0, 76.0 + q as f32 * 6.0, 0.0),
                    4.0 + q as f32,
                    one,
                    12,
                );
            }
            (ca, cb, cc, glow) = (0x8a5a4a, 0xff7a2a, 0x8a8088, 0xff5a1a);
        }
    }
    let ink = 0.5;
    if !a.is_empty() {
        inked(scene, &a, standard(ca, 0.9), ink);
    }
    if !b.is_empty() {
        let emissive = if matches!(world, 1 | 9) { glow } else { 0 };
        inked(scene, &b, standard(cb, 0.7).emissive(emissive), ink);
    }
    if !c.is_empty() {
        let emissive = if matches!(world, 1 | 5 | 0) { glow } else { 0 };
        inked(scene, &c, standard(cc, 0.6).emissive(emissive), ink);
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
        // Le joueur vient de trouver le passage secret : la bannière s'affiche.
        if r.found {
            r.found = false;
            if let Some(frame) = &frame {
                let list = frame.class_list();
                let _ = list.remove_1("is-secret");
                let _ = frame.offset_width();
                let _ = list.add_1("is-secret");
            }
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

/// Des panneaux de virage à chevrons blancs sur fond rouge, à l'extérieur des virages
/// serrés. Chaque panneau est centré en `p`, tourné de `yaw`, et ses flèches montrent
/// le sens de la course.
fn chevron_boards(scene: &mut Scene, spots: &[(Vector3, f32, bool)]) {
    let mut panel = Builder::new();
    panel.cuboid(v(0.0, 1.05, 0.0), v(0.9, 0.38, 0.03), 0.0);
    for x in [-0.62f32, 0.62] {
        panel.tube(v(x, 0.0, 0.0), v(x, 0.7, 0.0), 0.05, 8);
    }
    let mut arrows = Builder::new();
    for x in [-0.5f32, 0.0, 0.5] {
        arrows.cuboid(v(x - 0.03, 1.15, 0.0), v(0.19, 0.06, 0.045), -0.633);
        arrows.cuboid(v(x - 0.03, 0.95, 0.0), v(0.19, 0.06, 0.045), 0.633);
    }
    for &(p, yaw, _) in spots {
        let board = scene.add(Group::new());
        scene[board].position = p - v(0.0, 0.1, 0.0);
        scene[board].rotation.y = yaw;
        let id = scene.add_to(board, Mesh::new(panel.build(), standard(0xff2e4a, 0.5)));
        scene[id].cast_shadow = true;
        scene.add_to(
            board,
            Mesh::new(arrows.build(), standard(0xffffff, 0.4).emissive(0x303030)),
        );
        toon::ink(scene, board, &panel, 0.035);
    }
}

/// Des guirlandes de fanions tendues au-dessus de la piste, entre deux mâts, sur les
/// lignes droites loin du pont et du passage secret.
fn bunting(scene: &mut Scene, points: &[Vector3], shortcut: &Shortcut, bridge: &Bridge) {
    let n = points.len();
    let flat = |q: Vector3| v(q.x, 0.0, q.z);
    let mut poles = Builder::new();
    let mut cord = Builder::new();
    let mut flags: Vec<Builder> = (0..4).map(|_| Builder::new()).collect();
    let mut placed: Vec<usize> = Vec::new();
    for step in 0..24 {
        let i = (n / 24 * step + n / 48) % n;
        if placed
            .iter()
            .any(|&j| i.abs_diff(j).min(n - i.abs_diff(j)) < n / 9)
        {
            continue;
        }
        let (a, b) = (points[(i + n - 6) % n], points[(i + 6) % n]);
        let d = flat(b - a).normalize();
        let d0 = flat(points[(i + 1) % n] - points[i]).normalize();
        if d.dot(d0) < 0.995 || bridge.span.iter().any(|&j| i.abs_diff(j) < 30) {
            continue;
        }
        let p = points[i];
        let side = v(-d.z, 0.0, d.x);
        let feet = [p + side * (ROAD + 1.4), p - side * (ROAD + 1.4)];
        let clear = |q: Vector3| {
            shortcut
                .path
                .iter()
                .all(|s| (flat(*s) - flat(q)).length() > LANE + 3.0)
                && points
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| i.abs_diff(*j).min(n - i.abs_diff(*j)) > 40)
                    .all(|(_, s)| (flat(*s) - flat(q)).length() > ROAD + 2.5)
        };
        if !feet.iter().all(|&q| clear(q)) {
            continue;
        }
        placed.push(i);
        let top = 4.6;
        for &f in &feet {
            poles.tube(f - v(0.0, 0.3, 0.0), f + v(0.0, top + 0.3, 0.0), 0.09, 8);
            poles.sphere(f + v(0.0, top + 0.4, 0.0), 0.16, v(1.0, 1.0, 1.0), 8);
        }
        // Le fil pend un peu au milieu.
        let line: Vec<Vector3> = (0..=24)
            .map(|k| {
                let t = k as f32 / 24.0;
                feet[0].lerp(feet[1], t) + v(0.0, top - 0.7 * (1.0 - (2.0 * t - 1.0).powi(2)), 0.0)
            })
            .collect();
        cord.pipe(&line, &[0.025; 25], 4);
        for k in 1..24 {
            let q = line[k];
            let down = q - v(0.0, 0.55, 0.0);
            flags[k % 4].pipe(&[q - v(0.0, 0.02, 0.0), down], &[0.24, 0.01], 3);
        }
    }
    if placed.is_empty() {
        return;
    }
    inked(scene, &poles, standard(0xf4f0ea, 0.5), 0.04);
    scene.add(Mesh::new(cord.build(), standard(0x3a3040, 0.8)));
    for (b, color) in flags.iter().zip([0xff2e4a, 0xffd23f, 0x2fb8ff, 0x3ad06a]) {
        let id = scene.add(Mesh::new(b.build(), standard(color, 0.6)));
        scene[id].cast_shadow = true;
    }
}
