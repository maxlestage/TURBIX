//! Les langues du site (français, anglais, espagnol) : chaque texte, et le format des
//! nombres. La langue d'une page vient de son adresse (`/fr/`, `/en/`, `/es/`).
//!
//! Chaque langue est une constante [`Texts`] : oublier une traduction ne compile pas.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lang {
    Fr,
    En,
    Es,
}

impl Lang {
    /// Dans l'ordre du sélecteur.
    pub const ALL: [Lang; 3] = [Lang::Fr, Lang::En, Lang::Es];

    pub fn code(self) -> &'static str {
        self.pick(["fr", "en", "es"])
    }

    pub fn name(self) -> &'static str {
        self.pick(["Français", "English", "Español"])
    }

    /// La locale Open Graph.
    pub fn locale(self) -> &'static str {
        self.pick(["fr_FR", "en_US", "es_ES"])
    }

    /// La valeur de cette langue dans `[fr, en, es]`.
    pub fn pick<T: Copy>(self, values: [T; 3]) -> T {
        values[match self {
            Lang::Fr => 0,
            Lang::En => 1,
            Lang::Es => 2,
        }]
    }

    /// `fr`, `en` ou `es` exactement.
    pub fn parse(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    /// La langue d'une étiquette comme `fr-CA` ou `ES`.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        Lang::parse(&tag.get(..2)?.to_ascii_lowercase())
    }

    pub fn texts(self) -> &'static Texts {
        self.pick([&FR, &EN, &ES])
    }
}

/// La langue préférée d'un en-tête `Accept-Language`, le français par défaut.
pub fn pick_lang(header: &str) -> Lang {
    let mut ranked: Vec<(Lang, f32)> = header
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.trim().split(";q=");
            let lang = Lang::from_tag(pieces.next()?)?;
            let q = pieces
                .next()
                .and_then(|q| q.trim().parse().ok())
                .unwrap_or(1.0);
            Some((lang, q))
        })
        .filter(|(_, q)| *q > 0.0)
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked.first().map_or(Lang::Fr, |r| r.0)
}

/// Un titre et un texte.
pub type Card = (&'static str, &'static str);

