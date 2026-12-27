//! The snowcat: tracks, body, a cabin with clear windows and a driver, blade and tiller. It stands
//! on the snow and faces +Z. The driver's right hand is towards −X.
use crate::{
    geo::{Geo, Paint, bake_ao, finish, hash1, lerp},
    kit::*,
    mesher::{gradient, polygonize, simplify},
    piece::{Normal, Piece, sheet},
    props::{PAW, drawing, text},
    sdf::*,
};
use core3d::{mesh::*, noise::noise3};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

type Field<'a> = &'a (dyn Fn(Vec3) -> f32 + Sync);

const RED: Paint = Paint::new(Material::new(0.400, 0.046, 0.022, 0.34), Material::new(0.470, 0.066, 0.030, 0.30), v(1.3, 1.3, 1.3));
const BLACK: Material = Material::new(0.026, 0.026, 0.030, 0.36);
const FRAME: Paint = Paint::new(Material::new(0.040, 0.040, 0.044, 0.50), Material::new(0.070, 0.068, 0.068, 0.58), v(4.0, 4.0, 4.0));
const RUBBER: Material = Material::new(0.020, 0.019, 0.020, 0.78);
const GREY: Material = Material::new(0.150, 0.150, 0.155, 0.45);
const ALU: Material = Material::new(0.330, 0.335, 0.345, 0.34);
const STEEL: Material = Material::new(0.460, 0.465, 0.490, 0.20);
const CHROME: Material = Material::new(0.600, 0.610, 0.630, 0.14);
const WORN: Paint = Paint::new(Material::new(0.240, 0.235, 0.235, 0.30), Material::new(0.400, 0.395, 0.400, 0.22), v(3.0, 14.0, 9.0));
const CREAM: Material = Material::new(0.720, 0.640, 0.490, 0.45);
const HOSE: Material = Material::new(0.014, 0.014, 0.016, 0.55);
/// The trim of the cabin interior.
const TRIM: Material = Material::new(0.115, 0.112, 0.115, 0.70);
const LAMP: Material = Material { emissive: 16.0, ..Material::new(0.75, 0.62, 0.42, 0.30) };
const AMBER: Material = Material { emissive: 16.0, ..Material::new(0.80, 0.22, 0.020, 0.30) };
const TAIL: Material = Material { emissive: 9.0, ..Material::new(0.62, 0.030, 0.018, 0.30) };

pub fn groomer(k: Kit) -> MeshData {
    let l = !k.near();
    // The interior glows by itself: its parts are assembled separately and get light from the dome
    // lamp and the screens.
    let inside: [fn(bool) -> MeshData; 3] = [salon, driver, shell_inside];
    let outside: [fn(bool) -> MeshData; 7] = [shell, tracks, body, roof, blade, tiller, snow];
    let mut parts: Vec<(bool, MeshData)> = (0..inside.len() + outside.len()).into_par_iter().with_max_len(1).map(|i| if i < 3 { (true, inside[i](l)) } else { (false, outside[i - 3](l)) }).collect();
    let mut m = MeshData::default();
    let mut lit = Vec::new();
    for (warm, p) in &mut parts {
        if !p.indices.is_empty() {
            lit.push((*warm, m.vertices.len()..m.vertices.len() + p.vertices.len()));
            m.append(p);
        }
    }
    bake_ao(&mut m, 0.9, true, if l { 14 } else { 28 }, 0.20);
    for (warm, r) in lit {
        if warm {
            m.vertices[r].iter_mut().for_each(cabin_light);
        }
    }
    finish(&mut m);
    m
}
/// Light from the ceiling lamp and the glow of the instruments, written as the paint's own
/// emission.
fn cabin_light(q: &mut Vertex) {
    if q.params[1] > 0 || q.wind[3] != 0 {
        return;
    }
    let (p, n) = (Vec3::from(q.pos), Vec3::new(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32) / 127.0);
    let lamp = |at: Vec3, power: f32| {
        let d = at - p;
        power * (d.normalize_or(Vec3::Y).dot(n) * 0.8 + 0.2).max(0.0) / (0.10 + d.length_squared())
    };
    let e = 0.22 + lamp(v(0.0, 2.58, 0.55), 0.62) + lamp(v(0.05, 1.86, 1.05), 0.16) + lamp(v(-0.42, 1.90, 0.80), 0.07);
    let ao = q.params[3] as f32 / 255.0;
    q.params[1] = unorm(e * (0.45 + 0.75 * ao) / 16.0);
    // There are windows all around: sky light bounces off the upholstery inside, and baked shading is too
    // dull for it.
    q.params[3] = unorm(0.30 + 0.70 * ao);
}

// ---------- helpers: everything that lies on the surface of a field ----------
pub(crate) fn press(f: Field, mut p: Vec3, off: f32) -> Vec3 {
    for _ in 0..10 {
        p -= gradient(&|q| f(q), p, 0.006) * (f(p) - off) * 0.8;
    }
    p
}
/// Walks from `p` along `d` to the field level `off`.
fn march(f: Field, mut p: Vec3, d: Vec3, off: f32) -> Vec3 {
    for _ in 0..40 {
        p += d * (f(p) - off) * 0.8;
    }
    p
}
/// An irregular patch on the surface: a chip, dirt, or, with a height `h`, stuck snow.
pub(crate) fn patch(g: &mut Geo, f: Field, c: Vec3, r: f32, h: f32, n: usize, stretch: Vec3, m: Material) {
    let c = press(f, c, 0.0);
    let up = gradient(&|q| f(q), c, 0.01);
    let t = up.any_orthonormal_vector();
    let b = up.cross(t);
    let seed = c.x * 17.3 + c.y * 31.1 + c.z * 11.7;
    let rim = |i: usize, q: f32| {
        let a = i as f32 / n as f32 * TAU;
        let k = r * q * (0.62 + 0.76 * hash1(seed + (i % n) as f32 * 2.7));
        c + (t * a.cos() + b * a.sin()) * k * stretch
    };
    let mid = g.vert(c + up * h.max(0.0012), up, &m);
    let mut prev: Vec<u32> = Vec::new();
    for (q, lift) in if h > 0.0 { vec![(0.62, 0.80), (1.0, 0.0)] } else { vec![(1.0, 0.0)] } {
        let ids: Vec<u32> = (0..n)
            .map(|i| {
                let p = press(f, rim(i, q), if lift > 0.0 { h * lift * (0.6 + 0.8 * hash1(seed + i as f32)) } else if h > 0.0 { -0.004 } else { 0.0012 });
                let nn = gradient(&|q| f(q), p, 0.01);
                let out = (p - c).normalize_or(up);
                g.vert(p, if h > 0.0 { nn + out * if lift > 0.0 { 0.35 } else { 1.0 } } else { nn }, &m)
            })
            .collect();
        for i in 0..n {
            let j = (i + 1) % n;
            if prev.is_empty() {
                g.m.indices.extend([mid, ids[i], ids[j]]);
            } else {
                g.m.indices.extend([prev[i], ids[i], ids[j], prev[i], ids[j], prev[j]]);
            }
        }
        prev = ids;
    }
}
/// A panel seam: a dark strip of width `w` along a polyline pressed to the surface.
fn seam(g: &mut Geo, f: Field, path: &[Vec3], w: f32, m: Material) {
    let mut p: Vec<Vec3> = Vec::new();
    for e in path.windows(2) {
        let n = (e[0].distance(e[1]) / 0.30).ceil().max(1.0) as usize;
        p.extend((0..n).map(|i| e[0].lerp(e[1], i as f32 / n as f32)));
    }
    p.push(path[path.len() - 1]);
    let p: Vec<Vec3> = p.iter().map(|&q| press(f, q, 0.0016)).collect();
    let from = g.m.vertices.len();
    let mut prev: Option<[u32; 2]> = None;
    for i in 0..p.len() {
        let t = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let n = gradient(&|q| f(q), p[i], 0.01);
        let s = n.cross(t).normalize_or(Vec3::X) * w * 0.5;
        let ids = [g.vert(p[i] + s, n, &m), g.vert(p[i] - s, n, &m)];
        if let Some(q) = prev {
            g.m.indices.extend([q[0], q[1], ids[1], q[0], ids[1], ids[0]]);
        }
        prev = Some(ids);
    }
    // Through the windows the seam is visible from the inside too.
    g.m.vertices[from..].iter_mut().for_each(|q| q.wind[3] |= FLAG_TWO_SIDED);
}
/// A convex quad shrunk inwards by `r`.
fn inset(q: &[Vec2; 4], r: f32) -> [Vec2; 4] {
    let c = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    std::array::from_fn(|i| {
        let line = |a: Vec2, b: Vec2| { let n = (b - a).perp().normalize(); let n = if n.dot(c - a) < 0.0 { -n } else { n }; (n, n.dot(a) + r) };
        let ((n0, d0), (n1, d1)) = (line(q[(i + 3) % 4], q[i]), line(q[i], q[(i + 1) % 4]));
        let det = n0.perp_dot(n1);
        Vec2::new(d0 * n1.y - d1 * n0.y, n0.x * d1 - n1.x * d0) / det
    })
}
/// Distance to a quad with rounded corners.
fn rquad(p: Vec2, q: &[Vec2; 4], r: f32) -> f32 {
    let q = inset(q, r);
    let (mut d, mut s) = (f32::MAX, 1.0);
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 3) % 4]);
        d = d.min(seg2(p, a, b));
        let c = [p.y >= a.y, p.y < b.y, (b - a).perp_dot(p - a) > 0.0];
        if c == [true; 3] || c == [false; 3] {
            s = -s;
        }
    }
    s * d - r
}
/// The outline of the same quad, `n` points per corner.
fn outline(q: &[Vec2; 4], r: f32, n: usize) -> Vec<Vec2> {
    let i = inset(q, r);
    let mut o = Vec::new();
    for k in 0..4 {
        let dir = |a: Vec2, b: Vec2| { let d = (b - a).perp().normalize(); if d.dot(q[k] - (q[0] + q[1] + q[2] + q[3]) * 0.25) < 0.0 { -d } else { d } };
        let (a, b) = (dir(q[(k + 3) % 4], q[k]), dir(q[k], q[(k + 1) % 4]));
        o.extend((0..n).map(|j| i[k] + a.lerp(b, if n > 1 { j as f32 / (n - 1) as f32 } else { 0.5 }).normalize() * r));
    }
    o
}
/// A pipe along a closed path.
pub(crate) fn ring(g: &mut Geo, p: &[Vec3], r: f32, sides: usize, m: impl Into<Paint>) {
    let mut q = p.to_vec();
    q.extend([p[0], p[1]]);
    let m = m.into();
    g.tube_with(&q, |_, _| r, sides, |_, p| m.at(p), None);
}
/// A hose: it sags between points, `sag` is how far and which way.
pub(crate) fn hose(k: &mut Kit, a: Vec3, b: Vec3, sag: Vec3, r: f32, m: Material) {
    if !k.near() {
        return;
    }
    let p: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; a.lerp(b, t) + sag * (4.0 * t * (1.0 - t)) }).collect();
    k.g.tube(&p, &[r], 5, m);
    // Crimped sleeves at the ends.
    for (c, d) in [(a, p[1] - a), (b, p[5] - b)] {
        k.g.tube(&[c, c + d.normalize() * 0.055], &[r * 1.45], 5, ALU);
    }
}
/// A hydraulic cylinder: barrel, chromed rod, lugs.
fn ram(k: &mut Kit, a: Vec3, b: Vec3, r: f32, out: f32) {
    let m = a.lerp(b, out);
    let n = k.pick(8, 4);
    k.g.tube(&[a, m], &[r], n, BLACK);
    k.g.tube(&[m, b], &[r * 0.52], k.pick(8, 3), CHROME);
    if k.near() {
        let d = (b - a).normalize();
        k.g.tube(&[m - d * 0.035, m + d * 0.012], &[r * 1.18], n, GREY);
        let s = d.any_orthonormal_vector();
        for c in [a, b] {
            k.g.tube(&[c - s * r * 1.1, c + s * r * 1.1], &[r * 0.95], 7, GREY);
        }
    }
}
pub(crate) fn bolt(k: &mut Kit, c: Vec3, n: Vec3, r: f32) {
    if k.near() {
        spot(k, stand(c + n * 0.004, n), |k| nut(k, Vec3::ZERO, r));
    }
}
/// A nut on a wheel disc: a hexagonal head facing +Y.
pub(crate) fn nut(k: &mut Kit, c: Vec3, r: f32) {
    let ring = |h: f32, r: f32| -> [Vec3; 6] { std::array::from_fn(|i| { let a = -(i as f32) / 6.0 * TAU; c + v(a.cos() * r, h, a.sin() * r) }) };
    k.g.both(|g| g.poly(&ring(0.0, r), STEEL));
}
/// A part from a field; the far mesh has its own target.
fn part(l: bool, f: impl Fn(Vec3) -> f32 + Sync, lo: Vec3, hi: Vec3, cell: f32, target: (usize, usize), sharp: bool, mat: impl Fn(Vec3, Vec3) -> Material) -> MeshData {
    let mut g = Geo::default();
    let (cell, n) = if l { (cell * 1.7, target.1) } else { (cell, target.0) };
    if n == 0 {
        return g.m;
    }
    let raw = simplify(&polygonize(&f, lo, hi, cell, sharp), n);
    if sharp {
        g.facets(&raw, 0.72, mat);
    } else {
        g.raw(&raw, |p| gradient(&f, p, cell * 0.6), mat);
    }
    g.m
}
/// The lower body is spattered with snow dust and salt.
fn dusty(p: Vec3, n: Vec3, m: Material) -> Material {
    let k = smoothstep(1.55, 0.85, p.y) * (0.35 + 0.65 * noise3(p * 3.1 + 4.0)) * mix(1.0, 0.45, n.y.max(0.0));
    let mut m = lerp(&m, &Material::new(0.46, 0.44, 0.44, 0.70), 0.34 * k);
    m.albedo *= 1.0 - 0.18 * smoothstep(1.9, 1.0, p.y) * noise3(p * 1.7 + 9.0);
    m
}
/// Moves everything assembled after `from` by the transform `x`.
pub(crate) fn spot(k: &mut Kit, x: Affine3A, f: impl FnOnce(&mut Kit)) {
    let old = k.g.x;
    k.g.x = old * x;
    f(k);
    k.g.x = old;
}
/// Axes: `y` looks along `d`, the face (−Z) does not matter.
pub(crate) fn stand(at: Vec3, d: Vec3) -> Affine3A {
    place(at, Quat::from_rotation_arc(Vec3::Y, d.normalize()))
}
/// The face of the part (−Z) looks along `n`, and its top stays up.
fn facing(at: Vec3, n: Vec3) -> Affine3A {
    let z = -n.normalize();
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Affine3A::from_mat3_translation(Mat3::from_cols(x, z.cross(x), z), at)
}

