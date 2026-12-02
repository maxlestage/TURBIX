//! Les scènes 3D du site, dessinées avec WebGL 2 par le moteur de Paquets
//! (`paquets::scene`) : le kart du héros, le garage qu'on fait tourner au doigt et la
//! prévisualisation des commandes. Chaque scène ne se dessine que lorsqu'elle est à
//! l'écran.

use std::cell::Cell;
use std::rc::Rc;

use paquets::scene::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry};

use super::{all, reduced_motion};
use crate::kart3d::{self, Builder, Look};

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
    renderer.tone_mapping_exposure = 1.05;
    if let Some(parent) = canvas.parent_element() {
        let _ = parent.class_list().add_1("is-3d");
    }
    Some(renderer)
}

/// L'éclairage de studio : un ciel, un soleil qui porte les ombres et deux contre-jours
/// aux couleurs de TURBIX.
pub fn studio_lights(scene: &mut Scene, sun_at: Vector3, shadow_extent: f32) {
    scene.add(HemisphereLight::new(0xd6e4ff, 0x3a1f66, 1.4));
    let sun = scene.add(DirectionalLight::new(0xfff1dc, 3.2));
    scene[sun].position = sun_at;
    scene[sun].cast_shadow = true;
    scene[sun].shadow.map_size = 1024;
    scene[sun].shadow.radius = 3.0;
    scene[sun].shadow.extent = Some(shadow_extent);
    let rim = scene.add(DirectionalLight::new(0xff2e88, 2.2));
    scene[rim].position = Vector3::new(-4.0, 2.0, -3.0);
    let fill = scene.add(DirectionalLight::new(0x2fe6ff, 1.2));
    scene[fill].position = Vector3::new(3.0, 1.0, -4.0);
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

// ----- Garage ----------------------------------------------------------------------------

/// Le garage : un plateau tournant, le kart au centre ; on le fait tourner au doigt, et il
/// suit les choix de l'îlot (attributs `data-*` et `--paint` de `.garage__stage`).
fn garage(canvas: &HtmlElement) {
    let Some(stage) = canvas.closest(".garage__stage").ok().flatten() else {
        return;
    };
    let Some(mut renderer) = renderer(canvas) else {
        return;
    };
    let mut scene = Scene::new();
    studio_lights(&mut scene, Vector3::new(3.0, 6.0, 4.0), 3.5);

    // Le plateau et son anneau lumineux.
    let mut plate = Builder::new();
    plate.loft(
        Vector3::ZERO,
        &[
            kart3d::sec(-0.06, 0.0, 0.01, 0.01, 2.0),
            kart3d::sec(-0.05, 0.0, 2.3, 2.3, 2.0),
            kart3d::sec(0.0, 0.0, 2.3, 2.3, 2.0),
            kart3d::sec(0.01, 0.0, 0.01, 0.01, 2.0),
        ],
        64,
    );
    let floor = scene.add(Mesh::new(
        plate.build(),
        MeshStandardMaterial::new()
            .color(0x1d1446)
            .roughness(0.75)
            .metalness(0.1),
    ));
    scene[floor].rotation.z = std::f32::consts::FRAC_PI_2;
    scene[floor].position.y = -0.0;
    scene[floor].receive_shadow = true;
    let ring = scene.add(Mesh::new(
        TorusGeometry::new(2.3, 0.035, 8, 96),
        MeshBasicMaterial::new().color(0xff2e88),
    ));
    scene[ring].rotation.x = std::f32::consts::FRAC_PI_2;
    scene[ring].position.y = 0.0;
    // `#kart-poster` : le kart seul, pour en faire une image (partage, secours sans WebGL).
    let poster = super::window()
        .location()
        .hash()
        .is_ok_and(|h| h == "#kart-poster");
    if poster {
        scene[floor].visible = false;
        scene[ring].visible = false;
    }

    let mut kart = kart3d::build(
        &mut scene,
        0xff3d3d,
        Look {
            spoiler: 1,
            ..Look::default()
        },
        28,
    );

    let mut camera = PerspectiveCamera::new(34.0, 0.0, 0.1, 100.0);
    camera.position.set(3.0, 1.55, 3.4);
    if poster {
        camera.position.set(4.4, 2.0, 5.0);
    }
    let mut controls = OrbitControls::new(canvas);
    controls.target = Vector3::new(0.05, 0.45, 0.0);
    controls.enable_zoom = false;
    controls.enable_pan = false;
    controls.enable_damping = true;
    controls.auto_rotate = !reduced_motion();
    controls.auto_rotate_speed = 1.6;
    controls.min_polar_angle = 0.55;
    controls.max_polar_angle = 1.45;

    let visible = on_screen(canvas);
    let still = reduced_motion();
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
        pop = (pop - 0.04).max(0.0);
        // Le kart tourne sur place, moteur allumé.
        if poster {
            controls.auto_rotate = false;
        }
        let bounce = if still || poster {
            0.0
        } else {
            (t * 18.0).sin() * 0.008
        };
        let jump = (pop * std::f32::consts::PI).sin() * 0.25;
        scene[kart.body].position.y = bounce + jump;
        scene[kart.root].position.y = jump * 0.6;
        scene[kart.root].rotation.z = -jump * 0.15;
        kart.spin(&mut scene, if still { 0.0 } else { t * 6.0 });
        kart.steer(&mut scene, (t * 0.8).sin() * 0.25);
        kart.animate_fx(&mut scene, t);
        controls.update(&mut camera);
        renderer.render(&scene, &camera);
    });
    keep(looping);
}

