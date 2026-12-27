//! Shared parts of houses and props: materials, logs, windows, snow pillows, icicles.
use crate::{
    geo::{Geo, Paint, bake_ao, finish, hash1},
    sdf::*,
};
use core3d::{mesh::*, noise::noise3};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const SNOW: Material = Material { albedo: v(0.88, 0.91, 0.95), roughness: 0.75, snow: 1.0, emissive: 0.0, sheen: 0.0, sss: 0.30 };
pub const ICE: Material = Material { albedo: v(0.60, 0.72, 0.82), roughness: 0.24, snow: 0.0, emissive: 0.0, sheen: 0.0, sss: 0.70 };
pub const IRON: Material = Material::new(0.045, 0.042, 0.044, 0.42);
pub const BRASS: Material = Material::new(0.42, 0.24, 0.085, 0.34);
pub const DARK: Material = Material::new(0.014, 0.011, 0.010, 0.9);
/// Bark and log walls: grain along X or along Z.
pub const LOG: Paint = Paint::new(Material::new(0.115, 0.054, 0.027, 0.80), Material::new(0.285, 0.150, 0.074, 0.80), v(3.0, 19.0, 19.0));
pub const BEAM: Paint = Paint::new(Material::new(0.085, 0.042, 0.023, 0.78), Material::new(0.170, 0.088, 0.045, 0.78), v(9.0, 9.0, 9.0));
pub const PLANK: Paint = Paint::new(Material::new(0.150, 0.080, 0.042, 0.80), Material::new(0.300, 0.175, 0.095, 0.80), v(7.0, 7.0, 7.0));
/// Old weathered wood: grey-brown.
pub const GREY: Paint = Paint::new(Material::new(0.120, 0.088, 0.066, 0.85), Material::new(0.250, 0.190, 0.145, 0.85), v(8.0, 14.0, 8.0));
/// A fresh cut with rings.
pub const CUT: Paint = Paint::new(Material::new(0.400, 0.235, 0.115, 0.80), Material::new(0.580, 0.370, 0.195, 0.80), v(12.0, 12.0, 12.0));
pub const STONE: Paint = Paint::new(Material::new(0.110, 0.095, 0.088, 0.88), Material::new(0.265, 0.225, 0.200, 0.88), v(6.0, 6.0, 6.0));
/// Painted wood: doors, shutters.
pub const RED: Paint = Paint::new(Material::new(0.270, 0.050, 0.026, 0.62), Material::new(0.360, 0.078, 0.038, 0.62), v(8.0, 3.0, 8.0));
pub const TEAL: Paint = Paint::new(Material::new(0.032, 0.120, 0.115, 0.62), Material::new(0.052, 0.165, 0.150, 0.62), v(8.0, 3.0, 8.0));
/// Whitewashed casings and glazing bars.
pub const TRIM: Paint = Paint::new(Material::new(0.46, 0.39, 0.31, 0.7), Material::new(0.62, 0.55, 0.45, 0.7), v(5.0, 5.0, 5.0));

pub fn turn(at: Vec3, yaw: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), at)
}
pub fn place(at: Vec3, q: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(q, at)
}
pub fn glow(m: Material, e: f32) -> Material {
    Material { emissive: e, ..m }
}

/// The cross axes of a log with direction `d`.
fn frame(d: Vec3) -> (Vec3, Vec3) {
    let t = Vec3::Y.cross(d).normalize_or(Vec3::X);
    (t, d.cross(t))
}

