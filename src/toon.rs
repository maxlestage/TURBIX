//! Les pilotes et les karts cartoon de TURBIX, en 3D : un générateur de personnages
//! (grosse tête, grands yeux, oreilles, museau, queue, cornes, antennes, carapace,
//! chapeaux…) pour les 50 pilotes, et dix familles de karts rigolos (classique, fusée,
//! baignoire, banane, basket, hot-dog, théière, requin, buggy, soucoupe) déclinées en
//! 50 modèles. Tout est construit en Rust avec les outils de `kart3d`.
//!
//! Le kart regarde vers `+x`, sa droite est `+z`, le sol est à `y = 0`.

use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

use paquets::scene::{
    Group, Material, Mesh, MeshBasicMaterial, MeshStandardMaterial, ObjectId, Scene, Texture,
    Vector3,
};

use crate::kart3d::{self, Builder, Kart, Look, sec, v};
use crate::roster::{self, Ears, Hat, Snout, Tail, ex};

fn toon(color: u32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(0.4)
        .metalness(0.0)
}

fn shiny(color: u32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(0.22)
        .metalness(0.1)
}

/// La peinture laquée des carrosseries : un reflet net, un soupçon de métal.
fn lacquer(color: u32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(0.14)
        .metalness(0.25)
}

/// L'épaisseur du trait de contour, en mètres.
pub const INK: f32 = 0.011;

/// La couleur du trait : un violet très sombre, plus doux que le noir.
pub const INK_COLOR: u32 = 0x1c1228;

/// Pose une pièce et son trait de contour.
fn place(
    scene: &mut Scene,
    parent: ObjectId,
    b: &Builder,
    material: impl Into<Material>,
) -> ObjectId {
    let id = place_plain(scene, parent, b, material);
    // Un trait plus épais sur les grosses pièces, plus fin sur les petites.
    let thick = (b.size() * 0.016).clamp(INK * 0.6, INK * 1.45);
    ink(scene, parent, b, thick);
    id
}

/// Le trait de contour d'une pièce (la coque gonflée, vue par l'arrière).
pub fn ink(scene: &mut Scene, parent: ObjectId, b: &Builder, thick: f32) {
    if let Some(hull) = b.outline(thick) {
        scene.add_to(
            parent,
            Mesh::new(
                hull,
                MeshBasicMaterial::new()
                    .color(INK_COLOR)
                    .side(paquets::scene::Side::Back),
            ),
        );
    }
}

/// Pose une pièce sans contour (reflets, verre, lumières).
fn place_plain(
    scene: &mut Scene,
    parent: ObjectId,
    b: &Builder,
    material: impl Into<Material>,
) -> ObjectId {
    let id = scene.add_to(parent, Mesh::new(b.build(), material));
    scene[id].cast_shadow = true;
    id
}

