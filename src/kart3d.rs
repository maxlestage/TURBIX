//! Les karts en 3D : chaque pièce est modélisée en Rust (profils lissés, tubes, sphères,
//! pneus tournés), puis les pièces d'un même matériau sont fusionnées en un seul
//! maillage, pour qu'un kart complet reste léger à dessiner sur un téléphone.
//!
//! Le kart regarde vers `+x`, l'essieu est selon `z`, le sol est à `y = 0` ; les
//! dimensions sont en mètres. Rien ici ne dépend du navigateur : le kart se construit
//! et se teste aussi sur le serveur.

use std::f32::consts::{PI, TAU};

use paquets::scene::{
    BufferGeometry, Geometry, Group, Material, Mesh, MeshBasicMaterial, MeshStandardMaterial,
    ObjectId, Scene, Vector3,
};

// ----- Géométrie ----------------------------------------------------------------------

/// Une section d'un profil lissé : à l'abscisse `x`, une superellipse de demi-largeur
/// `w` (selon `z`) et de demi-hauteur `h` (selon `y`), centrée en `y`. `n` : 2 pour une
/// ellipse, plus pour un rectangle aux coins arrondis.
#[derive(Clone, Copy)]
pub struct Section {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub n: f32,
}

pub const fn sec(x: f32, y: f32, w: f32, h: f32, n: f32) -> Section {
    Section { x, y, w, h, n }
}

fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Des triangles accumulés, chacun tourné vers l'extérieur de la pièce qui l'a ajouté.
#[derive(Default)]
pub struct Builder {
    positions: Vec<f32>,
    indices: Vec<u32>,
}

