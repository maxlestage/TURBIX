//! Ce qui ne se traduit pas : les ancres des sections, les couleurs, les pilotes, les
//! valeurs des statistiques et les caractéristiques des pièces du garage.

/// Les ancres des sections du menu, dans l'ordre de `Texts::nav`.
pub const SECTIONS: [&str; 6] = ["access", "gameplay", "tracks", "garage", "modes", "roadmap"];

/// Le dépôt du projet.
pub const REPOSITORY: &str = "https://github.com/maxlestage/TURBIX";

/// L'auteur du site.
pub const AUTHOR: &str = "Maxime Nathan Lestage";

/// Les chiffres du concept : valeur et préfixe (dans l'ordre de `Texts::stats`).
pub const STATS: [(u32, &str); 4] = [(12, ""), (8, ""), (12, ""), (12, "")];

/// Les icônes des cartes de gameplay.
pub const GAMEPLAY_ICONS: [&str; 10] = [
    "pedal", "steer", "drift", "bolt", "jump", "gauge", "key", "box", "flag", "refresh",
];

/// Les identifiants des objets (classes CSS des animations).
pub const ITEMS: [&str; 4] = ["missile", "lightning", "shield", "turbo"];

/// Les identifiants des univers (décors dessinés en CSS) et leur emoji.
pub const TRACKS: [(&str, &str); 8] = [
    ("tropical", "🏝️"),
    ("future", "🌆"),
    ("forest", "🌳"),
    ("snow", "🏔️"),
    ("desert", "🏜️"),
    ("fantasy", "🏰"),
    ("industrial", "🏭"),
    ("sky", "🎈"),
];

/// Les pilotes : nom, couleur du casque, couleur de la visière, emblème.
pub const CREW: [(&str, &str, &str, &str); 8] = [
    ("Blaze", "#ff3d3d", "#ffd23f", "🔥"),
    ("Nova", "#7b5cff", "#4de8ff", "🚀"),
    ("Rivet", "#ff9f1c", "#2b2d42", "🔧"),
    ("Kumo", "#4de8ff", "#ffffff", "☁️"),
    ("Pepper", "#ff4f9a", "#ffd23f", "🌶️"),
    ("Volta", "#c6ff3d", "#1b1446", "⚡"),
    ("Moss", "#3dff9a", "#1b1446", "🍃"),
    ("Ziggy", "#ffd23f", "#ff2e88", "🎧"),
];

/// Les peintures du garage, dans l'ordre de `Texts::garage_colors`.
pub const COLORS: [&str; 6] = [
    "#ff3d3d", "#ff8a1f", "#ffd23f", "#3dff9a", "#2fb8ff", "#9b5cff",
];

/// Ce que chaque choix du garage ajoute aux statistiques (vitesse, accélération,
/// maniabilité, poids), sur une base de 50.
pub const WHEEL_STATS: [[i32; 4]; 3] = [[5, 5, 5, 0], [-5, 10, 15, 10], [10, 0, 5, -5]];
pub const BODY_STATS: [[i32; 4]; 3] = [[20, 0, -5, 5], [-5, 15, 10, 15], [10, 10, 5, 0]];
pub const SPOILER_STATS: [[i32; 4]; 3] = [[0, 0, 0, -5], [5, 0, 10, 0], [10, -5, 15, 5]];

/// Les statistiques d'un kart, entre 5 et 100.
pub fn kart_stats(wheels: usize, body: usize, spoiler: usize) -> [i32; 4] {
    let mut stats = [50; 4];
    for table in [
        WHEEL_STATS[wheels],
        BODY_STATS[body],
        SPOILER_STATS[spoiler],
    ] {
        for (stat, delta) in stats.iter_mut().zip(table) {
            *stat += delta;
        }
    }
    stats.map(|s| s.clamp(5, 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_stay_in_range() {
        for w in 0..3 {
            for b in 0..3 {
                for s in 0..3 {
                    for stat in kart_stats(w, b, s) {
                        assert!((5..=100).contains(&stat));
                    }
                }
            }
        }
    }
}
