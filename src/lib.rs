//! Le site de présentation de TURBIX, écrit avec Paquets : les textes, les routes et les
//! îlots partagés par le serveur et le navigateur, le serveur (natif) et le paquet du
//! navigateur (wasm32).

pub mod data;
pub mod gltf;
pub mod i18n;
pub mod icons;
pub mod islands;
pub mod kart3d;
pub mod roster;
pub mod routes;
pub mod toon;

#[cfg(not(target_arch = "wasm32"))]
pub mod server;

#[cfg(target_arch = "wasm32")]
mod client;
