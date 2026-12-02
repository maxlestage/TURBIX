//! Les icônes (24×24, au trait), le logo de TURBIX et le kart du garage, en vues
//! active : le même balisage sur le serveur et dans les îlots.

use paquets::prelude::*;

/// Les tracés d'une icône.
pub fn paths(name: &str) -> &'static [&'static str] {
    match name {
        "flag" => &[
            "M5 21V4",
            "M5 4h13l-2.5 4L18 12H5",
            "M9 4v8",
            "M13 4v8",
            "M5 8h12",
        ],
        "pedal" => &["M8 3h8l2 13H6z", "M9 8h6", "M8.5 12h7", "M8 21h8"],
        "drift" => &[
            "M4 18c5 0 7-12 16-12",
            "m16 3 4 3-4 3",
            "M4 21l1.5-2",
            "M8 21l1.5-2",
        ],
        "jump" => &["M2 20h7l6-9h7", "M16 3l2 2", "M20 3l-2 2", "M18 1v2"],
        "key" => &[
            "M7.5 16.5a3.5 3.5 0 1 1 0-7 3.5 3.5 0 0 1 0 7z",
            "M11 13h10",
            "M18 13v3",
            "M15 13v2",
        ],
        "box" => &[
            "M4 8h16v12H4z",
            "M3 5h18v3H3z",
            "M10 12a2 2 0 1 1 2.5 1.9V15",
            "M12 17.5v.5",
        ],
        "bolt" => &["M13 2 4 14h7l-1 8 9-12h-7z"],
        "gauge" => &[
            "M4 17a8 8 0 1 1 16 0",
            "M12 17l4-6",
            "M8 21h8",
            "M6.5 11.5l1 .6",
            "M12 6v1",
        ],
        "arrow" => &["M5 12h14", "m13 6 6 6-6 6"],
        "steer" => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M12 14a2 2 0 1 0 0-4 2 2 0 0 0 0 4z",
            "M3.5 10.5 10 12",
            "M20.5 10.5 14 12",
            "M12 14v7",
        ],
        "refresh" => &[
            "M20 11a8 8 0 0 0-14.5-4.5L4 8",
            "M4 3v5h5",
            "M4 13a8 8 0 0 0 14.5 4.5L20 16",
            "M20 21v-5h-5",
        ],
        "hand" => &[
            "M8 13V5.5a1.5 1.5 0 0 1 3 0V11",
            "M11 10.5V4a1.5 1.5 0 0 1 3 0v6.5",
            "M14 10.5V5.5a1.5 1.5 0 0 1 3 0V13",
            "M8 13l-1.6-1.6a1.6 1.6 0 0 0-2.3 2.2L8 19c1.2 1.5 2.7 2 4.5 2h.5a5 5 0 0 0 5-5v-4.5",
        ],
        "swap" => &["M7 4 3 8l4 4", "M3 8h13", "m17 20 4-4-4-4", "M21 16H8"],
        "ear" => &[
            "M6 9a6 6 0 0 1 12 0c0 4-3 5-3 8a3 3 0 0 1-6 0",
            "M9.5 9.5a2.5 2.5 0 0 1 5 0c0 1.5-1.5 2-1.5 3",
        ],
        "cloud" => &["M7 18h10a4 4 0 0 0 .5-8 6 6 0 0 0-11.5 1.5A3.5 3.5 0 0 0 7 18z"],
        "rain" => &[
            "M7 14h10a4 4 0 0 0 .5-8 6 6 0 0 0-11.5 1.5A3.5 3.5 0 0 0 7 14z",
            "M8 17l-1 3",
            "M12 17l-1 3",
            "M16 17l-1 3",
        ],
        "film" => &[
            "M4 4h16v16H4z",
            "M8 4v16",
            "M16 4v16",
            "M4 9h4",
            "M4 15h4",
            "M16 9h4",
            "M16 15h4",
        ],
        "pencil" => &["M4 20h4L19 9l-4-4L4 16z", "m13.5 6.5 4 4"],
        "save" => &["M5 4h11l3 3v13H5z", "M8 4v5h7V4", "M8 20v-6h8v6"],
        "rocket" => &[
            "M12 3c3 2 5 6 4.5 10L14 16h-4l-2.5-3C7 9 9 5 12 3z",
            "M12 11h.01",
            "M10 16l-2 4 4-2 4 2-2-4",
        ],
        "check" => &["m5 12 5 5L20 7"],
        "down" => &["M12 5v14", "m6 13 6 6 6-6"],
        "up" => &["M12 19V5", "m6 11 6-6 6 6"],
        "globe" => &[
            "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z",
            "M3 12h18",
            "M12 3c2.5 2.5 3.5 5.5 3.5 9s-1 6.5-3.5 9c-2.5-2.5-3.5-5.5-3.5-9s1-6.5 3.5-9z",
        ],
        "menu" => &["M4 7h16", "M4 12h16", "M4 17h16"],
        "close" => &["M6 6l12 12", "M18 6 6 18"],
        "code" => &["m8 7-5 5 5 5", "m16 7 5 5-5 5", "M14 4l-4 16"],
        "download" => &["M12 4v11", "m7 10 5 5 5-5", "M5 20h14"],
        "wifi" => &[
            "M2 8.5a15 15 0 0 1 20 0",
            "M5 12a10 10 0 0 1 14 0",
            "M8.5 15.5a5 5 0 0 1 7 0",
            "M12 19h.01",
        ],
        "map" => &["M9 4 3 6v14l6-2 6 2 6-2V4l-6 2z", "M9 4v14", "M15 6v14"],
        "shield" => &[
            "M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6z",
            "m9 12 2 2 4-4",
        ],
        "lock" => &["M6 11h12v10H6z", "M8 11V7a4 4 0 0 1 8 0v4"],
        "heart" => &["M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.5-7 10-7 10z"],
        "trophy" => &[
            "M8 4h8v5a4 4 0 0 1-8 0z",
            "M8 6H5a3 3 0 0 0 3 4",
            "M16 6h3a3 3 0 0 1-3 4",
            "M12 13v4",
            "M8 21h8",
            "M10 17h4v4h-4z",
        ],
        "star" => &["m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z"],
        "users" => &[
            "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z",
            "M2.5 20a6.5 6.5 0 0 1 13 0",
            "M16 4.5a3.5 3.5 0 0 1 0 6.5",
            "M18 14a6 6 0 0 1 3.5 6",
        ],
        "timer" => &[
            "M12 21a8 8 0 1 0 0-16 8 8 0 0 0 0 16z",
            "M12 9v4l2.5 2",
            "M10 2h4",
        ],
        "skull" => &[
            "M12 3a8 8 0 0 0-5 14.2V20h10v-2.8A8 8 0 0 0 12 3z",
            "M9 11h.01",
            "M15 11h.01",
            "M10 20v-2",
            "M14 20v-2",
        ],
        "target" => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M12 12h.01",
        ],
        "gift" => &[
            "M4 10h16v10H4z",
            "M3 7h18v3H3z",
            "M12 7v13",
            "M12 7C11 4 7 3 7 5.5S12 7 12 7z",
            "M12 7c1-3 5-4 5-1.5S12 7 12 7z",
        ],
        "chart" => &["M5 20V11", "M10 20V5", "M15 20v-7", "M20 20V8", "M2 20h20"],
        "sun" => &[
            "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M12 2v2",
            "M12 20v2",
            "M4.9 4.9l1.4 1.4",
            "M17.7 17.7l1.4 1.4",
            "M2 12h2",
            "M20 12h2",
            "M4.9 19.1l1.4-1.4",
            "M17.7 6.3l1.4-1.4",
        ],
        "ticket" => &["M3 6h18v4a2 2 0 0 0 0 4v4H3v-4a2 2 0 0 0 0-4z", "M14 6v12"],
        "palette" => &[
            "M12 3a9 9 0 1 0 0 18c1 0 1.5-.7 1.5-1.5 0-1.2-1-1.5-1-2.5s.8-1.5 1.8-1.5H17a4 4 0 0 0 4-4c0-4.7-4-8.5-9-8.5z",
            "M7.5 11h.01",
            "M10 7h.01",
            "M15 7.5h.01",
        ],
        "cube" => &[
            "M12 2.5 3.5 7v10l8.5 4.5 8.5-4.5V7z",
            "m3.5 7 8.5 4.5L20.5 7",
            "M12 11.5v10",
        ],
        "spark" => &[
            "M12 3c.8 4.5 2.5 6.2 7 7-4.5.8-6.2 2.5-7 7-.8-4.5-2.5-6.2-7-7 4.5-.8 6.2-2.5 7-7z",
            "M19 15v5",
            "M16.5 17.5h5",
        ],
        "smile" => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M8 14s1.5 2 4 2 4-2 4-2",
            "M9 9.5h.01",
            "M15 9.5h.01",
        ],
        "phone" => &[
            "M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z",
            "M11 18h2",
        ],
        "eye" => &[
            "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z",
            "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
        ],
        "dice" => &[
            "M4 4h16v16H4z",
            "M8.5 8.5h.01",
            "M15.5 15.5h.01",
            "M12 12h.01",
            "M15.5 8.5h.01",
            "M8.5 15.5h.01",
        ],
        "page" => &["M14 3H6v18h12V7z", "M14 3v4h4", "M9 12h6", "M9 16h6"],
        "apple" => &[
            "M16 13.2c0-2 1.6-3 1.7-3.1-1-1.4-2.4-1.6-2.9-1.6-1.2-.1-2.4.7-3 .7s-1.6-.7-2.6-.7C7.4 8.5 6 10 6 12.7c0 1.7.6 3.4 1.4 4.6.7.9 1.3 1.8 2.3 1.8.9 0 1.3-.6 2.4-.6s1.4.6 2.4.6c1 0 1.6-.9 2.2-1.8.4-.6.7-1.2.8-1.5-1.2-.5-1.5-1.6-1.5-2.6z",
            "M12.2 7.6c.5-.6 1-1.5.9-2.4-.8 0-1.7.5-2.3 1.1-.5.5-.9 1.4-.8 2.3.9.1 1.7-.4 2.2-1z",
        ],
        "play" => &["M5 3.5v17l15-8.5z", "M5 3.5 14 12 5 20.5"],
        _ => &[],
    }
}