// ---------- tracks ----------
/// A belt stretched over wheels (z, y, r), with the upper run sagging. It goes backwards at the
/// bottom and forwards at the top.
struct Belt {
    p: Vec<Vec2>,
    s: Vec<f32>,
}
const IDLER: (f32, f32, f32) = (2.06, 0.500, 0.320);
const SPROCKET: (f32, f32, f32) = (-2.10, 0.525, 0.345);
const WHEELS: [f32; 5] = [1.36, 0.68, 0.0, -0.68, -1.36];
const WHEEL_R: f32 = 0.285;
const CX: f32 = 1.42;
const HW: f32 = 0.56;
impl Belt {
    fn new() -> Self {
        let y = 0.045 + WHEEL_R + 0.02;
        let c = [IDLER, (WHEELS[0], y, WHEEL_R), (WHEELS[4], y, WHEEL_R), SPROCKET].map(|(z, y, r)| (Vec2::new(z, y), r + 0.02));
        let touch: Vec<Vec2> = (0..4)
            .map(|i| {
                let ((a, ra), (b, rb)) = (c[i], c[(i + 1) % 4]);
                let (l, e) = (a.distance(b), (b - a).normalize());
                let k = (ra - rb) / l;
                e * k + e.perp() * (1.0 - k * k).sqrt()
            })
            .collect();
        let mut p: Vec<Vec2> = Vec::new();
        for i in 0..4 {
            let (o, r) = c[i];
            let (from, to) = (touch[(i + 3) % 4], touch[i]);
            let turn = to.perp_dot(from).atan2(to.dot(from)).rem_euclid(TAU);
            let n = (turn / 0.20).ceil().max(1.0) as usize;
            p.extend((0..=n).map(|j| o + Vec2::from_angle(-turn * j as f32 / n as f32).rotate(from) * r));
            let (a, b) = (o + to * r, c[(i + 1) % 4].0 + to * c[(i + 1) % 4].1);
            let n = (a.distance(b) / 0.16) as usize;
            p.extend((1..n).map(|j| { let t = j as f32 / n as f32; a.lerp(b, t) - Vec2::Y * if i == 3 { 0.050 * (4.0 * t * (1.0 - t)) + 0.012 * (t * TAU * 2.0).sin() } else { 0.0 } }));
        }
        p.push(p[0]);
        let mut s = vec![0.0];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + w[0].distance(w[1]));
        }
        Self { p, s }
    }
    /// A point of the belt and its outward normal at share `t` of the path.
    fn at(&self, t: f32) -> (Vec2, Vec2) {
        let l = self.s[self.s.len() - 1];
        let q = |t: f32| {
            let d = t.rem_euclid(1.0) * l;
            let i = self.s.partition_point(|&x| x <= d).clamp(1, self.p.len() - 1);
            self.p[i - 1].lerp(self.p[i], (d - self.s[i - 1]) / (self.s[i] - self.s[i - 1]).max(1e-6))
        };
        (q(t), (q(t + 0.004) - q(t - 0.004)).perp().normalize())
    }
}
fn tracks(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    let belt = Belt::new();
    let n = k.pick(46, 16);
    let bars = k.pick(46, 20);
    for s in [-1.0f32, 1.0] {
        let cx = s * CX;
        // Rubber belts; snow is packed onto them in places.
        let strips: &[(f32, f32)] = if l { &[(0.0, 0.48)] } else { &[(-0.37, 0.125), (0.0, 0.125), (0.37, 0.125)] };
        for &(x, w) in strips {
            let at = |t: f32, e: f32, off: f32| { let (p, n) = belt.at(if t >= 1.0 { 0.0 } else { t }); let p = p + n * off; v(cx + x + e * w, p.y, p.x) };
            let snow = |p: Vec3| lerp(&RUBBER, &SNOW, smoothstep(0.56, 0.70, noise3(p * 5.0 + s * 3.0)) * 0.9);
            k.g.grid(n, 1, |t, e| at(t, 2.0 * e - 1.0, 0.013), |_, _, p| snow(p));
            k.g.grid(n, 1, |t, e| at(t, 1.0 - 2.0 * e, -0.013), |_, _, _| RUBBER);
            if !l {
                for e in [-1.0f32, 1.0] {
                    k.g.grid(n, 1, |t, q| at(t, e, 0.013 * e * (1.0 - 2.0 * q)), |_, _, _| RUBBER);
                }
            }
        }
        // Grousers: an aluminium profile with a steel edge, a guide tooth on the inside.
        for i in 0..bars {
            let (p, q) = belt.at((i as f32 + 0.5) / bars as f32);
            k.g.at(place(v(cx, p.y, p.x), Quat::from_rotation_x(q.x.atan2(q.y))));
            let dull = 0.80 + 0.35 * hash1(i as f32 + s);
            let (mut low, mut tip) = (ALU, STEEL);
            low.albedo *= 0.62 * dull;
            tip.albedo *= dull;
            k.slat(v(0.0, 0.024, 0.0), v(HW, 0.012, 0.030), low);
            let e = |x: f32, y: f32, z: f32| v(x, y, z);
            let (w, h) = (HW, HW - 0.030);
            let a = [e(-w, 0.034, -0.017), e(w, 0.034, -0.017), e(w, 0.034, 0.017), e(-w, 0.034, 0.017)];
            let b = [e(-h, 0.076, -0.005), e(h, 0.076, -0.005), e(h, 0.076, 0.005), e(-h, 0.076, 0.005)];
            let base = k.g.m.vertices.len() as u32;
            for (f, nn) in [([a[1], a[0], b[0], b[1]], v(0.0, 0.3, -1.0)), ([a[3], a[2], b[2], b[3]], v(0.0, 0.3, 1.0))] {
                for (j, c) in f.into_iter().enumerate() {
                    k.g.vert(c, nn, if j < 2 { &low } else { &tip });
                }
            }
            k.g.m.indices.extend([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7].map(|i| i + base));
            k.g.poly(&[b[1], b[0], b[3], b[2]], tip);
            k.g.poly(&[a[2], a[1], b[1], b[2]], tip);
            k.g.poly(&[a[0], a[3], b[3], b[0]], tip);
            if !l {
                for x in [s * 0.185] {
                    let q = |x1: f32, y: f32, z: f32| v(x + x1, -y, z);
                    let (a, b) = ([q(-0.022, -0.016, -0.020), q(0.022, -0.016, -0.020), q(0.022, -0.016, 0.020), q(-0.022, -0.016, 0.020)], q(0.0, 0.075, 0.0));
                    for j in 0..4 {
                        k.g.poly(&[a[j], a[(j + 1) % 4], b], GREY);
                    }
                }
            }
        }
        k.g.home();
        // Road wheels with tyres, the idler, the drive sprocket.
        let y = 0.045 + WHEEL_R + 0.02;
        let turns = k.pick(14, 7);
        let all: Vec<(f32, f32, f32)> = WHEELS.iter().map(|&z| (z, y, WHEEL_R)).chain([IDLER]).collect();
        for (i, (z, y, r)) in all.into_iter().enumerate() {
            k.g.at(place(v(cx + s * 0.18, y, z), Quat::from_rotation_z(-s * FRAC_PI_2)));
            let tyre: &[(f32, f32)] = if l { &[(0.0, -0.10), (0.99, -0.10), (0.99, 0.10), (0.70, 0.10)] } else { &[(0.0, -0.110), (0.95, -0.110), (1.0, -0.070), (1.0, 0.070), (0.93, 0.110), (0.74, 0.116)] };
            k.g.lathe(&tyre.iter().map(|&(a, h)| Vec2::new(a * r, h)).collect::<Vec<_>>(), turns, RUBBER);
            let hub = if i == 5 { FRAME } else { RED.seed(i as f32) };
            let disc: &[(f32, f32)] = if l { &[(0.70, 0.10), (0.30, 0.05), (0.0, 0.10)] } else { &[(0.74, 0.116), (0.67, 0.065), (0.34, 0.028), (0.27, 0.075), (0.16, 0.118), (0.0, 0.122)] };
            k.g.lathe(&disc.iter().map(|&(a, h)| Vec2::new(a * r, h)).collect::<Vec<_>>(), turns, hub);
            if !l {
                for b in 0..6 {
                    let a = b as f32 / 6.0 * TAU + i as f32;
                    nut(&mut k, v(a.cos() * r * 0.50, 0.052, a.sin() * r * 0.50), 0.015);
                }
            }
        }
        let (z, y, r) = SPROCKET;
        k.g.at(place(v(cx + s * 0.18, y, z), Quat::from_rotation_z(-s * FRAC_PI_2)));
        let disc = |k: &mut Kit, h: f32| k.g.lathe(&[(0.0, -0.020), (0.88, -0.020), (0.88, 0.020), (0.52, 0.020), (0.46, 0.070), (0.24, 0.090), (0.0, 0.092)].map(|(a, y)| Vec2::new(a * r, y + h)), turns, Material { roughness: 0.4, ..GREY });
        disc(&mut k, 0.0);
        if !l {
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                let d = v(a.cos(), 0.0, a.sin());
                k.stick(d * r * 0.84, d * r * 1.03, Vec2::new(0.020, 0.018), Vec3::Y, ALU);
            }
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + 0.2;
                nut(&mut k, v(a.cos() * r * 0.68, 0.026, a.sin() * r * 0.68), 0.016);
            }
        }
        k.g.home();
        if !l {
            // Wheel rockers, return rollers and the tension screw.
            for z in [1.02, -0.34, -1.02] {
                k.beam(v(cx - s * 0.02, 0.36, z - 0.36), v(cx - s * 0.02, 0.36, z + 0.36), Vec2::new(0.030, 0.050), Vec3::Y, FRAME);
                k.rod(v(cx - s * 0.02, 0.37, z), v(s * 0.78, 0.52, z), 0.040, 8, FRAME);
            }
            for z in [-0.75, 0.70] {
                k.rod(v(cx - 0.40, 0.775, z), v(cx + 0.40, 0.775, z), 0.052, 10, RUBBER);
                k.rod(v(cx - s * 0.30, 0.775, z), v(s * 0.78, 0.70, z), 0.022, 6, FRAME);
            }
            ram(&mut k, v(cx - s * 0.06, 0.52, 1.30), v(cx - s * 0.06, 0.505, 1.95), 0.040, 0.62);
        }
        // The axles of the sprocket and the idler hold the running gear to the frame.
        k.rod(v(cx + s * 0.10, IDLER.1, IDLER.0), v(s * 0.70, IDLER.1 + 0.05, IDLER.0 - 0.02), 0.055, 8, FRAME);
        k.rod(v(cx + s * 0.10, SPROCKET.1, SPROCKET.0), v(s * 0.70, SPROCKET.1, SPROCKET.0), 0.10, 10, FRAME);
    }
    k.g.m
}

