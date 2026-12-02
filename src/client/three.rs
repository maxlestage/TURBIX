//! Les scènes 3D du site, dessinées avec WebGL 2 par le moteur de Paquets
//! (`paquets::scene`) : le kart du héros sur la piste, le garage façon studio photo
//! qu'on fait tourner au doigt et la prévisualisation des commandes. Chaque scène ne se
//! dessine que lorsqu'elle est à l'écran.

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use paquets::scene::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry};

use super::{all, reduced_motion};
use crate::kart3d::{self, Builder, Look, textures, v};

pub fn init() {
    for canvas in all(".kart3d") {
        match canvas.get_attribute("data-scene").as_deref() {
            Some("garage") => garage(&canvas),
            Some("hero") => hero(&canvas),
            Some("controls") => controls(&canvas),
            _ => {}
        }
    }
}

/// Vrai tant que l'élément est (presque) à l'écran.
pub fn on_screen(el: &Element) -> Rc<Cell<bool>> {
    let flag = Rc::new(Cell::new(true));
    let set = flag.clone();
    let callback = Closure::<dyn Fn(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for entry in entries.iter() {
            if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                set.set(entry.is_intersecting());
            }
        }
    });
    let options = web_sys::IntersectionObserverInit::new();
    options.set_root_margin("120px 0px 120px 0px");
    if let Ok(io) =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
    {
        io.observe(el);
    }
    callback.forget();
    flag
}

pub fn renderer(canvas: &Element) -> Option<Renderer> {
    let mut renderer = Renderer::new(canvas).ok()?;
    renderer.set_pixel_ratio(device_pixel_ratio().min(2.0));
    renderer.tone_mapping = ToneMapping::AcesFilmic;
    renderer.tone_mapping_exposure = 1.0;
    if let Some(parent) = canvas.parent_element() {
        let _ = parent.class_list().add_1("is-3d");
    }
    Some(renderer)
}

/// Un éclairage d'extérieur : le ciel, un soleil chaud qui porte des ombres douces, un
/// contre-jour froid.
pub fn daylight(scene: &mut Scene, sun_at: Vector3, shadow_extent: f32) {
    scene.add(HemisphereLight::new(0xcfe0ff, 0x4a4136, 1.3));
    let sun = scene.add(DirectionalLight::new(0xfff1e0, 3.6));
    scene[sun].position = sun_at;
    scene[sun].cast_shadow = true;
    scene[sun].shadow.map_size = 2048;
    scene[sun].shadow.radius = 2.5;
    scene[sun].shadow.bias = -0.0005;
    scene[sun].shadow.extent = Some(shadow_extent);
    let back = scene.add(DirectionalLight::new(0xb8d0ff, 1.3));
    scene[back].position = Vector3::new(-4.0, 2.5, -3.0);
}

/// L'éclairage d'un studio photo : une grande boîte à lumière au-dessus, deux lumières
/// de découpe sur les côtés.
fn studio(scene: &mut Scene) {
    scene.background = Some(Color::hex(0x0f0f13));
    scene.add(HemisphereLight::new(0xdfe6f5, 0x101014, 0.7));
    // La boîte à lumière principale, au-dessus et devant.
    let key = scene.add(DirectionalLight::new(0xffffff, 3.0));
    scene[key].position = Vector3::new(1.2, 5.0, 2.0);
    scene[key].cast_shadow = true;
    scene[key].shadow.map_size = 2048;
    scene[key].shadow.radius = 5.0;
    scene[key].shadow.bias = -0.0005;
    scene[key].shadow.extent = Some(1.8);
    // Deux bandes lumineuses latérales qui dessinent les reflets de la carrosserie.
    let left = scene.add(DirectionalLight::new(0xffffff, 1.6));
    scene[left].position = Vector3::new(-2.5, 1.2, 3.0);
    let right = scene.add(DirectionalLight::new(0xdbe8ff, 2.0));
    scene[right].position = Vector3::new(2.5, 1.0, -3.0);
    // Des projecteurs serrés : des éclats sur le vernis, le chrome et la visière.
    for (at, power) in [
        (Vector3::new(3.0, 2.5, 2.0), 40.0),
        (Vector3::new(-2.0, 2.8, -2.5), 30.0),
        (Vector3::new(0.5, 3.5, -3.0), 25.0),
    ] {
        let spot = scene.add(SpotLight::aimed(
            0xffffff,
            power,
            0.35,
            0.6,
            Vector3::new(0.0, 0.3, 0.0),
        ));
        scene[spot].position = at;
    }
}

