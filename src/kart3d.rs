//! Les karts en 3D, aux cotes d'un vrai kart de compétition (CIK) : châssis tubulaire,
//! carénages en plastique, moteur 125 cm³ à ailettes, pot de détente, radiateur, chaîne,
//! disque de frein, pneus slicks, jantes en magnésium et un pilote aux proportions
//! humaines. Chaque pièce est modélisée en Rust (profils, balayages, tubes, sphères,
//! pneus tournés) et les pièces d'un même matériau sont fusionnées en un seul maillage.
//! Les textures (livrée, flancs de pneus, plaque numéro, asphalte) sont calculées pixel
//! par pixel.
//!
//! Le kart regarde vers `+x`, sa droite est `+z`, le sol est à `y = 0` ; les cotes sont
//! en mètres. Rien ici ne dépend du navigateur : le kart se construit et se teste aussi
//! sur le serveur.

use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

use paquets::scene::{
    BufferGeometry, Geometry, Group, Material, Mesh, MeshBasicMaterial, MeshStandardMaterial,
    ObjectId, Scene, Texture, Vector3,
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

pub fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Un point d'une superellipse : `t` en radians, exposant `n`.
fn superellipse(t: f32, n: f32) -> (f32, f32) {
    let (s, c) = t.sin_cos();
    let e = 2.0 / n;
    (c.signum() * c.abs().powf(e), s.signum() * s.abs().powf(e))
}

/// Des triangles accumulés, chacun tourné vers l'extérieur de la pièce qui l'a ajouté,
/// avec leurs coordonnées de texture.
#[derive(Default)]
pub struct Builder {
    positions: Vec<f32>,
    uvs: Vec<f32>,
    indices: Vec<u32>,
}

impl Builder {
    pub fn new() -> Builder {
        Builder::default()
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    fn vertex_uv(&mut self, p: Vector3, u: f32, w: f32) -> u32 {
        let i = (self.positions.len() / 3) as u32;
        self.positions.extend_from_slice(&[p.x, p.y, p.z]);
        self.uvs.extend_from_slice(&[u, w]);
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

    /// Un profil lissé le long de `x`, décalé de `offset`. Texture : `u` de l'arrière à
    /// l'avant, `v` autour (0 en bas, 0,25 à droite, 0,5 en haut, 0,75 à gauche).
    pub fn loft(&mut self, offset: Vector3, sections: &[Section], segments: u32) -> &mut Self {
        let path: Vec<Vector3> = sections.iter().map(|s| v(s.x, s.y, 0.0) + offset).collect();
        let sizes: Vec<(f32, f32)> = sections.iter().map(|s| (s.w, s.h)).collect();
        let n = sections.iter().map(|s| s.n).sum::<f32>() / sections.len() as f32;
        self.sweep_with(
            &path,
            &sizes,
            n,
            segments,
            Some(v(1.0, 0.0, 0.0)),
            true,
            None,
        )
    }

    /// Un balayage le long d'une courbe à plat (vue de dessus) : chaque section a une
    /// demi-hauteur `sizes[i].0` (selon `y`) et une demi-épaisseur `sizes[i].1`, à
    /// l'horizontale. Pour les carénages qui s'enroulent (nez, pare-chocs).
    pub fn sweep_flat(
        &mut self,
        path: &[Vector3],
        sizes: &[(f32, f32)],
        n: f32,
        segments: u32,
    ) -> &mut Self {
        self.sweep_with(path, sizes, n, segments, None, true, Some(v(0.0, 1.0, 0.0)))
    }

    /// Un balayage : une superellipse (demi-tailles `sizes[i]`, exposant `n`) le long du
    /// chemin `path`, fermée aux deux bouts. La largeur suit `z` (ou `y` si le chemin est
    /// selon `z`), la hauteur est perpendiculaire.
    pub fn sweep(
        &mut self,
        path: &[Vector3],
        sizes: &[(f32, f32)],
        n: f32,
        segments: u32,
    ) -> &mut Self {
        self.sweep_with(path, sizes, n, segments, None, true, None)
    }

    /// Un tube de rayon variable le long d'un chemin.
    pub fn pipe(&mut self, path: &[Vector3], radii: &[f32], segments: u32) -> &mut Self {
        let sizes: Vec<(f32, f32)> = radii.iter().map(|&r| (r, r)).collect();
        self.sweep_with(path, &sizes, 2.0, segments, None, true, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn sweep_with(
        &mut self,
        path: &[Vector3],
        sizes: &[(f32, f32)],
        n: f32,
        segments: u32,
        fixed: Option<Vector3>,
        caps: bool,
        reference: Option<Vector3>,
    ) -> &mut Self {
        let count = path.len();
        let start = (self.positions.len() / 3) as u32;
        let mut centers = Vec::new();
        let length: f32 = path
            .windows(2)
            .map(|w| (w[1] - w[0]).length())
            .sum::<f32>()
            .max(1e-4);
        let mut along = 0.0;
        for i in 0..count {
            if i > 0 {
                along += (path[i] - path[i - 1]).length();
            }
            let tangent = fixed.unwrap_or_else(|| {
                let a = path[i.saturating_sub(1)];
                let b = path[(i + 1).min(count - 1)];
                (b - a).normalize()
            });
            let imposed = reference;
            let reference = imposed.unwrap_or(if tangent.z.abs() > 0.9 {
                v(0.0, 1.0, 0.0)
            } else {
                v(0.0, 0.0, 1.0)
            });
            let side = (reference - tangent * reference.dot(tangent)).normalize();
            let up = tangent.cross(side).normalize();
            // `up` doit regarder vers le haut quand le chemin est horizontal.
            let up = if fixed.is_some() || imposed.is_some() || up.y >= 0.0 {
                up
            } else {
                up * -1.0
            };
            let (w, h) = sizes[i];
            for k in 0..segments {
                let t = k as f32 / segments as f32 * TAU - PI / 2.0;
                let (c, s) = superellipse(t, n);
                let p = path[i] + side * (w * c) + up * (h * s);
                self.vertex_uv(p, along / length, k as f32 / segments as f32);
            }
            centers.push(path[i]);
        }
        let centers_ref = centers.clone();
        let base = start;
        let center_of = move |i: u32| centers_ref[((i - base) / segments) as usize];
        for i in 0..count as u32 - 1 {
            for k in 0..segments {
                let a = start + i * segments + k;
                let b = start + i * segments + (k + 1) % segments;
                let c = start + (i + 1) * segments + (k + 1) % segments;
                let d = start + (i + 1) * segments + k;
                let mid = (center_of(a) + center_of(c)) * 0.5;
                self.quad(a, b, c, d, &move |p| p - mid);
            }
        }
        if caps {
            for (index, sign) in [(0usize, -1.0f32), (count - 1, 1.0)] {
                let tangent = fixed.unwrap_or_else(|| {
                    let a = path[index.saturating_sub(1)];
                    let b = path[(index + 1).min(count - 1)];
                    (b - a).normalize()
                });
                let center = self.vertex_uv(path[index], if index == 0 { 0.0 } else { 1.0 }, 0.5);
                let ring = start + index as u32 * segments;
                let out = tangent * sign;
                for k in 0..segments {
                    self.tri(center, ring + k, ring + (k + 1) % segments, &move |_| out);
                }
            }
        }
        self
    }

    /// Un tube de rayon `r` entre `a` et `b`, fermé aux deux bouts.
    pub fn tube(&mut self, a: Vector3, b: Vector3, r: f32, segments: u32) -> &mut Self {
        self.pipe(&[a, b], &[r, r], segments)
    }

    /// Une sphère (ou un ellipsoïde, avec `scale`).
    pub fn sphere(&mut self, c: Vector3, r: f32, scale: Vector3, segments: u32) -> &mut Self {
        let rings = (segments / 2).max(3);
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
                self.vertex_uv(c + p, k as f32 / segments as f32, j as f32 / rings as f32);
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

    /// Une partie d'ellipsoïde : l'azimut `around` (radians, 0 = `+x`, autour de `y`) et
    /// l'angle depuis le pôle nord `down` (0 = en haut). `thick` > 0 ferme la calotte en
    /// coque d'épaisseur `thick` (une visière, une mentonnière).
    #[allow(clippy::too_many_arguments)]
    pub fn patch(
        &mut self,
        c: Vector3,
        r: f32,
        scale: Vector3,
        around: (f32, f32),
        down: (f32, f32),
        thick: f32,
        segments: u32,
    ) -> &mut Self {
        let (na, nd) = (segments, (segments / 2).max(4));
        for (layer, radius) in [(0, r), (1, r - thick)] {
            if layer == 1 && thick <= 0.0 {
                break;
            }
            let start = (self.positions.len() / 3) as u32;
            for j in 0..=nd {
                let phi = down.0 + (down.1 - down.0) * j as f32 / nd as f32;
                for k in 0..=na {
                    let t = around.0 + (around.1 - around.0) * k as f32 / na as f32;
                    let p = v(
                        radius * phi.sin() * t.cos() * scale.x,
                        radius * phi.cos() * scale.y,
                        -radius * phi.sin() * t.sin() * scale.z,
                    );
                    self.vertex_uv(c + p, k as f32 / na as f32, j as f32 / nd as f32);
                }
            }
            let sign = if layer == 0 { 1.0 } else { -1.0 };
            for j in 0..nd {
                for k in 0..na {
                    let a = start + j * (na + 1) + k;
                    let b = a + 1;
                    let cc = a + na + 2;
                    let d = a + na + 1;
                    self.quad(a, b, cc, d, &move |p| (p - c) * sign);
                }
            }
        }
        self
    }

    /// Un pavé de demi-tailles `half`, tourné de `angle` autour de `z`.
    pub fn cuboid(&mut self, c: Vector3, half: Vector3, angle: f32) -> &mut Self {
        let (s, co) = angle.sin_cos();
        let rot = move |p: Vector3| v(p.x * co - p.y * s, p.x * s + p.y * co, p.z);
        let faces: [(Vector3, Vector3, Vector3); 6] = [
            (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)),
            (v(-1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)),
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
                    self.vertex_uv(p, (i + 1.0) / 2.0, (j + 1.0) / 2.0)
                })
                .collect();
            let normal = rot(n);
            self.quad(ids[0], ids[1], ids[2], ids[3], &move |_| normal);
        }
        self
    }

    /// Un pneu autour de l'axe `z`, centré en `c` : rayon extérieur `r`, rayon de la
    /// jante `inner`, largeur `width`, épaule arrondie `round`. Texture : `u` autour, `v`
    /// d'un flanc à l'autre.
    pub fn tire(
        &mut self,
        c: Vector3,
        r: f32,
        inner: f32,
        width: f32,
        round: f32,
        segments: u32,
    ) -> &mut Self {
        let hw = width / 2.0;
        // Le profil (rayon, z) : flanc légèrement bombé, épaules arrondies, bande plate.
        let mut profile = vec![(inner, -hw * 0.86)];
        profile.push(((inner + r - round) / 2.0, -hw * 1.02));
        for i in 0..=4 {
            let a = i as f32 / 4.0 * (PI / 2.0);
            profile.push((r - round + round * a.sin(), -hw + round - round * a.cos()));
        }
        for i in 0..=4 {
            let a = i as f32 / 4.0 * (PI / 2.0);
            profile.push((r - round + round * a.cos(), hw - round + round * a.sin()));
        }
        profile.push(((inner + r - round) / 2.0, hw * 1.02));
        profile.push((inner, hw * 0.86));
        let start = (self.positions.len() / 3) as u32;
        let count = profile.len() as u32;
        for k in 0..=segments {
            let t = k as f32 / segments as f32 * TAU;
            for (i, &(pr, pz)) in profile.iter().enumerate() {
                self.vertex_uv(
                    c + v(pr * t.cos(), pr * t.sin(), pz),
                    k as f32 / segments as f32,
                    i as f32 / (count - 1) as f32,
                );
            }
        }
        let mid = (r + inner) / 2.0;
        let out = move |p: Vector3| {
            let q = p - c;
            let radial = v(q.x, q.y, 0.0).normalize();
            q - radial * mid
        };
        for k in 0..segments {
            for i in 0..count - 1 {
                let a = start + k * count + i;
                let b = start + k * count + i + 1;
                let cc = start + (k + 1) * count + i + 1;
                let d = start + (k + 1) * count + i;
                self.quad(a, b, cc, d, &out);
            }
        }
        self
    }

    /// Un disque plein autour de l'axe `z`, d'épaisseur `depth`.
    pub fn disc(&mut self, c: Vector3, r: f32, depth: f32, segments: u32) -> &mut Self {
        self.tube(
            c - v(0.0, 0.0, depth / 2.0),
            c + v(0.0, 0.0, depth / 2.0),
            r,
            segments,
        )
    }

    /// Une bande posée à plat le long d'une courbe fermée : pour chaque segment `i` que
    /// garde `keep`, un quadrilatère entre les décalages latéraux `from` et `to`, à la
    /// hauteur `y`. Texture : `u` en mètres le long de la courbe, `v` en travers.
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
        let mut along = 0.0f32;
        for i in 0..n {
            let j = (i + 1) % n;
            let step = (path[j] - path[i]).length();
            if keep(i) {
                let (ni, nj) = (normal(i), normal(j));
                let lift = v(0.0, y, 0.0);
                let width = (to - from).abs();
                let a = self.vertex_uv(path[i] + ni * from + lift, along, 0.0);
                let b = self.vertex_uv(path[i] + ni * to + lift, along, width);
                let c = self.vertex_uv(path[j] + nj * to + lift, along + step, width);
                let d = self.vertex_uv(path[j] + nj * from + lift, along + step, 0.0);
                self.quad(a, b, c, d, &|_| v(0.0, 1.0, 0.0));
            }
            along += step;
        }
        self
    }

    /// Un terrain : une grille de `cols` × `rows` cases de `cell` mètres à partir de
    /// `(x0, z0)`, à la hauteur `f(x, z)`. Texture : `u`, `v` en mètres.
    pub fn heightfield(
        &mut self,
        (x0, z0): (f32, f32),
        (cols, rows): (usize, usize),
        cell: f32,
        f: impl Fn(f32, f32) -> f32,
    ) -> &mut Self {
        let first = (self.positions.len() / 3) as u32;
        for r in 0..=rows {
            for c in 0..=cols {
                let (x, z) = (x0 + c as f32 * cell, z0 + r as f32 * cell);
                self.vertex_uv(v(x, f(x, z), z), x, z);
            }
        }
        let at = |c: usize, r: usize| first + (r * (cols + 1) + c) as u32;
        for r in 0..rows {
            for c in 0..cols {
                self.quad(
                    at(c, r),
                    at(c + 1, r),
                    at(c + 1, r + 1),
                    at(c, r + 1),
                    &|_| v(0.0, 1.0, 0.0),
                );
            }
        }
        self
    }

    /// Comme [`Builder::ribbon`], mais le long d'un chemin ouvert, en suivant sa hauteur.
    pub fn strip(&mut self, path: &[Vector3], from: f32, to: f32, y: f32) -> &mut Self {
        let n = path.len();
        let normal = |i: usize| {
            let d = path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)];
            let d = v(d.x, 0.0, d.z).normalize();
            v(-d.z, 0.0, d.x)
        };
        let mut along = 0.0f32;
        for i in 0..n.saturating_sub(1) {
            let j = i + 1;
            let step = (path[j] - path[i]).length();
            let (ni, nj) = (normal(i), normal(j));
            let lift = v(0.0, y, 0.0);
            let width = (to - from).abs();
            let a = self.vertex_uv(path[i] + ni * from + lift, along, 0.0);
            let b = self.vertex_uv(path[i] + ni * to + lift, along, width);
            let c = self.vertex_uv(path[j] + nj * to + lift, along + step, width);
            let d = self.vertex_uv(path[j] + nj * from + lift, along + step, 0.0);
            self.quad(a, b, c, d, &|_| v(0.0, 1.0, 0.0));
            along += step;
        }
        self
    }

    /// Une voûte en demi-cercle de rayon `r` le long d'un chemin, vue de l'intérieur
    /// (`inside`, pour les tunnels) ou de l'extérieur. Texture : `u` en mètres / 4 le
    /// long du chemin, `v` autour.
    pub fn vault(&mut self, path: &[Vector3], r: f32, segments: u32, inside: bool) -> &mut Self {
        let sign = if inside { 1.0 } else { -1.0 };
        let n = path.len();
        let mut rings = Vec::with_capacity(n);
        let mut along = 0.0f32;
        for i in 0..n {
            if i > 0 {
                along += (path[i] - path[i - 1]).length();
            }
            let d = path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)];
            let d = v(d.x, 0.0, d.z).normalize();
            let side = v(-d.z, 0.0, d.x);
            let ring: Vec<u32> = (0..=segments)
                .map(|k| {
                    let a = k as f32 / segments as f32 * std::f32::consts::PI;
                    let p = path[i] + side * (r * a.cos()) + v(0.0, r * a.sin(), 0.0);
                    self.vertex_uv(p, along / 4.0, k as f32 / segments as f32)
                })
                .collect();
            rings.push((ring, path[i]));
        }
        for w in rings.windows(2) {
            let ((ra, ca), (rb, _)) = (&w[0], &w[1]);
            let c = *ca;
            for k in 0..segments as usize {
                self.quad(ra[k], ra[k + 1], rb[k + 1], rb[k], &|q| {
                    // Vers l'axe du tunnel (ou à l'opposé).
                    v(c.x - q.x, c.y + r * 0.2 - q.y, c.z - q.z) * sign
                });
            }
        }
        self
    }

    pub fn build(&self) -> Geometry {
        BufferGeometry::new(
            self.positions.clone(),
            Vec::new(),
            self.uvs.clone(),
            self.indices.clone(),
        )
    }

    /// La coque de contour (style dessin animé) : la pièce gonflée de `thick` le long de
    /// ses normales lissées, à dessiner par l'arrière en couleur sombre. `None` pour les
    /// pièces trop petites, qui seraient noyées dans le trait.
    /// La diagonale de la boîte englobante (0 si vide).
    pub fn size(&self) -> f32 {
        let count = self.positions.len() / 3;
        if count == 0 {
            return 0.0;
        }
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for i in 0..count {
            for a in 0..3 {
                lo[a] = lo[a].min(self.positions[i * 3 + a]);
                hi[a] = hi[a].max(self.positions[i * 3 + a]);
            }
        }
        v(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]).length()
    }

    pub fn outline(&self, thick: f32) -> Option<Geometry> {
        let count = self.positions.len() / 3;
        if count == 0 {
            return None;
        }
        let at = |i: usize| {
            v(
                self.positions[i * 3],
                self.positions[i * 3 + 1],
                self.positions[i * 3 + 2],
            )
        };
        let (mut lo, mut hi) = (at(0), at(0));
        for i in 0..count {
            let p = at(i);
            lo = v(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        if (hi - lo).length() < thick * 8.0 {
            return None;
        }
        // Les normales sont moyennées par position (au millimètre) : les coutures de
        // texture ne fendent pas le contour.
        let key = |p: Vector3| {
            (
                (p.x * 1000.0).round() as i32,
                (p.y * 1000.0).round() as i32,
                (p.z * 1000.0).round() as i32,
            )
        };
        let mut sums: std::collections::HashMap<(i32, i32, i32), Vector3> =
            std::collections::HashMap::with_capacity(count);
        for t in self.indices.as_chunks::<3>().0 {
            let (a, b, c) = (at(t[0] as usize), at(t[1] as usize), at(t[2] as usize));
            let n = (b - a).cross(c - a);
            for p in [a, b, c] {
                *sums.entry(key(p)).or_insert(Vector3::ZERO) += n;
            }
        }
        let mut positions = Vec::with_capacity(self.positions.len());
        for i in 0..count {
            let p = at(i);
            let n = sums.get(&key(p)).copied().unwrap_or(Vector3::ZERO);
            let n = if n.length() > 1e-9 { n.normalize() } else { n };
            let q = p + n * thick;
            positions.extend_from_slice(&[q.x, q.y, q.z]);
        }
        Some(BufferGeometry::new(
            positions,
            Vec::new(),
            Vec::new(),
            self.indices.clone(),
        ))
    }
}

// ----- Textures --------------------------------------------------------------------------

/// Une petite police 5 × 7 pour les inscriptions.
fn glyph(c: char) -> [u8; 7] {
    match c {
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '?' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100,
        ],
        _ => [0; 7],
    }
}

