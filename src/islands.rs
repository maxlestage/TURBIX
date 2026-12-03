//! Les parties interactives du site. Chaque îlot est rendu par le serveur comme une vue
//! ordinaire puis, compilé en WebAssembly, s'hydrate dans le navigateur à partir du même
//! code.

use paquets::prelude::*;

use crate::i18n::Lang;
use crate::icons::icon;

/// Chaque îlot, enregistré sous le nom donné à `island`.
pub const ISLANDS: [(&str, paquets::active::IslandFn); 4] = [
    ("controls", controls),
    ("pilots", pilots),
    ("karts", karts),
    ("circuits", circuits),
];

fn lang(props: &str) -> Lang {
    Lang::parse(props).unwrap_or(Lang::Fr)
}

/// Un groupe de choix (roues, carrosserie…) : un bouton par option.
fn choices(title: &'static str, options: [&'static str; 3], state: State<usize>) -> Element {
    div()
        .class("garage__group")
        .attr("role", "group")
        .attr("aria-label", title)
        .child(span().class("garage__legend").text(title))
        .child(
            div()
                .class("garage__options")
                .children(options.iter().enumerate().map(|(i, name)| {
                    button()
                        .class("chip")
                        .class_if("is-on", move || state.get() == i)
                        .attr("type", "button")
                        .attr_dyn("aria-pressed", move || (state.get() == i).to_string())
                        .on_click(move |_| state.set(i))
                        .text(*name)
                })),
        )
}

/// Un interrupteur oui / non.
fn toggle(title: &'static str, labels: [&'static str; 2], state: State<bool>) -> Element {
    div()
        .class("garage__group")
        .attr("role", "group")
        .attr("aria-label", title)
        .child(span().class("garage__legend").text(title))
        .child(
            div()
                .class("garage__options")
                .children([true, false].into_iter().zip(labels).map(|(value, label)| {
                    button()
                        .class("chip")
                        .class_if("is-on", move || state.get() == value)
                        .attr("type", "button")
                        .attr_dyn("aria-pressed", move || (state.get() == value).to_string())
                        .on_click(move |_| state.set(value))
                        .text(label)
                })),
        )
}

/// Les boutons de la manette tactile : clé CSS, icône.
const PADS: [(&str, &str); 7] = [
    ("left", "◀"),
    ("right", "▶"),
    ("drift", "↯"),
    ("item", "?"),
    ("turbo", "🔥"),
    ("brake", "■"),
    ("accel", "▲"),
];

/// La prévisualisation des commandes : un téléphone en mode paysage, la manette sous
/// un seul pouce, et le kart qui réagit à chaque bouton.
pub fn controls(props: &str) -> Node {
    let lang = lang(props);
    let t = lang.texts();
    let hand = use_state(0usize);
    let invert = use_state(false);
    let auto = use_state(true);
    let size = use_state(1usize);
    let assist = use_state(2usize);
    // Le dernier bouton touché, et combien de fois : le kart rejoue son animation.
    let action = use_state((usize::MAX, 0usize));

    let pads = PADS.iter().enumerate().map(move |(i, (key, glyph))| {
        button()
            .class("pad")
            .class(format!("pad--{key}"))
            .attr("type", "button")
            .on_click(move |_| action.update(|a| *a = (i, a.1 + 1)))
            .child(
                span()
                    .class("pad__glyph")
                    .attr("aria-hidden", "true")
                    .text_dyn(move || {
                        // Inversées, les deux zones de direction échangent leur sens.
                        let i = if i < 2 && invert.get() { 1 - i } else { i };
                        PADS[i].1.to_string()
                    }),
            )
            .child(span().class("pad__label").text_dyn(move || {
                let i = if i < 2 && invert.get() { 1 - i } else { i };
                t.ctl_buttons[i].to_string()
            }))
            .attr("data-glyph", *glyph)
    });

    div()
        .class("ctl__wrap")
        .child(
            div()
                .class("ctl__phone")
                .attr_dyn("data-hand", move || hand.get().to_string())
                .attr_dyn("data-invert", move || u8::from(invert.get()).to_string())
                .attr_dyn("data-auto", move || u8::from(auto.get()).to_string())
                .attr_dyn("data-size", move || size.get().to_string())
                .attr_dyn("data-assist", move || assist.get().to_string())
                .attr_dyn("data-act", move || {
                    let (i, n) = action.get();
                    let name = match PADS.get(i).map(|p| p.0) {
                        // La direction réelle, selon l'inversion.
                        Some("left") if invert.get() => "right",
                        Some("right") if invert.get() => "left",
                        Some(name) => name,
                        None => "idle",
                    };
                    format!("{name}-{n}")
                })
                .child(
                    div()
                        .class("ctl__screen")
                        .child(
                            canvas()
                                .class("kart3d ctl__canvas")
                                .attr("data-scene", "controls")
                                .attr("aria-hidden", "true"),
                        )
                        .child(
                            p().class("ctl__status")
                                .text_dyn(move || t.ctl_status[hand.get()].to_string()),
                        )
                        .child(div().class("ctl__pads").children(pads)),
                ),
        )
        .child(
            div()
                .class("ctl__panel")
                .child(choices2(t.ctl_hand, t.ctl_hands, hand))
                .child(toggle(t.ctl_invert, t.ctl_yes_no, invert))
                .child(toggle(t.ctl_auto, t.ctl_yes_no, auto))
                .child(choices(t.ctl_size, t.ctl_sizes, size))
                .child(choices(t.ctl_assist, t.ctl_assists, assist))
                .child(
                    button()
                        .class("btn btn--primary btn--sm ctl__preset")
                        .attr("type", "button")
                        .on_click(move |_| {
                            hand.set(0);
                            invert.set(false);
                            auto.set(true);
                            size.set(1);
                            assist.set(2);
                        })
                        .child(icon("hand"))
                        .child(span().text(t.ctl_preset)),
                ),
        )
        .into()
}