impl Builder {
    pub fn new() -> Builder {
        Builder::default()
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    fn vertex(&mut self, p: Vector3) -> u32 {
        let i = (self.positions.len() / 3) as u32;
        self.positions.extend_from_slice(&[p.x, p.y, p.z]);
        i
    }

    fn point(&self, i: u32) -> Vector3 {
        let i = i as usize * 3;
        v(
            self.positions[i],
            self.positions[i + 1],
            self.positions[i + 2],
        )
    }

    /// Ajoute le triangle `a b c`, retourné si sa face ne regarde pas dans le sens de
    /// `outward(centre du triangle)`.
    fn tri(&mut self, a: u32, b: u32, c: u32, outward: &dyn Fn(Vector3) -> Vector3) {
        let (pa, pb, pc) = (self.point(a), self.point(b), self.point(c));
        let normal = (pb - pa).cross(pc - pa);
        let center = (pa + pb + pc) * (1.0 / 3.0);
        if normal.dot(outward(center)) >= 0.0 {
            self.indices.extend_from_slice(&[a, b, c]);
        } else {
            self.indices.extend_from_slice(&[a, c, b]);
        }
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32, outward: &dyn Fn(Vector3) -> Vector3) {
        self.tri(a, b, c, outward);
        self.tri(a, c, d, outward);
    }

    /// Un profil lissé, décalé de `offset`, éventuellement en miroir (`mirror_z`).
    pub fn loft(&mut self, offset: Vector3, sections: &[Section], segments: u32) -> &mut Self {
        let ring = |s: &Section, k: u32| {
            let t = k as f32 / segments as f32 * TAU;
            let (c, si) = (t.cos(), t.sin());
            let e = 2.0 / s.n;
            v(
                s.x,
                s.y + s.h * si.signum() * si.abs().powf(e),
                s.w * c.signum() * c.abs().powf(e),
            ) + offset
        };
        let start = (self.positions.len() / 3) as u32;
        for s in sections {
            for k in 0..segments {
                let p = ring(s, k);
                self.vertex(p);
            }
        }
        let (x0, x1) = (
            sections[0].x + offset.x,
            sections[sections.len() - 1].x + offset.x,
        );
        let axis = move |p: Vector3| {
            // Le centre de la section à la hauteur de ce point.
            let x = p.x.clamp(x0 + 0.01, x1 - 0.01);
            let t = ((x - x0) / (x1 - x0).max(1e-4)).clamp(0.0, 1.0);
            let mut y = sections[0].y;
            for w in sections.windows(2) {
                let (a, b) = (w[0], w[1]);
                let (ax, bx) = (a.x + offset.x, b.x + offset.x);
                if x >= ax && x <= bx {
                    let f = (x - ax) / (bx - ax).max(1e-4);
                    y = a.y + (b.y - a.y) * f;
                }
            }
            let _ = t;
            p - v(x, y + offset.y, offset.z)
        };
        for i in 0..sections.len() as u32 - 1 {
            for k in 0..segments {
                let a = start + i * segments + k;
                let b = start + i * segments + (k + 1) % segments;
                let c = start + (i + 1) * segments + (k + 1) % segments;
                let d = start + (i + 1) * segments + k;
                self.quad(a, b, c, d, &axis);
            }
        }
        // Les deux bouts, fermés.
        for (index, s) in [
            (0usize, sections[0]),
            (sections.len() - 1, sections[sections.len() - 1]),
        ] {
            let center = self.vertex(v(s.x, s.y, 0.0) + offset);
            let base = start + index as u32 * segments;
            let sign = if index == 0 { -1.0 } else { 1.0 };
            for k in 0..segments {
                self.tri(center, base + k, base + (k + 1) % segments, &move |_| {
                    v(sign, 0.0, 0.0)
                });
            }
        }
        self
    }

    /// Un tube de rayon `r` entre `a` et `b`, fermé aux deux bouts.
    pub fn tube(&mut self, a: Vector3, b: Vector3, r: f32, segments: u32) -> &mut Self {
        let d = (b - a).normalize();
        let helper = if d.y.abs() < 0.9 {
            v(0.0, 1.0, 0.0)
        } else {
            v(1.0, 0.0, 0.0)
        };
        let u = d.cross(helper).normalize();
        let w = d.cross(u).normalize();
        let start = (self.positions.len() / 3) as u32;
        for end in [a, b] {
            for k in 0..segments {
                let t = k as f32 / segments as f32 * TAU;
                let p = end + u * (r * t.cos()) + w * (r * t.sin());
                self.vertex(p);
            }
        }
        let axis = move |p: Vector3| {
            let t = (p - a).dot(d).clamp(0.001, (b - a).length() - 0.001);
            p - (a + d * t)
        };
        for k in 0..segments {
            let k2 = (k + 1) % segments;
            self.quad(
                start + k,
                start + k2,
                start + segments + k2,
                start + segments + k,
                &axis,
            );
        }
        for (end, base, sign) in [(a, start, -1.0f32), (b, start + segments, 1.0)] {
            let c = self.vertex(end);
            for k in 0..segments {
                self.tri(c, base + k, base + (k + 1) % segments, &move |_| d * sign);
            }
        }
        self
    }

    /// Une sphère (ou un ellipsoïde, avec `scale`).
    pub fn sphere(&mut self, c: Vector3, r: f32, scale: Vector3, segments: u32) -> &mut Self {
        let rings = segments / 2;
        let start = (self.positions.len() / 3) as u32;
        for j in 0..=rings {
            let phi = j as f32 / rings as f32 * PI;
            for k in 0..segments {
                let t = k as f32 / segments as f32 * TAU;
                let p = v(
                    r * phi.sin() * t.cos() * scale.x,
                    r * phi.cos() * scale.y,
                    r * phi.sin() * t.sin() * scale.z,
                );
                self.vertex(c + p);
            }
        }
        let out = move |p: Vector3| p - c;
        for j in 0..rings {
            for k in 0..segments {
                let k2 = (k + 1) % segments;
                let a = start + j * segments + k;
                let b = start + j * segments + k2;
                let cc = start + (j + 1) * segments + k2;
                let d = start + (j + 1) * segments + k;
                self.quad(a, b, cc, d, &out);
            }
        }
        self
    }

    /// Un pavé de demi-tailles `half`, tourné de `angle` autour de `z`.
    pub fn cuboid(&mut self, c: Vector3, half: Vector3, angle: f32) -> &mut Self {
        let (s, co) = angle.sin_cos();
        let rot = move |p: Vector3| v(p.x * co - p.y * s, p.x * s + p.y * co, p.z);
        let faces: [(Vector3, Vector3, Vector3); 6] = [
            (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)),
            (v(-1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)),
            (v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
            (v(0.0, -1.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
            (v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)),
            (v(0.0, 0.0, -1.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)),
        ];
        let scale = |p: Vector3| v(p.x * half.x, p.y * half.y, p.z * half.z);
        for (n, a, b) in faces {
            let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            let ids: Vec<u32> = corners
                .iter()
                .map(|&(i, j)| {
                    let p = c + rot(scale(n + a * i + b * j));
                    self.vertex(p)
                })
                .collect();
            let normal = rot(n);
            self.quad(ids[0], ids[1], ids[2], ids[3], &move |_| normal);
        }
        self
    }

    /// Un pneu autour de l'axe `z`, centré en `c` : rayon extérieur `r`, rayon de la
    /// jante `inner`, largeur `width`, épaule arrondie `round`.
    pub fn tire(
        &mut self,
        c: Vector3,
        r: f32,
        inner: f32,
        width: f32,
        round: f32,
        segments: u32,
    ) -> &mut Self {
        // Le profil (rayon, z), du flanc intérieur au flanc extérieur, aux épaules
        // arrondies.
        let hw = width / 2.0;
        let mut profile = vec![(inner, -hw)];
        for i in 0..=4 {
            let a = i as f32 / 4.0 * (PI / 2.0);
            profile.push((r - round + round * a.sin(), -hw + round - round * a.cos()));
        }
        for i in 0..=4 {
            let a = i as f32 / 4.0 * (PI / 2.0);
            profile.push((r - round + round * a.cos(), hw - round + round * a.sin()));
        }
        profile.push((inner, hw));
        let start = (self.positions.len() / 3) as u32;
        let count = profile.len() as u32;
        for k in 0..segments {
            let t = k as f32 / segments as f32 * TAU;
            for &(pr, pz) in &profile {
                self.vertex(c + v(pr * t.cos(), pr * t.sin(), pz));
            }
        }
        let mid = (r + inner) / 2.0;
        let out = move |p: Vector3| {
            let q = p - c;
            let radial = v(q.x, q.y, 0.0).normalize();
            q - radial * mid
        };
        for k in 0..segments {
            let k2 = (k + 1) % segments;
            for i in 0..count - 1 {
                let a = start + k * count + i;
                let b = start + k * count + i + 1;
                let cc = start + k2 * count + i + 1;
                let d = start + k2 * count + i;
                self.quad(a, b, cc, d, &out);
            }
        }
        self
    }

    /// Une bande posée à plat le long d'une courbe fermée : pour chaque segment `i` que
    /// garde `keep`, un quadrilatère entre les décalages latéraux `from` et `to`, à la
    /// hauteur `y`.
    pub fn ribbon(
        &mut self,
        path: &[Vector3],
        from: f32,
        to: f32,
        y: f32,
        keep: impl Fn(usize) -> bool,
    ) -> &mut Self {
        let n = path.len();
        let normal = |i: usize| {
            let d = (path[(i + 1) % n] - path[(i + n - 1) % n]).normalize();
            v(-d.z, 0.0, d.x)
        };
        for i in 0..n {
            if !keep(i) {
                continue;
            }
            let j = (i + 1) % n;
            let (ni, nj) = (normal(i), normal(j));
            let lift = v(0.0, y, 0.0);
            let a = self.vertex(path[i] + ni * from + lift);
            let b = self.vertex(path[i] + ni * to + lift);
            let c = self.vertex(path[j] + nj * to + lift);
            let d = self.vertex(path[j] + nj * from + lift);
            self.quad(a, b, c, d, &|_| v(0.0, 1.0, 0.0));
        }
        self
    }

    /// Un disque plein autour de l'axe `z` (une jante), d'épaisseur `depth`.
    pub fn disc(&mut self, c: Vector3, r: f32, depth: f32, segments: u32) -> &mut Self {
        self.tube(
            c - v(0.0, 0.0, depth / 2.0),
            c + v(0.0, 0.0, depth / 2.0),
            r,
            segments,
        )
    }

    pub fn build(&self) -> Geometry {
        BufferGeometry::new(
            self.positions.clone(),
            Vec::new(),
            Vec::new(),
            self.indices.clone(),
        )
    }
}

// ----- Le kart ------------------------------------------------------------------------

/// Les choix du garage : carrosserie, roues, aileron, effet de turbo.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Look {
    pub body: usize,
    pub wheels: usize,
    pub spoiler: usize,
    pub fx: usize,
}

/// Les pièces d'un kart dans une scène, pour l'animer et le repeindre.
pub struct Kart {
    pub root: ObjectId,
    /// Ce qui rebondit sur la suspension (tout sauf les roues).
    pub body: ObjectId,
    /// Les maillages peints, à recolorer.
    pub paint: Vec<ObjectId>,
    /// Les carrosseries, une par choix.
    pub bodies: [ObjectId; 3],
    /// Les jeux de roues (arrière gauche, arrière droite, avant gauche, avant droite),
    /// un par choix ; chaque roue tourne autour de `z`.
    pub wheels: [[ObjectId; 4]; 3],
    /// Les jeux de roues, un par choix.
    pub wheel_sets: [ObjectId; 3],
    /// Les pivots de direction des roues avant (autour de `y`).
    pub steer: Vec<ObjectId>,
    /// Les ailerons, un par choix (le premier est vide).
    pub spoilers: [ObjectId; 3],
    /// Les effets de turbo, un par choix.
    pub fx: [ObjectId; 3],
    /// Le pilote (tête et bras), qui se penche dans les virages.
    pub driver: ObjectId,
    pub look: Look,
}

const REAR_X: f32 = -0.66;
const FRONT_X: f32 = 0.66;
const TRACK: f32 = 0.7;
const REAR_R: f32 = 0.3;
const FRONT_R: f32 = 0.25;

fn standard(color: u32, roughness: f32, metalness: f32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
        .metalness(metalness)
}

fn add_mesh(
    scene: &mut Scene,
    parent: ObjectId,
    geometry: Geometry,
    material: impl Into<Material>,
    shadow: bool,
) -> ObjectId {
    let id = scene.add_to(parent, Mesh::new(geometry, material));
    scene[id].cast_shadow = shadow;
    id
}

/// Une roue : pneu, jante, rayons et moyeu, autour de son propre centre.
#[allow(clippy::too_many_arguments)]
fn wheel(
    scene: &mut Scene,
    parent: ObjectId,
    at: Vector3,
    r: f32,
    width: f32,
    kind: usize,
    outer: f32,
    detail: u32,
) -> ObjectId {
    let pivot = scene.add_to(parent, Group::new());
    scene[pivot].position = at;
    let (r, width) = match kind {
        1 => (r * 1.12, width * 1.2),
        _ => (r, width),
    };
    let rim_r = r * 0.62;
    let mut tire = Builder::new();
    tire.tire(Vector3::ZERO, r, rim_r * 0.95, width, r * 0.28, detail);
    if kind == 1 {
        // Des crampons tout autour.
        for k in 0..14 {
            let t = k as f32 / 14.0 * TAU;
            let p = v(t.cos() * (r - 0.01), t.sin() * (r - 0.01), 0.0);
            tire.cuboid(p, v(0.035, 0.035, width * 0.42), t);
        }
    }
    add_mesh(
        scene,
        pivot,
        tire.build(),
        standard(0x17122b, 0.92, 0.0),
        true,
    );
    let mut rim = Builder::new();
    let face = outer * (width / 2.0 - 0.02);
    rim.disc(v(0.0, 0.0, face * 0.4), rim_r, width * 0.55, detail);
    let rim_material = match kind {
        2 => standard(0x2fe6ff, 0.25, 0.3).emissive(0x1fb8d0),
        1 => standard(0xffd23f, 0.4, 0.3),
        _ => standard(0xd8d3ea, 0.25, 0.55),
    };
    add_mesh(scene, pivot, rim.build(), rim_material, false);
    let mut spokes = Builder::new();
    for k in 0..5 {
        let t = k as f32 / 5.0 * TAU;
        spokes.tube(
            v(0.0, 0.0, face),
            v(t.cos() * rim_r * 0.9, t.sin() * rim_r * 0.9, face),
            0.022,
            6,
        );
    }
    spokes.disc(v(0.0, 0.0, face), rim_r * 0.28, 0.05, 12);
    add_mesh(
        scene,
        pivot,
        spokes.build(),
        standard(0x2b2350, 0.4, 0.6),
        false,
    );
    pivot
}

/// Les trois carrosseries : fusée, buggy, bolide. Renvoie la géométrie peinte.
fn body_paint(kind: usize, detail: u32) -> Geometry {
    let mut b = Builder::new();
    match kind {
        // Fusée : un long nez effilé, des pontons ronds.
        0 => {
            b.loft(
                Vector3::ZERO,
                &[
                    sec(-0.98, 0.32, 0.06, 0.05, 3.0),
                    sec(-0.9, 0.32, 0.3, 0.14, 3.5),
                    sec(-0.45, 0.31, 0.38, 0.15, 3.5),
                    sec(0.1, 0.29, 0.33, 0.13, 3.0),
                    sec(0.6, 0.25, 0.24, 0.1, 2.6),
                    sec(1.0, 0.22, 0.12, 0.06, 2.2),
                    sec(1.16, 0.21, 0.02, 0.02, 2.0),
                ],
                detail,
            );
            for z in [-0.5f32, 0.5] {
                b.loft(
                    v(0.0, 0.0, z),
                    &[
                        sec(-0.36, 0.23, 0.02, 0.02, 2.0),
                        sec(-0.28, 0.23, 0.1, 0.1, 2.4),
                        sec(0.22, 0.22, 0.1, 0.09, 2.4),
                        sec(0.36, 0.21, 0.02, 0.02, 2.0),
                    ],
                    detail / 2,
                );
            }
            // Le carénage avant, large, entre les roues.
            b.loft(
                Vector3::ZERO,
                &[
                    sec(0.9, 0.17, 0.02, 0.02, 2.0),
                    sec(0.95, 0.17, 0.66, 0.07, 4.0),
                    sec(1.12, 0.16, 0.6, 0.06, 4.0),
                    sec(1.18, 0.16, 0.02, 0.02, 2.0),
                ],
                detail,
            );
            b.cuboid(v(0.5, 0.44, 0.0), v(0.04, 0.17, 0.26), -0.5);
        }
        // Buggy : une caisse haute et carrée.
        1 => {
            b.loft(
                Vector3::ZERO,
                &[
                    sec(-0.95, 0.36, 0.06, 0.06, 6.0),
                    sec(-0.88, 0.36, 0.42, 0.2, 6.0),
                    sec(0.3, 0.34, 0.42, 0.18, 6.0),
                    sec(0.85, 0.3, 0.34, 0.12, 5.0),
                    sec(1.02, 0.3, 0.3, 0.1, 5.0),
                    sec(1.08, 0.3, 0.02, 0.02, 2.0),
                ],
                detail,
            );
            for z in [-0.48f32, 0.48] {
                b.cuboid(v(-0.02, 0.24, z), v(0.36, 0.08, 0.07), 0.0);
            }
            b.cuboid(v(1.12, 0.2, 0.0), v(0.06, 0.06, 0.7), 0.0);
        }
        // Bolide : bas, large et en coin.
        _ => {
            b.loft(
                Vector3::ZERO,
                &[
                    sec(-1.0, 0.3, 0.04, 0.04, 3.0),
                    sec(-0.92, 0.3, 0.44, 0.12, 4.0),
                    sec(-0.3, 0.28, 0.46, 0.11, 4.0),
                    sec(0.5, 0.22, 0.4, 0.08, 3.5),
                    sec(1.15, 0.17, 0.5, 0.04, 3.0),
                    sec(1.22, 0.17, 0.02, 0.02, 2.0),
                ],
                detail,
            );
            for z in [-0.52f32, 0.52] {
                b.loft(
                    v(0.0, 0.0, z),
                    &[
                        sec(-0.38, 0.22, 0.02, 0.02, 2.0),
                        sec(-0.3, 0.22, 0.12, 0.08, 3.0),
                        sec(0.3, 0.2, 0.12, 0.06, 3.0),
                        sec(0.4, 0.2, 0.02, 0.02, 2.0),
                    ],
                    detail / 2,
                );
            }
        }
    }
    b.build()
}

/// Construit un kart dans `scene` ; `detail` règle la finesse (12 pour une course, 28
/// pour le garage).
pub fn build(scene: &mut Scene, paint: u32, look: Look, detail: u32) -> Kart {
    let detail = detail.max(8);
    let root = scene.add(Group::new());
    let body = scene.add_to(root, Group::new());
    let paint_material = || standard(paint, 0.28, 0.2);

    // Les carrosseries peintes.
    let mut paint_ids = Vec::new();
    let bodies = [0, 1, 2].map(|kind| {
        let group = scene.add_to(body, Group::new());
        let id = add_mesh(
            scene,
            group,
            body_paint(kind, detail),
            paint_material(),
            true,
        );
        paint_ids.push(id);
        group
    });
    // Le buggy a son arceau.
    let mut cage = Builder::new();
    for z in [-0.34f32, 0.34] {
        cage.tube(v(-0.62, 0.5, z), v(-0.5, 1.12, z * 0.8), 0.03, 8);
        cage.tube(v(-0.5, 1.12, z * 0.8), v(0.05, 1.05, z * 0.75), 0.03, 8);
        cage.tube(v(0.05, 1.05, z * 0.75), v(0.3, 0.5, z), 0.03, 8);
    }
    cage.tube(v(-0.5, 1.12, -0.27), v(-0.5, 1.12, 0.27), 0.03, 8);
    cage.tube(v(0.05, 1.05, -0.26), v(0.05, 1.05, 0.26), 0.03, 8);
    add_mesh(
        scene,
        bodies[1],
        cage.build(),
        standard(0x2b2350, 0.35, 0.6),
        true,
    );

    // Le châssis : plancher, essieux, pare-chocs, siège (sombres) et pièces chromées.
    let mut dark = Builder::new();
    dark.cuboid(v(0.0, 0.14, 0.0), v(0.95, 0.025, 0.4), 0.0);
    dark.tube(
        v(REAR_X, REAR_R, -TRACK),
        v(REAR_X, REAR_R, TRACK),
        0.035,
        10,
    );
    dark.tube(
        v(FRONT_X, FRONT_R, -TRACK + 0.08),
        v(FRONT_X, FRONT_R, TRACK - 0.08),
        0.03,
        10,
    );
    // Le siège.
    dark.loft(
        v(-0.3, 0.0, 0.0),
        &[
            sec(-0.22, 0.46, 0.02, 0.02, 2.0),
            sec(-0.18, 0.5, 0.2, 0.2, 4.0),
            sec(-0.08, 0.42, 0.21, 0.12, 4.0),
            sec(0.12, 0.38, 0.2, 0.06, 4.0),
            sec(0.16, 0.38, 0.02, 0.02, 2.0),
        ],
        detail / 2,
    );
    // La colonne de direction.
    dark.tube(v(0.52, 0.3, 0.0), v(0.26, 0.62, 0.0), 0.025, 8);
    add_mesh(
        scene,
        body,
        dark.build(),
        standard(0x1d1838, 0.6, 0.3),
        true,
    );

    let mut chrome = Builder::new();
    // Le pare-chocs arrière et les barres latérales.
    chrome.tube(v(-1.0, 0.22, -0.62), v(-1.0, 0.22, 0.62), 0.03, 10);
    chrome.tube(v(-1.0, 0.22, -0.62), v(-0.9, 0.18, -0.4), 0.03, 8);
    chrome.tube(v(-1.0, 0.22, 0.62), v(-0.9, 0.18, 0.4), 0.03, 8);
    // Le moteur, à droite, et son échappement.
    chrome.cuboid(v(-0.6, 0.5, -0.36), v(0.15, 0.13, 0.1), 0.0);
    chrome.tube(v(-0.6, 0.66, -0.36), v(-0.6, 0.72, -0.36), 0.08, 12);
    chrome.tube(v(-0.72, 0.42, -0.3), v(-1.02, 0.5, -0.22), 0.045, 10);
    chrome.tube(v(-1.02, 0.5, -0.22), v(-1.12, 0.52, -0.22), 0.06, 12);
    add_mesh(
        scene,
        body,
        chrome.build(),
        standard(0xc9c4dc, 0.25, 0.75),
        true,
    );

    // Le volant, dans le plan perpendiculaire à la colonne.
    let mut steering = Builder::new();
    let column = (v(0.26, 0.62, 0.0) - v(0.52, 0.3, 0.0)).normalize();
    let side = v(0.0, 0.0, 1.0);
    let up = side.cross(column).normalize();
    let center = v(0.25, 0.63, 0.0);
    let n = 14;
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU;
        let b2 = (k + 1) as f32 / n as f32 * TAU;
        let p = |t: f32| center + side * (0.13 * t.cos()) + up * (0.13 * t.sin());
        steering.tube(p(a), p(b2), 0.022, 6);
    }
    steering.tube(center - side * 0.13, center + side * 0.13, 0.016, 6);
    add_mesh(
        scene,
        body,
        steering.build(),
        standard(0x140a33, 0.5, 0.2),
        false,
    );