/// Vrai si le pixel `(x, y)` tombe sur une lettre de `text` écrit en `(x0, y0)`, avec
/// des pixels de police de `scale`.
fn ink(text: &str, x0: i32, y0: i32, scale: i32, x: i32, y: i32) -> bool {
    ink2(text, x0, y0, scale, scale, x, y)
}

/// [`ink`] avec des pixels de police de `sx` × `sy`.
fn ink2(text: &str, x0: i32, y0: i32, sx: i32, sy: i32, x: i32, y: i32) -> bool {
    let (dx, dy) = (x - x0, y - y0);
    if dx < 0 || dy < 0 || dy >= 7 * sy {
        return false;
    }
    let (cell, col) = (dx / (6 * sx), (dx % (6 * sx)) / sx);
    let Some(c) = text.chars().nth(cell as usize) else {
        return false;
    };
    // La ligne 0 du glyphe est en haut : `y` croît vers le haut de la pièce.
    col < 5 && (glyph(c)[6 - (dy / sy) as usize] >> (4 - col)) & 1 == 1
}

fn text_width(text: &str, scale: i32) -> i32 {
    text.chars().count() as i32 * 6 * scale - scale
}

/// Un bruit de valeur lissé, pour les matières (0 à 1).
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let hash = |i: i32, j: i32| {
        let mut h =
            (i as u32).wrapping_mul(374_761_393) ^ (j as u32).wrapping_mul(668_265_263) ^ seed;
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    };
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let a = hash(xi, yi) + (hash(xi + 1, yi) - hash(xi, yi)) * s(fx);
    let b = hash(xi, yi + 1) + (hash(xi + 1, yi + 1) - hash(xi, yi + 1)) * s(fx);
    a + (b - a) * s(fy)
}