// ---------- body ----------
/// The plane through two points of the profile (z, y), outwards to the left going from `a` to `b`, as
/// when climbing the front.
fn front(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = (b - a).normalize();
    (p - a).dot(Vec2::new(d.y, -d.x))
}
/// The outer shape of the cabin: slanted windows, a curved front, rounded corners.
fn cab(p: Vec3) -> f32 {
    let xx = p.x * p.x;
    let side = (p.x.abs() - mix(1.02, 0.91, smoothstep(1.55, 2.80, p.y))) * 0.995;
    let q = Vec2::new(p.z + 0.13 * xx, p.y);
    let low = front(q, Vec2::new(1.42, 1.00), Vec2::new(1.56, 1.62));
    let high = front(q, Vec2::new(1.56, 1.62), Vec2::new(1.02, 2.74));
    let back = front(Vec2::new(-p.z + 0.03 * xx, p.y), Vec2::new(0.66, 1.00), Vec2::new(0.52, 2.74));
    let top = p.y - 2.735 + 0.045 * xx + 0.030 * (p.z - 0.25).powi(2);
    let d = smax(smax(low, high, 0.10), side, 0.26);
    smax(smax(smax(d, back, 0.20), top, 0.17), 0.98 - p.y, 0.05)
}
fn nose(p: Vec3) -> f32 {
    let q = v(p.x, p.y, p.z + 0.10 * p.x * p.x);
    let d = rbox(q - v(0.0, 1.080, 1.66), v(0.84, 0.235, 0.52), 0.09);
    smax(d, front(Vec2::new(p.y, p.z), Vec2::new(1.330, 1.40), Vec2::new(1.180, 2.20)), 0.10)
}
fn hood(p: Vec3) -> f32 {
    let d = rbox(p - v(0.0, 1.330, -1.55), v(0.87 - 0.04 * smoothstep(1.2, 1.7, p.y), 0.42, 0.84), 0.075);
    let top = front(Vec2::new(p.y + 0.05 * p.x * p.x, -p.z), Vec2::new(1.700, 0.70), Vec2::new(1.500, 2.35));
    smax(d, top, 0.14)
}
fn hull(p: Vec3) -> f32 {
    cab(p).min(nose(p)).min(hood(p))
}
struct Pane {
    /// The projection axis: Z for the front and rear, X for the sides.
    dir: Vec3,
    q: [Vec2; 4],
    r: f32,
}
impl Pane {
    fn flat(&self, p: Vec3) -> Vec2 {
        if self.dir.x == 0.0 { Vec2::new(p.x, p.y) } else { Vec2::new(p.z, p.y) }
    }
    fn deep(&self, q: Vec2) -> Vec3 {
        if self.dir.x == 0.0 { v(q.x, q.y, 0.35) } else { v(0.0, q.y, q.x) }
    }
    /// A column along the window axis that cuts the opening.
    fn hole(&self, p: Vec3) -> f32 {
        rquad(self.flat(p), &self.q, self.r).max(0.25 - (p - v(0.0, 0.0, 0.35)).dot(self.dir))
    }
    /// A point at height `off` above the cabin shell.
    fn on(&self, q: Vec2, off: f32) -> Vec3 {
        march(&cab, self.deep(q) + self.dir * 2.0, -self.dir, off)
    }
}
fn panes() -> Vec<Pane> {
    let f = |a: [(f32, f32); 4]| a.map(|(x, y)| Vec2::new(x, y));
    let door = f([(0.36, 1.46), (1.27, 1.60), (0.87, 2.50), (0.36, 2.52)]);
    let rear = f([(-0.52, 1.62), (0.23, 1.62), (0.23, 2.52), (-0.42, 2.50)]);
    let mut o = vec![
        Pane { dir: Vec3::Z, q: f([(-0.85, 1.67), (0.85, 1.67), (0.75, 2.54), (-0.75, 2.54)]), r: 0.075 },
        Pane { dir: Vec3::NEG_Z, q: f([(-0.70, 1.76), (0.70, 1.76), (0.64, 2.50), (-0.64, 2.50)]), r: 0.070 },
    ];
    for dir in [Vec3::X, Vec3::NEG_X] {
        o.push(Pane { dir, q: door, r: 0.060 });
        o.push(Pane { dir, q: rear, r: 0.060 });
    }
    o
}
const WALL: f32 = 0.050;
/// The cabin shell with its openings. The inner side is a mesh of its own: the dome lamp lights it.
fn walls(p: Vec3, w: &[Pane]) -> f32 {
    let d = cab(p);
    let d = smax(d, -(d + WALL), 0.004);
    w.iter().fold(d, |d, w| if w.dir.dot(p - v(0.0, 0.0, 0.35)) > 0.2 { smax(d, -w.hole(p), 0.004) } else { d })
}
fn cabin_paint(r: u32, p: Vec3, n: Vec3) -> Material {
    match r {
        1 => BLACK,
        2 => TRIM,
        3 => Material::new(0.46, 0.42, 0.37, 0.85),
        _ => dusty(p, n, RED.at(p)),
    }
}
fn shell(l: bool) -> MeshData {
    let w = panes();
    let lo = v(-1.06, 0.96, -0.72);
    let hi = v(1.06, 2.78, 1.62);
    let mut k = Kit::new(l as u8);
    let sash = |c: Vec3| c.y > 1.615 && c.y < 2.585;
    if l {
        k.g.m.append(&part(true, cab, lo, hi, 0.036, (0, 330), false, |p, n| cabin_paint(sash(p) as u32, p, n)));
        // From afar the windows are opaque: dark, with the light of the interior.
        for w in &w {
            let q = |a: f32, b: f32| w.on(w.q[0].lerp(w.q[1], a).lerp(w.q[3].lerp(w.q[2], a), b), 0.014);
            let turn = if w.dir.x > 0.0 || w.dir.z < 0.0 { 1.0 } else { 0.0 };
            k.g.both(|g| g.grid(3, 2, |a, b| q((a - turn).abs(), b), |_, b, _| Material { emissive: 2.0 + 2.5 * b, ..Material::new(0.110, 0.075, 0.045, 0.14) }));
        }
        return k.g.m;
    }
    let f = |p: Vec3| walls(p, &w);
    let m = Piece::sdf(f, lo, hi, 0.030, 2_600, true, false).cut(|p| p.y - 1.615).cut(|p| p.y - 2.585).region(move |c| if cab(c) < -0.042 { 2 } else { sash(c) as u32 }).mat(cabin_paint).build(false).0;
    // The outer half: the inner side comes from `shell_inside`.
    k.g.m.append(&half(m, false));
    for w in &w {
        // The glass is sunk into the thickness of the wall, with frost along the edges.
        let big = inset(&w.q, -0.022);
        let size = Vec2::new(big[0].distance(big[1]), big[0].distance(big[3]));
        let turn = if w.dir.x > 0.0 || w.dir.z < 0.0 { 1.0 } else { 0.0 };
        let (nu, nv) = ((size.x / 0.21).ceil() as usize, (size.y / 0.21).ceil() as usize);
        let from = k.g.m.vertices.len();
        k.g.grid(
            nu,
            nv,
            |a, b| { let a = (a - turn).abs(); w.on(big[0].lerp(big[1], a).lerp(big[3].lerp(big[2], a), b), -0.020) },
            |a, b, _| {
                let e = ((2.0 * a - 1.0).abs().powi(6)).max((1.0 - 2.0 * b).max(0.0).powi(4)).max(0.6 * (2.0 * b - 1.0).max(0.0).powi(8));
                Material::new(0.86, 0.93, 0.92, 0.035 + 0.34 * e)
            },
        );
        for (i, q) in k.g.m.vertices[from..].iter_mut().enumerate() {
            let (a, b) = (i % (nu + 1), i / (nu + 1));
            *q = q.with_uv(Vec2::new(a as f32 / nu as f32 * size.x, b as f32 / nv as f32 * size.y));
            q.wind[3] = FLAG_GLASS;
        }
        // The seal.
        let rim: Vec<Vec3> = outline(&w.q, w.r, 3).iter().map(|&q| w.on(q, 0.002)).collect();
        ring(&mut k.g, &rim, 0.012, 4, RUBBER);
    }
    // Doors: seam, hinges, recessed handle, a grab rail on the pillar.
    for s in [-1.0f32, 1.0] {
        let on = |z: f32, y: f32, off: f32| march(&cab, v(s * 2.0, y, z), v(-s, 0.0, 0.0), off);
        let door = [(0.295, 1.05), (1.26, 1.05), (1.345, 1.58), (0.93, 2.585), (0.295, 2.60), (0.295, 1.05)].map(|(z, y)| on(z, y, 0.0));
        seam(&mut k.g, &cab, &door, 0.011, Material::new(0.008, 0.008, 0.009, 0.8));
        for (z, y) in [(1.27, 1.20), (1.33, 1.50)] {
            let c = on(z, y, 0.010);
            k.rod(c - Vec3::Y * 0.045, c + Vec3::Y * 0.045, 0.014, 7, BLACK);
            k.slat(on(z - 0.045, y, 0.004), v(0.005, 0.030, 0.040), BLACK);
        }
        let c = on(0.42, 1.33, 0.0);
        k.slat(c, v(0.006, 0.034, 0.070), BLACK);
        k.g.tube(&[on(0.365, 1.345, 0.004), on(0.375, 1.345, 0.030), on(0.465, 1.345, 0.030), on(0.475, 1.345, 0.004)], &[0.010], 6, STEEL);
        k.g.tube(&[on(0.30, 1.72, 0.0), on(0.30, 1.76, 0.060), on(0.30, 2.34, 0.060), on(0.30, 2.38, 0.0)], &[0.013], 7, CREAM);
        // The number on the door and the sun of the ski patrol.
        spot(&mut k, facing(on(0.90, 1.32, 0.0035), v(s, 0.0, 0.0)), |k| text(k, "07", Vec3::ZERO, 0.17, CREAM));
        spot(&mut k, facing(on(-0.24, 1.28, 0.004), v(s, 0.0, 0.0)), |k| {
            let at = |a: f32, q: f32| v(-a.cos() * q, a.sin() * q - 0.05, 0.0);
            let disc: Vec<Vec3> = (0..=10).map(|i| at(i as f32 / 10.0 * PI, 0.065)).collect();
            k.g.poly(&disc, CREAM);
            for i in 0..9 {
                let a = (i as f32 + 0.5) / 9.0 * PI;
                k.g.poly(&[at(a + 0.10, 0.088), at(a - 0.10, 0.088), at(a, if i % 2 == 0 { 0.20 } else { 0.15 })], CREAM);
            }
        });
        // A mirror on an arm.
        let (a, b) = (on(1.02, 2.30, 0.0), on(1.12, 1.92, 0.0));
        let c = v(s * 1.40, 2.14, 1.30);
        k.g.tube(&[a, v(s * 1.22, 2.36, 1.24), c + Vec3::Y * 0.13], &[0.012], 6, BLACK);
        k.g.tube(&[b, v(s * 1.24, 1.93, 1.26), c - Vec3::Y * 0.13], &[0.012], 6, BLACK);
        spot(&mut k, turn(c, -s * 0.22), |k| {
            k.board(Vec3::ZERO, v(0.092, 0.150, 0.034), BLACK);
            k.g.both(|g| g.poly(&[v(0.074, -0.132, -0.0350), v(-0.074, -0.132, -0.0350), v(-0.074, 0.132, -0.0350), v(0.074, 0.132, -0.0350)], Material::new(0.52, 0.56, 0.62, 0.06)));
        });
    }
    // The wipers rest on the windscreen.
    for (x, lean) in [(-0.40, 0.30f32), (0.36, 0.30)] {
        let on = |t: f32, x1: f32, off: f32| w[0].on(Vec2::new(x + lean * t + x1, 1.655 + 0.62 * t), off);
        k.g.tube(&[on(-0.06, 0.0, 0.0), on(-0.06, 0.0, 0.030), on(0.10, 0.0, 0.028), on(0.62, 0.0, 0.012)], &[0.011, 0.011, 0.008, 0.006], 5, BLACK);
        let blade: Vec<Vec3> = (0..=4).map(|i| { let t = 0.22 + 0.72 * i as f32 / 4.0; on(t, 0.0, -0.004) }).collect();
        k.g.tube(&blade, &[0.008], 4, RUBBER);
    }
    k.g.m
}
/// Faces of the shell turned into the cabin (`inner`) or outwards.
fn half(m: MeshData, inner: bool) -> MeshData {
    let keep: Vec<u32> = m.indices.as_chunks::<3>().0.iter().filter(|t| {
        let c = t.iter().map(|&i| Vec3::from(m.vertices[i as usize].pos)).sum::<Vec3>() / 3.0;
        (cab(c) < -0.042) == inner
    }).flatten().copied().collect();
    let mut o = MeshData { vertices: m.vertices, indices: keep };
    // `finish` will remove the spare vertices: it numbers only the used ones.
    o.vertices.shrink_to_fit();
    o
}
fn shell_inside(l: bool) -> MeshData {
    if l {
        return MeshData::default();
    }
    let w = panes();
    let f = |p: Vec3| walls(p, &w);
    let sash = |c: Vec3| c.y > 1.615 && c.y < 2.585;
    let m = Piece::sdf(f, v(-1.06, 0.96, -0.72), v(1.06, 2.78, 1.62), 0.030, 2_600, true, false).cut(|p| p.y - 1.615).cut(|p| p.y - 2.585).region(move |c| if cab(c) >= -0.042 { sash(c) as u32 } else if c.y > 2.585 { 3 } else { 2 }).mat(cabin_paint).build(false).0;
    half(m, true)
}
/// The profile of the fender along the machine: (z, height of the top).
const FENDER: [(f32, f32); 11] = [(2.50, 0.800), (2.38, 0.915), (2.18, 0.995), (1.85, 1.035), (0.9, 1.045), (0.0, 1.045), (-1.0, 1.045), (-1.85, 1.035), (-2.20, 1.000), (-2.42, 0.915), (-2.54, 0.800)];
fn body(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    // The tub of the frame between the tracks.
    let tub = |p: Vec3| {
        let d = rbox(p - v(0.0, 0.715, -0.05), v(0.77, 0.320, 2.30), 0.05);
        smax(d, front(Vec2::new(-p.y, p.z), Vec2::new(-0.95, 2.30), Vec2::new(-0.40, 1.85)).max(front(Vec2::new(-p.y, -p.z), Vec2::new(-0.95, 2.42), Vec2::new(-0.40, 2.05))), 0.05)
    };
    k.g.m.append(&part(l, tub, v(-0.80, 0.38, -2.40), v(0.80, 1.06, 2.30), 0.050, (320, 90), false, |p, n| dusty(p, n, FRAME.at(p))));
    // The hood with recesses for the grilles.
    let hollow = |p: Vec3| {
        let side = rbox(v(p.x.abs(), p.y, p.z) - v(0.87, 1.330, -1.62), v(0.055, 0.140, 0.47), 0.02);
        let rear = rbox(p - v(0.0, 1.290, -2.40), v(0.60, 0.185, 0.060), 0.02);
        smax(hood(p), -side.min(rear), 0.008)
    };
    if l {
        k.g.m.append(&part(true, hood, v(-0.92, 0.88, -2.44), v(0.92, 1.78, -0.66), 0.045, (0, 130), false, |p, n| dusty(p, n, RED.at(p))));
        k.g.m.append(&part(true, nose, v(-0.88, 0.82, 1.0), v(0.88, 1.36, 2.24), 0.045, (0, 130), false, |p, n| dusty(p, n, RED.at(p))));
    } else {
        let m = Piece::sdf(hollow, v(-0.92, 0.88, -2.44), v(0.92, 1.78, -0.66), 0.030, 900, true, false).cut(|p| hood(p) + 0.020).region(|c| (hood(c) < -0.020) as u32).mat(|r, p, n| if r == 1 { BLACK } else { dusty(p, n, RED.at(p)) }).build(false).0;
        k.both(|k| k.g.m.append(&m));
        let grille = |p: Vec3| smax(nose(p), -rbox(p - v(0.0, 1.030, 2.20), v(0.34, 0.085, 0.10), 0.02), 0.008);
        let m = Piece::sdf(grille, v(-0.88, 0.82, 1.0), v(0.88, 1.36, 2.24), 0.030, 600, true, false).cut(|p| nose(p) + 0.020).region(|c| (nose(c) < -0.020) as u32).mat(|r, p, n| if r == 1 { BLACK } else { dusty(p, n, RED.at(p)) }).build(false).0;
        k.both(|k| k.g.m.append(&m));
    }
    // Fenders over the tracks with a turned edge.
    for s in [-1.0f32, 1.0] {
        let line = FENDER;
        let nu = k.pick(line.len() - 1, 5);
        let across: &[(f32, f32)] = if l { &[(0.80, 0.0), (2.02, 0.0)] } else { &[(0.80, 0.0), (1.42, 0.010), (1.93, 0.0), (1.995, -0.016), (2.020, -0.052), (2.020, -0.095)] };
        let nv = across.len() - 1;
        let f = |u: f32, t: f32| {
            let i = (u * (line.len() - 1) as f32).round() as usize;
            let ((z, y), (x, d)) = (line[i], across[(t * nv as f32).round() as usize]);
            v(s * x, y + d, z)
        };
        // Facing outwards: the winding depends on the side.
        let raw = sheet(nu, nv, |_, _| 0.022, |u, t| f(if s > 0.0 { 1.0 - u } else { u }, t));
        k.g.m.append(&Piece::raw(raw, Normal::Crease(0.80)).mat(move |_, p, n| if n.y < -0.3 { BLACK } else { dusty(p, n, RED.at(p)) }).build(true).0);
        if l {
            continue;
        }
        // The step by the door: a ribbed rubber mat and steps on the frame.
        k.slat(v(s * 1.44, 1.057, 0.66), v(0.42, 0.010, 0.60), RUBBER);
        for i in 0..9 {
            k.slat(v(s * 1.44, 1.072, 0.14 + 0.13 * i as f32), v(0.39, 0.006, 0.018), Material::new(0.045, 0.045, 0.048, 0.6));
        }
        for (z0, z1) in [(-1.95, -1.55), (-1.45, -1.05)] {
            for (a, b) in [((z0, 1.12), (z1, 1.12)), ((z0, 1.02), (z0, 1.12)), ((z1, 1.02), (z1, 1.12))] {
                k.rod(v(s * 1.88, a.1, a.0), v(s * 1.88, b.1, b.0), 0.013, 6, BLACK);
            }
        }
        // Mud flaps and reflectors.
        k.slat(v(s * 1.44, 0.64, -2.555), v(0.50, 0.17, 0.008), RUBBER);
        k.slat(v(s * 1.86, 0.72, -2.566), v(0.045, 0.030, 0.006), TAIL);
        k.slat(v(s * 2.026, 0.985, 2.02), v(0.006, 0.020, 0.050), AMBER);
        for i in 0..7 {
            bolt(&mut k, v(s * 1.90, 1.042, -2.0 + 0.62 * i as f32), Vec3::Y, 0.011);
        }
        // A tool box on the rear fender.
        let c = v(s * 1.36, 1.195, -1.75);
        k.board(c, v(0.27, 0.140, 0.38), FRAME);
        k.board(c + Vec3::Y * 0.148, v(0.280, 0.016, 0.39), BLACK);
        for z in [-0.20, 0.20] {
            k.slat(c + v(s * 0.275, 0.115, z), v(0.008, 0.040, 0.022), STEEL);
        }
        // The side grille: louvres in a recess, a frame.
        for i in 0..7 {
            let y = 1.215 + 0.038 * i as f32;
            k.stick(v(s * 0.835, y, -2.07), v(s * 0.835, y, -1.17), Vec2::new(0.022, 0.004), v(s * 0.55, 1.0, 0.0), GREY);
        }
        // Hood seams, latches, hinges.
        let gap = Material::new(0.008, 0.008, 0.009, 0.8);
        seam(&mut k.g, &hood, &[v(s * 0.90, 1.515, -2.36), v(s * 0.90, 1.515, -0.74)], 0.010, gap);
        seam(&mut k.g, &hood, &[v(s * 0.44, 1.80, -0.72), v(s * 0.44, 1.75, -2.30), v(s * 0.44, 1.50, -2.45)], 0.010, gap);
        for z in [-1.95, -1.15] {
            let c = press(&hood, v(s * 0.95, 1.500, z), 0.004);
            k.slat(c, v(0.010, 0.036, 0.024), BLACK);
            k.g.tube(&[c + v(s * 0.010, 0.028, 0.0), c + v(s * 0.022, 0.0, 0.0), c + v(s * 0.012, -0.030, 0.0)], &[0.007], 5, STEEL);
        }
        // The lettering on the hood and a stripe.
        seam(&mut k.g, &hood, &[v(s * 0.90, 1.160, -2.30), v(s * 0.90, 1.160, -0.78)], 0.022, CREAM);
        seam(&mut k.g, &cab, &[v(s * 1.05, 1.160, -0.56), v(s * 1.05, 1.160, 0.26)], 0.022, CREAM);
        spot(&mut k, facing(press(&hood, v(s * 0.95, 1.585, -1.10), 0.004), gradient(&hood, press(&hood, v(s * 0.95, 1.585, -1.10), 0.0), 0.01)), |k| drawing(k, PAW, Vec3::ZERO, 0.115, CREAM));
    }
    // Cross seams, the rear grille, the number plate.
    if !l {
        seam(&mut k.g, &hood, &[v(-0.92, 1.0, -1.02), v(-0.90, 1.75, -1.02), v(0.90, 1.75, -1.02), v(0.92, 1.0, -1.02)], 0.010, Material::new(0.008, 0.008, 0.009, 0.8));
        for i in 0..8 {
            k.stick(v(-0.59, 1.135 + 0.045 * i as f32, -2.365), v(0.59, 1.135 + 0.045 * i as f32, -2.365), Vec2::new(0.022, 0.004), v(0.0, 1.0, -0.55), GREY);
        }
        for x in [-0.30, 0.0, 0.30] {
            k.slat(v(x, 1.290, -2.375), v(0.010, 0.175, 0.010), BLACK);
        }
        for i in 0..4 {
            let y = 0.970 + 0.040 * i as f32;
            k.stick(v(-0.33, y, 2.135), v(0.33, y, 2.135), Vec2::new(0.016, 0.004), v(0.0, 1.0, 0.5), GREY);
        }
        k.slat(v(-0.45, 1.02, -2.405), v(0.13, 0.050, 0.006), CREAM);
        spot(&mut k, turn(v(-0.45, 1.02, -2.4125), 0.0), |k| text(k, "707", Vec3::ZERO, 0.055, BLACK));
        // The tail light and turn signals.
        for s in [-1.0f32, 1.0] {
            k.board(v(s * 0.74, 1.09, -2.395), v(0.065, 0.045, 0.030), BLACK);
            k.slat(v(s * 0.755, 1.09, -2.424), v(0.040, 0.032, 0.004), TAIL);
            k.slat(v(s * 0.700, 1.09, -2.424), v(0.012, 0.032, 0.004), AMBER);
        }
        // A rack over the hood: rail, shovel, a coil of cable.
        let rail: Vec<Vec3> = [(-0.70, -0.92), (-0.76, -1.00), (-0.76, -2.16), (-0.70, -2.24), (0.70, -2.24), (0.76, -2.16), (0.76, -1.00), (0.70, -0.92)].map(|(x, z): (f32, f32)| v(x, 1.905 + 0.02 * (z + 1.6), z)).to_vec();
        ring(&mut k.g, &rail, 0.019, 7, BLACK);
        for (x, z) in [(-0.755, -1.05), (0.755, -1.05), (-0.755, -2.12), (0.755, -2.12), (-0.755, -1.58), (0.755, -1.58)] {
            k.rod(v(x, 1.56, z), v(x, 1.90, z), 0.015, 6, BLACK);
        }
        for z in [-1.30, -1.75] {
            k.rod(v(-0.75, 1.895, z), v(0.75, 1.895, z), 0.014, 6, BLACK);
        }
        k.g.tube(&[v(-0.52, 1.930, -2.20), v(-0.48, 1.932, -1.20)], &[0.017], 7, PLANK);
        k.g.tube(&[v(-0.56, 1.930, -2.21), v(-0.48, 1.930, -2.21)], &[0.015], 6, RED);
        k.g.both(|g| g.grid(4, 4, |a, b| { let (x, z) = (a * 2.0 - 1.0, b); v(-0.475 - x * 0.115 * (1.0 - 0.25 * z * z), 1.925 + 0.030 * x * x, -1.22 + 0.30 * z) }, |_, _, _| WORN.at(Vec3::ZERO)));
        for i in 0..2 {
            let coil: Vec<Vec3> = (0..14).map(|j| { let a = j as f32 / 14.0 * TAU; v(0.36 + a.cos() * (0.17 - 0.012 * (i % 2) as f32), 1.935 + 0.026 * i as f32, -1.55 + a.sin() * (0.17 - 0.012 * (i % 2) as f32)) }).collect();
            ring(&mut k.g, &coil, 0.014, 5, Paint::new(Material::new(0.50, 0.17, 0.035, 0.8), Material::new(0.62, 0.30, 0.08, 0.8), v(30.0, 30.0, 30.0)));
        }
        // Paint chips and wear on the corners and by the steps.
        for i in 0..60 {
            let h = |q: f32| hash1(i as f32 * 3.7 + q);
            let s = if h(0.0) < 0.5 { -1.0 } else { 1.0 };
            let at = match i % 5 {
                0 => v(s * 0.86, 1.72 - 0.05 * h(1.0), mix(-2.2, -0.8, h(2.0))),
                1 => v(s * mix(0.2, 0.86, h(1.0)), mix(0.92, 1.20, h(2.0)), 2.24),
                2 => v(s * 1.05, mix(1.0, 1.24, h(1.0)), mix(0.2, 1.30, h(2.0))),
                3 => v(s * 0.90, mix(1.02, 1.15, h(1.0)), mix(-2.36, -0.8, h(2.0))),
                _ => v(s * 0.86, mix(0.95, 1.6, h(1.0)), -2.42),
            };
            let m = if h(3.0) < 0.45 { Material::new(0.230, 0.200, 0.180, 0.5) } else { Material::new(0.150, 0.022, 0.014, 0.5) };
            let r = 0.006 + 0.020 * h(4.0) * h(5.0);
            patch(&mut k.g, &hull, at, r, 0.0, 5, v(1.0, 0.55 + h(6.0), 1.4), m);
        }
    }
    // The exhaust: a pipe in a perforated shroud, soot at the end.
    let soot = |p: Vec3| lerp(&Material::new(0.260, 0.235, 0.210, 0.34), &Material::new(0.014, 0.012, 0.012, 0.9), smoothstep(2.35, 2.68, p.y + 0.05 * noise3(p * 20.0)));
    let (x, z) = (0.70, -0.86);
    let pipe = [v(x, 1.55, z), v(x, 2.30, z), v(x, 2.52, z), v(x + 0.02, 2.62, z - 0.05), v(x + 0.05, 2.70, z - 0.15)];
    k.g.tube_with(&pipe, |_, _| 0.052, k.pick(12, 5), |_, p| soot(p), Some(&|_| Material::new(0.006, 0.005, 0.005, 0.95)));
    if !l {
        k.g.both(|g| g.lathe_at(v(x, 0.0, z), &[Vec2::new(0.060, 1.690), Vec2::new(0.080, 1.700), Vec2::new(0.080, 2.330), Vec2::new(0.056, 2.345)], 14, Material::new(0.110, 0.108, 0.110, 0.38)));
        for j in 0..5 {
            for i in 0..8 {
                let a = (i as f32 + 0.5 * (j % 2) as f32) / 8.0 * TAU;
                let d = v(a.cos(), 0.0, a.sin());
                spot(&mut k, facing(v(x, 1.79 + 0.115 * j as f32, z) + d * 0.0805, d), |k| k.g.both(|g| g.poly(&[v(0.009, -0.034, 0.0), v(-0.009, -0.034, 0.0), v(-0.009, 0.034, 0.0), v(0.009, 0.034, 0.0)], Material::new(0.010, 0.010, 0.010, 0.9))));
            }
        }
        for y in [1.74, 2.28] {
            k.g.lathe_at(v(x, y, z), &[Vec2::new(0.080, -0.012), Vec2::new(0.086, -0.012), Vec2::new(0.086, 0.012), Vec2::new(0.080, 0.012)], 14, STEEL);
        }
    }
    // Headlights on the nose: housing, reflector, lens.
    for s in [-1.0f32, 1.0] {
        for (x, r) in [(0.70, 0.088), (0.50, 0.070)] {
            let c = march(&nose, v(s * x, 1.075, 3.0), Vec3::NEG_Z, 0.0);
            k.g.at(place(c, Quat::from_rotation_x(FRAC_PI_2)));
            k.g.lathe(&[Vec2::new(r * 1.14, -0.045), Vec2::new(r * 1.14, 0.022), Vec2::new(r, 0.026), Vec2::new(r * 0.94, 0.014)], k.pick(14, 6), BLACK);
            k.g.lathe(&[Vec2::new(r * 0.95, 0.014), Vec2::new(r * 0.55, 0.022), Vec2::new(0.0, 0.025)], k.pick(14, 6), LAMP);
            k.g.home();
        }
    }
    // Towing shackles.
    if !l {
        for s in [-1.0f32, 1.0] {
            k.g.tube(&[v(s * 0.38, 0.62, 2.12), v(s * 0.38, 0.62, 2.28), v(s * 0.28, 0.62, 2.28), v(s * 0.28, 0.62, 2.12)], &[0.020], 7, AMBER_PAINT);
        }
    }
    k.g.m
}
const AMBER_PAINT: Material = Material::new(0.560, 0.200, 0.030, 0.45);