    // Le pilote.
    let driver = scene.add_to(body, Group::new());
    let mut suit = Builder::new();
    suit.loft(
        Vector3::ZERO,
        &[
            sec(-0.5, 0.45, 0.02, 0.02, 2.0),
            sec(-0.46, 0.52, 0.2, 0.13, 2.6),
            sec(-0.36, 0.66, 0.25, 0.15, 2.6),
            sec(-0.26, 0.76, 0.22, 0.11, 2.4),
            sec(-0.22, 0.76, 0.02, 0.02, 2.0),
        ],
        detail / 2,
    );
    for z in [-0.2f32, 0.2] {
        suit.sphere(v(-0.3, 0.72, z), 0.085, v(1.0, 1.0, 1.0), 10);
        suit.tube(v(-0.3, 0.72, z), v(0.02, 0.6, z * 0.85), 0.065, 10);
        suit.tube(v(0.02, 0.6, z * 0.85), v(0.22, 0.64, z * 0.62), 0.058, 10);
        suit.sphere(v(0.02, 0.6, z * 0.85), 0.065, v(1.0, 1.0, 1.0), 10);
        // Les jambes, sous le capot.
        suit.tube(v(-0.2, 0.42, z * 0.6), v(0.45, 0.33, z * 0.55), 0.06, 8);
    }
    add_mesh(
        scene,
        driver,
        suit.build(),
        standard(0x2b2350, 0.7, 0.0),
        true,
    );
    let mut gloves = Builder::new();
    for z in [-0.2f32, 0.2] {
        gloves.sphere(v(0.23, 0.64, z * 0.62), 0.055, v(1.0, 1.0, 1.0), 8);
    }
    add_mesh(
        scene,
        driver,
        gloves.build(),
        standard(0xffffff, 0.5, 0.0),
        false,
    );
    let mut helmet = Builder::new();
    helmet.sphere(v(-0.27, 0.95, 0.0), 0.2, v(1.05, 1.0, 1.0), detail);
    let helmet_id = add_mesh(scene, driver, helmet.build(), paint_material(), true);
    paint_ids.push(helmet_id);
    let mut stripe = Builder::new();
    stripe.sphere(v(-0.27, 0.955, 0.0), 0.202, v(1.05, 1.0, 0.25), detail);
    add_mesh(
        scene,
        driver,
        stripe.build(),
        standard(0xffffff, 0.3, 0.1),
        false,
    );
    let mut visor = Builder::new();
    visor.sphere(v(-0.14, 0.93, 0.0), 0.14, v(0.72, 0.52, 1.12), detail);
    add_mesh(
        scene,
        driver,
        visor.build(),
        standard(0x0b1e3a, 0.08, 0.6).emissive(0x0a5a78),
        false,
    );