/// Les textures partagées par tous les karts (calculées une seule fois).
#[derive(Clone)]
pub struct Textures {
    /// La livrée : blanc (prend la couleur de la peinture), bandes et inscriptions.
    pub livery: Texture,
    /// Les flancs des pneus : gomme et marquages.
    pub tire: Texture,
    /// La plaque numéro.
    pub plate: Texture,
    /// Le grain de la gomme et des plastiques.
    pub grain: Texture,
    /// L'asphalte d'une piste, et son relief.
    pub asphalt: Texture,
    pub asphalt_normal: Texture,
    /// L'herbe.
    pub grass: Texture,
    /// La combinaison : panneaux, fermeture, écussons ; et le relief du tissu.
    pub suit: Texture,
    pub fabric: Texture,
    /// La décoration du casque (blanc : prend la couleur de la peinture).
    pub helmet: Texture,
    /// Le ciel d'un coucher de soleil, du zénith (haut) à l'horizon (bas).
    pub sky: Texture,
    /// Le sol d'un studio photo : clair au centre, sombre au loin.
    pub studio: Texture,
    /// Les banderoles du circuit.
    pub banner: Texture,
    /// Le feuillage.
    pub foliage: Texture,
    /// Les faces des boîtes mystère : un « ? » blanc sur un arc-en-ciel.
    pub mystery: Texture,
}

thread_local! {
    static TEXTURES: RefCell<Option<Textures>> = const { RefCell::new(None) };
}

pub fn textures() -> Textures {
    TEXTURES.with(|cell| {
        cell.borrow_mut()
            .get_or_insert_with(|| {
                let livery = Texture::from_fn(512, 256, |x, y| {
                    let (x, y) = (x as i32, y as i32);
                    let v = y as f32 / 256.0;
                    // Deux bandes sombres le long du kart et un filet en bas.
                    let band = ((v - 0.5).abs() - 0.06).abs() < 0.008;
                    let side = (v - 0.25).abs() < 0.12 || (v - 0.75).abs() < 0.12;
                    let skirt = v < 0.04 || v > 0.96;
                    let w = text_width("TURBIX", 4);
                    // Les inscriptions des flancs : `v` monte sur le flanc droit et descend
                    // sur le flanc gauche, d'où le demi-tour.
                    let right = ink2("TURBIX", 256 - w / 2, 64 - 10, 4, 3, 511 - x, 128 - y);
                    let left = ink2("TURBIX", 256 - w / 2, 64 - 10, 4, 3, x, y - 128);
                    if right || left {
                        [24, 22, 30, 255]
                    } else if band || skirt {
                        [34, 32, 44, 255]
                    } else if side && (x / 8 + y / 8) % 2 == 0 && x > 470 {
                        // Un damier vers l'avant des pontons.
                        [40, 38, 50, 255]
                    } else {
                        [255, 255, 255, 255]
                    }
                });
                let tire = Texture::from_fn(1024, 64, |x, y| {
                    let (x, y) = (x as i32, y as i32);
                    let v = y as f32 / 64.0;
                    let rubber = 18 + (noise(x as f32 * 0.7, y as f32 * 0.7, 3) * 10.0) as u8;
                    let sidewall = !(0.22..=0.78).contains(&v);
                    let label = "TURBIX SLICK";
                    let w = text_width(label, 1);
                    let lettering = sidewall
                        && (0..4).any(|k| {
                            let x0 = k * 256 + 128 - w / 2;
                            ink(label, x0, 3, 1, x, y) || ink(label, x0, 54, 1, x, y)
                        });
                    if lettering {
                        [210, 210, 214, 255]
                    } else {
                        [rubber, rubber, rubber + 2, 255]
                    }
                });
                let plate = Texture::from_fn(128, 128, |x, y| {
                    let (x, y) = (x as i32, y as i32);
                    let (dx, dy) = (x - 64, y - 64);
                    let inside = dx * dx + dy * dy < 56 * 56;
                    if !inside {
                        return [235, 235, 240, 255];
                    }
                    if ink("7", 64 - 22, 64 - 30, 9, x, y) {
                        [20, 20, 26, 255]
                    } else {
                        [250, 250, 252, 255]
                    }
                });
                let grain = Texture::from_fn(128, 128, |x, y| {
                    let n = noise(x as f32 * 0.5, y as f32 * 0.5, 9) * 0.5
                        + noise(x as f32 * 0.13, y as f32 * 0.13, 4) * 0.5;
                    let c = (200.0 + n * 55.0) as u8;
                    [c, c, c, 255]
                })
                .repeat(4.0, 4.0);
                let asphalt_height = |x: f32, y: f32| {
                    noise(x * 0.9, y * 0.9, 1) * 0.5
                        + noise(x * 0.31, y * 0.31, 2) * 0.3
                        + noise(x * 2.3, y * 2.3, 5) * 0.2
                };
                let asphalt = Texture::from_fn(256, 256, |x, y| {
                    let h = asphalt_height(x as f32, y as f32);
                    let speck = noise(x as f32 * 3.1, y as f32 * 3.1, 7) > 0.82;
                    let c = if speck { 120.0 } else { 52.0 + h * 40.0 };
                    [c as u8, c as u8, (c + 4.0) as u8, 255]
                });
                let asphalt_normal = Texture::from_fn(256, 256, |x, y| {
                    let (fx, fy) = (x as f32, y as f32);
                    let dx = asphalt_height(fx + 1.0, fy) - asphalt_height(fx - 1.0, fy);
                    let dy = asphalt_height(fx, fy + 1.0) - asphalt_height(fx, fy - 1.0);
                    let n = v(-dx * 2.5, -dy * 2.5, 1.0).normalize();
                    [
                        ((n.x * 0.5 + 0.5) * 255.0) as u8,
                        ((n.y * 0.5 + 0.5) * 255.0) as u8,
                        ((n.z * 0.5 + 0.5) * 255.0) as u8,
                        255,
                    ]
                });
                let grass = Texture::from_fn(256, 256, |x, y| {
                    let (fx, fy) = (x as f32, y as f32);
                    let n =
                        noise(fx * 0.6, fy * 0.6, 11) * 0.6 + noise(fx * 0.07, fy * 0.07, 12) * 0.4;
                    let blade = noise(fx * 2.5, fy * 0.6, 13);
                    let g = 90.0 + n * 70.0 + blade * 30.0;
                    [
                        (30.0 + n * 25.0) as u8,
                        g as u8,
                        (35.0 + n * 20.0) as u8,
                        255,
                    ]
                });
                let suit = Texture::from_fn(256, 256, |x, y| {
                    let (u, w) = (x as f32 / 256.0, y as f32 / 256.0);
                    let weave = noise(x as f32 * 1.7, y as f32 * 1.7, 21) * 10.0;
                    // Le dos (v = 0) et la poitrine (v = 0,5) ; les flancs à 0,25 et 0,75.
                    let zipper = (w - 0.5).abs() < 0.006 && u > 0.25;
                    let side = false;
                    let piping = (w - 0.25).abs() < 0.005 || (w - 0.75).abs() < 0.005;
                    let patch = false;
                    let base = if zipper {
                        [170.0, 172.0, 180.0]
                    } else if piping {
                        [235.0, 60.0, 120.0]
                    } else if side || patch {
                        [225.0, 226.0, 232.0]
                    } else {
                        [30.0, 33.0, 48.0]
                    };
                    [
                        (base[0] + weave) as u8,
                        (base[1] + weave) as u8,
                        (base[2] + weave) as u8,
                        255,
                    ]
                });
                let fabric = Texture::from_fn(128, 128, |x, y| {
                    let (fx, fy) = (x as f32, y as f32);
                    let h = |a: f32, b: f32| {
                        ((a * 0.8).sin() * (b * 0.8).sin()) * 0.3 + noise(a * 0.25, b * 0.25, 31)
                    };
                    let dx = h(fx + 1.0, fy) - h(fx - 1.0, fy);
                    let dy = h(fx, fy + 1.0) - h(fx, fy - 1.0);
                    let n = v(-dx * 1.5, -dy * 1.5, 1.0).normalize();
                    [
                        ((n.x * 0.5 + 0.5) * 255.0) as u8,
                        ((n.y * 0.5 + 0.5) * 255.0) as u8,
                        ((n.z * 0.5 + 0.5) * 255.0) as u8,
                        255,
                    ]
                })
                .repeat(6.0, 6.0);
                let helmet = Texture::from_fn(256, 128, |x, y| {
                    let (u, w) = (x as f32 / 256.0, y as f32 / 128.0);
                    // Une bande blanche du front à la nuque, deux filets noirs.
                    let band =
                        (u - 0.5).abs() < 0.03 || (u - 0.0).abs() < 0.03 || (u - 1.0).abs() < 0.03;
                    let line = ((u - 0.5).abs() - 0.045).abs() < 0.006;
                    let lower = w > 0.8;
                    if line {
                        [20, 20, 26, 255]
                    } else if band || lower {
                        [140, 140, 150, 255]
                    } else {
                        [255, 255, 255, 255]
                    }
                });
                let sky = Texture::from_fn(4, 256, |_, y| {
                    // La première ligne de la texture est en bas du dôme.
                    let t = 1.0 - y as f32 / 255.0;
                    let stops = [
                        (0.0, [52.0, 86.0, 160.0]),
                        (0.25, [96.0, 140.0, 210.0]),
                        (0.4, [190.0, 170.0, 190.0]),
                        (0.47, [255.0, 180.0, 120.0]),
                        (0.5, [255.0, 214.0, 150.0]),
                        (1.0, [120.0, 110.0, 100.0]),
                    ];
                    let mut c = stops[0].1;
                    for w in stops.windows(2) {
                        let ((a, ca), (b, cb)) = (w[0], w[1]);
                        if t >= a && t <= b {
                            let f = (t - a) / (b - a);
                            c = [
                                ca[0] + (cb[0] - ca[0]) * f,
                                ca[1] + (cb[1] - ca[1]) * f,
                                ca[2] + (cb[2] - ca[2]) * f,
                            ];
                        }
                    }
                    [c[0] as u8, c[1] as u8, c[2] as u8, 255]
                });
                let studio = Texture::from_fn(256, 256, |x, y| {
                    let (dx, dy) = (x as f32 / 128.0 - 1.0, y as f32 / 128.0 - 1.0);
                    let d = (dx * dx + dy * dy).sqrt().min(1.0);
                    let c = 92.0 * (1.0 - d * d) + 14.0 + noise(x as f32, y as f32, 41) * 3.0;
                    [c as u8, c as u8, (c + 3.0) as u8, 255]
                });
                let banner = Texture::from_fn(512, 64, |x, y| {
                    let (x, y) = (x as i32, y as i32);
                    let w = text_width("TURBIX", 6);
                    let lettering =
                        (0..2).any(|k| ink("TURBIX", k * 256 + 128 - w / 2, 32 - 21, 6, x, 63 - y));
                    let stripe = !(6..=57).contains(&y);
                    if lettering {
                        [255, 255, 255, 255]
                    } else if stripe {
                        [255, 210, 63, 255]
                    } else if (x / 256) % 2 == 0 {
                        [226, 30, 120, 255]
                    } else {
                        [24, 26, 40, 255]
                    }
                });
                let foliage = Texture::from_fn(128, 128, |x, y| {
                    let n = noise(x as f32 * 0.4, y as f32 * 0.4, 51) * 0.6
                        + noise(x as f32 * 1.3, y as f32 * 1.3, 52) * 0.4;
                    let c = 0.55 + n * 0.6;
                    [(150.0 * c) as u8, (220.0 * c) as u8, (140.0 * c) as u8, 255]
                })
                .repeat(3.0, 3.0);
                let mystery = Texture::from_fn(128, 128, |x, y| {
                    let (x, y) = (x as i32, 127 - y as i32);
                    let mark = |dx: i32, dy: i32| ink("?", 34, 22, 12, x + dx, y + dy);
                    let edge = x.min(y).min(127 - x).min(127 - y);
                    if mark(0, 0) {
                        return [255, 255, 255, 255];
                    }
                    if (-5..=5)
                        .step_by(5)
                        .any(|dx| (-5..=5).step_by(5).any(|dy| mark(dx, dy)))
                    {
                        return [40, 20, 70, 255];
                    }
                    if edge < 7 {
                        return [255, 246, 214, 255];
                    }
                    // Un dégradé arc-en-ciel en diagonale, un peu nacré.
                    let h = (x + y) as f32 / 256.0 * 6.0;
                    let c = |o: f32| {
                        let k = (h + o).rem_euclid(6.0);
                        let t = (k - 3.0).abs() - 1.0;
                        (150.0 + 105.0 * t.clamp(0.0, 1.0)) as u8
                    };
                    [c(0.0), c(4.0), c(2.0), 255]
                });
                Textures {
                    mystery,
                    livery,
                    tire,
                    plate,
                    grain,
                    asphalt,
                    asphalt_normal,
                    grass,
                    suit,
                    fabric,
                    helmet,
                    sky,
                    studio,
                    banner,
                    foliage,
                }
            })
            .clone()
    })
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
    /// Ce qui bouge sur les pneus (tout sauf les roues).
    pub body: ObjectId,
    /// Les maillages peints, à recolorer.
    pub paint: Vec<ObjectId>,
    /// Les carrosseries, une par choix.
    pub bodies: [ObjectId; 3],
    /// Les roues de chaque jeu (arrière droite, arrière gauche, avant droite, avant
    /// gauche) ; chacune tourne autour de `z`.
    pub wheels: [[ObjectId; 4]; 3],
    /// Les jeux de roues, un par choix.
    pub wheel_sets: [ObjectId; 3],
    /// L'essieu arrière (couronne, disque), qui tourne avec les roues.
    pub axle: ObjectId,
    /// Les pivots de direction des roues avant (autour de `y`).
    pub steer: Vec<ObjectId>,
    /// Le volant, qui tourne avec la direction.
    pub wheel: ObjectId,
    /// Les ailerons, un par choix (le premier est vide).
    pub spoilers: [ObjectId; 3],
    /// Les effets de turbo, un par choix.
    pub fx: [ObjectId; 3],
    /// Le pilote, qui se penche dans les virages.
    pub driver: ObjectId,
    /// Les roues d'un modèle importé, qui tournent toutes.
    pub spinners: Vec<ObjectId>,
    pub look: Look,
}

