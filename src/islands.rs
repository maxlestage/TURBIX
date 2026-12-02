//! Les parties interactives du site. Chaque îlot est rendu par le serveur comme une vue
//! ordinaire puis, compilé en WebAssembly, s'hydrate dans le navigateur à partir du même
//! code.

use paquets::prelude::*;

use crate::data::{COLORS, kart_stats};
use crate::i18n::Lang;
use crate::icons::{icon, kart};

/// Chaque îlot, enregistré sous le nom donné à `island`.
pub const ISLANDS: [(&str, paquets::active::IslandFn); 2] =
    [("garage", garage), ("controls", controls)];

fn lang(props: &str) -> Lang {
    Lang::parse(props).unwrap_or(Lang::Fr)
}

/// Un nombre au hasard dans `0..n` (dans le navigateur ; 0 sur le serveur).
fn random(n: usize) -> usize {
    #[cfg(target_arch = "wasm32")]
    {
        ((js_sys::Math::random() * n as f64) as usize).min(n - 1)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = n;
        0
    }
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

/// Le garage : un kart dont on change la peinture, les roues, la carrosserie, l'aileron
/// et l'effet ; ses statistiques suivent.
pub fn garage(props: &str) -> Node {
    let lang = lang(props);
    let t = lang.texts();
    let paint = use_state(0usize);
    let wheels = use_state(0usize);
    let body = use_state(0usize);
    let spoiler = use_state(1usize);
    let fx = use_state(0usize);
    let pulse = use_state(0usize);

    div()
        .class("garage__wrap")
        .child(
            div()
                .class("garage__stage")
                .attr_dyn("data-wheels", move || wheels.get().to_string())
                .attr_dyn("data-body", move || body.get().to_string())
                .attr_dyn("data-spoiler", move || spoiler.get().to_string())
                .attr_dyn("data-fx", move || fx.get().to_string())
                .attr_dyn("data-pulse", move || (pulse.get() % 2).to_string())
                .style_dyn("--paint", move || COLORS[paint.get()].to_string())
                .child(div().class("garage__spot").attr("aria-hidden", "true"))
                .child(div().class("garage__floor").attr("aria-hidden", "true"))
                .child(div().class("garage__kart").child(kart()))
                .child(
                    p().class("garage__name")
                        .attr("aria-live", "polite")
                        .text_dyn(move || {
                            format!(
                                "{} · {}",
                                t.garage_bodies[body.get()],
                                t.garage_colors[paint.get()]
                            )
                        }),
                ),
        )
        .child(
            div()
                .class("garage__panel")
                .child(
                    div()
                        .class("garage__group")
                        .attr("role", "group")
                        .attr("aria-label", t.garage_parts[0])
                        .child(span().class("garage__legend").text(t.garage_parts[0]))
                        .child(div().class("garage__swatches").children(
                            COLORS.iter().enumerate().map(|(i, color)| {
                                button()
                                    .class("swatch")
                                    .class_if("is-on", move || paint.get() == i)
                                    .attr("type", "button")
                                    .attr("title", t.garage_colors[i])
                                    .attr("aria-label", t.garage_colors[i])
                                    .attr_dyn("aria-pressed", move || {
                                        (paint.get() == i).to_string()
                                    })
                                    .style(format!("--c:{color}"))
                                    .on_click(move |_| {
                                        paint.set(i);
                                        pulse.update(|p| *p += 1);
                                    })
                            }),
                        )),
                )
                .child(choices(t.garage_parts[1], t.garage_wheels, wheels))
                .child(choices(t.garage_parts[2], t.garage_bodies, body))
                .child(choices(t.garage_parts[3], t.garage_spoilers, spoiler))
                .child(choices(t.garage_parts[4], t.garage_effects, fx))
                .child(
                    ul().class("garage__stats")
                        .children(t.garage_stats.iter().enumerate().map(|(i, name)| {
                            li().class("stat")
                                .style_dyn("--v", move || {
                                    format!(
                                        "{}%",
                                        kart_stats(wheels.get(), body.get(), spoiler.get())[i]
                                    )
                                })
                                .child(span().class("stat__name").text(*name))
                                .child(span().class("stat__value").text_dyn(move || {
                                    kart_stats(wheels.get(), body.get(), spoiler.get())[i]
                                        .to_string()
                                }))
                                .child(
                                    span()
                                        .class("stat__bar")
                                        .attr("aria-hidden", "true")
                                        .child(span()),
                                )
                        })),
                )
                .child(
                    button()
                        .class("btn btn--ghost garage__random")
                        .attr("type", "button")
                        .on_click(move |_| {
                            paint.set(random(COLORS.len()));
                            wheels.set(random(3));
                            body.set(random(3));
                            spoiler.set(random(3));
                            fx.set(random(3));
                            pulse.update(|p| *p += 1);
                        })
                        .child(icon("dice"))
                        .child(span().text(t.garage_random)),
                ),
        )
        .into()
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
                .child(
                    div()
                        .class("ctl__screen")
                        .child(div().class("ctl__sky").attr("aria-hidden", "true"))
                        .child(div().class("ctl__road").attr("aria-hidden", "true"))
                        .child(div().class("ctl__guide").attr("aria-hidden", "true"))
                        .child(
                            div()
                                .class("ctl__stage")
                                .attr("aria-hidden", "true")
                                .children_dyn(move || {
                                    let (i, n) = action.get();
                                    let name = match PADS.get(i).map(|p| p.0) {
                                        // La direction réelle, selon l'inversion.
                                        Some("left") if invert.get() => "right",
                                        Some("right") if invert.get() => "left",
                                        Some(name) => name,
                                        None => "idle",
                                    };
                                    vec![
                                        div()
                                            .class("ctl__kart")
                                            .class(format!("ctl__kart--{name}"))
                                            .attr("data-n", n.to_string())
                                            .attr(
                                                "data-fx",
                                                if name == "turbo" { "0" } else { "1" },
                                            )
                                            .style("--paint:#ff2e88")
                                            .child(kart())
                                            .into(),
                                    ]
                                }),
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
