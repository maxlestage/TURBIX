//! Toutes les pages du site, écrites avec active (par le prélude de Paquets).

use paquets::prelude::*;

use super::Site;
use crate::data::{AUTHOR, CREW, GAMEPLAY_ICONS, ITEMS, REPOSITORY, SECTIONS, STATS, TRACKS};
use crate::i18n::{Card, Lang, Texts};
use crate::icons::{icon, kart, logo};
use crate::routes::{Page as PageKind, Route, base, link};

const FONTS: &str = "https://fonts.googleapis.com/css2?family=Bungee&family=Nunito:wght@400;600;700;800;900&display=swap";

/// Ce qu'une requête apporte pour rendre une page.
pub struct Ctx<'a> {
    pub site: &'a Site,
    pub route: Route,
    /// L'origine absolue du site (avec le chemin de base), pour les URL canoniques et
    /// Open Graph.
    pub origin: String,
    /// Jouer l'introduction (l'accueil, une fois par visite).
    pub intro: bool,
}

impl Ctx<'_> {
    fn t(&self) -> &'static Texts {
        self.route.lang.texts()
    }

    fn lang(&self) -> Lang {
        self.route.lang
    }

    /// Une section de l'accueil de la langue courante.
    fn home(&self, anchor: &str) -> String {
        let home = Route::new(self.lang(), PageKind::Home).href();
        if anchor.is_empty() {
            home
        } else {
            format!("{home}#{anchor}")
        }
    }

    fn page(&self, page: PageKind) -> String {
        Route::new(self.lang(), page).href()
    }
}

// ----- Petites pièces --------------------------------------------------------------------

/// Un bouton-lien.
fn btn(href: &str, class: &str) -> Element {
    a().class("btn")
        .class(class.to_owned())
        .href(href.to_owned())
}

/// Chaque lettre arrive à son tour (CSS).
fn split(text: &str, class: &str) -> Element {
    span()
        .class(class.to_owned())
        .attr("aria-label", text.to_owned())
        .attr("role", "text")
        .children(text.chars().enumerate().map(|(i, c)| {
            span()
                .class("ch")
                .attr("aria-hidden", "true")
                .style(format!("--i:{i}"))
                .text(c.to_string())
        }))
}

/// L'en-tête d'une section : numéro, étiquette, titre et chapeau.
fn head(num: usize, label: &str, title: &str, lead: Option<&str>) -> Element {
    let mut root = div()
        .class("head")
        .child(
            p().class("eyebrow")
                .attr("data-reveal", "")
                .child(span().class("eyebrow__num").text(format!("{num:02}")))
                .text(label.to_owned()),
        )
        .child(
            h2().class("head__title")
                .attr("data-reveal", "")
                .style("--d:80ms")
                .text(title.to_owned()),
        );
    if let Some(lead) = lead {
        root = root.child(
            p().class("head__lead")
                .attr("data-reveal", "")
                .style("--d:160ms")
                .text(lead.to_owned()),
        );
    }
    root
}

/// Une section de l'accueil.
fn section_el(id: &str, class: &str) -> Element {
    section()
        .id(id.to_owned())
        .class("section")
        .class(class.to_owned())
}

/// Le délai d'apparition du `i`-ème élément d'une grille.
fn delay(i: usize) -> String {
    format!("--d:{}ms;--i:{i}", (i % 4) * 90)
}

/// Le logo et le nom.
fn brand(ctx: &Ctx<'_>, id: &str) -> Element {
    a().class("brand")
        .href(ctx.home(""))
        .attr("aria-label", "TURBIX")
        .child(logo(id))
        .child(span().class("brand__name").text("TURBIX"))
}

/// Les badges des boutiques, « bientôt ».
fn stores(t: &Texts) -> Element {
    let badge = |name: &str, glyph: &str| {
        div().class("store").child(icon(glyph)).child(
            span()
                .class("store__text")
                .child(small().text(t.soon_on))
                .child(b().text(name.to_owned())),
        )
    };
    div()
        .class("stores")
        .child(badge("App Store", "apple"))
        .child(badge("Google Play", "play"))
}

/// Le sélecteur de langue : la même page dans chaque langue.
fn lang_switch(ctx: &Ctx<'_>, class: &str) -> Element {
    let index = Lang::ALL.iter().position(|&l| l == ctx.lang()).unwrap_or(0);
    div()
        .class("lang")
        .class(class.to_owned())
        .attr("role", "group")
        .attr("aria-label", ctx.t().lang_aria)
        .style(format!("--idx:{index}"))
        .child(span().class("lang__pill").attr("aria-hidden", "true"))
        .children(Lang::ALL.map(|l| {
            let route = if ctx.route.page == PageKind::NotFound {
                Route::new(l, PageKind::Home)
            } else {
                ctx.route.with_lang(l)
            };
            let link = a()
                .class("lang__btn")
                .href(route.href())
                .attr("hreflang", l.code())
                .attr("lang", l.code())
                .attr("title", l.name())
                .text(l.code().to_uppercase());
            if l == ctx.lang() {
                link.attr("aria-current", "true")
            } else {
                link
            }
        }))
}

// ----- Mise en page ---------------------------------------------------------------------------

