//! Un lecteur glTF 2.0 (fichiers `.glb`, ou `.gltf` avec ses tampons), écrit en Rust :
//! maillages (positions, normales, coordonnées de texture, indices), matières PBR
//! (couleur de base, métal, rugosité, normales, émission, transparence), images et
//! hiérarchie des nœuds. Les transformations des nœuds sont appliquées aux sommets ;
//! chaque primitive garde le nom de son nœud et de sa matière.
//!
//! Spécification : <https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html>.

use paquets::serde_json::{self, Value};

/// Une image du modèle : des octets intégrés (avec leur type MIME) ou une adresse.
#[derive(Clone, Debug, PartialEq)]
pub enum Image {
    Bytes { mime: String, data: Vec<u8> },
    Uri(String),
}

/// Une référence de texture : l'image et le jeu de coordonnées.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureRef {
    pub image: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaterialData {
    pub name: String,
    pub base_color: [f32; 4],
    pub base_texture: Option<TextureRef>,
    pub metallic: f32,
    pub roughness: f32,
    pub metal_rough_texture: Option<TextureRef>,
    pub normal_texture: Option<TextureRef>,
    pub normal_scale: f32,
    pub emissive: [f32; 3],
    pub emissive_texture: Option<TextureRef>,
    /// `OPAQUE`, `MASK` ou `BLEND`.
    pub alpha_mode: String,
    pub alpha_cutoff: f32,
    pub double_sided: bool,
}

impl Default for MaterialData {
    fn default() -> Self {
        MaterialData {
            name: String::new(),
            base_color: [1.0; 4],
            base_texture: None,
            metallic: 1.0,
            roughness: 1.0,
            metal_rough_texture: None,
            normal_texture: None,
            normal_scale: 1.0,
            emissive: [0.0; 3],
            emissive_texture: None,
            alpha_mode: "OPAQUE".into(),
            alpha_cutoff: 0.5,
            double_sided: false,
        }
    }
}

/// Une primitive, ses sommets déjà placés dans le repère du modèle.
#[derive(Clone, Debug, PartialEq)]
pub struct Primitive {
    /// Le nom du nœud (ou, à défaut, du maillage).
    pub name: String,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub material: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub primitives: Vec<Primitive>,
    pub materials: Vec<MaterialData>,
    pub images: Vec<Image>,
}

/// Les erreurs de lecture.
#[derive(Debug, PartialEq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn err<T>(message: impl Into<String>) -> Result<T, Error> {
    Err(Error(message.into()))
}

/// Sépare un `.glb` en son JSON et son tampon binaire ; un `.gltf` est déjà du JSON.
pub fn split(bytes: &[u8]) -> Result<(Value, Option<Vec<u8>>), Error> {
    if bytes.len() >= 12 && &bytes[0..4] == b"glTF" {
        let u32_at = |i: usize| {
            u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) as usize
        };
        let mut at = 12;
        let mut json = None;
        let mut bin = None;
        while at + 8 <= bytes.len() {
            let (len, kind) = (u32_at(at), u32_at(at + 4));
            let end = (at + 8 + len).min(bytes.len());
            let chunk = &bytes[at + 8..end];
            match kind {
                0x4E4F_534A => {
                    json = Some(
                        serde_json::from_slice(chunk).map_err(|e| Error(format!("JSON : {e}")))?,
                    )
                }
                0x004E_4942 => bin = Some(chunk.to_vec()),
                _ => {}
            }
            at = end;
        }
        match json {
            Some(json) => Ok((json, bin)),
            None => err("GLB sans JSON"),
        }
    } else {
        let json = serde_json::from_slice(bytes).map_err(|e| Error(format!("JSON : {e}")))?;
        Ok((json, None))
    }
}