    // Le numéro, sur le panneau avant.
    let mut plate = Builder::new();
    plate.cuboid(v(0.54, 0.418, 0.0), v(0.006, 0.11, 0.17), -0.5);
    add_mesh(
        scene,
        bodies[0],
        plate.build(),
        standard(0xffffff, 0.4, 0.0),
        false,
    );

    // Les ailerons.
    let spoilers = [0, 1, 2].map(|kind| {
        let group = scene.add_to(body, Group::new());
        if kind > 0 {
            let mut wing = Builder::new();
            wing.loft(
                v(-1.02, 0.0, 0.0),
                &[
                    sec(-0.16, 0.92, 0.02, 0.01, 2.0),
                    sec(-0.13, 0.93, 0.62, 0.025, 6.0),
                    sec(0.1, 0.96, 0.62, 0.02, 6.0),
                    sec(0.14, 0.96, 0.02, 0.01, 2.0),
                ],
                detail / 2,
            );
            if kind == 2 {
                wing.loft(
                    v(-1.0, -0.2, 0.0),
                    &[
                        sec(-0.12, 0.92, 0.02, 0.01, 2.0),
                        sec(-0.1, 0.93, 0.56, 0.02, 6.0),
                        sec(0.08, 0.95, 0.56, 0.02, 6.0),
                        sec(0.11, 0.95, 0.02, 0.01, 2.0),
                    ],
                    detail / 2,
                );
            }
            let id = add_mesh(scene, group, wing.build(), paint_material(), true);
            paint_ids.push(id);
            let mut posts = Builder::new();
            for z in [-0.32f32, 0.32] {
                posts.cuboid(v(-0.98, 0.65, z), v(0.06, 0.27, 0.02), 0.25);
                posts.cuboid(v(-1.02, 0.93, z * 1.9), v(0.15, 0.08, 0.012), 0.0);
            }
            add_mesh(
                scene,
                group,
                posts.build(),
                standard(0x1d1838, 0.5, 0.4),
                true,
            );
        }
        group
    });

