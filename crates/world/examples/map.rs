//! Pictures for checking the world by eye: `cargo run -p world --release --example map [what]`.
//! Writes to shots/world: maps from above, the route profile, panoramas.
use core3d::atmosphere::{Atmosphere, lamp_level, smooth, sun_azimuth};
use core3d::image::save_rgba8;
use core3d::noise::{fbm2, hash2i, noise2};
use core3d::level::{EventKind, LevelData, RailKind, STORY, StageProp};
use core3d::scene::{PropKind, World};
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;
use std::path::Path;

struct Img {
    w: usize,
    h: usize,
    px: Vec<Vec3>,
}
impl Img {
    fn new(w: usize, h: usize, f: impl Fn(usize, usize) -> Vec3 + Sync) -> Self {
        Self { w, h, px: (0..w * h).into_par_iter().map(|k| f(k % w, k / w)).collect() }
    }
    fn put(&mut self, x: i32, y: i32, c: Vec3, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let p = &mut self.px[y as usize * self.w + x as usize];
            *p = p.lerp(c, a);
        }
    }
    fn dot(&mut self, p: Vec2, r: f32, c: Vec3) {
        let k = r.ceil() as i32 + 1;
        for j in -k..=k {
            for i in -k..=k {
                let q = vec2((p.x as i32 + i) as f32, (p.y as i32 + j) as f32);
                self.put(q.x as i32, q.y as i32, c, (r + 0.5 - (q - p).length()).clamp(0.0, 1.0));
            }
        }
    }
    fn line(&mut self, a: Vec2, b: Vec2, r: f32, c: Vec3) {
        let n = (b - a).length().ceil().max(1.0) as i32;
        for i in 0..=n {
            self.dot(a.lerp(b, i as f32 / n as f32), r, c);
        }
    }
    fn save(&self, path: &str) {
        let b: Vec<u8> = self.px.iter().flat_map(|c| [q(c.x), q(c.y), q(c.z), 255]).collect();
        save_rgba8(path, self.w as u32, self.h as u32, &b).unwrap();
        println!("{path}");
    }
}
fn q(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0) as u8
}

const LIT: Vec3 = Vec3::new(1.0, 0.90, 0.78);
const DARK: Vec3 = Vec3::new(0.30, 0.38, 0.62);

/// A view from above: Z to the right (down the slope), +X up, `m` metres per pixel. What to draw
/// over the terrain: trails, jumps, the level's contents.
struct Marks<'a> {
    trails: Vec<Vec<Vec2>>,
    jumps: Vec<world::Jump>,
    level: Option<&'a LevelData>,
}

