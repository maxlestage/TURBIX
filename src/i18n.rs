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
    pub pillars: [Card; 3],
    pub stats: [&'static str; 4],

    pub access_label: &'static str,
    pub access_title: &'static str,
    pub access_lead: &'static str,
    pub profile_title: &'static str,
    pub profile_badge: &'static str,
    pub profile_sub: &'static str,
    pub profile: [Card; 7],
    pub onehand_title: &'static str,
    pub onehand: [&'static str; 7],
    pub onehand_note: &'static str,
    pub invert_title: &'static str,
    pub invert_badge: &'static str,
    pub invert: [&'static str; 7],
    pub assist_title: &'static str,
    pub assist: [&'static str; 9],
    pub assist_goal: &'static str,
    pub senses_title: &'static str,
    pub senses: [&'static str; 9],
    pub tested: &'static str,

    pub ctl_title: &'static str,
    pub ctl_lead: &'static str,
    pub ctl_hand: &'static str,
    pub ctl_hands: [&'static str; 2],
    pub ctl_invert: &'static str,
    pub ctl_auto: &'static str,
    pub ctl_yes_no: [&'static str; 2],
    pub ctl_size: &'static str,
    pub ctl_sizes: [&'static str; 3],
    pub ctl_assist: &'static str,
    pub ctl_assists: [&'static str; 3],
    /// Gauche, droite, drift, objet, turbo, frein, accélérer.
    pub ctl_buttons: [&'static str; 7],
    pub ctl_preset: &'static str,
    pub ctl_status: [&'static str; 2],

    pub gameplay_label: &'static str,
    pub gameplay_title: &'static str,
    pub gameplay_lead: &'static str,
    pub gameplay: [Card; 10],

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
    pub families_title: &'static str,
    pub families: [&'static str; 8],
    pub items_note: &'static str,

    pub tracks_label: &'static str,
    pub tracks_title: &'static str,
    pub tracks_lead: &'static str,
    pub tracks: [Card; 8],
    pub tracks_features: [&'static str; 7],

    pub crew_label: &'static str,
    pub crew_title: &'static str,
    pub crew_lead: &'static str,
    /// Rôle et texte de chaque pilote (les noms ne se traduisent pas).
    pub crew: [Card; 8],
    pub crew_features: [&'static str; 5],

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
    pub garage_fair: &'static str,
    pub garage_random: &'static str,

    pub modes_label: &'static str,
    pub modes_title: &'static str,
    pub modes_lead: &'static str,
    pub modes: [Card; 6],
    pub modes_note: &'static str,

    pub prog_label: &'static str,
    pub prog_title: &'static str,
    pub prog_lead: &'static str,
    pub prog: [Card; 8],
    pub prog_level: &'static str,
    pub prog_shop: &'static str,

    pub ideas_label: &'static str,
    pub ideas_title: &'static str,
    pub ideas_lead: &'static str,
    pub ideas: [Card; 10],

    pub art_label: &'static str,
    pub art_title: &'static str,
    pub art_lead: &'static str,
    pub art: [Card; 9],

    pub tech_label: &'static str,
    pub tech_title: &'static str,
    pub tech_lead: &'static str,
    pub tech: [Card; 10],
    pub v1_title: &'static str,
    pub v1: [Card; 9],
    pub v1_note: &'static str,

    pub road_label: &'static str,
    pub road_title: &'static str,
    pub road_lead: &'static str,
    pub road: [Card; 6],
    pub road_phase: &'static str,

    pub rules_label: &'static str,
    pub rules_title: &'static str,
    pub rules: [&'static str; 10],

    pub vision_label: &'static str,
    pub vision_title: &'static str,
    pub vision_text: &'static str,

    pub faq_label: &'static str,
    pub faq_title: &'static str,
    pub faq: [Card; 8],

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
    pub footer_access: &'static str,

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
    meta_title: "TURBIX — Race. Drift. Dominate. | Karting arcade 3D accessible sur mobile",
    meta_description: "TURBIX, le karting arcade 3D pour iOS et Android, jouable entièrement à une seule main : accélération automatique, commandes inversables, assistance de conduite, 8 univers, 6 modes et jusqu’à 12 joueurs en ligne.",
    skip: "Aller au contenu",
    lang_aria: "Choisir la langue",
    menu: "Menu",
    close: "Fermer",
    nav: [
        "Accessibilité",
        "Gameplay",
        "Circuits",
        "Garage",
        "Modes",
        "Feuille de route",
    ],
    loader: "Préparation de la grille",

    hero_eyebrow: "Karting arcade 3D · iOS & Android · Jouable à une main",
    hero_lead: "Des courses spectaculaires, colorées et accessibles à toutes et à tous. Dérapez, déclenchez vos turbos, lancez vos objets… même avec un seul pouce.",
    hero_cta: "Découvrir l’accessibilité",
    hero_cta2: "Voir les circuits",
    soon_on: "Bientôt sur",
    scroll: "Défiler",
    marquee: [
        "Race",
        "Drift",
        "Dominate",
        "Une seule main",
        "Commandes inversables",
        "Accélération auto",
        "12 joueurs en ligne",
        "100 % original",
    ],

    concept_label: "Vision",
    concept_title: "Le karting arcade, accessible au plus grand nombre.",
    concept_lead: "Courses rapides, circuits fantastiques, personnages attachants, objets bonus, dérapages et compétitions multijoueurs.",
    concept_text: [
        "TURBIX ajoute une ambition : rendre le karting accessible aux personnes hémiplégiques et aux joueurs ayant des difficultés motrices. Chaque joueur adapte le jeu à ses capacités physiques.",
        "Personnages, karts, circuits, objets et univers : tout est original.",
    ],
    pillars: [
        (
            "Le plaisir de jouer",
            "Facile à prendre en main, difficile à maîtriser.",
        ),
        (
            "La personnalisation",
            "Personnages, karts, commandes et aides à la conduite.",
        ),
        (
            "L’accessibilité",
            "Le jeu s’adapte à chaque joueur, et non l’inverse.",
        ),
    ],
    stats: [
        "joueurs par course en ligne",
        "circuits en V1",
        "karts à collectionner",
        "objets à déclencher",
    ],

    access_label: "Accessibilité",
    access_title: "Pensé dès le départ pour jouer à une seule main.",
    access_lead: "L’accessibilité n’est pas un réglage secondaire : elle est intégrée au moteur de jeu et à chaque interface. Aucun joueur ne doit être obligé d’utiliser deux mains.",
    profile_title: "Profil de pilotage de référence",
    profile_badge: "Configuration validée",
    profile_sub: "Main gauche uniquement · pilotage avec le pouce gauche",
    profile: [
        ("Nombre de mains", "Une seule"),
        ("Main de pilotage", "Gauche"),
        ("Assistance", "Complète"),
        ("Accélération", "Automatique"),
        ("Direction", "Assistée"),
        ("Inversion des commandes", "Disponible"),
        ("Personnalisation", "Complète"),
    ],
    onehand_title: "Tout avec un seul pouce",
    onehand: [
        "Tourner à gauche et à droite",
        "Déclencher un drift",
        "Utiliser un objet",
        "Activer un turbo",
        "Freiner si nécessaire",
        "Corriger sa trajectoire",
        "Reprendre le contrôle après un incident",
    ],
    onehand_note: "L’accélération automatique évite de maintenir un bouton en permanence.",
    invert_title: "Inversion du sens des commandes",
    invert_badge: "Fonctionnalité obligatoire",
    invert: [
        "Inverser les directions gauche et droite",
        "Échanger les zones tactiles",
        "Modifier le sens des commandes de drift",
        "Déplacer chaque bouton indépendamment",
        "Disposition main gauche ou main droite",
        "Taille et espacement des boutons",
        "Plusieurs configurations enregistrées",
    ],
    assist_title: "Assistance à la conduite",
    assist: [
        "Correction automatique de trajectoire",
        "Assistance dans les virages",
        "Aide au drift",
        "Aide aux sauts et aux réceptions",
        "Récupération après une collision",
        "Limitation des sorties de piste",
        "Assistance adaptative",
        "Sensibilité de direction réglable",
        "Moins d’actions répétitives",
    ],
    assist_goal: "Aider sans retirer le plaisir de conduire : le joueur garde le contrôle de ses décisions et de ses trajectoires.",
    senses_title: "Vue, attention et audio",
    senses: [
        "Textes et boutons agrandissables",
        "Contrastes renforcés",
        "Interface simplifiée",
        "Moins d’animations et d’effets lumineux",
        "Vibrations réglables",
        "Volumes indépendants",
        "Signaux visuels à la place des sons",
        "Moins de sollicitations simultanées",
        "Pause et reprise en solo",
    ],
    tested: "Chaque réglage sera testé avec des personnes présentant différents niveaux de limitations motrices.",

    ctl_title: "Essayez la disposition des commandes",
    ctl_lead: "Prévisualisation interactive : choisissez votre main, inversez, agrandissez, puis touchez les boutons.",
    ctl_hand: "Main de pilotage",
    ctl_hands: ["Gauche", "Droite"],
    ctl_invert: "Inverser gauche / droite",
    ctl_auto: "Accélération automatique",
    ctl_yes_no: ["Oui", "Non"],
    ctl_size: "Taille des boutons",
    ctl_sizes: ["Normale", "Grande", "Très grande"],
    ctl_assist: "Assistance",
    ctl_assists: ["Classique", "Partielle", "Complète"],
    ctl_buttons: [
        "Gauche",
        "Droite",
        "Drift",
        "Objet",
        "Turbo",
        "Frein",
        "Accélérer",
    ],
    ctl_preset: "Profil de référence",
    ctl_status: ["Tout est au pouce gauche", "Tout est au pouce droit"],

    gameplay_label: "Gameplay",
    gameplay_title: "Facile à prendre en main, difficile à maîtriser.",
    gameplay_lead: "Un gameplay immédiatement accessible, avec assez de profondeur pour progresser longtemps. Plusieurs niveaux d’assistance, de la conduite classique à la conduite fortement assistée.",
    gameplay: [
        (
            "Accélération au choix",
            "Automatique ou manuelle, selon vos préférences.",
        ),
        ("Direction", "Gauche et droite, sensibilité réglable."),
        (
            "Dérapages et drift",
            "Tenez le dérapage, chargez, relâchez !",
        ),
        ("Turbo", "Des accélérations temporaires bien senties."),
        (
            "Sauts et réceptions",
            "Décollez des tremplins et atterrissez en beauté.",
        ),
        ("Trajectoires", "Virages serrés et lignes optimisées."),
        (
            "Obstacles et raccourcis",
            "Évitez les pièges, trouvez les passages.",
        ),
        (
            "Objets bonus",
            "Ramassez-les et utilisez-les au bon moment.",
        ),
        ("Dépassements", "Gérez votre placement sur la piste."),
        (
            "Récupération automatique",
            "Une sortie de piste ? Vous repartez aussitôt.",
        ),
    ],

    race_label: "En piste",
    race_title: "Prenez le départ… dès maintenant.",
    race_lead: "Une course miniature, animée en Rust et WebAssembly, directement dans votre navigateur.",
    race_hint: "Touchez la piste pour déclencher un turbo !",
    race_lap: "Tour",
    race_boost: "TURBO !",

    items_label: "Objets",
    items_title: "Des objets qui bouleversent la course.",
    items_lead: "Chaque objet est identifiable d’un coup d’œil, même sans le son.",
    items: [
        (
            "Projectile",
            "Attaque",
            "Verrouille un adversaire et l’envoie dans le décor.",
        ),
        (
            "Ralentissement",
            "Perturbation",
            "Freine tous vos concurrents pendant quelques secondes.",
        ),
        (
            "Bouclier",
            "Défense",
            "Une bulle d’énergie qui absorbe une attaque.",
        ),
        (
            "Turbo",
            "Bonus",
            "Une accélération fulgurante, idéale pour couper un virage.",
        ),
    ],
    families_title: "Familles d’objets",
    families: [
        "Projectiles",
        "Boucliers défensifs",
        "Accélérations temporaires",
        "Pièges sur la piste",
        "Ralentissements",
        "Protections contre les attaques",
        "Bonus de récupération",
        "Perturbations visuelles ou de trajectoire",
    ],
    items_note: "Formes, couleurs et animations distinctes : aucune information ne passe uniquement par le son.",

    tracks_label: "Circuits",
    tracks_title: "Huit univers originaux.",
    tracks_lead: "Des circuits amusants, lisibles et adaptés à la conduite assistée.",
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
            "Forêts enchantées",
            "Arbres géants, lucioles et sentiers secrets.",
        ),
        (
            "Montagnes enneigées",
            "Virages verglacés, avalanches et tempêtes de neige.",
        ),
        ("Déserts", "Dunes, tempêtes de sable et temples oubliés."),
        (
            "Mondes fantastiques",
            "Châteaux flottants, champignons géants et portails.",
        ),
        (
            "Zones industrielles",
            "Engrenages, tapis roulants et presses en mouvement.",
        ),
        ("Circuits aériens", "Pistes suspendues entre les nuages."),
    ],
    tracks_features: [
        "Raccourcis",
        "Obstacles mobiles",
        "Passages secrets",
        "Éléments destructibles",
        "Parcours qui changent",
        "Événements dynamiques",
        "Météo variable",
    ],

    crew_label: "Pilotes",
    crew_title: "Des personnages originaux et attachants.",
    crew_lead: "Chacun avec son identité visuelle, sa personnalité, ses expressions et ses célébrations de victoire.",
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
            "Chargé à bloc, toujours prêt pour un turbo.",
        ),
        ("La gardienne", "Connaît chaque raccourci entre les arbres."),
        ("Le DJ", "Pilote en rythme, toujours dans le tempo."),
    ],
    crew_features: [
        "Animations propres",
        "Expressions faciales",
        "Tenues personnalisables",
        "Célébrations de victoire",
        "Effets visuels uniques",
    ],

    garage_label: "Garage",
    garage_title: "Votre kart, vos règles.",
    garage_lead: "Carrosseries, roues et pneus, ailerons, peintures, effets de turbo et accessoires. Essayez dès maintenant !",
    garage_parts: [
        "Peinture",
        "Roues",
        "Carrosserie",
        "Aileron",
        "Effet de turbo",
    ],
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
        "Différentes carrosseries",
        "Roues et pneus",
        "Ailerons",
        "Peintures et couleurs",
        "Effets de turbo",
        "Accessoires cosmétiques",
    ],
    garage_fair: "Des performances équilibrées : un achat ne donne jamais d’avantage injuste.",
    garage_random: "Au hasard",

    modes_label: "Modes de jeu",
    modes_title: "Six façons de jouer.",
    modes_lead: "Seul, entre amis ou contre le monde entier.",
    modes: [
        (
            "Grand Prix",
            "Plusieurs courses successives pour remporter un championnat.",
        ),
        (
            "Multijoueur",
            "Des courses en ligne contre d’autres joueurs.",
        ),
        (
            "Contre-la-montre",
            "Battez vos records personnels et ceux des autres.",
        ),
        ("Arène", "Des affrontements dans des espaces fermés."),
        ("Défis", "Missions, objectifs et récompenses."),
        ("Salons privés", "Créez des parties avec vos amis."),
    ],
    modes_note: "Matchmaking, synchronisation et gestion des déconnexions. En ligne, les aides à la conduite n’excluent ni ne pénalisent personne.",

    prog_label: "Progression",
    prog_title: "Chaque course vous fait avancer.",
    prog_lead: "Débloquez, gagnez, grimpez au classement et personnalisez votre garage.",
    prog: [
        ("Personnages", "Débloquez de nouveaux pilotes."),
        ("Karts", "Agrandissez votre collection."),
        ("Circuits", "Ouvrez de nouvelles pistes."),
        ("Récompenses", "Gagnez des bonus à chaque course."),
        (
            "Missions quotidiennes",
            "De nouveaux objectifs chaque jour.",
        ),
        ("Événements", "Des rendez-vous à ne pas manquer."),
        ("Classement", "Mesurez-vous aux meilleurs."),
        ("Garage", "Personnalisez votre espace."),
    ],
    prog_level: "Niveau",
    prog_shop: "Une boutique centrée sur le cosmétique, sans aucun mécanisme pay-to-win.",

    ideas_label: "Innovations",
    ideas_title: "Ce qui rend TURBIX unique.",
    ideas_lead: "Des fonctionnalités originales pour se distinguer des autres jeux de karting.",
    ideas: [
        (
            "Circuits évolutifs",
            "Les parcours changent pendant la course.",
        ),
        (
            "Météo dynamique",
            "Pluie, neige, vent et conditions variables.",
        ),
        (
            "Karts transformables",
            "Certains véhicules changent de forme selon le terrain.",
        ),
        (
            "Assistance intelligente",
            "Les aides s’adaptent aux difficultés du joueur.",
        ),
        (
            "Commandes adaptatives",
            "L’interface peut se simplifier automatiquement.",
        ),
        (
            "Replays intelligents",
            "Retrouvez les meilleurs moments d’une course.",
        ),
        ("Courses en équipe", "Coopérez avec d’autres joueurs."),
        (
            "Créateur de circuits",
            "Concevez et partagez vos propres parcours.",
        ),
        ("Événements interactifs", "Le décor influence la course."),
        (
            "Profils partageables",
            "Sauvegardez et retrouvez vos réglages d’accessibilité.",
        ),
    ],

    art_label: "Direction artistique",
    art_title: "La qualité d’un vrai jeu mobile commercial.",
    art_lead: "Un style cartoon haut de gamme, des environnements détaillés et des effets spectaculaires.",
    art: [
        ("Modèles 3D détaillés", "Personnages, karts et décors."),
        ("Éclairage dynamique", "Adapté à chaque appareil."),
        ("Particules", "Étincelles, fumée, traînées et flammes."),
        ("Animations fluides", "Expressives et pleines de rebond."),
        ("Textures optimisées", "Belles et légères."),
        ("Effets de vitesse", "On sent chaque turbo."),
        ("Caméra dynamique", "Toujours au cœur de l’action."),
        ("Interface animée", "Moderne et faite pour le mobile."),
        ("Musiques originales", "Et des effets sonores immersifs."),
    ],

    tech_label: "Fiche technique",
    tech_title: "TURBIX en un coup d’œil.",
    tech_lead: "Un jeu exclusivement mobile, optimisé pour différents niveaux de puissance et toutes les tailles d’écran.",
    tech: [
        ("iOS", "iPhone et iPad"),
        ("Android", "Smartphones et tablettes"),
        ("Genre", "Karting arcade"),
        ("Vue", "3D en temps réel"),
        ("Orientation", "Paysage"),
        ("Moteur", "Unity 6 (proposition actuelle)"),
        ("Gameplay", "C#, architecture modulaire"),
        ("Multijoueur", "En ligne, jusqu’à 12 joueurs"),
        ("Hors ligne", "Dans les modes compatibles"),
        ("Modèle", "Gratuit, boutique cosmétique"),
    ],
    v1_title: "Objectifs de la première version",
    v1: [
        ("Circuits", "8"),
        ("Personnages", "8"),
        ("Karts", "12"),
        ("Objets", "12"),
        ("Modes de jeu", "6"),
        ("Joueurs en ligne", "Jusqu’à 12"),
        ("Plateformes", "iOS et Android"),
        ("Vue", "3D"),
        ("Orientation", "Paysage"),
    ],
    v1_note: "Objectifs de départ, pas encore définitivement validés.",

    road_label: "Feuille de route",
    road_title: "Du prototype aux stores.",
    road_lead: "Six phases, l’accessibilité en tête.",
    road: [
        (
            "Prototype jouable",
            "Un kart, un circuit, les commandes tactiles et la conduite à une main.",
        ),
        (
            "Accessibilité complète",
            "Accélération automatique, assistance complète, inversion des commandes, personnalisation et tests utilisateurs.",
        ),
        ("Gameplay", "Drift, turbo, objets, collisions, sauts et IA."),
        (
            "Contenu",
            "Personnages, karts, circuits, garage et progression.",
        ),
        (
            "Multijoueur",
            "Matchmaking, salons privés et courses en ligne.",
        ),
        (
            "Production",
            "Optimisation, tests, équilibrage et publication sur les stores.",
        ),
    ],
    road_phase: "Phase",

    rules_label: "Engagements",
    rules_title: "Les principes non négociables.",
    rules: [
        "Exclusivement sur iOS et Android",
        "Un jeu en 3D",
        "Une identité et des contenus 100 % originaux",
        "L’accessibilité intégrée dès le début",
        "Le pilotage à une seule main entièrement pris en charge",
        "Des commandes inversables",
        "L’accélération automatique disponible",
        "Une assistance à la conduite configurable",
        "Personne n’est obligé d’utiliser deux mains",
        "Amusant et compétitif pour tous",
    ],

    vision_label: "Objectif",
    vision_title: "Une vraie franchise mobile de karting.",
    vision_text: "Une ambition commerciale, une identité artistique forte et une accessibilité pensée dès la conception : TURBIX doit rester amusant et compétitif pour tout le monde.",

    faq_label: "FAQ",
    faq_title: "Questions fréquentes.",
    faq: [
        (
            "Peut-on vraiment jouer à une seule main ?",
            "Oui. Toutes les actions essentielles se font avec un seul pouce, et l’accélération peut être automatique.",
        ),
        (
            "Peut-on inverser les commandes ?",
            "Oui, c’est une fonctionnalité obligatoire : directions, zones tactiles, drift, position et taille de chaque bouton.",
        ),
        (
            "Les aides pénalisent-elles en ligne ?",
            "Non. Les aides à la conduite n’excluent ni ne pénalisent automatiquement personne.",
        ),
        (
            "Sur quelles plateformes ?",
            "Uniquement sur mobile : iPhone et iPad, smartphones et tablettes Android.",
        ),
        (
            "Le jeu sera-t-il gratuit ?",
            "Oui, avec une boutique centrée sur le cosmétique et sans pay-to-win.",
        ),
        (
            "Peut-on jouer entre amis ?",
            "Oui : jusqu’à 12 joueurs en ligne, avec des salons privés.",
        ),
        (
            "Peut-on jouer hors ligne ?",
            "Oui, dans les modes compatibles, et la progression est sauvegardée.",
        ),
        (
            "Ce site fonctionne-t-il hors ligne ?",
            "Oui ! C’est une application web installable (PWA), disponible même sans réseau.",
        ),
    ],

    cta_title: "Prêt pour le départ ?",
    cta_text: "Les moteurs chauffent. Installez le site et soyez parmi les premiers à prendre la piste, avec une main ou deux.",

    footer_tagline: "Le karting arcade mobile qui se joue à une main ou à deux.",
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
    footer_access: "Jouable à une main",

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
            "Le nom TURBIX, son logo, ses personnages, ses circuits et l’ensemble des contenus de ce site sont originaux et protégés. Toute reproduction sans autorisation est interdite.",
        ),
        (
            "Marques",
            "App Store, iPhone et iPad sont des marques d’Apple Inc. Google Play et Android sont des marques de Google LLC. Unity est une marque de Unity Technologies.",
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
    nf_text: "Pas de panique : la récupération automatique vous ramène sur la piste.",
    nf_home: "Retour au stand",
};

pub const EN: Texts = Texts {
    meta_title: "TURBIX — Race. Drift. Dominate. | Accessible 3D arcade karting on mobile",
    meta_description: "TURBIX, the 3D arcade kart racer for iOS and Android, fully playable with one hand: automatic acceleration, reversible controls, driving assistance, 8 worlds, 6 modes and up to 12 players online.",
    skip: "Skip to content",
    lang_aria: "Choose a language",
    menu: "Menu",
    close: "Close",
    nav: [
        "Accessibility",
        "Gameplay",
        "Tracks",
        "Garage",
        "Modes",
        "Roadmap",
    ],
    loader: "Lining up the grid",

    hero_eyebrow: "3D arcade karting · iOS & Android · One-hand play",
    hero_lead: "Spectacular, colorful races that everyone can enjoy. Drift, fire your turbos, throw your items… even with a single thumb.",
    hero_cta: "Discover accessibility",
    hero_cta2: "See the tracks",
    soon_on: "Coming soon on",
    scroll: "Scroll",
    marquee: [
        "Race",
        "Drift",
        "Dominate",
        "One hand",
        "Reversible controls",
        "Auto acceleration",
        "12 players online",
        "100% original",
    ],

    concept_label: "Vision",
    concept_title: "Arcade karting, for as many people as possible.",
    concept_lead: "Fast races, fantastic tracks, lovable characters, item boxes, drifts and multiplayer competitions.",
    concept_text: [
        "TURBIX adds one more ambition: making karting accessible to people with hemiplegia and to players with motor difficulties. Every player adapts the game to their own physical abilities.",
        "Characters, karts, tracks, items and worlds: everything is original.",
    ],
    pillars: [
        ("The joy of playing", "Easy to pick up, hard to master."),
        (
            "Customization",
            "Characters, karts, controls and driving aids.",
        ),
        (
            "Accessibility",
            "The game adapts to each player, not the other way around.",
        ),
    ],
    stats: [
        "players per online race",
        "tracks in V1",
        "karts to collect",
        "items to fire",
    ],

    access_label: "Accessibility",
    access_title: "Designed from day one to be played with one hand.",
    access_lead: "Accessibility is not a minor setting: it is built into the game engine and into every screen. No player should ever have to use two hands.",
    profile_title: "Reference driving profile",
    profile_badge: "Validated setup",
    profile_sub: "Left hand only · driving with the left thumb",
    profile: [
        ("Hands", "One"),
        ("Driving hand", "Left"),
        ("Assistance", "Full"),
        ("Acceleration", "Automatic"),
        ("Steering", "Assisted"),
        ("Reversed controls", "Available"),
        ("Customization", "Full"),
    ],
    onehand_title: "Everything with one thumb",
    onehand: [
        "Steer left and right",
        "Start a drift",
        "Use an item",
        "Fire a turbo",
        "Brake when needed",
        "Correct your line",
        "Regain control after an incident",
    ],
    onehand_note: "Automatic acceleration means you never have to hold a button down.",
    invert_title: "Reversible controls",
    invert_badge: "Mandatory feature",
    invert: [
        "Swap left and right steering",
        "Swap the touch zones",
        "Change the drift direction",
        "Move every button on its own",
        "Left-hand or right-hand layout",
        "Button size and spacing",
        "Several saved setups",
    ],
    assist_title: "Driving assistance",
    assist: [
        "Automatic line correction",
        "Cornering assistance",
        "Drift assistance",
        "Jump and landing assistance",
        "Recovery after a collision",
        "Fewer off-track moments",
        "Adaptive assistance",
        "Adjustable steering sensitivity",
        "Fewer repetitive actions",
    ],
    assist_goal: "Help without taking away the joy of driving: players stay in control of their decisions and their racing lines.",
    senses_title: "Sight, focus and audio",
    senses: [
        "Larger text and buttons",
        "Higher contrast",
        "Simplified interface",
        "Fewer animations and light effects",
        "Adjustable vibrations",
        "Independent volumes",
        "Visual cues instead of sounds",
        "Fewer simultaneous demands",
        "Pause and resume in solo modes",
    ],
    tested: "Every setting will be tested with people with different levels of motor limitations.",

    ctl_title: "Try the control layout",
    ctl_lead: "Interactive preview: pick your hand, reverse, enlarge, then tap the buttons.",
    ctl_hand: "Driving hand",
    ctl_hands: ["Left", "Right"],
    ctl_invert: "Swap left / right",
    ctl_auto: "Automatic acceleration",
    ctl_yes_no: ["Yes", "No"],
    ctl_size: "Button size",
    ctl_sizes: ["Normal", "Large", "Extra large"],
    ctl_assist: "Assistance",
    ctl_assists: ["Classic", "Partial", "Full"],
    ctl_buttons: [
        "Left",
        "Right",
        "Drift",
        "Item",
        "Turbo",
        "Brake",
        "Accelerate",
    ],
    ctl_preset: "Reference profile",
    ctl_status: [
        "Everything under the left thumb",
        "Everything under the right thumb",
    ],

    gameplay_label: "Gameplay",
    gameplay_title: "Easy to pick up, hard to master.",
    gameplay_lead: "Instantly accessible gameplay with enough depth to keep improving. Several assistance levels, from classic driving to heavily assisted driving.",
    gameplay: [
        (
            "Your choice of throttle",
            "Automatic or manual, as you prefer.",
        ),
        ("Steering", "Left and right, with adjustable sensitivity."),
        ("Drifts", "Hold the drift, charge it, let go!"),
        ("Turbo", "Temporary bursts of speed you can feel."),
        (
            "Jumps and landings",
            "Take off from ramps and land in style.",
        ),
        ("Racing lines", "Tight corners and optimized lines."),
        (
            "Obstacles and shortcuts",
            "Dodge the traps, find the paths.",
        ),
        ("Item boxes", "Grab them and use them at the right time."),
        ("Overtaking", "Manage your position on the track."),
        (
            "Automatic recovery",
            "Off the track? You are back in a moment.",
        ),
    ],

    race_label: "On track",
    race_title: "Take the start… right now.",
    race_lead: "A tiny race, animated with Rust and WebAssembly, right in your browser.",
    race_hint: "Tap the track to fire a turbo!",
    race_lap: "Lap",
    race_boost: "TURBO!",

    items_label: "Items",
    items_title: "Items that turn the race upside down.",
    items_lead: "Every item can be recognized at a glance, even without sound.",
    items: [
        (
            "Projectile",
            "Attack",
            "Locks onto a rival and sends them off the road.",
        ),
        (
            "Slowdown",
            "Disruption",
            "Slows down all your opponents for a few seconds.",
        ),
        (
            "Shield",
            "Defense",
            "An energy bubble that absorbs one attack.",
        ),
        (
            "Turbo",
            "Boost",
            "A blazing burst of speed, perfect to cut a corner.",
        ),
    ],
    families_title: "Item families",
    families: [
        "Projectiles",
        "Defensive shields",
        "Temporary boosts",
        "Track traps",
        "Slowdowns",
        "Protection from attacks",
        "Recovery bonuses",
        "Visual or steering disruptions",
    ],
    items_note: "Distinct shapes, colors and animations: no information is conveyed by sound alone.",

    tracks_label: "Tracks",
    tracks_title: "Eight original worlds.",
    tracks_lead: "Fun, readable tracks that work with assisted driving.",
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
            "Enchanted forests",
            "Giant trees, fireflies and secret trails.",
        ),
        ("Snowy mountains", "Icy turns, avalanches and snowstorms."),
        ("Deserts", "Dunes, sandstorms and forgotten temples."),
        (
            "Fantasy worlds",
            "Floating castles, giant mushrooms and portals.",
        ),
        (
            "Industrial zones",
            "Gears, conveyor belts and moving presses.",
        ),
        ("Sky tracks", "Roads suspended among the clouds."),
    ],
    tracks_features: [
        "Shortcuts",
        "Moving obstacles",
        "Secret passages",
        "Destructible objects",
        "Changing layouts",
        "Dynamic events",
        "Changing weather",
    ],

    crew_label: "Racers",
    crew_title: "Original, lovable characters.",
    crew_lead: "Each with their own look, personality, facial expressions and victory celebrations.",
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
            "Fully charged, always ready for a turbo.",
        ),
        (
            "The forest keeper",
            "Knows every shortcut between the trees.",
        ),
        ("The DJ", "Drives to the beat, always in tempo."),
    ],
    crew_features: [
        "Their own animations",
        "Facial expressions",
        "Customizable outfits",
        "Victory celebrations",
        "Unique visual effects",
    ],

    garage_label: "Garage",
    garage_title: "Your kart, your rules.",
    garage_lead: "Bodies, wheels and tires, spoilers, paints, turbo effects and accessories. Try it right now!",
    garage_parts: ["Paint", "Wheels", "Body", "Spoiler", "Turbo effect"],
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
        "Different bodies",
        "Wheels and tires",
        "Spoilers",
        "Paints and colors",
        "Turbo effects",
        "Cosmetic accessories",
    ],
    garage_fair: "Balanced performance: a purchase never gives an unfair advantage.",
    garage_random: "Random",

    modes_label: "Game modes",
    modes_title: "Six ways to play.",
    modes_lead: "Solo, with friends or against the whole world.",
    modes: [
        (
            "Grand Prix",
            "Several races in a row to win a championship.",
        ),
        ("Multiplayer", "Online races against other players."),
        (
            "Time trial",
            "Beat your personal records and everyone else’s.",
        ),
        ("Arena", "Battles in closed spaces."),
        ("Challenges", "Missions, objectives and rewards."),
        ("Private lobbies", "Set up races with your friends."),
    ],
    modes_note: "Matchmaking, race sync and disconnection handling. Online, driving aids never exclude or penalize anyone.",

    prog_label: "Progress",
    prog_title: "Every race moves you forward.",
    prog_lead: "Unlock, earn, climb the leaderboards and customize your garage.",
    prog: [
        ("Characters", "Unlock new racers."),
        ("Karts", "Grow your collection."),
        ("Tracks", "Open new circuits."),
        ("Rewards", "Earn bonuses with every race."),
        ("Daily missions", "New goals every day."),
        ("Events", "Dates you will not want to miss."),
        ("Leaderboards", "Measure yourself against the best."),
        ("Garage", "Make your space your own."),
    ],
    prog_level: "Level",
    prog_shop: "A shop focused on cosmetics, with no pay-to-win mechanics.",

    ideas_label: "Innovations",
    ideas_title: "What makes TURBIX unique.",
    ideas_lead: "Original features that set it apart from other kart racers.",
    ideas: [
        ("Evolving tracks", "Layouts change during the race."),
        (
            "Dynamic weather",
            "Rain, snow, wind and changing conditions.",
        ),
        (
            "Transforming karts",
            "Some vehicles change shape with the terrain.",
        ),
        (
            "Smart assistance",
            "Aids adapt to the player’s difficulties.",
        ),
        ("Adaptive controls", "The interface can simplify itself."),
        ("Smart replays", "Relive the best moments of a race."),
        ("Team races", "Cooperate with other players."),
        ("Track creator", "Design and share your own tracks."),
        ("Interactive events", "The scenery affects the race."),
        (
            "Shareable profiles",
            "Save and restore your accessibility settings.",
        ),
    ],

    art_label: "Art direction",
    art_title: "The quality of a real commercial mobile game.",
    art_lead: "A premium cartoon style, detailed environments and spectacular effects.",
    art: [
        ("Detailed 3D models", "Characters, karts and scenery."),
        ("Dynamic lighting", "Tuned for each device."),
        ("Particles", "Sparks, smoke, trails and flames."),
        ("Smooth animations", "Expressive and full of bounce."),
        ("Optimized textures", "Beautiful and light."),
        ("Speed effects", "You feel every turbo."),
        ("Dynamic camera", "Always in the action."),
        ("Animated interface", "Modern and made for mobile."),
        ("Original music", "And immersive sound effects."),
    ],

    tech_label: "Fact sheet",
    tech_title: "TURBIX at a glance.",
    tech_lead: "A mobile-only game, optimized for different performance levels and every screen size.",
    tech: [
        ("iOS", "iPhone and iPad"),
        ("Android", "Phones and tablets"),
        ("Genre", "Arcade karting"),
        ("View", "Real-time 3D"),
        ("Orientation", "Landscape"),
        ("Engine", "Unity 6 (current proposal)"),
        ("Gameplay", "C#, modular architecture"),
        ("Multiplayer", "Online, up to 12 players"),
        ("Offline", "In compatible modes"),
        ("Model", "Free, cosmetic shop"),
    ],
    v1_title: "First version goals",
    v1: [
        ("Tracks", "8"),
        ("Characters", "8"),
        ("Karts", "12"),
        ("Items", "12"),
        ("Game modes", "6"),
        ("Online players", "Up to 12"),
        ("Platforms", "iOS and Android"),
        ("View", "3D"),
        ("Orientation", "Landscape"),
    ],
    v1_note: "Starting goals, not final yet.",

    road_label: "Roadmap",
    road_title: "From prototype to the stores.",
    road_lead: "Six phases, with accessibility first.",
    road: [
        (
            "Playable prototype",
            "One kart, one track, touch controls and one-hand driving.",
        ),
        (
            "Full accessibility",
            "Automatic acceleration, full assistance, reversed controls, customization and user testing.",
        ),
        ("Gameplay", "Drift, turbo, items, collisions, jumps and AI."),
        ("Content", "Characters, karts, tracks, garage and progress."),
        (
            "Multiplayer",
            "Matchmaking, private lobbies and online races.",
        ),
        (
            "Production",
            "Optimization, testing, balancing and store release.",
        ),
    ],
    road_phase: "Phase",

    rules_label: "Commitments",
    rules_title: "Non-negotiable principles.",
    rules: [
        "iOS and Android only",
        "A 3D game",
        "A 100% original identity and content",
        "Accessibility built in from the start",
        "One-hand driving fully supported",
        "Reversible controls",
        "Automatic acceleration available",
        "Configurable driving assistance",
        "Nobody has to use two hands",
        "Fun and competitive for everyone",
    ],

    vision_label: "Goal",
    vision_title: "A true mobile karting franchise.",
    vision_text: "Commercial ambition, a strong artistic identity and accessibility built in from the start: TURBIX must stay fun and competitive for everyone.",

    faq_label: "FAQ",
    faq_title: "Frequently asked questions.",
    faq: [
        (
            "Can I really play with one hand?",
            "Yes. Every essential action works with a single thumb, and acceleration can be automatic.",
        ),
        (
            "Can I reverse the controls?",
            "Yes, it is a mandatory feature: steering, touch zones, drift, position and size of each button.",
        ),
        (
            "Do aids hurt me online?",
            "No. Driving aids never automatically exclude or penalize anyone.",
        ),
        (
            "On which platforms?",
            "Mobile only: iPhone and iPad, Android phones and tablets.",
        ),
        (
            "Will the game be free?",
            "Yes, with a shop focused on cosmetics and no pay-to-win.",
        ),
        (
            "Can I play with friends?",
            "Yes: up to 12 players online, with private lobbies.",
        ),
        (
            "Can I play offline?",
            "Yes, in compatible modes, and your progress is saved.",
        ),
        (
            "Does this site work offline?",
            "Yes! It is an installable web app (PWA), available even without a network.",
        ),
    ],

    cta_title: "Ready for the start?",
    cta_text: "Engines are warming up. Install the site and be among the first on the track, with one hand or two.",

    footer_tagline: "The mobile arcade kart racer you can play with one hand or two.",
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
    footer_access: "One-hand play",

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
            "The TURBIX name, its logo, characters, tracks and all the content of this site are original and protected. Any reproduction without permission is forbidden.",
        ),
        (
            "Trademarks",
            "App Store, iPhone and iPad are trademarks of Apple Inc. Google Play and Android are trademarks of Google LLC. Unity is a trademark of Unity Technologies.",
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
    nf_text: "Don’t panic: automatic recovery puts you back on the track.",
    nf_home: "Back to the pits",
};

pub const ES: Texts = Texts {
    meta_title: "TURBIX — Race. Drift. Dominate. | Karting arcade 3D accesible en el móvil",
    meta_description: "TURBIX, el karting arcade 3D para iOS y Android que se juega por completo con una sola mano: aceleración automática, controles invertibles, asistencia a la conducción, 8 mundos, 6 modos y hasta 12 jugadores en línea.",
    skip: "Ir al contenido",
    lang_aria: "Elegir idioma",
    menu: "Menú",
    close: "Cerrar",
    nav: [
        "Accesibilidad",
        "Jugabilidad",
        "Circuitos",
        "Garaje",
        "Modos",
        "Hoja de ruta",
    ],
    loader: "Preparando la parrilla",

    hero_eyebrow: "Karting arcade 3D · iOS y Android · Con una mano",
    hero_lead: "Carreras espectaculares, llenas de color y accesibles para todo el mundo. Derrapa, activa tus turbos, lanza tus objetos… incluso con un solo pulgar.",
    hero_cta: "Descubrir la accesibilidad",
    hero_cta2: "Ver los circuitos",
    soon_on: "Muy pronto en",
    scroll: "Desliza",
    marquee: [
        "Race",
        "Drift",
        "Dominate",
        "Una sola mano",
        "Controles invertibles",
        "Aceleración auto",
        "12 jugadores en línea",
        "100 % original",
    ],

    concept_label: "Visión",
    concept_title: "Karting arcade, accesible para el mayor número.",
    concept_lead: "Carreras rápidas, circuitos fantásticos, personajes entrañables, objetos, derrapes y competiciones multijugador.",
    concept_text: [
        "TURBIX añade una ambición: hacer el karting accesible a las personas con hemiplejia y a quienes tienen dificultades motrices. Cada jugador adapta el juego a sus capacidades físicas.",
        "Personajes, karts, circuitos, objetos y mundos: todo es original.",
    ],
    pillars: [
        (
            "El placer de jugar",
            "Fácil de aprender, difícil de dominar.",
        ),
        (
            "La personalización",
            "Personajes, karts, controles y ayudas a la conducción.",
        ),
        (
            "La accesibilidad",
            "El juego se adapta a cada jugador, y no al revés.",
        ),
    ],
    stats: [
        "jugadores por carrera en línea",
        "circuitos en la V1",
        "karts para coleccionar",
        "objetos para lanzar",
    ],

    access_label: "Accesibilidad",
    access_title: "Pensado desde el principio para jugar con una sola mano.",
    access_lead: "La accesibilidad no es un ajuste secundario: está integrada en el motor del juego y en cada interfaz. Nadie debe estar obligado a usar dos manos.",
    profile_title: "Perfil de conducción de referencia",
    profile_badge: "Configuración validada",
    profile_sub: "Solo mano izquierda · conducción con el pulgar izquierdo",
    profile: [
        ("Número de manos", "Una"),
        ("Mano de conducción", "Izquierda"),
        ("Asistencia", "Completa"),
        ("Aceleración", "Automática"),
        ("Dirección", "Asistida"),
        ("Inversión de controles", "Disponible"),
        ("Personalización", "Completa"),
    ],
    onehand_title: "Todo con un solo pulgar",
    onehand: [
        "Girar a la izquierda y a la derecha",
        "Iniciar un derrape",
        "Usar un objeto",
        "Activar un turbo",
        "Frenar si hace falta",
        "Corregir la trayectoria",
        "Recuperar el control tras un incidente",
    ],
    onehand_note: "La aceleración automática evita mantener un botón pulsado todo el tiempo.",
    invert_title: "Inversión del sentido de los controles",
    invert_badge: "Función obligatoria",
    invert: [
        "Invertir izquierda y derecha",
        "Intercambiar las zonas táctiles",
        "Cambiar el sentido del derrape",
        "Mover cada botón por separado",
        "Disposición para mano izquierda o derecha",
        "Tamaño y separación de los botones",
        "Varias configuraciones guardadas",
    ],
    assist_title: "Asistencia a la conducción",
    assist: [
        "Corrección automática de trayectoria",
        "Asistencia en las curvas",
        "Ayuda al derrape",
        "Ayuda en saltos y aterrizajes",
        "Recuperación tras una colisión",
        "Menos salidas de pista",
        "Asistencia adaptativa",
        "Sensibilidad de dirección ajustable",
        "Menos acciones repetitivas",
    ],
    assist_goal: "Ayudar sin quitar el placer de conducir: el jugador mantiene el control de sus decisiones y trayectorias.",
    senses_title: "Vista, atención y audio",
    senses: [
        "Textos y botones más grandes",
        "Contraste reforzado",
        "Interfaz simplificada",
        "Menos animaciones y efectos luminosos",
        "Vibraciones ajustables",
        "Volúmenes independientes",
        "Señales visuales en lugar de sonidos",
        "Menos estímulos simultáneos",
        "Pausa y reanudación en solitario",
    ],
    tested: "Cada ajuste se probará con personas con distintos niveles de limitaciones motrices.",

    ctl_title: "Prueba la disposición de los controles",
    ctl_lead: "Vista previa interactiva: elige tu mano, invierte, agranda y toca los botones.",
    ctl_hand: "Mano de conducción",
    ctl_hands: ["Izquierda", "Derecha"],
    ctl_invert: "Invertir izquierda / derecha",
    ctl_auto: "Aceleración automática",
    ctl_yes_no: ["Sí", "No"],
    ctl_size: "Tamaño de los botones",
    ctl_sizes: ["Normal", "Grande", "Muy grande"],
    ctl_assist: "Asistencia",
    ctl_assists: ["Clásica", "Parcial", "Completa"],
    ctl_buttons: [
        "Izquierda",
        "Derecha",
        "Derrape",
        "Objeto",
        "Turbo",
        "Freno",
        "Acelerar",
    ],
    ctl_preset: "Perfil de referencia",
    ctl_status: [
        "Todo bajo el pulgar izquierdo",
        "Todo bajo el pulgar derecho",
    ],

    gameplay_label: "Jugabilidad",
    gameplay_title: "Fácil de aprender, difícil de dominar.",
    gameplay_lead: "Una jugabilidad accesible al instante, con la profundidad suficiente para seguir progresando. Varios niveles de asistencia, de la conducción clásica a la muy asistida.",
    gameplay: [
        (
            "Aceleración a elegir",
            "Automática o manual, como prefieras.",
        ),
        (
            "Dirección",
            "Izquierda y derecha, con sensibilidad ajustable.",
        ),
        ("Derrapes", "Mantén el derrape, carga, ¡suelta!"),
        ("Turbo", "Aceleraciones temporales que se sienten."),
        (
            "Saltos y aterrizajes",
            "Despega de las rampas y aterriza con estilo.",
        ),
        ("Trayectorias", "Curvas cerradas y líneas optimizadas."),
        (
            "Obstáculos y atajos",
            "Esquiva las trampas, encuentra los pasos.",
        ),
        ("Objetos", "Recógelos y úsalos en el momento justo."),
        ("Adelantamientos", "Controla tu posición en la pista."),
        (
            "Recuperación automática",
            "¿Fuera de pista? Vuelves enseguida.",
        ),
    ],

    race_label: "En pista",
    race_title: "Toma la salida… ahora mismo.",
    race_lead: "Una carrera en miniatura, animada con Rust y WebAssembly, directamente en tu navegador.",
    race_hint: "¡Toca la pista para activar un turbo!",
    race_lap: "Vuelta",
    race_boost: "¡TURBO!",

    items_label: "Objetos",
    items_title: "Objetos que dan la vuelta a la carrera.",
    items_lead: "Cada objeto se reconoce de un vistazo, incluso sin sonido.",
    items: [
        (
            "Proyectil",
            "Ataque",
            "Fija a un rival y lo saca de la pista.",
        ),
        (
            "Ralentización",
            "Perturbación",
            "Frena a todos tus rivales durante unos segundos.",
        ),
        (
            "Escudo",
            "Defensa",
            "Una burbuja de energía que absorbe un ataque.",
        ),
        (
            "Turbo",
            "Bonus",
            "Una aceleración fulgurante, ideal para recortar una curva.",
        ),
    ],
    families_title: "Familias de objetos",
    families: [
        "Proyectiles",
        "Escudos defensivos",
        "Aceleraciones temporales",
        "Trampas en la pista",
        "Ralentizaciones",
        "Protecciones contra ataques",
        "Bonus de recuperación",
        "Perturbaciones visuales o de trayectoria",
    ],
    items_note: "Formas, colores y animaciones distintas: ninguna información depende solo del sonido.",

    tracks_label: "Circuitos",
    tracks_title: "Ocho mundos originales.",
    tracks_lead: "Circuitos divertidos, legibles y adaptados a la conducción asistida.",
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
            "Bosques encantados",
            "Árboles gigantes, luciérnagas y senderos secretos.",
        ),
        (
            "Montañas nevadas",
            "Curvas heladas, avalanchas y ventiscas.",
        ),
        (
            "Desiertos",
            "Dunas, tormentas de arena y templos olvidados.",
        ),
        (
            "Mundos fantásticos",
            "Castillos flotantes, setas gigantes y portales.",
        ),
        (
            "Zonas industriales",
            "Engranajes, cintas transportadoras y prensas en marcha.",
        ),
        ("Circuitos aéreos", "Pistas suspendidas entre las nubes."),
    ],
    tracks_features: [
        "Atajos",
        "Obstáculos móviles",
        "Pasajes secretos",
        "Elementos destructibles",
        "Recorridos que cambian",
        "Eventos dinámicos",
        "Clima variable",
    ],

    crew_label: "Pilotos",
    crew_title: "Personajes originales y entrañables.",
    crew_lead: "Cada uno con su identidad visual, su personalidad, sus expresiones y sus celebraciones de victoria.",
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
            "Cargado al máximo, siempre listo para un turbo.",
        ),
        ("La guardiana", "Conoce cada atajo entre los árboles."),
        ("El DJ", "Conduce al ritmo, siempre a tempo."),
    ],
    crew_features: [
        "Animaciones propias",
        "Expresiones faciales",
        "Atuendos personalizables",
        "Celebraciones de victoria",
        "Efectos visuales únicos",
    ],

    garage_label: "Garaje",
    garage_title: "Tu kart, tus reglas.",
    garage_lead: "Carrocerías, ruedas y neumáticos, alerones, pinturas, efectos de turbo y accesorios. ¡Pruébalo ahora mismo!",
    garage_parts: ["Pintura", "Ruedas", "Carrocería", "Alerón", "Efecto turbo"],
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
        "Distintas carrocerías",
        "Ruedas y neumáticos",
        "Alerones",
        "Pinturas y colores",
        "Efectos de turbo",
        "Accesorios cosméticos",
    ],
    garage_fair: "Prestaciones equilibradas: una compra nunca da una ventaja injusta.",
    garage_random: "Al azar",

    modes_label: "Modos de juego",
    modes_title: "Seis maneras de jugar.",
    modes_lead: "Solo, con amigos o contra el mundo entero.",
    modes: [
        (
            "Gran Premio",
            "Varias carreras seguidas para ganar un campeonato.",
        ),
        ("Multijugador", "Carreras en línea contra otros jugadores."),
        ("Contrarreloj", "Bate tus récords y los de los demás."),
        ("Arena", "Enfrentamientos en espacios cerrados."),
        ("Desafíos", "Misiones, objetivos y recompensas."),
        ("Salas privadas", "Crea partidas con tus amigos."),
    ],
    modes_note: "Emparejamiento, sincronización y gestión de desconexiones. En línea, las ayudas a la conducción no excluyen ni penalizan a nadie.",

    prog_label: "Progreso",
    prog_title: "Cada carrera te hace avanzar.",
    prog_lead: "Desbloquea, gana, sube en la clasificación y personaliza tu garaje.",
    prog: [
        ("Personajes", "Desbloquea nuevos pilotos."),
        ("Karts", "Amplía tu colección."),
        ("Circuitos", "Abre nuevas pistas."),
        ("Recompensas", "Gana bonus en cada carrera."),
        ("Misiones diarias", "Nuevos objetivos cada día."),
        ("Eventos", "Citas que no te puedes perder."),
        ("Clasificación", "Mídete con los mejores."),
        ("Garaje", "Personaliza tu espacio."),
    ],
    prog_level: "Nivel",
    prog_shop: "Una tienda centrada en lo cosmético, sin ningún mecanismo pay-to-win.",

    ideas_label: "Innovaciones",
    ideas_title: "Lo que hace único a TURBIX.",
    ideas_lead: "Funciones originales para distinguirse de los demás juegos de karts.",
    ideas: [
        (
            "Circuitos evolutivos",
            "Los recorridos cambian durante la carrera.",
        ),
        (
            "Clima dinámico",
            "Lluvia, nieve, viento y condiciones variables.",
        ),
        (
            "Karts transformables",
            "Algunos vehículos cambian de forma según el terreno.",
        ),
        (
            "Asistencia inteligente",
            "Las ayudas se adaptan a las dificultades del jugador.",
        ),
        (
            "Controles adaptativos",
            "La interfaz puede simplificarse sola.",
        ),
        (
            "Repeticiones inteligentes",
            "Revive los mejores momentos de una carrera.",
        ),
        ("Carreras por equipos", "Coopera con otros jugadores."),
        (
            "Editor de circuitos",
            "Diseña y comparte tus propios recorridos.",
        ),
        (
            "Eventos interactivos",
            "El escenario influye en la carrera.",
        ),
        (
            "Perfiles compartibles",
            "Guarda y recupera tus ajustes de accesibilidad.",
        ),
    ],

    art_label: "Dirección artística",
    art_title: "La calidad de un verdadero juego móvil comercial.",
    art_lead: "Un estilo cartoon de alta gama, entornos detallados y efectos espectaculares.",
    art: [
        ("Modelos 3D detallados", "Personajes, karts y escenarios."),
        ("Iluminación dinámica", "Adaptada a cada dispositivo."),
        ("Partículas", "Chispas, humo, estelas y llamas."),
        ("Animaciones fluidas", "Expresivas y con mucho rebote."),
        ("Texturas optimizadas", "Bonitas y ligeras."),
        ("Efectos de velocidad", "Se siente cada turbo."),
        ("Cámara dinámica", "Siempre en plena acción."),
        ("Interfaz animada", "Moderna y hecha para el móvil."),
        ("Música original", "Y efectos de sonido inmersivos."),
    ],

    tech_label: "Ficha técnica",
    tech_title: "TURBIX de un vistazo.",
    tech_lead: "Un juego exclusivamente móvil, optimizado para distintos niveles de potencia y todos los tamaños de pantalla.",
    tech: [
        ("iOS", "iPhone y iPad"),
        ("Android", "Móviles y tabletas"),
        ("Género", "Karting arcade"),
        ("Vista", "3D en tiempo real"),
        ("Orientación", "Horizontal"),
        ("Motor", "Unity 6 (propuesta actual)"),
        ("Jugabilidad", "C#, arquitectura modular"),
        ("Multijugador", "En línea, hasta 12 jugadores"),
        ("Sin conexión", "En los modos compatibles"),
        ("Modelo", "Gratis, tienda cosmética"),
    ],
    v1_title: "Objetivos de la primera versión",
    v1: [
        ("Circuitos", "8"),
        ("Personajes", "8"),
        ("Karts", "12"),
        ("Objetos", "12"),
        ("Modos de juego", "6"),
        ("Jugadores en línea", "Hasta 12"),
        ("Plataformas", "iOS y Android"),
        ("Vista", "3D"),
        ("Orientación", "Horizontal"),
    ],
    v1_note: "Objetivos iniciales, aún no validados definitivamente.",

    road_label: "Hoja de ruta",
    road_title: "Del prototipo a las tiendas.",
    road_lead: "Seis fases, con la accesibilidad primero.",
    road: [
        (
            "Prototipo jugable",
            "Un kart, un circuito, los controles táctiles y la conducción con una mano.",
        ),
        (
            "Accesibilidad completa",
            "Aceleración automática, asistencia completa, inversión de controles, personalización y pruebas con usuarios.",
        ),
        (
            "Jugabilidad",
            "Derrape, turbo, objetos, colisiones, saltos e IA.",
        ),
        (
            "Contenido",
            "Personajes, karts, circuitos, garaje y progreso.",
        ),
        (
            "Multijugador",
            "Emparejamiento, salas privadas y carreras en línea.",
        ),
        (
            "Producción",
            "Optimización, pruebas, equilibrio y publicación en las tiendas.",
        ),
    ],
    road_phase: "Fase",

    rules_label: "Compromisos",
    rules_title: "Los principios innegociables.",
    rules: [
        "Exclusivamente en iOS y Android",
        "Un juego en 3D",
        "Identidad y contenidos 100 % originales",
        "Accesibilidad integrada desde el principio",
        "Conducción con una sola mano totalmente compatible",
        "Controles invertibles",
        "Aceleración automática disponible",
        "Asistencia a la conducción configurable",
        "Nadie está obligado a usar dos manos",
        "Divertido y competitivo para todos",
    ],

    vision_label: "Objetivo",
    vision_title: "Una verdadera franquicia móvil de karting.",
    vision_text: "Ambición comercial, una identidad artística fuerte y una accesibilidad pensada desde el diseño: TURBIX debe seguir siendo divertido y competitivo para todos.",

    faq_label: "FAQ",
    faq_title: "Preguntas frecuentes.",
    faq: [
        (
            "¿De verdad se puede jugar con una mano?",
            "Sí. Todas las acciones esenciales se hacen con un solo pulgar, y la aceleración puede ser automática.",
        ),
        (
            "¿Se pueden invertir los controles?",
            "Sí, es una función obligatoria: dirección, zonas táctiles, derrape, posición y tamaño de cada botón.",
        ),
        (
            "¿Las ayudas penalizan en línea?",
            "No. Las ayudas a la conducción no excluyen ni penalizan automáticamente a nadie.",
        ),
        (
            "¿En qué plataformas?",
            "Solo en móviles: iPhone y iPad, móviles y tabletas Android.",
        ),
        (
            "¿El juego será gratis?",
            "Sí, con una tienda centrada en lo cosmético y sin pay-to-win.",
        ),
        (
            "¿Se puede jugar con amigos?",
            "Sí: hasta 12 jugadores en línea, con salas privadas.",
        ),
        (
            "¿Se puede jugar sin conexión?",
            "Sí, en los modos compatibles, y el progreso se guarda.",
        ),
        (
            "¿Este sitio funciona sin conexión?",
            "¡Sí! Es una aplicación web instalable (PWA), disponible incluso sin red.",
        ),
    ],

    cta_title: "¿Listo para la salida?",
    cta_text: "Los motores se calientan. Instala el sitio y sé de los primeros en salir a la pista, con una mano o con dos.",

    footer_tagline: "El karting arcade para móviles que se juega con una mano o con dos.",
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
    footer_access: "Con una sola mano",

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
            "El nombre TURBIX, su logotipo, sus personajes, sus circuitos y todo el contenido de este sitio son originales y están protegidos. Queda prohibida cualquier reproducción sin autorización.",
        ),
        (
            "Marcas",
            "App Store, iPhone y iPad son marcas de Apple Inc. Google Play y Android son marcas de Google LLC. Unity es una marca de Unity Technologies.",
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
    nf_text: "Tranquilo: la recuperación automática te devuelve a la pista.",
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
