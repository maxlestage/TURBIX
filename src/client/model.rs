//! Le modèle 3D professionnel du kart : `models/kart.glb` (et, facultatif,
//! `models/kart.json`, par exemple `{"yaw": 180}` pour le retourner). S'il est présent,
//! il remplace le kart construit en Rust dans toutes les scènes ; sinon rien ne change.

use paquets::serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use super::window;
use crate::gltf::{self, Image};
use crate::kart3d;
use crate::routes::link;

async fn fetch_bytes(url: &str) -> Option<Vec<u8>> {
    let response = JsFuture::from(window().fetch_with_str(url))
        .await
        .ok()?
        .dyn_into::<web_sys::Response>()
        .ok()?;
    if !response.ok() {
        return None;
    }
    let buffer = JsFuture::from(response.array_buffer().ok()?).await.ok()?;
    Some(js_sys::Uint8Array::new(&buffer).to_vec())
}

/// Une adresse `data:` pour des octets d'image (la politique de sécurité des pages
/// autorise `data:`, pas `blob:`).
fn data_url(mime: &str, data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 32);
    out.push_str("data:");
    out.push_str(mime);
    out.push_str(";base64,");
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Charge le modèle s'il existe. Renvoie vrai quand il est prêt.
pub async fn load() -> bool {
    let folder = link("/models/");
    let Some(bytes) = fetch_bytes(&format!("{folder}kart.glb")).await else {
        return false;
    };
    let Ok((json, bin)) = gltf::split(&bytes) else {
        web_sys::console::warn_1(&"models/kart.glb : fichier illisible".into());
        return false;
    };
    // Le tampon du .glb, puis les tampons externes d'un .gltf.
    let mut buffers = Vec::new();
    for (i, uri) in gltf::external_buffers(&json).into_iter().enumerate() {
        if i == 0
            && let Some(bin) = &bin
        {
            buffers.push(bin.clone());
            continue;
        }
        match uri {
            Some(uri) if !uri.starts_with("data:") => {
                buffers.push(
                    fetch_bytes(&format!("{folder}{uri}"))
                        .await
                        .unwrap_or_default(),
                );
            }
            _ => buffers.push(Vec::new()),
        }
    }
    if buffers.is_empty()
        && let Some(bin) = bin
    {
        buffers.push(bin);
    }
    let model = match gltf::parse(&json, buffers) {
        Ok(model) => model,
        Err(e) => {
            web_sys::console::warn_1(&format!("models/kart.glb : {e}").into());
            return false;
        }
    };
    let images: Vec<Option<String>> = model
        .images
        .iter()
        .map(|image| match image {
            Image::Bytes { mime, data } => Some(data_url(mime, data)),
            Image::Uri(uri) if uri.starts_with("data:") => Some(uri.clone()),
            Image::Uri(uri) => Some(format!("{folder}{uri}")),
        })
        .collect();
    let settings: Option<Value> = fetch_bytes(&format!("{folder}kart.json"))
        .await
        .and_then(|b| paquets::serde_json::from_slice(&b).ok());
    let yaw = settings
        .as_ref()
        .and_then(|s| s["yaw"].as_f64())
        .map(|y| y as f32);
    kart3d::use_model(kart3d::prepare(&model, &images, yaw));
    true
}