fn top(w: &World, marks: &Marks, z0: f32, z1: f32, m: f32, name: &str) {
    let lo = w.near.origin;
    let (iw, ih) = (((z1 - z0) / m) as usize, (w.near.size().x / m) as usize);
    let to = |p: Vec3| vec2((p.z - z0) / m, (lo.x + w.near.size().x - p.x) / m);
    let sun = (sun_azimuth() + Vec3::Y * 0.55).normalize();
    let mut img = Img::new(iw, ih, |i, j| {
        let p = vec2(lo.x + w.near.size().x - j as f32 * m, z0 + i as f32 * m);
        let (h, _) = w.near.bspline(p);
        let n = w.near.normal(p);
        let s = w.surface_at(p.x, p.y);
        let vis = smooth((0.30 - w.sun_horizon.bilinear(p)) / 0.12);
        let mut c = DARK.lerp(LIT, (n.dot(sun).max(0.0) * 1.35 * (0.45 + 0.55 * vis)).min(1.0)) * (0.45 + 0.55 * s.sky as f32 / 255.0);
        let (s, ice) = s.split();
        c = c.lerp(vec3(0.30, 0.24, 0.22), s.rock as f32 / 255.0 * 0.9).lerp(vec3(0.25, 0.55, 0.72), ice as f32 / 255.0 * 0.8);
        c = c.lerp(c * vec3(0.80, 1.0, 1.1), s.groomed as f32 / 255.0);
        if w.lamp_map.contains(p) {
            c += vec3(1.0, 0.55, 0.2) * (w.lamp_map.bilinear(p) * 0.12).min(0.6);
        }
        let k = (h / 10.0).fract();
        if k < 0.35 * m / 1.0 * w.near.bspline(p).1.length() / 3.5 + 0.02 { c * 0.82 } else { c }
    });
    for t in &w.trees {
        img.dot(to(t.pos), t.height * 0.13 / m, vec3(0.06, 0.17, 0.12).lerp(vec3(0.25, 0.4, 0.36), t.snow * 0.5));
    }
    for t in &marks.trails {
        for s in t.windows(2) {
            img.line(to(vec3(s[0].x, 0.0, s[0].y)), to(vec3(s[1].x, 0.0, s[1].y)), 0.3, vec3(0.1, 0.5, 0.9));
        }
    }
    for r in w.route.windows(2) {
        img.line(to(r[0]), to(r[1]), 0.6, vec3(0.9, 0.1, 0.1));
    }
    for j in &marks.jumps {
        let side = vec3(j.dir.y, 0.0, -j.dir.x) * j.half_width;
        img.line(to(j.lip - side), to(j.lip + side), 1.0, vec3(1.0, 0.0, 0.8));
    }
    for c in &w.cables {
        img.line(to(c.a), to(c.b), 0.2, Vec3::ZERO);
    }
    for p in &w.props {
        let (r, c) = match p.kind {
            PropKind::CabinSmall => (3.4, vec3(0.6, 0.2, 0.05)),
            PropKind::CabinLarge => (5.0, vec3(0.7, 0.25, 0.05)),
            PropKind::Chapel => (5.0, vec3(0.9, 0.7, 0.1)),
            PropKind::LiftStation => (5.0, vec3(0.2, 0.2, 0.5)),
            PropKind::LampPost => (0.6, vec3(1.0, 0.9, 0.3)),
            PropKind::RockA | PropKind::RockB | PropKind::RockC => (p.scale, vec3(0.2, 0.15, 0.15)),
            PropKind::Bridge => (4.0, vec3(0.9, 0.5, 0.0)),
            PropKind::LiftChair => (0.3, Vec3::ZERO),
            _ => (0.8, vec3(0.4, 0.1, 0.5)),
        };
        img.dot(to(p.pos), r / m, c);
    }
    if let Some(l) = marks.level {
        for p in &l.stage {
            let (r, c) = match p.kind {
                StageProp::Gate => (2.5, vec3(1.0, 0.8, 0.0)),
                StageProp::SawmillHall => (8.0, vec3(0.5, 0.25, 0.1)),
                StageProp::SawmillShed => (4.5, vec3(0.5, 0.25, 0.1)),
                StageProp::LogStack => (2.5, vec3(0.7, 0.4, 0.1)),
                StageProp::IceBlock => (1.6, vec3(0.2, 0.8, 1.0)),
                StageProp::Beacon => (1.5, vec3(1.0, 0.3, 0.0)),
                StageProp::Den => (3.6, vec3(0.2, 0.0, 0.0)),
                StageProp::KickerLip | StageProp::RopeBridge => continue,
                _ => (1.2, vec3(0.7, 0.0, 0.7)),
            };
            img.dot(to(p.pos), r / m, c);
        }
        for r in &l.rails {
            let c = match r.kind {
                RailKind::Steel => vec3(0.0, 0.2, 1.0),
                RailKind::Box => vec3(0.5, 0.0, 0.9),
                RailKind::Log => vec3(0.75, 0.3, 0.0),
                RailKind::Edge => vec3(0.0, 0.0, 0.0),
            };
            for s in r.points.windows(2) {
                img.line(to(s[0]), to(s[1]), 1.1 / m, c);
            }
        }
        for e in &l.events {
            match e.kind {
                EventKind::TreeFall { tree, dir } => {
                    let t = &l.loose_trees[tree as usize];
                    let tip = t.pos + vec3(dir.x, 0.0, dir.y) * t.height;
                    img.line(to(t.pos), to(tip), 0.8 / m, vec3(0.0, 0.6, 0.0));
                    img.dot(to(t.pos), 1.6 / m, vec3(0.0, 0.8, 0.0));
                }
                EventKind::Crossing { from, to: b, .. } => img.line(to(from), to(b), 0.8 / m, vec3(1.0, 0.4, 0.0)),
                EventKind::LogRoll { from, dir, .. } => img.line(to(from), to(from + vec3(dir.x, 0.0, dir.y) * 40.0), 0.8 / m, vec3(1.0, 0.4, 0.0)),
                EventKind::BearStart { from, .. } => img.dot(to(from), 2.0 / m, vec3(1.0, 0.0, 0.0)),
                _ => {}
            }
        }
        for p in &l.lights {
            img.dot(to(*p), 1.0 / m, vec3(1.0, 1.0, 0.0));
        }
        for c in &l.checkpoints {
            img.dot(to(c.pos), 2.0 / m, vec3(1.0, 0.0, 0.0));
        }
    }
    img.save(name);
}

fn far_map(w: &World, name: &str) {
    let g = &w.far;
    let sun = (sun_azimuth() + Vec3::Y * 0.6).normalize();
    let near = &w.near;
    let mut img = Img::new(1000, 1000, |i, j| {
        let p = g.origin + vec2(32000.0 - 32.0 * i as f32, 32.0 * (999 - j) as f32);
        let n = if near.contains(p) { near.normal(p) } else { g.normal(p) };
        let h = g.bilinear(p);
        let lit = n.dot(sun).max(0.0);
        let mut c = DARK.lerp(LIT, (lit * 1.3).min(1.0));
        c = c.lerp(vec3(0.35, 0.28, 0.26) * (0.5 + lit), smooth((0.76 - n.y) / 0.14));
        c = c.lerp(vec3(0.12, 0.25, 0.2), 0.6 * forest(p, h, n.y));
        if h < -60.0 { c.lerp(vec3(0.4, 0.6, 0.9), 0.3) } else { c }
    });
    let to = |p: Vec3| vec2((g.origin.x + 32000.0 - p.x) / 32.0, 999.0 - (p.z - g.origin.y) / 32.0);
    for r in w.route.windows(2) {
        img.line(to(r[0]), to(r[1]), 0.5, vec3(0.9, 0.0, 0.0));
    }
    img.save(name);
    let top = g.data.iter().copied().fold(f32::MIN, f32::max);
    println!("distant mountains: highest point {top:.0} m");
}