/// Assombrit une couleur (0 à 1).
fn shade(color: u32, f: f32) -> u32 {
    let ch = |s: u32| (((color >> s) & 0xff) as f32 * f).clamp(0.0, 255.0) as u32;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Les motifs de pelage (rayures, taches), en niveaux de gris : la couleur du pelage
/// les teinte.
struct Patterns {
    stripes: Texture,
    spots: Texture,
}

thread_local! {
    static PATTERNS: RefCell<Option<std::rc::Rc<Patterns>>> = const { RefCell::new(None) };
}

fn patterns() -> std::rc::Rc<Patterns> {
    PATTERNS.with(|cell| {
        cell.borrow_mut()
            .get_or_insert_with(|| {
                std::rc::Rc::new(Patterns {
                    // Bords adoucis : pas d'escaliers.
                    stripes: Texture::from_fn(256, 256, |x, y| {
                        let (x, y) = (x as f32 / 4.0, y as f32 / 4.0);
                        let wave = (x / 64.0 * TAU * 3.0).sin() * 3.0;
                        let t = (y + wave).rem_euclid(16.0);
                        let inside = if t < 5.0 {
                            (t.min(5.0 - t) * 2.5).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let g = (255.0 - inside * 215.0) as u8;
                        [g, g, g.saturating_add(10), 255]
                    }),
                    spots: Texture::from_fn(256, 256, |x, y| {
                        let (x, y) = (x as f32 / 4.0, y as f32 / 4.0);
                        let cell = |cx: f32, cy: f32, r: f32| {
                            let (dx, dy) = (x - cx, y - cy);
                            // La tache est un peu ondulée.
                            let wob = 1.0 + 0.12 * (dy.atan2(dx) * 3.0 + cx).sin();
                            ((r * wob - (dx * dx + dy * dy).sqrt()) * 2.0).clamp(0.0, 1.0)
                        };
                        let dark = cell(14.0, 16.0, 9.0)
                            .max(cell(44.0, 40.0, 11.0))
                            .max(cell(50.0, 8.0, 6.0))
                            .max(cell(20.0, 52.0, 7.0));
                        let g = (255.0 - dark * 195.0) as u8;
                        let b = (255.0 - dark * 205.0) as u8;
                        [g, b, b, 255]
                    }),
                })
            })
            .clone()
    })
}

// ----- Pilotes -----------------------------------------------------------------------

/// Où se trouve le pilote : `seat` (bassin), `wheel` (centre du volant, pour les mains),
/// `pedals` (pour les pieds), dans le repère du kart.
#[derive(Clone, Copy)]
pub struct Pose {
    pub seat: Vector3,
    pub wheel: Vector3,
    pub pedals: Vector3,
}

/// La pose assise de référence (karts cartoon).
pub const POSE: Pose = Pose {
    seat: Vector3::new(-0.3, 0.22, 0.0),
    wheel: Vector3::new(0.18, 0.56, 0.0),
    pedals: Vector3::new(0.38, 0.27, 0.0),
};

/// Construit le pilote `index` sous `parent`, assis dans la pose donnée.
pub fn character(
    scene: &mut Scene,
    parent: ObjectId,
    index: usize,
    pose: Pose,
    detail: u32,
) -> ObjectId {
    let c = roster::CHARACTERS[index % 50];
    let spec = roster::SPECIES[c.species];
    let d = detail.max(10);
    let root = scene.add_to(parent, Group::new());
    let has = |flag: u32| spec.extras & flag != 0;
    let fur = || {
        let m = toon(c.fur);
        let p = patterns();
        if has(ex::STRIPES) {
            m.map(p.stripes.clone())
        } else if has(ex::SPOTS) {
            m.map(p.spots.clone())
        } else {
            m
        }
    };
    let s0 = pose.seat;
    let floating = has(ex::FLOAT);
    let neck = if has(ex::NECK) { 0.22 } else { 0.0 };

    // Le corps, en poire, dans la tenue du pilote (les fantômes et pieuvres : en pelage).
    let mut body = Builder::new();
    body.sweep(
        &[
            s0 + v(0.02, -0.02, 0.0),
            s0 + v(0.0, 0.08, 0.0),
            s0 + v(-0.03, 0.22, 0.0),
            s0 + v(-0.06, 0.34, 0.0),
            s0 + v(-0.07, 0.4, 0.0),
        ],
        &[
            (0.12, 0.1),
            (0.19, 0.16),
            (0.2, 0.17),
            (0.16, 0.14),
            (0.09, 0.08),
        ],
        2.0,
        d + 6,
    );
    let body_material = if floating || has(ex::TENTACLES) {
        fur()
    } else {
        toon(c.outfit)
    };
    place(scene, root, &body, body_material);
    // Un ventre clair.
    let mut belly = Builder::new();
    belly.sphere(s0 + v(0.09, 0.16, 0.0), 0.13, v(0.6, 1.0, 1.0), d);
    place(scene, root, &belly, toon(c.belly));
    if !floating && !has(ex::TENTACLES) {
        // Le col de la combinaison et un écusson rond sur la poitrine.
        let mut collar = Builder::new();
        let ring: Vec<Vector3> = (0..=20)
            .map(|k| {
                let a = k as f32 / 20.0 * TAU;
                s0 + v(-0.07 + a.cos() * 0.1, 0.39, a.sin() * 0.11)
            })
            .collect();
        collar.pipe(&ring, &[0.028; 21], 6);
        place(scene, root, &collar, toon(shade(c.outfit, 0.75)));
        let mut badge = Builder::new();
        badge.sphere(s0 + v(0.1, 0.3, -0.08), 0.05, v(0.3, 1.0, 1.0), 12);
        place_plain(scene, root, &badge, toon(0xffffff));
        let mut star = Builder::new();
        star.sphere(s0 + v(0.115, 0.3, -0.08), 0.028, v(0.3, 1.0, 1.0), 10);
        place_plain(scene, root, &star, shiny(0xffc21f));
    }

    // La tête.
    let head = s0 + v(-0.02, 0.65 + neck, 0.0);
    let (hx, hy, hz) = spec.head;
    let r = 0.3;
    let at = |az: f32, el: f32, k: f32| {
        head + v(
            r * k * hx * el.cos() * az.cos(),
            r * k * hy * el.sin(),
            r * k * hz * el.cos() * az.sin(),
        )
    };
    if neck > 0.0 {
        let mut n = Builder::new();
        n.pipe(
            &[s0 + v(-0.06, 0.36, 0.0), head - v(0.03, 0.18, 0.0)],
            &[0.07, 0.06],
            d / 2,
        );
        place(scene, root, &n, fur());
    }
    let mut skull = Builder::new();
    skull.sphere(head, r, v(hx, hy, hz), d + 14);
    place(scene, root, &skull, fur());
    // Le visage clair (museau, joues).
    let mut face = Builder::new();
    // Les volumes du visage (centre, demi-axes) : les traits se posent sur leur surface.
    let mut shells: Vec<(Vector3, Vector3)> = vec![(head, v(r * hx, r * hy, r * hz))];
    if !matches!(c.species, roster::sp::ROBOT | roster::sp::GHOST) {
        // Un masque clair en cœur, bien en avant : il porte les yeux et la bouche.
        let fc = at(0.0, -0.16, 0.5);
        let (fr, fs) = (0.21, v(0.78, 0.82, 1.22));
        face.sphere(fc, fr, fs, d + 10);
        shells.push((fc, v(fr * fs.x, fr * fs.y, fr * fs.z)));
    }
    if spec.snout == Snout::Muzzle {
        shells.push((at(0.0, -0.22, 0.86), v(0.12, 0.09, 0.12)));
    }
    if has(ex::VISOR) {
        shells.push((at(0.0, 0.05, 0.98), v(0.16 * 0.25, 0.16 * 0.6, 0.16 * 1.4)));
    }
    // Le point de la surface du visage dans la direction (azimut, élévation), décollé de
    // `lift` le long du rayon.
    let on = |az: f32, el: f32, lift: f32| -> Vector3 {
        let dir = v(
            hx * el.cos() * az.cos(),
            hy * el.sin(),
            hz * el.cos() * az.sin(),
        )
        .normalize();
        let mut best = 0.0f32;
        for &(c0, radii) in &shells {
            let o = head - c0;
            let (o, dd) = (
                v(o.x / radii.x, o.y / radii.y, o.z / radii.z),
                v(dir.x / radii.x, dir.y / radii.y, dir.z / radii.z),
            );
            let (qa, qb, qc) = (dd.dot(dd), 2.0 * o.dot(dd), o.dot(o) - 1.0);
            let disc = qb * qb - 4.0 * qa * qc;
            if disc >= 0.0 {
                best = best.max((-qb + disc.sqrt()) / (2.0 * qa));
            }
        }
        head + dir * (best + lift)
    };
    // Les joues roses.
    for s in [-1.0f32, 1.0] {
        face.sphere(on(s * 0.62, -0.12, -0.01), 0.045, v(0.35, 0.6, 0.9), 8);
    }
    let face_id = place_plain(scene, root, &face, toon(c.belly));
    let _ = face_id;
    let mut blush = Builder::new();
    for s in [-1.0f32, 1.0] {
        blush.sphere(on(s * 0.6, -0.12, -0.004), 0.042, v(0.3, 0.6, 0.9), 10);
    }
    place_plain(scene, root, &blush, toon(0xff8fb0));

    // Les yeux : grands, blancs, pupilles et reflets ; sur des pédoncules pour l'escargot,
    // derrière un écran pour le robot.
    let mut whites = Builder::new();
    let mut irises = Builder::new();
    let mut pupils = Builder::new();
    let mut shines = Builder::new();
    let mut brows = Builder::new();
    let mut lids = Builder::new();
    let mut lashes = Builder::new();
    let mut rims = Builder::new();
    // La couleur des iris, propre à chaque pilote.
    let iris = [
        0x3a8ad0, 0x2fa86a, 0x8a5a32, 0x7b5cff, 0xd08a1a, 0x1aa8a8, 0xc0306a, 0x4a6a2a,
    ][(index * 5 + 3) % 8];
    if has(ex::VISOR) {
        let mut screen = Builder::new();
        screen.sphere(at(0.0, 0.05, 0.98), 0.16, v(0.25, 0.6, 1.4), d);
        place(
            scene,
            root,
            &screen,
            MeshStandardMaterial::new()
                .color(0x101428)
                .roughness(0.1)
                .metalness(0.6),
        );
        for s in [-1.0f32, 1.0] {
            let mut eye = Builder::new();
            eye.sphere(on(s * 0.25, 0.08, -0.004), 0.04, v(0.4, 1.3, 1.0), 10);
            place_plain(scene, root, &eye, MeshBasicMaterial::new().color(0x2fe6ff));
        }
    } else {
        for s in [-1.0f32, 1.0] {
            let eye = if has(ex::STALKS) {
                let base = at(s * 0.3, 0.7, 0.95);
                let top = base + v(0.04, 0.22, s * 0.05);
                let mut stalk = Builder::new();
                stalk.pipe(&[base, top], &[0.025, 0.02], 8);
                place(scene, root, &stalk, fur());
                top + v(0.03, 0.0, 0.0)
            } else {
                on(s * 0.3, 0.12, -0.035)
            };
            if has(ex::MASK) || has(ex::EYEPATCH) {
                let mut patch = Builder::new();
                patch.sphere(eye - v(0.02, 0.0, 0.0), 0.085, v(0.5, 0.85, 1.05), 10);
                place(scene, root, &patch, toon(0x26262e));
            }
            // De grands yeux ovales, presque jointifs : un iris coloré à deux tons, une
            // grosse pupille, deux reflets, et une paupière dessinée d'un trait épais.
            let (n, up) = if has(ex::STALKS) {
                (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0))
            } else {
                let n = (eye - head).normalize();
                let up = (v(0.0, 1.0, 0.0) - n * n.y).normalize();
                (n, up)
            };
            let side = n.cross(up).normalize();
            let (eh, ew) = (0.135, 0.088);
            whites.sphere(eye, 1.0, v(0.055, eh, ew), d / 2 + 8);
            let look = eye + n * 0.03 - up * 0.012 - side * (s * 0.006);
            irises.sphere(look, 1.0, v(0.04, 0.085, 0.062), 20);
            rims.sphere(look - n * 0.004, 1.0, v(0.04, 0.094, 0.07), 16);
            pupils.sphere(
                look + n * 0.024 - up * 0.008,
                1.0,
                v(0.026, 0.05, 0.036),
                16,
            );
            shines.sphere(
                look + n * 0.035 + up * 0.04 + side * 0.022,
                0.024,
                v(0.5, 1.2, 1.0),
                10,
            );
            shines.sphere(
                look + n * 0.03 - up * 0.045 - side * 0.02,
                0.011,
                v(0.5, 1.0, 1.0),
                8,
            );
            if !has(ex::STALKS) {
                // La paupière : un arc épais sur le haut de l'œil, relevé vers l'extérieur.
                let arc: Vec<Vector3> = (0..=10)
                    .map(|k| {
                        let t = 0.12 + k as f32 / 10.0 * 0.76;
                        let a = t * PI;
                        eye + up * (eh * 1.02 * a.sin())
                            + side * (s * ew * 1.08 * a.cos())
                            + n * 0.018
                    })
                    .collect();
                let radii: Vec<f32> = (0..=10)
                    .map(|k| {
                        let f = k as f32 / 10.0;
                        0.006 + 0.012 * (f * PI).sin() + 0.007 * (1.0 - f)
                    })
                    .collect();
                lids.pipe(&arc, &radii, 6);
                // Des cils au coin extérieur, pour une partie des pilotes.
                if index.is_multiple_of(3) {
                    for (t, lift) in [(0.16f32, 0.05f32), (0.28, 0.042)] {
                        let a = t * PI;
                        let base = eye
                            + up * (eh * 1.02 * a.sin())
                            + side * (s * ew * 1.08 * a.cos())
                            + n * 0.018;
                        let tip = base + up * lift + side * (s * 0.035);
                        lashes.pipe(&[base, tip], &[0.008, 0.002], 5);
                    }
                }
            }
            // Des sourcils arrondis, au-dessus de la paupière.
            if !has(ex::STALKS) && !matches!(c.hat, Hat::Goggles | Hat::Helmet) {
                let b0 = eye + up * (eh + 0.055) + side * (s * ew * 0.95) + n * 0.01;
                let b1 = eye + up * (eh + 0.085) + n * 0.005;
                let b2 = eye + up * (eh + 0.06) - side * (s * ew * 0.8) + n * 0.01;
                brows.pipe(&[b0, b1, b2], &[0.012, 0.019, 0.013], 6);
            }
        }
        let lid_material = toon(INK_COLOR).roughness(0.6);
        if !lids.is_empty() {
            place_plain(scene, root, &lids, lid_material.clone());
        }
        if !lashes.is_empty() {
            place_plain(scene, root, &lashes, lid_material);
        }
        place_plain(scene, root, &rims, shiny(shade(iris, 0.55)));
        place(scene, root, &whites, shiny(0xffffff));
        place_plain(scene, root, &irises, shiny(iris));
        place_plain(scene, root, &pupils, shiny(0x15151c));
        if !brows.is_empty() {
            place_plain(scene, root, &brows, toon(shade(c.fur, 0.45).max(0x1a1418)));
        }
        place_plain(
            scene,
            root,
            &shines,
            MeshBasicMaterial::new().color(0xffffff),
        );
    }

    // Le museau.
    let nose_dark = toon(0x2a1f2a);
    match spec.snout {
        Snout::None => {}
        Snout::Nose => {
            let mut nose = Builder::new();
            nose.sphere(on(0.0, -0.06, -0.01), 0.038, v(0.8, 0.75, 1.1), 12);
            place(scene, root, &nose, nose_dark);
        }
        Snout::Muzzle => {
            let mut m = Builder::new();
            m.sphere(at(0.0, -0.22, 0.86), 0.12, v(1.0, 0.75, 1.0), d / 2 + 2);
            place(scene, root, &m, toon(c.belly));
            let mut nose = Builder::new();
            nose.sphere(on(0.0, -0.1, -0.012), 0.042, v(0.8, 0.75, 1.2), 12);
            place(scene, root, &nose, nose_dark);
        }
        Snout::Beak => {
            let mut beak = Builder::new();
            let base = at(0.0, -0.12, 0.88);
            beak.loft(
                base,
                &[
                    sec(0.0, 0.0, 0.08, 0.05, 2.0),
                    sec(0.08, -0.01, 0.06, 0.035, 2.0),
                    sec(0.16, -0.025, 0.01, 0.01, 2.0),
                ],
                12,
            );
            place(scene, root, &beak, toon(0xffa02e));
        }
        Snout::Pig => {
            let mut p = Builder::new();
            let tip = at(0.0, -0.12, 0.98);
            p.loft(
                tip,
                &[
                    sec(0.0, 0.0, 0.07, 0.055, 2.0),
                    sec(0.06, 0.0, 0.075, 0.06, 2.0),
                    sec(0.065, 0.0, 0.01, 0.01, 2.0),
                ],
                14,
            );
            place(scene, root, &p, toon(shade(c.fur, 0.9).max(0x101010)));
            let mut holes = Builder::new();
            for s in [-1.0f32, 1.0] {
                holes.sphere(tip + v(0.066, 0.0, s * 0.025), 0.013, v(0.4, 1.0, 1.0), 6);
            }
            place(scene, root, &holes, nose_dark);
        }
        Snout::Long => {
            let mut l = Builder::new();
            let base = at(0.0, -0.18, 0.7);
            l.loft(
                base,
                &[
                    sec(0.0, 0.0, 0.16, 0.1, 2.4),
                    sec(0.18, -0.01, 0.13, 0.08, 2.6),
                    sec(0.3, -0.01, 0.1, 0.06, 2.6),
                    sec(0.34, -0.01, 0.02, 0.02, 2.0),
                ],
                d / 2 + 2,
            );
            place(scene, root, &l, fur());
            let mut nostrils = Builder::new();
            for s in [-1.0f32, 1.0] {
                nostrils.sphere(base + v(0.31, 0.04, s * 0.04), 0.012, v(1.0, 1.0, 1.0), 6);
            }
            place(scene, root, &nostrils, nose_dark);
            if has(ex::TEETH) {
                let mut teeth = Builder::new();
                for k in 0..6 {
                    let x = 0.08 + k as f32 * 0.04;
                    for s in [-1.0f32, 1.0] {
                        teeth.pipe(
                            &[
                                base + v(x, -0.04, s * 0.085),
                                base + v(x, -0.075, s * 0.085),
                            ],
                            &[0.012, 0.001],
                            5,
                        );
                    }
                }
                place_plain(scene, root, &teeth, toon(0xffffff));
            }
        }
    }
    // La bouche : grand sourire ouvert, langue rose, dents du haut (sauf les becs).
    if spec.snout != Snout::Beak && spec.snout != Snout::Long {
        let (mouth_el, wide) = if spec.snout == Snout::Muzzle {
            (-0.4, 0.5)
        } else {
            (-0.36, 0.56)
        };
        let center = on(0.0, mouth_el - 0.05, -0.022);
        let n = (center - head).normalize();
        let up = (v(0.0, 1.0, 0.0) - n * n.y).normalize();
        let mut inside = Builder::new();
        inside.sphere(center, 1.0, v(0.04, 0.062, 0.1), 20);
        place_plain(scene, root, &inside, toon(0x5a1028).roughness(0.7));
        let mut tongue = Builder::new();
        tongue.sphere(
            center + n * 0.022 - up * 0.032,
            1.0,
            v(0.026, 0.03, 0.06),
            16,
        );
        place_plain(scene, root, &tongue, shiny(0xff6a8a));
        let mut teeth = Builder::new();
        teeth.sphere(
            center + n * 0.022 + up * 0.045,
            1.0,
            v(0.018, 0.015, 0.065),
            14,
        );
        if has(ex::TEETH) {
            for s in [-1.0f32, 1.0] {
                teeth.pipe(
                    &[
                        center + n * 0.02 + up * 0.03 + v(0.0, 0.0, s * 0.045),
                        center + n * 0.02 - up * 0.005 + v(0.0, 0.0, s * 0.045),
                    ],
                    &[0.012, 0.002],
                    5,
                );
            }
        }
        place_plain(scene, root, &teeth, shiny(0xffffff));
        // La lèvre : un trait qui épouse le haut de la bouche et remonte aux coins.
        let smile: Vec<Vector3> = (0..11)
            .map(|k| {
                let f = k as f32 / 10.0 - 0.5;
                on(
                    f * wide,
                    mouth_el + (f * 2.0).powi(2) * 0.045 - (1.0 - (f * 2.0).powi(2)) * 0.012,
                    0.003,
                )
            })
            .collect();
        let mut lip = Builder::new();
        lip.pipe(
            &smile,
            &[
                0.012, 0.009, 0.008, 0.008, 0.008, 0.008, 0.008, 0.008, 0.008, 0.009, 0.012,
            ],
            6,
        );
        place_plain(scene, root, &lip, toon(INK_COLOR));
    }

    // Les oreilles.
    let inner = toon(0xffb0c8);
    let mut ears = Builder::new();
    let mut ears_in = Builder::new();
    for s in [-1.0f32, 1.0] {
        match spec.ears {
            Ears::None => {}
            Ears::Pointy => {
                let base = at(s * 0.55, 0.62, 0.92);
                let tip = base + v(-0.02, 0.2, s * 0.07);
                ears.pipe(&[base, tip], &[0.085, 0.004], 10);
                ears_in.pipe(
                    &[base + v(0.03, 0.01, 0.0), tip - v(-0.02, 0.06, 0.0)],
                    &[0.05, 0.004],
                    8,
                );
            }
            Ears::Long => {
                let base = at(s * 0.3, 0.8, 0.9);
                ears.sphere(base + v(-0.02, 0.2, s * 0.03), 0.07, v(0.55, 3.0, 1.0), 12);
                ears_in.sphere(base + v(0.015, 0.2, s * 0.03), 0.045, v(0.4, 2.6, 0.8), 10);
            }
            Ears::Round => {
                let base = at(s * 0.62, 0.62, 0.95);
                ears.sphere(base, 0.095, v(0.6, 1.0, 1.0), 12);
                ears_in.sphere(base + v(0.03, 0.0, 0.0), 0.06, v(0.4, 0.9, 0.9), 10);
            }
            Ears::Floppy => {
                let base = at(s * 1.25, 0.35, 0.95);
                ears.sphere(base + v(0.0, -0.1, s * 0.02), 0.08, v(0.5, 1.9, 0.75), 12);
            }
            Ears::Small => {
                ears.sphere(at(s * 0.65, 0.55, 0.98), 0.055, v(0.6, 1.0, 1.0), 10);
            }
            Ears::Big => {
                let base = at(s * 0.85, 0.55, 0.98);
                ears.sphere(base, 0.16, v(0.35, 1.0, 1.0), 14);
                ears_in.sphere(base + v(0.03, 0.0, 0.0), 0.11, v(0.25, 0.9, 0.9), 12);
            }
            Ears::Fins => {
                let base = at(s * 1.3, -0.1, 0.95);
                ears.pipe(&[base, base + v(-0.12, -0.02, s * 0.1)], &[0.05, 0.004], 8);
            }
            Ears::Frills => {
                for k in 0..3 {
                    let base = at(s * 1.35, 0.2 + k as f32 * 0.25, 0.95);
                    ears.pipe(
                        &[base, base + v(-0.1, 0.06 + k as f32 * 0.03, s * 0.1)],
                        &[0.025, 0.012],
                        8,
                    );
                }
            }
            Ears::Tufts => {
                let base = at(s * 0.5, 0.75, 0.92);
                ears.pipe(&[base, base + v(-0.03, 0.13, s * 0.06)], &[0.05, 0.004], 8);
            }
        }
    }
    if !ears.is_empty() {
        let material = if spec.ears == Ears::Frills {
            toon(0xff5a8a)
        } else {
            fur()
        };
        place(scene, root, &ears, material);
    }
    if !ears_in.is_empty() {
        place(scene, root, &ears_in, inner);
    }

    // Les signes particuliers.
    let mut extra = Builder::new();
    let mut gold = Builder::new();
    if has(ex::HORN) {
        let base = at(0.0, 0.62, 0.95);
        gold.pipe(&[base, base + v(0.08, 0.24, 0.0)], &[0.045, 0.004], 12);
    }
    if has(ex::HORNS) {
        for s in [-1.0f32, 1.0] {
            let base = at(s * 0.45, 0.75, 0.95);
            gold.pipe(
                &[
                    base,
                    base + v(-0.04, 0.1, s * 0.06),
                    base + v(-0.1, 0.16, s * 0.12),
                ],
                &[0.04, 0.025, 0.004],
                10,
            );
        }
    }
    if has(ex::ANTENNAE) {
        for s in [-1.0f32, 1.0] {
            let base = at(s * 0.3, 0.85, 0.95);
            let tip = base + v(0.0, 0.2, s * 0.08);
            extra.pipe(&[base, tip], &[0.012, 0.01], 6);
            gold.sphere(tip, 0.035, v(1.0, 1.0, 1.0), 10);
        }
    }
    if has(ex::MANE) {
        let mut mane = Builder::new();
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let p = head
                + v(
                    -0.05 + a.cos().min(0.2) * 0.1,
                    a.sin() * r * hy * 1.05,
                    a.cos() * r * hz * 1.05,
                );
            mane.sphere(p, 0.1, v(0.8, 1.0, 1.0), 10);
        }
        place(scene, root, &mane, toon(shade(c.fur, 0.65)));
    }
    if has(ex::SHAGGY) {
        let mut wool = Builder::new();
        for k in 0..9 {
            let a = k as f32 / 9.0 * TAU;
            wool.sphere(
                at(a.cos() * 1.2, 0.72 + a.sin() * 0.1, 0.92),
                0.09,
                v(1.0, 0.85, 1.0),
                10,
            );
        }
        place(scene, root, &wool, fur());
    }
    if has(ex::CREST) {
        let mut crest = Builder::new();
        for k in 0..3 {
            crest.sphere(
                at(-0.0, 0.9 - k as f32 * 0.25, 0.98 - k as f32 * 0.02)
                    + v(-(k as f32) * 0.06, 0.03, 0.0),
                0.05,
                v(0.6, 1.0, 0.5),
                10,
            );
        }
        place(scene, root, &crest, toon(0xff3d3d));
    }
    if has(ex::FIN) {
        let back = head + v(-r * hx * 0.8, r * hy * 0.6, 0.0);
        extra.loft(
            back,
            &[
                sec(-0.12, 0.0, 0.01, 0.01, 2.0),
                sec(-0.08, 0.06, 0.02, 0.08, 2.0),
                sec(0.04, 0.0, 0.01, 0.01, 2.0),
            ],
            10,
        );
    }
    if has(ex::SPIKES) {
        for k in 0..5 {
            let a = 0.9 - k as f32 * 0.45;
            let p = head
                + v(
                    -r * hx * (1.0 - a.sin().abs() * 0.3) * a.sin().signum().max(-1.0) * 0.2
                        - r * hx * a.cos().abs() * 0.85,
                    r * hy * a.sin() * 0.95,
                    0.0,
                );
            gold.pipe(&[p, p + v(-0.06, 0.05, 0.0)], &[0.035, 0.003], 8);
        }
    }
    if has(ex::WINGS) {
        for s in [-1.0f32, 1.0] {
            let at_back = s0 + v(-0.15, 0.3, s * 0.15);
            extra.sphere(
                at_back + v(-0.05, 0.05, s * 0.06),
                0.1,
                v(0.4, 0.7, 1.2),
                10,
            );
        }
    }
    if has(ex::SHELL) {
        let mut shell = Builder::new();
        if c.species == roster::sp::SNAIL {
            shell.sphere(s0 + v(-0.2, 0.3, 0.0), 0.2, v(1.0, 1.0, 0.75), d);
            let spiral: Vec<Vector3> = (0..24)
                .map(|k| {
                    let a = k as f32 / 24.0 * TAU * 1.6;
                    let rr = 0.17 - k as f32 * 0.006;
                    s0 + v(-0.2 + a.cos() * rr, 0.3 + a.sin() * rr, 0.0)
                })
                .collect();
            let mut line = Builder::new();
            line.pipe(&spiral, &[0.016; 24], 6);
            for z in [-0.15f32, 0.15] {
                let mut side = Builder::new();
                let turned: Vec<Vector3> = spiral.iter().map(|p| *p + v(0.0, 0.0, z)).collect();
                side.pipe(&turned, &[0.012; 24], 6);
                place(scene, root, &side, toon(shade(c.outfit, 0.7)));
            }
        } else {
            shell.sphere(s0 + v(-0.17, 0.2, 0.0), 0.2, v(0.6, 1.1, 1.0), d);
        }
        place(scene, root, &shell, toon(c.outfit));
    }
    if has(ex::TENTACLES) {
        let mut arms = Builder::new();
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            let start = s0 + v(a.cos() * 0.12, 0.0, a.sin() * 0.12);
            let curl: Vec<Vector3> = (0..6)
                .map(|j| {
                    let f = j as f32 / 5.0;
                    start
                        + v(
                            a.cos() * f * 0.18,
                            -f * 0.1 + (f * PI).sin() * 0.05,
                            a.sin() * f * 0.18,
                        )
                })
                .collect();
            arms.pipe(&curl, &[0.05, 0.045, 0.04, 0.032, 0.022, 0.012], 8);
        }
        place(scene, root, &arms, fur());
    }
    if !extra.is_empty() {
        place(scene, root, &extra, toon(shade(c.fur, 0.85)));
    }
    if !gold.is_empty() {
        let color = if c.species == roster::sp::UNICORN {
            0xffd23f
        } else if has(ex::ANTENNAE) {
            c.outfit
        } else {
            0xfff1d6
        };
        place(scene, root, &gold, shiny(color));
    }

    // Les bras jusqu'au volant, des gants ronds.
    let mut arms = Builder::new();
    let mut gloves = Builder::new();
    for s in [-1.0f32, 1.0] {
        let shoulder = s0 + v(-0.05, 0.36, s * 0.17);
        let hand = pose.wheel + v(0.0, 0.0, s * 0.14);
        let elbow = shoulder.lerp(hand, 0.5) + v(0.0, -0.05, s * 0.07);
        arms.pipe(
            &[shoulder, elbow, hand - (hand - elbow).normalize() * 0.04],
            &[0.055, 0.048, 0.042],
            d / 2,
        );
        gloves.sphere(hand, 0.06, v(1.0, 0.95, 1.05), 12);
    }
    place(
        scene,
        root,
        &arms,
        if floating || has(ex::TENTACLES) {
            fur()
        } else {
            toon(c.outfit)
        },
    );
    place(scene, root, &gloves, toon(c.gloves));
    // Les jambes et de grosses chaussures (sauf fantôme et pieuvre).
    if !floating && !has(ex::TENTACLES) {
        let mut legs = Builder::new();
        let mut shoes = Builder::new();
        for s in [-1.0f32, 1.0] {
            let hip = s0 + v(0.05, 0.02, s * 0.09);
            let foot = pose.pedals + v(0.0, 0.0, s * 0.1);
            let knee = hip.lerp(foot, 0.5) + v(0.0, 0.08, 0.0);
            legs.pipe(&[hip, knee, foot], &[0.065, 0.055, 0.05], d / 2);
            shoes.sphere(foot + v(0.05, -0.01, 0.0), 0.07, v(1.5, 0.85, 1.0), 12);
        }
        place(scene, root, &legs, toon(shade(c.outfit, 0.85)));
        place(
            scene,
            root,
            &shoes,
            shiny(shade(c.outfit, 0.55).max(0x202020)),
        );
    }
    // La queue, derrière le baquet.
    let back = s0 + v(-0.2, 0.08, 0.0);
    let mut tail = Builder::new();
    match spec.tail {
        Tail::None => {}
        Tail::Thin => {
            tail.pipe(
                &[
                    back,
                    back + v(-0.15, 0.05, 0.05),
                    back + v(-0.22, 0.2, 0.1),
                    back + v(-0.18, 0.32, 0.12),
                ],
                &[0.03, 0.025, 0.02, 0.012],
                8,
            );
        }
        Tail::Fluffy => {
            tail.pipe(
                &[
                    back,
                    back + v(-0.14, 0.12, 0.0),
                    back + v(-0.2, 0.3, 0.0),
                    back + v(-0.14, 0.42, 0.0),
                ],
                &[0.06, 0.11, 0.1, 0.03],
                12,
            );
        }
        Tail::Puff => {
            tail.sphere(back + v(-0.06, 0.04, 0.0), 0.07, v(1.0, 1.0, 1.0), 10);
        }
        Tail::Thick => {
            tail.pipe(
                &[
                    back + v(0.05, 0.0, 0.0),
                    back + v(-0.15, -0.04, 0.0),
                    back + v(-0.32, -0.08, 0.04),
                    back + v(-0.42, -0.08, 0.08),
                ],
                &[0.09, 0.07, 0.04, 0.01],
                10,
            );
        }
        Tail::Curly => {
            let curl: Vec<Vector3> = (0..12)
                .map(|k| {
                    let a = k as f32 / 11.0 * TAU * 1.2;
                    back + v(
                        -0.05 - a.cos() * 0.04 - k as f32 * 0.006,
                        0.05 + a.sin() * 0.04,
                        0.0,
                    )
                })
                .collect();
            tail.pipe(&curl, &[0.018; 12], 6);
        }
        Tail::Flat => {
            tail.sphere(back + v(-0.15, -0.04, 0.0), 0.13, v(1.2, 0.18, 0.75), 12);
        }
        Tail::Stinger => {
            tail.pipe(
                &[back + v(0.04, 0.05, 0.0), back + v(-0.14, 0.0, 0.0)],
                &[0.07, 0.002],
                10,
            );
        }
    }
    if !tail.is_empty() {
        let material = match spec.tail {
            Tail::Flat => toon(0x6a4a2a),
            Tail::Stinger => toon(0x1b1b24),
            Tail::Puff => toon(c.belly),
            _ => fur(),
        };
        place(scene, root, &tail, material);
    }

    // Le chapeau ou l'accessoire.
    let top = at(0.0, 1.0, 1.0);
    let mut hat = Builder::new();
    let mut hat2 = Builder::new();
    let hat_color = c.outfit;
    match c.hat {
        Hat::None => {}
        Hat::Cap => {
            hat.patch(
                head,
                r * 1.04,
                v(hx, hy, hz),
                (-PI, PI),
                (0.0, 1.15),
                0.02,
                d,
            );
            hat2.sphere(
                at(0.0, 0.42, 1.08) + v(0.08, 0.0, 0.0),
                0.15,
                v(0.9, 0.12, 0.95),
                d / 2 + 2,
            );
            hat2.sphere(top + v(0.0, 0.015, 0.0), 0.025, v(1.0, 1.0, 1.0), 8);
        }
        Hat::Beanie => {
            hat.patch(
                head,
                r * 1.05,
                v(hx, hy, hz),
                (-PI, PI),
                (0.0, 1.1),
                0.03,
                d,
            );
            hat2.sphere(top + v(0.0, 0.05, 0.0), 0.06, v(1.0, 1.0, 1.0), 10);
            hat2.pipe(
                &(0..=24)
                    .map(|k| {
                        let a = k as f32 / 24.0 * TAU;
                        head + v(
                            r * hx * 0.9 * a.cos(),
                            r * hy * 0.42,
                            r * hz * 0.9 * a.sin(),
                        )
                    })
                    .collect::<Vec<_>>(),
                &[0.035; 25],
                8,
            );
        }
        Hat::Crown => {
            let ring: Vec<Vector3> = (0..=24)
                .map(|k| {
                    let a = k as f32 / 24.0 * TAU;
                    top + v(a.cos() * 0.13, -0.02, a.sin() * 0.13)
                })
                .collect();
            gold_crown(&mut hat, &ring, top);
        }
        Hat::Bow => {
            let knot = at(0.6, 0.75, 1.02);
            hat.sphere(knot + v(0.0, 0.0, -0.08), 0.08, v(0.5, 0.8, 1.2), 10);
            hat.sphere(knot + v(0.0, 0.0, 0.08), 0.08, v(0.5, 0.8, 1.2), 10);
            hat2.sphere(knot, 0.04, v(1.0, 1.0, 1.0), 8);
        }
        Hat::Goggles => {
            let band: Vec<Vector3> = (0..=28)
                .map(|k| {
                    let a = k as f32 / 28.0 * TAU;
                    head + v(r * hx * 0.9 * a.cos(), r * hy * 0.5, r * hz * 0.9 * a.sin())
                })
                .collect();
            hat.pipe(&band, &[0.025; 29], 6);
            for s in [-1.0f32, 1.0] {
                hat2.tube(
                    at(s * 0.3, 0.5, 1.0),
                    at(s * 0.3, 0.5, 1.0) + v(0.04, 0.02, 0.0),
                    0.07,
                    14,
                );
            }
        }
        Hat::Headband => {
            let band: Vec<Vector3> = (0..=28)
                .map(|k| {
                    let a = k as f32 / 28.0 * TAU;
                    head + v(
                        r * hx * 0.86 * a.cos(),
                        r * hy * 0.52,
                        r * hz * 0.86 * a.sin(),
                    )
                })
                .collect();
            hat.pipe(&band, &[0.03; 29], 6);
        }
        Hat::TopHat => {
            hat.tube(top + v(0.0, -0.02, 0.0), top + v(0.0, 0.0, 0.0), 0.2, 24);
            hat.tube(top, top + v(0.0, 0.22, 0.0), 0.12, 24);
            hat2.tube(top + v(0.0, 0.03, 0.0), top + v(0.0, 0.06, 0.0), 0.123, 24);
        }
        Hat::Propeller => {
            hat.patch(
                head,
                r * 1.04,
                v(hx, hy, hz),
                (-PI, PI),
                (0.0, 0.9),
                0.02,
                d,
            );
            hat2.tube(top, top + v(0.0, 0.08, 0.0), 0.012, 6);
            hat2.cuboid(top + v(0.0, 0.09, 0.0), v(0.18, 0.006, 0.03), 0.0);
        }
        Hat::Flower => {
            let f = at(0.55, 0.7, 1.02);
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU;
                hat.sphere(
                    f + v(0.0, a.sin() * 0.05, a.cos() * 0.05),
                    0.04,
                    v(0.5, 1.0, 1.0),
                    8,
                );
            }
            hat2.sphere(f, 0.03, v(1.0, 1.0, 1.0), 8);
        }
        Hat::Bandana => {
            hat.patch(
                head,
                r * 1.03,
                v(hx, hy, hz),
                (-PI, PI),
                (0.0, 1.0),
                0.015,
                d,
            );
            hat2.sphere(at(PI, 0.55, 1.05), 0.05, v(1.0, 1.0, 1.0), 8);
        }
        Hat::Headphones => {
            let arc: Vec<Vector3> = (0..=16)
                .map(|k| {
                    let a = k as f32 / 16.0 * PI;
                    head + v(0.0, r * hy * 1.08 * a.sin(), r * hz * 1.08 * a.cos())
                })
                .collect();
            hat2.pipe(&arc, &[0.022; 17], 8);
            for s in [-1.0f32, 1.0] {
                hat.tube(
                    head + v(0.0, 0.0, s * r * hz * 1.0),
                    head + v(0.0, 0.0, s * r * hz * 1.12),
                    0.09,
                    16,
                );
            }
        }
        Hat::Glasses => {
            for s in [-1.0f32, 1.0] {
                let ring: Vec<Vector3> = (0..=20)
                    .map(|k| {
                        let a = k as f32 / 20.0 * TAU;
                        at(s * 0.3, 0.13, 1.1) + v(0.0, a.sin() * 0.085, a.cos() * 0.085)
                    })
                    .collect();
                hat.pipe(&ring, &[0.012; 21], 6);
            }
            hat.pipe(&[at(-0.1, 0.15, 1.1), at(0.1, 0.15, 1.1)], &[0.01, 0.01], 6);
        }
        Hat::Helmet => {
            hat.patch(
                head,
                r * 1.12,
                v(hx, hy, hz),
                (-PI, PI),
                (0.0, 1.0),
                0.02,
                d,
            );
            hat2.patch(
                head,
                r * 1.13,
                v(hx, hy, hz),
                (-0.14, 0.14),
                (0.0, 0.98),
                0.0,
                d / 2,
            );
        }
    }
    if !hat.is_empty() {
        let material = if c.hat == Hat::Crown {
            shiny(0xffd23f)
        } else {
            toon(hat_color)
        };
        place(scene, root, &hat, material);
    }
    if !hat2.is_empty() {
        let color = match c.hat {
            Hat::Goggles => 0x2fe6ff,
            Hat::Flower => 0xffd23f,
            Hat::TopHat | Hat::Helmet => 0xffffff,
            _ => shade(hat_color, 0.7),
        };
        place(scene, root, &hat2, shiny(color));
    }
    root
}