/// La page autour de `content` : balises de tête, navigation, pied de page.
fn layout(ctx: &Ctx<'_>, title: &str, description: &str, content: Element) -> Page {
    let lang = ctx.lang();
    let route = ctx.route;
    let mut seo = Seo::new()
        .site_name("TURBIX")
        .base_url(ctx.origin.clone())
        .image("/assets/og-image.png")
        .meta_property("og:image:width", "1200")
        .meta_property("og:image:height", "630")
        .meta_property("og:image:alt", "TURBIX — Race. Drift. Dominate.")
        .og_type("website")
        .locale(lang.locale())
        .meta_name("author", AUTHOR);
    if route.page == PageKind::NotFound {
        seo = seo.noindex(true);
    } else {
        seo = seo.canonical(route.path());
        for l in Lang::ALL {
            seo = seo.alternate(l.code(), route.with_lang(l).path());
        }
        seo = seo.alternate("x-default", route.with_lang(Lang::Fr).path());
    }
    let icon_href = link("/assets/logo.svg");
    let touch = link("/assets/icons/apple-touch-icon.png");
    let head = format!(
        r##"<meta name="color-scheme" content="dark"/><meta name="apple-mobile-web-app-capable" content="yes"/><meta name="apple-mobile-web-app-title" content="TURBIX"/><meta name="apple-mobile-web-app-status-bar-style" content="black-translucent"/><link rel="icon" href="{icon_href}" type="image/svg+xml"/><link rel="apple-touch-icon" href="{touch}"/><link rel="preconnect" href="https://fonts.googleapis.com"/><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin=""/>"##
    );
    let mut root = div()
        .class("site")
        .attr("data-base", base())
        .child(a().class("skip").href("#main").text(ctx.t().skip))
        .child(div().class("progress").attr("aria-hidden", "true"));
    if ctx.intro {
        root = root.class("site--intro").child(loader(ctx));
    }
    root = root
        .child(navbar(ctx))
        .child(menu(ctx))
        .child(content.id("main"))
        .child(site_footer(ctx));
    Page::new(title)
        .lang(lang.code())
        .description(description)
        .seo(seo)
        .plain()
        .stylesheet(FONTS)
        .stylesheet(format!("{}?v={}", link("/site.css"), ctx.site.css_version))
        .head(head)
        .body(root)
}

/// L'introduction : les feux de départ, puis « GO! », puis le rideau se lève (CSS seule,
/// le paquet du navigateur la passe aux visites suivantes).
fn loader(ctx: &Ctx<'_>) -> Element {
    div()
        .class("loader")
        .attr("aria-hidden", "true")
        .child(div().class("loader__grid"))
        .child(
            div()
                .class("loader__inner")
                .child(
                    div()
                        .class("lights")
                        .children((0..3).map(|i| span().class("light").style(format!("--i:{i}")))),
                )
                .child(div().class("loader__go").text("GO!"))
                .child(split("TURBIX", "loader__word"))
                .child(div().class("loader__bar").child(span()))
                .child(p().class("loader__label").text(ctx.t().loader)),
        )
        .child(div().class("loader__curtain loader__curtain--a"))
        .child(div().class("loader__curtain loader__curtain--b"))
}

fn navbar(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    header().class("nav").id("nav").child(
        div()
            .class("nav__inner")
            .child(brand(ctx, "nav"))
            .child(
                nav()
                    .class("nav__links")
                    .attr("aria-label", "TURBIX")
                    .children(SECTIONS.iter().zip(t.nav).map(|(id, label)| {
                        a().class("nav__link")
                            .href(ctx.home(id))
                            .attr("data-spy", *id)
                            .text(label)
                    })),
            )
            .child(lang_switch(ctx, "nav__lang"))
            .child(
                button()
                    .class("burger")
                    .attr("type", "button")
                    .attr("popovertarget", "menu")
                    .attr("aria-label", t.menu)
                    .child(span())
                    .child(span())
                    .child(span()),
            ),
    )
}

/// Le menu des téléphones : un popover, qui s'ouvre et se ferme sans code.
fn menu(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    div()
        .class("menu")
        .id("menu")
        .attr("popover", "")
        .child(
            div().class("menu__top").child(brand(ctx, "menu")).child(
                button()
                    .class("menu__close")
                    .attr("type", "button")
                    .attr("popovertarget", "menu")
                    .attr("popovertargetaction", "hide")
                    .attr("aria-label", t.close)
                    .child(icon("close")),
            ),
        )
        .child(
            nav()
                .class("menu__links")
                .children(
                    SECTIONS
                        .iter()
                        .zip(t.nav)
                        .enumerate()
                        .map(|(i, (id, label))| {
                            a().class("menu__link")
                                .href(ctx.home(id))
                                .style(format!("--i:{i}"))
                                .child(span().class("menu__num").text(format!("{:02}", i + 1)))
                                .child(span().text(label))
                        }),
                ),
        )
        .child(lang_switch(ctx, "menu__lang"))
        .child(
            div()
                .class("menu__kart")
                .attr("aria-hidden", "true")
                .child(kart()),
        )
}

// ----- Pied de page ------------------------------------------------------------------------

fn footer_col(title: &str, links: Vec<Element>) -> Element {
    div()
        .class("footer__col")
        .child(h3().class("footer__title").text(title.to_owned()))
        .child(ul().children(links.into_iter().map(|l| li().child(l))))
}