/// A made-up forest on the distant slopes, for these pictures only.
fn forest(p: Vec2, h: f32, ny: f32) -> f32 {
    smooth((noise2(p / 260.0 + 2.0, 5) - 0.36) / 0.22) * smooth((480.0 + 260.0 * (noise2(p / 700.0, 6) - 0.5) - h) / 160.0) * smooth((ny - 0.74) / 0.12) * smooth((h + 78.0) / 14.0)
}

fn profile(w: &World, jumps: &[world::Jump], name: &str) {
    let (iw, ih) = (1800usize, 760usize);
    let mut img = Img::new(iw, ih, |_, _| Vec3::splat(0.97));
    let (from, end) = (w.spawn.z, (w.finish.z - w.spawn.z) * 1.05);
    let x = |z: f32| (z - from) / end * iw as f32;
    let tall = 720.0 / (w.spawn.y - w.finish.y + 40.0);
    for d in (0..=40).step_by(5) {
        let y = ih as f32 - 20.0 - d as f32 * 9.0;
        img.line(vec2(0.0, y), vec2(iw as f32, y), 0.1, Vec3::splat(if d % 10 == 0 { 0.6 } else { 0.85 }));
    }
    for j in jumps.iter().filter(|j| j.on_route) {
        img.line(vec2(x(j.lip.z), 0.0), vec2(x(j.lip.z), ih as f32), 0.3, vec3(1.0, 0.6, 0.9));
    }
    let p: Vec<(f32, f32, f32)> = samples(w);
    for s in p.windows(2) {
        let y = |h: f32| 20.0 + (w.spawn.y - h) * tall * 0.48;
        img.line(vec2(x(s[0].0), y(s[0].1)), vec2(x(s[1].0), y(s[1].1)), 1.2, vec3(0.1, 0.2, 0.5));
        let y = |g: f32| ih as f32 - 20.0 - g * 9.0;
        img.line(vec2(x(s[0].0), y(s[0].2)), vec2(x(s[1].0), y(s[1].2)), 0.8, vec3(0.85, 0.2, 0.1));
    }
    img.save(name);
}
/// (z, height, slope in degrees along the path), one per metre.
fn samples(w: &World) -> Vec<(f32, f32, f32)> {
    let mut v = vec![];
    for s in w.route.windows(2) {
        let d = vec2(s[1].x - s[0].x, s[1].z - s[0].z);
        let len = d.length();
        for k in 0..len as i32 {
            let p = vec2(s[0].x, s[0].z) + d * k as f32 / len;
            let (h, g) = w.near.bspline(p);
            v.push((p.y, h, (-g.dot(d / len)).atan().to_degrees()));
        }
    }
    v
}

struct Cam {
    ro: Vec3,
    u: Vec3,
    v: Vec3,
    f: Vec3,
    zoom: f32,
}
impl Cam {
    fn new(ro: Vec3, yaw: f32, pitch: f32, zoom: f32) -> Self {
        let f = vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
        let u = f.cross(Vec3::Y).normalize();
        Self { ro, u, v: u.cross(f), f, zoom }
    }
    fn ray(&self, x: f32, y: f32, w: usize, h: usize) -> Vec3 {
        let q = vec2(2.0 * x - w as f32, h as f32 - 2.0 * y) / h as f32;
        (self.f * self.zoom + self.u * q.x + self.v * q.y).normalize()
    }
    fn project(&self, p: Vec3, w: usize, h: usize) -> Option<(Vec2, f32)> {
        let d = p - self.ro;
        let z = d.dot(self.f);
        (z > 0.4).then(|| (vec2(w as f32 + d.dot(self.u) / z * self.zoom * h as f32, h as f32 - d.dot(self.v) / z * self.zoom * h as f32) * 0.5, z))
    }
}

fn sky(a: &Atmosphere, rd: Vec3) -> Vec3 {
    let e = rd.y.max(0.0);
    let s = rd.dot(a.sun_dir()).max(0.0);
    let ss = |x: f32, y: f32, v: f32| smooth((v - x) / (y - x));
    let mut c = a.mid.lerp(a.horizon, 0.35 + 0.65 * s * s).lerp(a.mid, ss(0.0, 0.18, e));
    c = c.lerp(a.zenith, ss(0.06, 0.62, e)) + a.glow * s.powi(14) * 0.45 + a.sun_color * 0.3 * s.powi(140);
    let uv = vec2(rd.x, rd.z) / (e + 0.10);
    let n = fbm2(uv * vec2(0.55, 1.5) + 3.0, 5, 0);
    c.lerp(a.cloud_dark.lerp(a.cloud_lit, s.powi(3)), ss(0.5, 0.8, n) * ss(0.015, 0.12, e) * 0.6)
}
fn tone(c: Vec3) -> Vec3 {
    let f = |x: f32| ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0).powf(1.0 / 2.2);
    vec3(f(c.x), f(c.y), f(c.z))
}

