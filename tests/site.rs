//! Le site entier, servi en mémoire : chaque page répond dans chaque langue, avec ses
//! textes, ses liens, l'application installable et le plan du site.

use std::sync::Arc;

use turbix::i18n::Lang;
use turbix::routes::Route;
use turbix::server::{PWA_ICONS, Site, app};

async fn client() -> paquets::test::TestClient {
    let site = Arc::new(Site::load(true, Some("https://turbix.example".into())));
    let mut app = app(site);
    app.security(None);
    app.test().await
}

#[tokio::test]
async fn every_page_answers_in_every_language() {
    let client = client().await;
    for route in Route::all() {
        let res = client.get(&route.path()).await;
        assert_eq!(res.status(), 200, "{}", route.path());
        let html = res.text();
        assert!(
            html.contains(&format!("<html lang=\"{}\"", route.lang.code())),
            "{}",
            route.path()
        );
        assert!(html.contains("TURBIX"), "{}", route.path());
        for lang in Lang::ALL {
            assert!(
                html.contains(&format!("hreflang=\"{}\"", lang.code())),
                "{} : pas de lien vers {}",
                route.path(),
                lang.code()
            );
        }
    }
}

#[tokio::test]
async fn the_home_page_has_every_section() {
    let client = client().await;
    for lang in Lang::ALL {
        let t = lang.texts();
        let html = client.get(&format!("/{}/", lang.code())).await.text();
        for id in [
            "concept", "access", "gameplay", "race", "items", "tracks", "crew", "garage", "modes",
            "progress", "ideas", "art", "tech", "roadmap", "rules", "vision", "faq",
        ] {
            assert!(
                html.contains(&format!("id=\"{id}\"")),
                "{id} manque en {}",
                lang.code()
            );
        }
        for (name, _, _) in t.items {
            assert!(html.contains(name), "{name}");
        }
        assert!(html.contains("race-canvas"));
        for island in ["pilots", "karts", "circuits", "controls"] {
            assert!(
                html.contains(&format!("data-island=\"{island}\"")),
                "{island}"
            );
        }
        // Les 50 pilotes, les 50 karts et les 50 circuits sont tous dans la page.
        for c in turbix::roster::CHARACTERS {
            assert!(
                html.contains(&format!("title=\"{}\"", c.name)),
                "{}",
                c.name
            );
        }
        for k in turbix::roster::KARTS {
            assert!(
                html.contains(&format!("title=\"{}\"", k.name)),
                "{}",
                k.name
            );
        }
        for c in turbix::roster::CIRCUITS {
            assert!(html.contains(c.name), "{}", c.name);
        }
        for secret in t.secrets {
            assert!(html.contains(secret), "passage secret {secret}");
        }
        assert!(
            html.contains("race__secret"),
            "la bannière du passage secret"
        );
        assert!(html.contains("Race. Drift. Dominate."));
        assert!(html.contains("ctl__pads"), "la manette à une main");
        assert!(html.contains(t.profile_title));
        assert!(html.contains("Unity 6"));
        for rule in t.rules {
            assert!(html.contains(rule), "{rule}");
        }
        assert!(html.contains("class=\"footer\""));
    }
}

#[tokio::test]
async fn the_root_redirects_to_the_language_of_the_browser() {
    let client = client().await;
    let res = client
        .get("/")
        .header("accept-language", "es-ES,es;q=0.9")
        .await;
    assert_eq!(res.status(), 302);
    assert_eq!(res.header("location"), Some("/es/"));
}

#[tokio::test]
async fn unknown_pages_are_not_found() {
    let client = client().await;
    let res = client.get("/fr/nulle-part").await;
    assert_eq!(res.status(), 404);
    assert!(res.text().contains(Lang::Fr.texts().nf_title));
    assert_eq!(client.get("/de/").await.status(), 404);
}

#[tokio::test]
async fn the_app_is_installable() {
    let client = client().await;
    let manifest = client.get("/fr/manifest.webmanifest").await;
    assert_eq!(manifest.status(), 200);
    let json = manifest.text();
    assert!(json.contains("\"TURBIX\""));
    assert!(json.contains("/fr/"));
    for (icon, _) in PWA_ICONS {
        assert!(json.contains(icon), "{icon}");
        assert_eq!(client.get(icon).await.status(), 200, "{icon}");
    }
    assert_eq!(client.get("/sw.js").await.status(), 200);
    assert_eq!(
        client
            .get("/assets/icons/apple-touch-icon.png")
            .await
            .status(),
        200
    );
    assert_eq!(client.get("/assets/og-image.png").await.status(), 200);
    assert_eq!(client.get("/assets/logo.svg").await.status(), 200);
}

#[tokio::test]
async fn the_sitemap_lists_every_page() {
    let client = client().await;
    let xml = client.get("/sitemap.xml").await.text();
    for route in Route::all() {
        assert!(xml.contains(&format!("https://turbix.example{}", route.path())));
    }
    let robots = client.get("/robots.txt").await.text();
    assert!(robots.contains("Sitemap: https://turbix.example/sitemap.xml"));
}