fn site_footer(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let lang = ctx.lang();
    let jump = |anchor: &str, text: &str| {
        a().class("footer__link")
            .href(ctx.home(anchor))
            .text(text.to_owned())
    };
    let game = vec![
        jump("concept", t.concept_label),
        jump("access", t.access_label),
        jump("gameplay", t.gameplay_label),
        jump("items", t.items_label),
        jump("crew", t.crew_label),
        jump("garage", t.garage_label),
        jump("progress", t.prog_label),
        jump("ideas", t.ideas_label),
        jump("tech", t.tech_label),
        jump("faq", t.faq_label),
    ];
    let worlds = TRACKS
        .iter()
        .zip(t.tracks)
        .map(|((_, emoji), (name, _))| {
            a().class("footer__link")
                .href(ctx.home("tracks"))
                .child(
                    span()
                        .class("footer__emoji")
                        .attr("aria-hidden", "true")
                        .text(*emoji),
                )
                .text(name)
        })
        .collect();
    let modes = t
        .modes
        .iter()
        .map(|(name, _)| jump("modes", name))
        .collect();
    let community = vec![
        a().class("footer__link")
            .href(REPOSITORY)
            .attr("target", "_blank")
            .attr("rel", "noopener")
            .child(icon("code"))
            .text(t.footer_source),
        jump("race", t.race_label),
        jump("roadmap", t.road_label),
        jump("rules", t.rules_label),
        jump("vision", t.vision_label),
        jump("art", t.art_label),
    ];
    let info = vec![
        a().class("footer__link")
            .href(ctx.page(PageKind::Legal))
            .text(t.legal_title),
        a().class("footer__link")
            .href(ctx.page(PageKind::Privacy))
            .text(t.privacy_title),
        a().class("footer__link")
            .href(link("/sitemap.xml"))
            .text(t.footer_sitemap),
    ];
    footer()
        .class("footer")
        .child(div().class("footer__checker").attr("aria-hidden", "true"))
        .child(
            div()
                .class("footer__inner")
                .child(
                    div()
                        .class("footer__top")
                        .child(
                            div()
                                .class("footer__brand")
                                .child(brand(ctx, "footer"))
                                .child(p().class("footer__tagline").text(t.footer_tagline))
                                .child(p().class("footer__sig").text("Race. Drift. Dominate."))
                                .child(stores(t))
                                .child(
                                    p().class("footer__status")
                                        .child(span().class("dot").attr("aria-hidden", "true"))
                                        .text(t.footer_status)
                                        .child(b().text(t.footer_status_value)),
                                ),
                        )
                        .child(
                            div()
                                .class("footer__install")
                                .id("install")
                                .attr("data-install", "")
                                .child(div().class("footer__install-icon").child(icon("download")))
                                .child(h3().text(t.footer_install))
                                .child(p().text(t.footer_install_text))
                                .child(
                                    button()
                                        .class("btn btn--primary btn--sm install-btn")
                                        .attr("type", "button")
                                        .attr("hidden", "")
                                        .child(icon("download"))
                                        .child(span().text(t.footer_install)),
                                )
                                .child(
                                    p().class("footer__ios")
                                        .child(icon("apple"))
                                        .text(t.footer_install_ios),
                                )
                                .child(
                                    p().class("footer__offline")
                                        .child(icon("wifi"))
                                        .text(t.footer_offline),
                                ),
                        ),
                )
                .child(
                    div()
                        .class("footer__cols")
                        .child(footer_col(t.footer_cols[0], game))
                        .child(footer_col(t.footer_cols[1], worlds))
                        .child(footer_col(t.footer_cols[2], modes))
                        .child(footer_col(t.footer_cols[3], community))
                        .child(footer_col(t.footer_cols[4], info)),
                )
                .child(
                    div().class("footer__platforms").children(
                        [
                            ("hand", t.footer_access),
                            ("phone", "iPhone · iPad"),
                            ("play", "Android"),
                            ("users", "12"),
                            ("cube", "3D"),
                            ("heart", "Free-to-play"),
                            ("wifi", "PWA"),
                        ]
                        .map(|(i, label)| span().class("tag").child(icon(i)).text(label)),
                    ),
                )
                .child(
                    div()
                        .class("footer__lang")
                        .child(
                            span()
                                .class("footer__lang-label")
                                .child(icon("globe"))
                                .text(t.footer_lang),
                        )
                        .child(lang_switch(ctx, "footer__switch")),
                )
                .child(
                    div()
                        .class("footer__word")
                        .attr("aria-hidden", "true")
                        .text("TURBIX"),
                )
                .child(
                    div()
                        .class("footer__bottom")
                        .child(p().text(format!("© 2026 TURBIX · {AUTHOR}. {}", t.footer_rights)))
                        .child(
                            p().class("footer__made")
                                .child(icon("heart"))
                                .text(t.footer_made),
                        )
                        .child(
                            a().class("footer__top-link")
                                .href("#main")
                                .attr("data-top", "")
                                .child(span().text(t.footer_top))
                                .child(icon("up")),
                        ),
                ),
        )
        .attr("lang", lang.code())
}

// ----- Accueil -------------------------------------------------------------------------------

pub fn home(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main()
        .class("home")
        .child(hero(ctx))
        .child(marquee(t))
        .child(concept(t))
        .child(access(ctx))
        .child(gameplay(t))
        .child(race(t))
        .child(items(t))
        .child(tracks(t))
        .child(crew(t))
        .child(garage(ctx))
        .child(modes(t))
        .child(progress(t))
        .child(ideas(t))
        .child(art(t))
        .child(tech(t))
        .child(roadmap(t))
        .child(rules(t))
        .child(vision(t))
        .child(faq(t))
        .child(cta(ctx));
    layout(ctx, t.meta_title, t.meta_description, content)
}

fn hero(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("hero")
        .child(
            div()
                .class("hero__sky")
                .attr("aria-hidden", "true")
                .child(div().class("hero__sun").attr("data-speed", "0.25"))
                .children((0..14).map(|i| span().class("star").style(format!("--i:{i}"))))
                .children((0..3).map(|i| span().class("cloud").style(format!("--i:{i}"))))
                .child(div().class("hills hills--back").attr("data-speed", "0.12"))
                .child(div().class("hills hills--front").attr("data-speed", "0.06")),
        )
        .child(
            div()
                .class("hero__inner")
                .child(
                    p().class("pill hero__pill")
                        .child(span().class("dot").attr("aria-hidden", "true"))
                        .text(t.hero_eyebrow),
                )
                .child(
                    h1().class("hero__title")
                        .child(split("TURBIX", "hero__word")),
                )
                .child(
                    p().class("hero__tagline").children(
                        ["Race.", "Drift.", "Dominate."]
                            .iter()
                            .enumerate()
                            .map(|(i, w)| span().style(format!("--i:{i}")).text(*w)),
                    ),
                )
                .child(p().class("hero__lead").text(t.hero_lead))
                .child(
                    div()
                        .class("hero__actions")
                        .child(
                            btn(&ctx.home("access"), "btn--primary btn--lg")
                                .child(icon("hand"))
                                .child(span().text(t.hero_cta)),
                        )
                        .child(
                            btn(&ctx.home("tracks"), "btn--ghost btn--lg")
                                .child(icon("map"))
                                .child(span().text(t.hero_cta2)),
                        ),
                )
                .child(stores(t)),
        )
        .child(
            div()
                .class("road")
                .attr("aria-hidden", "true")
                .child(div().class("road__lines"))
                .children((0..6).map(|i| span().class("speedline").style(format!("--i:{i}"))))
                .child(
                    div()
                        .class("road__kart road__kart--rival")
                        .style("--paint:#2fb8ff")
                        .child(kart()),
                )
                .child(
                    div()
                        .class("road__kart road__kart--hero")
                        .style("--paint:#ff2e88")
                        .attr("data-fx", "0")
                        .attr("data-spoiler", "1")
                        .child(kart())
                        .children((0..4).map(|i| span().class("puff").style(format!("--i:{i}")))),
                ),
        )
        .child(
            a().class("hero__scroll")
                .href("#concept")
                .child(span().class("hero__mouse").attr("aria-hidden", "true"))
                .child(span().text(t.scroll)),
        )
}