fn tod_at(z: f32) -> f32 {
    let k = [(0.0, 0.0), (1100.0, 0.25), (2500.0, 0.65), (3600.0, 1.0)];
    let i = k.windows(2).position(|w| z <= w[1].0).unwrap_or(2);
    (k[i].1 + (k[i + 1].1 - k[i].1) * (z - k[i].0) / (k[i + 1].0 - k[i].0)).clamp(0.0, 1.0)
}

fn pano(w: &World, level: Option<&LevelData>, eye: Vec3, yaw: f32, pitch: f32, tod: f32, name: &str) {
    let (iw, ih) = (1440usize, 810usize);
    let cam = Cam::new(eye, yaw, pitch, 1.75);
    let a = Atmosphere::at(tod);
    let sun = a.sun_dir();
    let fog = |c: Vec3, rd: Vec3, t: f32| {
        let s = rd.dot(sun).max(0.0);
        let k = 0.0021;
        let dy = rd.y * t * k;
        let od = a.fog_density * t * (1.0 - (-dy.min(3.0)).exp()) / if dy.abs() < 1e-4 { 1e-4 } else { dy } * (-(eye.y - 300.0) * 0.0009).exp();
        c.lerp(a.fog.lerp(a.fog_sun, s.powi(5)), 1.0 - (-od.max(0.0)).exp())
    };
    let shade = |p: Vec3, n: Vec3, albedo: Vec3, t: f32, near: bool| {
        let hz = if near { w.sun_horizon.bilinear(vec2(p.x, p.z)) } else { w.far_sun_horizon.bilinear(vec2(p.x, p.z)) };
        let vis = smooth((a.sun_tan - hz) / 0.02 + 0.5);
        let nl = n.dot(sun);
        let wrap = 0.65 * nl.max(0.0) + 0.35 * ((nl + 0.28) / 1.28).max(0.0);
        let sky = if near { w.surface_at(p.x, p.z).sky as f32 / 255.0 } else { 1.0 };
        let mut c = albedo * (a.sun_color * wrap * vis / std::f32::consts::PI + a.amb_down.lerp(a.amb_up, 0.5 + 0.5 * n.y) * sky);
        if near && w.lamp_map.contains(vec2(p.x, p.z)) {
            c += albedo * vec3(1.0, 0.5, 0.18) * w.lamp_map.bilinear(vec2(p.x, p.z)) / std::f32::consts::PI * lamp_level(tod, 0.6 + 0.35 * ((p.z - 2550.0) / 1100.0).clamp(0.0, 1.0));
        }
        let _ = t;
        c
    };
    let hit: Vec<(Vec3, f32)> = (0..iw * ih)
        .into_par_iter()
        .map(|k| {
            let rd = cam.ray((k % iw) as f32 + 0.5, (k / iw) as f32 + 0.5, iw, ih);
            let height = |p: Vec2, t: f32| {
                if w.near.contains(p) { if t < 60.0 { w.near.bspline(p).0 } else { w.near.bilinear(p) } } else { w.far.bspline(p).0 }
            };
            let (mut t, mut prev) = (0.3f32, 0.0f32);
            let mut found = false;
            while t < 26000.0 {
                let p = eye + rd * t;
                if p.y > 3200.0 && rd.y > 0.0 {
                    break;
                }
                if !w.far.contains(vec2(p.x, p.z)) {
                    break;
                }
                let d = p.y - height(vec2(p.x, p.z), t);
                if d < 0.0 {
                    let (mut lo, mut hi) = (prev, t);
                    for _ in 0..14 {
                        let m = 0.5 * (lo + hi);
                        let p = eye + rd * m;
                        if p.y < height(vec2(p.x, p.z), m) { hi = m } else { lo = m }
                    }
                    t = hi;
                    found = true;
                    break;
                }
                prev = t;
                t += (d * 0.35).max(0.0035 * t).max(0.03);
            }
            if !found {
                let mut c = sky(&a, rd);
                if a.sun_tan > 0.0 && rd.dot(sun) > 0.99988 {
                    c += a.sun_color * 5.0;
                }
                return (c, f32::MAX);
            }
            let p = eye + rd * t;
            let xz = vec2(p.x, p.z);
            let near = w.near.contains(xz);
            let mut n = if near { w.near.normal(xz) } else { w.far.normal(xz) };
            if near && t < 160.0 {
                // A hint of wind ridges, so the picture shows slope and scale.
                let r = |q: Vec2| noise2(vec2(q.x * 0.9 + q.y * 0.4, q.y * 2.2 - q.x * 0.9), 4) + 0.5 * noise2(q * 4.3, 5);
                let e = 0.12 + 0.004 * t;
                let k = 0.055 * (1.0 - t / 160.0);
                n = (n + vec3(r(xz - vec2(e, 0.0)) - r(xz + vec2(e, 0.0)), 0.0, r(xz - vec2(0.0, e)) - r(xz + vec2(0.0, e))) * k / (2.0 * e)).normalize();
            }
            let snow = vec3(0.9, 0.925, 0.96);
            let stone = vec3(0.13, 0.105, 0.11).lerp(vec3(0.25, 0.20, 0.19), noise2(vec2(p.y * 0.035, p.x * 0.004), 1));
            let mut albedo = snow;
            if near {
                let (s, ice) = w.surface_at(p.x, p.z).split();
                albedo = snow.lerp(stone, s.rock as f32 / 255.0).lerp(vec3(0.16, 0.42, 0.58), ice as f32 / 255.0);
            } else {
                let r = smooth((0.75 - n.y + 0.16 * (noise2(xz * 0.012, 2) - 0.5) + 0.10 * (noise2(xz * 0.05, 3) - 0.5)) / 0.14);
                albedo = albedo.lerp(stone, r);
                let f = forest(xz, p.y, n.y);
                let cell = (xz / 11.0).floor();
                if f > hash2i(cell.x as i32, cell.y as i32, 9) {
                    albedo = vec3(0.10, 0.14, 0.15);
                }
            }
            (fog(shade(p, n, albedo, t, near), rd, t), t)
        })
        .collect();
    let mut img = Img { w: iw, h: ih, px: hit.iter().map(|h| h.0).collect() };
    let mut depth: Vec<f32> = hit
        .iter()
        .enumerate()
        .map(|(k, h)| if h.1 == f32::MAX { h.1 } else { h.1 * cam.ray((k % iw) as f32 + 0.5, (k / iw) as f32 + 0.5, iw, ih).dot(cam.f) })
        .collect();
    // Firs as tiers of cones, props as boxes: scale and silhouette are what matter.
    let mut order: Vec<usize> = (0..w.trees.len()).collect();
    order.sort_by(|a, b| w.trees[*b].pos.distance_squared(eye).total_cmp(&w.trees[*a].pos.distance_squared(eye)));
    for i in order {
        let t = &w.trees[i];
        let Some((foot, z)) = cam.project(t.pos, iw, ih) else { continue };
        let Some((tip, _)) = cam.project(t.pos + Vec3::Y * t.height, iw, ih) else { continue };
        let px = foot.y - tip.y;
        if z < 1.5 || px < 1.0 || foot.x < -200.0 || foot.x > iw as f32 + 200.0 {
            continue;
        }
        let d = (t.pos - eye).normalize();
        let hz = w.sun_horizon.bilinear(vec2(t.pos.x, t.pos.z));
        let vis = smooth((a.sun_tan - hz + 0.4 * t.height / 200.0) / 0.03 + 0.5);
        for y in tip.y.max(0.0).ceil() as i32..=(foot.y.min(ih as f32 - 1.0)) as i32 {
            let k = (y as f32 - tip.y) / px;
            let tier = (k * 11.0).fract();
            let half = 0.21 * px * k.powf(0.9) * (0.62 + 0.38 * tier) + 0.4;
            for x in (foot.x - half).max(0.0) as i32..=(foot.x + half).min(iw as f32 - 1.0) as i32 {
                let id = y as usize * iw + x as usize;
                if depth[id] < z {
                    continue;
                }
                let side = (x as f32 - foot.x) / half;
                let n = (cam.u * side - cam.f * (1.0 - side * side).max(0.0).sqrt() + Vec3::Y * 0.4).normalize();
                let sn = if tier < 0.45 * t.snow + 0.1 { 0.8 } else { 0.06 };
                let albedo = vec3(0.035, 0.06, 0.045).lerp(vec3(0.85, 0.9, 0.95), sn);
                let nl = ((n.dot(sun) + 0.3) / 1.3).max(0.0);
                let c = albedo * (a.sun_color * nl * vis * 0.32 + a.amb_up * 0.8 + vec3(1.0, 0.5, 0.18) * t.lamp * lamp_level(tod, 0.7) * 0.3 * (0.5 + 0.5 * n.dot(t.lamp_dir)).max(0.0));
                img.px[id] = fog(c, d, z);
                depth[id] = z;
            }
        }
    }
    let staged = level.into_iter().flat_map(|l| &l.stage).filter_map(|p| {
        use StageProp::*;
        let (half, c) = match p.kind {
            SawmillHall => return None,
            SawmillShed => (vec3(2.75, 2.1, 4.8), vec3(0.2, 0.1, 0.05)),
            LogStack => (vec3(2.5, 1.1, 1.6), vec3(0.3, 0.16, 0.08)),
            IceBlock => (Vec3::splat(1.0) * p.scale, vec3(0.3, 0.6, 0.8)),
            Den => (vec3(3.1, 1.15, 2.4), vec3(0.1, 0.08, 0.07)),
            Gate => (vec3(4.5, 0.15, 0.15), vec3(0.3, 0.15, 0.05)),
            Beacon => (vec3(0.4, 0.7, 0.4), vec3(0.9, 0.3, 0.05)),
            Groomer => (vec3(2.1, 1.45, 3.4), vec3(0.6, 0.1, 0.05)),
            _ => (vec3(0.3, 0.5, 0.3), vec3(0.4, 0.1, 0.1)),
        };
        let lift = if p.kind == Gate { 4.9 } else { half.y };
        Some((p.pos + Vec3::Y * lift, p.yaw, half, c))
    });
    // You ride through the hall, so it is drawn from its colliders.
    let halls = level.into_iter().flat_map(|l| l.stage.iter().filter(|p| p.kind == StageProp::SawmillHall)).flat_map(|p| {
        w.colliders.iter().filter_map(move |c| match *c {
            core3d::scene::Collider::Box { center, half, yaw } if center.distance(p.pos) < 11.0 => Some((center, yaw, half, vec3(0.2, 0.1, 0.05))),
            _ => None,
        })
    });
    let boxes: Vec<(Vec3, f32, Vec3, Vec3)> = w
        .props
        .iter()
        .filter_map(|p| {
            use PropKind::*;
            let (half, c) = match p.kind {
                CabinSmall => (vec3(2.5, 2.2, 3.0), vec3(0.2, 0.1, 0.05)),
                CabinLarge => (vec3(4.0, 3.0, 5.0), vec3(0.2, 0.1, 0.05)),
                Chapel => (vec3(3.0, 3.5, 5.0), vec3(0.3, 0.2, 0.12)),
                LiftStation => (vec3(3.0, 2.2, 5.0), vec3(0.15, 0.12, 0.1)),
                LiftPylon => (vec3(0.25, 4.5, 0.25), vec3(0.1, 0.1, 0.1)),
                LiftChair => (vec3(0.9, 0.3, 0.3), vec3(0.1, 0.1, 0.1)),
                RockA | RockB | RockC => (Vec3::splat(0.5 * p.scale), vec3(0.18, 0.15, 0.15)),
                Bridge => (vec3(7.0, 0.3, 1.2), vec3(0.2, 0.1, 0.05)),
                FallenLog => (vec3(2.5, 0.2, 0.2), vec3(0.2, 0.1, 0.05)),
                LampPost => return None,
                _ => (vec3(0.4, 0.4, 0.4), vec3(0.2, 0.1, 0.05)),
            };
            (p.pos.distance(eye) < 700.0).then_some((p.pos + Vec3::Y * half.y, p.yaw, half, c))
        })
        .chain(staged)
        .chain(halls)
        .collect();
    let cells: Vec<Option<(f32, Vec3)>> = (0..iw * ih)
        .into_par_iter()
        .map(|k| {
            let rd = cam.ray((k % iw) as f32 + 0.5, (k / iw) as f32 + 0.5, iw, ih);
            let mut best: Option<(f32, Vec3)> = None;
            for (c, yaw, half, col) in &boxes {
                let (s, co) = yaw.sin_cos();
                let l = |v: Vec3| vec3(co * v.x - s * v.z, v.y, s * v.x + co * v.z);
                let (o, d) = (l(eye - *c), l(rd));
                let (a1, b1) = ((-*half - o) / d, (*half - o) / d);
                let (lo, hi) = (a1.min(b1), a1.max(b1));
                let (t0, t1) = (lo.max_element(), hi.min_element());
                if t0 < t1 && t0 > 0.0 {
                    let z = t0 * rd.dot(cam.f);
                    if best.is_none_or(|b| z < b.0) {
                        let n = if lo.y >= t0 { Vec3::Y } else if lo.x >= t0 { vec3(co * -d.x.signum(), 0.0, s * d.x.signum()) } else { vec3(-s * d.z.signum(), 0.0, -co * d.z.signum()) };
                        let col = if n.y > 0.5 { vec3(0.85, 0.9, 0.95) } else { *col };
                        let mut e = col * (a.sun_color * n.dot(sun).max(0.0) / std::f32::consts::PI + a.amb_up);
                        if half.x > 2.0 && half.y > 1.0 && n.y < 0.5 {
                            // Windows: a warm band, to make the facades visible in the evening.
                            let q = o + d * t0;
                            if q.y > -0.6 && q.y < 0.6 && (q.x * 0.9 + q.z * 0.9).rem_euclid(2.4) < 1.0 {
                                e += vec3(1.0, 0.5, 0.17) * 2.2 * lamp_level(tod, 0.62);
                            }
                        }
                        best = Some((z, fog(e, rd, t0)));
                    }
                }
            }
            best
        })
        .collect();
    for (k, c) in cells.iter().enumerate() {
        if let Some((z, c)) = c {
            if *z < depth[k] {
                (img.px[k], depth[k]) = (*c, *z);
            }
        }
    }
    let mut thread = |a: Vec3, b: Vec3, sag: f32, r: f32, c: Vec3, beads: usize| {
        let n = 60;
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let p = a.lerp(b, u) - Vec3::Y * 4.0 * sag * u * (1.0 - u);
            let bead = beads > 0 && i % (n / beads).max(1) == 2;
            if let Some((s, z)) = cam.project(p, iw, ih) {
                let k = s.y as i32 * iw as i32 + s.x as i32;
                if s.x > 0.0 && s.y > 0.0 && s.x < iw as f32 && s.y < ih as f32 && depth[k as usize] > z {
                    img.dot(s, if bead { (55.0 / z).clamp(0.6, 4.0) } else { (r * 1400.0 / z).min(3.0) }, if bead { vec3(3.0, 1.8, 0.8) } else { c });
                }
            }
        }
    };
    for g in &w.garlands {
        if g.a.distance(eye) < 400.0 && tod > 0.6 {
            thread(g.a, g.b, g.sag, 0.008, Vec3::splat(0.02), 13);
        }
    }
    for c in &w.cables {
        thread(c.a, c.b, c.sag, c.radius, Vec3::splat(0.03), 0);
    }
    for p in w.props.iter().filter(|p| p.kind == PropKind::LampPost && p.pos.distance(eye) < 500.0) {
        let pole = p.pos + vec3(p.yaw.cos(), 0.0, -p.yaw.sin()) * 0.42;
        thread(pole, pole + Vec3::Y * 3.2, 0.0, 0.06, vec3(0.03, 0.015, 0.01), 0);
    }
    for r in level.into_iter().flat_map(|l| &l.rails) {
        for s in r.points.windows(2) {
            thread(s[0], s[1], 0.0, 0.5 * r.width.max(0.1), vec3(0.05, 0.07, 0.12), 0);
        }
    }
    for l in level.into_iter().flat_map(|l| &l.lights) {
        if let Some((s, z)) = cam.project(*l, iw, ih).filter(|p| p.0.x > 0.0 && p.0.y > 0.0 && p.0.x < iw as f32 && p.0.y < ih as f32) {
            if depth[s.y as usize * iw + s.x as usize] > z {
                img.dot(s, (260.0 / z).clamp(1.0, 9.0), vec3(4.0, 3.2, 1.0));
            }
        }
    }
    for l in &w.lamps {
        if let Some((s, z)) = cam.project(l.pos, iw, ih) {
            if s.x > 0.0 && s.y > 0.0 && s.x < iw as f32 && s.y < ih as f32 && depth[s.y as usize * iw + s.x as usize] > z {
                img.dot(s, (170.0 / z).clamp(0.7, 9.0), l.color * (0.1 + 3.0 * lamp_level(tod, l.on_at)));
            }
        }
    }
    img.px.iter_mut().for_each(|c| *c = tone(*c * a.exposure));
    img.save(name);
}

