//! A rough picture through the game camera on the real slope: a check of the frame composition.
//! `view t0 step` -> shots/sim/view.png (a 4×3 grid).
use core3d::frame::FrameState;
use core3d::glam::{Vec2, Vec3};
use core3d::rig::{BIND, Bone};
use core3d::scene::{Collider, World};
use sim::{Autopilot, Input, Sim};

const W: usize = 480;
const H: usize = 270;
const COLS: usize = 4;
const ROWS: usize = 3;

struct Shot<'a> {
    rgb: &'a mut [u8],
    z: Vec<f32>,
    at: (usize, usize),
    eye: Vec3,
    f: Vec3,
    r: Vec3,
    u: Vec3,
    k: f32,
}
impl Shot<'_> {
    fn put(&mut self, x: i32, y: i32, z: f32, c: Vec3) {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 || z >= self.z[y as usize * W + x as usize] {
            return;
        }
        self.z[y as usize * W + x as usize] = z;
        let i = ((self.at.1 * H + y as usize) * W * COLS + self.at.0 * W + x as usize) * 3;
        for (a, v) in c.to_array().into_iter().enumerate() {
            self.rgb[i + a] = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    fn project(&self, p: Vec3) -> Option<Vec3> {
        let q = p - self.eye;
        let z = q.dot(self.f);
        (z > 0.1).then(|| Vec3::new(W as f32 / 2.0 + q.dot(self.r) / z * self.k, H as f32 / 2.0 - q.dot(self.u) / z * self.k, z))
    }
    fn ball(&mut self, p: Vec3, r: f32, c: Vec3) {
        let Some(q) = self.project(p) else { return };
        let n = (r / q.z * self.k).max(0.6);
        for y in (q.y - n) as i32..=(q.y + n) as i32 {
            for x in (q.x - n) as i32..=(q.x + n) as i32 {
                let (dx, dy) = ((x as f32 - q.x) / n, (y as f32 - q.y) / n);
                if dx * dx + dy * dy <= 1.0 {
                    self.put(x, y, q.z - r, c * (0.75 - 0.35 * dy));
                }
            }
        }
    }
    fn cone(&mut self, base: Vec3, r: f32, h: f32, c: Vec3) {
        let (Some(a), Some(b)) = (self.project(base), self.project(base + Vec3::Y * h)) else { return };
        for y in b.y.max(0.0) as i32..=a.y.min(H as f32) as i32 {
            let t = ((y as f32 - b.y) / (a.y - b.y).max(0.5)).clamp(0.0, 1.0);
            let n = r * t / a.z * self.k;
            for x in (a.x - n) as i32..=(a.x + n) as i32 {
                self.put(x, y, a.z, c);
            }
        }
    }
}

fn paint(rgb: &mut [u8], at: (usize, usize), w: &World, f: &FrameState) {
    let c = &f.camera;
    let r = c.dir.cross(c.up).normalize();
    let mut s = Shot { rgb, z: vec![1e9; W * H], at, eye: c.eye, f: c.dir, r, u: r.cross(c.dir), k: H as f32 / 2.0 / (c.fov_y / 2.0).tan() };
    let height = |p: Vec3| {
        let q = Vec2::new(p.x, p.z);
        if w.near.contains(q) { w.near.bilinear(q) } else { w.far.bilinear(q) }
    };
    for y in 0..H {
        for x in 0..W {
            let d = (s.f + s.r * ((x as f32 - W as f32 / 2.0) / s.k) + s.u * ((H as f32 / 2.0 - y as f32) / s.k)).normalize();
            let sky = Vec3::new(0.95, 0.65, 0.45).lerp(Vec3::new(0.35, 0.35, 0.6), (d.y * 2.5).clamp(0.0, 1.0));
            let mut t = 0.3;
            let mut col = sky;
            let mut z = 1e8;
            while t < 6000.0 {
                let p = c.eye + d * t;
                let gap = p.y - height(p);
                if gap < 0.002 * t {
                    let q = Vec2::new(p.x, p.z);
                    let n = if w.near.contains(q) { w.near.normal(q) } else { w.far.normal(q) };
                    let l = 0.35 + 0.65 * n.dot(Vec3::new(-0.5, 0.5, 0.5).normalize()).max(0.0);
                    let grid = if t < 60.0 && ((p.x / 2.0).fract().abs() < 0.04 || (p.z / 2.0).fract().abs() < 0.04) { 0.9 } else { 1.0 };
                    col = (Vec3::new(0.85, 0.85, 0.95) * l * grid).lerp(sky, (t / 4000.0).min(0.8));
                    z = t * d.dot(s.f);
                    break;
                }
                t += (gap * 0.4).max(0.01 * t).max(0.02);
            }
            s.put(x as i32, y as i32, z, col);
        }
    }
    for t in &w.trees {
        if (t.pos - c.eye).length() < 500.0 {
            s.cone(t.pos, t.height * 0.2, t.height, Vec3::new(0.10, 0.22, 0.16) * (1.0 + (t.yaw * 5.0).sin() * 0.25));
        }
    }
    for o in &w.colliders {
        let Collider::Box { center, half, .. } = *o else { continue };
        if (center - c.eye).length() < 200.0 {
            for i in 0..60 {
                let a = |k: usize| ((i * k) % 7) as f32 / 3.0 - 1.0;
                s.ball(center + half * Vec3::new(a(1), a(3), a(5)), 0.6, Vec3::new(0.5, 0.3, 0.2));
            }
        }
    }
    use Bone::*;
    let p = &f.pose;
    let mut rod = |a: Vec3, b: Vec3, r: f32, c: Vec3| {
        for i in 0..=14 {
            s.ball(a.lerp(b, i as f32 / 14.0), r, c);
        }
    };
    let pt = |b: Bone, v: Vec3| p.bones[b as usize].transform_point3(v - BIND[b as usize]);
    let (o, d, n) = (Vec3::new(1.0, 0.45, 0.12), Vec3::new(0.16, 0.17, 0.25), Vec3::splat(0.08));
    rod(pt(Board, Vec3::new(0.0, 0.0, -0.7)), pt(Board, Vec3::new(0.0, 0.0, 0.7)), 0.07, Vec3::new(0.1, 0.5, 0.5));
    for (f, s, t, u, e, h) in [(FootF, ShinF, ThighF, UpperArmF, ForeArmF, HandF), (FootB, ShinB, ThighB, UpperArmB, ForeArmB, HandB)] {
        rod(p.pos(f), p.pos(s), 0.08, d);
        rod(p.pos(s), p.pos(t), 0.10, d);
        rod(p.pos(u), p.pos(e), 0.07, o);
        rod(p.pos(e), p.pos(h), 0.06, o);
        rod(p.pos(h), p.pos(h), 0.06, n);
    }
    rod(p.pos(Pelvis), pt(Chest, Vec3::new(0.03, 1.30, 0.0)), 0.16, o);
    rod(pt(Pack, Vec3::new(0.21, 1.02, 0.0)), pt(Pack, Vec3::new(0.21, 1.28, 0.0)), 0.11, Vec3::new(0.3, 0.33, 0.2));
    rod(pt(Head, Vec3::new(0.02, 1.57, 0.0)), pt(Head, Vec3::new(0.02, 1.6, 0.0)), 0.12, Vec3::new(0.9, 0.85, 0.75));
    rod(p.pos(Scarf0), p.pos(Scarf6), 0.03, Vec3::new(0.9, 0.05, 0.08));
}

fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let (start, step) = (a.first().copied().unwrap_or(1.0), a.get(1).copied().unwrap_or(20.0));
    let w = world::load(&std::path::PathBuf::from(std::env::var_os("LUCH_ROOT").unwrap_or(".".into())).join("cache"));
    let (mut s, mut p) = (Sim::new(&w), Autopilot::new(&w));
    let mut rgb = vec![0u8; W * COLS * H * ROWS * 3];
    let dt = 1.0 / 60.0;
    let mut f = s.update(&w, &Input::default(), dt);
    let (mut i, mut k) = (0, 0);
    while k < COLS * ROWS {
        if i as f32 * dt >= start + k as f32 * step {
            paint(&mut rgb, (k % COLS, k / COLS), &w, &f);
            k += 1;
        }
        let input = p.input(&w, &f);
        f = s.update(&w, &input, dt);
        i += 1;
    }
    std::fs::create_dir_all("shots/sim").unwrap();
    let out = std::fs::File::create("shots/sim/view.png").unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(out), (W * COLS) as u32, (H * ROWS) as u32);
    e.set_color(png::ColorType::Rgb);
    e.write_header().unwrap().write_image_data(&rgb).unwrap();
}