fn marquee(t: &Texts) -> Element {
    let row = |reverse: bool| {
        let words = t.marquee.iter().chain(t.marquee.iter()).map(|w| {
            span().class("marquee__item").text(*w).child(
                span()
                    .class("marquee__star")
                    .attr("aria-hidden", "true")
                    .text("✦"),
            )
        });
        div()
            .class(if reverse {
                "marquee__row marquee__row--reverse"
            } else {
                "marquee__row"
            })
            .child(div().class("marquee__track").children(words))
    };
    div()
        .class("marquee")
        .attr("aria-hidden", "true")
        .child(row(false))
        .child(row(true))
}

fn concept(t: &Texts) -> Element {
    section_el("concept", "concept").child(
        div()
            .class("wrap")
            .child(
                div()
                    .class("concept__grid")
                    .child(
                        div()
                            .class("concept__text")
                            .child(head(
                                1,
                                t.concept_label,
                                t.concept_title,
                                Some(t.concept_lead),
                            ))
                            .children(t.concept_text.iter().enumerate().map(|(i, text)| {
                                p().class("concept__p")
                                    .attr("data-reveal", "")
                                    .style(format!("--d:{}ms", 200 + i * 80))
                                    .text(*text)
                            })),
                    )
                    .child(div().class("stats").children(
                        STATS.iter().zip(t.stats).enumerate().map(
                            |(i, ((value, prefix), label))| {
                                div()
                                    .class("stat-card")
                                    .attr("data-reveal", "")
                                    .style(delay(i))
                                    .child(
                                        b().class("stat-card__value")
                                            .attr("data-count", value.to_string())
                                            .text(format!("{prefix}{value}")),
                                    )
                                    .child(span().class("stat-card__label").text(label))
                            },
                        ),
                    )),
            )
            .child(
                div().class("pillars").children(
                    t.pillars
                        .iter()
                        .zip(["smile", "palette", "hand"])
                        .enumerate()
                        .map(|(i, ((title, text), ic))| {
                            article()
                                .class("pillar")
                                .attr("data-reveal", "")
                                .style(delay(i))
                                .child(span().class("pillar__num").text(format!("{}", i + 1)))
                                .child(div().class("pillar__icon").child(icon(ic)))
                                .child(h3().text(*title))
                                .child(p().text(*text))
                        }),
                ),
            ),
    )
}