fn levels(only: Option<usize>, pano_too: bool) {
    for (k, id) in STORY.into_iter().chain([core3d::level::LevelId::Park]).enumerate().filter(|(k, _)| only.is_none_or(|o| o == *k + 1)) {
        let t = std::time::Instant::now();
        let core3d::level::Level { world: w, data } = world::load_level(Path::new("cache"), id);
        let took = t.elapsed().as_secs_f32();
        let g = samples(&w);
        let run: Vec<f32> = g.iter().map(|s| s.2).collect();
        println!(
            "{} in {took:.2} s: drop {:.0} m ({:.0} → {:.0}), path {:.0} m, slope {:.1}..{:.1}°, average {:.1}°\n  {} trees + {} falling, {} props, {} lamps, {} colliders, {} rails over {:.0} m, {} lights, {} events",
            id.title(), w.spawn.y - w.finish.y, w.spawn.y, w.finish.y, w.route.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>(), run.iter().copied().fold(90.0, f32::min),
            run.iter().copied().fold(-90.0, f32::max), run.iter().sum::<f32>() / run.len() as f32, w.trees.len(), data.loose_trees.len(), w.props.len() + data.stage.len(), w.lamps.len(), w.colliders.len(),
            data.rails.len(), data.rails.iter().flat_map(|r| r.points.windows(2)).map(|s| s[0].distance(s[1])).sum::<f32>(), data.lights.len(), data.events.len()
        );
        let name = |s: &str| format!("shots/world/levels/{}-{s}.png", k + 1);
        let marks = Marks { trails: world::level_trails(id), jumps: world::level_jumps(id, &w), level: Some(&data) };
        let z0 = w.spawn.z;
        top(&w, &marks, z0 - 60.0, z0 + 1060.0, 0.8, &name("top-a"));
        top(&w, &marks, z0 + 1000.0, z0 + 2120.0, 0.8, &name("top-b"));
        profile(&w, &marks.jumps, &name("profile"));
        if k == 0 {
            far_map(&w, &name("far"));
        }
        if !pano_too {
            continue;
        }
        let (a, b) = id.tod();
        for (i, (d, du, up, yaw, pitch)) in [(1.5, 0.0, 2.2, 0.0, -0.12), (420.0, 0.0, 2.2, 0.0, -0.14), (840.0, 0.0, 2.2, 0.0, -0.14), (1310.0, 0.0, 2.2, 0.0, -0.12), (1610.0, 0.0, 2.2, 0.0, -0.12), (600.0, 90.0, 80.0, -0.25, -0.35)].into_iter().enumerate() {
            let z = z0 + d;
            let j = w.route.iter().position(|p| p.z >= z).unwrap().max(1);
            let (p, dir) = (w.route[j], w.route[(j + 2).min(w.route.len() - 1)] - w.route[j - 1]);
            let x = p.x + du;
            pano(&w, Some(&data), vec3(x, w.height(x, z) + up, z), dir.x.atan2(dir.z) + yaw, pitch, a + (b - a) * d / 2000.0, &name(&format!("pano-{}", i + 1)));
        }
    }
}

