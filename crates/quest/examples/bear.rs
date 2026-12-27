//! Storyboards of the bear in shots/quest: `cargo run -p quest --example bear [what]`.
#[path = "../tests/common/mod.rs"]
mod common;
mod draw;
use core3d::glam::{Vec2, Vec3};
use common::Doll;
use core3d::actors::Bear;
use core3d::level::{Character, Level};
use core3d::scene::Collider;
use draw::*;
use quest::gait::{Gait, Will};
use quest::{Quest, RideFacts};

const BACK: Vec3 = Vec3::new(0.86, 0.89, 0.95);

/// 12 phases of one stride: from the side and from the front.
fn gallop(name: &str, speed: f32, rate: f32) {
    let w = common::world(500.0, |_| 0.0, |_, z| -z * 0.25);
    let mut g = Gait::new(&w, Vec2::ZERO, 0.0);
    let (dt, mut v, mut course) = (1.0 / 240.0, 0.0f32, 0.0f32);
    let mut will = Will { ears: 0.8, ..Default::default() };
    let mut run = |g: &mut Gait, n: usize| {
        for _ in 0..n {
            v = (v + 7.0 * dt).min(speed);
            course += if v >= speed { rate * dt } else { 0.0 };
            will = Will { speed: v, course, rate: if v >= speed { rate } else { 0.0 }, ..will };
            g.step(&w, &will, dt);
        }
    };
    run(&mut g, 240 * 5);
    while !(g.phase < 0.02) {
        run(&mut g, 1);
    }
    let (cw, ch) = (400, 300);
    let mut img = Img::new(cw * 4, ch * 6, BACK);
    for k in 0..12 {
        while g.phase < k as f32 / 12.0 && !(k == 0) {
            run(&mut g, 1);
        }
        let b = g.body;
        let f = Vec3::new(b.yaw.sin(), 0.0, b.yaw.cos());
        let (i, j) = (k % 4, k / 4);
        // The view from the left: muzzle to the right. The front view is below.
        let side = View { at: b.pos - f * 0.2, right: f, up: Vec3::Y, x: (i * cw) as f32 + 200.0, y: (j * 2 * ch) as f32 + 235.0, scale: 150.0 };
        let front = View { at: b.pos, right: -f.cross(Vec3::Y), up: Vec3::Y, x: (i * cw) as f32 + 200.0, y: (j * 2 * ch + ch) as f32 + 235.0, scale: 150.0 };
        let bones = b.solve();
        if std::env::var_os("NUM").is_some() {
            let t = b.trunk();
            let d = |i: usize| { let v = b.foot[i] - b.hip(i, &t); format!("{:+.2}/{:+.2}={:.2}", v.z, v.y, v.length()) };
            println!("{k}: {:.3} {:04b} {} {} {} {}", g.phase, g.planted(), d(0), d(1), d(2), d(3));
        }
        for v in [side, front] {
            snow(&mut img, &v, &|x, z| w.height(x, z), 1.25);
            bear(&mut img, &v, &bones);
        }
        // Planted paws are marked red.
        for l in 0..4 {
            if g.planted() >> l & 1 == 1 {
                let p = side.to(b.foot[l]);
                img.dot(p.x, p.y + 14.0, 4.0, Vec3::new(0.9, 0.1, 0.1));
            }
        }
    }
    img.save(name);
}
/// A strip of frames: the bear in the world, seen from the side of its heading.
fn strip(name: &str, w: &core3d::scene::World, shots: &[(Bear, Vec3)]) {
    let (cw, ch, cols) = (420, 340, 4);
    let mut img = Img::new(cw * cols, ch * shots.len().div_ceil(cols), BACK);
    for (k, (b, rider)) in shots.iter().enumerate() {
        let f = (b.bones[0].z_axis.truncate() * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::Z);
        let ground = Vec3::new(b.pos.x, w.height(b.pos.x, b.pos.z), b.pos.z);
        let v = View { at: ground, right: f, up: Vec3::Y, x: ((k % cols) * cw) as f32 + 200.0, y: (k / cols * ch) as f32 + 285.0, scale: 108.0 };
        snow(&mut img, &v, &|x, z| w.height(x, z), 1.75);
        for c in &w.colliders {
            if let Collider::Box { center, half, yaw } = c
                && (*center - b.pos).length() < 4.0
            {
                let a = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * half.x;
                v.capsule(&mut img, *center - a, *center + a, half.y, half.y, Vec3::new(0.55, 0.45, 0.35));
            }
        }
        // The rider is only indicated: a column the height of a person.
        if (*rider - b.pos).length() < 2.6 {
            v.capsule(&mut img, *rider + Vec3::Y * 0.2, *rider + Vec3::Y * 1.6, 0.2, 0.16, Vec3::new(0.85, 0.3, 0.2));
        }
        bear(&mut img, &v, &b.bones);
    }
    img.save(name);
}
/// Plays the level through and films the bear at the moments `pick` chooses.
fn film(name: &str, l: &Level, speed: impl Fn(f32) -> f32, s0: f32, mut pick: impl FnMut(&Bear, f32) -> bool, n: usize) {
    let mut q = Quest::new(l, Character::Snowboarder);
    let mut d = Doll::new(l, s0);
    let dt = 1.0 / 120.0;
    let mut shots = Vec::new();
    for i in 0..120 * 90 {
        d.ride(l, speed(d.t), dt);
        let f = d.frame(l, dt);
        let a = q.update(l, &f, &RideFacts { progress: d.progress(l), ..Default::default() }, dt);
        if let Some(b) = a.bear.as_ref().filter(|_| std::env::var_os("LOG").is_some() && i % 30 == 0) {
            println!("{name} {:.2} s {:.0} gap {:.1} m, {:.1} m/s, threat {:.2}", d.t, d.s, b.gap, b.vel.length(), b.threat);
        }
        if let Some(b) = &a.bear
            && shots.len() < n
            && pick(b, i as f32 * dt)
        {
            shots.push((*b, d.pos));
        }
        while let Some(o) = q.take_order() {
            if std::env::var_os("LOG").is_some() {
                println!("{name} {:.2} {o:?}", d.t);
            }
        }
    }
    strip(name, &l.world, &shots);
}
/// A map of the chase from above: course, trees, the tracks of the rider and the bear, fallen pines.
fn map(l: &Level) {
    let m = 2.0;
    let (w, h) = (1800, 420);
    let mut img = Img::new(w, h, BACK);
    let to = |p: Vec3| (p.z * m + 10.0, 210.0 - p.x * m * 1.6);
    for c in &l.world.colliders {
        if let Collider::Cylinder { base, .. } = c {
            let p = to(*base);
            img.dot(p.0, p.1, 1.6, Vec3::new(0.25, 0.42, 0.3));
        }
    }
    let mut q = Quest::new(l, Character::Skier);
    let mut d = Doll::new(l, 0.0);
    let dt = 1.0 / 60.0;
    for i in 0..60 * 70 {
        d.ride(l, 13.0 + 3.0 * (d.t * 0.5).sin(), dt);
        let f = d.frame(l, dt);
        let a = q.update(l, &f, &RideFacts { progress: d.progress(l), ..Default::default() }, dt);
        let p = to(d.pos);
        img.dot(p.0, p.1, 1.0, Vec3::new(0.85, 0.3, 0.2));
        if let Some(b) = &a.bear {
            let p = to(b.pos);
            img.dot(p.0, p.1, 1.3, Vec3::new(0.35, 0.2, 0.1));
            if i % 60 == 0 {
                img.line(p, to(d.pos), 0.4, Vec3::new(0.6, 0.6, 0.7));
            }
        }
        for m in a.moving.iter() {
            let p = to(m.transform.w_axis.truncate());
            img.dot(p.0, p.1, 0.8, Vec3::new(0.7, 0.5, 0.1));
        }
        if d.s >= l.world.finish.z - 1.0 {
            for t in a.trees.iter() {
                img.line(to(t.transform.w_axis.truncate()), to(t.transform.transform_point3(Vec3::Y)), 1.2, Vec3::new(0.1, 0.3, 0.7));
            }
            break;
        }
    }
    img.save("map");
}
/// The fall of a pine: outlines of the trunk at equal intervals, seen along the course.
fn pine(l: &Level) {
    let mut q = Quest::new(l, Character::Snowboarder);
    let mut d = Doll::new(l, 200.0);
    let dt = 1.0 / 120.0;
    let root = l.data.loose_trees[0].pos;
    let mut img = Img::new(900, 640, BACK);
    let v = View { at: root, right: -Vec3::X, up: Vec3::Y, x: 180.0, y: 520.0, scale: 36.0 };
    snow(&mut img, &v, &|x, z| l.world.height(x, z), 20.0);
    let mut t0 = None;
    for i in 0..120 * 20 {
        d.ride(l, 13.0, dt);
        let f = d.frame(l, dt);
        let a = q.update(l, &f, &RideFacts { progress: d.progress(l), ..Default::default() }, dt);
        let t = *a.trees.iter().next().unwrap();
        if t.crack {
            t0 = Some(i);
            println!("crack: {:.1} m to the trunk", root.z - d.pos.z);
        }
        if t.impact > 0.0 {
            println!("impact {:.1} m/s after {:.2} s, {:.1} m to the trunk", t.impact, (i - t0.unwrap()) as f32 * dt, root.z - d.pos.z);
        }
        if let Some(s) = t0
            && (i - s) % 24 == 0
        {
            let k = ((i - s) as f32 / 480.0).min(1.0);
            v.capsule(&mut img, t.transform.w_axis.truncate(), t.transform.transform_point3(Vec3::Y), 0.12, 0.04, Vec3::new(0.3, 0.7, 0.4).lerp(Vec3::new(0.8, 0.25, 0.1), k) * 1.4);
        }
    }
    img.save("pine");
}
fn main() {
    let what = std::env::args().nth(1).unwrap_or_default();
    let on = |s: &str| what.is_empty() || what == s;
    for (name, speed, rate) in [("gallop", 13.0, 0.0), ("canter", 6.0, 0.0), ("walk", 1.5, 0.0), ("turn", 12.0, 0.8)] {
        if on(name) {
            gallop(name, speed, rate);
        }
    }
    let l = common::forest();
    if on("den") {
        let mut last = None;
        film("den", &l, |_| 12.0, 80.0, |_, t| {
            let t0 = *last.get_or_insert(t);
            t >= t0 + 0.25 && { last = Some(t); true }
        }, 16);
    }
    if on("jump") {
        let log = l.world.colliders.iter().find_map(|c| match c { Collider::Box { center, .. } => Some(*center), _ => None }).unwrap();
        let mut last = -9.0;
        film("jump", &l, |_| 13.0, 80.0, |b, _| {
            let z = b.pos.z - log.z;
            let go = z > -6.5 && z < 6.5 && z > last + 1.0;
            if go { last = z }
            go
        }, 12);
    }
    if on("lunge") {
        let (mut first, mut n) = (None, 0);
        film("lunge", &l, |t| if t < 12.0 { 13.0 } else { 0.0 }, 80.0, |b, t| {
            if b.gap < 5.6 && t > 5.0 { first.get_or_insert(t); }
            first.is_some_and(|t0| t >= t0 + n as f32 * 0.1) && { n += 1; true }
        }, 20);
    }
    if on("quit") {
        let mut last = 0.0;
        film("quit", &l, |_| 13.0, 640.0, |b, t| b.vel.length() < 12.5 && t > 7.5 && t > last + 0.6 && { last = t; true }, 20);
    }
    if on("map") {
        map(&l);
    }
    if on("pine") {
        pine(&l);
    }
}