/// Une liste cochée.
fn ticks(class: &str, items: &[&'static str]) -> Element {
    ul().class("ticks")
        .class(class.to_owned())
        .children(items.iter().enumerate().map(|(i, text)| {
            li().attr("data-reveal", "")
                .style(format!("--d:{}ms", (i % 6) * 50))
                .child(span().class("ticks__mark").child(icon("check")))
                .child(span().text(*text))
        }))
}

/// Un bloc de la section accessibilité.
fn panel(class: &str, ic: &str, title: &str, badge: Option<&str>, body: Vec<Node>) -> Element {
    let mut header = div()
        .class("panel__head")
        .child(div().class("panel__icon").child(icon(ic)))
        .child(h3().class("panel__title").text(title.to_owned()));
    if let Some(badge) = badge {
        header = header.child(span().class("badge").text(badge.to_owned()));
    }
    article()
        .class("panel")
        .class(class.to_owned())
        .attr("data-reveal", "")
        .child(header)
        .children(body)
}

fn access(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section_el("access", "access").child(
        div()
            .class("wrap")
            .child(head(2, t.access_label, t.access_title, Some(t.access_lead)))
            .child(
                div()
                    .class("access__grid")
                    .child(
                        article()
                            .class("profile")
                            .attr("data-reveal", "")
                            .child(
                                div()
                                    .class("profile__head")
                                    .child(
                                        div()
                                            .class("profile__thumb")
                                            .attr("aria-hidden", "true")
                                            .child(icon("hand")),
                                    )
                                    .child(
                                        div()
                                            .child(
                                                span()
                                                    .class("badge badge--ok")
                                                    .child(icon("check"))
                                                    .text(t.profile_badge),
                                            )
                                            .child(
                                                h3().class("profile__title").text(t.profile_title),
                                            )
                                            .child(p().class("profile__sub").text(t.profile_sub)),
                                    ),
                            )
                            .child(dl().class("profile__table").children(
                                t.profile.iter().enumerate().map(|(i, (key, value))| {
                                    div()
                                        .class("profile__row")
                                        .style(format!("--i:{i}"))
                                        .child(dt().text(*key))
                                        .child(dd().text(*value))
                                }),
                            )),
                    )
                    .child(panel(
                        "panel--hand",
                        "hand",
                        t.onehand_title,
                        None,
                        vec![
                            ticks("", &t.onehand).into(),
                            p().class("panel__note").text(t.onehand_note).into(),
                        ],
                    )),
            )
            .child(
                div()
                    .class("ctl")
                    .attr("data-reveal", "")
                    .child(
                        div()
                            .class("ctl__head")
                            .child(h3().class("ctl__title").text(t.ctl_title))
                            .child(p().class("ctl__lead").text(t.ctl_lead)),
                    )
                    .child(island(
                        "controls",
                        ctx.lang().code(),
                        crate::islands::controls,
                    )),
            )
            .child(
                div()
                    .class("access__cols")
                    .child(panel(
                        "panel--invert",
                        "swap",
                        t.invert_title,
                        Some(t.invert_badge),
                        vec![ticks("", &t.invert).into()],
                    ))
                    .child(panel(
                        "panel--assist",
                        "steer",
                        t.assist_title,
                        None,
                        vec![
                            ticks("", &t.assist).into(),
                            p().class("panel__note").text(t.assist_goal).into(),
                        ],
                    ))
                    .child(panel(
                        "panel--senses",
                        "eye",
                        t.senses_title,
                        None,
                        vec![ticks("", &t.senses).into()],
                    )),
            )
            .child(
                p().class("access__tested")
                    .attr("data-reveal", "")
                    .child(icon("users"))
                    .text(t.tested),
            ),
    )
}

/// Une grille de cartes avec icône.
fn cards(class: &str, icons: &[&str], items: &[Card]) -> Element {
    div()
        .class("cards")
        .class(class.to_owned())
        .children(
            items
                .iter()
                .zip(icons)
                .enumerate()
                .map(|(i, ((title, text), ic))| {
                    article()
                        .class("card")
                        .attr("data-reveal", "")
                        .attr("data-tilt", "")
                        .style(delay(i))
                        .child(div().class("card__icon").child(icon(ic)))
                        .child(h3().class("card__title").text(*title))
                        .child(p().class("card__text").text(*text))
                }),
        )
}

/// Une rangée d'étiquettes.
fn tag_row(items: &[&'static str], ic: &str) -> Element {
    div()
        .class("tags")
        .attr("data-reveal", "")
        .children(items.iter().enumerate().map(|(i, tag)| {
            span()
                .class("tag tag--big")
                .style(format!("--i:{i}"))
                .child(icon(ic))
                .text(*tag)
        }))
}

fn gameplay(t: &Texts) -> Element {
    section_el("gameplay", "gameplay").child(
        div()
            .class("wrap")
            .child(head(
                3,
                t.gameplay_label,
                t.gameplay_title,
                Some(t.gameplay_lead),
            ))
            .child(cards("cards--gameplay", &GAMEPLAY_ICONS, &t.gameplay)),
    )
}

fn race(t: &Texts) -> Element {
    section_el("race", "race").child(
        div()
            .class("wrap")
            .child(head(4, t.race_label, t.race_title, Some(t.race_lead)))
            .child(
                div()
                    .class("race__frame")
                    .attr("data-reveal", "")
                    .attr("data-lap", t.race_lap)
                    .attr("data-boost", t.race_boost)
                    .child(
                        canvas()
                            .id("race-canvas")
                            .class("race__canvas")
                            .attr("width", "960")
                            .attr("height", "600")
                            .attr("role", "img")
                            .attr("aria-label", t.race_title),
                    )
                    .child(
                        div()
                            .class("race__hud")
                            .attr("aria-hidden", "true")
                            .child(
                                span()
                                    .class("race__lap")
                                    .text(format!("{} 1/3", t.race_lap)),
                            )
                            .child(span().class("race__pos").text("P1")),
                    )
                    .child(
                        div()
                            .class("race__boost")
                            .attr("aria-hidden", "true")
                            .text(t.race_boost),
                    )
                    .child(
                        p().class("race__hint")
                            .child(icon("bolt"))
                            .text(t.race_hint),
                    ),
            ),
    )
}

/// Le dessin animé d'un objet.
fn item_art(id: &str) -> Element {
    let art = div().class("item__art").class(format!("item__art--{id}"));
    match id {
        "missile" => art
            .child(span().class("missile__trail"))
            .child(span().class("missile__body").text("🚀"))
            .child(span().class("missile__target").child(icon("target"))),
        "lightning" => art
            .child(span().class("bolt__flash"))
            .child(span().class("bolt__icon").child(icon("bolt")))
            .children((0..3).map(|i| span().class("bolt__ring").style(format!("--i:{i}")))),
        "shield" => art
            .children((0..3).map(|i| span().class("shield__wave").style(format!("--i:{i}"))))
            .child(span().class("shield__icon").child(icon("shield"))),
        _ => art
            .child(span().class("turbo__flame"))
            .child(span().class("turbo__flame turbo__flame--2"))
            .child(span().class("turbo__icon").text("💨"))
            .children((0..4).map(|i| span().class("turbo__line").style(format!("--i:{i}")))),
    }
}

fn items(t: &Texts) -> Element {
    section_el("items", "items").child(
        div()
            .class("wrap")
            .child(head(5, t.items_label, t.items_title, Some(t.items_lead)))
            .child(
                div()
                    .class("items__grid")
                    .children(ITEMS.iter().zip(t.items).enumerate().map(
                        |(i, (id, (name, kind, text)))| {
                            article()
                                .class("item")
                                .class(format!("item--{id}"))
                                .attr("data-reveal", "")
                                .attr("data-tilt", "")
                                .style(delay(i))
                                .child(item_art(id))
                                .child(span().class("item__kind").text(kind))
                                .child(h3().class("item__name").text(name))
                                .child(p().class("item__text").text(text))
                        },
                    )),
            )
            .child(
                h3().class("sub")
                    .attr("data-reveal", "")
                    .text(t.families_title),
            )
            .child(
                div()
                    .class("families")
                    .children(t.families.iter().enumerate().map(|(i, f)| {
                        div()
                            .class("family")
                            .attr("data-reveal", "")
                            .style(delay(i))
                            .child(
                                span()
                                    .class("mystery__box family__box")
                                    .style(format!("--i:{i}"))
                                    .text("?"),
                            )
                            .child(span().text(*f))
                    })),
            )
            .child(
                p().class("note")
                    .attr("data-reveal", "")
                    .child(icon("eye"))
                    .text(t.items_note),
            ),
    )
}

fn tracks(t: &Texts) -> Element {
    section_el("tracks", "tracks").child(
        div()
            .class("wrap")
            .child(head(6, t.tracks_label, t.tracks_title, Some(t.tracks_lead)))
            .child(
                div()
                    .class("worlds")
                    .children(TRACKS.iter().zip(t.tracks).enumerate().map(
                        |(i, ((id, emoji), (name, text)))| {
                            article()
                                .class("world")
                                .class(format!("world--{id}"))
                                .attr("data-reveal", "")
                                .attr("data-tilt", "")
                                .style(delay(i))
                                .child(
                                    div()
                                        .class("world__scene")
                                        .attr("aria-hidden", "true")
                                        .child(span().class("world__orb"))
                                        .children((0..8).map(|p| {
                                            span().class("world__p").style(format!("--p:{p}"))
                                        }))
                                        .child(span().class("world__ground"))
                                        .child(span().class("world__emoji").text(*emoji))
                                        .child(
                                            span()
                                                .class("world__road")
                                                .child(span().class("world__car")),
                                        ),
                                )
                                .child(
                                    div()
                                        .class("world__body")
                                        .child(
                                            span()
                                                .class("world__num")
                                                .text(format!("{:02}", i + 1)),
                                        )
                                        .child(h3().class("world__name").text(name))
                                        .child(p().class("world__text").text(text)),
                                )
                        },
                    )),
            )
            .child(tag_row(&t.tracks_features, "spark")),
    )
}

fn crew(t: &Texts) -> Element {
    section_el("crew", "crew").child(
        div()
            .class("wrap")
            .child(head(7, t.crew_label, t.crew_title, Some(t.crew_lead)))
            .child(
                div()
                    .class("crew__grid")
                    .children(CREW.iter().zip(t.crew).enumerate().map(
                        |(i, ((name, helmet, visor, emblem), (role, text)))| {
                            article()
                                .class("racer")
                                .attr("data-reveal", "")
                                .attr("data-tilt", "")
                                .style(format!("{};--helmet:{helmet};--visor:{visor}", delay(i)))
                                .child(
                                    div()
                                        .class("racer__avatar")
                                        .attr("aria-hidden", "true")
                                        .child(span().class("racer__halo"))
                                        .child(
                                            span()
                                                .class("racer__helmet")
                                                .child(span().class("racer__visor"))
                                                .child(span().class("racer__eyes")),
                                        )
                                        .child(span().class("racer__emblem").text(*emblem)),
                                )
                                .child(h3().class("racer__name").text(*name))
                                .child(span().class("racer__role").text(role))
                                .child(p().class("racer__text").text(text))
                        },
                    )),
            )
            .child(tag_row(&t.crew_features, "star")),
    )
}

fn garage(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section_el("garage", "garage").child(
        div()
            .class("wrap")
            .child(head(8, t.garage_label, t.garage_title, Some(t.garage_lead)))
            .child(div().class("garage").attr("data-reveal", "").child(island(
                "garage",
                ctx.lang().code(),
                crate::islands::garage,
            )))
            .child(ticks("checklist", &t.garage_list))
            .child(
                p().class("note note--fair")
                    .attr("data-reveal", "")
                    .child(icon("shield"))
                    .text(t.garage_fair),
            ),
    )
}

fn modes(t: &Texts) -> Element {
    let icons = ["trophy", "users", "timer", "target", "flag", "lock"];
    section_el("modes", "modes").child(
        div()
            .class("wrap")
            .child(head(9, t.modes_label, t.modes_title, Some(t.modes_lead)))
            .child(
                div()
                    .class("modes__grid")
                    .children(t.modes.iter().zip(icons).enumerate().map(
                        |(i, ((name, text), ic))| {
                            article()
                                .class("mode")
                                .attr("data-reveal", "")
                                .attr("data-tilt", "")
                                .style(delay(i))
                                .child(span().class("mode__num").text(format!("{:02}", i + 1)))
                                .child(div().class("mode__icon").child(icon(ic)))
                                .child(h3().class("mode__name").text(*name))
                                .child(p().class("mode__text").text(*text))
                                .child(span().class("mode__shine").attr("aria-hidden", "true"))
                        },
                    )),
            )
            .child(
                p().class("note")
                    .attr("data-reveal", "")
                    .child(icon("hand"))
                    .text(t.modes_note),
            ),
    )
}

fn progress(t: &Texts) -> Element {
    let icons = [
        "smile", "flag", "map", "gift", "star", "sun", "chart", "palette",
    ];
    section_el("progress", "progress").child(
        div()
            .class("wrap progress__grid")
            .child(
                div()
                    .class("progress__intro")
                    .child(head(10, t.prog_label, t.prog_title, Some(t.prog_lead)))
                    .child(
                        div()
                            .class("level")
                            .attr("data-reveal", "")
                            .child(
                                div()
                                    .class("level__badge")
                                    .child(small().text(t.prog_level))
                                    .child(b().attr("data-count", "42").text("42")),
                            )
                            .child(
                                div()
                                    .class("level__bar")
                                    .child(span().class("level__fill"))
                                    .child(span().class("level__xp").text("8 450 / 10 000 XP")),
                            )
                            .child(
                                div().class("level__rewards").children(
                                    ["🏆", "🎁", "⭐", "🎨", "🔥"]
                                        .iter()
                                        .enumerate()
                                        .map(|(i, r)| span().style(format!("--i:{i}")).text(*r)),
                                ),
                            ),
                    )
                    .child(
                        p().class("note note--fair")
                            .attr("data-reveal", "")
                            .child(icon("heart"))
                            .text(t.prog_shop),
                    ),
            )
            .child(
                ol().class("timeline").id("timeline").children(
                    t.prog
                        .iter()
                        .zip(icons)
                        .enumerate()
                        .map(|(i, ((title, text), ic))| {
                            li().class("timeline__step")
                                .attr("data-reveal", "")
                                .style(format!("--d:{}ms", i * 60))
                                .child(span().class("timeline__dot").child(icon(ic)))
                                .child(
                                    div()
                                        .class("timeline__body")
                                        .child(h3().text(*title))
                                        .child(p().text(*text)),
                                )
                        }),
                ),
            ),
    )
}

fn ideas(t: &Texts) -> Element {
    let icons = [
        "refresh", "rain", "cube", "spark", "phone", "film", "users", "pencil", "bolt", "save",
    ];
    section_el("ideas", "ideas").child(
        div()
            .class("wrap")
            .child(head(11, t.ideas_label, t.ideas_title, Some(t.ideas_lead)))
            .child(cards("cards--ideas", &icons, &t.ideas)),
    )
}

fn art(t: &Texts) -> Element {
    let icons = [
        "cube", "sun", "spark", "smile", "palette", "bolt", "eye", "phone", "ear",
    ];
    section_el("art", "art").child(
        div()
            .class("wrap")
            .child(head(12, t.art_label, t.art_title, Some(t.art_lead)))
            .child(
                div().class("palette").attr("aria-hidden", "true").children(
                    [
                        "#ff2e88", "#ff8a1f", "#ffd23f", "#c6ff3d", "#2fe6ff", "#7b5cff",
                    ]
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        span()
                            .class("palette__blob")
                            .style(format!("--c:{c};--i:{i}"))
                    }),
                ),
            )
            .child(cards("cards--art", &icons, &t.art)),
    )
}

