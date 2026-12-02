//! Les animations que la CSS ne fait pas seule : apparitions au défilement, barre de
//! progression, navigation qui se cache, parallaxe, compteurs, inclinaison 3D des cartes,
//! section active du menu, frise de progression, gerbes de particules et installation
//! de l'application. Sans WebAssembly, la page reste complète et lisible.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};

use super::{
    all, call, document, later, matches, on, on_passive, reduced_motion, request_frame, window,
};

pub fn init() {
    let root: HtmlElement = document().document_element().unwrap().unchecked_into();
    intro(&root);
    reveals();
    // Seulement maintenant la CSS peut cacher ce qui n'est pas encore apparu : ce qui est
    // déjà à l'écran vient d'être marqué, rien ne clignote.
    let _ = root.class_list().add_1("hydrated");
    scroll_state();
    counters();
    menu_links();
    spy();
    install();
    bursts();
    if matches("(hover: hover) and (pointer: fine)") && !reduced_motion() {
        tilt();
    }
}

fn observe(
    selector: &str,
    options: &IntersectionObserverInit,
    f: impl Fn(&IntersectionObserverEntry, &IntersectionObserver) + 'static,
) {
    let callback = Closure::<dyn Fn(js_sys::Array, IntersectionObserver)>::new(
        move |entries: js_sys::Array, io: IntersectionObserver| {
            for entry in entries.iter() {
                if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                    f(&entry, &io);
                }
            }
        },
    );
    if let Ok(io) =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), options)
    {
        for el in all(selector) {
            io.observe(&el);
        }
    }
    callback.forget();
}

pub fn viewport_height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(800.0)
}

pub fn viewport_width() -> f64 {
    window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .unwrap_or(400.0)
}

fn set(el: &HtmlElement, name: &str, value: &str) {
    let _ = el.style().set_property(name, value);
}

/// L'introduction joue une fois par session ; un appui la passe.
fn intro(root: &HtmlElement) {
    if all(".loader").is_empty() {
        return;
    }
    let storage = window().session_storage().ok().flatten();
    let seen = storage
        .as_ref()
        .and_then(|s| s.get_item("turbix-intro").ok().flatten())
        .is_some();
    if seen || reduced_motion() {
        let _ = root.class_list().add_1("intro-seen");
    } else if let Some(storage) = storage {
        let _ = storage.set_item("turbix-intro", "1");
    }
    for loader in all(".loader") {
        let root = root.clone();
        on(&loader, "click", move |_: web_sys::Event| {
            let _ = root.class_list().add_1("intro-seen");
        });
    }
}

/// Les éléments `[data-reveal]` apparaissent quand ils entrent à l'écran.
fn reveals() {
    let height = viewport_height();
    for el in all("[data-reveal]") {
        let rect = el.get_bounding_client_rect();
        if rect.top() < height * 0.95 && rect.bottom() > 0.0 {
            let _ = el.class_list().add_1("in");
        }
    }
    let options = IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(0.0));
    options.set_root_margin("0px 0px -6% 0px");
    observe("[data-reveal]:not(.in)", &options, |entry, io| {
        if entry.is_intersecting() {
            let target = entry.target();
            let _ = target.class_list().add_1("in");
            io.unobserve(&target);
        }
    });
    // Filet de sécurité pour Safari sur iOS, qui manque parfois une intersection pendant
    // un défilement avec inertie.
    let ticking = Rc::new(Cell::new(false));
    on_passive(&window(), "scroll", move |_: web_sys::Event| {
        if ticking.replace(true) {
            return;
        }
        let ticking = ticking.clone();
        request_frame(move |_| {
            ticking.set(false);
            let height = viewport_height();
            for el in all("[data-reveal]:not(.in)") {
                let rect = el.get_bounding_client_rect();
                if rect.top() < height && rect.bottom() > 0.0 {
                    let _ = el.class_list().add_1("in");
                }
            }
            false
        });
    });
}