    // Les roues : trois jeux, un par choix. Les roues avant sont posées sur un pivot de
    // direction.
    let mut steer = Vec::new();
    let mut wheel_sets = [root; 3];
    let wheels = [0, 1, 2].map(|kind| {
        let set = scene.add_to(root, Group::new());
        wheel_sets[kind] = set;
        let mut ids = [set; 4];
        for (i, (x, z, r, w)) in [
            (REAR_X, -TRACK, REAR_R, 0.3),
            (REAR_X, TRACK, REAR_R, 0.3),
            (FRONT_X, -TRACK + 0.06, FRONT_R, 0.22),
            (FRONT_X, TRACK - 0.06, FRONT_R, 0.22),
        ]
        .into_iter()
        .enumerate()
        {
            let center = v(x, if kind == 1 { r * 1.12 } else { r }, z);
            ids[i] = if i < 2 {
                wheel(scene, set, center, r, w, kind, z.signum(), detail)
            } else {
                let pivot = scene.add_to(set, Group::new());
                scene[pivot].position = center;
                steer.push(pivot);
                wheel(scene, pivot, Vector3::ZERO, r, w, kind, z.signum(), detail)
            };
        }
        ids
    });

    // Les effets de turbo, à la sortie de l'échappement.
    let fx = [0, 1, 2].map(|kind| {
        let group = scene.add_to(body, Group::new());
        scene[group].position = v(-1.16, 0.52, -0.22);
        match kind {
            0 => {
                let mut flame = Builder::new();
                flame.loft(
                    Vector3::ZERO,
                    &[
                        sec(-0.5, 0.0, 0.01, 0.01, 2.0),
                        sec(-0.25, 0.0, 0.08, 0.08, 2.0),
                        sec(0.0, 0.0, 0.06, 0.06, 2.0),
                        sec(0.02, 0.0, 0.01, 0.01, 2.0),
                    ],
                    10,
                );
                add_mesh(
                    scene,
                    group,
                    flame.build(),
                    MeshBasicMaterial::new()
                        .color(0xff8a1f)
                        .transparent(true)
                        .opacity(0.85),
                    false,
                );
                let mut core = Builder::new();
                core.loft(
                    Vector3::ZERO,
                    &[
                        sec(-0.28, 0.0, 0.01, 0.01, 2.0),
                        sec(-0.12, 0.0, 0.045, 0.045, 2.0),
                        sec(0.0, 0.0, 0.035, 0.035, 2.0),
                        sec(0.02, 0.0, 0.01, 0.01, 2.0),
                    ],
                    10,
                );
                add_mesh(
                    scene,
                    group,
                    core.build(),
                    MeshBasicMaterial::new().color(0xfff3b0),
                    false,
                );
            }
            1 => {
                for k in 0..6 {
                    let mut spark = Builder::new();
                    spark.sphere(Vector3::ZERO, 0.025, v(1.0, 1.0, 1.0), 6);
                    let id = add_mesh(
                        scene,
                        group,
                        spark.build(),
                        MeshBasicMaterial::new().color(if k % 2 == 0 {
                            0xffd23f
                        } else {
                            0x2fe6ff
                        }),
                        false,
                    );
                    scene[id].name = "spark".into();
                }
            }
            _ => {
                for (k, color) in [0xff3d3d, 0xffd23f, 0x3dff9a, 0x2fb8ff, 0x9b5cff]
                    .into_iter()
                    .enumerate()
                {
                    let mut ribbon = Builder::new();
                    ribbon.cuboid(
                        v(-0.45, 0.06 - k as f32 * 0.03, 0.0),
                        v(0.45, 0.014, 0.05),
                        0.0,
                    );
                    add_mesh(
                        scene,
                        group,
                        ribbon.build(),
                        MeshBasicMaterial::new()
                            .color(color)
                            .transparent(true)
                            .opacity(0.85),
                        false,
                    );
                }
            }
        }
        group
    });