/// Tous les textes d'une langue.
pub struct Texts {
    pub meta_title: &'static str,
    pub meta_description: &'static str,
    pub skip: &'static str,
    pub lang_aria: &'static str,
    pub menu: &'static str,
    pub close: &'static str,
    pub nav: [&'static str; 6],
    pub loader: &'static str,

    pub hero_eyebrow: &'static str,
    pub hero_lead: &'static str,
    pub hero_cta: &'static str,
    pub hero_cta2: &'static str,
    pub soon_on: &'static str,
    pub scroll: &'static str,
    pub marquee: [&'static str; 8],

    pub concept_label: &'static str,
    pub concept_title: &'static str,
    pub concept_lead: &'static str,
    pub concept_text: [&'static str; 2],
    pub stats: [&'static str; 4],

    pub gameplay_label: &'static str,
    pub gameplay_title: &'static str,
    pub gameplay_lead: &'static str,
    pub gameplay: [Card; 8],

    pub race_label: &'static str,
    pub race_title: &'static str,
    pub race_lead: &'static str,
    pub race_hint: &'static str,
    pub race_lap: &'static str,
    pub race_boost: &'static str,

    pub items_label: &'static str,
    pub items_title: &'static str,
    pub items_lead: &'static str,
    /// Nom, type, texte.
    pub items: [(&'static str, &'static str, &'static str); 4],

    pub tracks_label: &'static str,
    pub tracks_title: &'static str,
    pub tracks_lead: &'static str,
    pub tracks: [Card; 8],
    pub tracks_tags: [&'static str; 3],

    pub crew_label: &'static str,
    pub crew_title: &'static str,
    pub crew_lead: &'static str,
    /// Rôle et texte de chaque pilote (les noms ne se traduisent pas).
    pub crew: [Card; 6],

    pub garage_label: &'static str,
    pub garage_title: &'static str,
    pub garage_lead: &'static str,
    pub garage_parts: [&'static str; 5],
    pub garage_wheels: [&'static str; 3],
    pub garage_bodies: [&'static str; 3],
    pub garage_spoilers: [&'static str; 3],
    pub garage_effects: [&'static str; 3],
    pub garage_colors: [&'static str; 6],
    pub garage_stats: [&'static str; 4],
    pub garage_list: [&'static str; 6],
    pub garage_random: &'static str,

    pub modes_label: &'static str,
    pub modes_title: &'static str,
    pub modes_lead: &'static str,
    pub modes: [Card; 6],

    pub prog_label: &'static str,
    pub prog_title: &'static str,
    pub prog_lead: &'static str,
    pub prog: [Card; 7],
    pub prog_level: &'static str,

    pub art_label: &'static str,
    pub art_title: &'static str,
    pub art_lead: &'static str,
    pub art: [Card; 7],

    pub tech_label: &'static str,
    pub tech_title: &'static str,
    pub tech_lead: &'static str,
    pub tech: [Card; 9],

    pub vision_label: &'static str,
    pub vision_title: &'static str,
    pub vision_text: &'static str,

    pub faq_label: &'static str,
    pub faq_title: &'static str,
    pub faq: [Card; 6],

    pub cta_title: &'static str,
    pub cta_text: &'static str,

    pub footer_tagline: &'static str,
    pub footer_cols: [&'static str; 5],
    pub footer_status: &'static str,
    pub footer_status_value: &'static str,
    pub footer_install: &'static str,
    pub footer_install_text: &'static str,
    pub footer_install_ios: &'static str,
    pub footer_lang: &'static str,
    pub footer_top: &'static str,
    pub footer_made: &'static str,
    pub footer_rights: &'static str,
    pub footer_source: &'static str,
    pub footer_sitemap: &'static str,
    pub footer_offline: &'static str,

    pub legal_title: &'static str,
    pub legal_lead: &'static str,
    pub legal: [Card; 5],
    pub privacy_title: &'static str,
    pub privacy_lead: &'static str,
    pub privacy: [Card; 5],
    pub updated: &'static str,

    pub nf_title: &'static str,
    pub nf_text: &'static str,
    pub nf_home: &'static str,
}

pub const FR: Texts = Texts {
    meta_title: "TURBIX — Race. Drift. Dominate. | Karting arcade sur mobile",
    meta_description: "TURBIX, le jeu de karting arcade 3D pour iOS et Android : courses de 2 à 12 joueurs, dérapages, mini-turbos, objets, 8 univers et des karts à personnaliser.",
    skip: "Aller au contenu",
    lang_aria: "Choisir la langue",
    menu: "Menu",
    close: "Fermer",
    nav: [
        "Gameplay",
        "Objets",
        "Circuits",
        "Garage",
        "Modes",
        "Progression",
    ],
    loader: "Préparation de la grille",

    hero_eyebrow: "Karting arcade 3D · iOS & Android",
    hero_lead: "Des courses rapides, drôles et spectaculaires dans des univers hauts en couleur. Dérapez, déclenchez vos mini-turbos, lancez vos objets… et franchissez la ligne en premier !",
    hero_cta: "Découvrir le jeu",
    hero_cta2: "Voir les circuits",
    soon_on: "Bientôt sur",
    scroll: "Défiler",
    marquee: [
        "Race",
        "Drift",
        "Dominate",
        "12 pilotes",
        "Mini-turbos",
        "Raccourcis secrets",
        "8 univers",
        "Figures aériennes",
    ],

    concept_label: "Concept",
    concept_title: "Le karting arcade, pensé pour votre téléphone.",
    concept_lead: "TURBIX propose des courses rapides, amusantes et spectaculaires dans des univers hauts en couleur.",
    concept_text: [
        "Pilotez des karts personnalisables, affrontez vos adversaires et utilisez des objets pour prendre l’avantage pendant la course.",
        "L’objectif est simple : franchir la ligne d’arrivée en première position !",
    ],
    stats: [
        "pilotes par course",
        "univers à explorer",
        "modes de jeu",
        "familles d’objets",
    ],

    gameplay_label: "Gameplay",
    gameplay_title: "Facile à prendre en main, difficile à lâcher.",
    gameplay_lead: "Un gameplay accessible, avec assez de profondeur pour jouer des centaines d’heures.",
    gameplay: [
        (
            "De 2 à 12 joueurs",
            "Des grilles pleines à craquer, des dépassements à chaque virage.",
        ),
        (
            "Accélération et freinage",
            "Des commandes tactiles précises, pensées pour une seule main.",
        ),
        (
            "Dérapages et mini-turbos",
            "Tenez le dérapage, chargez les étincelles, relâchez : turbo !",
        ),
        (
            "Sauts et figures",
            "Décollez des tremplins et enchaînez les figures pour un boost à l’atterrissage.",
        ),
        (
            "Raccourcis secrets",
            "Chaque piste cache des passages que seuls les meilleurs connaissent.",
        ),
        (
            "Objets offensifs et défensifs",
            "Attaquez, protégez-vous, retournez la course au dernier moment.",
        ),
        (
            "Bonus de vitesse",
            "Plaques turbo, aspirations et anneaux de vitesse sur tout le tracé.",
        ),
        (
            "Niveaux de difficulté",
            "De la balade du dimanche au championnat sans pitié.",
        ),
    ],

    race_label: "En piste",
    race_title: "Prenez le départ… dès maintenant.",
    race_lead: "Une course miniature, animée en Rust et WebAssembly, directement dans votre navigateur.",
    race_hint: "Touchez la piste pour déclencher un turbo !",
    race_lap: "Tour",
    race_boost: "TURBO !",

    items_label: "Objets",
    items_title: "Quatre objets. Mille retournements.",
    items_lead: "Ouvrez les boîtes mystère et choisissez le bon moment.",
    items: [
        (
            "Missile",
            "Offensif",
            "Verrouille un adversaire et l’envoie dans le décor.",
        ),
        (
            "Éclair",
            "Offensif",
            "Ralentit tous vos concurrents pendant quelques secondes.",
        ),
        (
            "Bouclier",
            "Défensif",
            "Une bulle d’énergie qui absorbe une attaque.",
        ),
        (
            "Turbo",
            "Bonus",
            "Une accélération fulgurante, idéale pour couper un virage.",
        ),
    ],

    tracks_label: "Circuits",
    tracks_title: "Huit univers, des dizaines de pistes.",
    tracks_lead: "Chaque circuit possède ses propres obstacles, raccourcis et surprises.",
    tracks: [
        (
            "Îles tropicales",
            "Plages, palmiers et tremplins au-dessus du lagon.",
        ),
        (
            "Villes futuristes",
            "Néons, rampes magnétiques et autoroutes suspendues.",
        ),
        (
            "Montagnes enneigées",
            "Virages verglacés, avalanches et pistes de bobsleigh.",
        ),
        ("Déserts", "Dunes, tempêtes de sable et temples oubliés."),
        (
            "Volcans",
            "Coulées de lave, geysers et ponts qui s’effondrent.",
        ),
        (
            "Circuits aquatiques",
            "Courses sous-marines, tunnels de verre et courants.",
        ),
        (
            "Mondes fantastiques",
            "Châteaux flottants, champignons géants et portails.",
        ),
        (
            "Circuits nocturnes",
            "Feux d’artifice, lucioles et virages à l’aveugle.",
        ),
    ],
    tracks_tags: ["Obstacles", "Raccourcis", "Surprises"],

    crew_label: "Pilotes",
    crew_title: "Des personnages originaux et attachants.",
    crew_lead: "Débloquez chaque pilote, chacun avec son style et son caractère.",
    crew: [
        ("La tête brûlée", "Ne freine jamais. Vraiment jamais."),
        (
            "L’astronaute",
            "Revenue de l’espace pour une seule raison : la vitesse.",
        ),
        (
            "Le mécano",
            "Peut réparer un kart avec un trombone et du chewing-gum.",
        ),
        ("Le rêveur", "Pilote dans les nuages… et parfois au-dessus."),
        (
            "La pimentée",
            "Ses dérapages laissent des traces de flammes.",
        ),
        (
            "L’électrique",
            "Chargé à bloc, toujours prêt pour un mini-turbo.",
        ),
    ],

    garage_label: "Garage",
    garage_title: "Votre kart, vos règles.",
    garage_lead: "Collectionnez les karts et modifiez chaque pièce. Essayez dès maintenant !",
    garage_parts: ["Peinture", "Roues", "Carrosserie", "Aileron", "Effet"],
    garage_wheels: ["Classiques", "Tout-terrain", "Néon"],
    garage_bodies: ["Fusée", "Buggy", "Bolide"],
    garage_spoilers: ["Aucun", "Lame", "Double"],
    garage_effects: ["Flammes", "Étincelles", "Arc-en-ciel"],
    garage_colors: [
        "Rouge turbo",
        "Orange lave",
        "Jaune éclair",
        "Vert néon",
        "Bleu lagon",
        "Violet nuit",
    ],
    garage_stats: ["Vitesse", "Accélération", "Maniabilité", "Poids"],
    garage_list: [
        "Débloquez des personnages originaux",
        "Collectionnez différents karts",
        "Modifiez roues, carrosseries et ailerons",
        "Choisissez peintures et couleurs",
        "Débloquez des effets visuels",
        "Améliorez les caractéristiques",
    ],
    garage_random: "Au hasard",

    modes_label: "Modes de jeu",
    modes_title: "Six façons de gagner.",
    modes_lead: "Seul, entre amis ou contre le monde entier.",
    modes: [
        (
            "Grand Prix",
            "Des championnats de plusieurs courses, des points et une coupe à soulever.",
        ),
        ("Course rapide", "Une partie immédiate, sans attendre."),
        (
            "Multijoueur",
            "Affrontez d’autres joueurs en ligne, partout dans le monde.",
        ),
        (
            "Contre-la-montre",
            "Battez vos records et vos fantômes, au centième près.",
        ),
        (
            "Élimination",
            "Le dernier est éliminé régulièrement. Survivez !",
        ),
        (
            "Défis",
            "Des missions et des objectifs spéciaux renouvelés.",
        ),
    ],

    prog_label: "Progression",
    prog_title: "Chaque course vous fait avancer.",
    prog_lead: "Gagnez de l’expérience, débloquez des récompenses et grimpez au classement.",
    prog: [
        ("Expérience et niveaux", "Chaque course rapporte de l’XP."),
        (
            "Récompenses quotidiennes",
            "Revenez chaque jour, gagnez plus.",
        ),
        ("Succès et trophées", "Des dizaines d’exploits à accomplir."),
        (
            "Classements mondiaux",
            "Mesurez-vous aux meilleurs pilotes.",
        ),
        (
            "Saisons thématiques",
            "De nouveaux thèmes et défis à chaque saison.",
        ),
        (
            "Pass de progression",
            "Des paliers de récompenses à débloquer.",
        ),
        (
            "Objets cosmétiques",
            "Peintures, autocollants, traînées : collectionnez-les tous.",
        ),
    ],
    prog_level: "Niveau",

    art_label: "Direction artistique",
    art_title: "Une identité qu’on reconnaît au premier coup d’œil.",
    art_lead: "Un style cartoon moderne, des couleurs vives et beaucoup, beaucoup de mouvement.",
    art: [
        ("3D intégrale", "Circuits, personnages et véhicules."),
        ("Cartoon moderne", "Des formes rondes et expressives."),
        ("Couleurs vives", "Des palettes contrastées et lumineuses."),
        ("Animations fluides", "Chaque mouvement a du rebond."),
        (
            "Particules et vitesse",
            "Étincelles, fumée, traînées et flammes.",
        ),
        ("Interface mobile", "Moderne, claire, faite pour le pouce."),
        ("Identité forte", "Un univers immédiatement reconnaissable."),
    ],

    tech_label: "Fiche technique",
    tech_title: "TURBIX en un coup d’œil.",
    tech_lead: "Un jeu pensé exclusivement pour le mobile.",
    tech: [
        ("Nom", "TURBIX"),
        ("Plateformes", "iOS et Android uniquement"),
        ("iOS", "Application native en Swift"),
        ("Genre", "Karting arcade"),
        ("Moteur", "À déterminer"),
        ("Graphismes", "3D"),
        ("Multijoueur", "En ligne"),
        ("Orientation", "Portrait ou paysage, à définir"),
        ("Modèle économique", "Gratuit avec achats facultatifs"),
    ],

    vision_label: "Objectif",
    vision_title: "Une vraie franchise mobile de karting.",
    vision_text: "Un univers reconnaissable, des personnages attachants, des circuits originaux et un gameplay accessible mais assez profond pour donner envie de jouer des centaines d’heures.",

    faq_label: "FAQ",
    faq_title: "Questions fréquentes.",
    faq: [
        (
            "Quand sortira TURBIX ?",
            "TURBIX est en développement. Installez ce site sur votre écran d’accueil pour suivre son avancée.",
        ),
        (
            "Sur quelles plateformes ?",
            "Uniquement sur mobile : iOS (application native en Swift) et Android.",
        ),
        (
            "Le jeu sera-t-il gratuit ?",
            "Oui. TURBIX sera gratuit, avec des achats facultatifs.",
        ),
        (
            "Peut-on jouer entre amis ?",
            "Oui : de 2 à 12 joueurs, en ligne, avec un mode Multijoueur dédié.",
        ),
        (
            "Faut-il être connecté ?",
            "Le multijoueur se joue en ligne ; d’autres modes, comme le contre-la-montre, sont prévus en solo.",
        ),
        (
            "Ce site fonctionne-t-il hors ligne ?",
            "Oui ! C’est une application web installable (PWA), disponible même sans réseau.",
        ),
    ],

    cta_title: "Prêt pour le départ ?",
    cta_text: "Les moteurs chauffent. Installez le site et soyez parmi les premiers à prendre la piste.",

    footer_tagline: "Le karting arcade mobile qui fait vibrer la piste.",
    footer_cols: ["Le jeu", "Univers", "Modes", "Communauté", "Informations"],
    footer_status: "Statut",
    footer_status_value: "En développement",
    footer_install: "Installer l’application",
    footer_install_text: "Ajoutez TURBIX à votre écran d’accueil : il fonctionne même hors ligne.",
    footer_install_ios: "Sur iPhone : Partager, puis « Sur l’écran d’accueil ».",
    footer_lang: "Langue",
    footer_top: "Haut de page",
    footer_made: "Site écrit en Rust avec Paquets",
    footer_rights: "Tous droits réservés.",
    footer_source: "Code source",
    footer_sitemap: "Plan du site",
    footer_offline: "Disponible hors ligne",

    legal_title: "Mentions légales",
    legal_lead: "Informations sur l’éditeur et l’hébergement de ce site.",
    legal: [
        (
            "Éditeur",
            "Ce site est édité par Maxime Nathan Lestage, créateur de TURBIX.",
        ),
        (
            "Hébergement",
            "Le site est hébergé par Heroku (Salesforce, Inc.) et publié sur GitHub Pages (GitHub, Inc.).",
        ),
        (
            "Propriété intellectuelle",
            "Le nom TURBIX, son logo, ses personnages, ses circuits et l’ensemble des contenus de ce site sont protégés. Toute reproduction sans autorisation est interdite.",
        ),
        (
            "Marques",
            "App Store est une marque d’Apple Inc. Google Play est une marque de Google LLC.",
        ),
        (
            "Contact",
            "Pour toute question, ouvrez une discussion sur le dépôt GitHub de TURBIX.",
        ),
    ],
    privacy_title: "Confidentialité",
    privacy_lead: "Votre vie privée compte : ce site ne collecte rien sur vous.",
    privacy: [
        (
            "Aucune donnée personnelle",
            "Ce site ne demande, ne collecte et ne vend aucune donnée personnelle.",
        ),
        (
            "Aucun traceur",
            "Pas de publicité, pas de mesure d’audience, pas de cookie de suivi.",
        ),
        (
            "Stockage local",
            "Votre navigateur garde le site en cache pour qu’il fonctionne hors ligne, et se souvient que l’introduction a déjà été vue. Rien ne quitte votre appareil.",
        ),
        (
            "Polices",
            "Les polices de caractères sont chargées depuis Google Fonts.",
        ),
        (
            "Vos droits",
            "Comme rien n’est collecté, il n’y a rien à consulter ni à supprimer. Vider le cache de votre navigateur efface tout.",
        ),
    ],
    updated: "Mis à jour le 2 décembre 2026",

    nf_title: "Sortie de piste !",
    nf_text: "Cette page n’existe pas… ou alors c’est un raccourci très, très secret.",
    nf_home: "Retour au stand",
};

pub const EN: Texts = Texts {
    meta_title: "TURBIX — Race. Drift. Dominate. | Arcade kart racing on mobile",
    meta_description: "TURBIX, the 3D arcade kart racer for iOS and Android: 2 to 12 player races, drifts, mini-turbos, items, 8 worlds and karts to customize.",
    skip: "Skip to content",
    lang_aria: "Choose a language",
    menu: "Menu",
    close: "Close",
    nav: ["Gameplay", "Items", "Tracks", "Garage", "Modes", "Progress"],
    loader: "Lining up the grid",

    hero_eyebrow: "3D arcade karting · iOS & Android",
    hero_lead: "Fast, fun and spectacular races in colorful worlds. Drift, fire your mini-turbos, throw your items… and cross the line first!",
    hero_cta: "Discover the game",
    hero_cta2: "See the tracks",
    soon_on: "Coming soon on",
    scroll: "Scroll",
    marquee: [
        "Race",
        "Drift",
        "Dominate",
        "12 racers",
        "Mini-turbos",
        "Secret shortcuts",
        "8 worlds",
        "Air tricks",
    ],

    concept_label: "Concept",
    concept_title: "Arcade karting, built for your phone.",
    concept_lead: "TURBIX delivers fast, fun and spectacular races in colorful worlds.",
    concept_text: [
        "Drive customizable karts, take on your rivals and use items to get the upper hand during the race.",
        "The goal is simple: cross the finish line in first place!",
    ],
    stats: [
        "racers per race",
        "worlds to explore",
        "game modes",
        "item families",
    ],

    gameplay_label: "Gameplay",
    gameplay_title: "Easy to pick up, hard to put down.",
    gameplay_lead: "Accessible gameplay with enough depth to keep you playing for hundreds of hours.",
    gameplay: [
        (
            "2 to 12 players",
            "Packed grids and overtakes at every corner.",
        ),
        (
            "Accelerate and brake",
            "Precise touch controls, designed for one hand.",
        ),
        (
            "Drifts and mini-turbos",
            "Hold the drift, charge the sparks, let go: turbo!",
        ),
        (
            "Jumps and tricks",
            "Take off from ramps and chain tricks for a landing boost.",
        ),
        (
            "Secret shortcuts",
            "Every track hides paths only the best racers know.",
        ),
        (
            "Offensive and defensive items",
            "Attack, protect yourself, turn the race around at the last second.",
        ),
        (
            "Speed boosts",
            "Boost pads, slipstreams and speed rings all along the track.",
        ),
        (
            "Difficulty levels",
            "From a Sunday drive to a ruthless championship.",
        ),
    ],

    race_label: "On track",
    race_title: "Take the start… right now.",
    race_lead: "A tiny race, animated with Rust and WebAssembly, right in your browser.",
    race_hint: "Tap the track to fire a turbo!",
    race_lap: "Lap",
    race_boost: "TURBO!",

    items_label: "Items",
    items_title: "Four items. A thousand comebacks.",
    items_lead: "Open the mystery boxes and pick the right moment.",
    items: [
        (
            "Missile",
            "Offensive",
            "Locks onto a rival and sends them off the road.",
        ),
        (
            "Lightning",
            "Offensive",
            "Slows down all your opponents for a few seconds.",
        ),
        (
            "Shield",
            "Defensive",
            "An energy bubble that absorbs one attack.",
        ),
        (
            "Turbo",
            "Boost",
            "A blazing burst of speed, perfect to cut a corner.",
        ),
    ],

    tracks_label: "Tracks",
    tracks_title: "Eight worlds, dozens of tracks.",
    tracks_lead: "Every track has its own obstacles, shortcuts and surprises.",
    tracks: [
        (
            "Tropical islands",
            "Beaches, palm trees and ramps over the lagoon.",
        ),
        (
            "Futuristic cities",
            "Neon lights, magnetic ramps and floating highways.",
        ),
        (
            "Snowy mountains",
            "Icy turns, avalanches and bobsleigh runs.",
        ),
        ("Deserts", "Dunes, sandstorms and forgotten temples."),
        ("Volcanoes", "Lava flows, geysers and collapsing bridges."),
        (
            "Water tracks",
            "Underwater races, glass tunnels and currents.",
        ),
        (
            "Fantasy worlds",
            "Floating castles, giant mushrooms and portals.",
        ),
        ("Night tracks", "Fireworks, fireflies and blind corners."),
    ],
    tracks_tags: ["Obstacles", "Shortcuts", "Surprises"],

    crew_label: "Racers",
    crew_title: "Original, lovable characters.",
    crew_lead: "Unlock every racer, each with their own style and personality.",
    crew: [
        ("The daredevil", "Never brakes. Never ever."),
        (
            "The astronaut",
            "Back from space for one reason only: speed.",
        ),
        (
            "The mechanic",
            "Can fix a kart with a paperclip and chewing gum.",
        ),
        (
            "The dreamer",
            "Drives in the clouds… and sometimes above them.",
        ),
        ("The spicy one", "Her drifts leave trails of flames."),
        (
            "The electric one",
            "Fully charged, always ready for a mini-turbo.",
        ),
    ],

    garage_label: "Garage",
    garage_title: "Your kart, your rules.",
    garage_lead: "Collect karts and tune every part. Try it right now!",
    garage_parts: ["Paint", "Wheels", "Body", "Spoiler", "Effect"],
    garage_wheels: ["Classic", "Off-road", "Neon"],
    garage_bodies: ["Rocket", "Buggy", "Racer"],
    garage_spoilers: ["None", "Blade", "Double"],
    garage_effects: ["Flames", "Sparks", "Rainbow"],
    garage_colors: [
        "Turbo red",
        "Lava orange",
        "Lightning yellow",
        "Neon green",
        "Lagoon blue",
        "Night purple",
    ],
    garage_stats: ["Speed", "Acceleration", "Handling", "Weight"],
    garage_list: [
        "Unlock original characters",
        "Collect different karts",
        "Change wheels, bodies and spoilers",
        "Pick paints and colors",
        "Unlock visual effects",
        "Upgrade your stats",
    ],
    garage_random: "Random",

    modes_label: "Game modes",
    modes_title: "Six ways to win.",
    modes_lead: "Solo, with friends or against the whole world.",
    modes: [
        (
            "Grand Prix",
            "Multi-race championships, points and a trophy to lift.",
        ),
        ("Quick race", "Jump straight into a race, no waiting."),
        (
            "Multiplayer",
            "Take on other players online, all around the world.",
        ),
        (
            "Time trial",
            "Beat your records and your ghosts, to the hundredth.",
        ),
        (
            "Elimination",
            "The last racer is knocked out regularly. Survive!",
        ),
        (
            "Challenges",
            "Special missions and objectives, refreshed often.",
        ),
    ],

    prog_label: "Progress",
    prog_title: "Every race moves you forward.",
    prog_lead: "Earn experience, unlock rewards and climb the leaderboards.",
    prog: [
        ("Experience and levels", "Every race earns XP."),
        ("Daily rewards", "Come back every day, earn more."),
        (
            "Achievements and trophies",
            "Dozens of feats to accomplish.",
        ),
        ("Global leaderboards", "Measure yourself against the best."),
        ("Themed seasons", "New themes and challenges every season."),
        ("Progression pass", "Reward tiers to unlock."),
        (
            "Cosmetic items",
            "Paints, stickers, trails: collect them all.",
        ),
    ],
    prog_level: "Level",

    art_label: "Art direction",
    art_title: "An identity you recognize at first glance.",
    art_lead: "A modern cartoon style, bright colors and lots and lots of motion.",
    art: [
        ("Full 3D", "Tracks, characters and vehicles."),
        ("Modern cartoon", "Round, expressive shapes."),
        ("Bright colors", "Vivid, high-contrast palettes."),
        ("Smooth animations", "Every move has bounce."),
        ("Particles and speed", "Sparks, smoke, trails and flames."),
        ("Mobile interface", "Modern, clear, made for thumbs."),
        ("Strong identity", "A world you recognize instantly."),
    ],

    tech_label: "Fact sheet",
    tech_title: "TURBIX at a glance.",
    tech_lead: "A game designed exclusively for mobile.",
    tech: [
        ("Name", "TURBIX"),
        ("Platforms", "iOS and Android only"),
        ("iOS", "Native app written in Swift"),
        ("Genre", "Arcade karting"),
        ("Engine", "To be decided"),
        ("Graphics", "3D"),
        ("Multiplayer", "Online"),
        ("Orientation", "Portrait or landscape, to be decided"),
        ("Business model", "Free with optional purchases"),
    ],

    vision_label: "Goal",
    vision_title: "A true mobile karting franchise.",
    vision_text: "A recognizable world, lovable characters, original tracks and gameplay that is accessible yet deep enough to keep you playing for hundreds of hours.",

    faq_label: "FAQ",
    faq_title: "Frequently asked questions.",
    faq: [
        (
            "When will TURBIX come out?",
            "TURBIX is in development. Add this site to your home screen to follow its progress.",
        ),
        (
            "On which platforms?",
            "Mobile only: iOS (native app written in Swift) and Android.",
        ),
        (
            "Will the game be free?",
            "Yes. TURBIX will be free, with optional purchases.",
        ),
        (
            "Can I play with friends?",
            "Yes: 2 to 12 players, online, with a dedicated Multiplayer mode.",
        ),
        (
            "Do I need to be online?",
            "Multiplayer is played online; other modes, such as time trial, are planned for solo play.",
        ),
        (
            "Does this site work offline?",
            "Yes! It is an installable web app (PWA), available even without a network.",
        ),
    ],

    cta_title: "Ready for the start?",
    cta_text: "Engines are warming up. Install the site and be among the first on the track.",

    footer_tagline: "The mobile arcade kart racer that makes the track roar.",
    footer_cols: ["The game", "Worlds", "Modes", "Community", "Information"],
    footer_status: "Status",
    footer_status_value: "In development",
    footer_install: "Install the app",
    footer_install_text: "Add TURBIX to your home screen: it even works offline.",
    footer_install_ios: "On iPhone: Share, then “Add to Home Screen”.",
    footer_lang: "Language",
    footer_top: "Back to top",
    footer_made: "Site written in Rust with Paquets",
    footer_rights: "All rights reserved.",
    footer_source: "Source code",
    footer_sitemap: "Sitemap",
    footer_offline: "Available offline",

    legal_title: "Legal notice",
    legal_lead: "Information about the publisher and the hosting of this site.",
    legal: [
        (
            "Publisher",
            "This site is published by Maxime Nathan Lestage, creator of TURBIX.",
        ),
        (
            "Hosting",
            "The site is hosted by Heroku (Salesforce, Inc.) and published on GitHub Pages (GitHub, Inc.).",
        ),
        (
            "Intellectual property",
            "The TURBIX name, its logo, characters, tracks and all the content of this site are protected. Any reproduction without permission is forbidden.",
        ),
        (
            "Trademarks",
            "App Store is a trademark of Apple Inc. Google Play is a trademark of Google LLC.",
        ),
        (
            "Contact",
            "For any question, open a discussion on the TURBIX GitHub repository.",
        ),
    ],
    privacy_title: "Privacy",
    privacy_lead: "Your privacy matters: this site collects nothing about you.",
    privacy: [
        (
            "No personal data",
            "This site does not ask for, collect or sell any personal data.",
        ),
        ("No trackers", "No ads, no analytics, no tracking cookies."),
        (
            "Local storage",
            "Your browser caches the site so it works offline, and remembers that the intro was already played. Nothing leaves your device.",
        ),
        ("Fonts", "Fonts are loaded from Google Fonts."),
        (
            "Your rights",
            "Since nothing is collected, there is nothing to access or delete. Clearing your browser cache removes everything.",
        ),
    ],
    updated: "Updated December 2, 2026",

    nf_title: "Off the track!",
    nf_text: "This page does not exist… or it is a very, very secret shortcut.",
    nf_home: "Back to the pits",
};

pub const ES: Texts = Texts {
    meta_title: "TURBIX — Race. Drift. Dominate. | Karting arcade en el móvil",
    meta_description: "TURBIX, el juego de karting arcade 3D para iOS y Android: carreras de 2 a 12 jugadores, derrapes, mini-turbos, objetos, 8 mundos y karts personalizables.",
    skip: "Ir al contenido",
    lang_aria: "Elegir idioma",
    menu: "Menú",
    close: "Cerrar",
    nav: [
        "Jugabilidad",
        "Objetos",
        "Circuitos",
        "Garaje",
        "Modos",
        "Progreso",
    ],
    loader: "Preparando la parrilla",

    hero_eyebrow: "Karting arcade 3D · iOS y Android",
    hero_lead: "Carreras rápidas, divertidas y espectaculares en mundos llenos de color. Derrapa, activa tus mini-turbos, lanza tus objetos… ¡y cruza la meta en primer lugar!",
    hero_cta: "Descubrir el juego",
    hero_cta2: "Ver los circuitos",
    soon_on: "Muy pronto en",
    scroll: "Desliza",
    marquee: [
        "Race",
        "Drift",
        "Dominate",
        "12 pilotos",
        "Mini-turbos",
        "Atajos secretos",
        "8 mundos",
        "Acrobacias",
    ],

    concept_label: "Concepto",
    concept_title: "Karting arcade, pensado para tu móvil.",
    concept_lead: "TURBIX ofrece carreras rápidas, divertidas y espectaculares en mundos llenos de color.",
    concept_text: [
        "Conduce karts personalizables, enfréntate a tus rivales y usa objetos para tomar ventaja durante la carrera.",
        "El objetivo es sencillo: ¡cruzar la meta en primera posición!",
    ],
    stats: [
        "pilotos por carrera",
        "mundos por explorar",
        "modos de juego",
        "familias de objetos",
    ],

    gameplay_label: "Jugabilidad",
    gameplay_title: "Fácil de aprender, difícil de soltar.",
    gameplay_lead: "Una jugabilidad accesible, con la profundidad suficiente para jugar cientos de horas.",
    gameplay: [
        (
            "De 2 a 12 jugadores",
            "Parrillas llenas y adelantamientos en cada curva.",
        ),
        (
            "Acelerar y frenar",
            "Controles táctiles precisos, pensados para una sola mano.",
        ),
        (
            "Derrapes y mini-turbos",
            "Mantén el derrape, carga las chispas, suelta: ¡turbo!",
        ),
        (
            "Saltos y acrobacias",
            "Despega de las rampas y encadena acrobacias para un impulso al aterrizar.",
        ),
        (
            "Atajos secretos",
            "Cada pista esconde caminos que solo los mejores conocen.",
        ),
        (
            "Objetos ofensivos y defensivos",
            "Ataca, protégete y da la vuelta a la carrera en el último momento.",
        ),
        (
            "Bonus de velocidad",
            "Placas turbo, rebufos y anillos de velocidad por todo el trazado.",
        ),
        (
            "Niveles de dificultad",
            "Del paseo del domingo al campeonato sin piedad.",
        ),
    ],

    race_label: "En pista",
    race_title: "Toma la salida… ahora mismo.",
    race_lead: "Una carrera en miniatura, animada con Rust y WebAssembly, directamente en tu navegador.",
    race_hint: "¡Toca la pista para activar un turbo!",
    race_lap: "Vuelta",
    race_boost: "¡TURBO!",

    items_label: "Objetos",
    items_title: "Cuatro objetos. Mil remontadas.",
    items_lead: "Abre las cajas misteriosas y elige el momento justo.",
    items: [
        (
            "Misil",
            "Ofensivo",
            "Fija a un rival y lo saca de la pista.",
        ),
        (
            "Rayo",
            "Ofensivo",
            "Ralentiza a todos tus rivales durante unos segundos.",
        ),
        (
            "Escudo",
            "Defensivo",
            "Una burbuja de energía que absorbe un ataque.",
        ),
        (
            "Turbo",
            "Bonus",
            "Una aceleración fulgurante, ideal para recortar una curva.",
        ),
    ],

    tracks_label: "Circuitos",
    tracks_title: "Ocho mundos, decenas de pistas.",
    tracks_lead: "Cada circuito tiene sus propios obstáculos, atajos y sorpresas.",
    tracks: [
        (
            "Islas tropicales",
            "Playas, palmeras y rampas sobre la laguna.",
        ),
        (
            "Ciudades futuristas",
            "Neones, rampas magnéticas y autopistas suspendidas.",
        ),
        (
            "Montañas nevadas",
            "Curvas heladas, avalanchas y pistas de bobsleigh.",
        ),
        (
            "Desiertos",
            "Dunas, tormentas de arena y templos olvidados.",
        ),
        (
            "Volcanes",
            "Ríos de lava, géiseres y puentes que se derrumban.",
        ),
        (
            "Circuitos acuáticos",
            "Carreras submarinas, túneles de cristal y corrientes.",
        ),
        (
            "Mundos fantásticos",
            "Castillos flotantes, setas gigantes y portales.",
        ),
        (
            "Circuitos nocturnos",
            "Fuegos artificiales, luciérnagas y curvas a ciegas.",
        ),
    ],
    tracks_tags: ["Obstáculos", "Atajos", "Sorpresas"],

    crew_label: "Pilotos",
    crew_title: "Personajes originales y entrañables.",
    crew_lead: "Desbloquea a cada piloto, cada uno con su estilo y su carácter.",
    crew: [
        ("La temeraria", "Nunca frena. Nunca jamás."),
        (
            "La astronauta",
            "Volvió del espacio por una sola razón: la velocidad.",
        ),
        ("El mecánico", "Repara un kart con un clip y un chicle."),
        ("El soñador", "Conduce en las nubes… y a veces por encima."),
        ("La picante", "Sus derrapes dejan rastros de llamas."),
        (
            "El eléctrico",
            "Cargado al máximo, siempre listo para un mini-turbo.",
        ),
    ],

    garage_label: "Garaje",
    garage_title: "Tu kart, tus reglas.",
    garage_lead: "Colecciona karts y modifica cada pieza. ¡Pruébalo ahora mismo!",
    garage_parts: ["Pintura", "Ruedas", "Carrocería", "Alerón", "Efecto"],
    garage_wheels: ["Clásicas", "Todoterreno", "Neón"],
    garage_bodies: ["Cohete", "Buggy", "Bólido"],
    garage_spoilers: ["Ninguno", "Hoja", "Doble"],
    garage_effects: ["Llamas", "Chispas", "Arcoíris"],
    garage_colors: [
        "Rojo turbo",
        "Naranja lava",
        "Amarillo rayo",
        "Verde neón",
        "Azul laguna",
        "Violeta noche",
    ],
    garage_stats: ["Velocidad", "Aceleración", "Manejo", "Peso"],
    garage_list: [
        "Desbloquea personajes originales",
        "Colecciona distintos karts",
        "Cambia ruedas, carrocerías y alerones",
        "Elige pinturas y colores",
        "Desbloquea efectos visuales",
        "Mejora las características",
    ],
    garage_random: "Al azar",

    modes_label: "Modos de juego",
    modes_title: "Seis maneras de ganar.",
    modes_lead: "Solo, con amigos o contra el mundo entero.",
    modes: [
        (
            "Gran Premio",
            "Campeonatos de varias carreras, puntos y una copa que levantar.",
        ),
        ("Carrera rápida", "Una partida inmediata, sin esperas."),
        (
            "Multijugador",
            "Enfréntate a otros jugadores en línea, en todo el mundo.",
        ),
        (
            "Contrarreloj",
            "Bate tus récords y tus fantasmas, por centésimas.",
        ),
        (
            "Eliminación",
            "El último queda eliminado regularmente. ¡Sobrevive!",
        ),
        (
            "Desafíos",
            "Misiones y objetivos especiales que se renuevan.",
        ),
    ],

    prog_label: "Progreso",
    prog_title: "Cada carrera te hace avanzar.",
    prog_lead: "Gana experiencia, desbloquea recompensas y sube en la clasificación.",
    prog: [
        ("Experiencia y niveles", "Cada carrera da XP."),
        ("Recompensas diarias", "Vuelve cada día y gana más."),
        ("Logros y trofeos", "Decenas de hazañas por cumplir."),
        (
            "Clasificaciones mundiales",
            "Mídete con los mejores pilotos.",
        ),
        (
            "Temporadas temáticas",
            "Nuevos temas y desafíos en cada temporada.",
        ),
        (
            "Pase de progreso",
            "Niveles de recompensas por desbloquear.",
        ),
        (
            "Objetos cosméticos",
            "Pinturas, pegatinas, estelas: colecciónalos todos.",
        ),
    ],
    prog_level: "Nivel",

    art_label: "Dirección artística",
    art_title: "Una identidad que se reconoce al primer vistazo.",
    art_lead: "Un estilo cartoon moderno, colores vivos y mucho, mucho movimiento.",
    art: [
        ("3D integral", "Circuitos, personajes y vehículos."),
        ("Cartoon moderno", "Formas redondas y expresivas."),
        ("Colores vivos", "Paletas contrastadas y luminosas."),
        ("Animaciones fluidas", "Cada movimiento tiene rebote."),
        ("Partículas y velocidad", "Chispas, humo, estelas y llamas."),
        ("Interfaz móvil", "Moderna, clara, hecha para el pulgar."),
        ("Identidad fuerte", "Un universo reconocible al instante."),
    ],

    tech_label: "Ficha técnica",
    tech_title: "TURBIX de un vistazo.",
    tech_lead: "Un juego pensado exclusivamente para móviles.",
    tech: [
        ("Nombre", "TURBIX"),
        ("Plataformas", "Solo iOS y Android"),
        ("iOS", "Aplicación nativa en Swift"),
        ("Género", "Karting arcade"),
        ("Motor", "Por determinar"),
        ("Gráficos", "3D"),
        ("Multijugador", "En línea"),
        ("Orientación", "Vertical u horizontal, por definir"),
        ("Modelo de negocio", "Gratis con compras opcionales"),
    ],

    vision_label: "Objetivo",
    vision_title: "Una verdadera franquicia móvil de karting.",
    vision_text: "Un universo reconocible, personajes entrañables, circuitos originales y una jugabilidad accesible pero lo bastante profunda como para jugar cientos de horas.",

    faq_label: "FAQ",
    faq_title: "Preguntas frecuentes.",
    faq: [
        (
            "¿Cuándo saldrá TURBIX?",
            "TURBIX está en desarrollo. Instala este sitio en tu pantalla de inicio para seguir su evolución.",
        ),
        (
            "¿En qué plataformas?",
            "Solo en móviles: iOS (aplicación nativa en Swift) y Android.",
        ),
        (
            "¿El juego será gratis?",
            "Sí. TURBIX será gratuito, con compras opcionales.",
        ),
        (
            "¿Se puede jugar con amigos?",
            "Sí: de 2 a 12 jugadores, en línea, con un modo Multijugador dedicado.",
        ),
        (
            "¿Hay que estar conectado?",
            "El multijugador se juega en línea; otros modos, como la contrarreloj, están previstos en solitario.",
        ),
        (
            "¿Este sitio funciona sin conexión?",
            "¡Sí! Es una aplicación web instalable (PWA), disponible incluso sin red.",
        ),
    ],

    cta_title: "¿Listo para la salida?",
    cta_text: "Los motores se calientan. Instala el sitio y sé de los primeros en salir a la pista.",

    footer_tagline: "El karting arcade para móviles que hace vibrar la pista.",
    footer_cols: ["El juego", "Mundos", "Modos", "Comunidad", "Información"],
    footer_status: "Estado",
    footer_status_value: "En desarrollo",
    footer_install: "Instalar la aplicación",
    footer_install_text: "Añade TURBIX a tu pantalla de inicio: funciona incluso sin conexión.",
    footer_install_ios: "En iPhone: Compartir y luego «Añadir a pantalla de inicio».",
    footer_lang: "Idioma",
    footer_top: "Volver arriba",
    footer_made: "Sitio escrito en Rust con Paquets",
    footer_rights: "Todos los derechos reservados.",
    footer_source: "Código fuente",
    footer_sitemap: "Mapa del sitio",
    footer_offline: "Disponible sin conexión",

    legal_title: "Aviso legal",
    legal_lead: "Información sobre el editor y el alojamiento de este sitio.",
    legal: [
        (
            "Editor",
            "Este sitio lo edita Maxime Nathan Lestage, creador de TURBIX.",
        ),
        (
            "Alojamiento",
            "El sitio está alojado en Heroku (Salesforce, Inc.) y publicado en GitHub Pages (GitHub, Inc.).",
        ),
        (
            "Propiedad intelectual",
            "El nombre TURBIX, su logotipo, sus personajes, sus circuitos y todo el contenido de este sitio están protegidos. Queda prohibida cualquier reproducción sin autorización.",
        ),
        (
            "Marcas",
            "App Store es una marca de Apple Inc. Google Play es una marca de Google LLC.",
        ),
        (
            "Contacto",
            "Para cualquier pregunta, abre una conversación en el repositorio GitHub de TURBIX.",
        ),
    ],
    privacy_title: "Privacidad",
    privacy_lead: "Tu privacidad importa: este sitio no recoge nada sobre ti.",
    privacy: [
        (
            "Ningún dato personal",
            "Este sitio no pide, no recoge y no vende ningún dato personal.",
        ),
        (
            "Ningún rastreador",
            "Sin publicidad, sin analítica, sin cookies de seguimiento.",
        ),
        (
            "Almacenamiento local",
            "Tu navegador guarda el sitio en caché para que funcione sin conexión, y recuerda que la introducción ya se vio. Nada sale de tu dispositivo.",
        ),
        (
            "Tipografías",
            "Las tipografías se cargan desde Google Fonts.",
        ),
        (
            "Tus derechos",
            "Como no se recoge nada, no hay nada que consultar ni borrar. Vaciar la caché del navegador lo elimina todo.",
        ),
    ],
    updated: "Actualizado el 2 de diciembre de 2026",

    nf_title: "¡Fuera de pista!",
    nf_text: "Esta página no existe… o es un atajo muy, muy secreto.",
    nf_home: "Volver a boxes",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_preferred_language() {
        assert_eq!(pick_lang("es-ES,es;q=0.9,en;q=0.8"), Lang::Es);
        assert_eq!(pick_lang("en-US,en;q=0.9"), Lang::En);
        assert_eq!(pick_lang("de-DE"), Lang::Fr);
        assert_eq!(pick_lang(""), Lang::Fr);
        assert_eq!(pick_lang("fr;q=0.2,en;q=0.8"), Lang::En);
    }

    #[test]
    fn every_language_has_its_own_code() {
        for lang in Lang::ALL {
            assert_eq!(Lang::parse(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_tag("ES-mx"), Some(Lang::Es));
    }
}