/// Un choix entre deux options.
fn choices2(title: &'static str, options: [&'static str; 2], state: State<usize>) -> Element {
    div()
        .class("garage__group")
        .attr("role", "group")
        .attr("aria-label", title)
        .child(span().class("garage__legend").text(title))
        .child(
            div()
                .class("garage__options")
                .children(options.iter().enumerate().map(|(i, name)| {
                    button()
                        .class("chip")
                        .class_if("is-on", move || state.get() == i)
                        .attr("type", "button")
                        .attr_dyn("aria-pressed", move || (state.get() == i).to_string())
                        .on_click(move |_| state.set(i))
                        .text(*name)
                })),
        )
}

// ----- Vitrines : 50 pilotes, 50 karts, 50 circuits ---------------------------------------

fn hex(color: u32) -> String {
    format!("#{color:06x}")
}

/// Une barre de statistique (de 1 à 10).
fn stat_row(name: &'static str, value: impl Fn() -> u8 + Copy + 'static) -> Element {
    li().class("stat")
        .style_dyn("--v", move || format!("{}%", u32::from(value()) * 10))
        .child(span().class("stat__name").text(name))
        .child(
            span()
                .class("stat__value")
                .text_dyn(move || value().to_string()),
        )
        .child(
            span()
                .class("stat__bar")
                .attr("aria-hidden", "true")
                .child(span()),
        )
}

/// Une rangée de filtres : « Tous » puis chaque option ; `None` montre tout.
fn filters(
    t_all: &'static str,
    options: &'static [&'static str],
    state: State<Option<usize>>,
) -> Element {
    let chip = move |label: &'static str, value: Option<usize>| {
        button()
            .class("chip")
            .class_if("is-on", move || state.get() == value)
            .attr("type", "button")
            .attr_dyn("aria-pressed", move || (state.get() == value).to_string())
            .on_click(move |_| state.set(value))
            .text(label)
    };
    div().class("filters").child(chip(t_all, None)).children(
        options
            .iter()
            .enumerate()
            .map(move |(i, label)| chip(label, Some(i))),
    )
}

/// La scène 3D d'une vitrine : la toile lit `data-mode`, `data-kart` et
/// `data-character` sur son parent.
fn stage(
    mode: &'static str,
    kart: impl Fn() -> usize + 'static,
    character: impl Fn() -> usize + 'static,
    hint: &'static str,
) -> Element {
    div()
        .class("showroom")
        .attr("data-mode", mode)
        .attr_dyn("data-kart", move || kart().to_string())
        .attr_dyn("data-character", move || character().to_string())
        .child(
            canvas()
                .class("kart3d showroom__canvas")
                .attr("data-scene", "showroom")
                .attr("aria-hidden", "true"),
        )
        .child(p().class("showroom__hint").text(hint))
}