fn tech(t: &Texts) -> Element {
    section_el("tech", "tech").child(
        div()
            .class("wrap")
            .child(head(13, t.tech_label, t.tech_title, Some(t.tech_lead)))
            .child(dl().class("specs").children(t.tech.iter().enumerate().map(
                |(i, (key, value))| {
                    div()
                        .class("spec")
                        .class(if i == 5 { "spec--hot" } else { "" })
                        .attr("data-reveal", "")
                        .style(format!("--d:{}ms", (i % 3) * 70))
                        .child(dt().text(*key))
                        .child(dd().text(*value))
                },
            )))
            .child(
                div()
                    .class("v1")
                    .attr("data-reveal", "")
                    .child(
                        h3().class("v1__title")
                            .child(icon("rocket"))
                            .text(t.v1_title),
                    )
                    .child(
                        div()
                            .class("v1__grid")
                            .children(t.v1.iter().enumerate().map(|(i, (key, value))| {
                                div()
                                    .class("v1__cell")
                                    .style(format!("--i:{i}"))
                                    .child(b().text(*value))
                                    .child(span().text(*key))
                            })),
                    )
                    .child(p().class("v1__note").text(t.v1_note)),
            ),
    )
}

fn roadmap(t: &Texts) -> Element {
    let icons = ["steer", "hand", "drift", "palette", "users", "rocket"];
    section_el("roadmap", "roadmap").child(
        div()
            .class("wrap")
            .child(head(14, t.road_label, t.road_title, Some(t.road_lead)))
            .child(
                ol().class("road-map")
                    .children(t.road.iter().zip(icons).enumerate().map(
                        |(i, ((title, text), ic))| {
                            li().class("phase")
                                .class(if i == 1 { "phase--hot" } else { "" })
                                .attr("data-reveal", "")
                                .style(delay(i))
                                .child(
                                    div()
                                        .class("phase__flag")
                                        .child(icon(ic))
                                        .child(span().text(format!("{} {}", t.road_phase, i + 1))),
                                )
                                .child(h3().class("phase__title").text(*title))
                                .child(p().class("phase__text").text(*text))
                        },
                    )),
            ),
    )
}