// ----- Héros ---------------------------------------------------------------------------

/// La route du héros : le kart rose fonce vers nous, un rival le double, la route défile.
fn hero(canvas: &HtmlElement) {
    let Some(mut renderer) = renderer(canvas) else {
        return;
    };
    let mut scene = Scene::new();
    studio_lights(&mut scene, Vector3::new(4.0, 7.0, 3.0), 6.0);

    // La route, ses bords et ses pointillés qui défilent.
    let road = scene.add(Mesh::new(
        BoxGeometry::new(60.0, 0.1, 5.2),
        MeshStandardMaterial::new().color(0x2a2150).roughness(0.85),
    ));
    scene[road].position.set(0.0, -0.05, -0.6);
    scene[road].receive_shadow = true;
    for z in [-3.2f32, 2.0] {
        let curb = scene.add(Mesh::new(
            BoxGeometry::new(60.0, 0.12, 0.3),
            MeshStandardMaterial::new()
                .color(0xffd23f)
                .roughness(0.5)
                .emissive(0x3a2a00),
        ));
        scene[curb].position.set(0.0, -0.03, z);
    }
    let mut dashes = Vec::new();
    for i in 0..16 {
        let dash = scene.add(Mesh::new(
            BoxGeometry::new(1.4, 0.02, 0.12),
            MeshBasicMaterial::new().color(0xffffff),
        ));
        scene[dash]
            .position
            .set(-24.0 + i as f32 * 3.2, 0.005, -1.0);
        dashes.push(dash);
    }
    let mut lines = Vec::new();
    for i in 0..10 {
        let line = scene.add(Mesh::new(
            BoxGeometry::new(1.6, 0.02, 0.02),
            MeshBasicMaterial::new()
                .color(0xffffff)
                .transparent(true)
                .opacity(0.55),
        ));
        let y = 0.3 + (i as f32 * 1.7).sin().abs() * 1.4;
        let z = -2.6 + (i as f32 * 2.3).cos().abs() * 4.0;
        scene[line].position.set(i as f32 * 3.0 - 12.0, y, z);
        lines.push(line);
    }

    let mut hero = kart3d::build(
        &mut scene,
        0xff2e88,
        Look {
            spoiler: 1,
            ..Look::default()
        },
        22,
    );
    let rival = kart3d::build(
        &mut scene,
        0x2fb8ff,
        Look {
            body: 2,
            spoiler: 2,
            fx: 1,
            ..Look::default()
        },
        14,
    );
    scene[rival.root].position.z = -2.2;
    hero.set_fx_visible(&mut scene, true);

    let mut camera = PerspectiveCamera::new(30.0, 0.0, 0.1, 100.0);
    let visible = on_screen(canvas);
    let still = reduced_motion();
    let _ = &mut hero;
    let looping = animation_loop(move |time| {
        if !visible.get() {
            return;
        }
        let t = if still { 2.0 } else { time as f32 / 1000.0 };
        let speed = 14.0;
        for &dash in &dashes {
            let x = scene[dash].position.x - speed / 60.0;
            scene[dash].position.x = if x < -26.0 { x + 51.2 } else { x };
        }
        for &line in &lines {
            let x = scene[line].position.x - speed * 1.6 / 60.0;
            scene[line].position.x = if x < -14.0 { x + 30.0 } else { x };
        }
        scene[hero.root].position.x = (t * 0.7).sin() * 0.5;
        scene[hero.root].position.z = (t * 0.45).sin() * 0.35;
        scene[hero.root].rotation.y = -(t * 0.45).cos() * 0.06;
        scene[hero.body].position.y = (t * 22.0).sin() * 0.01;
        scene[hero.driver].rotation.x = (t * 0.45).cos() * 0.08;
        hero.spin(&mut scene, t * 30.0);
        hero.steer(&mut scene, -(t * 0.45).cos() * 0.15);
        hero.animate_fx(&mut scene, t);
        // Le rival double toutes les 7 secondes.
        let cycle = (t / 7.0).fract();
        scene[rival.root].position.x = -9.0 + cycle * 20.0;
        rival.spin(&mut scene, t * 34.0);
        rival.animate_fx(&mut scene, t);
        let aspect = renderer.aspect();
        // Sur un écran étroit, la caméra recule pour garder le kart entier.
        let back = if aspect < 1.4 {
            1.5
        } else if aspect > 3.0 {
            0.9
        } else {
            1.05
        };
        camera.position.set(4.6 * back, 2.1 * back, 3.9 * back);
        camera.look_at(Vector3::new(-0.3, 0.15, -0.7));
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
    scene.background = Some(Color::hex(0x5a2a8c));
    studio_lights(&mut scene, Vector3::new(-2.0, 6.0, 3.0), 5.0);
    let road = scene.add(Mesh::new(
        BoxGeometry::new(80.0, 0.1, 6.0),
        MeshStandardMaterial::new().color(0x2a2150).roughness(0.85),
    ));
    scene[road].position.set(20.0, -0.05, 0.0);
    scene[road].receive_shadow = true;
    let grass = scene.add(Mesh::new(
        BoxGeometry::new(80.0, 0.08, 60.0),
        MeshStandardMaterial::new().color(0x3a1470).roughness(1.0),
    ));
    scene[grass].position.set(20.0, -0.1, 0.0);
    let mut dashes = Vec::new();
    for i in 0..14 {
        for z in [-3.0f32, 3.0] {
            let curb = scene.add(Mesh::new(
                BoxGeometry::new(1.4, 0.12, 0.3),
                MeshStandardMaterial::new()
                    .color(if i % 2 == 0 { 0xff3d3d } else { 0xffffff })
                    .roughness(0.6),
            ));
            scene[curb].position.set(i as f32 * 1.4 - 4.0, 0.0, z);
            dashes.push(curb);
        }
    }
    let mut guide = Vec::new();
    for i in 0..10 {
        let g = scene.add(Mesh::new(
            BoxGeometry::new(0.8, 0.02, 0.1),
            MeshBasicMaterial::new().color(0xc6ff3d),
        ));
        scene[g].position.set(i as f32 * 2.0 - 2.0, 0.01, 0.0);
        guide.push(g);
    }
    let mut kart = kart3d::build(
        &mut scene,
        0xff2e88,
        Look {
            spoiler: 1,
            ..Look::default()
        },
        18,
    );
    kart.set_look(
        &mut scene,
        Look {
            spoiler: 1,
            ..Look::default()
        },
    );
    // Une boîte d'objet qui s'envole quand on touche « Objet ».
    let gift = scene.add(Mesh::new(
        BoxGeometry::new(0.35, 0.35, 0.35),
        MeshStandardMaterial::new()
            .color(0xffd23f)
            .emissive(0x6a4a00)
            .roughness(0.4),
    ));
    scene[gift].visible = false;

    let mut camera = PerspectiveCamera::new(46.0, 0.0, 0.1, 120.0);
    camera.position.set(-4.2, 1.9, 0.0);
    camera.look_at(Vector3::new(2.5, 0.5, 0.0));
    let visible = on_screen(canvas);
    let mut last = String::new();
    let mut action = String::from("idle");
    let mut started = 0.0f32;
    let mut lane = 0.0f32;
    let looping = animation_loop(move |time| {
        if !visible.get() {
            return;
        }
        let t = time as f32 / 1000.0;
        let act = phone.get_attribute("data-act").unwrap_or_default();
        if act != last {
            last = act.clone();
            action = act.split('-').next().unwrap_or("idle").to_owned();
            started = t;
        }
        let p = ((t - started) / 0.8).clamp(0.0, 1.0);
        let wave = (p * std::f32::consts::PI).sin();
        let assist = attr_usize(&phone, "data-assist");
        for &g in &guide {
            scene[g].visible = assist > 0;
        }
        let turbo = action == "turbo" || action == "accel";
        let speed = if action == "brake" {
            6.0 * (1.0 - wave * 0.8)
        } else if turbo {
            14.0 + wave * 10.0
        } else {
            12.0
        };
        for &d in dashes.iter().chain(guide.iter()) {
            let x = scene[d].position.x - speed / 60.0;
            scene[d].position.x = if x < -5.0 { x + 19.6 } else { x };
        }
        let (mut yaw, mut roll, mut pitch, mut y) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        match action.as_str() {
            "left" => {
                lane = (lane + 0.02 * (1.0 - p)).min(1.0);
                yaw = wave * 0.3;
                roll = -wave * 0.08;
            }
            "right" => {
                lane = (lane - 0.02 * (1.0 - p)).max(-1.0);
                yaw = -wave * 0.3;
                roll = wave * 0.08;
            }
            "drift" => {
                yaw = wave * 0.7 * (if lane >= 0.0 { 1.0 } else { -1.0 });
                roll = -wave * 0.1;
            }
            "brake" => pitch = -wave * 0.12,
            "item" => {
                scene[gift].visible = p < 1.0;
                scene[gift]
                    .position
                    .set(1.0 + p * 6.0, 1.0 + wave * 1.8, lane);
                scene[gift].rotation.y = t * 6.0;
                scene[gift].rotation.x = t * 4.0;
            }
            "turbo" | "accel" => {
                y = wave * 0.08;
                pitch = wave * 0.06;
            }
            _ => {}
        }
        // L'assistance ramène doucement le kart au centre de la piste.
        if assist == 2 && action != "left" && action != "right" {
            lane *= 0.985;
        }
        scene[kart.root].position.set(0.0, y, lane * -1.6);
        scene[kart.root].rotation.y = yaw;
        scene[kart.root].rotation.x = roll;
        scene[kart.root].rotation.z = pitch;
        scene[kart.body].position.y = (t * 20.0).sin() * 0.008;
        kart.spin(&mut scene, t * speed * 2.0);
        kart.steer(&mut scene, yaw * 0.8);
        kart.set_fx_visible(&mut scene, turbo && p < 1.0);
        kart.animate_fx(&mut scene, t);
        camera.fov = 46.0 + if turbo { wave * 8.0 } else { 0.0 };
        renderer.render(&scene, &camera);
    });
    keep(looping);
}