/// The roof: a light bar with separate lamps, a beacon, a hatch, an antenna.
fn roof(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    let top = |x: f32, z: f32| march(&cab, v(x, 3.4, z), Vec3::NEG_Y, 0.0);
    // A lamp: ribbed housing, frame, a lens made of cells. Faces −Z.
    let spotlight = |k: &mut Kit, c: Vec3, n: Vec3, w: f32, h: f32| {
        spot(k, facing(c, n), |k| {
            k.board(v(0.0, 0.0, 0.030), v(w, h, 0.034), BLACK);
            let (nu, nv) = k.pick((4, 1), (1, 1));
            for i in 0..nu {
                let x = -w * 0.86 + w * 1.72 * (i as f32 + 0.5) / nu as f32;
                let q = w * 0.80 / nu as f32;
                for _ in 0..nv {
                    k.g.both(|g| g.poly(&[v(x + q, -h * 0.74, -0.0065), v(x - q, -h * 0.74, -0.0065), v(x - q, h * 0.74, -0.0065), v(x + q, h * 0.74, -0.0065)], LAMP));
                }
            }
            if k.near() {
                for i in 0..4 {
                    k.slat(v(0.0, -h * 0.7 + h * 0.47 * i as f32, 0.068), v(w * 0.86, 0.003, 0.012), BLACK);
                }
                k.stick(v(-w - 0.010, 0.0, 0.03), v(-w - 0.010, -h - 0.035, 0.03), Vec2::new(0.004, 0.012), Vec3::Z, GREY);
                k.stick(v(w + 0.010, 0.0, 0.03), v(w + 0.010, -h - 0.035, 0.03), Vec2::new(0.004, 0.012), Vec3::Z, GREY);
            }
        });
    };
    let bar = |x: f32| v(x, 2.800, 0.98 - 0.10 * x * x);
    let p: Vec<Vec3> = (0..=6).map(|i| bar(-0.84 + 0.28 * i as f32)).collect();
    k.g.tube(&p, &[0.020], k.pick(8, 4), BLACK);
    for x in [-0.72, -0.44, -0.16, 0.16, 0.44, 0.72] {
        spotlight(&mut k, bar(x) + v(0.0, 0.078, 0.015), v(0.10 * x, -0.16, 1.0), 0.100, 0.046);
    }
    for s in [-1.0f32, 1.0] {
        if !l {
            for x in [0.30, 0.80] {
                k.rod(top(s * x, 0.86) - Vec3::Y * 0.01, bar(s * x), 0.013, 6, BLACK);
            }
        }
        spotlight(&mut k, v(s * 0.72, 2.775, -0.44), v(0.12 * s, -0.30, -1.0), 0.080, 0.050);
    }
    // A beacon under a clear dome.
    let c = top(-0.52, 0.10);
    k.g.lathe_at(c, &[Vec2::new(0.082, -0.02), Vec2::new(0.082, 0.035), Vec2::new(0.060, 0.044)], k.pick(14, 6), BLACK);
    k.g.lathe_at(c, &[Vec2::new(0.066, 0.042), Vec2::new(0.066, 0.125), Vec2::new(0.052, 0.160), Vec2::new(0.024, 0.176), Vec2::new(0.0, 0.178)], k.pick(14, 6), AMBER);
    if !l {
        for i in 0..7 {
            let a = i as f32 / 7.0 * TAU;
            k.stick(c + v(a.cos() * 0.069, 0.045, a.sin() * 0.069), c + v(a.cos() * 0.069, 0.125, a.sin() * 0.069), Vec2::new(0.0025, 0.004), v(a.cos(), 0.0, a.sin()), Material::new(0.20, 0.05, 0.01, 0.4));
        }
        // The air-conditioning hatch and the roof seam.
        let ac = top(0.18, -0.02);
        k.board(ac + Vec3::Y * 0.022, v(0.30, 0.053, 0.26), Material::new(0.115, 0.115, 0.120, 0.5));
        for i in 0..6 {
            k.slat(ac + v(0.0, 0.078, -0.16 + 0.064 * i as f32), v(0.22, 0.004, 0.012), BLACK);
        }
        let a = top(0.66, -0.26);
        k.g.tube(&[a, a + Vec3::Y * 0.05], &[0.022, 0.016], 8, BLACK);
        k.g.tube(&[a + Vec3::Y * 0.04, a + v(0.01, 0.16, -0.05), a + v(0.02, 0.28, -0.14)], &[0.005, 0.004, 0.002], 4, BLACK);
    }
    k.g.m
}