fn rules(t: &Texts) -> Element {
    section_el("rules", "rules").child(
        div()
            .class("wrap")
            .child(head(15, t.rules_label, t.rules_title, None))
            .child(
                ol().class("rules__list")
                    .children(t.rules.iter().enumerate().map(|(i, rule)| {
                        li().class("rule")
                            .attr("data-reveal", "")
                            .style(format!("--d:{}ms;--i:{i}", (i % 2) * 80))
                            .child(span().class("rule__num").text(format!("{:02}", i + 1)))
                            .child(span().class("rule__text").text(*rule))
                            .child(span().class("rule__check").child(icon("check")))
                    })),
            ),
    )
}

fn vision(t: &Texts) -> Element {
    section_el("vision", "vision").child(
        div()
            .class("wrap vision__inner")
            .child(
                p().class("eyebrow")
                    .attr("data-reveal", "")
                    .child(span().class("eyebrow__num").text("16"))
                    .text(t.vision_label),
            )
            .child(
                h2().class("vision__title")
                    .attr("data-reveal", "")
                    .text(t.vision_title),
            )
            .child(
                p().class("vision__text")
                    .attr("data-reveal", "")
                    .style("--d:120ms")
                    .text(t.vision_text),
            )
            .child(
                p().class("vision__sig")
                    .attr("data-reveal", "")
                    .style("--d:240ms")
                    .text("« TURBIX — Race. Drift. Dominate. » 🏁"),
            ),
    )
}

fn faq(t: &Texts) -> Element {
    section_el("faq", "faq").child(
        div()
            .class("wrap faq__inner")
            .child(head(17, t.faq_label, t.faq_title, None))
            .child(
                div()
                    .class("faq__list")
                    .children(t.faq.iter().enumerate().map(|(i, (q, a))| {
                        details()
                            .class("qa")
                            .attr("data-reveal", "")
                            .style(format!("--d:{}ms", i * 50))
                            .child(
                                summary()
                                    .child(span().text(*q))
                                    .child(span().class("qa__plus").attr("aria-hidden", "true")),
                            )
                            .child(p().class("qa__answer").text(*a))
                    })),
            ),
    )
}

