//! Раскадровка движений в настоящем рендере: райдер, свет и снег как в игре.
//! `film сцена [камера] [с] [по] [кадров]`, камера: игра, бок, лев, перед, зад, верх; с плюсом крупно одежда, с минусом подол. Пишет shots/sim/film-*.png.
use core3d::frame::{Camera, FrameState};
use core3d::glam::{Vec2, Vec3};
use core3d::rig::Bone;
use core3d::level::{Character, Level, LevelId, RailKind, STORY};
use core3d::scene::World;
use fx::Fx;
use gfx::{RenderConfig, Renderer, RendererAssets};
use gpu::{Gpu, Texture, mtl::*};
use objc2::rc::autoreleasepool;
use sim::{Autopilot, Input, Sim};

const DT: f32 = 1.0 / 60.0;

fn cache() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LUCH_ROOT").unwrap_or(".".into())).join("cache")
}
fn assets() -> gfx::Assets {
    let m = models::load(&cache());
    RendererAssets {
        rider: m.rider,
        rider_shadow: m.rider_shadow,
        trees: m.trees,
        needles: gfx::Image { w: m.needles.w as usize, h: m.needles.h as usize, mips: m.needles.mips as usize, rgba: m.needles.rgba },
        props: m.props,
        bulb: m.bulb,
    }
    .with(gfx::StoryAssets { bear: m.bear, bear_shadow: m.bear_shadow, skier: m.skier, skier_shadow: m.skier_shadow, stage: m.stage, light_orb: m.light_orb, rail: Some(models::rail), ..Default::default() })
}

/// Трюк на главном трамплине вершины: руль, наклон, бочка, грэб, держать ли до конца.
fn stunt(name: &str) -> Option<(f32, f32, f32, bool, bool)> {
    Some(match name {
        "назад" => (0.0, -1.0, 0.0, false, false),
        "вперёд" => (0.0, 1.0, 0.0, false, false),
        "бочка" => (0.0, 0.0, 1.0, false, false),
        "корк" => (1.0, -1.0, 1.0, false, false),
        "двойное" => (0.0, -1.0, 0.0, false, true),
        "назад+грэб" => (0.0, -1.0, 0.0, true, false),
        _ => return None,
    })
}
/// Перила: `труба`, `бокс`, `бревно`, `крыша`, `мост`; с хвостом `х` поперёк.
fn beam(name: &str, l: &Level) -> Option<usize> {
    let kind = match name.trim_end_matches('х') {
        "труба" => RailKind::Steel,
        "бокс" => RailKind::Box,
        "бревно" => RailKind::Log,
        "крыша" | "мост" => RailKind::Edge,
        _ => return None,
    };
    l.data.rails.iter().position(|r| r.kind == kind && (kind != RailKind::Edge || (r.width > 1.0) == name.starts_with("мост")))
}

type Drive = Box<dyn FnMut(f32, &FrameState, &World) -> Input>;
/// Откуда ехать: точка, направление и скорость, и что нажимать.
struct Scene {
    start: f32,
    speed: f32,
    span: (f32, f32),
    drive: Drive,
}

