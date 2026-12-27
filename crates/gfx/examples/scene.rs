//! Снимки и замеры рендера без остальной игры.
//!
//! scene shot <вид|все> [w h]        снимок в shots/gfx/<вид>.png
//! scene bench <вид> [кадров] [w h]  время GPU по проходам, камера едет вниз
//! story=1..5 настоящий уровень истории, p=0.3 место на нём; level=1 предметы и события истории на стенде: bear=1 slide=12 (м до лавины) taken=маска огоньков
//! scene tour                        смена всех уровней подряд: время и память
//! near=SawmillHall встать у ближайшего к трассе такого предмета на ходу, ahead=-3 (м вдоль трассы от него)
//! Общие ключи: tod=0.9 at=x,z yaw=0.3 eye=.. q=quiet|balanced|beautiful scale=0.6 fx=0 metalfx=1 run=14 name=..
#[path = "scene/stand.rs"]
mod stand;

use core3d::{
    level::{LevelId, STORY},
    frame::{BoardContact, Camera, FrameState},
    scene::World,
};
use gfx::*;
use glam::{Mat4, Quat, Vec3, vec3};
use gpu::{mtl::*, *};
use std::{collections::VecDeque, path::Path, time::Instant};

struct View {
    name: &'static str,
    /// Точка маршрута по z и сдвиг вбок.
    z: f32,
    side: f32,
    tod: f32,
    /// Смещение глаза и цели относительно райдера: композиции референсов (ось X отражена).
    eye: Vec3,
    look: Vec3,
    f: f32,
}
const VIEWS: &[View] = &[
    View { name: "ridge", z: 420.0, side: 0.0, tod: 0.0, eye: vec3(1.5, 2.25, -6.3), look: vec3(-0.5, 1.12, 0.0), f: 2.1 },
    View { name: "forest", z: 1500.0, side: 0.0, tod: 0.36, eye: vec3(1.25, 2.0, -6.4), look: vec3(-0.3, 1.25, 0.0), f: 2.05 },
    View { name: "village", z: 2860.0, side: 0.0, tod: 1.0, eye: vec3(1.05, 2.3, -6.7), look: vec3(-0.45, 1.12, 0.0), f: 1.92 },
    View { name: "dusk", z: 2350.0, side: 0.0, tod: 0.62, eye: vec3(1.5, 2.2, -6.3), look: vec3(-0.5, 1.12, 0.0), f: 2.0 },
    View { name: "far", z: 60.0, side: 0.0, tod: 0.05, eye: vec3(1.5, 9.0, -16.0), look: vec3(-0.5, 5.0, 0.0), f: 1.7 },
    View { name: "back", z: 1500.0, side: 0.0, tod: 0.3, eye: vec3(-1.5, 1.8, 6.0), look: vec3(0.5, 1.2, 0.0), f: 2.0 },
    View { name: "close", z: 420.0, side: 0.0, tod: 0.0, eye: vec3(1.4, 1.5, -2.2), look: vec3(0.0, 0.85, 0.0), f: 2.1 },
    View { name: "snow", z: 420.0, side: 0.0, tod: 0.0, eye: vec3(1.2, 0.9, -5.0), look: vec3(0.6, 0.0, -1.5), f: 2.1 },
    View { name: "tree", z: 1500.0, side: 14.0, tod: 0.3, eye: vec3(1.2, 2.2, -6.0), look: vec3(-0.6, 3.0, 0.0), f: 2.1 },
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let key = |k: &str| args.iter().find_map(|a| a.strip_prefix(k).and_then(|a| a.strip_prefix('=')).map(str::to_owned));
    let num = |k: &str, d: f32| key(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let pos: Vec<&String> = args.iter().filter(|a| !a.contains('=')).collect();
    let mode = pos.first().map_or("shot", |s| s.as_str());
    let which = pos.get(1).map_or("ridge", |s| s.as_str());
    let ints: Vec<usize> = pos.iter().skip(2).filter_map(|s| s.parse().ok()).collect();

    let t = Instant::now();
    let id = STORY.get((num("story", 0.0) as usize).wrapping_sub(1)).copied().unwrap_or_default();
    let core3d::level::Level { world, data: real } = world::load_level(Path::new("cache"), id);
    let place = key("p").and_then(|v| v.parse::<f32>().ok()).map(|p| world.route[((world.route.len() - 1) as f32 * p) as usize].z);
    let tod_at = |v: &View| num("tod", place.map_or(v.tod, |_| id.tod().0 + (id.tod().1 - id.tod().0) * num("p", 0.0)));
    println!("мир {:.2} с: деревьев {}, предметов {}, ламп {}", t.elapsed().as_secs_f32(), world.trees.len(), world.props.len(), world.lamps.len());
    let gpu = Gpu::new();
    let t = Instant::now();
    let assets = stand::assets();
    println!("модели {:.2} с", t.elapsed().as_secs_f32());
    let mut cfg = RenderConfig::preset(match key("q").as_deref() {
        Some("quiet") => Quality::Quiet,
        Some("beautiful") => Quality::Beautiful,
        _ => Quality::Balanced,
    });
    cfg.scale = num("scale", cfg.scale);
    cfg.target_ms = num("target", 0.0);
    cfg.lod = num("lod", cfg.lod);
    cfg.speed_blur = num("blur", cfg.speed_blur);
    cfg.metalfx = key("metalfx").map_or(cfg.metalfx, |v| v == "1");
    let t = Instant::now();
    let mut r = Renderer::new(&gpu, &world, assets, cfg);
    println!("рендер {:.2} с, MetalFX: {}", t.elapsed().as_secs_f32(), r.uses_metalfx());
    let story = num("level", 0.0) > 0.0;
    let mut fx = fx::Fx::new(&gpu, &world);
    let use_fx = num("fx", 1.0) > 0.0;
    r.set_flash(vec3(1.0, 0.5, 0.35) * num("flash", 0.0));
    if num("skier", 0.0) > 0.0 {
        r.set_rider(core3d::level::Character::Skier);
    }

    if mode == "tour" {
        drop((world, real, fx));
        let out = gpu.texture(MTLPixelFormat::BGRA8Unorm, 3024, 1964, MTLTextureUsage::RenderTarget, MTLStorageMode::Private, false);
        for id in STORY.into_iter().chain([LevelId::Free]) {
            // Как в игре: память старого уровня отпускается до загрузки нового.
            r.clear_level();
            let low = gpu.device.currentAllocatedSize() >> 20;
            let core3d::level::Level { world, data } = world::load_level(Path::new("cache"), id);
            let t = Instant::now();
            r.set_level(&world, &data);
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            let mut fx = fx::Fx::new(&gpu, &world);
            let mut worst = 0.0f32;
            for i in 0..30 {
                let mut s = state(&world, &VIEWS[0], world.route[world.route.len() / 2].z, 0.0, id.tod().0, i as f32 / 60.0);
                s.camera.cut = i == 0;
                let t = Instant::now();
                let cb = gpu.queue.commandBuffer().unwrap();
                r.render(&cb, &s, Some(&mut fx.over(&world)), None, &out);
                cb.commit();
                worst = worst.max(t.elapsed().as_secs_f32() * 1000.0);
                cb.waitUntilCompleted();
            }
            println!("{id:?}: смена {ms:.0} мс, худший кадр CPU {worst:.1} мс, видеопамять без уровня {low} МБ, с уровнем {} МБ", gpu.device.currentAllocatedSize() >> 20);
        }
        std::thread::sleep(std::time::Duration::from_secs(num("hold", 0.0) as u64));
        return;
    }
    if mode == "bench" {
        let cast = |home: Vec3, time: f32| {
            let mut a = stand::actors(&world, if story { &[] } else { &real.loose_trees }, home, time, num("bear", 0.0) > 0.0, key("slide").and_then(|v| v.parse().ok()));
            a.moving.clear();
            a
        };
        if id != LevelId::Free {
            r.set_level(&world, &real);
        }
        let frames = ints.first().copied().unwrap_or(240);
        let (w, h) = (ints.get(1).copied().unwrap_or(3024), ints.get(2).copied().unwrap_or(1964));
        for v in VIEWS.iter().filter(|v| v.name == which || (which == "all" && ["ridge", "forest", "village"].contains(&v.name))) {
            let v = &View { z: num("z", place.unwrap_or(v.z)), tod: tod_at(v), ..*v };
            bench(&gpu, &world, &mut r, &mut fx, v, frames, w, h, num("speed", 14.0), &cast);
        }
        return;
    }
    let (w, h) = (ints.first().copied().unwrap_or(1920), ints.get(1).copied().unwrap_or(1080));
    let warm = num("warm", 100.0) as usize;
    for v in VIEWS.iter().filter(|v| which.split(',').any(|w| w == v.name) || which == "all") {
        let tod = tod_at(v);
        let z0 = num("z", place.unwrap_or(v.z));
        let mut spot = (z0, num("side", v.side));
        if let Some(i) = key("near").and_then(|n| real.stage.iter().filter(|i| format!("{:?}", i.kind) == n).min_by_key(|i| world.route.iter().map(|p| i.pos.distance(*p) as u32).min())) {
            let k = world.route.partition_point(|p| p.z < i.pos.z).min(world.route.len() - 1);
            spot = (i.pos.z + num("ahead", 0.0), i.pos.x - world.route[k].x);
            let part = (i.pos.z - world.route[0].z) / (world.route[world.route.len() - 1].z - world.route[0].z);
            println!("{:?} в {:?}, доля пути {part:.2}, ближняя лампа (включение, м) {:?}", i.kind, i.pos, world.lamps.iter().min_by(|a, b| a.pos.distance(i.pos).total_cmp(&b.pos.distance(i.pos))).map(|l| (l.on_at, l.pos.distance(i.pos))));
        }
        let (z0, side) = spot;
        let mut s = state(&world, v, z0, side, tod, 0.0);
        if let Some(e) = key("eye") {
            let n: Vec<f32> = e.split(',').filter_map(|v| v.parse().ok()).collect();
            let base = s.pose.pos(core3d::rig::Bone::Board);
            s.camera.eye = base + vec3(n[0], n[1], n[2]);
            s.camera.dir = (base + vec3(n[3], n[4], n[5]) - s.camera.eye).normalize();
        }
        fx.reset();
        let home = s.pose.pos(core3d::rig::Bone::Board);
        let data = if story { stand::level(&world, home) } else { real.clone() };
        if story || id != LevelId::Free {
            let t = Instant::now();
            r.set_level(&world, &data);
            println!("смена уровня {:.0} мс", t.elapsed().as_secs_f32() * 1000.0);
        }
        let out = gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
        // Камера немного едет: так видно, что история и векторы движения согласованы.
        let drift = num("drift", 0.0);
        let run = num("run", 13.0);
        let mut queue = VecDeque::new();
        for i in 0..warm {
            // Кадры сняты на ходу, последний приходится на исходную точку: так виден и след, и работа сглаживания.
            let mut q = if run > 0.0 { state(&world, v, z0 - run * (warm - 1 - i) as f32 / 60.0, side, tod, 0.0) } else { s };
            q.time = i as f32 / 60.0;
            q.dt = 1.0 / 60.0;
            q.camera.cut = i == 0;
            if story || key("bear").is_some() || key("slide").is_some() {
                let mut a = stand::actors(&world, if story { &data.loose_trees } else { &[] }, home, q.time, num("bear", 0.0) > 0.0, key("slide").and_then(|v| v.parse().ok()));
                a.lights_taken = num("taken", 0.0) as u64;
                r.set_actors(&a);
            }
            q.velocity = q.velocity.normalize() * num("v", 14.0);
            q.camera.eye.x += drift * (i as f32 - warm as f32) / 60.0;
            let cb = gpu.queue.commandBuffer().unwrap();
            r.render(&cb, &q, use_fx.then_some(&mut fx.over(&world) as &mut dyn SceneEffects), None, &out);
            cb.commit();
            queue.push_back(cb);
            if queue.len() >= FRAMES_IN_FLIGHT {
                queue.pop_front().unwrap().waitUntilCompleted();
            }
        }
        queue.iter().for_each(|c| c.waitUntilCompleted());
        let name = key("name").unwrap_or(v.name.into());
        core3d::image::save_rgba8(format!("shots/gfx/{name}.png"), w as u32, h as u32, &gpu.read_rgba8(&out)).unwrap();
        let st = r.stats();
        println!("{name}: gpu {:.2} мс, треугольников {}, вызовов {}, рендер {:?}, z={} y={:.1}", st.gpu_ms, st.triangles, st.draws, st.render_size, v.z, s.camera.eye.y);
    }
}

fn state(world: &World, v: &View, z: f32, side: f32, tod: f32, time: f32) -> FrameState {
    let i = world.route.partition_point(|p| p.z < z).clamp(1, world.route.len() - 1);
    let (a, b) = (world.route[i - 1], world.route[i]);
    let x = a.x + (b.x - a.x) * ((z - a.z) / (b.z - a.z).max(0.01)) + side;
    let p = vec3(x, world.height(x, z), z);
    let n = world.normal(x, z);
    // Доска идёт под углом к склону и чуть закантована, как в референсе.
    let fwd = Quat::from_rotation_y(-0.56) * Vec3::Z;
    let right = n.cross(fwd).normalize();
    let fwd = right.cross(n).normalize();
    let root = Mat4::from_cols(right.extend(0.0), n.extend(0.0), fwd.extend(0.0), (p + n * 0.02).extend(1.0));
    let mut eye = p + v.eye;
    // Склон мира местами круче, чем в референсе: камера не должна уходить под снег.
    eye.y = eye.y.max(world.height(eye.x, eye.z) + 0.75);
    let look = p + v.look;
    FrameState {
        time,
        dt: 1.0 / 60.0,
        tod,
        camera: Camera { eye, dir: (look - eye).normalize(), up: Vec3::Y, fov_y: 2.0 * (1.0 / v.f).atan(), cut: false },
        pose: stand::pose(root),
        velocity: fwd * 14.0,
        contact: contact(&root),
        tumbling: false,
        wind: vec3(1.2, 0.0, 0.6),
        storm: 0.0,
    }
}

/// Доска скребёт снег пяточным кантом, как в референсах.
fn contact(root: &Mat4) -> BoardContact {
    let at = |z: f32| root.transform_point3(vec3(0.10, 0.0, z));
    BoardContact { grounded: true, tail: at(-0.70), nose: at(0.70), edge: 0.45, skid: 5.0, speed: 14.0, depth: 0.10, load: 1.3, impact: 0.0, groomed: 0.0, powder: 0.7, crash: 0.0, ice: 0.0 }
}

#[allow(clippy::too_many_arguments)]
fn bench(gpu: &Gpu, world: &World, r: &mut Renderer, fx: &mut fx::Fx, v: &View, frames: usize, w: usize, h: usize, speed: f32, cast: &dyn Fn(Vec3, f32) -> core3d::actors::Actors) {
    let out = gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget, MTLStorageMode::Private, false);
    fx.reset();
    let mut all: Vec<Stats> = vec![];
    let mut cpu = vec![];
    let mut queue = VecDeque::new();
    for i in 0..frames + 20 {
        let time = i as f32 / 120.0;
        let mut s = state(world, v, v.z + time * speed, v.side, v.tod, time);
        s.dt = 1.0 / 120.0;
        s.camera.cut = i == 0;
        s.velocity = s.velocity.normalize() * speed;
        r.set_actors(&cast(s.pose.pos(core3d::rig::Bone::Board), time));
        let t = Instant::now();
        let cb = gpu.queue.commandBuffer().unwrap();
        r.render(&cb, &s, Some(&mut fx.over(world)), None, &out);
        cb.commit();
        cpu.push(t.elapsed().as_secs_f32() * 1000.0);
        queue.push_back(cb);
        if !queue.is_empty() {
            queue.pop_front().unwrap().waitUntilCompleted();
            if i >= 20 {
                all.push(r.stats());
            }
        }
    }
    queue.iter().for_each(|c| c.waitUntilCompleted());
    let stat = |f: &dyn Fn(&Stats) -> f32| {
        let mut x: Vec<f32> = all.iter().map(f).collect();
        x.sort_unstable_by(f32::total_cmp);
        (x[0], x[x.len() / 10], x[x.len() / 2], x[x.len() * 95 / 100])
    };
    let g = stat(&|s| s.gpu_ms);
    println!("== {}: {}x{} -> {}x{}", v.name, all[0].render_size.0, all[0].render_size.1, w, h);
    println!("GPU мс: мин {:.2}  10% {:.2}  медиана {:.2}  95% {:.2}", g.0, g.1, g.2, g.3);
    for (i, n) in PASS_NAMES.iter().enumerate() {
        let on: Vec<f32> = all.iter().map(|s| s.passes[i]).filter(|v| *v > 0.0).collect();
        if !on.is_empty() {
            let q = stat(&|s| if s.passes[i] > 0.0 { s.passes[i] } else { f32::MAX });
            println!("  {n:<16} мин {:.2}  медиана {:.2}  ({}% кадров)", q.0, on.iter().copied().sum::<f32>() / on.len() as f32, on.len() * 100 / all.len());
        }
    }
    let q = stat(&|s| s.main_vertex_ms);
    println!("  вершины основного: мин {:.2} медиана {:.2}", q.0, q.2);
    cpu.drain(..20);
    cpu.sort_unstable_by(f32::total_cmp);
    println!("CPU мс: медиана {:.2}  95% {:.2}; треугольников {:.0}k, вызовов {}", cpu[cpu.len() / 2], cpu[cpu.len() * 95 / 100], stat(&|s| s.triangles as f32).2 / 1000.0, all[all.len() / 2].draws);
}