    let mut kart = Kart {
        root,
        body,
        paint: paint_ids,
        bodies,
        wheels,
        wheel_sets,
        steer,
        spoilers,
        fx,
        driver,
        look: Look {
            body: 9,
            ..Look::default()
        },
    };
    kart.set_look(scene, look);
    kart
}

impl Kart {
    /// Affiche les pièces choisies.
    pub fn set_look(&mut self, scene: &mut Scene, look: Look) {
        if look == self.look {
            return;
        }
        for (i, id) in self.bodies.iter().enumerate() {
            scene[*id].visible = i == look.body;
        }
        for (i, id) in self.wheel_sets.iter().enumerate() {
            scene[*id].visible = i == look.wheels;
        }
        for (i, id) in self.spoilers.iter().enumerate() {
            scene[*id].visible = i == look.spoiler;
        }
        for (i, id) in self.fx.iter().enumerate() {
            scene[*id].visible = i == look.fx;
        }
        self.look = look;
    }

    /// Change la peinture.
    pub fn set_paint(&self, scene: &mut Scene, color: u32) {
        for id in &self.paint {
            if let Some(mesh) = scene[*id].mesh_mut() {
                mesh.material.surface_mut().color = color.into();
            }
        }
    }

    /// Les roues visibles, pour les faire tourner.
    pub fn spin(&self, scene: &mut Scene, angle: f32) {
        for id in &self.wheels[self.look.wheels] {
            scene[*id].rotation.z = -angle;
        }
    }