/// Un dôme de ciel (coucher de soleil) de rayon `radius`, avec son soleil bas.
pub fn sky_dome(scene: &mut Scene, radius: f32, sun_dir: Vector3) {
    let tex = textures();
    let mut dome = Builder::new();
    dome.sphere(Vector3::ZERO, radius, v(1.0, 1.0, 1.0), 32);
    let id = scene.add(Mesh::new(
        dome.build(),
        MeshBasicMaterial::new()
            .color(0xffffff)
            .map(tex.sky.clone())
            .side(Side::Back),
    ));
    let _ = id;
    let sun = sun_dir.normalize() * (radius * 0.92);
    let mut disc = Builder::new();
    disc.sphere(sun, radius * 0.035, v(1.0, 1.0, 1.0), 16);
    scene.add(Mesh::new(
        disc.build(),
        MeshBasicMaterial::new().color(0xfff2cc),
    ));
    let mut glow = Builder::new();
    glow.sphere(sun, radius * 0.09, v(1.0, 1.0, 1.0), 16);
    scene.add(Mesh::new(
        glow.build(),
        MeshBasicMaterial::new()
            .color(0xffc070)
            .transparent(true)
            .opacity(0.25),
    ));
}

/// Des arbres réalistes (conifères et feuillus) aux positions données, fusionnés en
/// trois maillages.
pub fn trees(scene: &mut Scene, spots: &[(Vector3, f32, bool)]) -> Vec<ObjectId> {
    let mut ids = Vec::new();
    let tex = textures();
    let mut trunks = Builder::new();
    let mut pines = Builder::new();
    let mut leaves = Builder::new();
    for (k, &(p, size, pine)) in spots.iter().enumerate() {
        let wobble = ((k as f32) * 1.7).sin();
        if pine {
            trunks.tube(p, p + v(0.0, size * 0.35, 0.0), 0.08 * size, 6);
            for layer in 0..4 {
                let y = size * (0.25 + layer as f32 * 0.22);
                let r = size * (0.45 - layer as f32 * 0.09);
                pines.pipe(
                    &[p + v(0.0, y, 0.0), p + v(0.0, y + size * 0.42, 0.0)],
                    &[r, 0.01],
                    10,
                );
            }
        } else {
            trunks.pipe(
                &[p, p + v(0.05 * wobble, size * 0.5, 0.0)],
                &[0.1 * size, 0.07 * size],
                6,
            );
            for (dx, dy, dz, r) in [
                (0.0, 0.75, 0.0, 0.42),
                (0.28, 0.62, 0.12, 0.3),
                (-0.25, 0.66, -0.15, 0.32),
                (0.05, 0.98, 0.1, 0.3),
            ] {
                leaves.sphere(
                    p + v(dx * size, dy * size, dz * size),
                    r * size,
                    v(1.0, 0.9, 1.0),
                    10,
                );
            }
        }
    }
    for (b, material) in [
        (
            trunks,
            MeshStandardMaterial::new().color(0x5a4232).roughness(0.95),
        ),
        (
            pines,
            MeshStandardMaterial::new()
                .color(0x4f7a52)
                .roughness(0.9)
                .map(tex.foliage.clone()),
        ),
        (
            leaves,
            MeshStandardMaterial::new()
                .color(0x6f9a5a)
                .roughness(0.9)
                .map(tex.foliage.clone()),
        ),
    ] {
        if !b.is_empty() {
            let id = scene.add(Mesh::new(b.build(), material));
            scene[id].cast_shadow = true;
            ids.push(id);
        }
    }
    ids
}

