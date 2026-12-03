<div align="center">

<img src="public/assets/og-image.png" alt="TURBIX — Race. Drift. Dominate." width="100%"/>

# 🏎️🔥 TURBIX

**Race. Drift. Dominate.**

Le site de présentation de TURBIX, le jeu de karting arcade 3D pour iOS et Android,
entièrement jouable à une seule main.
Écrit **uniquement en Rust** avec [Paquets](https://github.com/maxlestage/Paquets),
en 2D, avec énormément d'animations. Français · English · Español.

[Site sur Heroku](https://turbix-4c794125346e.herokuapp.com/) ·
[Site sur GitHub Pages](https://maxlestage.github.io/TURBIX/)

</div>

---

## Ce qu'il y a sur le site

| | |
|---|---|
| 🚦 **Introduction** | feux de départ 3‑2‑1‑GO!, puis le rideau se lève (une fois par visite) |
| ♿ **Accessibilité** | profil de pilotage de référence (main gauche, assistance complète, accélération automatique), pilotage à un pouce, inversion des commandes, assistance à la conduite, accessibilité visuelle, cognitive et audio |
| 🎮 **Manette interactive** | un îlot WebAssembly : un téléphone en paysage, la manette sous un seul pouce ; main gauche ou droite, inversion, accélération auto, taille des boutons, niveau d'assistance, et le kart réagit à chaque bouton |
| 🌅 **Héros** | coucher de soleil rétro, étoiles, nuages, collines en parallaxe, kart qui roule avec flammes et fumée |
| 🏁 **Course 3D en direct** | une course de cinq karts en WebGL 2 (Rust/WebAssembly) sur l'un des 50 grands circuits (de 450 m à plus d'un kilomètre, avec côtes, descentes et sol vallonné), avec les décors de son monde tout le long de la piste et son monument géant à l'horizon (volcan, château, pyramides, gratte-ciel, cupcake géant…) : passage secret sous une colline (tunnel éclairé, portail caché), pont en dos d'âne au-dessus d'une rivière, tribune, panneaux de virage à chevrons, guirlandes de fanions, karts qui se cabrent dans les côtes, dérapages, étincelles, boîtes « ? » arc-en-ciel, plaques turbo ; un appui déclenche un turbo |
| 🦊 **50 pilotes** | 50 personnages cartoon originaux (45 espèces : renarde, robot, licorne, pieuvre, yéti…), aux grands yeux expressifs (iris cerclé, paupières, cils, reflets) et au sourire dessiné, sur des karts à la peinture laquée, chacun avec sa fiche (catégorie, statistiques, kart préféré, circuit fétiche) et sa vue 3D qu'on fait tourner au doigt |
| 🛁 **50 karts** | 10 formes délirantes × 5 (classique, fusée, baignoire, banane, basket, hot-dog, théière, requin, buggy, soucoupe), roues et décorations variées, statistiques, vue 3D |
| 🧨 **Objets** | quatre objets animés et les huit familles d'objets, lisibles sans le son |
| 🗺️ **50 circuits dans 10 mondes** | îles tropicales, villes futuristes, forêts enchantées, montagnes enneigées, déserts, mondes fantastiques, zones industrielles, circuits aériens, royaume des bonbons, volcans ; chaque tracé est unique, long et sinueux, fait de virages arrondis, d'épingles et de lignes droites (mini-carte animée, longueur, difficulté) et cache son passage secret nommé, avec le raccourci et le pont dessinés sur la mini-carte ; « Essayer en 3D » y lance la course |
| 🏆 **Modes, progression, innovations** | Grand Prix, Multijoueur, Contre-la-montre, Arène, Défis, Salons privés ; boutique cosmétique sans pay-to-win ; dix fonctionnalités originales |
| 🛠️ **Fiche technique et objectifs V1** | iPhone/iPad et Android, paysage, Unity 6 (proposition actuelle), C#, 8 circuits, 8 personnages, 12 karts, 12 objets |
| 🗺️ **Feuille de route et principes** | les six phases, du prototype aux stores, et les dix principes non négociables |
| ❓ **FAQ** | huit questions, dont le jeu à une main et l'inversion des commandes |
| 📲 **PWA** | installable sur l'écran d'accueil, utilisable hors ligne, une icône et un manifeste par langue |
| 🦶 **Pied de page complet** | marque, boutiques, statut, installation, 5 colonnes de liens, plateformes, langue, mentions légales, confidentialité, plan du site |

**Mobile first** : chaque règle CSS vise d'abord un écran de 320 px ; aucun défilement
horizontal, vérifié de 320 à 1 280 px. Les animations respectent
`prefers-reduced-motion`.

## Le modèle 3D du kart (glTF)

Le site affiche les 50 karts cartoon modélisés en Rust (`src/toon.rs`). Facultatif :
un **modèle 3D professionnel** au format **GLB** déposé dans `public/models/kart.glb`
remplace automatiquement la carrosserie dans le héros, les vitrines, la
prévisualisation des commandes et la course. Rien d'autre à changer.

| | |
|---|---|
| Format | **GLB** (glTF 2.0 binaire), textures intégrées, matières PBR métal/rugosité |
| Poids conseillé | 5 Mo maximum (10 Mo au plus), moins de 150 000 triangles, textures ≤ 2048 px |
| Roues | les nœuds ou matières dont le nom contient `wheel`, `tire`, `roue`, `pneu`, `rim` ou `jante` tournent ; celles de l'avant braquent |
| Peinture | appliquée aux pièces dont le nom contient `paint`, `body`, `carrosserie`, `livery` ou `fairing` |
| Orientation | automatique (mis à 1,85 m, posé au sol, l'avant vers l'avant) ; s'il est à l'envers, ajoutez `public/models/kart.json` contenant `{"yaw": 180}` |
| Droits | le modèle doit être original et autorisé pour un usage commercial (acheté ou commandé) |

Depuis un téléphone : sur github.com, ouvrez le dépôt, branche `dev`, dossier
`public/models` → **Add file → Upload files** → `kart.glb` → **Commit**. La CI vérifie,
fusionne dans `master` et déploie.

Le lecteur glTF est écrit en Rust (`src/gltf.rs`) et testé sans navigateur.

## Comment c'est fait

| Partie | Où |
|---|---|
| Serveur, pages, export statique | `src/server/` (une `paquets::App`, pages rendues par Active) |
| Textes en trois langues | `src/i18n.rs` (une traduction oubliée ne compile pas) |
| Îlots (pilotes, karts, circuits, manette) | `src/islands.rs` (rendus par le serveur, hydratés dans le navigateur) |
| Les 50 pilotes, 50 karts, 50 circuits | `src/roster.rs` (données, statistiques, tracés, passages secrets, ponts) |
| Pilotes et karts 3D cartoon | `src/toon.rs` (générés en Rust, aucun fichier 3D) |
| Animations, scènes 3D et course | `src/client/` (Rust compilé en WebAssembly) |
| Vignettes des vitrines | `public/assets/roster/` (rendues depuis la scène 3D) |
| Icônes, logo, kart SVG | `src/icons.rs` |
| Styles et animations CSS | `public/site.css` |
| Logo, icônes PWA, image Open Graph | `public/assets/` |

Routes : `/` (redirige vers la langue du navigateur), `/{fr,en,es}/`,
`/{lang}/legal/`, `/{lang}/privacy/`, `/sitemap.xml`, `/robots.txt`,
`/manifest.webmanifest`, `/sw.js`.

## Tout faire depuis un téléphone

Il n'y a besoin d'aucun ordinateur : tout se règle sur github.com et heroku.com, depuis
le navigateur du téléphone (ou l'application GitHub).

### 1. Fusion automatique dans `master`

Rien à faire. Chaque push lance la [CI](.github/workflows/ci.yml) (formatage, clippy
serveur et navigateur, tests, WebAssembly, export statique). Quand tout est vert, la
branche est **fusionnée automatiquement dans `master`** (sauf les branches `wip/...`),
puis GitHub Pages et Heroku sont déployés.

### 2. GitHub Pages

Une seule fois : **Settings → Pages → Build and deployment → Source : GitHub Actions**.
Le workflow [`pages.yml`](.github/workflows/pages.yml) publie ensuite chaque version de
`master` sur <https://maxlestage.github.io/TURBIX/>. Pour le relancer à la main :
**Actions → Deploy to GitHub Pages → Run workflow**.

### 3. Heroku (buildpack `emk/rust`)

L'application Heroku `turbix` existe déjà, sur la pile `heroku-26` avec le buildpack
[`emk/rust`](https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust).
Pour que chaque fusion la redéploie :

1. Heroku → avatar → **Account settings** → **API Key** → **Reveal**, copiez la clé ;
2. GitHub → **Settings → Secrets and variables → Actions → New repository secret** :
   nom `HEROKU_API_KEY`, valeur la clé.

C'est tout. Le workflow [`heroku.yml`](.github/workflows/heroku.yml) passe par l'API
Platform de Heroku (pas de ligne de commande), copie les dépendances dans l'archive
(`cargo vendor`) et laisse Heroku construire avec [`RustConfig`](RustConfig),
[`heroku-build.sh`](heroku-build.sh) et [`Procfile`](Procfile). Variables facultatives :
`HEROKU_APP_NAME` (`turbix` par défaut), `HEROKU_REGION` (`eu` par défaut).

Sans GitHub Actions : Heroku → `turbix` → **Deploy** → **GitHub** → choisir ce dépôt →
**Enable Automatic Deploys** sur `master`.

### Dépôts privés (facultatif)

Si un jour des dépôts de Paquets deviennent privés, ajoutez le secret `REPOS_TOKEN`
(un jeton GitHub en lecture seule sur ces dépôts) : la CI, Pages et Heroku l'utilisent
tout seuls.

## Développer

```sh
# 1. Le paquet du navigateur (animations, course, garage) → pkg/
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --profile wasm-release
wasm-bindgen --target web --no-typescript --out-dir pkg \
  target/wasm32-unknown-unknown/wasm-release/turbix.wasm

# 2. Le serveur, sur http://localhost:3000 ($PORT sur Heroku)
cargo run --release

# 3. L'export statique (ce que publie GitHub Pages)
BASE_PATH=/TURBIX cargo run --release -- export dist

# Vérifications
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --lib --target wasm32-unknown-unknown -- -D warnings
cargo test
```

`wasm-bindgen-cli` doit avoir la version de `wasm-bindgen` de `Cargo.lock` (`0.2.130`).

---

## English

The TURBIX showcase website, written **only in Rust** with Paquets: server-rendered
pages in French, English and Spanish, 50 original cartoon racers, 50 karts and 50
tracks across 10 worlds, all in 3D (WebGL 2 from Rust/WebAssembly), a live 3D race,
dozens of CSS animations, an installable offline PWA and a complete footer. Mobile
first, with no horizontal scrolling. Every green push is merged into `master`, then
deployed to GitHub Pages (enable *Settings → Pages → Source: GitHub Actions* once) and
to Heroku with the `emk/rust` buildpack (add the `HEROKU_API_KEY` secret once).

## Español

El sitio de presentación de TURBIX, escrito **solo en Rust** con Paquets: páginas en
francés, inglés y español, 50 pilotos cartoon originales, 50 karts y 50 circuitos en
10 mundos, todo en 3D (WebGL 2 desde Rust/WebAssembly), una carrera 3D en directo, decenas de animaciones CSS, una PWA instalable que funciona sin conexión y
un pie de página completo. Pensado primero para el móvil, sin desplazamiento
horizontal. Cada push en verde se fusiona en `master` y se despliega en GitHub Pages
(activa una vez *Settings → Pages → Source: GitHub Actions*) y en Heroku con el
buildpack `emk/rust` (añade una vez el secreto `HEROKU_API_KEY`).

## Licence

© 2026 Maxime Nathan Lestage. Tous droits réservés.