fn gold_crown(b: &mut Builder, ring: &[Vector3], top: Vector3) {
    b.pipe(ring, &vec![0.025; ring.len()], 6);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let p = top + v(a.cos() * 0.13, -0.02, a.sin() * 0.13);
        b.pipe(&[p, p + v(0.0, 0.09, 0.0)], &[0.025, 0.003], 6);
    }
}

// ----- Karts cartoon ---------------------------------------------------------------------

const REAR: (f32, f32, f32) = (-0.55, 0.22, 0.56);
const FRONT: (f32, f32, f32) = (0.55, 0.19, 0.5);

/// Une roue cartoon : pneu bien rond, enjoliveur coloré.
#[allow(clippy::too_many_arguments)]
fn toon_wheel(
    scene: &mut Scene,
    parent: ObjectId,
    at: Vector3,
    r: f32,
    w: f32,
    style: usize,
    hub: u32,
    outer: f32,
) -> ObjectId {
    let pivot = scene.add_to(parent, Group::new());
    scene[pivot].position = at;
    let r = if style == 2 { r * 1.35 } else { r };
    let w = if style == 2 { w * 1.3 } else { w };
    let mut tire = Builder::new();
    tire.tire(Vector3::ZERO, r, r * 0.55, w, r * 0.42, 28);
    if style == 2 {
        for k in 0..16 {
            let a = k as f32 / 16.0 * TAU;
            tire.cuboid(
                v(a.cos() * r * 0.98, a.sin() * r * 0.98, 0.0),
                v(0.02, 0.025, w * 0.42),
                a,
            );
        }
    }
    let tire_color = if style == 3 { 0xf2b880 } else { 0x26262e };
    place(scene, pivot, &tire, toon(tire_color));
    if style == 3 {
        // Un donut : glaçage rose et vermicelles.
        let mut icing = Builder::new();
        icing.tire(
            v(0.0, 0.0, outer * w * 0.12),
            r * 1.01,
            r * 0.6,
            w * 0.7,
            r * 0.35,
            28,
        );
        place(scene, pivot, &icing, toon(0xff8fc0));
        let mut sprinkles = Builder::new();
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let p = v(a.cos() * r * 0.85, a.sin() * r * 0.85, outer * w * 0.42);
            sprinkles.cuboid(p, v(0.018, 0.005, 0.005), a * 2.3);
        }
        place(
            scene,
            pivot,
            &sprinkles,
            MeshBasicMaterial::new().color(0xffffff),
        );
    }
    if style == 1 {
        let mut wall = Builder::new();
        wall.disc(v(0.0, 0.0, outer * (w / 2.0 - 0.01)), r * 0.78, 0.012, 28);
        place(scene, pivot, &wall, toon(0xffffff));
    }
    let mut cap = Builder::new();
    let face = outer * (w / 2.0 - 0.005);
    cap.sphere(v(0.0, 0.0, face), r * 0.5, v(1.0, 1.0, 0.35), 18);
    let cap_material = if style == 4 {
        MeshStandardMaterial::new()
            .color(0x2fe6ff)
            .emissive(0x1aa8c0)
            .roughness(0.3)
    } else {
        shiny(hub)
    };
    place(scene, pivot, &cap, cap_material);
    let mut star = Builder::new();
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU;
        star.pipe(
            &[
                v(0.0, 0.0, face + outer * r * 0.17),
                v(
                    a.cos() * r * 0.3,
                    a.sin() * r * 0.3,
                    face + outer * r * 0.12,
                ),
            ],
            &[0.012, 0.006],
            5,
        );
    }
    place(scene, pivot, &star, toon(0xffffff));
    pivot
}