// ---------- interior ----------
const WHEEL: Vec3 = v(0.0, 1.765, 0.64);
/// The axis of the steering wheel: tilted towards the driver.
const COLUMN: Vec3 = v(0.0, 0.423, -0.906);
/// The top of the wheel: it stands steeply, or a wrist on it is never straight.
const WHEEL_UP: Vec3 = v(0.0, 0.906, 0.423);
const WHEEL_R2: f32 = 0.165;
const STICK: Vec3 = v(-0.365, 1.735, 0.50);
fn rim(a: f32) -> Vec3 {
    WHEEL + (Vec3::X * a.cos() + WHEEL_UP * a.sin()) * WHEEL_R2
}
fn salon(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    if l {
        return k.g.m;
    }
    let screen = |r: f32, g: f32, b: f32, e: f32| Material { emissive: e, ..Material::new(r, g, b, 0.3) };
    // Floor, mat, rear shelf.
    k.slat(v(0.0, 1.035, 0.42), v(0.94, 0.015, 0.90), Material::new(0.045, 0.043, 0.043, 0.85));
    for i in 0..7 {
        k.slat(v(0.0, 1.054, 0.62 + 0.075 * i as f32), v(0.36, 0.005, 0.014), RUBBER);
    }
    k.board(v(0.0, 1.30, -0.44), v(0.86, 0.26, 0.12), TRIM);
    // The dashboard: an arc along the windscreen with a hood.
    let dash = |p: Vec3| {
        let z = p.z + 0.13 * p.x * p.x;
        let d = rbox(v(p.x, p.y - 1.42, z - 1.34), v(0.86, 0.20, 0.14), 0.05);
        let lip = rbox(v(p.x, p.y - 1.625, z - 1.25), v(0.40, 0.045, 0.13), 0.035);
        let d = smin(d, lip, 0.05);
        smax(d, front(Vec2::new(-z, p.y), Vec2::new(-1.12, 1.30), Vec2::new(-1.30, 1.70)) - 0.06, 0.03)
    };
    k.g.m.append(&part(false, dash, v(-0.90, 1.18, 0.95), v(0.90, 1.70, 1.52), 0.030, (460, 0), false, |p, _| { let mut m = TRIM; m.albedo *= 0.55 + 0.25 * noise3(p * 40.0); m }));
    // The instrument cluster faces the driver: a screen, dials, a row of buttons.
    let face = v(0.0, 0.50, -0.86).normalize();
    let at = march(&dash, v(0.0, 1.50, 0.6), Vec3::Z, 0.003);
    spot(&mut k, facing(at, face), |k| {
        let quad = |k: &mut Kit, x: f32, y: f32, w: f32, h: f32, z: f32, m: Material| k.g.poly(&[v(x + w, y - h, z), v(x - w, y - h, z), v(x - w, y + h, z), v(x + w, y + h, z)], m);
        k.board(v(0.0, 0.0, 0.006), v(0.30, 0.085, 0.012), BLACK);
        quad(k, 0.0, 0.0, 0.105, 0.066, -0.0075, screen(0.030, 0.10, 0.13, 9.0));
        for (i, h) in [0.026, 0.040, 0.018, 0.034, 0.046, 0.030].into_iter().enumerate() {
            quad(k, -0.075 + 0.030 * i as f32, -0.058 + h * 0.5, 0.010, h * 0.5, -0.0085, screen(0.06, 0.42, 0.36, 12.0));
        }
        quad(k, 0.0, 0.040, 0.090, 0.004, -0.0085, screen(0.60, 0.26, 0.05, 12.0));
        for s in [-1.0f32, 1.0] {
            let c = v(s * 0.20, 0.004, -0.008);
            let dial: Vec<Vec3> = (0..12).map(|i| { let a = i as f32 / 12.0 * TAU; c + v(-a.cos(), a.sin(), 0.0) * 0.060 }).collect();
            k.g.poly(&dial, screen(0.045, 0.050, 0.055, 3.0));
            for i in 0..7 {
                let a = -0.6 + i as f32 * 0.73;
                let d = v(-a.cos(), a.sin(), 0.0);
                k.stick(c + d * 0.043 - Vec3::Z * 0.001, c + d * 0.054 - Vec3::Z * 0.001, Vec2::new(0.0016, 0.001), Vec3::Z, screen(0.6, 0.56, 0.45, 9.0));
            }
            let a = 0.9 + s * 0.6;
            k.stick(c - Vec3::Z * 0.002, c + v(-a.cos(), a.sin(), 0.0) * 0.046 - Vec3::Z * 0.002, Vec2::new(0.0022, 0.001), Vec3::Z, screen(0.70, 0.12, 0.03, 12.0));
        }
        for i in 0..8 {
            quad(k, -0.245 + 0.07 * i as f32, -0.108, 0.018, 0.010, -0.004, [screen(0.6, 0.3, 0.05, 8.0), screen(0.08, 0.35, 0.10, 8.0), GREY, GREY, screen(0.55, 0.05, 0.03, 6.0), GREY, GREY, GREY][i]);
        }
    });
    // The slope map screen on a bracket to the right of the driver.
    let c = v(-0.50, 1.86, 0.98);
    k.g.tube(&[v(-0.52, 1.56, 1.14), v(-0.54, 1.72, 1.10), c + v(0.0, 0.0, 0.03)], &[0.014], 7, BLACK);
    spot(&mut k, facing(c, v(0.42, 0.10, -0.78)), |k| {
        k.board(Vec3::ZERO, v(0.150, 0.105, 0.013), BLACK);
        k.g.grid(6, 5, |a, b| v(0.137 * (2.0 * b - 1.0), 0.092 * (2.0 * a - 1.0), -0.0142), |a, b, _| {
            // The slope from above: contour lines, with a light strip of the finished piste over
            // them.
            let t = noise3(v(a * 3.0, b * 3.0, 2.0));
            screen(0.030 + 0.10 * t, 0.15 + 0.22 * t, 0.17 + 0.10 * (1.0 - t), 9.0)
        });
        let road: Vec<Vec3> = (0..6).map(|i| { let t = i as f32 / 5.0; v(-0.09 + 0.17 * t + 0.02 * (t * 7.0).sin(), -0.075 + 0.15 * t, -0.0155) }).collect();
        for e in road.windows(2) {
            k.stick(e[0], e[1], Vec2::new(0.007, 0.0006), Vec3::Z, screen(0.70, 0.30, 0.06, 14.0));
        }
    });
    // Steering column, wheel, pedals.
    k.g.tube(&[v(0.0, 1.05, 1.10), v(0.0, 1.38, 0.93), WHEEL - COLUMN * 0.03], &[0.045, 0.038, 0.030], 10, BLACK);
    let loop_: Vec<Vec3> = (0..18).map(|i| rim(i as f32 / 18.0 * TAU)).collect();
    ring(&mut k.g, &loop_, 0.0150, 6, Material::new(0.030, 0.028, 0.028, 0.60));
    for a in [0.55, PI - 0.55, 1.5 * PI] {
        k.beam(WHEEL, rim(a), Vec2::new(0.016, 0.006), COLUMN, GREY);
    }
    spot(&mut k, stand(WHEEL, COLUMN), |k| k.g.lathe(&[Vec2::new(0.0, -0.02), Vec2::new(0.044, -0.02), Vec2::new(0.044, 0.010), Vec2::new(0.034, 0.020), Vec2::new(0.0, 0.022)], 12, BLACK));
    for (x, z) in [(-0.17, 1.12), (0.17, 1.12)] {
        k.beam(v(x, 1.10, z), v(x, 1.24, z + 0.05), Vec2::new(0.045, 0.008), v(0.0, 0.3, -1.0), RUBBER);
    }
    // The seat: cushion and back with side support, headrest, air suspension.
    let seat = |p: Vec3| {
        let q = v(p.x.abs(), p.y, p.z);
        let base = rbox(p - v(0.0, 1.395, 0.24), v(0.25, 0.060, 0.255), 0.045) - 0.018 * smoothstep(0.12, 0.22, q.x) * smoothstep(1.36, 1.44, p.y);
        let b = Quat::from_rotation_x(0.16) * (p - v(0.0, 1.76, -0.075));
        let back = rbox(b, v(0.245 - 0.05 * smoothstep(0.10, 0.34, b.y), 0.355, 0.055), 0.05) - 0.030 * smoothstep(0.12, 0.21, q.x) * smoothstep(-0.02, 0.04, b.z);
        let head = rbox(Quat::from_rotation_x(0.10) * (p - v(0.0, 2.235, -0.115)), v(0.135, 0.090, 0.045), 0.04);
        smin(smin(base, back, 0.05), head, 0.01)
    };
    let cloth = Paint::new(Material { sheen: 0.4, ..Material::new(0.045, 0.047, 0.056, 0.9) }, Material { sheen: 0.4, ..Material::new(0.070, 0.072, 0.084, 0.9) }, v(30.0, 30.0, 30.0));
    let m = Piece::sdf(seat, v(-0.30, 1.30, -0.24), v(0.30, 2.36, 0.54), 0.018, 800, false, false).cut(|p| p.x.abs() - 0.150).region(|c| (c.x.abs() < 0.150) as u32).mat(|r, p, _| if r == 1 { Material { sheen: 0.4, ..Material::new(0.30, 0.055, 0.030, 0.88) } } else { cloth.at(p) }).build(false).0;
    k.g.m.append(&m);
    for x in [-0.055, 0.055] {
        k.rod(v(x, 2.06, -0.115), v(x, 2.19, -0.118), 0.008, 6, STEEL);
    }
    for i in 0..4 {
        k.slat(v(0.0, 1.085 + 0.066 * i as f32, 0.18), v(0.19 - 0.012 * (i % 2) as f32, 0.026, 0.17), Material::new(0.022, 0.022, 0.024, 0.7));
    }
    // Armrest consoles: joystick and buttons on the right, a cup holder on the left.
    for s in [-1.0f32, 1.0] {
        k.board(v(s * 0.365, 1.535, 0.31), v(0.075, 0.035, 0.26), TRIM);
        k.beam(v(s * 0.335, 1.30, 0.12), v(s * 0.355, 1.51, 0.18), Vec2::new(0.025, 0.045), Vec3::Z, BLACK);
    }
    k.g.lathe_at(v(STICK.x, 1.570, STICK.z), &[Vec2::new(0.044, 0.0), Vec2::new(0.040, 0.014), Vec2::new(0.030, 0.026), Vec2::new(0.030, 0.034), Vec2::new(0.018, 0.052), Vec2::new(0.012, 0.070)], 10, RUBBER);
    k.g.tube(&[v(STICK.x, 1.630, STICK.z), STICK - Vec3::Y * 0.045, STICK, STICK + v(0.0, 0.042, 0.006), STICK + v(0.0, 0.064, 0.010)], &[0.011, 0.020, 0.0225, 0.024, 0.016], 9, BLACK);
    k.ball(STICK + v(0.006, 0.066, -0.004), 0.008, 6, screen(0.60, 0.05, 0.03, 6.0));
    for i in 0..6 {
        k.slat(v(-0.390 + 0.05 * (i % 2) as f32, 1.573, 0.20 + 0.055 * (i / 2) as f32), v(0.014, 0.006, 0.016), [screen(0.60, 0.30, 0.05, 7.0), GREY, GREY, screen(0.07, 0.35, 0.10, 7.0), GREY, RED.a][i]);
    }
    // A thermos and a mug in the cup holder, a radio on the pillar.
    let c = v(0.62, 1.615, 1.10);
    k.g.lathe_at(c, &[Vec2::new(0.044, 0.0), Vec2::new(0.044, 0.185), Vec2::new(0.036, 0.200), Vec2::new(0.036, 0.215)], 14, Material::new(0.030, 0.120, 0.095, 0.35));
    k.g.lathe_at(c, &[Vec2::new(0.0445, 0.030), Vec2::new(0.0450, 0.034), Vec2::new(0.0450, 0.046), Vec2::new(0.0445, 0.050)], 14, CREAM);
    k.g.lathe_at(c, &[Vec2::new(0.040, 0.213), Vec2::new(0.040, 0.262), Vec2::new(0.034, 0.270), Vec2::new(0.0, 0.272)], 14, STEEL);
    let c = v(0.47, 1.622, 1.13);
    k.g.lathe_at(c, &[Vec2::new(0.033, 0.0), Vec2::new(0.036, 0.075), Vec2::new(0.031, 0.075), Vec2::new(0.029, 0.060), Vec2::new(0.0, 0.060)], 12, Material::new(0.62, 0.55, 0.42, 0.35));
    k.g.tube(&(0..=6).map(|i| { let a = -1.3 + 2.6 * i as f32 / 6.0; c + v(0.034 + 0.024 * a.cos(), 0.040 + 0.024 * a.sin(), 0.0) }).collect::<Vec<_>>(), &[0.005], 5, Material::new(0.62, 0.55, 0.42, 0.35));
    k.board(v(-0.70, 1.685, 1.03), v(0.075, 0.032, 0.055), BLACK);
    k.g.poly(&[v(-0.665, 1.672, 0.9735), v(-0.735, 1.672, 0.9735), v(-0.735, 1.700, 0.9735), v(-0.665, 1.700, 0.9735)], screen(0.55, 0.22, 0.03, 9.0));
    k.board(v(-0.70, 1.755, 1.02), v(0.024, 0.040, 0.020), BLACK);
    // A fir-tree air freshener and a pennant under the ceiling.
    let c = v(0.30, 2.44, 0.98);
    k.g.tube(&[c + Vec3::Y * 0.10, c + Vec3::Y * 0.030], &[0.0015], 3, CREAM);
    for (y, w, h) in [(0.030, 0.022, 0.032), (0.010, 0.030, 0.036), (-0.014, 0.038, 0.042)] {
        k.g.tube(&[c + Vec3::Y * (y - h), c + Vec3::Y * y], &[w, 0.0], 5, Material::new(0.030, 0.130, 0.050, 0.8));
    }
    // The dome lamp and the sun visor.
    k.board(v(0.0, 2.655, 0.42), v(0.13, 0.016, 0.055), Material::new(0.30, 0.29, 0.27, 0.6));
    k.slat(v(0.0, 2.640, 0.42), v(0.110, 0.010, 0.040), Material { emissive: 11.0, ..Material::new(0.80, 0.62, 0.38, 0.4) });
    k.board(v(0.0, 2.560, 1.005), v(0.52, 0.035, 0.008), Material::new(0.060, 0.058, 0.060, 0.8));
    k.g.m
}