/// A model in progress together with its level of detail.
pub struct Kit {
    pub g: Geo,
    pub lod: u8,
}
/// An opening in a wall: centre and half width along the wall, bottom and top.
#[derive(Clone, Copy)]
pub struct Open {
    pub c: f32,
    pub half: f32,
    pub lo: f32,
    pub hi: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Shutters {
    None,
    Red,
    Teal,
}
impl Kit {
    pub fn new(lod: u8) -> Self {
        Self { g: Geo::default(), lod }
    }
    /// Everything `f` adds is visible from both sides: thin sheets, overlays and pipes without
    /// ends.
    pub fn both(&mut self, f: impl FnOnce(&mut Self)) {
        let from = self.g.m.vertices.len();
        f(self);
        self.g.m.vertices[from..].iter_mut().for_each(|q| q.wind[3] |= FLAG_TWO_SIDED);
    }
    pub fn near(&self) -> bool {
        self.lod == 0
    }
    pub fn pick<T>(&self, near: T, far: T) -> T {
        if self.lod == 0 { near } else { far }
    }
    /// A board or beam; from afar without a bevel.
    pub fn board(&mut self, c: Vec3, half: Vec3, paint: impl Into<Paint>) {
        let b = if self.near() { (half.min_element() * 0.45).min(0.018) } else { 0.0 };
        self.g.block(c, half, b, paint);
    }
    /// A small part without a bevel.
    pub fn slat(&mut self, c: Vec3, half: Vec3, paint: impl Into<Paint>) {
        self.g.block(c, half, 0.0, paint);
    }
    /// An overlay on a plane: a front towards −Z and side faces, no back.
    pub fn face(&mut self, c: Vec3, half: Vec3, paint: impl Into<Paint>) {
        let paint = paint.into();
        self.both(|k| {
            let p = |x: f32, y: f32, z: f32| c + half * v(x, y, z);
            k.g.poly(&[p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)], paint);
            if half.x < half.y * 1.5 {
                k.g.poly(&[p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)], paint);
                k.g.poly(&[p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)], paint);
            }
            if half.y < half.x * 1.5 {
                k.g.poly(&[p(1., 1., -1.), p(-1., 1., -1.), p(-1., 1., 1.), p(1., 1., 1.)], paint);
                k.g.poly(&[p(1., -1., 1.), p(-1., -1., 1.), p(-1., -1., -1.), p(1., -1., -1.)], paint);
            }
        });
    }
    /// The four side faces of a post, without the ends.
    pub fn post(&mut self, c: Vec3, half: Vec3, paint: impl Into<Paint>) {
        let paint = paint.into();
        let q = [(1., -1.), (-1., -1.), (-1., 1.), (1., 1.)].map(|(x, z)| (x * half.x, z * half.z));
        for i in 0..4 {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            let h = half.y;
            self.g.poly(&[c + v(a.0, -h, a.1), c + v(b.0, -h, b.1), c + v(b.0, h, b.1), c + v(a.0, h, a.1)], paint);
        }
    }
    /// A beam between two points; `up` sets the rotation of the section.
    pub fn beam(&mut self, a: Vec3, b: Vec3, half: Vec2, up: Vec3, paint: impl Into<Paint>) {
        self.bar(a, b, half, up, paint, true);
    }
    /// The same without a bevel.
    pub fn stick(&mut self, a: Vec3, b: Vec3, half: Vec2, up: Vec3, paint: impl Into<Paint>) {
        self.bar(a, b, half, up, paint, false);
    }
    fn bar(&mut self, a: Vec3, b: Vec3, half: Vec2, up: Vec3, paint: impl Into<Paint>, bevel: bool) {
        let old = self.g.x;
        let d = (b - a).normalize();
        let s = up.cross(d).normalize_or(d.any_orthonormal_vector());
        let u = d.cross(s);
        self.g.x = old * Affine3A::from_mat3_translation(glam::Mat3::from_cols(s, u, d), (a + b) * 0.5);
        let h = v(half.x, half.y, a.distance(b) * 0.5);
        if bevel { self.board(Vec3::ZERO, h, paint) } else { self.slat(Vec3::ZERO, h, paint) }
        self.g.x = old;
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize, paint: impl Into<Paint>) {
        self.g.tube(&[a, b], &[r], self.pick(sides, (sides / 2).max(3)), paint);
    }
    /// The outer half of a log in a wall.
    pub fn half_log(&mut self, a: Vec3, b: Vec3, r: f32, paint: Paint) {
        let out = Vec3::NEG_Z;
        let up = out.cross((b - a).normalize());
        let len = a.distance(b);
        let (nu, nv) = self.pick((((len / 2.6).round() as usize).clamp(1, 4), 3), (1, 2));
        let span = self.pick(1.55, 1.35);
        self.g.grid(
            nu,
            nv,
            |u, w| {
                let t = (w * 2.0 - 1.0) * span;
                let q = r * (0.97 + 0.06 * hash1(paint.seed * 3.7 + (u * nu as f32).round() * 1.9 + a.x));
                a.lerp(b, u) + (out * t.cos() + up * t.sin()) * q
            },
            |_, _, p| paint.at(p),
        );
    }
    /// The end of a log extended past the corner of the walls: `d` points outwards along the log.
    /// `fine` draws the rings of the cut.
    pub fn stub(&mut self, a: Vec3, d: Vec3, r: f32, paint: Paint, fine: bool) {
        if !self.near() {
            return;
        }
        let n = 6;
        self.drum(a, a + d, r, n, paint);
        if fine { self.rings(a + d, d.normalize(), r, n, paint.seed) } else { self.fan(a + d, d.normalize(), r, n, paint.seed) }
    }
    /// The side surface of a log with the same winding as the cuts `rings` and `fan`.
    pub fn drum(&mut self, a: Vec3, b: Vec3, r: f32, n: usize, paint: Paint) {
        let d = (b - a).normalize();
        let (t, s) = frame(d);
        let from = self.g.m.vertices.len();
        let ids: Vec<[u32; 2]> = (0..=n)
            .map(|i| {
                let q = i as f32 / n as f32 * TAU;
                let o = t * q.cos() + s * q.sin();
                [a, b].map(|c| self.g.vert(c + o * r, o, &paint.at(c + o * r)))
            })
            .collect();
        for e in ids.windows(2) {
            self.g.m.indices.extend([e[0][0], e[1][0], e[1][1], e[0][0], e[1][1], e[0][1]]);
        }
        // The ends are open: the gaps in a woodpile show the inner side too.
        self.g.m.vertices[from..].iter_mut().for_each(|q| q.wind[3] |= FLAG_TWO_SIDED);
    }
    /// A cut: light heartwood, a dark ring, an edge of bark.
    pub fn rings(&mut self, c: Vec3, d: Vec3, r: f32, n: usize, seed: f32) {
        let (t, b) = frame(d);
        let tone = 0.62 + 0.45 * hash1(seed + 7.7);
        let m = |k: f32| {
            let mut m = CUT.seed(seed).at(c * 3.0);
            m.albedo *= k * tone;
            m
        };
        let mid = self.g.vert(c, d, &m(0.75));
        let mut prev = [0u32; 16];
        for (k, (q, s)) in [(0.55, 1.05), (1.0, 0.55)].into_iter().enumerate() {
            let mut ring = [0u32; 16];
            for (i, id) in ring.iter_mut().enumerate().take(n) {
                let a = i as f32 / n as f32 * TAU;
                *id = self.g.vert(c + (t * a.cos() + b * a.sin()) * r * q, d, &m(s));
            }
            for i in 0..n {
                let j = (i + 1) % n;
                if k == 0 {
                    self.g.m.indices.extend([mid, ring[i], ring[j]]);
                } else {
                    self.g.m.indices.extend([prev[i], ring[i], ring[j], prev[i], ring[j], prev[j]]);
                }
            }
            prev = ring;
        }
    }
    /// The plain end of a small log: light middle, dark edge.
    pub fn fan(&mut self, c: Vec3, d: Vec3, r: f32, n: usize, seed: f32) {
        let (t, b) = frame(d);
        let mut m = CUT.seed(seed).at(c * 3.0);
        m.albedo *= 0.75 + 0.4 * hash1(seed + 7.7);
        let mid = self.g.vert(c, d, &m);
        m.albedo *= 0.55;
        let ids: Vec<u32> = (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; self.g.vert(c + (t * a.cos() + b * a.sin()) * r, d, &m) }).collect();
        for i in 0..n {
            self.g.m.indices.extend([mid, ids[i], ids[(i + 1) % n]]);
        }
    }
    /// A course of wall logs with openings. The wall axis is y = z = 0 locally, outside is −Z.
    #[allow(clippy::too_many_arguments)]
    pub fn course(&mut self, y: f32, half: f32, r: f32, opens: &[Open], seed: f32, ends: f32, fine: bool) {
        let mut at = -half;
        let mut cuts: Vec<&Open> = opens.iter().filter(|o| y > o.lo && y < o.hi).collect();
        cuts.sort_by(|a, b| a.c.total_cmp(&b.c));
        let paint = LOG.seed(seed);
        for o in cuts {
            if o.c - o.half > at + 0.02 {
                self.half_log(v(at, y, 0.0), v(o.c - o.half, y, 0.0), r, paint);
            }
            at = o.c + o.half;
        }
        self.half_log(v(at, y, 0.0), v(half, y, 0.0), r, paint);
        if ends > 0.0 {
            for s in [-1.0, 1.0] {
                self.stub(v(s * half, y, 0.0), v(s * ends * (0.85 + 0.3 * hash1(seed + s)), 0.0, 0.0), r * 0.98, paint, fine);
            }
        }
    }
    /// An oval mound of blown snow whose edge goes below the snow level.
    pub fn mound(&mut self, c: Vec3, hx: f32, hz: f32, h: f32) {
        let (rings, n) = self.pick((5, 22), (2, 9));
        let seed = c.x * 3.1 + c.z * 5.3;
        self.both(|k| k.g.grid(
            rings,
            n,
            |t, a| {
                let a = if a >= 1.0 { 0.0 } else { a } * TAU;
                let (x, z) = (a.cos(), a.sin());
                let r = 1.0 - t;
                // Between an oval and a rectangle with rounded corners.
                let q = r / (x.abs().powi(3) + z.abs().powi(3)).powf(1.0 / 3.0) * (0.92 + 0.22 * noise3(v(x * 1.4 + seed, r, z * 1.4)));
                c + v(x * q * hx, h * (1.0 - r * r) * (0.7 + 0.6 * noise3(v(x * q * hx * 2.4 + seed, 3.0, z * q * hz * 2.4))) - 0.05 * r.powi(3), z * q * hz)
            },
            |_, _, _| SNOW,
        ));
    }
    /// A snow pillow on a rectangle: `c` is the centre of the support, `hx` and `hz` half sizes,
    /// `h` the thickness.
    pub fn pillow(&mut self, c: Vec3, hx: f32, hz: f32, h: f32, nx: usize, nz: usize) {
        let (nx, nz) = self.pick((nx, nz), ((nx / 2).max(2), (nz / 2).max(2)));
        let seed = c.x * 3.1 + c.z * 5.3 + c.y;
        self.both(|k| k.g.grid(
            nz * 2,
            nx * 2,
            |a, b| {
                // Nodes are denser near the edge, where it curves over.
                let warp = |t: f32| { let t = t * 2.0 - 1.0; (t * FRAC_PI_2).sin() };
                // The outermost row is tucked under the edge: the pillow is not hollow from below.
                let tuck = nx >= 3 && nz >= 3;
                let fold = |t: f32, n: usize| { let e = if tuck { 0.5 / n as f32 } else { 0.0 }; let q = (t - e) / (1.0 - 2.0 * e); (warp(q.clamp(0.0, 1.0)), if tuck && !(-1e-4..=1.0001).contains(&q) { 0.70 } else { 1.0 }) };
                let ((z, tz), (x, tx)): ((f32, f32), (f32, f32)) = (fold(a, nz), fold(b, nx));
                let tuck = tx.min(tz);
                let e = (1.0 - x.abs().powi(5)).max(0.0) * (1.0 - z.abs().powi(5)).max(0.0);
                let edge = 1.0 + 0.10 * (noise3(v(x * hx * 4.0 + seed, z * hz * 4.0, seed)) - 0.5);
                let lump = 0.75 + 0.5 * noise3(v(x * hx * 2.6 + seed, 0.7, z * hz * 2.6));
                c + v(x * hx * edge * tuck, h * e.powf(0.45) * lump - 0.012, z * hz * edge * tuck)
            },
            |_, _, _| SNOW,
        ));
    }
    /// A round cap of snow on a post, closed from below.
    pub fn hat(&mut self, c: Vec3, r: f32, h: f32) {
        let prof = self.pick(vec![(0.60, -0.02), (0.98, 0.0), (1.06, 0.22), (0.98, 0.52), (0.74, 0.82), (0.38, 0.97), (0.0, 1.0)], vec![(0.60, 0.0), (1.04, 0.1), (0.85, 0.7), (0.0, 1.0)]);
        let (n, m) = (self.pick(12, 6), prof.len() - 1);
        let seed = c.x * 5.0 + c.y * 3.0 + c.z * 7.0;
        self.g.grid(
            m,
            n,
            |t, a| {
                let (q, y) = prof[(t * m as f32).round() as usize];
                let a = if a >= 1.0 { 0.0 } else { a } * TAU;
                let k = 0.88 + 0.24 * noise3(v(a.cos() * 1.3 + seed, y * 1.5, a.sin() * 1.3));
                c + v(a.cos() * q * r * k + 0.10 * r * y, y * h * (0.92 + 0.16 * k), a.sin() * q * r * k)
            },
            |_, _, _| SNOW,
        );
    }
    /// A strip of snow along a pole or a log.
    pub fn cornice(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, n: usize) {
        let n = self.pick(n, (n / 3).max(1));
        let d = (b - a).normalize();
        let s = Vec3::Y.cross(d).normalize();
        let seed = a.x * 2.3 + a.z * 7.1 + a.y * 3.0;
        self.both(|k| k.g.grid(
            n,
            k.pick(4, 2),
            |u, t| {
                let x = t * 2.0 - 1.0;
                let taper = (1.0 - (u * 2.0 - 1.0).abs().powi(8)).max(0.0).powf(0.5);
                let k = 0.55 + 0.9 * noise3(v(u * a.distance(b) * 2.3 + seed, seed, 0.0));
                a.lerp(b, u) + s * x * w * (0.35 + 0.65 * taper) + Vec3::Y * (h * k * taper * (1.0 - x.abs().powf(2.2)).max(0.0).powf(0.6) - x * x * w * 0.35)
            },
            |_, _, _| SNOW,
        ));
    }
    /// A drift along a wall: from `a` to `b`, the snow lies to the right of the path (outwards when going
    /// counter-clockwise as seen from above), height `h`, width `w`.
    pub fn drift(&mut self, path: &[Vec3], h: impl Fn(f32) -> f32, w: f32) {
        let n = path.len() - 1;
        self.both(|k| k.g.grid(
            n,
            k.pick(4, 2),
            |u, t| {
                let i = (u * n as f32).round() as usize;
                // A closed path shares its tangent at the joint, otherwise a gap shows.
                let ring = path[0].distance(path[n]) < 1e-3;
                let (next, prev) = if ring { ((i + 1) % n, (i + n - 1) % n) } else { ((i + 1).min(n), i.saturating_sub(1)) };
                let d = (path[next] - path[prev]).normalize();
                let i = if ring { i % n } else { i };
                let out = v(d.z, 0.0, -d.x);
                let k = noise3(path[i] * 1.3 + 5.0);
                let hh = h(u) * (0.5 + 1.0 * k);
                let ww = w * (0.6 + 0.8 * noise3(path[i] * 0.9 + 11.0));
                // A hump right by the wall, then a gentle tail going below the snow level.
                path[i] + out * (ww * t - 0.03) + Vec3::Y * (hh * (1.0 - t).powf(1.4) * (1.0 + 0.6 * t) - 0.06 * t * t * t)
            },
            |_, _, _| SNOW,
        ));
    }
    /// Icicles along an edge.
    pub fn icicles(&mut self, a: Vec3, b: Vec3, n: usize, long: f32) {
        let n = self.pick(n, 0);
        for i in 0..n {
            let k = hash1(a.x * 5.1 + a.z * 3.3 + i as f32 * 1.7);
            let u = (i as f32 + 0.2 + 0.6 * k) / n as f32;
            // Icicles grow in bunches, with a bare edge between them.
            let g = noise3(v(u * a.distance(b) * 0.9, a.x, a.z + 3.0));
            if g < 0.38 {
                continue;
            }
            let len = long * (0.25 + 0.75 * hash1(k * 91.0)) * smoothstep(0.38, 0.75, g).max(0.25);
            self.g.icicle(a.lerp(b, u) + Vec3::Y * 0.02, len, 0.010 + 0.045 * len, 3, ICE);
        }
    }
    /// A window with casing, glazing bars and a room behind the glass. Its centre is at the origin,
    /// outside is −Z.
    pub fn window(&mut self, w: f32, h: f32, seed: f32, shutters: Shutters, snowy: bool) {
        let near = self.near();
        let face = -0.215;
        // The room: a warm wall, brighter near the lamp.
        let lamp = Vec2::new((hash1(seed + 0.3) - 0.5) * w, h * (0.15 + 0.4 * hash1(seed + 0.7)));
        let (nx, ny) = self.pick((3, 4), (1, 1));
        self.g.grid(
            ny,
            nx,
            |a, b| v((b * 2.0 - 1.0) * w, (a * 2.0 - 1.0) * h, if near { 0.14 } else { -0.17 }),
            |_, _, p| {
                let d = Vec2::new(p.x, p.y).distance(lamp) / w.max(h);
                let k = if near { 0.50 + 0.80 * (-2.0 * d * d).exp() - 0.12 * smoothstep(-0.2, -1.0, p.y / h) } else { 0.85 };
                glow(Material::new(0.36 * k.powf(0.7), 0.160 * k, 0.045 * k * k, 0.6), 11.0)
            },
        );
        if near {
            // A shelf of crockery or a flower on the sill, in silhouette against the light.
            let sil = |k: f32| glow(Material::new(0.11 * k, 0.040 * k, 0.012 * k, 0.8), 6.0);
            if hash1(seed + 1.1) < 0.6 {
                let y = -h * 0.02 + h * 0.4 * hash1(seed + 2.0);
                let flat = |k: &mut Self, c: Vec3, x: f32, y: f32, m: Material| k.g.poly(&[c + v(x, -y, 0.0), c + v(-x, -y, 0.0), c + v(-x, y, 0.0), c + v(x, y, 0.0)], m);
                flat(self, v(0.0, y, 0.10), w, 0.014, sil(0.7));
                for i in 0..5 {
                    let k = hash1(seed * 3.0 + i as f32);
                    let hh = h * (0.07 + 0.11 * k);
                    flat(self, v(w * (-0.72 + 0.34 * i as f32 + 0.1 * k), y + 0.013 + hh, 0.10), w * (0.05 + 0.06 * hash1(k * 7.0)), hh, sil(0.5 + 0.8 * k));
                }
            } else {
                let x = w * 0.35 * (hash1(seed + 4.0) - 0.5);
                self.g.tube(&[v(x, -h, 0.06), v(x, -h + 0.13, 0.06)], &[0.045, 0.062], 5, sil(1.4));
                for i in 0..5 {
                    let a = i as f32 / 5.0 * TAU + seed;
                    let tip = v(x + a.cos() * 0.13, -h + 0.24 + 0.10 * hash1(a), 0.06 + a.sin() * 0.03);
                    self.g.tube(&[v(x, -h + 0.12, 0.06), tip], &[0.030, 0.0], 3, glow(Material::new(0.045, 0.055, 0.016, 0.8), 5.0));
                }
            }
            // Curtains gathered towards the edges.
            for s in [-1.0f32, 1.0] {
                let hue = if hash1(seed + 5.0) < 0.5 { v(0.40, 0.115, 0.045) } else { v(0.42, 0.205, 0.085) };
                self.g.grid(
                    6,
                    2,
                    |b, a| {
                        let t = if s > 0.0 { 1.0 - b } else { b };
                        let y = 1.0 - a * 2.0;
                        let pull = 0.44 - 0.16 * (1.0 - (y + 0.35).powi(2)).max(0.0);
                        v(s * w * (1.0 - pull * t), y * h, 0.045 + 0.016 * (t * 14.1 + 0.6).sin())
                    },
                    |b, _, _| {
                        let t = if s > 0.0 { 1.0 - b } else { b };
                        let k = 0.70 + 0.30 * (t * 14.1 + 0.6).sin();
                        Material { albedo: hue * k, roughness: 0.9, emissive: 4.0, sheen: 0.4, snow: 0.0, sss: 0.4 }
                    },
                );
            }
        }
        // The frame: reveals cover the log ends, with casing on the outside.
        let f = 0.055;
        let sill = v(0.0, -h - f * 0.4, -0.07);
        let rail = TRIM.seed(seed + 5.0);
        if !near {
            let z = -0.10;
            for s in [-1.0, 1.0] {
                self.face(v(s * (w + f * 0.5), 0.0, z), v(f * 0.8, h + f, 0.11), rail);
            }
            self.face(v(0.0, h + f * 0.5, z), v(w + 2.0 * f, f * 0.8, 0.11), rail);
            self.slat(sill, v(w + 2.4 * f, f * 0.55, 0.215), rail);
            let m = 0.022;
            let e = rail.at(Vec3::ZERO);
            self.g.poly(&[v(m, -h, -0.18), v(-m, -h, -0.18), v(-m, h, -0.18), v(m, h, -0.18)], e);
            self.g.poly(&[v(w, h * 0.12 - m, -0.18), v(-w, h * 0.12 - m, -0.18), v(-w, h * 0.12 + m, -0.18), v(w, h * 0.12 + m, -0.18)], e);
        } else {
            for s in [-1.0, 1.0] {
                self.slat(v(s * (w + f * 0.5), 0.0, -0.04), v(f * 0.75, h + f, 0.19), TRIM.seed(seed + s));
            }
            self.slat(v(0.0, h + f * 0.5, -0.04), v(w + 2.0 * f, f * 0.8, 0.205), TRIM.seed(seed + 3.0));
            self.slat(sill, v(w + 2.4 * f, f * 0.55, 0.215), TRIM.seed(seed + 4.0));
            // The glazing bars.
            let m = 0.017;
            self.face(v(0.0, 0.0, -0.045), v(m, h, 0.016), rail);
            self.face(v(0.0, h * 0.12, -0.045), v(w, m, 0.013), rail);
            for s in [-1.0, 1.0] {
                self.face(v(s * (w - m), 0.0, -0.045), v(m, h, 0.02), rail);
                self.face(v(0.0, s * (h - m), -0.045), v(w, m, 0.02), rail);
            }
            if snowy {
                self.pillow(v(0.0, -h - f * 0.1, face - 0.03), w + 1.6 * f, 0.065, 0.075, 4, 1);
            }
        }
        if shutters != Shutters::None {
            let paint = if shutters == Shutters::Red { RED } else { TEAL };
            let sw = w * 0.46;
            for s in [-1.0, 1.0] {
                let c = v(s * (w + 2.0 * f + sw + 0.01), 0.0, face - 0.012);
                self.slat(c, v(sw, h + 0.02, 0.020), paint.seed(seed + s));
                if near {
                    for y in [-0.62, 0.62] {
                        self.face(c + v(0.0, y * h, -0.028), v(sw * 0.88, 0.032, 0.010), paint.seed(seed + 9.0 + y));
                    }
                    self.stick(c + v(-s * sw * 0.72, -0.52 * h, -0.026), c + v(s * sw * 0.72, 0.52 * h, -0.026), Vec2::new(0.008, 0.028), Vec3::NEG_Z.cross(Vec3::X), paint.seed(seed + 11.0));
                }
            }
        }
    }
    /// A door with panels, hinges and a small window. The bottom of the leaf is at the origin,
    /// outside is −Z.
    pub fn door(&mut self, w: f32, h: f32, paint: Paint) {
        let f = 0.06;
        for s in [-1.0, 1.0] {
            self.slat(v(s * (w + f * 0.5), h * 0.5, -0.05), v(f * 0.75, h * 0.5 + f, 0.18), TRIM.seed(s));
        }
        self.board(v(0.0, h + f * 0.5, -0.05), v(w + 2.0 * f, f * 0.85, 0.20), TRIM.seed(4.0));
        if !self.near() {
            self.slat(v(0.0, h * 0.5, 0.0), v(w, h * 0.5, 0.03), paint);
            return;
        }
        for i in 0..5 {
            let k = w / 5.0;
            self.face(v(-w + k * (2 * i + 1) as f32, h * 0.5, 0.0), v(k * 0.94, h * 0.5, 0.03), paint.seed(i as f32 * 1.3));
        }
        self.slat(v(0.0, h * 0.5, 0.02), v(w, h * 0.5, 0.03), DARK);
        // The small window in the door and the frame around it.
        let (c, r) = (v(0.0, h * 0.74, -0.034), 0.15);
        self.face(c, v(r, r, 0.004), glow(Material::new(0.33, 0.165, 0.055, 0.5), 14.0));
        for s in [-1.0, 1.0] {
            self.face(c + v(s * r, 0.0, -0.008), v(0.018, r + 0.018, 0.012), BEAM.seed(3.0));
            self.face(c + v(0.0, s * r, -0.008), v(r, 0.018, 0.012), BEAM.seed(4.0));
        }
        self.face(c + v(0.0, 0.0, -0.006), v(0.010, r, 0.006), BEAM);
        self.face(c + v(0.0, 0.0, -0.006), v(r, 0.010, 0.006), BEAM);
        for y in [0.16, 0.90] {
            self.face(v(-w * 0.25, h * y, -0.036), v(w * 0.72, 0.022, 0.007), IRON);
        }
        self.face(v(w * 0.76, h * 0.47, -0.036), v(0.028, 0.10, 0.006), IRON);
        self.g.tube(&[v(w * 0.76, h * 0.50, -0.04), v(w * 0.76, h * 0.50, -0.085), v(w * 0.76 - 0.10, h * 0.49, -0.085)], &[0.011], 5, BRASS);
    }
    /// A wreath: needles, berries, a bow.
    pub fn wreath(&mut self, c: Vec3, r: f32) {
        if !self.near() {
            return;
        }
        let green = Paint::new(Material::new(0.020, 0.045, 0.022, 0.9), Material::new(0.050, 0.095, 0.040, 0.9), v(40.0, 40.0, 40.0));
        for i in 0..15 {
            let a = i as f32 / 15.0 * TAU;
            let p = c + v(a.cos(), a.sin(), 0.0) * r;
            let k = hash1(i as f32 + 0.4) - 0.5;
            let d = v(-a.sin(), a.cos(), -0.35) + v(a.cos(), a.sin(), 0.0) * k * 1.6;
            self.g.tube(&[p, p + d.normalize() * r * 0.62], &[r * 0.27, 0.0], 3, green.seed(i as f32));
        }
        for i in 0..7 {
            let a = i as f32 / 7.0 * TAU + 0.5;
            self.ball(c + v(a.cos() * r, a.sin() * r, -r * 0.22), r * 0.085, 4, Material::new(0.55, 0.03, 0.02, 0.35));
        }
        let red = Material::new(0.50, 0.035, 0.025, 0.6);
        let b = c + v(0.0, -r, -r * 0.30);
        for s in [-1.0, 1.0] {
            self.g.tube(&[b, b + v(s * r * 0.28, r * 0.16, 0.0), b + v(s * r * 0.50, r * 0.10, 0.0)], &[r * 0.05, r * 0.16, r * 0.06], 4, red);
            self.g.tube(&[b, b + v(s * r * 0.20, -r * 0.52, 0.0)], &[r * 0.05, r * 0.10], 4, red);
        }
    }
    pub fn ball(&mut self, c: Vec3, r: f32, n: usize, paint: impl Into<Paint>) {
        self.blob(c, Vec3::splat(r), n, paint);
    }
    pub fn blob(&mut self, c: Vec3, r: Vec3, n: usize, paint: impl Into<Paint>) {
        let n = self.pick(n, (n * 2 / 3).max(4));
        let paint = paint.into();
        self.g.grid(
            n,
            (n / 2 + 1).max(3),
            |a, b| {
                let (a, b) = (-a * TAU, b * std::f32::consts::PI);
                let a = if a <= -TAU + 1e-4 { 0.0 } else { a };
                let s = if !(1e-4..std::f32::consts::PI - 1e-4).contains(&b) { 0.0 } else { b.sin() };
                c + r * v(a.cos() * s, -b.cos(), a.sin() * s)
            },
            |_, _, p| paint.at(p),
        );
    }
    /// A wall lantern: hook, glass, cap. The wall is at z = 0, outside is −Z.
    pub fn sconce(&mut self, c: Vec3) {
        let g = c + v(0.0, 0.0, -0.17);
        if self.near() {
            self.g.tube(&[c + v(0.0, 0.02, 0.0), c + v(0.0, 0.16, -0.05), c + v(0.0, 0.17, -0.15), g + v(0.0, 0.10, 0.0)], &[0.010], 4, IRON);
            self.slat(g + v(0.0, 0.085, 0.0), v(0.062, 0.010, 0.062), IRON);
            self.g.tube(&[g + v(0.0, 0.09, 0.0), g + v(0.0, 0.14, 0.0)], &[0.055, 0.012], 4, IRON);
            self.slat(g - v(0.0, 0.085, 0.0), v(0.050, 0.008, 0.050), IRON);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                self.slat(g + v(x * 0.044, 0.0, z * 0.044), v(0.005, 0.08, 0.005), IRON);
            }
        }
        self.slat(g, v(0.038, 0.078, 0.038), glow(Material::new(0.34, 0.17, 0.056, 0.4), 16.0));
    }
    /// Shading, merging of vertices and index order.
    pub fn done(mut self, reach: f32, ground: bool) -> MeshData {
        let rays = self.pick(28, 14);
        bake_ao(&mut self.g.m, reach, ground, rays, 0.22);
        finish(&mut self.g.m);
        self.g.m
    }
}