/// Les adresses des tampons externes d'un `.gltf` (à télécharger avant [`parse`]).
pub fn external_buffers(json: &Value) -> Vec<Option<String>> {
    json["buffers"]
        .as_array()
        .map(|buffers| {
            buffers
                .iter()
                .map(|b| b["uri"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Décode une adresse `data:…;base64,…`.
pub fn data_uri(uri: &str) -> Option<Vec<u8>> {
    let (_, data) = uri.strip_prefix("data:")?.split_once(";base64,")?;
    base64(data)
}

fn base64(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in text
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != b'=')
    {
        acc = (acc << 6) | u32::from(value(c)?);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

type Mat = [f32; 16];

const IDENTITY: Mat = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// `a × b`, matrices en colonnes (comme glTF).
fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    m
}

fn trs(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> Mat {
    let [x, y, z, w] = q;
    let (x2, y2, z2) = (x + x, y + y, z + z);
    let (xx, xy, xz) = (x * x2, x * y2, x * z2);
    let (yy, yz, zz) = (y * y2, y * z2, z * z2);
    let (wx, wy, wz) = (w * x2, w * y2, w * z2);
    [
        (1.0 - (yy + zz)) * s[0],
        (xy + wz) * s[0],
        (xz - wy) * s[0],
        0.0,
        (xy - wz) * s[1],
        (1.0 - (xx + zz)) * s[1],
        (yz + wx) * s[1],
        0.0,
        (xz + wy) * s[2],
        (yz - wx) * s[2],
        (1.0 - (xx + yy)) * s[2],
        0.0,
        t[0],
        t[1],
        t[2],
        1.0,
    ]
}

fn floats<const N: usize>(v: &Value, default: [f32; N]) -> [f32; N] {
    let mut out = default;
    if let Some(a) = v.as_array() {
        for (o, x) in out.iter_mut().zip(a) {
            *o = x.as_f64().unwrap_or(0.0) as f32;
        }
    }
    out
}

/// Lit le contenu d'un accesseur : `components` nombres par élément.
fn accessor(json: &Value, buffers: &[Vec<u8>], index: usize) -> Result<(Vec<f32>, usize), Error> {
    let a = &json["accessors"][index];
    let count = a["count"].as_u64().unwrap_or(0) as usize;
    let components = match a["type"].as_str().unwrap_or("") {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        "MAT4" => 16,
        other => return err(format!("type d'accesseur inconnu : {other}")),
    };
    let kind = a["componentType"].as_u64().unwrap_or(0);
    let size = match kind {
        5120 | 5121 => 1,
        5122 | 5123 => 2,
        5125 | 5126 => 4,
        other => return err(format!("composante inconnue : {other}")),
    };
    let mut out = vec![0.0f32; count * components];
    let Some(view_index) = a["bufferView"].as_u64() else {
        return Ok((out, components));
    };
    let view = &json["bufferViews"][view_index as usize];
    let buffer = buffers
        .get(view["buffer"].as_u64().unwrap_or(0) as usize)
        .ok_or_else(|| Error("tampon manquant".into()))?;
    let base = view["byteOffset"].as_u64().unwrap_or(0) as usize
        + a["byteOffset"].as_u64().unwrap_or(0) as usize;
    let stride = view["byteStride"]
        .as_u64()
        .map_or(components * size, |s| s as usize);
    let normalized = a["normalized"].as_bool().unwrap_or(false);
    for i in 0..count {
        for c in 0..components {
            let at = base + i * stride + c * size;
            let Some(raw) = buffer.get(at..at + size) else {
                return err("accesseur hors du tampon");
            };
            let value = match kind {
                5126 => f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]),
                5125 => u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as f32,
                5123 => {
                    let v = u16::from_le_bytes([raw[0], raw[1]]) as f32;
                    if normalized { v / 65535.0 } else { v }
                }
                5122 => {
                    let v = i16::from_le_bytes([raw[0], raw[1]]) as f32;
                    if normalized {
                        (v / 32767.0).max(-1.0)
                    } else {
                        v
                    }
                }
                5121 => {
                    let v = raw[0] as f32;
                    if normalized { v / 255.0 } else { v }
                }
                _ => {
                    let v = raw[0] as i8 as f32;
                    if normalized { (v / 127.0).max(-1.0) } else { v }
                }
            };
            out[i * components + c] = value;
        }
    }
    Ok((out, components))
}

fn texture_ref(json: &Value, info: &Value) -> Option<TextureRef> {
    let texture = info["index"].as_u64()? as usize;
    let image = json["textures"][texture]["source"].as_u64()? as usize;
    Some(TextureRef { image })
}

/// Lit le modèle. `buffers` : le tampon binaire du `.glb` (s'il y en a un), puis les
/// tampons externes, dans l'ordre de `buffers` du JSON.
pub fn parse(json: &Value, buffers: Vec<Vec<u8>>) -> Result<Model, Error> {
    let mut buffers = buffers;
    // Les tampons en `data:` du JSON.
    if let Some(list) = json["buffers"].as_array() {
        for (i, b) in list.iter().enumerate() {
            if let Some(bytes) = b["uri"].as_str().and_then(data_uri) {
                if i < buffers.len() {
                    buffers[i] = bytes;
                } else {
                    buffers.push(bytes);
                }
            }
        }
    }
    let materials = json["materials"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|m| {
                    let pbr = &m["pbrMetallicRoughness"];
                    MaterialData {
                        name: m["name"].as_str().unwrap_or("").to_owned(),
                        base_color: floats(&pbr["baseColorFactor"], [1.0; 4]),
                        base_texture: texture_ref(json, &pbr["baseColorTexture"]),
                        metallic: pbr["metallicFactor"].as_f64().unwrap_or(1.0) as f32,
                        roughness: pbr["roughnessFactor"].as_f64().unwrap_or(1.0) as f32,
                        metal_rough_texture: texture_ref(json, &pbr["metallicRoughnessTexture"]),
                        normal_texture: texture_ref(json, &m["normalTexture"]),
                        normal_scale: m["normalTexture"]["scale"].as_f64().unwrap_or(1.0) as f32,
                        emissive: floats(&m["emissiveFactor"], [0.0; 3]),
                        emissive_texture: texture_ref(json, &m["emissiveTexture"]),
                        alpha_mode: m["alphaMode"].as_str().unwrap_or("OPAQUE").to_owned(),
                        alpha_cutoff: m["alphaCutoff"].as_f64().unwrap_or(0.5) as f32,
                        double_sided: m["doubleSided"].as_bool().unwrap_or(false),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let images = json["images"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|img| {
                    if let Some(view) = img["bufferView"].as_u64() {
                        let v = &json["bufferViews"][view as usize];
                        let buffer = buffers.get(v["buffer"].as_u64().unwrap_or(0) as usize);
                        let start = v["byteOffset"].as_u64().unwrap_or(0) as usize;
                        let len = v["byteLength"].as_u64().unwrap_or(0) as usize;
                        let data = buffer
                            .and_then(|b| b.get(start..start + len))
                            .map(<[u8]>::to_vec)
                            .unwrap_or_default();
                        Image::Bytes {
                            mime: img["mimeType"].as_str().unwrap_or("image/png").to_owned(),
                            data,
                        }
                    } else {
                        Image::Uri(img["uri"].as_str().unwrap_or("").to_owned())
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let mut model = Model {
        primitives: Vec::new(),
        materials,
        images,
    };
    let scene = json["scene"].as_u64().unwrap_or(0) as usize;
    let roots: Vec<usize> = json["scenes"][scene]["nodes"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|n| n.as_u64().map(|n| n as usize))
                .collect()
        })
        .unwrap_or_else(|| (0..json["nodes"].as_array().map_or(0, Vec::len)).collect());
    let mut stack: Vec<(usize, Mat, String, usize)> = roots
        .into_iter()
        .map(|n| (n, IDENTITY, String::new(), 0))
        .collect();
    while let Some((index, parent, inherited, depth)) = stack.pop() {
        if depth > 64 {
            return err("hiérarchie trop profonde");
        }
        let node = &json["nodes"][index];
        let local = if node["matrix"].is_array() {
            floats(&node["matrix"], IDENTITY)
        } else {
            trs(
                floats(&node["translation"], [0.0; 3]),
                floats(&node["rotation"], [0.0, 0.0, 0.0, 1.0]),
                floats(&node["scale"], [1.0; 3]),
            )
        };
        let world = mul(&parent, &local);
        let own = node["name"].as_str().unwrap_or("");
        // Le nom le plus parlant : celui du nœud, sinon celui d'un parent.
        let name = if own.is_empty() {
            inherited.clone()
        } else {
            format!("{inherited}/{own}")
        };
        if let Some(mesh) = node["mesh"].as_u64() {
            let mesh = &json["meshes"][mesh as usize];
            let mesh_name = mesh["name"].as_str().unwrap_or("");
            for p in mesh["primitives"].as_array().into_iter().flatten() {
                if p["mode"].as_u64().unwrap_or(4) != 4 {
                    continue;
                }
                let Some(pos) = p["attributes"]["POSITION"].as_u64() else {
                    continue;
                };
                let (positions, _) = accessor(json, &buffers, pos as usize)?;
                let count = positions.len() / 3;
                let normals = match p["attributes"]["NORMAL"].as_u64() {
                    Some(n) => accessor(json, &buffers, n as usize)?.0,
                    None => Vec::new(),
                };
                let uvs = match p["attributes"]["TEXCOORD_0"].as_u64() {
                    Some(t) => accessor(json, &buffers, t as usize)?.0,
                    None => vec![0.0; count * 2],
                };
                let indices: Vec<u32> = match p["indices"].as_u64() {
                    Some(i) => accessor(json, &buffers, i as usize)?
                        .0
                        .into_iter()
                        .map(|v| v as u32)
                        .collect(),
                    None => (0..count as u32).collect(),
                };
                // Les sommets dans le repère du modèle.
                let m = &world;
                let mut placed = Vec::with_capacity(positions.len());
                for v in positions.chunks(3) {
                    for r in 0..3 {
                        placed.push(m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r]);
                    }
                }
                let mut turned = Vec::with_capacity(normals.len());
                for n in normals.chunks(3) {
                    let mut out = [0.0f32; 3];
                    for (r, o) in out.iter_mut().enumerate() {
                        *o = m[r] * n[0] + m[4 + r] * n[1] + m[8 + r] * n[2];
                    }
                    let len = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2])
                        .sqrt()
                        .max(1e-6);
                    turned.extend(out.iter().map(|x| x / len));
                }
                // Un repère retourné (échelle négative) inverse les faces.
                let det = m[0] * (m[5] * m[10] - m[9] * m[6]) - m[4] * (m[1] * m[10] - m[9] * m[2])
                    + m[8] * (m[1] * m[6] - m[5] * m[2]);
                let mut indices = indices;
                if det < 0.0 {
                    for t in indices.chunks_mut(3) {
                        t.swap(1, 2);
                    }
                }
                model.primitives.push(Primitive {
                    name: if name.is_empty() {
                        mesh_name.to_owned()
                    } else {
                        format!("{name}/{mesh_name}")
                    },
                    positions: placed,
                    normals: turned,
                    uvs,
                    indices,
                    material: p["material"].as_u64().map(|m| m as usize),
                });
            }
        }
        for child in node["children"].as_array().into_iter().flatten() {
            if let Some(c) = child.as_u64() {
                stack.push((c as usize, world, name.clone(), depth + 1));
            }
        }
    }
    if model.primitives.is_empty() {
        return err("aucun maillage dans le modèle");
    }
    Ok(model)
}

/// Lit un `.glb` (ou un `.gltf` sans tampon externe).
pub fn load(bytes: &[u8]) -> Result<Model, Error> {
    let (json, bin) = split(bytes)?;
    parse(&json, bin.into_iter().collect())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Un petit `.glb` : un triangle dans un nœud « wheel_front_left » décalé de 2 m,
    /// avec une matière nommée « paint » et une image PNG intégrée.
    pub fn sample_glb() -> Vec<u8> {
        let mut bin = Vec::new();
        for f in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
            bin.extend_from_slice(&f.to_le_bytes());
        }
        for i in [0u16, 1, 2, 0] {
            bin.extend_from_slice(&i.to_le_bytes());
        }
        let png = b"\x89PNG fake".to_vec();
        let image_offset = bin.len();
        bin.extend_from_slice(&png);
        while !bin.len().is_multiple_of(4) {
            bin.push(0);
        }
        let json = serde_json::json!({
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"name": "kart", "children": [1]}, {"name": "wheel_front_left", "mesh": 0, "translation": [2.0, 0.0, 0.0]}],
            "meshes": [{"name": "tire", "primitives": [{"attributes": {"POSITION": 0}, "indices": 1, "material": 0}]}],
            "materials": [{"name": "paint", "pbrMetallicRoughness": {"baseColorFactor": [1.0, 0.0, 0.0, 1.0], "metallicFactor": 0.2, "roughnessFactor": 0.4, "baseColorTexture": {"index": 0}}}],
            "textures": [{"source": 0}],
            "images": [{"bufferView": 2, "mimeType": "image/png"}],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"},
                {"bufferView": 1, "componentType": 5123, "count": 3, "type": "SCALAR"}
            ],
            "bufferViews": [
                {"buffer": 0, "byteOffset": 0, "byteLength": 36},
                {"buffer": 0, "byteOffset": 36, "byteLength": 6},
                {"buffer": 0, "byteOffset": image_offset, "byteLength": png.len()}
            ],
            "buffers": [{"byteLength": bin.len()}]
        });
        let mut text = serde_json::to_vec(&json).unwrap();
        while !text.len().is_multiple_of(4) {
            text.push(b' ');
        }
        let mut glb = Vec::new();
        glb.extend_from_slice(b"glTF");
        glb.extend_from_slice(&2u32.to_le_bytes());
        glb.extend_from_slice(&((12 + 8 + text.len() + 8 + bin.len()) as u32).to_le_bytes());
        glb.extend_from_slice(&(text.len() as u32).to_le_bytes());
        glb.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
        glb.extend_from_slice(&text);
        glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        glb.extend_from_slice(&0x004E_4942u32.to_le_bytes());
        glb.extend_from_slice(&bin);
        glb
    }

    #[test]
    fn reads_a_glb() {
        let model = load(&sample_glb()).unwrap();
        assert_eq!(model.primitives.len(), 1);
        let p = &model.primitives[0];
        assert!(p.name.contains("wheel_front_left"), "{}", p.name);
        // La translation du nœud est appliquée.
        assert_eq!(&p.positions[0..3], &[2.0, 0.0, 0.0]);
        assert_eq!(&p.positions[3..6], &[3.0, 0.0, 0.0]);
        assert_eq!(p.indices, vec![0, 1, 2]);
        assert_eq!(model.materials[0].name, "paint");
        assert_eq!(model.materials[0].base_color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(
            model.materials[0].base_texture,
            Some(TextureRef { image: 0 })
        );
        assert!(
            matches!(&model.images[0], Image::Bytes { mime, data } if mime == "image/png" && data.starts_with(b"\x89PNG"))
        );
    }

    #[test]
    fn decodes_base64_and_rejects_garbage() {
        assert_eq!(base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(
            data_uri("data:application/octet-stream;base64,AAEC").unwrap(),
            vec![0, 1, 2]
        );
        assert!(load(b"not a model").is_err());
    }

    #[test]
    fn rotations_are_applied() {
        // Un quart de tour autour de y envoie x sur -z.
        let m = trs(
            [0.0; 3],
            [
                0.0,
                std::f32::consts::FRAC_1_SQRT_2,
                0.0,
                std::f32::consts::FRAC_1_SQRT_2,
            ],
            [1.0; 3],
        );
        let x = [m[0], m[1], m[2]];
        assert!((x[0]).abs() < 1e-5 && (x[2] + 1.0).abs() < 1e-5, "{x:?}");
    }
}