// ---------- driver ----------
/// The head is turned to the blade and slightly lowered.
fn head_frame() -> Affine3A {
    place(v(0.005, 2.232, 0.205), Quat::from_rotation_y(0.34) * Quat::from_rotation_x(0.13) * Quat::from_rotation_z(-0.05))
}
fn face(p: Vec3) -> f32 {
    let q = v(p.x.abs(), p.y, p.z);
    let d = ellipsoid(p - v(0.0, 0.030, -0.012), v(0.077, 0.096, 0.095));
    let d = smin(d, ellipsoid(p - v(0.0, -0.044, 0.020), v(0.058, 0.066, 0.066)), 0.035);
    let d = smin(d, ellipsoid(q - v(0.036, -0.018, 0.060), v(0.025, 0.020, 0.022)), 0.020);
    let d = smin(d, cap(q, v(0.0, 0.026, 0.084), v(0.044, 0.024, 0.066), 0.0105, 0.0090), 0.014);
    let d = smax(d, -((q - v(0.0320, 0.004, 0.098)).length() - 0.0175), 0.012);
    // The eyes are squinting: the lids leave a narrow slit.
    let e = q - v(0.0310, 0.0035, 0.0755);
    let lid = (e.length() - 0.0152).max(0.0042 - (e.y - 0.0005 + 0.10 * e.x.abs()).abs());
    let d = smin(d, lid, 0.005);
    let n = smin(cap(p, v(0.0, 0.014, 0.086), v(0.0, -0.024, 0.107), 0.0085, 0.0125), ellipsoid(q - v(0.0105, -0.028, 0.098), v(0.0080, 0.0075, 0.0100)), 0.008);
    let d = smin(d, n, 0.010);
    let ear = smax(ellipsoid(q - v(0.080, -0.004, -0.008), v(0.011, 0.031, 0.020)), -ellipsoid(q - v(0.090, -0.002, -0.004), v(0.008, 0.019, 0.011)), 0.005);
    let d = smin(d, ear, 0.010);
    smin(d, cap(p, v(0.0, -0.060, -0.020), v(0.0, -0.185, -0.030), 0.054, 0.060), 0.030)
}
/// A beard with a moustache: strands spread down from the lips.
fn beard(p: Vec3) -> f32 {
    let q = v(p.x.abs(), p.y, p.z);
    let jaw = smin(ellipsoid(p - v(0.0, -0.052, 0.024), v(0.066, 0.064, 0.072)), ellipsoid(p - v(0.0, -0.106, 0.052), v(0.044, 0.046, 0.036)), 0.030);
    // The upper border runs from the ear under the cheekbone to the lip.
    let line = p.y + 0.030 - 0.42 * smoothstep(0.030, 0.085, q.x) * 0.085;
    let d = smax(jaw, line, 0.008);
    let lips = ellipsoid(p - v(0.0, -0.0600, 0.099), v(0.021, 0.0055, 0.014));
    let d = smax(d, -lips, 0.005);
    let tash = cap(q, v(0.003, -0.0430, 0.1010), v(0.040, -0.0620, 0.0790), 0.0105, 0.0050);
    let a = p.x.atan2(p.z + 0.02);
    smin(d, tash, 0.005) - 0.0015 * (a * 34.0 + 5.0 * noise3(p * 30.0)).sin() * smoothstep(0.02, 0.05, (p - v(0.0, -0.055, 0.11)).length())
}
fn hat(p: Vec3) -> f32 {
    let b = p.y - 0.034 + 0.16 * (p.z - 0.08);
    let rib = 0.0016 * (p.x.atan2(p.z + 0.012) * 30.0).cos();
    let dome = ellipsoid(p - v(0.0, 0.046, -0.014), v(0.092, 0.108, 0.108));
    let cuff = smax(ellipsoid(p - v(0.0, 0.040, -0.014), v(0.101, 0.122, 0.117)), (b - 0.020).abs() - 0.021, 0.010);
    smin(smax(dome, -b, 0.006), cuff, 0.004) - rib
}
/// A half-closed hand in a work glove around axis `a`: `g` is the middle of the grip, `n` points
/// from the palm to the axis.
struct Hand {
    g: Vec3,
    a: Vec3,
    n: Vec3,
    d: Vec3,
    /// The thumb is on this side of the axis.
    thumb: f32,
    r: f32,
}
impl Hand {
    fn new(g: Vec3, a: Vec3, n: Vec3, from: Vec3, thumb: f32, r: f32) -> Self {
        let a = a.normalize();
        let n = (n - a * n.dot(a)).normalize();
        let d = a.cross(n);
        let d = if d.dot(g - from) < 0.0 { -d } else { d };
        Self { g, a, n, d, thumb, r }
    }
    fn wrist(&self) -> Vec3 {
        self.g - self.n * (self.r + 0.026) - self.d * 0.088
    }
    fn at(&self, p: Vec3) -> f32 {
        let q = p - self.g;
        let q = v(q.dot(self.d), q.dot(self.a), q.dot(self.n));
        let r = self.r + 0.011;
        let palm = rbox(q - v(-0.030, 0.0, -r - 0.012), v(0.044, 0.043, 0.0165), 0.015);
        let mut d = smin(palm, cap(q, v(-0.060, 0.0, -r - 0.014), v(-0.094, 0.0, -r - 0.015), 0.027, 0.025), 0.020);
        for i in 0..4 {
            let y = (i as f32 - 1.5) * 0.0225;
            let on = |t: f32| v(r * t.sin(), y * (1.0 - 0.05 * t), -r * t.cos());
            let k = if i == 3 { 0.88 } else { 1.0 };
            let f = cap(q, on(0.30), on(1.25), 0.0128 * k, 0.0122 * k).min(cap(q, on(1.25), on(2.15), 0.0122 * k, 0.0114 * k)).min(cap(q, on(2.15), on(3.0), 0.0114 * k, 0.0100 * k));
            d = smin(d, f, 0.0035);
        }
        let t = self.thumb;
        let thumb = cap(q, v(-0.045, t * 0.036, -r - 0.006), v(-0.012, t * 0.058, -r + 0.012), 0.0150, 0.0135).min(cap(q, v(-0.012, t * 0.058, -r + 0.012), v(0.010, t * 0.050, 0.012), 0.0135, 0.0110));
        smin(d, thumb, 0.012)
    }
}
/// The driver's upper arm and forearm, m.
const UPPER: f32 = 0.31;
const FORE: f32 = 0.275;
/// An arm from shoulder `s` to axis `a` at point `g`. The hand continues the forearm, so the bend of the wrist
/// follows by itself, and the elbow goes where the bone lengths allow: towards `out`. `side`: which way the
/// axis lies from the palm.
fn arm_to(s: Vec3, g: Vec3, a: Vec3, side: Vec3, out: Vec3, r: f32) -> (Vec3, Vec3, Hand) {
    let mut e = s.lerp(g, 0.5) + out.normalize() * 0.15;
    let mut h = Hand::new(g, a, side, e, 1.0, r);
    for _ in 0..24 {
        let a = a.normalize();
        let d = (g - e - a * (g - e).dot(a)).normalize();
        let n = a.cross(d);
        h = Hand::new(g, a, if n.dot(side) < 0.0 { -n } else { n }, e, 1.0, r);
        let w = h.wrist() - s;
        let l = w.length().min(UPPER + FORE - 0.002);
        let axis = w.normalize();
        let k = (UPPER * UPPER - FORE * FORE + l * l) / (2.0 * l);
        e = s + axis * k + (out - axis * out.dot(axis)).normalize() * (UPPER * UPPER - k * k).max(0.0).sqrt();
    }
    (s, e, h)
}
/// The left hand on the wheel at "nine o'clock", the right one on the joystick.
fn driver_arms() -> [(Vec3, Vec3, Hand); 2] {
    [
        arm_to(v(0.205, 1.955, 0.150), rim(0.0), WHEEL_UP, -Vec3::X, v(1.0, -0.8, 0.0), 0.0150),
        arm_to(v(-0.205, 1.950, 0.140), STICK, v(0.0, 1.0, 0.10), Vec3::X, v(-0.45, -1.0, -0.30), 0.0225),
    ]
}
fn driver(l: bool) -> MeshData {
    if l {
        return MeshData::default();
    }
    let [(sl, el, left), (sr, er, right)] = driver_arms();
    let hf = head_frame();
    let jobs: Vec<Box<dyn Fn() -> MeshData + Send + Sync>> = vec![
        // The face.
        Box::new(move || {
            let mut g = Geo::default();
            g.at(hf);
            let mut m = part(false, face, v(-0.11, -0.27, -0.12), v(0.11, 0.09, 0.13), 0.0062, (1_050, 0), false, |p, _| {
                let q = v(p.x.abs(), p.y, p.z);
                let mut m = Material { sss: 0.30, ..Material::new(0.560, 0.315, 0.215, 0.52) };
                // Frost and wind: rosy cheeks, nose and ears, shadows by the eyes.
                let red = smoothstep(0.034, 0.008, (p - v(0.0, -0.022, 0.110)).length()) * 0.75 + smoothstep(0.040, 0.010, (q - v(0.044, -0.014, 0.070)).length()) * 0.65 + smoothstep(0.076, 0.086, q.x) * 0.6;
                m.albedo = m.albedo.lerp(v(0.560, 0.165, 0.110), red.min(0.85));
                m.albedo *= 1.0 - 0.40 * smoothstep(0.022, 0.012, (q - v(0.031, 0.006, 0.082)).length());
                m.albedo = m.albedo.lerp(v(0.36, 0.11, 0.085), smoothstep(0.016, 0.006, ((p - v(0.0, -0.060, 0.090)) * v(0.5, 1.0, 0.6)).length()));
                m
            });
            m.vertices.iter_mut().for_each(|q| place_vertex(q, &hf));
            for s in [-1.0f32, 1.0] {
                // An eye with an iris, an eyebrow.
                let c = v(s * 0.0310, 0.0035, 0.0755);
                let look = v(0.02, -0.10, 1.0).normalize();
                g.grid(9, 6, |a, b| { let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU; let r = if b <= 0.0 || b >= 1.0 { 0.0 } else { (b * PI).sin() }; c + v(a.cos() * r, -(b * PI).cos(), a.sin() * r) * 0.0140 }, |_, _, p| {
                    let k = (p - c).normalize().dot(look);
                    if k > 0.95 { Material::new(0.012, 0.010, 0.010, 0.10) } else if k > 0.80 { Material::new(0.080, 0.105, 0.115, 0.12) } else { Material::new(0.46, 0.40, 0.36, 0.22) }
                });
                g.tube(&[v(s * 0.012, 0.0265, 0.0960), v(s * 0.030, 0.0320, 0.0900), v(s * 0.050, 0.0255, 0.0740)], &[0.0048, 0.0056, 0.0026], 5, Material::new(0.105, 0.070, 0.045, 0.85));
            }
            m.append(&g.m);
            m
        }),
        Box::new(move || {
            let mut m = part(false, beard, v(-0.085, -0.165, -0.05), v(0.085, 0.012, 0.125), 0.0058, (780, 0), false, |p, _| {
                let t = (p.x.atan2(p.z + 0.02) * 34.0 + 5.0 * noise3(p * 30.0)).sin() * 0.5 + 0.5;
                let grey = smoothstep(0.35, 0.85, noise3(p * v(60.0, 14.0, 60.0) + 3.0)) * smoothstep(-0.03, -0.12, p.y);
                let mut m = Material { sheen: 0.3, ..Material::new(0.170, 0.092, 0.048, 0.82) };
                m.albedo = m.albedo.lerp(v(0.42, 0.36, 0.30), grey * 0.8) * mix(0.80, 1.08, t);
                m
            });
            m.vertices.iter_mut().for_each(|q| place_vertex(q, &hf));
            m
        }),
        // A knitted hat with a turn-up and a pompom.
        Box::new(move || {
            let b = |p: Vec3| p.y - 0.034 + 0.16 * (p.z - 0.08);
            let mut m = Piece::sdf(hat, v(-0.115, -0.02, -0.15), v(0.115, 0.17, 0.13), 0.0062, 640, false, false)
                .cut(move |p| b(p) - 0.043)
                .cut(move |p| b(p) - 0.064)
                .cut(move |p| b(p) - 0.080)
                .region(move |c| (b(c) < 0.043 || (0.064..0.080).contains(&b(c))) as u32)
                .mat(|r, p, _| {
                    let rib = (p.x.atan2(p.z + 0.012) * 30.0).cos() * 0.5 + 0.5;
                    let c = if r == 1 { v(0.42, 0.33, 0.21) } else { v(0.035, 0.115, 0.125) };
                    Material { sheen: 0.7, ..Material::new(c.x, c.y, c.z, 0.95) }.dim(mix(0.70, 1.10, rib))
                })
                .build(false)
                .0;
            let pom = part(false, |p| (p - v(0.0, 0.170, -0.020)).length() - 0.034 - 0.012 * (noise3(p * 95.0) - 0.5), v(-0.05, 0.12, -0.07), v(0.05, 0.22, 0.03), 0.0065, (180, 0), false, |p, _| Material { sheen: 0.7, ..Material::new(0.50, 0.37, 0.20, 0.95) }.dim(mix(0.6, 1.2, smoothstep(0.028, 0.041, (p - v(0.0, 0.170, -0.020)).length()))));
            m.append(&pom);
            m.vertices.iter_mut().for_each(|q| place_vertex(q, &hf));
            // A headset: a band over the hat, a cup on the ear, a microphone by the mouth.
            let mut g = Geo::default();
            g.at(hf);
            let arc: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * PI; v(a.cos() * 0.104, 0.035 + a.sin() * 0.124, -0.006) }).collect();
            g.tube(&arc, &[0.0050], 5, BLACK);
            for s in [-1.0f32, 1.0] {
                g.tube(&[v(s * 0.088, -0.004, -0.006), v(s * 0.114, -0.004, -0.006)], &[0.033, 0.027], 12, BLACK);
            }
            g.tube(&[v(0.108, -0.020, 0.002), v(0.092, -0.050, 0.070), v(0.045, -0.066, 0.112)], &[0.0030], 4, BLACK);
            g.tube(&[v(0.045, -0.066, 0.112), v(0.026, -0.067, 0.119)], &[0.0085, 0.0075], 6, RUBBER);
            m.append(&g.m);
            m
        }),
        // A jacket with a vest over it, with reflective stripes.
        Box::new(move || {
            let core = move |p: Vec3| {
                let belly = ellipsoid(p - v(0.0, 1.670, 0.215), v(0.182, 0.180, 0.158));
                let chest = ellipsoid(p - v(0.0, 1.845, 0.165), v(0.196, 0.185, 0.148));
                let yoke = cap(v(p.x.abs(), p.y, p.z), v(0.0, 1.985, 0.135), v(0.165, 1.955, 0.145), 0.082, 0.080);
                smin(smin(belly, chest, 0.10), yoke, 0.08)
            };
            // The vest: chest and belly up to the shoulder line, no sleeves, down to the waist.
            let vest = move |p: Vec3| {
                let x = p.x.abs();
                let arm = 0.178 - 0.040 * smoothstep(1.78, 1.92, p.y);
                (x - arm).max(1.560 - p.y).max(p.y - 2.015 + 0.9 * (0.10 - x).max(0.0) * (p.z > 0.12) as i32 as f32)
            };
            // A knitted scarf in two turns with a loose end on the chest.
            let scarf = move |p: Vec3| {
                let roll = |y: f32, r: f32, t: f32, w: f32| {
                    let c = v(p.x, p.y - y - 0.22 * (p.z - 0.150) * w, (p.z - 0.150) / 1.08);
                    Vec2::new(Vec2::new(c.x, c.z).length() - r, c.y * 0.85).length() - t
                };
                let rib = 0.0016 * smoothstep(0.045, 0.080, Vec2::new(p.x, p.z - 0.150).length()) * (p.x.atan2(p.z - 0.150) * 34.0 + p.y * 60.0).sin();
                let end = cap(p, v(0.050, 2.020, 0.262), v(0.066, 1.880, 0.322), 0.032, 0.036).max((p - v(0.058, 1.95, 0.292)).dot(v(0.02, 0.40, 0.92)).abs() - 0.013);
                smin(smin(roll(2.032, 0.088, 0.031, -1.0), roll(2.078, 0.078, 0.027, -0.6), 0.008), end, 0.012) + rib
            };
            let f = move |p: Vec3| {
                let d = core(p);
                let scarf = scarf(p);
                if d > 0.09 {
                    return d.min(scarf) * 0.75;
                }
                let k = smoothstep(0.004, -0.006, vest(p));
                let fold = 0.007 * noise3(p * v(14.0, 26.0, 14.0)) * (1.0 - k);
                let zip = 0.006 * smoothstep(0.010, 0.004, p.x.abs()) * smoothstep(0.1, 0.2, p.z);
                let quilt = 0.0085 * ((p.y - 1.56) * PI / 0.092).sin().abs().powf(0.6);
                let d = d - k * (0.012 + quilt) + k * zip - fold;
                smin(d, scarf, 0.004) * 0.75
            };
            let band = |p: Vec3| ((p.y - 1.690).abs() - 0.019).min((p.y - 1.835).abs() - 0.019);
            Piece::sdf(f, v(-0.27, 1.48, -0.02), v(0.27, 2.13, 0.40), 0.0095, 1_250, false, false)
                .cut(vest)
                .cut(move |p| scarf(p) - 0.0035)
                .cut(|p| (p.y - 1.690).abs() - 0.019)
                .cut(|p| (p.y - 1.835).abs() - 0.019)
                .region(move |c| if scarf(c) < 0.0035 { 3 } else if vest(c) > 0.0 { 0 } else if band(c) < 0.0 { 2 } else { 1 })
                .mat(|r, p, _| match r {
                    1 => { let c = Material { sheen: 0.35, ..Material::new(0.560, 0.200, 0.020, 0.66) }; c.dim(0.88 + 0.24 * noise3(p * 9.0)) }
                    2 => Material::new(0.560, 0.555, 0.520, 0.30),
                    3 => Material { sheen: 0.7, ..Material::new(0.330, 0.050, 0.030, 0.95) }.dim(0.78 + 0.34 * (p.x.atan2(p.z - 0.150) * 34.0 + p.y * 60.0).sin().abs()),
                    _ => jacket(p),
                })
                .build(false)
                .0
        }),
        Box::new(move || {
            let mut out = MeshData::default();
            for (s, e, h) in [(sl, el, left.wrist()), (sr, er, right.wrist())] {
                let f = move |p: Vec3| {
                    let up = cap(p, s, e, 0.071, 0.058);
                    let low = cap(p, e, h, 0.057, 0.042);
                    let d = smin(up, low, 0.03);
                    if d > 0.05 {
                        return d;
                    }
                    // Folds gather towards the elbow, with a cuff at the wrist.
                    let near = smoothstep(0.16, 0.03, p.distance(e));
                    let ripple = 0.0065 * near * ((p - e).dot((h - s).normalize()) * 130.0 + 4.0 * noise3(p * 22.0)).sin();
                    let cuff = 0.007 * smoothstep(0.030, 0.022, (p - h).dot((e - h).normalize()));
                    (d - ripple - cuff - 0.005 * noise3(p * 24.0)) * 0.80
                };
                let (lo, hi) = (s.min(e).min(h) - 0.09, s.max(e).max(h) + 0.09);
                out.append(&part(false, f, lo, hi, 0.0105, (350, 0), false, |p, _| jacket(p)));
            }
            for h in [&left, &right] {
                let lo = h.g - 0.17;
                out.append(&part(false, |p| h.at(p), lo, h.g + 0.17, 0.0052, (720, 0), false, |p, _| {
                    let palm = smoothstep(0.0, 0.02, (p - h.g).dot(h.n) + h.r + 0.010);
                    let leather = Material::new(0.300, 0.165, 0.070, 0.62).dim(0.80 + 0.35 * noise3(p * 60.0));
                    lerp(&leather, &Material::new(0.120, 0.062, 0.030, 0.66), palm * 0.6)
                }));
            }
            out
        }),
        // Overalls and boots.
        Box::new(move || {
            let mut out = MeshData::default();
            let legs = |p: Vec3| {
                let q = v(p.x.abs(), p.y, p.z);
                let hip = ellipsoid(p - v(0.0, 1.515, 0.200), v(0.182, 0.105, 0.160));
                let (h, n, f) = (v(0.092, 1.525, 0.240), v(0.165, 1.545, 0.660), v(0.165, 1.150, 0.880));
                let d = smin(smin(hip, cap(q, h, n, 0.092, 0.070), 0.05), cap(q, n, f, 0.070, 0.058), 0.025);
                if d > 0.05 { d } else { (d - 0.007 * smoothstep(0.17, 0.04, q.distance(n)) * ((q - n).dot(v(0.0, 0.7, -0.7)) * 120.0 + 3.0 * noise3(p * 20.0)).sin() - 0.004 * noise3(p * 22.0)) * 0.82 }
            };
            out.append(&part(false, legs, v(-0.26, 1.07, 0.02), v(0.26, 1.66, 0.96), 0.0125, (560, 0), false, |p, _| Material { sheen: 0.3, ..Material::new(0.050, 0.056, 0.070, 0.88) }.dim(0.75 + 0.5 * noise3(p * 11.0))));
            let boots = |p: Vec3| {
                let q = v(p.x.abs() - 0.165, p.y, p.z);
                let d = smin(cap(q, v(0.0, 1.190, 0.860), v(0.0, 1.110, 0.900), 0.062, 0.056), ellipsoid(q - v(0.0, 1.100, 0.965), v(0.050, 0.044, 0.098)), 0.03);
                let sole = rbox(q - v(0.0, 1.066, 0.945), v(0.053, 0.014, 0.125), 0.012);
                smax(d, 1.058 - p.y, 0.01).min(sole)
            };
            out.append(&part(false, boots, v(-0.24, 1.04, 0.78), v(0.24, 1.27, 1.09), 0.0110, (320, 0), false, |p, _| if p.y < 1.082 { RUBBER } else { Material::new(0.085, 0.050, 0.030, 0.55) }));
            out
        }),
    ];
    let parts: Vec<MeshData> = jobs.par_iter().map(|j| j()).collect();
    let mut m = MeshData::default();
    parts.iter().for_each(|p| m.append(p));
    m
}
fn jacket(p: Vec3) -> Material {
    Material { sheen: 0.35, ..Material::new(0.034, 0.068, 0.090, 0.80) }.dim(0.75 + 0.5 * noise3(p * 12.0))
}
pub(crate) fn place_vertex(q: &mut Vertex, x: &Affine3A) {
    q.pos = x.transform_point3(q.pos.into()).to_array();
    let n = x.transform_vector3(Vec3::new(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32)).normalize_or(Vec3::Y) * 127.0;
    q.normal[..3].copy_from_slice(&[n.x as i8, n.y as i8, n.z as i8]);
}
trait Dim {
    fn dim(self, k: f32) -> Self;
}
impl Dim for Material {
    fn dim(mut self, k: f32) -> Self {
        self.albedo *= k;
        self
    }
}