/// Les 50 pilotes : la vue 3D du pilote choisi dans son kart préféré, sa fiche, et la
/// grille de tous les pilotes, filtrable par catégorie.
pub fn pilots(props: &str) -> Node {
    use crate::roster::{CHARACTERS, CIRCUITS, KARTS, character_stats, favorites};
    let lang = lang(props);
    let t = lang.texts();
    let selected = use_state(0usize);
    let filter = use_state(None::<usize>);
    div()
        .class("vitrine")
        .child(
            div()
                .class("vitrine__top")
                .child(stage(
                    "character",
                    move || favorites(selected.get()).0,
                    move || selected.get(),
                    t.drag_hint,
                ))
                .child(
                    div()
                        .class("vitrine__info")
                        .child(
                            span()
                                .class("vitrine__num")
                                .text_dyn(move || format!("#{:02}", selected.get() + 1)),
                        )
                        .child(
                            h3().class("vitrine__name")
                                .text_dyn(move || CHARACTERS[selected.get()].name.to_string()),
                        )
                        .child(p().class("vitrine__kind").text_dyn(move || {
                            let c = CHARACTERS[selected.get()];
                            format!("{} · {}", t.species[c.species], t.roles[c.role])
                        }))
                        .child(span().class("badge vitrine__class").text_dyn(move || {
                            t.classes[CHARACTERS[selected.get()].class].to_string()
                        }))
                        .child(ul().class("garage__stats").children((0..4).map(move |k| {
                            stat_row(t.garage_stats[k], move || {
                                character_stats(selected.get())[k]
                            })
                        })))
                        .child(
                            dl().class("vitrine__facts")
                                .child(div().child(dt().text(t.favorite_kart)).child(
                                    dd().text_dyn(move || {
                                        KARTS[favorites(selected.get()).0].name.to_string()
                                    }),
                                ))
                                .child(div().child(dt().text(t.home_circuit)).child(
                                    dd().text_dyn(move || {
                                        CIRCUITS[favorites(selected.get()).1].name.to_string()
                                    }),
                                )),
                        ),
                ),
        )
        .child(filters(t.all, &t.classes, filter))
        .child(
            div()
                .class("roster")
                .children(CHARACTERS.iter().enumerate().map(move |(i, c)| {
                    button()
                        .class("roster__item")
                        .class_if("is-on", move || selected.get() == i)
                        .bool_attr("hidden", move || filter.get().is_some_and(|f| f != c.class))
                        .attr("type", "button")
                        .attr("title", c.name)
                        .style(format!("--c:{}", hex(c.outfit)))
                        .on_click(move |_| selected.set(i))
                        .child(
                            img()
                                .class("roster__img")
                                .attr(
                                    "src",
                                    crate::routes::link(&format!("/assets/roster/c{i:02}.webp")),
                                )
                                .attr("alt", "")
                                .attr("loading", "lazy")
                                .attr("width", "96")
                                .attr("height", "96"),
                        )
                        .child(span().class("roster__name").text(c.name))
                })),
        )
        .into()
}

/// Les 50 karts : la vue 3D du kart choisi, sa fiche, et la grille de tous les karts,
/// filtrable par forme.
pub fn karts(props: &str) -> Node {
    use crate::roster::{CHARACTERS, KARTS, kart_stats};
    let lang = lang(props);
    let t = lang.texts();
    let selected = use_state(0usize);
    let filter = use_state(None::<usize>);
    let driver = move || (selected.get() * 13 + 7) % CHARACTERS.len();
    div()
        .class("vitrine")
        .child(
            div()
                .class("vitrine__top")
                .child(stage("kart", move || selected.get(), driver, t.drag_hint))
                .child(
                    div()
                        .class("vitrine__info")
                        .child(
                            span()
                                .class("vitrine__num")
                                .text_dyn(move || format!("#{:02}", selected.get() + 1)),
                        )
                        .child(
                            h3().class("vitrine__name")
                                .text_dyn(move || KARTS[selected.get()].name.to_string()),
                        )
                        .child(p().class("vitrine__kind").text_dyn(move || {
                            t.kart_shapes[KARTS[selected.get()].shape].to_string()
                        }))
                        .child(ul().class("garage__stats").children((0..4).map(move |k| {
                            stat_row(t.garage_stats[k], move || kart_stats(selected.get())[k])
                        })))
                        .child(dl().class("vitrine__facts").child(
                            div().child(dt().text(t.driver_label)).child(
                                dd().text_dyn(move || CHARACTERS[driver()].name.to_string()),
                            ),
                        )),
                ),
        )
        .child(filters(t.all, &t.kart_shapes, filter))
        .child(
            div()
                .class("roster roster--karts")
                .children(KARTS.iter().enumerate().map(move |(i, k)| {
                    button()
                        .class("roster__item")
                        .class_if("is-on", move || selected.get() == i)
                        .bool_attr("hidden", move || filter.get().is_some_and(|f| f != k.shape))
                        .attr("type", "button")
                        .attr("title", k.name)
                        .style(format!("--c:{}", hex(k.main)))
                        .on_click(move |_| selected.set(i))
                        .child(
                            img()
                                .class("roster__img")
                                .attr(
                                    "src",
                                    crate::routes::link(&format!("/assets/roster/k{i:02}.webp")),
                                )
                                .attr("alt", "")
                                .attr("loading", "lazy")
                                .attr("width", "96")
                                .attr("height", "96"),
                        )
                        .child(span().class("roster__name").text(k.name))
                })),
        )
        .into()
}

