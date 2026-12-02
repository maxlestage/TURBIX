//! Les adresses du site : `/{lang}/`, `/{lang}/legal/`, `/{lang}/privacy/`, derrière un
//! chemin de base facultatif (`/TURBIX` quand le site est publié sur GitHub Pages).

use std::sync::OnceLock;

pub use crate::i18n::Lang;

static BASE: OnceLock<String> = OnceLock::new();

/// Fixe le chemin de base une fois, avant tout rendu : `""` (par défaut) ou `/TURBIX`.
/// Le serveur le lit dans `BASE_PATH`, le navigateur dans `data-base`.
pub fn set_base(base: &str) {
    let _ = BASE.set(normalize_base(base));
}

/// `""`, ou `/quelque-chose` sans barre finale.
pub fn normalize_base(base: &str) -> String {
    let base = base.trim().trim_end_matches('/');
    match base {
        "" => String::new(),
        b if b.starts_with('/') => b.to_owned(),
        b => format!("/{b}"),
    }
}

/// Le chemin de base, sans barre finale (vide par défaut).
pub fn base() -> &'static str {
    BASE.get().map_or("", String::as_str)
}

/// Un lien vers `path` (qui commence par `/`), derrière le chemin de base.
pub fn link(path: &str) -> String {
    format!("{}{path}", base())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Legal,
    Privacy,
    NotFound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub lang: Lang,
    pub page: Page,
}

impl Route {
    pub fn new(lang: Lang, page: Page) -> Route {
        Route { lang, page }
    }

    /// La route d'un chemin (sans le chemin de base) ; `None` s'il ne commence pas par
    /// une langue.
    pub fn parse(path: &str) -> Option<Route> {
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let lang = Lang::parse(parts.first()?)?;
        let page = match parts[1..] {
            [] => Page::Home,
            ["legal"] => Page::Legal,
            ["privacy"] => Page::Privacy,
            _ => Page::NotFound,
        };
        Some(Route { lang, page })
    }

    /// Le chemin de la page, sans le chemin de base.
    pub fn path(&self) -> String {
        let l = self.lang.code();
        match self.page {
            Page::Home => format!("/{l}/"),
            Page::Legal => format!("/{l}/legal/"),
            Page::Privacy => format!("/{l}/privacy/"),
            Page::NotFound => format!("/{l}/404/"),
        }
    }

    /// Un lien vers la page, derrière le chemin de base.
    pub fn href(&self) -> String {
        link(&self.path())
    }

    /// La même page dans une autre langue.
    pub fn with_lang(&self, lang: Lang) -> Route {
        Route { lang, ..*self }
    }

    /// Toutes les pages du site, dans toutes les langues (ce qu'écrit l'export statique).
    pub fn all() -> Vec<Route> {
        Lang::ALL
            .into_iter()
            .flat_map(|lang| {
                [Page::Home, Page::Legal, Page::Privacy].map(|page| Route::new(lang, page))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_builds_urls() {
        let legal = Route::parse("/fr/legal/").unwrap();
        assert_eq!(legal, Route::new(Lang::Fr, Page::Legal));
        assert_eq!(legal.with_lang(Lang::Es).path(), "/es/legal/");
        assert_eq!(Route::parse("/en").unwrap().page, Page::Home);
        assert_eq!(Route::parse("/es/privacy").unwrap().page, Page::Privacy);
        assert_eq!(Route::parse("/en/a/b").unwrap().page, Page::NotFound);
        assert_eq!(Route::parse("/de/"), None);
        assert_eq!(Route::parse("/"), None);
    }

    #[test]
    fn lists_every_page_once() {
        let mut paths: Vec<String> = Route::all().iter().map(Route::path).collect();
        assert_eq!(paths.len(), 9);
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), 9);
    }

    #[test]
    fn normalizes_the_base_path() {
        assert_eq!(normalize_base(""), "");
        assert_eq!(normalize_base("/"), "");
        assert_eq!(normalize_base("TURBIX/"), "/TURBIX");
        assert_eq!(link("/fr/"), "/fr/");
    }
}