/// Barre de progression, style et visibilité de la navigation, parallaxe, frise.
fn scroll_state() {
    let progress = all(".progress");
    let nav = all("#nav");
    let timeline = all("#timeline");
    let hero = all(".hero");
    let still = reduced_motion();
    let parallax: Vec<(HtmlElement, f64)> = if still {
        Vec::new()
    } else {
        all("[data-speed]")
            .into_iter()
            .map(|el| {
                let speed = el
                    .get_attribute("data-speed")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
                (el, speed)
            })
            .collect()
    };
    let last = Rc::new(Cell::new(0.0f64));
    let update = move || {
        let y = window().scroll_y().unwrap_or(0.0);
        let height = viewport_height();
        let root = document().document_element().unwrap();
        let max = (f64::from(root.scroll_height()) - height).max(1.0);
        for bar in &progress {
            set(
                bar,
                "transform",
                &format!("scaleX({:.4})", (y / max).clamp(0.0, 1.0)),
            );
        }
        for nav in &nav {
            let list = nav.class_list();
            let _ = list.toggle_with_force("nav--scrolled", y > 24.0);
            if y > last.get() + 4.0 && y > 400.0 {
                let _ = list.add_1("nav--hidden");
            } else if y < last.get() - 4.0 {
                let _ = list.remove_1("nav--hidden");
            }
        }
        last.set(y);
        for (el, speed) in &parallax {
            set(
                el,
                "transform",
                &format!("translate3d(0,{:.1}px,0)", y * speed),
            );
        }
        for el in &timeline {
            let rect = el.get_bounding_client_rect();
            let p = ((height * 0.7 - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
            set(el, "--p", &format!("{p:.4}"));
        }
        if !still {
            for el in &hero {
                let p = (y / el.offset_height().max(1) as f64).clamp(0.0, 1.0);
                set(el, "--hero", &format!("{p:.4}"));
            }
        }
    };
    update();
    let update = Rc::new(update);
    let ticking = Rc::new(Cell::new(false));
    for event in ["scroll", "resize"] {
        let update = update.clone();
        let ticking = ticking.clone();
        on_passive(&window(), event, move |_: web_sys::Event| {
            if ticking.replace(true) {
                return;
            }
            let update = update.clone();
            let ticking = ticking.clone();
            request_frame(move |_| {
                ticking.set(false);
                update();
                false
            });
        });
    }
}

/// Les nombres `[data-count]` défilent de 0 à leur valeur quand ils apparaissent.
fn counters() {
    if reduced_motion() {
        return;
    }
    let options = IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(0.4));
    observe("[data-count]", &options, |entry, io| {
        if !entry.is_intersecting() {
            return;
        }
        let target = entry.target();
        io.unobserve(&target);
        let Ok(el) = target.dyn_into::<HtmlElement>() else {
            return;
        };
        let value: f64 = el
            .get_attribute("data-count")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        let start = Rc::new(Cell::new(None::<f64>));
        request_frame(move |now| {
            let t0 = start.get().unwrap_or_else(|| {
                start.set(Some(now));
                now
            });
            let p = ((now - t0) / 1400.0).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - p).powi(4);
            el.set_text_content(Some(&format!("{}", (value * eased).round())));
            if p >= 1.0 {
                let _ = el.class_list().add_1("is-done");
            }
            p < 1.0
        });
    });
}

/// Un lien du menu des téléphones ferme le menu.
fn menu_links() {
    let Some(menu) = all("#menu").into_iter().next() else {
        return;
    };
    for link in all(".menu__link") {
        let menu = menu.clone();
        on(&link, "click", move |_: web_sys::Event| {
            call(&menu, "hidePopover");
        });
    }
}

/// Le lien de la section affichée s'allume dans la navigation.
fn spy() {
    let links = Rc::new(all("[data-spy]"));
    if links.is_empty() {
        return;
    }
    let options = IntersectionObserverInit::new();
    options.set_root_margin("-45% 0px -50% 0px");
    let ids: Vec<String> = links
        .iter()
        .filter_map(|l| l.get_attribute("data-spy"))
        .collect();
    let selector = ids
        .iter()
        .map(|id| format!("section#{id}"))
        .collect::<Vec<_>>()
        .join(",");
    observe(&selector, &options, move |entry, _| {
        if !entry.is_intersecting() {
            return;
        }
        let id = entry.target().id();
        for link in links.iter() {
            let on = link.get_attribute("data-spy").as_deref() == Some(id.as_str());
            let _ = link.class_list().toggle_with_force("is-active", on);
        }
    });
}

