//! Le serveur : une `paquets::App` avec les pages en trois langues, le plan du site et
//! l'application installable (PWA). Les fichiers statiques viennent de `public/` et le
//! paquet du navigateur de `pkg/` (trouvés par Paquets dans le dossier courant).

pub mod export;
pub mod pages;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use paquets::prelude::*;

use crate::i18n::{Lang, pick_lang};
use crate::routes::{self, Page as PageKind, Route, base, link};

pub struct Site {
    /// L'adresse publique, avec le chemin de base (`SITE_URL`) ; `None` : lue dans
    /// chaque requête.
    pub site_url: Option<String>,
    /// Le serveur en marche ; `false` pour l'export statique.
    pub live: bool,
    /// Empreinte courte de `public/site.css`, pour `?v=` dans son lien.
    pub css_version: String,
}

/// Le dossier du site : `SITE_DIR` s'il contient `public/`, sinon le dossier courant
/// s'il contient `public/`, sinon le dossier de la crate.
pub fn site_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SITE_DIR")
        .map(PathBuf::from)
        .filter(|dir| dir.join("public").is_dir())
    {
        return dir;
    }
    if Path::new("public").is_dir() {
        return PathBuf::from(".");
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// FNV-1a, assez pour distinguer les versions d'un fichier.
pub fn version(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")[..10].to_owned()
}

impl Site {
    /// Lit la feuille de style. Appelez [`routes::set_base`] avant.
    pub fn load(live: bool, site_url: Option<String>) -> Site {
        let css = std::fs::read(site_dir().join("public/site.css")).unwrap_or_default();
        Site {
            site_url: site_url
                .map(|u| u.trim().trim_end_matches('/').to_owned())
                .filter(|u| !u.is_empty())
                .map(|u| {
                    if u.ends_with(base()) {
                        u
                    } else {
                        format!("{u}{}", base())
                    }
                }),
            live,
            css_version: version(&css),
        }
    }

    /// L'adresse publique du site, avec le chemin de base.
    fn origin(&self, req: &Request) -> String {
        if let Some(url) = &self.site_url {
            return url.clone();
        }
        let header = |name: &str| {
            req.header(name)
                .map(|v| v.split(',').next().unwrap_or("").trim().to_owned())
        };
        let host = header("x-forwarded-host")
            .or_else(|| header("host"))
            .unwrap_or_else(|| "localhost".into());
        if host.is_empty()
            || !host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
        {
            return format!("http://localhost{}", base());
        }
        let proto = if header("x-forwarded-proto").as_deref() == Some("https") {
            "https"
        } else {
            "http"
        };
        format!("{proto}://{host}{}", base())
    }
}

/// `/` : l'accueil dans la langue préférée du navigateur.
fn root(req: &Request) -> Response {
    let lang = pick_lang(req.header("accept-language").unwrap_or(""));
    Redirect::to(link(&format!("/{}/", lang.code())))
        .into_response()
        .header("vary", "Accept-Language")
        .header("cache-control", "no-cache")
}

/// Une page : `/{lang}/`, `/{lang}/legal/`, `/{lang}/privacy/`.
fn page(site: &Site, req: &Request) -> Response {
    let path = req.path();
    let Some(route) = Route::parse(path) else {
        return not_found(site, req);
    };
    if route.page == PageKind::NotFound {
        return not_found(site, req);
    }
    if !path.ends_with('/') {
        let query = req
            .uri()
            .query()
            .map(|q| format!("?{q}"))
            .unwrap_or_default();
        return Redirect::permanent(format!("{}/{query}", link(path))).into_response();
    }
    // L'introduction joue à la première page d'accueil d'une visite.
    let intro =
        route.page == PageKind::Home && (!site.live || req.cookie("turbix-intro").is_none());
    let ctx = pages::Ctx {
        site,
        route,
        origin: site.origin(req),
        intro,
    };
    let response = pages::render(&ctx)
        .into_response()
        .header("cache-control", "no-cache");
    if intro && site.live {
        response.header("set-cookie", "turbix-intro=1; Path=/; SameSite=Lax")
    } else {
        response
    }
}

/// La page « introuvable », dans la langue de l'adresse ou du navigateur.
fn not_found(site: &Site, req: &Request) -> Response {
    let lang = Route::parse(req.path()).map_or_else(
        || pick_lang(req.header("accept-language").unwrap_or("")),
        |r| r.lang,
    );
    let ctx = pages::Ctx {
        site,
        route: Route::new(lang, PageKind::NotFound),
        origin: site.origin(req),
        intro: false,
    };
    pages::not_found(&ctx).into_response()
}

fn sitemap(site: &Site, req: &Request) -> Response {
    let origin = site.origin(req);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for route in Route::all() {
        xml.push_str(&format!("<url><loc>{origin}{}</loc>", route.path()));
        for lang in Lang::ALL {
            xml.push_str(&format!(
                r#"<xhtml:link rel="alternate" hreflang="{}" href="{origin}{}"/>"#,
                lang.code(),
                route.with_lang(lang).path()
            ));
        }
        xml.push_str(&format!(
            r#"<xhtml:link rel="alternate" hreflang="x-default" href="{origin}{}"/></url>"#,
            route.with_lang(Lang::Fr).path()
        ));
        xml.push('\n');
    }
    xml.push_str("</urlset>\n");
    Response::new()
        .header("content-type", "application/xml; charset=utf-8")
        .send(xml)
}

fn robots(site: &Site, req: &Request) -> Response {
    let origin = site.origin(req);
    Response::new()
        .header("content-type", "text/plain; charset=utf-8")
        .send(format!(
            "User-agent: *\nAllow: /\n\nSitemap: {origin}/sitemap.xml\n"
        ))
}

/// Une route dont le handler n'a besoin que du site et de la requête.
fn route(app: &mut App, path: &str, site: &Arc<Site>, handler: fn(&Site, &Request) -> Response) {
    let site = site.clone();
    app.get(path, move |req: Request| {
        let site = site.clone();
        async move { handler(&site, &req) }
    });
}

/// Les icônes de l'application installable : `public/assets/icons/`.
pub const PWA_ICONS: [(&str, &str); 3] = [
    ("/assets/icons/icon-192.png", "192x192"),
    ("/assets/icons/icon-512.png", "512x512"),
    ("/assets/icons/icon-maskable-512.png", "512x512"),
];

/// L'application, prête à tourner ou à être testée.
pub fn app(site: Arc<Site>) -> App {
    let mut app = App::new();
    app.get("/", |req: Request| async move { root(&req) });
    route(&mut app, "/sitemap.xml", &site, sitemap);
    route(&mut app, "/robots.txt", &site, robots);
    for path in ["/:lang", "/:lang/:page"] {
        route(&mut app, path, &site, page);
    }
    // Installable sur téléphone et ordinateur, lisible hors ligne.
    app.pwa(
        Pwa::new("TURBIX")
            .short_name("TURBIX")
            .description("TURBIX — Race. Drift. Dominate.")
            .start_url("/{lang}/")
            .display("standalone")
            .theme_color("#140a33")
            .background_color("#140a33")
            .categories(["games", "entertainment"])
            .icon(PWA_ICONS[0].0, PWA_ICONS[0].1, "image/png")
            .icon(PWA_ICONS[1].0, PWA_ICONS[1].1, "image/png")
            .maskable_icon(PWA_ICONS[2].0, PWA_ICONS[2].1, "image/png"),
    );
    let fallback = site.clone();
    app.fallback(move |req: Request| {
        let site = fallback.clone();
        async move { not_found(&site, &req) }
    });
    app
}

/// `cargo run` : le serveur, sur `PORT` (Heroku) ou 3000.
pub fn run() -> io::Result<()> {
    routes::set_base(&std::env::var("BASE_PATH").unwrap_or_default());
    // Paquets sert `public/` et `pkg/` depuis le dossier courant.
    let dir = site_dir();
    if dir != Path::new(".") {
        std::env::set_current_dir(&dir)?;
    }
    let site = Arc::new(Site::load(true, std::env::var("SITE_URL").ok()));
    app(site).run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_change_with_the_content() {
        assert_eq!(version(b"a").len(), 10);
        assert_ne!(version(b"a"), version(b"b"));
    }
}