    /// Braque les roues avant (radians, positif à gauche).
    pub fn steer(&self, scene: &mut Scene, angle: f32) {
        for id in &self.steer {
            scene[*id].rotation.y = angle;
        }
    }

    /// Montre ou cache tous les effets (le turbo n'est visible que quand il souffle).
    pub fn set_fx_visible(&self, scene: &mut Scene, on: bool) {
        for (i, id) in self.fx.iter().enumerate() {
            scene[*id].visible = on && i == self.look.fx;
        }
    }

    /// Anime l'effet de turbo choisi à l'instant `t` (secondes).
    pub fn animate_fx(&self, scene: &mut Scene, t: f32) {
        let group = self.fx[self.look.fx];
        let flicker = 0.8 + 0.35 * (t * 40.0).sin().abs();
        match self.look.fx {
            0 => {
                scene[group].scale = v(flicker, 1.0, 1.0);
            }
            1 => {
                let children: Vec<ObjectId> = scene[group].children().to_vec();
                for (k, id) in children.into_iter().enumerate() {
                    let p = (t * 2.2 + k as f32 / 6.0).fract();
                    let spread = (k as f32 * 2.4).sin();
                    scene[id].position = v(
                        -p * 0.7,
                        spread * p * 0.25 - p * p * 0.3,
                        spread.cos() * p * 0.3,
                    );
                    let s = 1.0 - p;
                    scene[id].scale = v(s, s, s);
                }
            }
            _ => {
                scene[group].position.y = 0.52 + (t * 8.0).sin() * 0.02;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kart_is_built_with_all_its_parts() {
        let mut scene = Scene::new();
        let mut kart = build(&mut scene, 0xff2e88, Look::default(), 16);
        for set in &kart.wheels {
            assert_eq!(set.len(), 4);
            let mut unique = set.to_vec();
            unique.sort_by_key(|id| format!("{id:?}"));
            unique.dedup();
            assert_eq!(unique.len(), 4, "quatre roues distinctes");
        }
        assert!(kart.paint.len() >= 5);
        assert!(scene[kart.bodies[0]].visible);
        assert!(!scene[kart.bodies[1]].visible);
        kart.set_look(
            &mut scene,
            Look {
                body: 1,
                wheels: 2,
                spoiler: 2,
                fx: 1,
            },
        );
        assert!(scene[kart.bodies[1]].visible);
        assert!(!scene[kart.bodies[0]].visible);
        assert!(scene[kart.spoilers[2]].visible);
        kart.set_paint(&mut scene, 0x2fb8ff);
        kart.spin(&mut scene, 1.0);
        kart.steer(&mut scene, 0.3);
        kart.animate_fx(&mut scene, 0.5);
    }

    #[test]
    fn faces_point_outwards() {
        let mut b = Builder::new();
        b.sphere(Vector3::ZERO, 1.0, v(1.0, 1.0, 1.0), 12);
        let g = b.build();
        // Chaque normale calculée s'éloigne du centre.
        for (p, n) in g.positions.chunks(3).zip(g.normals.chunks(3)) {
            let d = p[0] * n[0] + p[1] * n[1] + p[2] * n[2];
            assert!(d > 0.0, "{p:?} {n:?}");
        }
    }
}