/// Un mur de pneus empilés (trois de haut) le long de points donnés.
pub fn tire_wall(scene: &mut Scene, spots: &[Vector3]) -> ObjectId {
    let mut rubber = Builder::new();
    for &p in spots {
        for level in 0..3 {
            let c = p + v(0.0, 0.1 + level as f32 * 0.19, 0.0);
            // Un pneu posé à plat : le profil tourne autour de `y`.
            rubber.pipe(
                &(0..=16)
                    .map(|k| {
                        let a = k as f32 / 16.0 * std::f32::consts::TAU;
                        c + v(a.cos() * 0.24, 0.0, a.sin() * 0.24)
                    })
                    .collect::<Vec<_>>(),
                &[0.09; 17],
                8,
            );
        }
    }
    let id = scene.add(Mesh::new(
        rubber.build(),
        MeshStandardMaterial::new().color(0x1a1a1e).roughness(0.85),
    ));
    scene[id].cast_shadow = true;
    scene[id].receive_shadow = true;
    id
}

/// Des panneaux publicitaires sur pieds, face à la piste, centrés aux points donnés et
/// orientés de `yaw`.
pub fn banners(scene: &mut Scene, spots: &[(Vector3, f32)]) -> Vec<ObjectId> {
    let tex = textures();
    let mut ids = Vec::new();
    for &(p, yaw) in spots {
        let board = scene.add(Group::new());
        scene[board].position = p;
        scene[board].rotation.y = yaw;
        let panel = scene.add_to(
            board,
            Mesh::new(
                BoxGeometry::new(4.0, 0.6, 0.04),
                MeshStandardMaterial::new()
                    .color(0xffffff)
                    .roughness(0.5)
                    .map(tex.banner.clone()),
            ),
        );
        scene[panel].position.y = 0.75;
        scene[panel].cast_shadow = true;
        let mut legs = Builder::new();
        for x in [-1.8f32, 1.8] {
            legs.tube(v(x, 0.0, -0.03), v(x, 0.75, -0.03), 0.025, 6);
        }
        scene.add_to(
            board,
            Mesh::new(
                legs.build(),
                MeshStandardMaterial::new()
                    .color(0x8a8d96)
                    .roughness(0.4)
                    .metalness(0.7),
            ),
        );
        ids.push(board);
    }
    ids
}

fn hex_of(value: &str) -> Option<u32> {
    u32::from_str_radix(value.trim().trim_start_matches('#'), 16).ok()
}