fn scene(name: &str, l: &Level) -> Scene {
    let w = &l.world;
    let none = Input::default();
    let at = |p: f32, speed: f32, span: (f32, f32), drive: Drive| Scene { start: p, speed, span, drive };
    // Самый высокий трамплин на маршруте и разгон перед ним.
    let kick = world::level_jumps(l.data.id, w).into_iter().filter(|j| j.on_route).max_by(|a, b| if l.data.id == LevelId::Free { a.height.total_cmp(&b.height) } else { a.lip.z.total_cmp(&b.lip.z) }).expect("трамплин");
    let run = w.progress(kick.lip) - 26.0 / 8.0 / w.route.len() as f32;
    let left = move |f: &FrameState| (kick.lip - f.pose.pos(Bone::Board)).dot(Vec3::new(kick.dir.x, 0.0, kick.dir.y));
    let jump = move |f: &FrameState| left(f) > 0.0 && left(f) < 11.0 && left(f) > f.contact.speed * 0.10;
    let trick = move |steer: f32, pitch: f32, grab: bool| -> Drive {
        Box::new(move |_, f, _| {
            let near = left(f) < 6.0 && left(f) > -9.0;
            Input { jump: jump(f), steer: if near { steer } else { 0.0 }, pitch: if near && left(f) < 5.0 { pitch } else { 0.0 }, grab: grab && left(f) < 0.5, ..none }
        })
    };
    if let Some((steer, pitch, roll, grab, hold)) = stunt(name) {
        let mut up = 0.0;
        let run = run - 1.0 / w.route.len() as f32;
        return at(run, 16.0, (1.9, 4.4), Box::new(move |_, f, _| {
            up = if f.contact.grounded { 0.0 } else { up + DT };
            let press = left(f) < 5.0 && left(f) > -30.0 && (up < 0.25 || hold);
            let k = press as u8 as f32;
            Input { jump: jump(f), steer: steer * k, pitch: if left(f) < 3.0 { pitch * k } else { 0.0 }, roll: roll * k, grab: grab && up > 0.3, ..none }
        }));
    }
    if beam(name, l).is_some() {
        let across = name.ends_with('х');
        let mut on = 0.0;
        return at(-2.0, 12.0, (1.0, 3.2), Box::new(move |_, f, _| {
            on = if !f.contact.grounded && (f.contact.load == 0.0) { on + DT } else { 0.0 };
            Input { pitch: if across && on > 0.12 { -1.0 } else { 0.0 }, ..none }
        }));
    }
    match name {
        "дуги" => at(0.62, 14.0, (0.2, 3.4), Box::new(move |t, _, _| Input { steer: if (t * 0.62).fract() < 0.5 { 1.0 } else { -1.0 }, ..none })),
        "целина" => at(0.12, 12.0, (0.2, 3.4), Box::new(move |t, _, _| Input { steer: if (t * 0.62).fract() < 0.5 { 1.0 } else { -1.0 }, ..none })),
        "ровно" => at(0.62, 12.0, (0.5, 5.0), Box::new(move |_, _, _| none)),
        "разгон" => at(0.62, 14.0, (0.2, 4.0), Box::new(move |t, _, _| Input { pitch: if t < 2.0 { 1.0 } else { -1.0 }, ..none })),
        "олли" => at(run, 12.0, (1.0, 3.6), trick(0.0, 0.0, false)),
        "инди" => at(run, 14.0, (1.4, 3.6), trick(0.0, 0.0, true)),
        "мелон" => at(run, 14.0, (1.4, 3.6), trick(0.0, 0.01, true)),
        "нос" => at(run, 14.0, (1.4, 3.6), Box::new(move |_, f, _| Input { jump: jump(f), grab: left(f) < 0.5, pitch: if left(f) < 0.5 { 0.6 } else { 0.0 }, ..none })),
        "хвост" => at(run, 14.0, (1.4, 3.6), Box::new(move |_, f, _| Input { jump: jump(f), grab: left(f) < 0.5, pitch: if left(f) < 0.5 { -0.6 } else { 0.0 }, ..none })),
        "спин" => at(run, 14.0, (1.2, 3.8), trick(1.0, 0.0, false)),
        "сальто" => at(run, 15.0, (1.2, 3.8), trick(0.0, -1.0, false)),
        "падение" => {
            // Прямо в дерево.
            at(0.45, 13.0, (0.2, 5.2), Box::new(move |_, _, _| none))
        }
        "финиш" => at(0.985, 9.0, (0.5, 12.0), {
            let mut auto = Autopilot::new(w);
            Box::new(move |_, f, w| auto.input(w, f))
        }),
        "старт" => at(-1.0, 0.0, (0.2, 4.0), Box::new(move |t, _, _| Input { pitch: if t > 1.0 && t < 2.5 { 1.0 } else { 0.0 }, ..none })),
        n => {
            let p = n.parse().expect("сцена или доля маршрута");
            let mut auto = Autopilot::new(w);
            at(p, 14.0, (0.5, 5.0), Box::new(move |_, f, w| auto.input(w, f)))
        }
    }
}