fn cta(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("cta")
        .child(div().class("cta__flag").attr("aria-hidden", "true"))
        .child(
            div()
                .class("cta__confetti")
                .attr("aria-hidden", "true")
                .children((0..16).map(|i| span().style(format!("--i:{i}")))),
        )
        .child(
            div()
                .class("wrap cta__inner")
                .child(
                    div()
                        .class("lights lights--cta")
                        .attr("aria-hidden", "true")
                        .children((0..3).map(|i| span().class("light").style(format!("--i:{i}")))),
                )
                .child(
                    h2().class("cta__title")
                        .attr("data-reveal", "")
                        .text(t.cta_title),
                )
                .child(
                    p().class("cta__text")
                        .attr("data-reveal", "")
                        .text(t.cta_text),
                )
                .child(
                    div()
                        .class("cta__actions")
                        .attr("data-reveal", "")
                        .child(
                            btn(&ctx.home("access"), "btn--primary btn--lg")
                                .child(icon("hand"))
                                .child(span().text(t.ctl_title)),
                        )
                        .child(
                            btn("#install", "btn--ghost btn--lg")
                                .attr("data-install-link", "")
                                .child(icon("download"))
                                .child(span().text(t.footer_install)),
                        ),
                ),
        )
}

// ----- Pages légales ----------------------------------------------------------------------

fn text_page(ctx: &Ctx<'_>, icon_name: &str, title: &str, lead: &str, blocks: &[Card]) -> Page {
    let t = ctx.t();
    let content = main().class("doc").child(
        div()
            .class("wrap doc__inner")
            .child(
                a().class("doc__back")
                    .href(ctx.home(""))
                    .child(icon("arrow"))
                    .text("TURBIX"),
            )
            .child(div().class("doc__icon").child(icon(icon_name)))
            .child(h1().class("doc__title").text(title.to_owned()))
            .child(p().class("doc__lead").text(lead.to_owned()))
            .children(blocks.iter().enumerate().map(|(i, (h, text))| {
                section()
                    .class("doc__block")
                    .attr("data-reveal", "")
                    .style(format!("--d:{}ms", i * 60))
                    .child(h2().text(*h))
                    .child(p().text(*text))
            }))
            .child(p().class("doc__updated").text(t.updated)),
    );
    layout(ctx, &format!("{title} — TURBIX"), lead, content)
}

pub fn legal(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    text_page(ctx, "page", t.legal_title, t.legal_lead, &t.legal)
}

pub fn privacy(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    text_page(ctx, "lock", t.privacy_title, t.privacy_lead, &t.privacy)
}

// ----- Introuvable ---------------------------------------------------------------------------

pub fn not_found(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main()
        .class("nf")
        .child(
            div()
                .class("nf__stage")
                .attr("aria-hidden", "true")
                .child(div().class("nf__cone").text("🚧"))
                .child(
                    div()
                        .class("nf__kart")
                        .style("--paint:#ffd23f")
                        .child(kart()),
                ),
        )
        .child(p().class("nf__code").text("404"))
        .child(h1().class("nf__title").text(t.nf_title))
        .child(p().class("nf__text").text(t.nf_text))
        .child(
            btn(&ctx.home(""), "btn--primary btn--lg")
                .child(span().text(t.nf_home))
                .child(icon("arrow")),
        );
    layout(ctx, &format!("404 — {}", t.nf_title), t.nf_text, content).status(404)
}

/// Une chaîne JavaScript qui ne peut pas fermer l'élément `<script>`.
fn js_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Le script des pages qu'un hébergeur statique sert sans connaître la langue du
/// visiteur : va vers `/{lang}/{target}` pour la langue de l'adresse, sinon celle du
/// navigateur, sinon le français. Sans JavaScript, un `<meta>` mène au français.
fn language_redirect(target: &str) -> String {
    let codes: Vec<String> = Lang::ALL.iter().map(|l| js_string(l.code())).collect();
    format!(
        concat!(
            "<script>(function(){{var b={base},L=[{codes}],c=null;",
            "var s=location.pathname.slice(b.length).split('/').filter(Boolean)[0];",
            "if(L.indexOf(s)>=0)c=s;",
            "var l=navigator.languages||[navigator.language||''];",
            "for(var i=0;i<l.length&&!c;i++){{var x=String(l[i]).slice(0,2).toLowerCase();",
            "if(L.indexOf(x)>=0)c=x}}",
            "location.replace(b+'/'+(c||'fr')+'/'+{target}+location.search+location.hash)}})()</script>",
            r#"<noscript><meta http-equiv="refresh" content="0; url={fallback}"/></noscript>"#,
        ),
        base = js_string(base()),
        codes = codes.join(","),
        target = js_string(target),
        fallback = link(&format!("/fr/{target}")),
    )
}

/// La page qu'un hébergeur statique sert à la racine (`target` vide) et pour une adresse
/// inconnue (`target` = `404/`) : elle va d'elle-même vers la langue du visiteur et
/// propose chaque langue aux autres.
pub fn language_picker(site: &Site, origin: &str, target: &str) -> Page {
    let ctx = Ctx {
        site,
        route: Route::new(Lang::Fr, PageKind::NotFound),
        origin: origin.to_owned(),
        intro: false,
    };
    let content = main()
        .class("nf")
        .child(
            div().class("nf__stage").attr("aria-hidden", "true").child(
                div()
                    .class("nf__kart")
                    .style("--paint:#ff2e88")
                    .child(kart()),
            ),
        )
        .child(h1().class("nf__title").text("TURBIX"))
        .child(p().class("nf__text").text("Race. Drift. Dominate."))
        .child(div().class("nf__langs").children(Lang::ALL.map(|l| {
            btn(
                &link(&format!("/{}/{target}", l.code())),
                "btn--ghost btn--lg",
            )
            .attr("hreflang", l.code())
            .attr("lang", l.code())
            .child(span().text(l.name()))
            .child(icon("arrow"))
        })));
    layout(&ctx, "TURBIX", ctx.t().meta_description, content).head(language_redirect(target))
}

/// La page d'une route.
pub fn render(ctx: &Ctx<'_>) -> Page {
    match ctx.route.page {
        PageKind::Home => home(ctx),
        PageKind::Legal => legal(ctx),
        PageKind::Privacy => privacy(ctx),
        PageKind::NotFound => not_found(ctx),
    }
}