// ---------- blade ----------
/// The plate of the blade: `x` along it, `t` from the bottom up. The wings are bent forward.
fn shield(x: f32, t: f32) -> Vec3 {
    let wing = (x.abs() - 1.52).max(0.0);
    v(x, 0.020 + 0.98 * t, 3.12 + 0.30 * (2.0 * t - 1.0).powi(2) + wing * 0.62)
}
fn blade(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    let (nx, ny) = k.pick((22, 8), (6, 2));
    // Snow has worn the bottom and the middle down to metal, paint still holds at the edges.
    let worn = |u: f32, t: f32, p: Vec3| {
        let bare = smoothstep(0.62, 0.18, t + 0.45 * (noise3(v(p.x * 2.3, t * 1.6, 1.0)) - 0.5) + 0.16 * (2.0 * u - 1.0).abs().powi(3));
        let paint = if p.x.abs() > 1.56 { AMBER_PAINT } else { RED.at(p) };
        lerp(&paint, &WORN.at(p), bare)
    };
    k.g.grid(nx, ny, |u, t| shield(-2.12 + 4.24 * u, t), worn);
    k.g.grid(nx, ny.min(4), |u, t| shield(2.12 - 4.24 * u, t) - Vec3::Z * 0.045, |_, _, p| FRAME.at(p));
    let edge = |t: f32, n: usize| -> Vec<Vec3> { (0..=n).map(|i| shield(-2.12 + 4.24 * i as f32 / n as f32, t) - Vec3::Z * 0.022).collect() };
    k.g.tube(&edge(1.0, nx), &[0.028], k.pick(7, 3), RED);
    k.g.tube(&edge(0.0, nx), &[0.026], k.pick(6, 3), STEEL);
    for s in [-1.0f32, 1.0] {
        let e: Vec<Vec3> = (0..=ny).map(|i| shield(s * 2.12, i as f32 / ny as f32) - Vec3::Z * 0.022).collect();
        k.g.tube(&e, &[0.026], k.pick(6, 3), if l { AMBER_PAINT } else { BLACK });
    }
    if !l {
        // A bolted cutting edge, a lip against spill-over, ribs at the back, marker rods at the
        // corners.
        for i in 0..7 {
            let (a, b) = (-2.08 + 4.16 * i as f32 / 7.0 + 0.006, -2.08 + 4.16 * (i + 1) as f32 / 7.0 - 0.006);
            let m = WORN.seed(i as f32).at(v(a, 0.0, 0.0)).dim(0.9);
            let q = |x: f32, t: f32| shield(x, t) + v(0.0, 0.0, 0.010);
            k.g.poly(&[q(a, 0.0), q(b, 0.0), q(b, 0.13), q(a, 0.13)], m);
            for x in [mix(a, b, 0.2), mix(a, b, 0.8)] {
                bolt(&mut k, q(x, 0.095), Vec3::Z, 0.015);
            }
        }
        for x in [-1.45, -0.98, -0.32, 0.32, 0.98, 1.45] {
            let e: Vec<Vec3> = (0..=3).map(|i| shield(x, 0.06 + 0.88 * i as f32 / 3.0) - Vec3::Z * 0.075).collect();
            for w in e.windows(2) {
                k.stick(w[0], w[1], Vec2::new(0.012, 0.045), Vec3::Z, FRAME);
            }
        }
        k.beam(v(-1.50, 0.50, 2.985), v(1.50, 0.50, 2.985), Vec2::new(0.055, 0.070), Vec3::Y, RED);
        k.beam(v(-1.50, 0.86, 3.045), v(1.50, 0.86, 3.045), Vec2::new(0.030, 0.040), Vec3::Y, FRAME);
        for s in [-1.0f32, 1.0] {
            let c = shield(s * 2.08, 1.0);
            k.g.tube(&[c, c + v(0.0, 0.20, -0.01), c + v(0.0, 0.42, -0.05)], &[0.011, 0.009, 0.007], 6, AMBER_PAINT);
            k.ball(c + v(0.0, 0.43, -0.05), 0.018, 7, CREAM);
            // The hinge of a wing and its cylinder.
            for y in [0.22, 0.56, 0.90] {
                let h = shield(s * 1.52, y) - Vec3::Z * 0.060;
                k.rod(h - Vec3::Y * 0.050, h + Vec3::Y * 0.050, 0.030, 8, GREY);
            }
            ram(&mut k, v(s * 1.05, 0.68, 2.96), shield(s * 1.88, 0.66) - Vec3::Z * 0.075, 0.034, 0.60);
            hose(&mut k, v(s * 0.30, 0.94, 2.30), v(s * 1.10, 0.74, 2.95), v(0.0, 0.20, 0.05), 0.013, HOSE);
        }
    }
    // Blade arms, the frame, and the cylinders for lift, tilt and turn.
    for s in [-1.0f32, 1.0] {
        k.beam(v(s * 0.66, 0.56, 2.05), v(s * 0.60, 0.40, 2.62), Vec2::new(0.060, 0.085), Vec3::Y, RED.seed(s));
        k.beam(v(s * 0.60, 0.40, 2.58), v(s * 0.34, 0.46, 2.92), Vec2::new(0.055, 0.075), Vec3::Y, RED.seed(s + 2.0));
        if !l {
            k.rod(v(s * 0.76, 0.56, 2.06), v(s * 0.54, 0.56, 2.06), 0.075, 10, GREY);
            ram(&mut k, v(s * 0.42, 0.90, 2.18), v(s * 0.46, 0.46, 2.70), 0.046, 0.58);
            ram(&mut k, v(s * 0.52, 0.50, 2.52), v(s * 1.02, 0.52, 2.95), 0.038, 0.58);
            hose(&mut k, v(s * 0.24, 0.92, 2.24), v(s * 0.45, 0.70, 2.45), v(0.0, 0.10, 0.14), 0.012, HOSE);
            hose(&mut k, v(s * 0.20, 0.90, 2.24), v(s * 0.58, 0.55, 2.58), v(-s * 0.05, 0.06, 0.20), 0.012, HOSE);
        }
    }
    k.beam(v(-0.62, 0.41, 2.60), v(0.62, 0.41, 2.60), Vec2::new(0.060, 0.060), Vec3::Y, RED);
    if !l {
        ram(&mut k, v(0.0, 0.95, 2.26), v(0.0, 0.86, 3.00), 0.040, 0.60);
        k.rod(v(0.0, 0.40, 2.80), v(0.0, 0.62, 2.80), 0.085, 12, GREY);
        for i in 0..6 {
            let x = -0.25 + 0.10 * i as f32;
            k.rod(v(x, 0.90, 2.185), v(x, 0.90, 2.235), 0.020, 6, ALU);
        }
    }
    k.g.m
}