/// Une icône au trait, qui prend la couleur du texte.
pub fn icon(name: &str) -> Element {
    svg()
        .class("icon")
        .attr("viewBox", "0 0 24 24")
        .attr("fill", "none")
        .attr("stroke", "currentColor")
        .attr("stroke-width", "1.8")
        .attr("stroke-linecap", "round")
        .attr("stroke-linejoin", "round")
        .attr("aria-hidden", "true")
        .children(paths(name).iter().map(|d| path().attr("d", *d)))
}

fn stop_at(offset: &'static str, color: &'static str) -> Element {
    stop().attr("offset", offset).attr("stop-color", color)
}

/// Le logo : un écusson aux couleurs de la course, un « T » penché et des lignes de
/// vitesse. `id` rend ses dégradés uniques dans la page.
pub fn logo(id: &str) -> Element {
    let grad = format!("tx-{id}");
    svg()
        .class("logo-mark")
        .attr("viewBox", "0 0 64 64")
        .attr("aria-hidden", "true")
        .child(
            defs().child(
                linear_gradient()
                    .id(grad.clone())
                    .attr("x1", "0")
                    .attr("y1", "0")
                    .attr("x2", "1")
                    .attr("y2", "1")
                    .child(stop_at("0", "#ff2e88"))
                    .child(stop_at("0.55", "#ff8a1f"))
                    .child(stop_at("1", "#ffd23f")),
            ),
        )
        .child(
            path()
                .attr("d", "M14 4h36a10 10 0 0 1 10 10v36a10 10 0 0 1-10 10H14A10 10 0 0 1 4 50V14A10 10 0 0 1 14 4z")
                .attr("fill", format!("url(#{grad})")),
        )
        .child(
            path()
                .class("logo-mark__lines")
                .attr("d", "M8 26h10M6 34h12M9 42h8")
                .attr("stroke", "#fff")
                .attr("stroke-width", "3")
                .attr("stroke-linecap", "round")
                .attr("opacity", ".75"),
        )
        .child(
            path()
                .attr("d", "M22 14h32l-2.6 10H43l-6 28H25l6-28h-9.6z")
                .attr("fill", "#fff"),
        )
        .child(
            path()
                .attr("d", "M30.5 46l1-4.5")
                .attr("stroke", "#ff2e88")
                .attr("stroke-width", "3")
                .attr("stroke-linecap", "round"),
        )
}

