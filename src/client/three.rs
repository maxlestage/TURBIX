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
    scene.add(HemisphereLight::new(0xe9eeff, 0x1a1626, 1.1));
    let key = scene.add(DirectionalLight::new(0xffffff, 3.2));
    scene[key].position = Vector3::new(1.5, 5.0, 2.5);
    scene[key].cast_shadow = true;
    scene[key].shadow.map_size = 2048;
    scene[key].shadow.radius = 4.0;
    scene[key].shadow.bias = -0.0005;
    scene[key].shadow.extent = Some(1.8);
    let left = scene.add(DirectionalLight::new(0xffe2f0, 1.8));
    scene[left].position = Vector3::new(-3.0, 1.5, 2.0);
    let right = scene.add(DirectionalLight::new(0xcfe6ff, 2.2));
    scene[right].position = Vector3::new(2.0, 1.2, -3.0);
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

    // Le sol du studio et un cercle lumineux discret.
    let floor = scene.add(Mesh::new(
        CylinderGeometry::new(3.0, 3.0, 0.02, 96),
        MeshStandardMaterial::new()
            .color(0x1b1726)
            .roughness(0.35)
            .metalness(0.2),
    ));
    scene[floor].position.y = -0.01;
    scene[floor].receive_shadow = true;
    let ring = scene.add(Mesh::new(
        TorusGeometry::new(1.45, 0.008, 6, 128),
        MeshBasicMaterial::new().color(0xff2e88),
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
    }

    let mut kart = kart3d::build(&mut scene, 0xff3d3d, Look::default(), 24);

    // Le cadrage dépend de la forme de la toile : plus elle est haute, plus on recule.
    let aspect = renderer.aspect();
    let back = if aspect < 1.3 { 1.3 / aspect } else { 1.0 } * if poster { 1.25 } else { 1.12 };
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
        controls.update(&mut camera);
        renderer.render(&scene, &camera);
    });
    keep(looping);
}

// ----- Héros ---------------------------------------------------------------------------

/// La piste du héros : le kart rose file sur l'asphalte, un rival le double.
fn hero(canvas: &HtmlElement) {
    let Some(mut renderer) = renderer(canvas) else {
        return;
    };
    let mut scene = Scene::new();
    daylight(&mut scene, Vector3::new(3.0, 6.0, 4.0), 5.0);
    const LENGTH: f32 = 48.0;
    let (asphalt, marks) = straight_road(&mut scene, LENGTH, 2.8);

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
    scene[rival.root].position.z = -1.6;
    hero.set_look(&mut scene, Look::default());
    hero.set_fx_visible(&mut scene, false);
    rival.set_fx_visible(&mut scene, false);

    let mut camera = PerspectiveCamera::new(24.0, 0.0, 0.1, 120.0);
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
        }
        let weave = (t * 0.45).sin();
        scene[hero.root].position.x = (t * 0.7).sin() * 0.35;
        scene[hero.root].position.z = weave * 0.45;
        scene[hero.root].rotation.y = -(t * 0.45).cos() * 0.05;
        scene[hero.body].position.y = (t * 40.0).sin() * 0.003;
        scene[hero.driver].rotation.x = (t * 0.45).cos() * 0.05;
        hero.spin(&mut scene, t * speed / 0.14);
        hero.steer(&mut scene, -(t * 0.45).cos() * 0.1);
        // Le rival double toutes les 7 secondes.
        let cycle = (t / 7.0).fract();
        scene[rival.root].position.x = -8.0 + cycle * 18.0;
        rival.spin(&mut scene, t * speed * 1.2 / 0.14);
        let aspect = renderer.aspect();
        // Sur un écran étroit, la caméra recule pour garder le kart entier.
        let back = if aspect < 1.4 {
            1.6
        } else if aspect > 3.0 {
            0.95
        } else {
            1.1
        };
        camera.position.set(3.6 * back, 1.35 * back, 3.2 * back);
        camera.look_at(Vector3::new(-0.2, 0.12, -0.5));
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
    scene.background = Some(Color::hex(0x9cc7ef));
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