/// Construit le kart `kart` avec le pilote `driver` (ou le modèle importé s'il y en a un).
pub fn build(scene: &mut Scene, kart: usize, driver: usize, detail: u32) -> Kart {
    if kart3d::has_model() {
        return kart3d::build(
            scene,
            roster::KARTS[kart % 50].main,
            Look::default(),
            detail,
        );
    }
    let spec = roster::KARTS[kart % 50];
    let d = detail.max(10);
    let root = scene.add(Group::new());
    let body = scene.add_to(root, Group::new());
    let mut main = Builder::new();
    let mut second = Builder::new();
    let mut white = Builder::new();
    let mut dark = Builder::new();
    let mut chrome = Builder::new();
    let mut glass: Option<Builder> = None;

    // Le plancher, le siège et le volant, communs à tous.
    dark.loft(
        Vector3::ZERO,
        &[
            sec(-0.62, 0.12, 0.05, 0.03, 2.0),
            sec(-0.55, 0.12, 0.3, 0.05, 3.0),
            sec(0.5, 0.11, 0.26, 0.04, 3.0),
            sec(0.6, 0.11, 0.04, 0.02, 2.0),
        ],
        d,
    );
    dark.sweep(
        &[
            POSE.seat + v(0.12, -0.04, 0.0),
            POSE.seat + v(-0.08, -0.03, 0.0),
            POSE.seat + v(-0.17, 0.12, 0.0),
            POSE.seat + v(-0.2, 0.32, 0.0),
        ],
        &[(0.17, 0.04), (0.19, 0.05), (0.19, 0.04), (0.15, 0.03)],
        2.6,
        d,
    );
    chrome.tube(POSE.wheel + v(0.25, -0.38, 0.0), POSE.wheel, 0.018, 8);
    let wheel_group = scene.add_to(body, Group::new());
    scene[wheel_group].position = POSE.wheel;
    let mut steering = Builder::new();
    let ring: Vec<Vector3> = (0..=24)
        .map(|k| {
            let a = k as f32 / 24.0 * TAU;
            v(0.03 * a.cos(), 0.13 * a.sin(), 0.13 * a.cos())
        })
        .collect();
    steering.pipe(&ring, &[0.022; 25], 8);
    steering.sphere(Vector3::ZERO, 0.04, v(0.6, 1.0, 1.0), 10);
    place(scene, wheel_group, &steering, toon(0x26262e));

    match spec.shape {
        // Classique : une baignoire de kart bien ronde, des pontons, un gros pare-chocs.
        0 => {
            main.loft(
                Vector3::ZERO,
                &[
                    sec(-0.72, 0.24, 0.05, 0.05, 2.0),
                    sec(-0.65, 0.25, 0.32, 0.12, 2.6),
                    sec(-0.1, 0.24, 0.36, 0.13, 2.6),
                    sec(0.45, 0.22, 0.28, 0.1, 2.4),
                    sec(0.8, 0.2, 0.14, 0.06, 2.2),
                    sec(0.86, 0.2, 0.02, 0.02, 2.0),
                ],
                d,
            );
            for s in [-1.0f32, 1.0] {
                second.loft(
                    v(0.0, 0.0, s * 0.42),
                    &[
                        sec(-0.28, 0.16, 0.01, 0.01, 2.0),
                        sec(-0.22, 0.17, 0.08, 0.07, 2.4),
                        sec(0.22, 0.16, 0.08, 0.065, 2.4),
                        sec(0.3, 0.15, 0.01, 0.01, 2.0),
                    ],
                    d,
                );
            }
            // Les pare-chocs avant et arrière, arrondis, qui épousent la carrosserie.
            for (x0, dir, half) in [(0.74f32, 1.0f32, 0.3f32), (-0.7, -1.0, 0.34)] {
                let arc: Vec<Vector3> = (0..15)
                    .map(|k| {
                        let f = k as f32 / 14.0 * 2.0 - 1.0;
                        v(x0 + dir * (1.0 - f * f) * 0.16, 0.16, f * half)
                    })
                    .collect();
                second.sweep_flat(&arc, &[(0.055, 0.06); 15], 2.4, d);
                for z in [-half, half] {
                    second.sphere(v(x0, 0.16, z), 0.06, v(1.0, 0.95, 1.0), 12);
                }
            }
        }
        // Fusée : un cylindre effilé, trois ailerons, une tuyère.
        1 => {
            main.loft(
                Vector3::ZERO,
                &[
                    sec(-0.85, 0.3, 0.16, 0.16, 2.0),
                    sec(-0.6, 0.3, 0.27, 0.22, 2.0),
                    sec(0.2, 0.3, 0.28, 0.22, 2.0),
                    sec(0.7, 0.28, 0.16, 0.14, 2.0),
                    sec(1.0, 0.26, 0.02, 0.02, 2.0),
                ],
                d,
            );
            for (y, z) in [(0.58, 0.0), (0.18, 0.3), (0.18, -0.3)] {
                second.loft(
                    v(-0.72, y, z),
                    &[
                        sec(-0.12, 0.0, 0.015, 0.01, 2.0),
                        sec(-0.08, 0.0, 0.02, 0.12, 2.2),
                        sec(0.14, 0.0, 0.015, 0.04, 2.2),
                        sec(0.18, 0.0, 0.01, 0.01, 2.0),
                    ],
                    d / 2,
                );
            }
            chrome.tube(v(-0.86, 0.3, 0.0), v(-0.98, 0.3, 0.0), 0.14, 20);
            // Des hublots sur les flancs.
            let mut ports = Builder::new();
            for x in [-0.42f32, 0.1] {
                for s in [-1.0f32, 1.0] {
                    chrome.sphere(v(x, 0.3, s * 0.275), 0.07, v(1.0, 1.0, 0.3), 14);
                    ports.sphere(v(x, 0.3, s * 0.29), 0.05, v(1.0, 1.0, 0.3), 12);
                }
            }
            place(
                scene,
                body,
                &ports,
                MeshStandardMaterial::new()
                    .color(0x6fd8ff)
                    .emissive(0x0a4a6a)
                    .roughness(0.05)
                    .metalness(0.3),
            );
            white.loft(
                Vector3::ZERO,
                &[
                    sec(0.6, 0.31, 0.01, 0.01, 2.0),
                    sec(0.65, 0.31, 0.18, 0.16, 2.0),
                    sec(0.75, 0.3, 0.15, 0.13, 2.0),
                    sec(0.78, 0.3, 0.01, 0.01, 2.0),
                ],
                d,
            );
        }
        // Baignoire : émaillée, douchette chromée, canard de bain à l'avant.
        2 => {
            main.loft(
                Vector3::ZERO,
                &[
                    sec(-0.72, 0.32, 0.1, 0.1, 3.0),
                    sec(-0.66, 0.32, 0.44, 0.2, 4.0),
                    sec(0.6, 0.3, 0.44, 0.2, 4.0),
                    sec(0.7, 0.3, 0.1, 0.1, 3.0),
                ],
                d,
            );
            second.loft(
                Vector3::ZERO,
                &[
                    sec(-0.6, 0.5, 0.05, 0.01, 2.0),
                    sec(-0.55, 0.5, 0.34, 0.012, 4.0),
                    sec(0.5, 0.5, 0.34, 0.012, 4.0),
                    sec(0.55, 0.5, 0.05, 0.01, 2.0),
                ],
                d,
            );
            chrome.pipe(
                &[
                    v(-0.66, 0.45, 0.32),
                    v(-0.68, 0.95, 0.32),
                    v(-0.52, 1.08, 0.32),
                    v(-0.4, 1.0, 0.32),
                ],
                &[0.025; 4],
                8,
            );
            chrome.tube(v(-0.42, 1.0, 0.32), v(-0.38, 0.94, 0.32), 0.07, 14);
            // Le rebord arrondi et la mousse du bain autour du pilote.
            let lip: Vec<Vector3> = (0..=48)
                .map(|k| {
                    let a = k as f32 / 48.0 * TAU;
                    let (c, sn) = (a.cos(), a.sin());
                    // Un rectangle aux coins arrondis.
                    let sx = c.signum() * c.abs().powf(0.3);
                    let sz = sn.signum() * sn.abs().powf(0.3);
                    v(-0.03 + sx * 0.64, 0.52, sz * 0.4)
                })
                .collect();
            white.pipe(&lip, &[0.045; 49], 8);
            let mut foam = Builder::new();
            for k in 0..16 {
                let a = k as f32 * 2.4;
                let rr = 0.2 + (k % 4) as f32 * 0.07;
                let p = v(-0.15 + a.cos() * rr * 1.3, 0.52, a.sin() * rr);
                foam.sphere(p, 0.045 + (k % 3) as f32 * 0.02, v(1.0, 0.8, 1.0), 10);
            }
            place(scene, body, &foam, toon(0xf4fbff));
            let duck = v(0.66, 0.6, 0.0);
            let mut yellow = Builder::new();
            yellow.sphere(duck, 0.11, v(1.3, 0.8, 1.0), 14);
            yellow.sphere(duck + v(0.08, 0.13, 0.0), 0.07, v(1.0, 1.0, 1.0), 12);
            place(scene, body, &yellow, toon(0xffd23f));
            let mut bill = Builder::new();
            bill.sphere(duck + v(0.15, 0.12, 0.0), 0.035, v(1.4, 0.5, 1.0), 8);
            place(scene, body, &bill, toon(0xff8a1f));
            for s in [-1.0f32, 1.0] {
                dark.sphere(duck + v(0.12, 0.16, s * 0.035), 0.012, v(1.0, 1.0, 1.0), 6);
            }
        }
        // Banane : courbée, extrémités brunes.
        3 => {
            let path: Vec<Vector3> = (0..9)
                .map(|k| {
                    let f = k as f32 / 8.0 * 2.0 - 1.0;
                    v(f * 0.95, 0.24 + f * f * 0.28, 0.0)
                })
                .collect();
            let sizes: Vec<(f32, f32)> = (0..9)
                .map(|k| {
                    let f = (k as f32 / 8.0 * PI).sin();
                    (0.06 + 0.3 * f, 0.05 + 0.15 * f)
                })
                .collect();
            main.sweep(&path, &sizes, 3.2, d);
            for p in [path[0], path[8]] {
                second.sphere(p, 0.07, v(1.0, 1.0, 1.0), 10);
            }
            // L'étiquette ovale, sur chaque flanc.
            let mut sticker = Builder::new();
            for s in [-1.0f32, 1.0] {
                sticker.sphere(v(0.3, 0.3, s * 0.355), 0.075, v(1.3, 0.8, 0.2), 12);
            }
            place_plain(scene, body, &sticker, toon(0x2f7aff));
        }
        // Basket : semelle blanche, tige colorée, lacets.
        4 => {
            white.loft(
                Vector3::ZERO,
                &[
                    sec(-0.78, 0.1, 0.1, 0.06, 2.6),
                    sec(-0.7, 0.1, 0.36, 0.07, 3.2),
                    sec(0.7, 0.1, 0.34, 0.07, 3.2),
                    sec(0.92, 0.12, 0.12, 0.06, 2.6),
                    sec(0.95, 0.12, 0.02, 0.02, 2.0),
                ],
                d,
            );
            main.loft(
                Vector3::ZERO,
                &[
                    sec(-0.72, 0.4, 0.08, 0.12, 2.4),
                    sec(-0.66, 0.36, 0.3, 0.22, 2.8),
                    sec(-0.2, 0.26, 0.32, 0.14, 2.8),
                    sec(0.6, 0.2, 0.3, 0.08, 2.6),
                    sec(0.88, 0.18, 0.12, 0.05, 2.4),
                    sec(0.9, 0.18, 0.02, 0.02, 2.0),
                ],
                d,
            );
            for k in 0..4 {
                let x = 0.1 + k as f32 * 0.12;
                white.pipe(
                    &[
                        v(x, 0.31 - k as f32 * 0.02, -0.18),
                        v(x + 0.04, 0.34 - k as f32 * 0.02, 0.0),
                        v(x, 0.31 - k as f32 * 0.02, 0.18),
                    ],
                    &[0.018; 3],
                    6,
                );
            }
            // La languette à l'arrière, un bout renforcé blanc, la bande de semelle et
            // une virgule sur chaque flanc.
            second.sphere(v(-0.7, 0.52, 0.0), 0.1, v(0.45, 1.25, 1.1), 12);
            white.sphere(v(0.74, 0.19, 0.0), 0.15, v(1.25, 0.55, 1.15), d / 2 + 4);
            let mut swoosh = Builder::new();
            for s in [-1.0f32, 1.0] {
                let stripe: Vec<Vector3> = (0..10)
                    .map(|k| {
                        let f = k as f32 / 9.0;
                        let z = s * (0.33 - f * 0.04);
                        v(-0.5 + f * 0.9, 0.3 - f * 0.1 + (f * PI).sin() * 0.05, z)
                    })
                    .collect();
                swoosh.pipe(
                    &stripe,
                    &[
                        0.012, 0.03, 0.04, 0.04, 0.036, 0.03, 0.024, 0.018, 0.012, 0.004,
                    ],
                    8,
                );
            }
            let band: Vec<Vector3> = (0..=40)
                .map(|k| {
                    let a = k as f32 / 40.0 * TAU;
                    v(0.08 + a.cos() * 0.84, 0.17, a.sin() * 0.37)
                })
                .collect();
            swoosh.pipe(&band, &[0.018; 41], 6);
            place_plain(scene, body, &swoosh, lacquer(spec.second));
        }
        // Hot-dog : deux moitiés de pain, une saucisse, un zigzag de sauce.
        5 => {
            for s in [-1.0f32, 1.0] {
                main.loft(
                    v(0.0, 0.0, s * 0.2),
                    &[
                        sec(-0.8, 0.24, 0.05, 0.05, 2.0),
                        sec(-0.7, 0.26, 0.16, 0.14, 2.2),
                        sec(0.7, 0.26, 0.16, 0.14, 2.2),
                        sec(0.8, 0.24, 0.05, 0.05, 2.0),
                    ],
                    d,
                );
            }
            second.pipe(
                &[
                    v(-0.98, 0.34, 0.0),
                    v(-0.5, 0.36, 0.0),
                    v(0.5, 0.36, 0.0),
                    v(0.98, 0.34, 0.0),
                ],
                &[0.1, 0.12, 0.12, 0.1],
                d,
            );
            let zig: Vec<Vector3> = (0..15)
                .map(|k| {
                    let f = k as f32 / 14.0;
                    v(-0.8 + f * 1.6, 0.47, if k % 2 == 0 { -0.08 } else { 0.08 })
                })
                .collect();
            let mut sauce = Builder::new();
            sauce.pipe(&zig, &[0.022; 15], 6);
            place(scene, body, &sauce, shiny(0xffd23f));
        }
        // Théière : panse ronde, couvercle, bec et anse.
        6 => {
            // La panse est ouverte en haut : le pilote s'y installe.
            let (pc, pr, ps) = (v(-0.05, 0.36, 0.0), 0.42, v(1.6, 0.7, 1.1));
            main.patch(pc, pr, ps, (-PI, PI), (0.72, PI), 0.03, d + 8);
            let rim: Vec<Vector3> = (0..=40)
                .map(|k| {
                    let a = k as f32 / 40.0 * TAU;
                    pc + v(
                        pr * ps.x * 0.72f32.sin() * a.cos(),
                        pr * ps.y * 0.72f32.cos(),
                        pr * ps.z * 0.72f32.sin() * a.sin(),
                    )
                })
                .collect();
            second.pipe(&rim, &[0.03; 41], 8);
            // Le couvercle, posé en arrière comme un dossier.
            second.sphere(v(-0.62, 0.66, 0.0), 0.15, v(0.45, 1.0, 1.0), d / 2 + 2);
            white.sphere(v(-0.64, 0.82, 0.0), 0.04, v(1.0, 1.0, 1.0), 8);
            second.pipe(
                &[v(0.55, 0.34, 0.0), v(0.78, 0.42, 0.0), v(0.92, 0.58, 0.0)],
                &[0.08, 0.06, 0.045],
                12,
            );
            let handle: Vec<Vector3> = (0..=12)
                .map(|k| {
                    let a = -PI / 2.0 + k as f32 / 12.0 * PI;
                    v(-0.66 - a.cos() * 0.18, 0.4 + a.sin() * 0.16, 0.0)
                })
                .collect();
            second.pipe(&handle, &[0.035; 13], 8);
        }
        // Requin : corps fuselé, ventre clair, aileron, dents.
        7 => {
            main.loft(
                Vector3::ZERO,
                &[
                    sec(-0.95, 0.32, 0.03, 0.04, 2.0),
                    sec(-0.7, 0.3, 0.2, 0.16, 2.2),
                    sec(0.0, 0.3, 0.36, 0.2, 2.4),
                    sec(0.6, 0.28, 0.3, 0.16, 2.4),
                    sec(0.95, 0.24, 0.08, 0.06, 2.0),
                    sec(1.0, 0.24, 0.01, 0.01, 2.0),
                ],
                d,
            );
            white.loft(
                Vector3::ZERO,
                &[
                    sec(-0.6, 0.18, 0.05, 0.03, 2.0),
                    sec(-0.4, 0.17, 0.25, 0.06, 2.4),
                    sec(0.6, 0.17, 0.26, 0.07, 2.4),
                    sec(0.9, 0.18, 0.05, 0.03, 2.0),
                ],
                d,
            );
            second.loft(
                v(-0.55, 0.5, 0.0),
                &[
                    sec(-0.15, 0.0, 0.012, 0.01, 2.0),
                    sec(-0.12, 0.05, 0.02, 0.06, 2.0),
                    sec(0.12, 0.0, 0.012, 0.02, 2.0),
                ],
                d / 2,
            );
            second.loft(
                v(-0.55, 0.88, 0.0),
                &[
                    sec(-0.25, 0.0, 0.01, 0.01, 2.0),
                    sec(-0.18, -0.1, 0.02, 0.18, 2.2),
                    sec(0.1, -0.3, 0.015, 0.03, 2.0),
                ],
                d / 2,
            );
            second.loft(
                v(-1.02, 0.36, 0.0),
                &[
                    sec(0.0, 0.0, 0.01, 0.2, 2.0),
                    sec(0.12, 0.0, 0.02, 0.08, 2.0),
                    sec(0.14, 0.0, 0.01, 0.01, 2.0),
                ],
                d / 2,
            );
            for k in 0..7 {
                let z = -0.15 + k as f32 * 0.05;
                white.pipe(&[v(0.88, 0.22, z), v(0.9, 0.16, z)], &[0.016, 0.002], 5);
            }
            for s in [-1.0f32, 1.0] {
                dark.sphere(v(0.7, 0.33, s * 0.24), 0.035, v(1.0, 1.0, 0.5), 8);
            }
        }
        // Buggy : arceau, gros pare-chocs, phares.
        8 => {
            main.pipe(
                &[
                    v(-0.55, 0.15, -0.3),
                    v(-0.6, 0.85, -0.25),
                    v(-0.55, 0.95, 0.0),
                    v(-0.6, 0.85, 0.25),
                    v(-0.55, 0.15, 0.3),
                ],
                &[0.035; 5],
                10,
            );
            main.pipe(
                &[
                    v(-0.6, 0.85, -0.25),
                    v(0.05, 0.75, -0.22),
                    v(0.4, 0.25, -0.25),
                ],
                &[0.03; 3],
                10,
            );
            main.pipe(
                &[v(-0.6, 0.85, 0.25), v(0.05, 0.75, 0.22), v(0.4, 0.25, 0.25)],
                &[0.03; 3],
                10,
            );
            second.loft(
                Vector3::ZERO,
                &[
                    sec(-0.7, 0.24, 0.06, 0.06, 2.0),
                    sec(-0.62, 0.25, 0.34, 0.1, 2.6),
                    sec(0.5, 0.25, 0.32, 0.1, 2.6),
                    sec(0.62, 0.24, 0.06, 0.06, 2.0),
                ],
                d,
            );
            chrome.pipe(
                &[
                    v(0.6, 0.2, -0.45),
                    v(0.82, 0.22, -0.35),
                    v(0.85, 0.24, 0.0),
                    v(0.82, 0.22, 0.35),
                    v(0.6, 0.2, 0.45),
                ],
                &[0.04; 5],
                10,
            );
            for s in [-1.0f32, 1.0] {
                let mut lamp = Builder::new();
                lamp.sphere(v(0.62, 0.36, s * 0.2), 0.06, v(0.6, 1.0, 1.0), 12);
                place(
                    scene,
                    body,
                    &lamp,
                    MeshStandardMaterial::new()
                        .color(0xfff6c8)
                        .emissive(0xffe080),
                );
            }
        }
        // Soucoupe : disque, anneau lumineux, bulle de verre.
        _ => {
            let disc: Vec<Vector3> = (0..=40)
                .map(|k| {
                    let a = k as f32 / 40.0 * TAU;
                    v(0.72 * a.cos(), 0.3, 0.72 * a.sin())
                })
                .collect();
            main.sweep_flat(&disc, &[(0.09, 0.22); 41], 2.2, d);
            main.sphere(v(0.0, 0.3, 0.0), 0.6, v(1.0, 0.22, 1.0), d);
            let mut ring = Builder::new();
            let glow: Vec<Vector3> = (0..=40)
                .map(|k| {
                    let a = k as f32 / 40.0 * TAU;
                    v(0.86 * a.cos(), 0.3, 0.86 * a.sin())
                })
                .collect();
            ring.pipe(&glow, &[0.03; 41], 8);
            // Une guirlande d'ampoules qui alterne deux couleurs.
            let mut bulbs = [Builder::new(), Builder::new()];
            for k in 0..14 {
                let a = k as f32 / 14.0 * TAU;
                bulbs[k % 2].sphere(
                    v(0.86 * a.cos(), 0.33, 0.86 * a.sin()),
                    0.045,
                    v(1.0, 1.0, 1.0),
                    10,
                );
            }
            for (b, color) in bulbs.iter().zip([0xffd23f, 0xff2e88]) {
                place_plain(
                    scene,
                    body,
                    b,
                    MeshStandardMaterial::new()
                        .color(color)
                        .emissive(color)
                        .roughness(0.3),
                );
            }
            place(
                scene,
                body,
                &ring,
                MeshStandardMaterial::new()
                    .color(spec.second)
                    .emissive(spec.second)
                    .roughness(0.3),
            );
            let mut dome = Builder::new();
            dome.patch(
                v(-0.1, 0.38, 0.0),
                0.62,
                v(1.0, 1.0, 1.0),
                (-PI, PI),
                (0.0, 1.45),
                0.0,
                d,
            );
            glass = Some(dome);
        }
    }

    // Deux pots d'échappement chromés à l'arrière des karts « moteur ».
    if matches!(spec.shape, 0 | 4 | 8) {
        for z in [-0.13f32, 0.13] {
            chrome.pipe(
                &[v(-0.45, 0.22, z), v(-0.72, 0.26, z), v(-0.86, 0.3, z * 1.2)],
                &[0.03, 0.03, 0.04],
                10,
            );
            dark.tube(v(-0.86, 0.3, z * 1.2), v(-0.87, 0.3, z * 1.2), 0.03, 10);
        }
    }

    // Le décor : aileron, fanion, phares, gyrophare.
    match spec.decor {
        1 => {
            second.loft(
                v(-0.8, 0.62, 0.0),
                &[
                    sec(-0.08, 0.0, 0.02, 0.01, 2.0),
                    sec(-0.06, 0.0, 0.36, 0.025, 4.0),
                    sec(0.08, 0.02, 0.36, 0.015, 4.0),
                    sec(0.1, 0.02, 0.02, 0.01, 2.0),
                ],
                d / 2,
            );
            for s in [-1.0f32, 1.0] {
                dark.tube(v(-0.72, 0.25, s * 0.22), v(-0.8, 0.62, s * 0.22), 0.015, 6);
            }
        }
        2 => {
            chrome.tube(v(-0.62, 0.3, 0.28), v(-0.66, 1.15, 0.28), 0.012, 6);
            let mut flag = Builder::new();
            flag.cuboid(v(-0.8, 1.06, 0.28), v(0.14, 0.08, 0.005), 0.0);
            place(scene, body, &flag, toon(spec.second));
        }
        3 => {
            for s in [-1.0f32, 1.0] {
                let mut lamp = Builder::new();
                lamp.sphere(v(0.7, 0.3, s * 0.2), 0.05, v(0.5, 1.0, 1.0), 10);
                place(
                    scene,
                    body,
                    &lamp,
                    MeshStandardMaterial::new()
                        .color(0xfff6c8)
                        .emissive(0xffe080),
                );
            }
        }
        4 => {
            let mut siren = Builder::new();
            siren.sphere(v(-0.62, 0.72, 0.0), 0.07, v(1.0, 0.8, 1.0), 12);
            chrome.tube(v(-0.6, 0.3, 0.0), v(-0.62, 0.66, 0.0), 0.015, 6);
            place(
                scene,
                body,
                &siren,
                MeshStandardMaterial::new()
                    .color(spec.second)
                    .emissive(spec.second),
            );
        }
        _ => {}
    }

    let paint = vec![place(scene, body, &main, lacquer(spec.main))];
    if !second.is_empty() {
        place(scene, body, &second, lacquer(spec.second));
    }
    if !white.is_empty() {
        place(scene, body, &white, shiny(0xf8f8fc));
    }
    place(scene, body, &dark, toon(0x2b2b34));
    if !chrome.is_empty() {
        place(
            scene,
            body,
            &chrome,
            MeshStandardMaterial::new()
                .color(0xd8dce6)
                .roughness(0.2)
                .metalness(0.8),
        );
    }

    // Le pilote.
    let pilot = scene.add_to(body, Group::new());
    character(scene, pilot, driver % 50, POSE, d);
    if let Some(dome) = glass {
        place_plain(
            scene,
            body,
            &dome,
            MeshStandardMaterial::new()
                .color(0xb8f0ff)
                .roughness(0.05)
                .transparent(true)
                .opacity(0.28),
        );
    }

    // Les roues.
    let mut spinners = Vec::new();
    let mut steer = Vec::new();
    for (x, y, z) in [REAR, FRONT] {
        for s in [-1.0f32, 1.0] {
            let front = x > 0.0;
            let (r, w) = if front {
                (FRONT.1, 0.18)
            } else {
                (REAR.1, 0.22)
            };
            let lift = if spec.wheels == 2 { r * 0.35 } else { 0.0 };
            let at = v(x, y + lift, s * z);
            let parent = if front {
                let p = scene.add_to(root, Group::new());
                scene[p].position = at;
                steer.push(p);
                p
            } else {
                root
            };
            let wheel = toon_wheel(
                scene,
                parent,
                if front { Vector3::ZERO } else { at },
                r,
                w,
                spec.wheels,
                spec.second,
                s,
            );
            spinners.push(wheel);
        }
    }
    if spec.wheels == 2 {
        scene[body].position.y = FRONT.1 * 0.35;
    }

    let dummy = scene.add_to(root, Group::new());
    let fx = kart3d::effects(scene, body);
    let mut out = Kart {
        root,
        body,
        paint,
        bodies: [dummy; 3],
        wheels: [[dummy; 4]; 3],
        wheel_sets: [dummy; 3],
        axle: dummy,
        steer,
        wheel: wheel_group,
        spoilers: [dummy; 3],
        fx,
        driver: pilot,
        spinners,
        look: Look {
            body: 9,
            ..Look::default()
        },
    };
    out.set_look(scene, Look::default());
    scene[dummy].visible = true;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_and_kart_builds() {
        for i in 0..50 {
            let mut scene = Scene::new();
            let kart = build(&mut scene, i, i, 10);
            assert_eq!(kart.spinners.len(), 4, "kart {i}");
            assert_eq!(kart.steer.len(), 2);
            kart.spin(&mut scene, 1.0);
            kart.steer(&mut scene, 0.2);
            assert!(scene.len() > 20, "kart {i} : {} objets", scene.len());
        }
    }
}