fn attr_usize(el: &Element, name: &str) -> usize {
    el.get_attribute(name)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// Garde la boucle vivante pour toute la durée de la page.
fn keep(looping: AnimationLoop) {
    std::mem::forget(looping);
}

/// Décale la texture d'un maillage (pour faire défiler la route).
pub fn scroll(scene: &mut Scene, id: ObjectId, dx: f32) {
    if let Some(mesh) = scene[id].mesh_mut()
        && let Material::Standard(m) = &mut mesh.material
    {
        if let Some(map) = &mut m.map {
            map.offset.x = (map.offset.x + dx).rem_euclid(1.0);
        }
        if let Some(map) = &mut m.normal_map {
            map.offset.x = (map.offset.x + dx).rem_euclid(1.0);
        }
    }
}

/// Une route droite en asphalte le long de `x`, avec ses vibreurs rouges et blancs et
/// sa ligne blanche ; renvoie ce qui défile (asphalte, puis marquages).
pub fn straight_road(scene: &mut Scene, length: f32, half: f32) -> (ObjectId, Vec<ObjectId>) {
    let tex = textures();
    let repeat = (length / 4.0, half * 2.0 / 4.0);
    let mut road = Builder::new();
    road.cuboid(v(0.0, -0.05, 0.0), v(length / 2.0, 0.05, half), 0.0);
    let asphalt = scene.add(Mesh::new(
        road.build(),
        MeshStandardMaterial::new()
            .color(0xffffff)
            .roughness(0.92)
            .map(tex.asphalt.clone().repeat(repeat.0, repeat.1))
            .normal_map(tex.asphalt_normal.clone().repeat(repeat.0, repeat.1))
            .normal_scale(0.8, 0.8),
    ));
    scene[asphalt].receive_shadow = true;
    let mut marks = Vec::new();
    let segments = (length / 1.2) as i32;
    for i in 0..segments {
        let x = -length / 2.0 + i as f32 * 1.2 + 0.6;
        for z in [-half - 0.35, half + 0.35] {
            let curb = scene.add(Mesh::new(
                BoxGeometry::new(1.2, 0.06, 0.7),
                MeshStandardMaterial::new()
                    .color(if i % 2 == 0 { 0xd8242c } else { 0xf2f2f2 })
                    .roughness(0.6),
            ));
            scene[curb].position.set(x, 0.0, z);
            scene[curb].receive_shadow = true;
            marks.push(curb);
        }
    }
    for i in 0..(length / 6.0) as i32 {
        let line = scene.add(Mesh::new(
            BoxGeometry::new(3.0, 0.004, 0.12),
            MeshStandardMaterial::new().color(0xe8e8e8).roughness(0.7),
        ));
        scene[line]
            .position
            .set(-length / 2.0 + i as f32 * 6.0 + 3.0, 0.002, 0.0);
        marks.push(line);
    }
    // L'herbe au-delà des vibreurs.
    let mut grass = Builder::new();
    grass.cuboid(v(0.0, -0.06, 0.0), v(length / 2.0, 0.05, half + 6.0), 0.0);
    let id = scene.add(Mesh::new(
        grass.build(),
        MeshStandardMaterial::new()
            .color(0xa8c29a)
            .roughness(1.0)
            .map(tex.grass.clone().repeat(length / 3.0, (half + 6.0) / 1.5)),
    ));
    scene[id].receive_shadow = true;
    (asphalt, marks)
}

/// Fait avancer la route de `dx` mètres.
pub fn drive(scene: &mut Scene, asphalt: ObjectId, marks: &[ObjectId], dx: f32, length: f32) {
    scroll(scene, asphalt, dx / 4.0 / (length / 4.0));
    for &m in marks {
        let x = scene[m].position.x - dx;
        scene[m].position.x = if x < -length / 2.0 { x + length } else { x };
    }
}

// ----- Garage ----------------------------------------------------------------------------

/// Le garage : un studio photo, le kart sur un sol brillant ; on le fait tourner au
/// doigt, et il suit les choix de l'îlot (attributs `data-*` et `--paint` de
/// `.garage__stage`).
fn garage(canvas: &HtmlElement) {
    let Some(stage) = canvas.closest(".garage__stage").ok().flatten() else {
        return;
    };
    let Some(mut renderer) = renderer(canvas) else {
        return;
    };
    let mut scene = Scene::new();
    studio(&mut scene);

    // Le sol du studio, brillant, éclairé au centre et perdu dans le noir au loin.
    let floor = scene.add(Mesh::new(
        CylinderGeometry::new(9.0, 9.0, 0.02, 96),
        MeshStandardMaterial::new()
            .color(0xffffff)
            .roughness(0.28)
            .metalness(0.25)
            .map(textures().studio.clone()),
    ));
    scene[floor].position.y = -0.01;
    scene[floor].receive_shadow = true;
    let ring = scene.add(Mesh::new(
        TorusGeometry::new(1.45, 0.008, 6, 128),
        MeshBasicMaterial::new()
            .color(0xff2e88)
            .transparent(true)
            .opacity(0.0),
    ));
    scene[ring].rotation.x = FRAC_PI_2;
    scene[ring].position.y = 0.003;
    // `#kart-poster` : le kart seul, pour en faire une image (partage, secours sans WebGL).
    let poster = super::window()
        .location()
        .hash()
        .is_ok_and(|h| h == "#kart-poster");
    if poster {
        scene[floor].visible = false;
        scene[ring].visible = false;
        scene.background = None;
    }

    let mut kart = kart3d::build(&mut scene, 0xff3d3d, Look::default(), 24);

    // Le cadrage s'adapte à la forme de la toile à chaque image (voir plus bas).
    let back = if poster { 1.25 } else { 1.12 };
    let mut camera = PerspectiveCamera::new(26.0, 0.0, 0.05, 60.0);
    camera.position.set(2.6 * back, 1.1 * back, 2.9 * back);
    let mut controls = OrbitControls::new(canvas);
    controls.target = Vector3::new(0.08, 0.32, 0.0);
    controls.enable_zoom = false;
    controls.enable_pan = false;
    controls.enable_damping = true;
    controls.auto_rotate = !reduced_motion() && !poster;
    controls.auto_rotate_speed = 1.2;
    controls.min_polar_angle = 0.7;
    controls.max_polar_angle = 1.5;

    let visible = on_screen(canvas);
    let still = reduced_motion() || poster;
    let mut paint = 0u32;
    let mut pulse = String::new();
    let mut pop = 0.0f32;
    let looping = animation_loop(move |time| {
        if !visible.get() {
            return;
        }
        let t = time as f32 / 1000.0;
        // Les choix de l'îlot.
        let look = Look {
            body: attr_usize(&stage, "data-body"),
            wheels: attr_usize(&stage, "data-wheels"),
            spoiler: attr_usize(&stage, "data-spoiler"),
            fx: attr_usize(&stage, "data-fx"),
        };
        kart.set_look(&mut scene, look);
        let color = stage
            .dyn_ref::<HtmlElement>()
            .and_then(|s| s.style().get_property_value("--paint").ok())
            .and_then(|v| hex_of(&v))
            .unwrap_or(0xff3d3d);
        if color != paint {
            kart.set_paint(&mut scene, color);
            if let Some(mesh) = scene[ring].mesh_mut() {
                mesh.material.surface_mut().color = color.into();
            }
            paint = color;
        }
        let now = stage.get_attribute("data-pulse").unwrap_or_default();
        if now != pulse {
            if !pulse.is_empty() {
                pop = 1.0;
            }
            pulse = now;
        }
        pop = (pop - 0.035).max(0.0);
        // Moteur au ralenti : le châssis vibre à peine ; un choix le fait sautiller.
        let idle = if still {
            0.0
        } else {
            (t * 55.0).sin() * 0.0015
        };
        let jump = (pop * PI).sin() * 0.06;
        scene[kart.body].position.y = idle + jump * 0.4;
        scene[kart.root].position.y = jump;
        kart.steer(&mut scene, if still { 0.2 } else { (t * 0.7).sin() * 0.3 });
        kart.set_fx_visible(&mut scene, !poster);
        kart.animate_fx(&mut scene, t);
        // Le kart doit tenir en largeur : sur une toile étroite (téléphone), le champ
        // vertical s'ouvre pour garder 40° à l'horizontale.
        let aspect = renderer.aspect().max(0.2);
        let horizontal = 40.0f32.to_radians();
        let needed = 2.0 * ((horizontal / 2.0).tan() / aspect).atan();
        camera.fov = needed.to_degrees().max(26.0);
        controls.update(&mut camera);
        renderer.render(&scene, &camera);
    });
    keep(looping);
}

// ----- Héros ---------------------------------------------------------------------------

/// Le héros, en plein cadre : une ligne droite au coucher du soleil, bordée d'arbres, de
/// pneus et de banderoles ; le kart rose file, un rival le double.
fn hero(canvas: &HtmlElement) {
    let Some(mut renderer) = renderer(canvas) else {
        return;
    };
    let mut scene = Scene::new();
    sky_dome(&mut scene, 90.0, v(-0.55, 0.1, -1.0));
    daylight(&mut scene, Vector3::new(3.0, 6.0, 4.0), 6.0);
    const LENGTH: f32 = 70.0;
    let (asphalt, marks) = straight_road(&mut scene, LENGTH, 2.8);
    // Le décor qui défile avec la route : mur de pneus et banderoles côté lointain.
    let wall: Vec<Vector3> = (0..140)
        .map(|k| v(-LENGTH / 2.0 + k as f32 * 0.5, 0.0, -4.4))
        .collect();
    let wall = tire_wall(&mut scene, &wall);
    let boards = banners(
        &mut scene,
        &(0..9)
            .map(|k| (v(-LENGTH / 2.0 + 4.0 + k as f32 * 8.0, 0.0, -5.6), 0.0))
            .collect::<Vec<_>>(),
    );
    // Les arbres, en plusieurs rangées vers l'horizon (deux fois, pour boucler).
    let mut spots = Vec::new();
    for k in 0..60 {
        let f = k as f32;
        let x = -45.0 + (f * 13.7) % 90.0;
        let z = -15.0 - (f * 7.3) % 30.0;
        let size = 3.0 + (f * 1.9).sin().abs() * 3.5;
        for shift in [0.0, 90.0] {
            spots.push((v(x + shift, 0.0, z), size, k % 3 != 0));
        }
    }
    let forest = trees(&mut scene, &spots);
    let mut travelled = 0.0f32;
    // Un sol d'herbe jusqu'à l'horizon.
    let far = scene.add(Mesh::new(
        BoxGeometry::new(200.0, 0.1, 120.0),
        MeshStandardMaterial::new()
            .color(0x7f9a6c)
            .roughness(1.0)
            .map(textures().grass.clone().repeat(80.0, 50.0)),
    ));
    scene[far].position.set(0.0, -0.12, -50.0);

    let mut hero = kart3d::build(&mut scene, 0xff2e88, Look::default(), 20);
    let rival = kart3d::build(
        &mut scene,
        0x2fb8ff,
        Look {
            body: 2,
            spoiler: 1,
            ..Look::default()
        },
        12,
    );
    scene[rival.root].position.z = -1.5;
    hero.set_look(&mut scene, Look::default());
    hero.set_fx_visible(&mut scene, false);
    rival.set_fx_visible(&mut scene, false);

    let mut camera = PerspectiveCamera::new(40.0, 0.0, 0.1, 200.0);
    let visible = on_screen(canvas);
    let still = reduced_motion();
    let mut last = None::<f32>;
    let looping = animation_loop(move |time| {
        if !visible.get() {
            last = None;
            return;
        }
        let t = if still { 2.0 } else { time as f32 / 1000.0 };
        let dt = last.map_or(0.016, |l| (t - l).clamp(0.0, 0.05));
        last = Some(t);
        let speed = 16.0;
        if !still {
            drive(&mut scene, asphalt, &marks, speed * dt, LENGTH);
            travelled += speed * dt;
            scene[wall].position.x = -(travelled % 0.5);
            for (k, &b) in boards.iter().enumerate() {
                scene[b].position.x = -LENGTH / 2.0 + 4.0 + k as f32 * 8.0 - (travelled % 8.0);
            }
            for &id in &forest {
                scene[id].position.x = -(travelled % 90.0);
            }
        }
        let weave = (t * 0.45).sin();
        scene[hero.root].position.x = (t * 0.7).sin() * 0.3;
        scene[hero.root].position.z = 0.4 + weave * 0.4;
        scene[hero.root].rotation.y = -(t * 0.45).cos() * 0.05;
        scene[hero.body].position.y = (t * 40.0).sin() * 0.003;
        scene[hero.driver].rotation.x = (t * 0.45).cos() * 0.05;
        hero.spin(&mut scene, t * speed / 0.14);
        hero.steer(&mut scene, -(t * 0.45).cos() * 0.1);
        // Le rival double toutes les 7 secondes.
        let cycle = (t / 7.0).fract();
        scene[rival.root].position.x = -9.0 + cycle * 20.0;
        rival.spin(&mut scene, t * speed * 1.2 / 0.14);
        let aspect = renderer.aspect();
        // Les textes occupent le haut : les karts roulent dans le bas de l'image.
        if aspect < 1.0 {
            // Portrait : champ large, caméra reculée, le kart centré en bas.
            camera.fov = 62.0;
            camera.position.set(3.0, 1.3, 6.0);
            camera.look_at(Vector3::new(0.0, 2.7, 0.2));
        } else {
            camera.fov = 34.0;
            camera.position.set(4.4, 1.05, 6.4);
            camera.look_at(Vector3::new(-0.8, 1.75, -2.0));
        }
        renderer.render(&scene, &camera);
    });
    keep(looping);
}

// ----- Commandes --------------------------------------------------------------------------

/// La prévisualisation des commandes : le kart vu de derrière réagit à chaque bouton
/// (attribut `data-act` du téléphone : `nom-compteur`).
fn controls(canvas: &HtmlElement) {
    let Some(phone) = canvas.closest(".ctl__phone").ok().flatten() else {
        return;
    };
    let Some(mut renderer) = renderer(canvas) else {
        return;
    };
    let mut scene = Scene::new();
    sky_dome(&mut scene, 90.0, v(1.0, 0.12, 0.3));
    daylight(&mut scene, Vector3::new(-2.0, 6.0, 3.0), 4.0);
    const LENGTH: f32 = 60.0;
    let (asphalt, marks) = straight_road(&mut scene, LENGTH, 2.6);
    for &m in &marks {
        scene[m].position.x += 20.0;
    }
    let mut guide = Vec::new();
    for i in 0..10 {
        let g = scene.add(Mesh::new(
            BoxGeometry::new(0.6, 0.01, 0.07),
            MeshBasicMaterial::new().color(0xc6ff3d),
        ));
        scene[g].position.set(i as f32 * 1.6 - 1.0, 0.01, 0.0);
        guide.push(g);
    }
    let kart = kart3d::build(&mut scene, 0xff2e88, Look::default(), 16);
    // Une boîte d'objet qui s'envole quand on touche « Objet ».
    let gift = scene.add(Mesh::new(
        BoxGeometry::new(0.25, 0.25, 0.25),
        MeshStandardMaterial::new()
            .color(0xffd23f)
            .emissive(0x6a4a00)
            .roughness(0.4),
    ));
    scene[gift].visible = false;

    let mut camera = PerspectiveCamera::new(40.0, 0.0, 0.05, 120.0);
    camera.position.set(-2.6, 1.05, 0.0);
    camera.look_at(Vector3::new(2.0, 0.25, 0.0));
    let visible = on_screen(canvas);
    let mut last = String::new();
    let mut action = String::from("idle");
    let mut started = 0.0f32;
    let mut lane = 0.0f32;
    let mut previous = None::<f32>;
    let looping = animation_loop(move |time| {
        if !visible.get() {
            previous = None;
            return;
        }
        let t = time as f32 / 1000.0;
        let dt = previous.map_or(0.016, |p| (t - p).clamp(0.0, 0.05));
        previous = Some(t);
        let act = phone.get_attribute("data-act").unwrap_or_default();
        if act != last {
            last = act.clone();
            action = act.split('-').next().unwrap_or("idle").to_owned();
            started = t;
        }
        let p = ((t - started) / 0.8).clamp(0.0, 1.0);
        let wave = (p * PI).sin();
        let assist = attr_usize(&phone, "data-assist");
        for &g in &guide {
            scene[g].visible = assist > 0;
        }
        let turbo = action == "turbo" || action == "accel";
        let speed = if action == "brake" {
            9.0 * (1.0 - wave * 0.8)
        } else if turbo {
            12.0 + wave * 10.0
        } else {
            10.0
        };
        drive(&mut scene, asphalt, &marks, speed * dt, LENGTH);
        for &g in &guide {
            let x = scene[g].position.x - speed * dt;
            scene[g].position.x = if x < -2.0 { x + 16.0 } else { x };
        }
        let (mut yaw, mut roll, mut pitch, mut y) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        match action.as_str() {
            "left" => {
                lane = (lane + 0.02 * (1.0 - p)).min(1.0);
                yaw = wave * 0.25;
                roll = -wave * 0.05;
            }
            "right" => {
                lane = (lane - 0.02 * (1.0 - p)).max(-1.0);
                yaw = -wave * 0.25;
                roll = wave * 0.05;
            }
            "drift" => {
                yaw = wave * 0.6 * (if lane >= 0.0 { 1.0 } else { -1.0 });
                roll = -wave * 0.06;
            }
            "brake" => pitch = -wave * 0.05,
            "item" => {
                scene[gift].visible = p < 1.0;
                scene[gift]
                    .position
                    .set(0.6 + p * 4.0, 0.6 + wave * 1.2, lane * -1.2);
                scene[gift].rotation.y = t * 6.0;
                scene[gift].rotation.x = t * 4.0;
            }
            "turbo" | "accel" => {
                y = wave * 0.02;
                pitch = wave * 0.03;
            }
            _ => {}
        }
        // L'assistance ramène doucement le kart au centre de la piste.
        if assist == 2 && action != "left" && action != "right" {
            lane *= 0.985;
        }
        scene[kart.root].position.set(0.0, y, lane * -1.2);
        scene[kart.root].rotation.y = yaw;
        scene[kart.root].rotation.x = roll;
        scene[kart.root].rotation.z = pitch;
        scene[kart.body].position.y = (t * 40.0).sin() * 0.002;
        kart.spin(&mut scene, t * speed / 0.14);
        kart.steer(&mut scene, yaw * 0.8);
        kart.set_fx_visible(&mut scene, turbo && p < 1.0);
        kart.animate_fx(&mut scene, t);
        camera.fov = 40.0 + if turbo { wave * 6.0 } else { 0.0 };
        renderer.render(&scene, &camera);
    });
    keep(looping);
}
