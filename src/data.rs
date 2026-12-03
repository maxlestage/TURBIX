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
pub const TRACKS: [(&str, &str); 10] = [
    ("tropical", "🏝️"),
    ("future", "🌆"),
    ("forest", "🌳"),
    ("snow", "🏔️"),
    ("desert", "🏜️"),
    ("fantasy", "🏰"),
    ("industrial", "🏭"),
    ("sky", "🎈"),
    ("candy", "🍭"),
    ("volcano", "🌋"),
];