/// Les 50 circuits : une mini-carte par tracé, filtrables par monde ; « Essayer en 3D »
/// fait rouler la course sur ce circuit.
pub fn circuits(props: &str) -> Node {
    use crate::roster::{
        CIRCUITS, PALETTES, length, secret, svg_bridge, svg_path, svg_secret, svg_secret_mid,
        svg_start,
    };
    let lang = lang(props);
    let t = lang.texts();
    let worlds: &'static [&'static str] = Box::leak(
        t.tracks
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    // Un monde à la fois au départ : la liste reste courte sur téléphone.
    let filter = use_state(Some(0usize));
    let racing = use_state(usize::MAX);
    div()
        .class("circuits")
        .child(filters(t.all, worlds, filter))
        .child(
            div()
                .class("circuits__grid")
                .children(CIRCUITS.iter().enumerate().map(move |(i, c)| {
                    let pal = PALETTES[c.world];
                    let (sx, sy) = svg_start(i, 100.0);
                    let (kx, ky) = svg_secret_mid(i, 100.0);
                    let saved = secret(i).saved.round() as i32;
                    let km = format!("{:.1}", length(i) / 1000.0);
                    let km = if lang == Lang::En {
                        km
                    } else {
                        km.replace('.', ",")
                    };
                    article()
                        .class("circuit")
                        .class_if("is-on", move || racing.get() == i)
                        .bool_attr("hidden", move || filter.get().is_some_and(|f| f != c.world))
                        .style(format!(
                            "--sky:{};--ground:{};--curb:{}",
                            hex(pal.sky),
                            hex(pal.ground),
                            hex(pal.curb)
                        ))
                        .child(
                            svg()
                                .class("circuit__map")
                                .attr("viewBox", "0 0 100 100")
                                .attr("aria-hidden", "true")
                                .child(path().class("circuit__edge").attr("d", svg_path(i, 100.0)))
                                .child(path().class("circuit__road").attr("d", svg_path(i, 100.0)))
                                .child(
                                    path()
                                        .class("circuit__secret")
                                        .attr("d", svg_secret(i, 100.0)),
                                )
                                .child(
                                    path()
                                        .class("circuit__bridge")
                                        .attr("d", svg_bridge(i, 100.0)),
                                )
                                .child(
                                    path()
                                        .class("circuit__line")
                                        .attr("d", svg_path(i, 100.0))
                                        .attr("pathLength", "100"),
                                )
                                .child(
                                    circle()
                                        .class("circuit__start")
                                        .attr("cx", format!("{sx:.1}"))
                                        .attr("cy", format!("{sy:.1}"))
                                        .attr("r", "4"),
                                )
                                .child(
                                    circle()
                                        .class("circuit__key")
                                        .attr("cx", format!("{kx:.1}"))
                                        .attr("cy", format!("{ky:.1}"))
                                        .attr("r", "4.5"),
                                ),
                        )
                        .child(
                            div()
                                .class("circuit__body")
                                .child(span().class("circuit__world").text(worlds[c.world]))
                                .child(h3().class("circuit__name").text(c.name))
                                .child(
                                    p().class("circuit__facts")
                                        .text(format!("{km} km · 3 {} · ", t.laps_label))
                                        .child(
                                            span()
                                                .class("circuit__stars")
                                                .attr("title", t.difficulty_label)
                                                .text("★".repeat(c.difficulty as usize)),
                                        ),
                                )
                                .child(
                                    p().class("circuit__secret-name")
                                        .child(span().attr("aria-hidden", "true").text("🔑 "))
                                        .text(format!(
                                            "{}{} ",
                                            t.secret_label,
                                            if lang == Lang::Fr { " :" } else { ":" }
                                        ))
                                        .child(b().text(t.secrets[i])),
                                )
                                .child(
                                    ul().class("circuit__tags")
                                        .child(
                                            li().text(format!("{} −{saved} m", t.shortcut_label)),
                                        )
                                        .child(li().text(t.tunnel_label))
                                        .child(li().text(t.bridge_label)),
                                )
                                .child(
                                    button()
                                        .class("chip circuit__try")
                                        .attr("type", "button")
                                        .on_click(move |_| {
                                            racing.set(i);
                                            #[cfg(target_arch = "wasm32")]
                                            crate::client::race::select(i);
                                        })
                                        .text(t.try_3d),
                                ),
                        )
                })),
        )
        .into()
}