/// Le kart, vu de profil, avec toutes ses pièces : la CSS n'affiche que celles choisies
/// (`data-wheels`, `data-body`, `data-spoiler`, `data-fx` sur l'élément parent) et la
/// peinture vient de `--paint`.
pub fn kart() -> Element {
    let dot = |cx: &str, cy: &str, r: &str| {
        circle()
            .attr("cx", cx.to_owned())
            .attr("cy", cy.to_owned())
            .attr("r", r.to_owned())
    };
    let wheel = |cx: &'static str, cy: &'static str, r: f32, class: &'static str| {
        g().class("kart__wheel")
            .class(class)
            .child(dot(cx, cy, &r.to_string()).class("kart__tire"))
            .child(dot(cx, cy, &(r - 4.0).to_string()).class("kart__tread"))
            .child(dot(cx, cy, &(r * 0.45).to_string()).class("kart__rim"))
            .child(path().class("kart__spokes").attr(
                "d",
                format!(
                    "M{cx} {cy}m-{r2} 0h{d}M{cx} {cy}m0 -{r2}v{d}",
                    r2 = r * 0.42,
                    d = r * 0.84
                ),
            ))
    };
    svg()
        .class("kart")
        .attr("viewBox", "0 0 220 130")
        .attr("aria-hidden", "true")
        .child(ellipse().class("kart__shadow").attr("cx", "112").attr("cy", "122").attr("rx", "92").attr("ry", "6"))
        // Les effets, derrière le kart.
        .child(
            g().class("kart__fx kart__fx--0")
                .child(path().class("flame flame--a").attr("d", "M30 78c-14-2-22-8-28-2 6 2 2 6 10 8-6 2-4 6 4 6 6 0 12-4 14-12z"))
                .child(path().class("flame flame--b").attr("d", "M30 80c-8 0-12-3-16 0 4 1 2 3 6 4-3 1-2 3 2 3 4 0 7-3 8-7z")),
        )
        .child(
            g().class("kart__fx kart__fx--1")
                .children((0..6).map(|i| {
                    dot(&(22 - i * 3).to_string(), &(80 + (i % 3) * 3).to_string(), "2.2")
                        .class("spark")
                        .style(format!("--i:{i}"))
                })),
        )
        .child(
            g().class("kart__fx kart__fx--2")
                .children(["#ff3d3d", "#ffd23f", "#3dff9a", "#2fb8ff", "#9b5cff"].iter().enumerate().map(|(i, c)| {
                    path()
                        .attr("d", format!("M32 {y}h-34", y = 70 + i * 4))
                        .attr("stroke", *c)
                        .attr("stroke-width", "4")
                        .attr("stroke-linecap", "round")
                })),
        )
        // Les ailerons.
        .child(
            g().class("kart__spoiler kart__spoiler--1")
                .child(path().attr("d", "M44 64l-6-20").class("kart__post"))
                .child(path().attr("d", "M22 40h30l-4 8H20z").class("kart__paint")),
        )
        .child(
            g().class("kart__spoiler kart__spoiler--2")
                .child(path().attr("d", "M44 64l-6-24M36 64l-6-24").class("kart__post"))
                .child(path().attr("d", "M18 32h34l-4 7H16z").class("kart__paint"))
                .child(path().attr("d", "M20 42h30l-3 6H18z").class("kart__paint kart__paint--dark")),
        )
        // Le pilote.
        .child(
            g().class("kart__driver")
                .child(path().attr("d", "M86 70c0-14 8-20 18-20s16 6 16 20z").class("kart__suit"))
                .child(dot("106", "40", "17").class("kart__helmet"))
                .child(path().attr("d", "M108 32h14a3 3 0 0 1 3 3v6a3 3 0 0 1-3 3h-14z").class("kart__visor"))
                .child(path().attr("d", "M92 30a17 17 0 0 1 10-7").class("kart__shine")),
        )
        // Les carrosseries.
        .child(
            g().class("kart__body kart__body--0")
                .child(path().class("kart__paint").attr("d", "M28 80c0-12 10-18 26-18h70c34 0 58 6 76 18-18 10-42 14-76 14H50c-14 0-22-4-22-14z"))
                .child(path().class("kart__stripe").attr("d", "M60 72h112"))
                .child(path().class("kart__glass").attr("d", "M150 70c14 0 28 3 40 9")),
        )
        .child(
            g().class("kart__body kart__body--1")
                .child(path().class("kart__cage").attr("d", "M74 64l16-34h34l10 34"))
                .child(path().class("kart__paint").attr("d", "M26 62h134l30 16-2 16H30z"))
                .child(path().class("kart__stripe").attr("d", "M40 74h130")),
        )
        .child(
            g().class("kart__body kart__body--2")
                .child(path().class("kart__paint").attr("d", "M24 92l6-18 42-12h66l70 20-6 10z"))
                .child(path().class("kart__stripe").attr("d", "M70 74l120 14"))
                .child(path().class("kart__glass").attr("d", "M146 66l36 10")),
        )
        .child(dot("96", "84", "7").class("kart__number"))
        // Les roues : arrière, avant.
        .children([0, 1, 2].map(|w| {
            let class: &'static str = ["kart__wheels--0", "kart__wheels--1", "kart__wheels--2"][w];
            g().class("kart__wheels")
                .class(class)
                .child(wheel("58", "98", 22.0, "kart__wheel--rear"))
                .child(wheel("170", "102", 18.0, "kart__wheel--front"))
        }))
}