fn main() {
    if let Some(a) = std::env::args().nth(1).filter(|a| a.starts_with("level")) {
        std::fs::create_dir_all("shots/world/levels").unwrap();
        return levels(a.trim_start_matches("levels").trim_start_matches("level").parse().ok(), std::env::args().nth(2).is_none());
    }
    let want = std::env::args().nth(1).unwrap_or_default();
    let on = |s: &str| want.is_empty() || want == s;
    let t = std::time::Instant::now();
    let w = world::load(Path::new("cache"));
    println!("world in {:.2} s: {} trees, {} props, {} lamps, {} colliders", t.elapsed().as_secs_f32(), w.trees.len(), w.props.len(), w.lamps.len(), w.colliders.len());
    let g = samples(&w);
    let run: Vec<f32> = g.iter().filter(|s| s.0 < 2500.0).map(|s| s.2).collect();
    println!(
        "drop {:.0} m, path {} m, slope before the village {:.1}..{:.1}°, average {:.1}°",
        w.spawn.y - w.finish.y, w.route.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>() as i32, run.iter().copied().fold(90.0, f32::min), run.iter().copied().fold(-90.0, f32::max), run.iter().sum::<f32>() / run.len() as f32
    );
    if on("top") {
        let marks = Marks { trails: world::side_trails(), jumps: world::jumps(&w), level: None };
        top(&w, &marks, -160.0, 3984.0, 2.0, "shots/world/top.png");
        top(&w, &marks, -100.0, 1300.0, 1.0, "shots/world/top-ridge.png");
        top(&w, &marks, 1150.0, 2550.0, 1.0, "shots/world/top-forest.png");
        top(&w, &marks, 2450.0, 3850.0, 1.0, "shots/world/top-village.png");
        far_map(&w, "shots/world/far.png");
        profile(&w, &marks.jumps, "shots/world/profile.png");
    }
    if on("pano") {
        let shot = |z: f32, du: f32, up: f32, yaw: f32, pitch: f32, name: &str| {
            let i = w.route.iter().position(|p| p.z >= z).unwrap();
            let (p, d) = (w.route[i], w.route[(i + 2).min(w.route.len() - 1)] - w.route[i - usize::from(i > 0)]);
            let x = p.x + du;
            pano(&w, None, vec3(x, w.height(x, p.z) + up, p.z), d.x.atan2(d.z) * 0.6 + yaw, pitch, tod_at(z), &format!("shots/world/pano-{name}.png"));
        };
        shot(0.0, 0.0, 2.3, 0.0, -0.08, "1-start");
        shot(430.0, 0.0, 2.3, 0.05, -0.08, "2-ridge");
        shot(620.0, 150.0, 2.3, -0.1, -0.05, "3-bowl");
        shot(1230.0, 0.0, 2.3, 0.0, -0.10, "4-forest-top");
        shot(1960.0, 0.0, 2.3, 0.0, -0.08, "5-forest");
        shot(2620.0, 0.0, 2.3, 0.0, -0.06, "6-village");
        shot(3480.0, 0.0, 2.3, 0.0, -0.04, "7-plaza");
        shot(200.0, 60.0, 90.0, 0.1, -0.22, "8-air");
        // From the stream gully towards the bridge: shows the walls and the gap under the deck.
        let b = w.props.iter().find(|p| p.kind == PropKind::Bridge).unwrap().pos;
        println!("gap under the bridge {:.1} m", b.y - w.height(b.x, b.z));
        let bed = world::side_trails().pop().unwrap();
        let p = *bed.iter().find(|p| p.y > b.z - 34.0).unwrap();
        pano(&w, None, vec3(p.x, w.height(p.x, p.y) + 2.0, p.y), (b.x - p.x).atan2(b.z - p.y), -0.12, tod_at(p.y), "shots/world/pano-9-stream.png");
    }
}