/// Les cartes `[data-tilt]` s'inclinent vers le pointeur.
fn tilt() {
    for card in all("[data-tilt]") {
        let el = card.clone();
        on_passive(&card, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = el.get_bounding_client_rect();
            let x = (f64::from(e.client_x()) - rect.left()) / rect.width().max(1.0) - 0.5;
            let y = (f64::from(e.client_y()) - rect.top()) / rect.height().max(1.0) - 0.5;
            set(&el, "--rx", &format!("{:.2}deg", -y * 10.0));
            set(&el, "--ry", &format!("{:.2}deg", x * 12.0));
            set(&el, "--mx", &format!("{:.1}%", (x + 0.5) * 100.0));
            set(&el, "--my", &format!("{:.1}%", (y + 0.5) * 100.0));
            let _ = el.class_list().add_1("is-tilting");
        });
        let el = card.clone();
        on_passive(&card, "pointerleave", move |_: web_sys::PointerEvent| {
            set(&el, "--rx", "0deg");
            set(&el, "--ry", "0deg");
            let _ = el.class_list().remove_1("is-tilting");
        });
    }
}

/// L'installation de l'application : le navigateur propose `beforeinstallprompt`
/// (Chrome, Edge, Android), gardé pour les boutons « Installer ». Sur iPhone, le texte
/// du pied de page explique le geste.
fn install() {
    let prompt: Rc<RefCell<Option<JsValue>>> = Rc::new(RefCell::new(None));
    {
        let prompt = prompt.clone();
        on(
            &window(),
            "beforeinstallprompt",
            move |e: web_sys::Event| {
                e.prevent_default();
                *prompt.borrow_mut() = Some(e.into());
                for button in all(".install-btn") {
                    button.remove_attribute("hidden").ok();
                }
            },
        );
    }
    on(&window(), "appinstalled", move |_: web_sys::Event| {
        for button in all(".install-btn") {
            let _ = button.set_attribute("hidden", "");
        }
    });
    for button in all(".install-btn, [data-install-link]") {
        let prompt = prompt.clone();
        on(&button, "click", move |e: web_sys::Event| {
            if let Some(event) = prompt.borrow_mut().take() {
                e.prevent_default();
                call(&event, "prompt");
            }
        });
    }
}

const BURST_COLORS: [&str; 6] = [
    "#ff2e88", "#ff8a1f", "#ffd23f", "#c6ff3d", "#2fe6ff", "#9b5cff",
];

/// Une gerbe de particules autour de `(x, y)` (coordonnées de la fenêtre).
pub fn burst(x: f64, y: f64, count: usize) {
    if reduced_motion() {
        return;
    }
    let Some(layer) = all(".fx-layer").into_iter().next() else {
        return;
    };
    let doc = document();
    for i in 0..count {
        let Ok(dot) = doc.create_element("span") else {
            continue;
        };
        let angle = (i as f64 / count as f64) * std::f64::consts::TAU + js_sys::Math::random();
        let distance = 50.0 + js_sys::Math::random() * 70.0;
        let style = format!(
            "left:{x:.0}px;top:{y:.0}px;--dx:{:.0}px;--dy:{:.0}px;--c:{};--s:{:.2}",
            angle.cos() * distance,
            angle.sin() * distance,
            BURST_COLORS[i % BURST_COLORS.len()],
            0.6 + js_sys::Math::random() * 0.8,
        );
        let _ = dot.set_attribute("style", &style);
        let _ = dot.set_attribute("class", "burst");
        let _ = layer.append_child(&dot);
        later(900, move || dot.remove());
    }
}

/// Les boutons principaux, le titre et les pastilles du garage lancent des gerbes.
fn bursts() {
    let doc = document();
    if let Ok(layer) = doc.create_element("div") {
        let _ = layer.set_attribute("class", "fx-layer");
        let _ = layer.set_attribute("aria-hidden", "true");
        if let Some(body) = doc.body() {
            let _ = body.append_child(&layer);
        }
    }
    on(&doc, "pointerdown", move |e: web_sys::PointerEvent| {
        let Some(target) = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let hit = target
                .closest(".btn--primary, .hero__word, .swatch, .chip, .mystery__box, .stat-card, .lights--cta")
                .ok()
                .flatten();
        if hit.is_some() {
            let count = if viewport_width() < 600.0 { 10 } else { 16 };
            burst(f64::from(e.client_x()), f64::from(e.client_y()), count);
        }
    });
}