// ---------- tiller ----------
fn tiller(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    let (cy, cz, hw) = (0.300, -3.30, 2.08);
    // Linkage arms, the top link, motors.
    for s in [-1.0f32, 1.0] {
        k.beam(v(s * 0.52, 0.62, -2.25), v(s * 0.60, 0.68, -3.02), Vec2::new(0.055, 0.075), Vec3::Y, RED.seed(s + 6.0));
        if !l {
            ram(&mut k, v(s * 0.36, 0.98, -2.36), v(s * 0.44, 0.74, -2.98), 0.042, 0.60);
            k.rod(v(s * 0.68, 0.62, -2.27), v(s * 0.36, 0.62, -2.27), 0.060, 10, GREY);
            // The hydraulic motor at the end of the drum.
            k.rod(v(s * (hw + 0.02), cy, cz), v(s * (hw + 0.10), cy, cz), 0.075, 12, GREY);
            k.rod(v(s * (hw + 0.02), cy, cz), v(s * (hw - 0.03), cy, cz), 0.115, 12, BLACK);
            hose(&mut k, v(s * 0.24, 0.92, -2.42), v(s * 1.00, 0.72, -3.12), v(0.0, 0.10, -0.12), 0.013, HOSE);
            hose(&mut k, v(s * 1.00, 0.72, -3.12), v(s * (hw + 0.06), 0.40, cz), v(0.0, 0.10, 0.04), 0.013, HOSE);
            hose(&mut k, v(s * 0.18, 0.90, -2.42), v(s * 0.44, 0.80, -2.85), v(0.0, 0.16, -0.06), 0.012, HOSE);
        }
    }
    k.beam(v(-0.72, 0.70, -3.02), v(0.72, 0.70, -3.02), Vec2::new(0.060, 0.070), Vec3::Y, RED);
    // The cover: two halves with a flexible seam in the middle, stiffened with ribs.
    let n = k.pick(10, 4);
    let arc = |t: f32, r: f32| { let a = -0.12 + t * PI * 1.02; v(0.0, cy + r * a.sin() * 0.98, cz + r * 1.08 * a.cos()) };
    for s in [-1.0f32, 1.0] {
        let (a, b) = if s > 0.0 { (hw, 0.03) } else { (-0.03, -hw) };
        let m = k.pick(3, 1);
        k.g.grid(n, m, |t, x| arc(t, 0.345) + Vec3::X * mix(a, b, x), |_, _, p| { let q = RED.seed(s).at(p); dusty(p, Vec3::Y, q) });
        k.g.grid(n, 1, |t, x| arc(t, 0.322) + Vec3::X * mix(b, a, x), |_, _, _| BLACK);
        for x in [a, b] {
            // The ends of the sheet.
            k.g.grid(n, 1, |t, q| { let q = if x == a { q } else { 1.0 - q }; arc(t, mix(0.322, 0.345, q)) + Vec3::X * x }, |_, _, _| RED.a);
        }
        for t in [0.0f32, 1.0] {
            k.rod(arc(t, 0.334) + Vec3::X * a, arc(t, 0.334) + Vec3::X * b, 0.017, 6, FRAME);
        }
        k.board(v(s * (hw + 0.010), cy + 0.055, cz), v(0.014, 0.270, 0.340), RED.seed(s + 3.0));
        if !l {
            for i in 0..3 {
                let x = s * mix(0.40, 1.80, i as f32 / 2.0);
                let rib: Vec<Vec3> = (0..=6).map(|j| arc(0.16 + 0.62 * j as f32 / 6.0, 0.362) + Vec3::X * x).collect();
                k.g.tube(&rib, &[0.020], 5, FRAME);
                for t in [0.30, 0.62] {
                    bolt(&mut k, arc(t, 0.347) + Vec3::X * (x + s * 0.09), (arc(t, 1.0) - arc(t, 0.0)).normalize(), 0.013);
                }
            }
            k.slat(v(s * (hw + 0.026), cy + 0.12, cz), v(0.004, 0.055, 0.15), CREAM);
            k.slat(v(s * (hw + 0.026), cy - 0.04, cz - 0.16), v(0.005, 0.035, 0.050), TAIL);
        }
    }
    // A drum with teeth in a spiral.
    k.rod(v(-hw + 0.02, cy - 0.06, cz), v(hw - 0.02, cy - 0.06, cz), 0.13, 10, FRAME);
    if !l {
        for i in 0..44 {
            let a = i as f32 * 0.62;
            let x = -hw + 0.08 + (2.0 * hw - 0.16) * i as f32 / 43.0;
            let d = v(0.0, a.sin(), a.cos());
            let c = v(x, cy - 0.06, cz);
            k.stick(c + d * 0.11, c + d * 0.215, Vec2::new(0.030, 0.011), Vec3::X, STEEL);
        }
    }
    // The rubber apron and the comb of the finisher, which is what leaves the corduroy.
    let z = cz - 0.36;
    let flap = |x: f32, t: f32| v(x, 0.34 - 0.27 * t, z - 0.20 * t * t + 0.012 * (x * 9.0).sin() * t);
    let nx = k.pick(24, 4);
    let nt = k.pick(3, 1);
    k.g.both(|g| g.grid(nx, nt, |u, t| flap(hw - 2.0 * hw * u, 1.0 - t), |_, t, p| lerp(&RUBBER, &SNOW, smoothstep(0.62, 0.80, noise3(p * 4.0 + 2.0)) * (1.0 - t) * 0.8)));
    k.beam(v(-hw, 0.345, z), v(hw, 0.345, z), Vec2::new(0.022, 0.022), Vec3::Y, ALU);
    let teeth = k.pick(36, 0);
    for i in 0..teeth {
        let x = -hw + 2.0 * hw * (i as f32 + 0.5) / teeth as f32;
        let w = hw / teeth as f32 * 0.62;
        let (a, b, c) = (v(x, 0.085, z - 0.175), v(x, 0.030, z - 0.255), v(x, 0.004, z - 0.330));
        // A tooth: a long flat wedge, top and sides.
        let up = Vec3::Y * 0.020;
        k.g.poly(&[a + up - Vec3::X * w, a + up + Vec3::X * w, b + up + Vec3::X * w, b + up - Vec3::X * w], AMBER_PAINT.dim(0.8));
        k.g.poly(&[b + up - Vec3::X * w, b + up + Vec3::X * w, c + Vec3::X * w * 0.5, c - Vec3::X * w * 0.5], AMBER_PAINT.dim(0.55));
        for s in [-1.0f32, 1.0] {
            let q = [a + up + Vec3::X * w * s, b + up + Vec3::X * w * s, c + Vec3::X * w * s * 0.5, a - up + Vec3::X * w * s];
            if s < 0.0 { k.g.poly(&[q[3], q[0], q[1], q[2]], AMBER_PAINT.dim(0.45)) } else { k.g.poly(&[q[3], q[2], q[1], q[0]], AMBER_PAINT.dim(0.45)) }
        }
        k.g.poly(&[a - up - Vec3::X * w, a - up + Vec3::X * w, a + up + Vec3::X * w, a + up - Vec3::X * w], AMBER_PAINT.dim(0.45));
        k.g.poly(&[a - up + Vec3::X * w, a - up - Vec3::X * w, c - Vec3::X * w * 0.5, c + Vec3::X * w * 0.5], RUBBER);
    }
    if l {
        k.slat(v(0.0, 0.05, z - 0.25), v(hw, 0.020, 0.07), AMBER_PAINT.dim(0.6));
    }
    k.g.m
}

// ---------- snow ----------
/// Snow only where it really stays: on level shelves, in corners, by edges, plus spray from under the tracks.
fn snow(l: bool) -> MeshData {
    let mut k = Kit::new(l as u8);
    // A roll of snow in front of the blade.
    k.both(|k| k.g.grid(k.pick(26, 6), k.pick(6, 2), |u, t| {
        let x = 2.02 - 4.04 * u;
        let h = 0.34 * (0.45 + 1.0 * noise3(v(x * 1.9, 3.0, 0.0))) * (1.0 - (2.0 * u - 1.0).abs().powi(6)).max(0.0);
        let back = shield(x, h * (1.0 - t)).z - 0.02;
        v(x, h * (1.0 - t).powf(1.3) * (1.0 + 0.9 * t) * (0.86 + 0.28 * noise3(v(x * 5.0, t * 4.0, 7.0))) - 0.05 * t, back + 0.36 * t * (0.6 + 0.8 * noise3(v(x * 1.3, 1.0, 4.0))))
    }, |_, _, _| SNOW));
    if l {
        return k.g.m;
    }
    for i in 0..16 {
        let h = |q: f32| hash1(i as f32 * 2.3 + q);
        let c = v(mix(-1.9, 1.9, h(0.1)), 0.02, 3.50 + 0.25 * h(0.5));
        k.blob(c, v(1.2, 0.8, 1.0) * (0.022 + 0.05 * h(0.9) * h(0.7)), 6, SNOW);
    }
    let clump = |k: &mut Kit, f: Field, at: Vec3, r: f32, h: f32, s: Vec3| k.g.both(|g| patch(g, f, at, r, h, 8, s, SNOW));
    let deck = |p: Vec3| {
        let i = FENDER.iter().rposition(|e| e.0 >= p.z).unwrap_or(0).min(FENDER.len() - 2);
        let (a, b) = (FENDER[i], FENDER[i + 1]);
        let crown = 1.0 - ((p.x.abs() - 1.42) / if p.x.abs() < 1.42 { 0.62 } else { 0.51 }).abs();
        p.y - mix(a.1, b.1, ((a.0 - p.z) / (a.0 - b.0)).clamp(0.0, 1.0)) - 0.010 * crown
    };
    for i in 0..26 {
        let h = |q: f32| hash1(i as f32 * 5.1 + q + 0.3);
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        // Fenders: by the wall of the cabin and the hood, with only crumbs where people walk.
        let z = mix(-2.0, 1.9, h(0.0));
        let walk = (0.0..1.35).contains(&z);
        let x = if walk { mix(1.10, 1.98, h(1.0)) } else { 0.98 + 0.30 * h(1.0) * h(1.0) };
        clump(&mut k, &deck, v(s * x, 1.05, z), if walk { 0.03 + 0.04 * h(2.0) } else { 0.11 + 0.10 * h(2.0) }, if walk { 0.010 } else { 0.022 + 0.035 * h(3.0) }, v(0.75, 1.0, 1.5));
    }
    for i in 0..16 {
        let h = |q: f32| hash1(i as f32 * 7.7 + q + 0.9);
        // The hood under the rack, the nose by the windscreen, the edges of the roof.
        match i % 4 {
            0 => clump(&mut k, &hood, v(mix(-0.72, 0.72, h(0.0)), 1.80, mix(-2.2, -1.9, h(1.0))), 0.10 + 0.08 * h(2.0), 0.022 + 0.02 * h(3.0), v(1.5, 1.0, 0.7)),
            1 => clump(&mut k, &nose, v(mix(-0.70, 0.70, h(0.0)), 1.34, 1.66 + 0.06 * h(1.0)), 0.07 + 0.07 * h(2.0), 0.018 + 0.02 * h(3.0), v(1.7, 1.0, 0.6)),
            2 => clump(&mut k, &cab, v(mix(-0.6, 0.6, h(0.0)), 2.76, mix(-0.40, -0.15, h(1.0))), 0.09 + 0.08 * h(2.0), 0.014 + 0.016 * h(3.0), v(1.3, 1.0, 0.8)),
            _ => clump(&mut k, &hood, v(if h(0.0) < 0.5 { -0.62 } else { 0.62 }, 1.80, mix(-1.8, -1.0, h(1.0))), 0.06 + 0.05 * h(2.0), 0.014, v(0.7, 1.0, 1.7)),
        }
    }
    // Spray and ice crumbs on the sides, denser towards the bottom and the rear.
    for i in 0..90 {
        let h = |q: f32| hash1(i as f32 * 1.93 + q + 0.17);
        let s = if h(0.0) < 0.5 { -1.0 } else { 1.0 };
        let y = 1.02 + 0.50 * h(1.0).powi(3);
        let at = match i % 5 {
            0 | 1 => v(s * 1.10, y, mix(-0.55, 1.35, h(2.0))),
            2 | 3 => v(s * 0.95, y, mix(-2.35, -0.75, h(2.0))),
            _ => v(mix(-0.80, 0.80, h(2.0)), y, if h(3.0) < 0.6 { -2.46 } else { 2.30 }),
        };
        let r = 0.008 + 0.026 * h(4.0) * h(5.0);
        k.g.both(|g| patch(g, &hull, at, r, if r > 0.018 { r * 0.35 } else { 0.0 }, 5, v(1.0, 1.3, 1.0), if h(6.0) < 0.75 { SNOW } else { ICE }));
    }
    // What has stuck to the blade, the shelves of the tiller, icicles under the fenders and the
    // cover.
    let top = |p: Vec3| Vec2::new(p.y - 1.0, p.z - shield(p.x, 1.0).z + 0.022).length() - 0.030;
    for i in 0..9 {
        let h = |q: f32| hash1(i as f32 * 4.4 + q + 0.6);
        let x = mix(-1.9, 1.9, (i as f32 + h(0.0)) / 9.0);
        clump(&mut k, &top, shield(x, 1.0) + Vec3::Y * 0.05, 0.06 + 0.10 * h(1.0), 0.016 + 0.020 * h(2.0), v(2.0, 1.0, 0.7));
    }
    let cover = |p: Vec3| Vec2::new((p.y - 0.300) / 0.98, (p.z + 3.30) / 1.08).length() - 0.348;
    for i in 0..12 {
        let h = |q: f32| hash1(i as f32 * 3.9 + q + 0.8);
        let x = mix(-1.95, 1.95, (i as f32 + h(0.0)) / 12.0);
        clump(&mut k, &cover, v(x, 0.66, -3.30 + 0.10 * (h(3.0) - 0.5)), 0.08 + 0.09 * h(1.0), 0.018 + 0.022 * h(2.0), v(1.7, 1.0, 0.8));
    }
    for s in [-1.0f32, 1.0] {
        k.icicles(v(s * 2.012, 0.955, -1.9), v(s * 2.012, 0.955, 1.8), 11, 0.13);
        k.icicles(v(s * 0.10, 0.268, -3.665), v(s * 1.95, 0.268, -3.665), 6, 0.09);
    }
    k.g.m
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The driver's arms are not broken: bones of the right length, a reasonable bend at the elbow,
    /// an almost straight wrist.
    #[test]
    fn driver_arms_are_human() {
        for (s, e, h) in driver_arms() {
            let (up, fore) = (e - s, h.wrist() - e);
            let (elbow, wrist) = (180.0 - up.angle_between(fore).to_degrees(), fore.angle_between(h.d).to_degrees());
            println!("upper arm {:.3}, forearm {:.3}, elbow {elbow:.0}°, wrist {wrist:.0}°, elbow at {e:.2}", up.length(), fore.length());
            assert!((up.length() - UPPER).abs() < 0.005 && (fore.length() - FORE).abs() < 0.005);
            assert!((60.0..165.0).contains(&elbow) && wrist < 35.0);
        }
    }
    /// How many triangles each part takes. Back faces: `cargo test -p models groomer -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore]
    fn backs() {
        crate::cache::tests::backs("Groomer", &crate::groomer::groomer(crate::kit::Kit::new(0)));
    }
    #[test]
    fn parts() {
        let all: [(&str, fn(bool) -> MeshData); 10] =
            [("interior", salon), ("driver", driver), ("shell inside", shell_inside), ("shell", shell), ("tracks", tracks), ("body", body), ("roof", roof), ("blade", blade), ("tiller", tiller), ("snow", snow)];
        for (name, f) in all {
            let t = std::time::Instant::now();
            println!("{name}: {} / {}, {:.0?}", f(false).triangles(), f(true).triangles(), t.elapsed());
        }
        assert!(all.iter().map(|a| a.1(false).triangles()).sum::<usize>() < 46_000);
    }
}
