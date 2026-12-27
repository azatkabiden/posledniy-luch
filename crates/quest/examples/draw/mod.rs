//! A simple drawing tool: balls with a depth buffer. Enough to judge a pose and a silhouette.
#![allow(dead_code)]
use core3d::actors::{BEAR_BONES, BearBone::*};
use core3d::glam::{Mat4, Vec3};

pub struct Img {
    pub w: usize,
    pub h: usize,
    px: Vec<Vec3>,
    z: Vec<f32>,
}
impl Img {
    pub fn new(w: usize, h: usize, c: Vec3) -> Self {
        Self { w, h, px: vec![c; w * h], z: vec![f32::MIN; w * h] }
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: Vec3) {
        self.ball(Vec3::new(x, y, 1e6), r, c, false);
    }
    /// Screen coordinates, `p.z` is nearer to the viewer when larger.
    pub fn ball(&mut self, p: Vec3, r: f32, c: Vec3, lit: bool) {
        let (x0, x1) = ((p.x - r).floor().max(0.0) as usize, (p.x + r).ceil().clamp(0.0, self.w as f32) as usize);
        let (y0, y1) = ((p.y - r).floor().max(0.0) as usize, (p.y + r).ceil().clamp(0.0, self.h as f32) as usize);
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = ((x as f32 + 0.5 - p.x) / r, (y as f32 + 0.5 - p.y) / r);
                let d = dx * dx + dy * dy;
                if d < 1.0 {
                    let n = (1.0 - d).sqrt();
                    let z = p.z + n * r;
                    let i = y * self.w + x;
                    if z > self.z[i] {
                        self.z[i] = z;
                        self.px[i] = if lit { c * (0.35 + 0.65 * (n * 0.55 - dy * 0.75 - dx * 0.2).clamp(0.0, 1.0)) } else { c };
                    }
                }
            }
        }
    }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), r: f32, c: Vec3) {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / r.max(0.5)).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
        }
    }
    pub fn save(&self, path: &str) {
        let b: Vec<u8> = self.px.iter().flat_map(|c| [c.x, c.y, c.z].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8).into_iter().chain([255])).collect();
        let path = format!("{}/../../shots/quest/{path}.png", env!("CARGO_MANIFEST_DIR"));
        core3d::image::save_rgba8(&path, self.w as u32, self.h as u32, &b).unwrap();
        println!("shots/quest/{}", path.rsplit('/').next().unwrap());
    }
}

/// An orthogonal view: `right` and `up` in the world, centre and scale.
#[derive(Clone, Copy)]
pub struct View {
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}
impl View {
    pub fn to(&self, p: Vec3) -> Vec3 {
        let d = p - self.at;
        Vec3::new(self.x + d.dot(self.right) * self.scale, self.y - d.dot(self.up) * self.scale, d.dot(self.right.cross(self.up)) * self.scale)
    }
    pub fn capsule(&self, img: &mut Img, a: Vec3, b: Vec3, ra: f32, rb: f32, c: Vec3) {
        let n = ((b - a).length() / (ra.min(rb) * 0.18)).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            img.ball(self.to(a.lerp(b, t)), (ra + (rb - ra) * t) * self.scale, c, true);
        }
    }
}

pub const FUR: Vec3 = Vec3::new(0.52, 0.33, 0.20);
const DARK: Vec3 = Vec3::new(0.30, 0.18, 0.12);

pub fn bear(img: &mut Img, v: &View, bones: &[Mat4; BEAR_BONES]) {
    let p = |b: core3d::actors::BearBone| bones[b as usize].w_axis.truncate();
    let at = |b: core3d::actors::BearBone, o: Vec3| bones[b as usize].transform_point3(o);
    let mut cap = |a: Vec3, b: Vec3, ra: f32, rb: f32, c: Vec3| v.capsule(img, a, b, ra, rb, c);
    // The body: rump, belly, chest with a hump at the withers.
    cap(at(Hips, Vec3::new(0.0, -0.06, -0.12)), at(Hips, Vec3::new(0.0, -0.05, 0.15)), 0.30, 0.32, FUR);
    cap(at(Hips, Vec3::new(0.0, -0.05, 0.15)), at(Spine, Vec3::new(0.0, -0.10, 0.1)), 0.32, 0.33, FUR);
    cap(at(Spine, Vec3::new(0.0, -0.10, 0.1)), at(Chest, Vec3::new(0.0, -0.08, 0.05)), 0.33, 0.34, FUR);
    cap(at(Chest, Vec3::new(0.0, -0.08, 0.05)), at(Chest, Vec3::new(0.0, -0.04, 0.28)), 0.34, 0.27, FUR);
    cap(at(Chest, Vec3::new(0.0, 0.16, 0.10)), at(Chest, Vec3::new(0.0, 0.12, 0.24)), 0.20, 0.18, FUR);
    cap(p(Neck), at(Head, Vec3::new(0.0, 0.0, -0.02)), 0.23, 0.17, FUR);
    cap(at(Head, Vec3::new(0.0, 0.02, 0.0)), at(Head, Vec3::new(0.0, 0.01, 0.10)), 0.165, 0.13, FUR);
    cap(at(Head, Vec3::new(0.0, -0.01, 0.12)), at(Head, Vec3::new(0.0, -0.03, 0.30)), 0.095, 0.065, DARK);
    cap(p(Jaw), at(Jaw, Vec3::new(0.0, -0.01, 0.17)), 0.06, 0.04, DARK);
    for e in [EarL, EarR] {
        cap(p(e), at(e, Vec3::new(0.0, 0.05, 0.0)), 0.055, 0.045, DARK);
    }
    for (s, (a, b, c, d)) in [(1.0f32, (ShoulderL, ElbowL, WristL, PawL)), (-1.0, (ShoulderR, ElbowR, WristR, PawR))] {
        let tint = if s > 0.0 { DARK } else { FUR * 1.15 };
        cap(p(a), p(b), 0.155, 0.115, tint);
        cap(p(b), p(c), 0.11, 0.08, tint);
        cap(p(c), p(d), 0.08, 0.075, tint);
        cap(p(d), at(d, Vec3::new(0.0, -0.01, 0.12)), 0.075, 0.05, DARK * 0.7);
    }
    for (s, (a, b, c, d)) in [(1.0f32, (ThighL, KneeL, HockL, FootL)), (-1.0, (ThighR, KneeR, HockR, FootR))] {
        let tint = if s > 0.0 { DARK } else { FUR * 1.15 };
        cap(p(a), p(b), 0.20, 0.135, tint);
        cap(p(b), p(c), 0.12, 0.075, tint);
        cap(p(c), p(d), 0.075, 0.075, tint);
        cap(p(d), at(d, Vec3::new(0.0, -0.01, 0.14)), 0.075, 0.05, DARK * 0.7);
    }
}
/// The line of the snow under the bear.
pub fn snow(img: &mut Img, v: &View, h: &dyn Fn(f32, f32) -> f32, half: f32) {
    let fwd = v.right;
    let n = (half * 40.0) as i32;
    for i in -n..=n {
        let q = v.at + fwd * (i as f32 / 40.0);
        let s = v.to(Vec3::new(q.x, h(q.x, q.z), q.z));
        img.dot(s.x, s.y, 1.2, Vec3::new(0.35, 0.5, 0.85));
    }
}