/// Les cotes d'un kart de course : essieux, rayons et voies (mètres).
pub const REAR_X: f32 = -0.47;
pub const FRONT_X: f32 = 0.57;
const REAR_R: f32 = 0.14;
const REAR_W: f32 = 0.185;
const REAR_Z: f32 = 0.6;
const FRONT_R: f32 = 0.128;
const FRONT_W: f32 = 0.12;
const FRONT_Z: f32 = 0.53;

pub(crate) fn standard(color: u32, roughness: f32, metalness: f32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
        .metalness(metalness)
}

fn add(
    scene: &mut Scene,
    parent: ObjectId,
    builder: &Builder,
    material: impl Into<Material>,
    shadow: bool,
) -> ObjectId {
    let id = scene.add_to(parent, Mesh::new(builder.build(), material));
    scene[id].cast_shadow = shadow;
    scene[id].receive_shadow = shadow;
    id
}

fn paint_material(paint: u32, tex: &Textures) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(paint)
        .roughness(0.22)
        .metalness(0.05)
        .map(tex.livery.clone())
}

/// Une roue : pneu, jante, voile à branches et écrou, autour de son propre centre.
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
    tex: &Textures,
) -> ObjectId {
    let pivot = scene.add_to(parent, Group::new());
    scene[pivot].position = at;
    let rim_r = r * 0.5;
    let mut tire = Builder::new();
    tire.tire(
        Vector3::ZERO,
        r,
        rim_r * 0.98,
        width,
        r * if kind == 1 { 0.36 } else { 0.3 },
        detail * 2,
    );
    if kind == 1 {
        // Pneus pluie / tout-terrain : des pavés tout autour de la bande.
        for k in 0..20 {
            let t = k as f32 / 20.0 * TAU;
            for z in [-0.25f32, 0.25] {
                let p = v(
                    t.cos() * (r - 0.004),
                    t.sin() * (r - 0.004),
                    z * width + (k % 2) as f32 * 0.01,
                );
                tire.cuboid(p, v(0.012, 0.016, width * 0.2), t);
            }
        }
    }
    add(
        scene,
        pivot,
        &tire,
        MeshStandardMaterial::new()
            .color(0xffffff)
            .roughness(0.88)
            .metalness(0.0)
            .map(tex.tire.clone()),
        true,
    );
    // La jante : un tonneau, un voile à six branches, l'écrou.
    let face = outer * (width / 2.0 - 0.012);
    let mut rim = Builder::new();
    rim.tube(
        v(0.0, 0.0, -width * 0.44),
        v(0.0, 0.0, width * 0.44),
        rim_r,
        detail * 2,
    );
    rim.tube(
        v(0.0, 0.0, face - outer * 0.004),
        v(0.0, 0.0, face + outer * 0.006),
        rim_r * 1.06,
        detail * 2,
    );
    for k in 0..6 {
        let t = k as f32 / 6.0 * TAU;
        rim.pipe(
            &[
                v(0.0, 0.0, face * 0.9),
                v(t.cos() * rim_r * 0.92, t.sin() * rim_r * 0.92, face),
            ],
            &[0.016, 0.01],
            8,
        );
    }
    rim.tube(
        v(0.0, 0.0, face * 0.2),
        v(0.0, 0.0, face + outer * 0.012),
        rim_r * 0.3,
        16,
    );
    // Le fond de jante, sombre, qui fait ressortir les branches.
    let mut hollow = Builder::new();
    hollow.disc(v(0.0, 0.0, face * 0.55), rim_r * 0.95, 0.006, detail * 2);
    add(scene, pivot, &hollow, standard(0x1c1d22, 0.6, 0.4), false);
    let rim_material = match kind {
        1 => standard(0xc9a44a, 0.35, 0.8),
        2 => standard(0x18c8e8, 0.3, 0.6).emissive(0x0a4a58),
        _ => standard(0xc8cad2, 0.32, 0.85),
    };
    add(scene, pivot, &rim, rim_material, false);
    let mut nut = Builder::new();
    nut.tube(
        v(0.0, 0.0, face),
        v(0.0, 0.0, face + outer * 0.03),
        0.016,
        6,
    );
    add(scene, pivot, &nut, standard(0x2a2a30, 0.4, 0.8), false);
    pivot
}

