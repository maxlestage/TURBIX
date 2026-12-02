//! `turbix export <dossier>` : tout le site en fichiers statiques, pour GitHub Pages ou
//! n'importe quel hébergeur statique. Chaque page vient du serveur lui-même, par le
//! client de test en mémoire de Paquets (`app.test()`) : les deux sont identiques.
//!
//! Ce qu'un hébergeur statique ne sait pas faire est remplacé : `/` et `404.html`
//! choisissent la langue dans le navigateur au lieu d'une redirection par
//! `Accept-Language`, et chaque langue a sa page « introuvable ».

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{Site, app, pages, site_dir};
use crate::i18n::Lang;
use crate::routes::{Route, base, set_base};

/// L'adresse des URL canoniques et Open Graph quand `SITE_URL` n'est pas défini.
fn default_site_url(base: &str) -> String {
    if base.is_empty() {
        "http://localhost:3000".to_owned()
    } else {
        format!("https://maxlestage.github.io{base}")
    }
}

/// Écrit le site dans `out`, liens derrière `base_path` (`""` ou `/TURBIX`), adresses
/// absolues sur `site_url`. Renvoie le nombre de fichiers écrits.
pub async fn export(out: &Path, base_path: &str, site_url: Option<String>) -> io::Result<usize> {
    set_base(base_path);
    let base = base();
    let out = std::path::absolute(out)?;
    // Paquets trouve `pkg/` (le paquet du navigateur) dans le dossier courant.
    let dir = std::path::absolute(site_dir())?;
    std::env::set_current_dir(&dir)?;
    if !dir.join("pkg").is_dir() {
        eprintln!("attention : pkg/ manque, les pages ne seront pas animées (voir README.md)");
    }
    let site_url = site_url
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| default_site_url(base));
    let site = Arc::new(Site::load(false, Some(site_url)));
    let mut app = app(site.clone());
    // Des fichiers statiques n'ont pas de serveur à protéger, et l'export demande toutes
    // les pages d'un coup (la limitation de débit l'arrêterait).
    app.security(None);
    let client = app.test().await;

    let mut written = 0;
    let mut write = |path: &str, bytes: &[u8]| -> io::Result<()> {
        let file = out.join(path.trim_start_matches('/'));
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, bytes)?;
        written += 1;
        Ok(())
    };
    let get = |path: String, expected: u16| {
        let client = &client;
        async move {
            let res = client.get(&path).await;
            if res.status().as_u16() != expected {
                return Err(io::Error::other(format!(
                    "GET {path} : {} au lieu de {expected}",
                    res.status()
                )));
            }
            Ok(res.text())
        }
    };

    for route in Route::all() {
        let html = get(route.path(), 200).await?;
        write(
            &format!("{}index.html", route.path()),
            with_base(&html, base).as_bytes(),
        )?;
    }
    // La racine et les adresses inconnues : la page choisit la langue elle-même.
    let origin = site.site_url.clone().unwrap_or_default();
    for (file, target) in [("index.html", ""), ("404.html", "404/")] {
        let html = pages::language_picker(&site, &origin, target).render();
        write(file, with_base(&html, base).as_bytes())?;
    }
    for lang in Lang::ALL {
        let missing = get(format!("/{}/404/", lang.code()), 404).await?;
        write(
            &format!("/{}/404/index.html", lang.code()),
            with_base(&missing, base).as_bytes(),
        )?;
    }
    // La PWA : le manifeste et le service worker listent des adresses absolues.
    let mut pwa_files = vec!["/manifest.webmanifest".to_owned(), "/sw.js".to_owned()];
    pwa_files.extend(
        Lang::ALL
            .iter()
            .map(|l| format!("/{}/manifest.webmanifest", l.code())),
    );
    for file in pwa_files {
        let body = get(file.clone(), 200).await?;
        write(&file, with_base_everywhere(&body, base).as_bytes())?;
    }
    for file in ["/sitemap.xml", "/robots.txt"] {
        let body = get(file.to_owned(), 200).await?;
        write(file, body.as_bytes())?;
    }
    for folder in ["public", "pkg"] {
        let root = dir.join(folder);
        let prefix = if folder == "pkg" { "pkg/" } else { "" };
        for file in files(&root) {
            let relative = file.strip_prefix(&root).map_err(io::Error::other)?;
            let url = format!("{prefix}{}", relative.to_string_lossy().replace('\\', "/"));
            // Les fichiers de wasm-bindgen inutiles pour exécuter le paquet.
            if url.ends_with(".gitignore") || url.ends_with("package.json") {
                continue;
            }
            write(&url, &std::fs::read(&file)?)?;
        }
    }
    // Les fichiers sont servis tels quels : pas de Jekyll sur GitHub Pages.
    write(".nojekyll", b"")?;
    Ok(written)
}

/// Les adresses que Paquets écrit lui-même (le chargeur des îlots : `/pkg/…`, le
/// manifeste, le service worker) ne connaissent pas le chemin de base : elles le
/// reçoivent ici. Les liens du site l'ont déjà.
pub fn with_base(html: &str, base: &str) -> String {
    if base.is_empty() {
        return html.to_owned();
    }
    let mut html = html
        .replace("\"/pkg/", &format!("\"{base}/pkg/"))
        .replace(
            "\"/manifest.webmanifest\"",
            &format!("\"{base}/manifest.webmanifest\""),
        )
        .replace("\"/sw.js\"", &format!("\"{base}/sw.js\""));
    for lang in Lang::ALL {
        let manifest = format!("\"/{}/manifest.webmanifest\"", lang.code());
        html = html.replace(&manifest, &format!("\"{base}{}", &manifest[1..]));
    }
    html
}

/// Chaque adresse absolue d'un fichier JSON ou JavaScript (`"/…"`) derrière `base`.
pub fn with_base_everywhere(text: &str, base: &str) -> String {
    if base.is_empty() {
        return text.to_owned();
    }
    text.replace("\"/", &format!("\"{base}/"))
}

/// Chaque fichier sous `dir`, récursivement.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_the_islands_loader() {
        let html = r#"<link rel="modulepreload" href="/pkg/a.js"/><link rel="manifest" href="/fr/manifest.webmanifest"/>"#;
        let out = with_base(html, "/TURBIX");
        assert!(out.contains("\"/TURBIX/pkg/a.js\""));
        assert!(out.contains("\"/TURBIX/fr/manifest.webmanifest\""));
        assert_eq!(with_base(html, ""), html);
        assert_eq!(
            default_site_url("/TURBIX"),
            "https://maxlestage.github.io/TURBIX"
        );
    }
}
