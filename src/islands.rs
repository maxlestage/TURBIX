//! Les parties interactives du site. Chaque îlot est rendu par le serveur comme une vue
//! ordinaire puis, compilé en WebAssembly, s'hydrate dans le navigateur à partir du même
//! code.

use paquets::prelude::*;

use crate::data::{COLORS, kart_stats};
use crate::i18n::Lang;
use crate::icons::{icon, kart};

/// Chaque îlot, enregistré sous le nom donné à `island`.
pub const ISLANDS: [(&str, paquets::active::IslandFn); 1] = [("garage", garage)];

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