/// Les trois carrosseries : CIK (fusée), loisir renforcé (buggy), superkart (bolide).
fn bodywork(
    scene: &mut Scene,
    group: ObjectId,
    kind: usize,
    paint: u32,
    detail: u32,
    tex: &Textures,
) -> Vec<ObjectId> {
    let mut b = Builder::new();
    // Le nez et le pare-chocs, sans inscriptions (elles s'y liraient à l'envers).
    let mut w = Builder::new();
    let d = detail;
    // Une courbe à plat de `z0` à `z1`, bombée vers `x` de `bulge`, relevée aux bouts.
    let arc =
        |x: f32, bulge: f32, z0: f32, z1: f32, y: f32, lift: f32, count: usize| -> Vec<Vector3> {
            (0..count)
                .map(|k| {
                    let f = k as f32 / (count - 1) as f32;
                    let z = z0 + (z1 - z0) * f;
                    let c = (f * PI).sin();
                    v(x + bulge * c, y + lift * (1.0 - c), z)
                })
                .collect()
        };
    // Des tailles qui s'amincissent aux deux bouts : des extrémités arrondies.
    let taper = |count: usize, high: f32, deep: f32| -> Vec<(f32, f32)> {
        (0..count)
            .map(|k| {
                let f = k as f32 / (count - 1) as f32;
                let end = (f * PI).sin().powf(0.35).max(0.12);
                (
                    high * end,
                    deep * (0.75 + 0.25 * (f * PI).sin()) * end.max(0.4),
                )
            })
            .collect()
    };
    // Le panneau avant, bombé, devant les tibias du pilote.
    b.sweep(
        &[
            v(0.61, 0.1, 0.0),
            v(0.57, 0.16, 0.0),
            v(0.52, 0.22, 0.0),
            v(0.46, 0.29, 0.0),
            v(0.42, 0.34, 0.0),
            v(0.405, 0.36, 0.0),
        ],
        &[
            (0.12, 0.012),
            (0.16, 0.022),
            (0.17, 0.026),
            (0.165, 0.024),
            (0.14, 0.018),
            (0.08, 0.01),
        ],
        2.3,
        d,
    );
    match kind {
        // CIK : nez courbe entre les roues avant, pontons en goutte d'eau, pare-chocs
        // arrière qui s'enroule derrière les roues.
        0 => {
            let nose = arc(0.72, 0.12, -0.64, 0.64, 0.085, 0.025, 15);
            w.sweep_flat(&nose, &taper(15, 0.055, 0.085), 2.4, d);
            for s in [-1.0f32, 1.0] {
                b.loft(
                    v(0.0, 0.0, s * 0.45),
                    &[
                        sec(-0.3, 0.085, 0.006, 0.006, 2.0),
                        sec(-0.27, 0.092, 0.06, 0.045, 2.4),
                        sec(-0.2, 0.1, 0.095, 0.068, 2.6),
                        sec(-0.05, 0.103, 0.105, 0.075, 2.6),
                        sec(0.15, 0.1, 0.1, 0.07, 2.6),
                        sec(0.3, 0.092, 0.08, 0.055, 2.4),
                        sec(0.38, 0.086, 0.045, 0.032, 2.2),
                        sec(0.42, 0.082, 0.006, 0.006, 2.0),
                    ],
                    d,
                );
            }
            let bumper = arc(-0.66, -0.1, -0.78, 0.78, 0.13, 0.02, 15);
            w.sweep_flat(&bumper, &taper(15, 0.075, 0.07), 2.4, d);
        }
        // Loisir renforcé : des carénages plus épais, bien ronds.
        1 => {
            let nose = arc(0.7, 0.16, -0.62, 0.62, 0.11, 0.03, 15);
            w.sweep_flat(&nose, &taper(15, 0.075, 0.1), 2.2, d);
            for s in [-1.0f32, 1.0] {
                b.loft(
                    v(0.0, 0.0, s * 0.46),
                    &[
                        sec(-0.32, 0.12, 0.008, 0.008, 2.0),
                        sec(-0.28, 0.125, 0.08, 0.07, 2.3),
                        sec(-0.15, 0.13, 0.12, 0.1, 2.4),
                        sec(0.2, 0.13, 0.12, 0.1, 2.4),
                        sec(0.34, 0.125, 0.08, 0.07, 2.3),
                        sec(0.4, 0.12, 0.008, 0.008, 2.0),
                    ],
                    d,
                );
            }
            let bumper = arc(-0.66, -0.13, -0.8, 0.8, 0.16, 0.02, 15);
            w.sweep_flat(&bumper, &taper(15, 0.1, 0.09), 2.2, d);
        }
        // Superkart : un long nez fuselé et des flancs carénés jusqu'à l'arrière.
        _ => {
            b.loft(
                Vector3::ZERO,
                &[
                    sec(0.18, 0.13, 0.02, 0.02, 2.0),
                    sec(0.24, 0.13, 0.14, 0.06, 2.3),
                    sec(0.5, 0.13, 0.2, 0.085, 2.4),
                    sec(0.72, 0.115, 0.36, 0.07, 2.6),
                    sec(0.9, 0.085, 0.55, 0.045, 2.6),
                    sec(0.99, 0.07, 0.5, 0.025, 2.4),
                    sec(1.02, 0.065, 0.02, 0.01, 2.0),
                ],
                d,
            );
            for s in [-1.0f32, 1.0] {
                b.loft(
                    v(0.0, 0.0, s * 0.42),
                    &[
                        sec(-0.66, 0.17, 0.01, 0.01, 2.0),
                        sec(-0.6, 0.17, 0.06, 0.1, 2.3),
                        sec(-0.45, 0.16, 0.09, 0.12, 2.5),
                        sec(0.0, 0.12, 0.11, 0.09, 2.5),
                        sec(0.32, 0.095, 0.08, 0.055, 2.4),
                        sec(0.42, 0.085, 0.01, 0.01, 2.0),
                    ],
                    d,
                );
            }
        }
    }
    let mut ids = vec![add(scene, group, &b, paint_material(paint, tex), true)];
    if !w.is_empty() {
        ids.push(add(scene, group, &w, standard(paint, 0.22, 0.05), true));
    }
    // La plaque numéro, sur le panneau avant.
    let mut plate = Builder::new();
    plate.sweep(
        &[
            v(0.585, 0.15, 0.0),
            v(0.535, 0.215, 0.0),
            v(0.485, 0.28, 0.0),
        ],
        &[(0.085, 0.003), (0.09, 0.003), (0.085, 0.003)],
        2.6,
        d,
    );
    add(
        scene,
        group,
        &plate,
        MeshStandardMaterial::new()
            .color(0xffffff)
            .roughness(0.4)
            .map(tex.plate.clone()),
        false,
    );
    // Les parties tubulaires propres à chaque carrosserie.
    let mut bars = Builder::new();
    match kind {
        1 => {
            // L'arceau et les pare-chocs tubulaires.
            bars.pipe(
                &[
                    v(-0.48, 0.12, -0.24),
                    v(-0.56, 0.62, -0.2),
                    v(-0.58, 0.72, 0.0),
                    v(-0.56, 0.62, 0.2),
                    v(-0.48, 0.12, 0.24),
                ],
                &[0.016; 5],
                10,
            );
            bars.pipe(
                &[
                    v(0.6, 0.06, -0.2),
                    v(0.92, 0.1, -0.3),
                    v(0.95, 0.12, 0.0),
                    v(0.92, 0.1, 0.3),
                    v(0.6, 0.06, 0.2),
                ],
                &[0.014; 5],
                10,
            );
        }
        2 => {
            // Le pare-brise fumé du superkart.
            let mut screen = Builder::new();
            screen.sweep(
                &[v(0.36, 0.3, 0.0), v(0.3, 0.42, 0.0)],
                &[(0.16, 0.004), (0.18, 0.004)],
                4.0,
                d,
            );
            add(
                scene,
                group,
                &screen,
                MeshStandardMaterial::new()
                    .color(0x1a2430)
                    .roughness(0.05)
                    .metalness(0.6)
                    .transparent(true)
                    .opacity(0.65),
                false,
            );
        }
        _ => {}
    }
    if !bars.is_empty() {
        add(scene, group, &bars, standard(0xb9bcc6, 0.35, 0.8), true);
    }
    ids
}

/// Les effets, à la sortie du silencieux (flammes), sous le châssis (étincelles) et aux
/// pneus arrière (fumée).
pub(crate) fn effects(scene: &mut Scene, body: ObjectId) -> [ObjectId; 3] {
    [0, 1, 2].map(|kind| {
        let group = scene.add_to(body, Group::new());
        match kind {
            0 => {
                scene[group].position = v(-0.72, 0.28, -0.06);
                scene[group].rotation.y = -PI / 2.0;
                let mut flame = Builder::new();
                flame.loft(
                    Vector3::ZERO,
                    &[
                        sec(-0.32, 0.0, 0.005, 0.005, 2.0),
                        sec(-0.16, 0.0, 0.045, 0.045, 2.0),
                        sec(0.0, 0.0, 0.035, 0.035, 2.0),
                        sec(0.01, 0.0, 0.01, 0.01, 2.0),
                    ],
                    12,
                );
                add(
                    scene,
                    group,
                    &flame,
                    MeshBasicMaterial::new()
                        .color(0xff7a1a)
                        .transparent(true)
                        .opacity(0.8),
                    false,
                );
                let mut core = Builder::new();
                core.loft(
                    Vector3::ZERO,
                    &[
                        sec(-0.16, 0.0, 0.005, 0.005, 2.0),
                        sec(-0.07, 0.0, 0.025, 0.025, 2.0),
                        sec(0.0, 0.0, 0.022, 0.022, 2.0),
                        sec(0.01, 0.0, 0.008, 0.008, 2.0),
                    ],
                    12,
                );
                add(
                    scene,
                    group,
                    &core,
                    MeshBasicMaterial::new().color(0x8fd0ff),
                    false,
                );
            }
            1 => {
                scene[group].position = v(-0.55, 0.02, 0.0);
                for k in 0..10 {
                    let mut spark = Builder::new();
                    spark.sphere(Vector3::ZERO, 0.008, v(2.5, 1.0, 1.0), 6);
                    let id = add(
                        scene,
                        group,
                        &spark,
                        MeshBasicMaterial::new().color(if k % 2 == 0 {
                            0xffd37a
                        } else {
                            0xffa23a
                        }),
                        false,
                    );
                    scene[id].name = "particle".into();
                }
            }
            _ => {
                scene[group].position = v(REAR_X - 0.1, 0.06, 0.0);
                for k in 0..8 {
                    let mut puff = Builder::new();
                    puff.sphere(Vector3::ZERO, 0.08, v(1.0, 1.0, 1.0), 8);
                    let id = add(
                        scene,
                        group,
                        &puff,
                        MeshStandardMaterial::new()
                            .color(0xdcdce4)
                            .roughness(1.0)
                            .transparent(true)
                            .opacity(0.35),
                        false,
                    );
                    scene[id].name = format!("particle{k}");
                }
            }
        }
        group
    })
}