/// Близкая камера вокруг райдера: направление взгляда относительно движения.
fn close(f: &FrameState, cam: &str, dir: Vec3) -> Camera {
    // Плюс в конце имени: крупный план одежды, минус: крупно подол и колени.
    let big = cam.ends_with(['+', '-']);
    let c = attention(f, cam);
    let r = dir.cross(Vec3::Y);
    let from = match cam.trim_end_matches(['+', '-']) {
        "бок" => r * 0.95 + dir * 0.3 + Vec3::Y * 0.12,
        "лев" => r * -0.95 + dir * 0.3 + Vec3::Y * 0.12,
        "перед" => dir + r * 0.25 + Vec3::Y * 0.15,
        "верх" => Vec3::Y - dir * 0.5,
        _ => -dir + r * 0.15 + Vec3::Y * 0.22,
    }
    .normalize();
    let look = -from;
    Camera { eye: c + from * if big { 3.2 } else { 4.6 }, dir: look, up: Vec3::Y, fov_y: if big { 0.42 } else { 0.50 }, cut: false }
}
fn attention(f: &FrameState, cam: &str) -> Vec3 {
    match cam.chars().last() {
        Some('+') => f.pose.pos(Bone::Chest) + Vec3::Y * 0.08,
        Some('-') => f.pose.pos(Bone::Pelvis),
        _ => f.pose.pos(Bone::Board).lerp(f.pose.pos(Bone::Chest), 0.55),
    }
}