/// Construit un kart dans `scene` ; `detail` règle la finesse (10 pour une course, 24
/// pour le garage).
pub fn build(scene: &mut Scene, paint: u32, look: Look, detail: u32) -> Kart {
    if let Some(model) = MODEL.with(|m| m.borrow().clone()) {
        return from_model(scene, &model, paint, look);
    }
    let d = detail.max(8);
    let tex = textures();
    let root = scene.add(Group::new());
    let body = scene.add_to(root, Group::new());
    let mut paint_ids = Vec::new();

    // Les carrosseries.
    let bodies = [0, 1, 2].map(|kind| {
        let group = scene.add_to(body, Group::new());
        paint_ids.extend(bodywork(scene, group, kind, paint, d, &tex));
        group
    });

    // Le châssis : longerons cintrés, traverses, porte-fusées, colonne, biellettes.
    let mut frame = Builder::new();
    for s in [-1.0f32, 1.0] {
        frame.pipe(
            &[
                v(0.64, 0.05, s * 0.16),
                v(0.5, 0.045, s * 0.22),
                v(0.2, 0.035, s * 0.27),
                v(-0.2, 0.04, s * 0.3),
                v(-0.42, 0.075, s * 0.28),
                v(-0.6, 0.1, s * 0.18),
            ],
            &[0.015; 6],
            10,
        );
        // Les supports des pontons.
        frame.tube(v(0.25, 0.04, s * 0.25), v(0.25, 0.06, s * 0.5), 0.011, 8);
        frame.tube(v(-0.15, 0.04, s * 0.29), v(-0.15, 0.06, s * 0.5), 0.011, 8);
        // Le porte-fusée et la fusée.
        frame.tube(
            v(FRONT_X, 0.05, s * 0.4),
            v(FRONT_X, 0.05, s * 0.47),
            0.016,
            8,
        );
        frame.tube(
            v(FRONT_X - 0.01, 0.02, s * 0.47),
            v(FRONT_X + 0.01, 0.13, s * 0.47),
            0.012,
            8,
        );
        // Les biellettes de direction.
        frame.tube(
            v(0.5, 0.075, s * 0.02),
            v(FRONT_X - 0.05, 0.085, s * 0.45),
            0.006,
            6,
        );
        // Les paliers de l'essieu arrière.
        frame.cuboid(v(REAR_X, REAR_R, s * 0.3), v(0.03, 0.035, 0.012), 0.0);
        // Les pédales.
        frame.cuboid(v(0.69, 0.09, s * 0.09), v(0.008, 0.035, 0.03), -0.4);
    }
    frame.tube(v(0.62, 0.05, -0.18), v(0.62, 0.05, 0.18), 0.015, 10);
    frame.tube(v(FRONT_X, 0.05, -0.4), v(FRONT_X, 0.05, 0.4), 0.017, 10);
    frame.tube(v(0.05, 0.035, -0.28), v(0.05, 0.035, 0.28), 0.014, 10);
    frame.tube(v(-0.58, 0.1, -0.2), v(-0.58, 0.1, 0.2), 0.015, 10);
    // La colonne de direction.
    frame.tube(v(0.52, 0.06, 0.0), v(0.2, 0.37, 0.0), 0.011, 8);
    add(scene, body, &frame, standard(0x8f949e, 0.3, 0.85), true);

    // Le plancher en aluminium, le réservoir translucide.
    let mut tray = Builder::new();
    tray.cuboid(v(0.22, 0.026, 0.0), v(0.34, 0.004, 0.16), 0.0);
    add(scene, body, &tray, standard(0xb8bcc6, 0.45, 0.7), true);
    let mut tank = Builder::new();
    tank.loft(
        Vector3::ZERO,
        &[
            sec(0.19, 0.08, 0.01, 0.01, 2.0),
            sec(0.22, 0.085, 0.07, 0.042, 2.4),
            sec(0.3, 0.088, 0.088, 0.052, 2.6),
            sec(0.4, 0.082, 0.078, 0.046, 2.6),
            sec(0.445, 0.078, 0.04, 0.025, 2.2),
            sec(0.46, 0.077, 0.006, 0.006, 2.0),
        ],
        d,
    );
    add(
        scene,
        body,
        &tank,
        MeshStandardMaterial::new()
            .color(0xe6e2d6)
            .roughness(0.3)
            .transparent(true)
            .opacity(0.82),
        true,
    );

    // Le baquet en fibre, brillant.
    let mut seat = Builder::new();
    seat.sweep(
        &[
            v(-0.16, 0.05, 0.0),
            v(-0.3, 0.045, 0.0),
            v(-0.42, 0.08, 0.0),
            v(-0.5, 0.22, 0.0),
            v(-0.55, 0.4, 0.0),
            v(-0.57, 0.48, 0.0),
        ],
        &[
            (0.17, 0.02),
            (0.19, 0.03),
            (0.2, 0.035),
            (0.2, 0.03),
            (0.2, 0.025),
            (0.17, 0.02),
        ],
        2.6,
        d,
    );
    for s in [-1.0f32, 1.0] {
        seat.pipe(
            &[
                v(-0.18, 0.08, s * 0.18),
                v(-0.4, 0.12, s * 0.2),
                v(-0.5, 0.3, s * 0.2),
                v(-0.54, 0.45, s * 0.18),
            ],
            &[0.02, 0.03, 0.03, 0.02],
            8,
        );
    }
    add(scene, body, &seat, standard(0x141418, 0.18, 0.1), true);

    // Le moteur, à droite du baquet : carter, cylindre à ailettes, embrayage.
    let mut engine = Builder::new();
    engine.loft(
        v(0.0, 0.0, 0.33),
        &[
            sec(-0.37, 0.13, 0.01, 0.01, 2.0),
            sec(-0.35, 0.13, 0.05, 0.06, 2.8),
            sec(-0.28, 0.135, 0.065, 0.075, 3.0),
            sec(-0.2, 0.13, 0.055, 0.065, 2.8),
            sec(-0.18, 0.13, 0.01, 0.01, 2.0),
        ],
        16,
    );
    let base = v(-0.23, 0.19, 0.33);
    let axis = v(0.35, 1.0, 0.0).normalize();
    for k in 0..8 {
        let c = base + axis * (0.02 + k as f32 * 0.018);
        engine.tube(
            c - axis * 0.004,
            c + axis * 0.004,
            0.07 - k as f32 * 0.003,
            16,
        );
    }
    engine.tube(base, base + axis * 0.17, 0.045, 16);
    engine.tube(v(-0.3, 0.12, 0.38), v(-0.3, 0.12, 0.43), 0.055, 20);
    // Le carburateur et son filtre.
    engine.pipe(
        &[
            base + axis * 0.06 + v(0.03, 0.0, 0.0),
            v(-0.14, 0.25, 0.36),
            v(-0.11, 0.25, 0.37),
        ],
        &[0.018, 0.018, 0.022],
        10,
    );
    add(scene, body, &engine, standard(0xa3a6ad, 0.45, 0.75), true);
    let mut dark = Builder::new();
    // La bougie et son antiparasite.
    dark.tube(base + axis * 0.17, base + axis * 0.22, 0.012, 8);
    // Le filtre à air.
    dark.sphere(v(-0.075, 0.25, 0.38), 0.045, v(1.3, 1.0, 1.0), 16);
    // Le radiateur à gauche et ses durites.
    dark.sweep(
        &[
            v(-0.22, 0.12, -0.36),
            v(-0.22, 0.16, -0.36),
            v(-0.22, 0.38, -0.36),
            v(-0.22, 0.42, -0.36),
        ],
        &[(0.06, 0.012), (0.12, 0.024), (0.12, 0.024), (0.06, 0.012)],
        3.2,
        12,
    );
    // La durite passe sous le baquet, jusqu'au moteur.
    dark.pipe(
        &[
            v(-0.22, 0.14, -0.33),
            v(-0.3, 0.06, -0.15),
            v(-0.3, 0.06, 0.15),
            v(-0.26, 0.12, 0.3),
        ],
        &[0.012; 4],
        8,
    );
    // Le carter de chaîne.
    dark.loft(
        v(0.0, 0.0, 0.435),
        &[
            sec(-0.52, 0.14, 0.004, 0.01, 2.0),
            sec(-0.5, 0.14, 0.008, 0.05, 2.4),
            sec(-0.3, 0.125, 0.008, 0.04, 2.4),
            sec(-0.27, 0.125, 0.004, 0.01, 2.0),
        ],
        12,
    );
    // La chaîne, de l'embrayage à la couronne.
    let chain: Vec<Vector3> = (0..=24)
        .map(|k| {
            let t = k as f32 / 24.0 * TAU;
            let (cx, r) = if t.cos() >= 0.0 {
                (-0.3, 0.03)
            } else {
                (REAR_X, 0.07)
            };
            v(
                cx + t.cos() * r * 0.6 - if t.cos() >= 0.0 { 0.0 } else { 0.03 },
                0.13 + t.sin() * r,
                0.42,
            )
        })
        .collect();
    dark.pipe(&chain, &[0.006; 25], 6);
    add(scene, body, &dark, standard(0x1a1a1f, 0.55, 0.3), true);

    // Le pot de détente : il part du cylindre, passe derrière et finit en silencieux.
    let mut exhaust = Builder::new();
    exhaust.pipe(
        &[
            base + axis * 0.08 + v(0.0, 0.0, 0.04),
            v(-0.22, 0.27, 0.44),
            v(-0.3, 0.27, 0.49),
            v(-0.42, 0.27, 0.5),
            v(-0.56, 0.26, 0.47),
            v(-0.67, 0.25, 0.38),
            v(-0.71, 0.25, 0.24),
            v(-0.72, 0.25, 0.18),
        ],
        &[0.018, 0.024, 0.036, 0.046, 0.044, 0.032, 0.02, 0.018],
        16,
    );
    exhaust.pipe(
        &[
            v(-0.72, 0.25, 0.2),
            v(-0.72, 0.25, 0.18),
            v(-0.72, 0.25, -0.02),
            v(-0.72, 0.25, -0.05),
        ],
        &[0.02, 0.036, 0.036, 0.02],
        16,
    );
    add(scene, body, &exhaust, standard(0xb7aa98, 0.35, 0.85), true);

    // Le volant : jante, trois branches, écran.
    let wheel_group = scene.add_to(body, Group::new());
    let column = (v(0.2, 0.37, 0.0) - v(0.52, 0.06, 0.0)).normalize();
    scene[wheel_group].position = v(0.2, 0.37, 0.0);
    let side = v(0.0, 0.0, 1.0);
    let up = side.cross(column).normalize();
    let mut steering = Builder::new();
    let ring: Vec<Vector3> = (0..=24)
        .map(|k| {
            let t = k as f32 / 24.0 * TAU;
            side * (0.15 * t.cos()) + up * (0.15 * t.sin())
        })
        .collect();
    steering.pipe(&ring, &[0.014; 25], 8);
    for t in [0.0f32, PI, -PI / 2.0] {
        steering.tube(
            Vector3::ZERO,
            side * (0.14 * t.cos()) + up * (0.14 * t.sin()),
            0.008,
            6,
        );
    }
    steering.cuboid(up * 0.03 - column * 0.01, v(0.03, 0.02, 0.05), 0.0);
    add(
        scene,
        wheel_group,
        &steering,
        standard(0x18181c, 0.5, 0.2),
        false,
    );

    // Le pilote, assis et allongé, les bras tendus vers le volant.
    let driver = scene.add_to(body, Group::new());
    let suit_material = || {
        MeshStandardMaterial::new()
            .color(0xffffff)
            .roughness(0.82)
            .map(tex.suit.clone())
            .normal_map(tex.fabric.clone())
            .normal_scale(0.6, 0.6)
    };
    // Le buste : bassin, taille, poitrine, épaules, base du cou.
    let mut torso = Builder::new();
    torso.sweep(
        &[
            v(-0.32, 0.1, 0.0),
            v(-0.34, 0.18, 0.0),
            v(-0.37, 0.28, 0.0),
            v(-0.41, 0.39, 0.0),
            v(-0.445, 0.49, 0.0),
            v(-0.465, 0.56, 0.0),
            v(-0.475, 0.6, 0.0),
        ],
        &[
            (0.16, 0.1),
            (0.16, 0.1),
            (0.145, 0.095),
            (0.175, 0.115),
            (0.2, 0.11),
            (0.17, 0.085),
            (0.075, 0.065),
        ],
        2.5,
        d,
    );
    add(scene, driver, &torso, suit_material(), true);
    // Bras et jambes, galbés.
    let mut limbs = Builder::new();
    for s in [-1.0f32, 1.0] {
        let shoulder = v(-0.455, 0.53, s * 0.185);
        let elbow = v(-0.2, 0.42, s * 0.245);
        let wrist = v(0.14, 0.405, s * 0.15);
        limbs.sphere(shoulder, 0.066, v(1.05, 0.92, 1.0), d);
        limbs.pipe(
            &[shoulder, shoulder.lerp(elbow, 0.45), elbow],
            &[0.056, 0.05, 0.041],
            d / 2,
        );
        limbs.sphere(elbow, 0.041, v(1.0, 1.0, 1.0), d / 2);
        limbs.pipe(
            &[elbow, elbow.lerp(wrist, 0.35), wrist],
            &[0.041, 0.044, 0.031],
            d / 2,
        );
        let hip = v(-0.29, 0.11, s * 0.095);
        let knee = v(0.13, 0.25, s * 0.125);
        let ankle = v(0.55, 0.13, s * 0.1);
        limbs.pipe(
            &[hip, hip.lerp(knee, 0.5) + v(0.0, 0.01, 0.0), knee],
            &[0.08, 0.072, 0.056],
            d / 2,
        );
        limbs.sphere(knee, 0.056, v(1.05, 1.0, 1.0), d / 2);
        limbs.pipe(
            &[knee, knee.lerp(ankle, 0.3) + v(0.0, 0.005, 0.0), ankle],
            &[0.056, 0.052, 0.038],
            d / 2,
        );
    }
    add(
        scene,
        driver,
        &limbs,
        MeshStandardMaterial::new()
            .color(0x1e2132)
            .roughness(0.82)
            .normal_map(tex.fabric.clone())
            .normal_scale(0.6, 0.6),
        true,
    );
    // Les gants refermés sur la jante et les bottines.
    let mut gear = Builder::new();
    for s in [-1.0f32, 1.0] {
        // La jante du volant passe à (0,2 ; 0,37 ; ±0,15) : le poing l'entoure.
        let grip = v(0.2, 0.372, s * 0.15);
        let wrist = v(0.14, 0.405, s * 0.15);
        gear.pipe(
            &[wrist - v(0.035, 0.0, 0.0), wrist + v(0.01, -0.004, 0.0)],
            &[0.037, 0.034],
            10,
        );
        gear.pipe(&[wrist, grip], &[0.033, 0.03], 10);
        gear.sphere(grip, 0.034, v(1.1, 1.05, 1.15), 12);
        gear.sphere(
            grip + v(0.012, 0.03, -s * 0.012),
            0.014,
            v(1.6, 1.0, 1.0),
            8,
        );
        gear.loft(
            v(0.0, 0.0, s * 0.1),
            &[
                sec(0.5, 0.15, 0.03, 0.05, 2.4),
                sec(0.54, 0.13, 0.045, 0.06, 2.6),
                sec(0.62, 0.1, 0.045, 0.045, 2.8),
                sec(0.67, 0.085, 0.04, 0.03, 2.6),
                sec(0.69, 0.08, 0.01, 0.01, 2.0),
            ],
            12,
        );
    }
    add(scene, driver, &gear, standard(0x15161c, 0.55, 0.05), true);
    // La minerve de karting, en mousse.
    let mut collar = Builder::new();
    let ring: Vec<Vector3> = (0..=20)
        .map(|k| {
            let t = k as f32 / 20.0 * TAU;
            v(
                -0.475 + t.cos() * 0.085,
                0.615 + t.cos() * 0.012,
                t.sin() * 0.095,
            )
        })
        .collect();
    collar.pipe(&ring, &[0.03; 21], 10);
    collar.tube(v(-0.475, 0.58, 0.0), v(-0.47, 0.66, 0.0), 0.048, 12);
    add(scene, driver, &collar, standard(0x1b1c22, 0.9, 0.0), true);
    // Le casque intégral : calotte décorée, mentonnière, visière fumée, aérations.
    let head = v(-0.455, 0.775, 0.0);
    let shell = v(1.12, 1.0, 0.94);
    let mut helmet = Builder::new();
    helmet.sphere(head, 0.135, shell, d);
    paint_ids.push(add(
        scene,
        driver,
        &helmet,
        MeshStandardMaterial::new()
            .color(paint)
            .roughness(0.12)
            .metalness(0.05)
            .map(tex.helmet.clone()),
        true,
    ));
    let mut chin = Builder::new();
    chin.patch(head, 0.141, shell, (-0.95, 0.95), (1.85, 2.45), 0.012, d);
    chin.patch(
        head + v(0.0, 0.0, 0.0),
        0.1365,
        v(1.12, 1.0, 0.94),
        (-2.4, 2.4),
        (2.4, 2.75),
        0.0,
        d,
    );
    add(scene, driver, &chin, standard(0x1c1d24, 0.3, 0.2), true);
    let mut visor = Builder::new();
    visor.patch(head, 0.1385, shell, (-0.92, 0.92), (1.2, 1.82), 0.004, d);
    add(scene, driver, &visor, standard(0x07090e, 0.03, 0.95), false);
    let mut fittings = Builder::new();
    for s in [-1.0f32, 1.0] {
        fittings.tube(
            head + v(0.02, 0.0, s * 0.124),
            head + v(0.02, 0.0, s * 0.131),
            0.014,
            12,
        );
    }

    fittings.loft(
        head + v(-0.11, 0.095, 0.0),
        &[
            sec(-0.04, 0.0, 0.01, 0.004, 2.0),
            sec(-0.03, 0.0, 0.06, 0.012, 4.0),
            sec(0.02, -0.01, 0.07, 0.01, 4.0),
            sec(0.03, -0.012, 0.01, 0.004, 2.0),
        ],
        12,
    );
    add(
        scene,
        driver,
        &fittings,
        standard(0x1c1d24, 0.35, 0.3),
        false,
    );

    // Les ailerons (superkart) : aucun, simple ou double.
    let spoilers = [0, 1, 2].map(|kind| {
        let group = scene.add_to(body, Group::new());
        if kind > 0 {
            let mut wing = Builder::new();
            let profile = |x: f32, y: f32| {
                [
                    sec(x - 0.12, y, 0.02, 0.006, 2.0),
                    sec(x - 0.1, y + 0.01, 0.42, 0.014, 2.6),
                    sec(x + 0.08, y + 0.025, 0.42, 0.008, 2.6),
                    sec(x + 0.1, y + 0.026, 0.02, 0.004, 2.0),
                ]
            };
            wing.loft(Vector3::ZERO, &profile(-0.74, 0.62), d / 2);
            if kind == 2 {
                wing.loft(Vector3::ZERO, &profile(-0.72, 0.48), d / 2);
            }
            paint_ids.push(add(scene, group, &wing, paint_material(paint, &tex), true));
            let mut posts = Builder::new();
            for s in [-1.0f32, 1.0] {
                posts.cuboid(v(-0.74, 0.66, s * 0.43), v(0.13, 0.08, 0.006), 0.0);
                posts.tube(v(-0.6, 0.12, s * 0.2), v(-0.72, 0.62, s * 0.2), 0.01, 8);
            }
            add(scene, group, &posts, standard(0x1a1a1f, 0.5, 0.3), true);
        }
        group
    });

    // L'essieu arrière, qui tourne : arbre, couronne, disque et étrier.
    let axle = scene.add_to(root, Group::new());
    scene[axle].position = v(REAR_X, REAR_R, 0.0);
    let mut shaft = Builder::new();
    shaft.tube(v(0.0, 0.0, -REAR_Z), v(0.0, 0.0, REAR_Z), 0.025, 14);
    shaft.disc(v(0.0, 0.0, 0.42), 0.072, 0.006, 32);
    shaft.disc(v(0.0, 0.0, -0.12), 0.095, 0.008, 32);
    add(scene, axle, &shaft, standard(0x8c8f98, 0.35, 0.85), true);
    let mut caliper = Builder::new();
    caliper.cuboid(
        v(REAR_X + 0.06, REAR_R + 0.06, -0.12),
        v(0.035, 0.025, 0.022),
        0.6,
    );
    add(scene, body, &caliper, standard(0xd8282e, 0.35, 0.4), false);

    // Les roues : trois jeux, un par choix. Les roues avant sont posées sur un pivot de
    // direction.
    let mut steer = Vec::new();
    let mut wheel_sets = [root; 3];
    let wheels = [0, 1, 2].map(|kind| {
        let set = scene.add_to(root, Group::new());
        wheel_sets[kind] = set;
        let mut ids = [set; 4];
        for (i, (x, z, r, w)) in [
            (REAR_X, REAR_Z, REAR_R, REAR_W),
            (REAR_X, -REAR_Z, REAR_R, REAR_W),
            (FRONT_X, FRONT_Z, FRONT_R, FRONT_W),
            (FRONT_X, -FRONT_Z, FRONT_R, FRONT_W),
        ]
        .into_iter()
        .enumerate()
        {
            let center = v(x, r, z);
            ids[i] = if i < 2 {
                wheel(scene, set, center, r, w, kind, z.signum(), d, &tex)
            } else {
                let pivot = scene.add_to(set, Group::new());
                scene[pivot].position = center;
                steer.push(pivot);
                wheel(scene, pivot, Vector3::ZERO, r, w, kind, z.signum(), d, &tex)
            };
        }
        ids
    });

    let fx = effects(scene, body);

    let mut kart = Kart {
        root,
        body,
        paint: paint_ids,
        bodies,
        wheels,
        wheel_sets,
        axle,
        steer,
        wheel: wheel_group,
        spoilers,
        fx,
        driver,
        spinners: Vec::new(),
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

    /// Fait tourner les roues visibles et l'essieu arrière.
    pub fn spin(&self, scene: &mut Scene, angle: f32) {
        for id in &self.wheels[self.look.wheels] {
            scene[*id].rotation.z = -angle;
        }
        scene[self.axle].rotation.z = -angle;
        for id in &self.spinners {
            scene[*id].rotation.z = -angle;
        }
    }

    /// Braque les roues avant et le volant (radians, positif à gauche).
    pub fn steer(&self, scene: &mut Scene, angle: f32) {
        for id in &self.steer {
            scene[*id].rotation.y = angle;
        }
        scene[self.wheel].rotation.x = -angle * 2.5;
    }

    /// Montre ou cache tous les effets.
    pub fn set_fx_visible(&self, scene: &mut Scene, on: bool) {
        for (i, id) in self.fx.iter().enumerate() {
            scene[*id].visible = on && i == self.look.fx;
        }
    }

    /// Anime l'effet choisi à l'instant `t` (secondes).
    pub fn animate_fx(&self, scene: &mut Scene, t: f32) {
        let group = self.fx[self.look.fx];
        match self.look.fx {
            0 => {
                let flicker = 0.75 + 0.4 * (t * 47.0).sin().abs() * (t * 13.0).cos().abs();
                scene[group].scale = v(flicker, 1.0, 1.0);
            }
            1 => {
                let children: Vec<ObjectId> = scene[group].children().to_vec();
                for (k, id) in children.into_iter().enumerate() {
                    let p = (t * 3.0 + k as f32 / 10.0).fract();
                    let spread = (k as f32 * 2.4).sin();
                    scene[id].position = v(-p * 0.9, p * 0.25 - p * p * 0.35, spread * p * 0.35);
                    let s = 1.0 - p;
                    scene[id].scale = v(s, s, s);
                }
            }
            _ => {
                let children: Vec<ObjectId> = scene[group].children().to_vec();
                for (k, id) in children.into_iter().enumerate() {
                    let p = (t * 0.9 + k as f32 / 8.0).fract();
                    let side = if k % 2 == 0 { REAR_Z } else { -REAR_Z };
                    scene[id].position = v(-p * 1.2, p * 0.35, side * (1.0 + p * 0.3));
                    let s = 0.4 + p * 2.2;
                    scene[id].scale = v(s, s, s);
                }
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
        let mut kart = build(&mut scene, 0xff2e88, Look::default(), 12);
        for set in &kart.wheels {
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
        for fx in 0..3 {
            kart.set_look(&mut scene, Look { fx, ..kart.look });
            kart.animate_fx(&mut scene, 0.5);
        }
    }

    #[test]
    fn faces_point_outwards() {
        let mut b = Builder::new();
        b.sphere(Vector3::ZERO, 1.0, v(1.0, 1.0, 1.0), 12);
        let g = b.build();
        for (p, n) in g.positions.chunks(3).zip(g.normals.chunks(3)) {
            let d = p[0] * n[0] + p[1] * n[1] + p[2] * n[2];
            assert!(d > 0.0, "{p:?} {n:?}");
        }
        // Un balayage le long d'une courbe : chaque normale s'éloigne de l'axe.
        let mut b = Builder::new();
        let path = [v(0.0, 0.0, 0.0), v(1.0, 0.5, 0.0), v(2.0, 0.0, 0.5)];
        b.pipe(&path, &[0.2, 0.2, 0.2], 12);
        assert!(!b.is_empty());
    }

    #[test]
    fn the_lettering_reads() {
        // La barre du T est en haut de la lettre (ligne 6, `y` montant).
        assert!(ink("T", 0, 0, 1, 0, 6));
        assert!(!ink("T", 0, 0, 1, 0, 0));
        assert_eq!(text_width("TURBIX", 1), 35);
    }
}

// ----- Modèle importé (glTF) ----------------------------------------------------------------

/// Une pièce d'un modèle importé, prête à être placée dans une scène.
pub struct Part {
    pub geometry: Geometry,
    pub material: Material,
    /// Une roue : elle tourne autour de son centre `pivot` (selon `z`).
    pub wheel: bool,
    /// Une roue avant : elle braque aussi.
    pub front: bool,
    pub pivot: Vector3,
    /// Une pièce peinte : elle prend la couleur choisie au garage.
    pub paint: bool,
}

/// Un modèle importé, mis à l'échelle et orienté comme les karts du site.
pub struct Prepared {
    pub parts: Vec<Part>,
}

thread_local! {
    static MODEL: RefCell<Option<std::rc::Rc<Prepared>>> = const { RefCell::new(None) };
}

/// Vrai quand un modèle importé remplace les karts construits en Rust.
pub fn has_model() -> bool {
    MODEL.with(|m| m.borrow().is_some())
}

/// À partir de maintenant, [`build`] construit les karts avec ce modèle.
pub fn use_model(model: Prepared) {
    MODEL.with(|m| *m.borrow_mut() = Some(std::rc::Rc::new(model)));
}

/// Les noms qui désignent une roue et une pièce peinte.
fn is_wheel(name: &str) -> bool {
    let n = name.to_lowercase();
    ["wheel", "tire", "tyre", "roue", "pneu", "rim", "jante"]
        .iter()
        .any(|w| n.contains(w))
        && !n.contains("steering")
        && !n.contains("volant")
}

fn is_paint(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        "paint", "body", "carros", "livery", "livree", "fairing", "bodywork",
    ]
    .iter()
    .any(|w| n.contains(w))
}

/// Une couleur linéaire (comme dans glTF).
fn linear(c: [f32; 3]) -> paquets::scene::Color {
    paquets::scene::Color {
        r: c[0],
        g: c[1],
        b: c[2],
    }
}

/// Prépare un modèle glTF : il est tourné pour regarder vers `+x` (la plus grande
/// longueur à l'horizontale ; `yaw` en degrés pour corriger), mis à la longueur d'un
/// kart (1,85 m), centré et posé au sol. `images` : l'adresse de chaque image du modèle.
pub fn prepare(
    model: &crate::gltf::Model,
    images: &[Option<String>],
    yaw: Option<f32>,
) -> Prepared {
    // Les bornes du modèle tel qu'il est.
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &model.primitives {
        for v in p.positions.chunks(3) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
    }
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    // glTF regarde vers +z : un quart de tour l'amène vers +x, sauf si le modèle est
    // déjà plus long selon x.
    let auto = if size[2] > size[0] { 90.0f32 } else { 0.0 };
    let angle = (auto + yaw.unwrap_or(0.0)).to_radians();
    let (sn, cs) = angle.sin_cos();
    let length = size[0].max(size[2]).max(1e-4);
    let scale = 1.85 / length;
    let center = [(lo[0] + hi[0]) / 2.0, lo[1], (lo[2] + hi[2]) / 2.0];
    let place = |x: f32, y: f32, z: f32| {
        let (x, y, z) = (
            (x - center[0]) * scale,
            (y - center[1]) * scale,
            (z - center[2]) * scale,
        );
        v(x * cs + z * sn, y, -x * sn + z * cs)
    };
    let turn = |x: f32, y: f32, z: f32| v(x * cs + z * sn, y, -x * sn + z * cs);
    let texture = |r: Option<crate::gltf::TextureRef>, color: bool| {
        let url = images.get(r?.image)?.clone()?;
        let mut t = Texture::from_url(url).flip_y(false).wrap(
            paquets::scene::Wrapping::Repeat,
            paquets::scene::Wrapping::Repeat,
        );
        if !color {
            t.color_space = paquets::scene::ColorSpace::Linear;
        }
        Some(t)
    };
    let mut parts = Vec::new();
    for p in &model.primitives {
        let data = p
            .material
            .and_then(|m| model.materials.get(m))
            .cloned()
            .unwrap_or_default();
        let wheel = is_wheel(&p.name) || is_wheel(&data.name);
        let paint = !wheel && (is_paint(&p.name) || is_paint(&data.name));
        let mut positions = Vec::with_capacity(p.positions.len());
        let (mut plo, mut phi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for c in p.positions.chunks(3) {
            let q = place(c[0], c[1], c[2]);
            for (k, value) in [q.x, q.y, q.z].into_iter().enumerate() {
                plo[k] = plo[k].min(value);
                phi[k] = phi[k].max(value);
            }
            positions.extend_from_slice(&[q.x, q.y, q.z]);
        }
        let pivot = if wheel {
            v(
                (plo[0] + phi[0]) / 2.0,
                (plo[1] + phi[1]) / 2.0,
                (plo[2] + phi[2]) / 2.0,
            )
        } else {
            Vector3::ZERO
        };
        if wheel {
            for c in positions.chunks_mut(3) {
                c[0] -= pivot.x;
                c[1] -= pivot.y;
                c[2] -= pivot.z;
            }
        }
        let mut normals = Vec::with_capacity(p.normals.len());
        for n in p.normals.chunks(3) {
            let q = turn(n[0], n[1], n[2]);
            normals.extend_from_slice(&[q.x, q.y, q.z]);
        }
        let geometry = BufferGeometry::new(positions, normals, p.uvs.clone(), p.indices.clone());
        let [r, g, b, a] = data.base_color;
        let mut material = MeshStandardMaterial::new()
            .color(linear([r, g, b]))
            .metalness(data.metallic)
            .roughness(data.roughness)
            .emissive(linear(data.emissive));
        if let Some(t) = texture(data.base_texture, true) {
            material = material.map(t);
        }
        if let Some(t) = texture(data.metal_rough_texture, false) {
            material = material.roughness_metalness_map(t);
        }
        if let Some(t) = texture(data.normal_texture, false) {
            material = material
                .normal_map(t)
                .normal_scale(data.normal_scale, data.normal_scale);
        }
        if let Some(t) = texture(data.emissive_texture, true) {
            material = material.emissive_map(t);
        }
        match data.alpha_mode.as_str() {
            "BLEND" => material = material.transparent(true).opacity(a),
            "MASK" => material = material.alpha_test(data.alpha_cutoff),
            _ => {}
        }
        if data.double_sided {
            material = material.side(paquets::scene::Side::Double);
        }
        parts.push(Part {
            geometry,
            material: material.into(),
            wheel,
            front: wheel && pivot.x > 0.0,
            pivot,
            paint,
        });
    }
    Prepared { parts }
}

/// Construit un kart à partir du modèle importé : les roues tournent (et braquent à
/// l'avant), les pièces peintes prennent la couleur choisie.
pub fn from_model(scene: &mut Scene, model: &Prepared, paint: u32, look: Look) -> Kart {
    let root = scene.add(Group::new());
    let body = scene.add_to(root, Group::new());
    let driver = scene.add_to(body, Group::new());
    let empty = |scene: &mut Scene, parent: ObjectId| scene.add_to(parent, Group::new());
    let mut paint_ids = Vec::new();
    let mut spinners = Vec::new();
    let mut steer = Vec::new();
    for part in &model.parts {
        let mut material = part.material.clone();
        if part.paint {
            material.surface_mut().color = paint.into();
        }
        let mesh = Mesh::new(part.geometry.clone(), material);
        let id = if part.wheel {
            let parent = if part.front {
                let pivot = scene.add_to(root, Group::new());
                scene[pivot].position = part.pivot;
                steer.push(pivot);
                pivot
            } else {
                root
            };
            let spinner = scene.add_to(parent, Group::new());
            if !part.front {
                scene[spinner].position = part.pivot;
            }
            spinners.push(spinner);
            scene.add_to(spinner, mesh)
        } else {
            scene.add_to(body, mesh)
        };
        scene[id].cast_shadow = true;
        scene[id].receive_shadow = true;
        if part.paint {
            paint_ids.push(id);
        }
    }
    let dummy = empty(scene, root);
    let fx = effects(scene, body);
    let mut kart = Kart {
        root,
        body,
        paint: paint_ids,
        bodies: [dummy; 3],
        wheels: [[dummy; 4]; 3],
        wheel_sets: [dummy; 3],
        axle: dummy,
        steer,
        wheel: dummy,
        spoilers: [dummy; 3],
        fx,
        driver,
        spinners,
        look: Look {
            body: 9,
            ..Look::default()
        },
    };
    kart.set_look(scene, look);
    // Les choix de carrosserie ne s'appliquent pas à un modèle importé : tout reste visible.
    scene[dummy].visible = true;
    kart
}

#[cfg(test)]
mod model_tests {
    use super::*;

    #[test]
    fn an_imported_model_is_placed_like_a_kart() {
        let model = crate::gltf::load(&crate::gltf::tests::sample_glb()).unwrap();
        let prepared = prepare(&model, &[Some("blob:kart".into())], None);
        assert_eq!(prepared.parts.len(), 1);
        let part = &prepared.parts[0];
        // Le triangle s'appelle « wheel_front_left » : c'est une roue, avec un pivot.
        assert!(part.wheel);
        // Sa matière s'appelle « paint », mais une roue n'est jamais repeinte.
        assert!(!part.paint);
        let mut scene = Scene::new();
        let kart = from_model(&mut scene, &prepared, 0xff0000, Look::default());
        assert_eq!(kart.spinners.len(), 1);
        kart.spin(&mut scene, 1.0);
        kart.steer(&mut scene, 0.2);
        kart.set_paint(&mut scene, 0x00ff00);
    }
}