fn main() {
    let arg = |i: usize| std::env::args().nth(i);
    let name = arg(1).unwrap_or("дуги".into());
    let cams = arg(2).unwrap_or("игра".into());
    let story = stunt(&name).is_some() || ["труба", "бокс", "бревно", "крыша", "мост"].iter().any(|n| name.starts_with(n));
    let id = match std::env::var("LEVEL").ok().and_then(|v| v.parse::<usize>().ok()) {
        Some(i) => STORY.get(i).copied().unwrap_or_default(),
        None if !story => LevelId::Free,
        None if stunt(&name).is_some() => LevelId::Summit,
        None => LevelId::Sawmill,
    };
    let mut level = world::load_level(&cache(), id);
    let world = &mut level.world;
    if name == "кадр" {
        return framing(world);
    }
    if name == "падение" {
        // Ствол на пути: точка, где райдер будет через секунду с небольшим.
        let mut s = Sim::new(world);
        s.teleport(world, 0.45, 13.0);
        let mut f = s.update(world, &Input::default(), DT);
        for _ in 0..70 {
            f = s.update(world, &Input::default(), DT);
        }
        let p = f.pose.pos(Bone::Board);
        let mut t = world.trees[0];
        for q in &world.trees {
            if xz(q.pos).distance(xz(p)) < xz(t.pos).distance(xz(p)) {
                t = *q;
            }
        }
        t.pos = Vec3::new(p.x + 0.05, world.height(p.x, p.z) - 0.1, p.z);
        world.trees.push(t);
        world.colliders.push(core3d::scene::Collider::Cylinder { base: t.pos, radius: 0.28, height: 8.0 });
    }
    let level = level;
    let world = &level.world;
    let sc = scene(&name, &level);
    let (from, to) = (arg(3).and_then(|v| v.parse().ok()).unwrap_or(sc.span.0), arg(4).and_then(|v| v.parse().ok()).unwrap_or(sc.span.1));
    let count: usize = arg(5).and_then(|v| v.parse().ok()).unwrap_or(12);
    let cols = if count > 6 { count.div_ceil(count.div_ceil(4)) } else { count.min(3) };
    let gpu = Gpu::new();
    let mut renderer = Renderer::with_level(&gpu, world, &level.data, assets(), RenderConfig { scale: 1.0, ..RenderConfig::default() });
    let mut fx = Fx::new(&gpu, world);
    fx.level(&level.data);
    // `RIDER=ski` снимает лыжника.
    let who = if std::env::var("RIDER").is_ok_and(|v| v == "ski") { Character::Skier } else { Character::Snowboarder };
    renderer.set_rider(who);
    for cam in cams.split(',') {
        let game = cam == "игра";
        let (tw, th) = if game { (640, 360) } else { (440, 440) };
        renderer.resize(tw, th);
        fx.reset();
        let target: Texture = gpu.texture(MTLPixelFormat::BGRA8Unorm, tw, th, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
        let mut sc = scene(&name, &level);
        let mut s = Sim::with(world, who);
        s.set_level(&level.data);
        // Первый грэб без наклона это инди, второй мелон.
        if sc.start >= 0.0 {
            s.teleport(world, sc.start, sc.speed);
        }
        if let Some(r) = beam(&name, &level) {
            let p = &level.data.rails[r].points;
            let t = p[1] - p[0];
            let t = Vec3::new(t.x, 0.0, t.z).normalize();
            s.place_at(world, p[0] - t * 14.0, t, sc.speed);
        }
        if name == "мелон" {
            s.next_grab();
        }
        let mut f = s.update(world, &Input::default(), DT);
        let rows = count.div_ceil(cols);
        let mut sheet = vec![0u8; cols * tw * rows * th * 4];
        let (mut k, mut i) = (0, 0);
        let mut dir = Vec3::Z;
        while k < count {
            let t = i as f32 * DT;
            i += 1;
            f = s.update(world, &(sc.drive)(t, &f, world), DT);
            fx.ski(s.ski_contact(&f));
            fx.grind(s.grind().map(|g| fx::Grind { kind: g.kind, pos: g.pos, tangent: g.tangent, speed: g.speed }));
            let v = Vec3::new(f.velocity.x, 0.0, f.velocity.z);
            if i < 3 && v.length() > 1.0 {
                dir = v.normalize();
            } else if v.length() > 1.0 {
                dir = (dir + (v.normalize() - dir) * 0.05).normalize();
            }
            if t < from - 1.0 {
                continue;
            }
            let mut view = f;
            if !game {
                view.camera = close(&f, cam, dir);
            }
            let e = &mut view.camera.eye;
            e.y = e.y.max(world.height(e.x, e.z) + 0.4);
            view.camera.dir = if game { view.camera.dir } else { (attention(&f, cam) - *e).normalize() };
            view.camera.cut |= t < from - 1.0 + DT;
            autoreleasepool(|_| {
                let cb = gpu.queue.commandBuffer().unwrap();
                renderer.render(&cb, &view, Some(&mut fx), None, &target);
                cb.commit();
                cb.waitUntilCompleted();
            });
            if t + 1e-4 >= from + (to - from) * k as f32 / (count - 1).max(1) as f32 {
                let px = gpu.read_rgba8(&target);
                let (cx, cy) = (k % cols, k / cols);
                for y in 0..th {
                    let o = ((cy * th + y) * cols * tw + cx * tw) * 4;
                    sheet[o..o + tw * 4].copy_from_slice(&px[y * tw * 4..(y + 1) * tw * 4]);
                }
                k += 1;
                println!("{name}/{cam} {t:.2} с: {}", info(&s, &f));
            }
        }
        std::fs::create_dir_all("shots/sim").and(std::fs::create_dir_all("shots/ski")).unwrap();
        let path = format!("shots/{}/film-{name}-{cam}.png", if who == Character::Skier { "ski" } else { "sim" });
        core3d::image::save_rgba8(&path, (cols * tw) as u32, (rows * th) as u32, &sheet).unwrap();
        println!("{path}");
    }
}

fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

struct Look {
    size: f32,
    head: f32,
    sky: f32,
    x: f32,
}
/// Композиция по всему спуску: средние по корзинам скорости.
fn framing(w: &World) {
    let (mut s, mut a) = (Sim::new(w), Autopilot::new(w));
    let mut f = s.update(w, &Input::default(), DT);
    let mut bins = [[0.0f32; 7]; 6];
    while !s.finished() && f.time < 400.0 {
        a.cruise = 15.5 + 6.0 * (f.time * 0.1).sin();
        let i = a.input(w, &f);
        f = s.update(w, &i, DT);
        if s.air_time() > 0.0 || f.tumbling {
            continue;
        }
        let l = look(&f);
        let b = &mut bins[(f.contact.speed / 4.0).min(5.0) as usize];
        for (a, v) in b.iter_mut().zip([1.0, l.size, l.size * l.size, l.head, l.sky, (l.x - 0.5).abs(), f.camera.eye.y - w.height(f.camera.eye.x, f.camera.eye.z)]) {
            *a += v;
        }
    }
    for (i, b) in bins.iter().enumerate().filter(|b| b.1[0] > 0.0) {
        let m = b.map(|v| v / b[0]);
        println!(
            "{:>2}+ м/с, {:.0} с: рост {:.1}±{:.1}%, голова {:.0}%, горизонт {:.0}%, от центра {:.1}%, камера над снегом {:.2} м",
            i * 4,
            b[0] * DT,
            m[1] * 100.0,
            (m[2] - m[1] * m[1]).max(0.0).sqrt() * 100.0,
            m[3] * 100.0,
            m[4] * 100.0,
            m[5] * 100.0,
            m[6]
        );
    }
}

/// Композиция кадра: рост райдера, где голова, горизонт и сам он по ширине.
fn look(f: &FrameState) -> Look {
    let c = &f.camera;
    let r = c.dir.cross(c.up).normalize();
    let u = r.cross(c.dir);
    let on = |p: Vec3| {
        let q = p - c.eye;
        let k = q.dot(c.dir) * (c.fov_y * 0.5).tan() * 2.0;
        Vec2::new(0.5 + q.dot(r) / k * 9.0 / 16.0, 0.5 - q.dot(u) / k)
    };
    let feet = on(f.pose.pos(Bone::Pelvis));
    let body = Bone::ALL.iter().filter(|b| !format!("{b:?}").starts_with("Scarf")).map(|&b| on(f.pose.pos(b)).y);
    let (top, bottom) = body.fold((1.0f32, 0.0f32), |(a, b), y| (a.min(y), b.max(y)));
    let head = on(f.pose.pos(Bone::Pom));
    let flat = Vec3::new(c.dir.x, 0.0, c.dir.z).normalize();
    let hor = on(c.eye + flat * 1000.0);
    Look { size: bottom - top, head: head.y, sky: hor.y, x: feet.x }
}

fn info(s: &Sim, f: &FrameState) -> String {
    let l = look(f);
    format!(
        "{:.1} м/с, кант {:.0}°, рост {:.0}%, голова {:.0}%, горизонт {:.0}%, x {:.0}%, полёт {:.2}, трюк {:.0}/{:.0}/{:.0}, хват {:.2}{}{}",
        f.contact.speed,
        f.contact.edge.to_degrees(),
        l.size * 100.0,
        l.head * 100.0,
        l.sky * 100.0,
        l.x * 100.0,
        s.air_time(),
        s.trick().0.to_degrees(),
        s.trick().1.to_degrees(),
        s.turns().2.to_degrees(),
        s.grab(),
        s.grind().map_or(String::new(), |g| format!(", перила {:.0}% наклон {:.2} поперёк {:.1}", g.at * 100.0, g.lean, g.side)),
        if f.tumbling { ", кувырок" } else { "" }
    )
}
