//! Props of the levels: the gate, rails, the snowcat, the sawmill, the den, the rope bridge, the
//! light. The origin is on the snow, the front towards −Z; whatever drives (the snowcat, the
//! sleigh) faces +Z.
use crate::{
    geo::{Paint, hash1, lerp},
    house::{Roof, Wall, walls},
    kit::*,
    mesher::{polygonize, simplify},
    props::{Crag, SAW, TIMBER, bark_paint, drawing, pebble, text},
    sdf::*,
};
use core3d::{
    level::{Rail, RailKind, StageProp},
    mesh::*,
    noise::noise3,
};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const STEEL: Material = Material::new(0.46, 0.47, 0.50, 0.17);
const GOLD: Material = Material::new(0.60, 0.36, 0.11, 0.30);
const CREAM: Material = Material::new(0.72, 0.62, 0.46, 0.5);
const ORANGE: Material = Material::new(0.56, 0.175, 0.040, 0.42);
/// The warm glass of lanterns and cabins.
const WARM: Material = Material { emissive: 16.0, ..Material::new(0.34, 0.17, 0.056, 0.4) };

/// The model of a level's prop. `lod`: 0 up close, 1 from afar.
pub fn stage_prop(kind: StageProp, lod: u8) -> MeshData {
    let k = Kit::new(lod.min(1));
    match kind {
        StageProp::Gate => gate(k),
        StageProp::Flag => flag(k),
        StageProp::KickerLip => kicker(k),
        StageProp::Groomer => crate::groomer::groomer(k),
        StageProp::Sleigh => sleigh(k),
        StageProp::SawmillHall => hall(k),
        StageProp::SawmillShed => shed(k),
        StageProp::LogStack => log_stack(k),
        StageProp::RollingLog => rolling_log(k),
        StageProp::IceBlock => ice_block(k),
        StageProp::Beacon => beacon(k),
        StageProp::Den => den(k),
        StageProp::Snowgun => snowgun(k),
        StageProp::RopeBridge => rope_bridge(k),
        StageProp::Serac => crate::icy::serac(k),
        StageProp::IceArch => crate::icy::arch(k),
        StageProp::IceHole => crate::icy::hole(k),
    }
}

// ---------- rails ----------
/// A polyline with its length: the point and direction at distance `s`.
struct Line {
    p: Vec<Vec3>,
    s: Vec<f32>,
}
impl Line {
    fn new(p: Vec<Vec3>) -> Self {
        let mut s = vec![0.0];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + w[0].distance(w[1]));
        }
        Self { p, s }
    }
    fn len(&self) -> f32 {
        self.s[self.s.len() - 1]
    }
    fn at(&self, d: f32) -> (Vec3, Vec3) {
        let i = self.s.partition_point(|&x| x <= d).clamp(1, self.p.len() - 1);
        let (a, b) = (self.p[i - 1], self.p[i]);
        let t = (b - a).normalize_or(Vec3::Z);
        (a + t * (d - self.s[i - 1]), t)
    }
    /// An even spacing of posts with an inset from the ends.
    fn posts(&self, step: f32, inset: f32) -> Vec<(Vec3, Vec3)> {
        let l = (self.len() - 2.0 * inset).max(0.1);
        let n = (l / step).ceil().max(1.0) as usize;
        (0..=n).map(|i| self.at(inset + l * i as f32 / n as f32)).collect()
    }
}
fn side_of(t: Vec3) -> Vec3 {
    Vec3::Y.cross(t).normalize_or(Vec3::X)
}
/// The posts go this far down from the sliding line: the terrain under them may be uneven.
const POST: f32 = 1.6;

/// A rail along `rail.points` (in the same coordinates as the points). `Edge` has no model of its
/// own.
pub fn rail(r: &Rail) -> MeshData {
    if r.kind == RailKind::Edge || r.points.len() < 2 {
        return MeshData::default();
    }
    // Computed near the origin: far from it noise and shading lack precision.
    let base = r.points[0];
    let line = Line::new(r.points.iter().map(|p| *p - base).collect());
    let mut k = Kit::new(0);
    match r.kind {
        RailKind::Steel => steel_rail(&mut k, &line),
        RailKind::Box => box_rail(&mut k, &line, r.width.max(0.12)),
        _ => log_rail(&mut k, &line, r.width),
    }
    let mut m = k.done(0.6, false);
    m.vertices.iter_mut().for_each(|q| q.pos = (Vec3::from(q.pos) + base).to_array());
    m
}
fn steel_rail(k: &mut Kit, line: &Line) {
    const R: f32 = 0.04;
    let down = |p: Vec3, d: f32| p - Vec3::Y * d;
    let ((a, ta), (b, tb)) = (line.at(0.0), line.at(line.len()));
    // The ends curve down into the lower bar: there is nothing to catch on.
    let bend = |p: Vec3, t: Vec3| [(0.10, R + 0.012), (0.165, R + 0.065), (0.185, R + 0.15), (0.185, 0.46)].map(|(f, d)| down(p + t * f, d));
    let mut path: Vec<Vec3> = bend(a, -ta).into_iter().rev().collect();
    path.extend(line.p.iter().map(|p| down(*p, R)));
    path.extend(bend(b, tb));
    k.g.tube(&path, &[R], 14, STEEL);
    let paint = Material::new(0.030, 0.115, 0.120, 0.38);
    let low: Vec<Vec3> = std::iter::once(a - ta * 0.185).chain(line.p.iter().copied()).chain([b + tb * 0.185]).map(|p| down(p, 0.44)).collect();
    k.g.tube(&low, &[0.021], 8, paint);
    for (p, t) in [(a, -ta), (b, tb)] {
        let c = p + t * 0.185;
        k.rod(down(c, 0.40), down(c, POST), 0.030, 9, paint);
        // A sleeve at the bend.
        k.rod(down(c, 0.34), down(c, 0.47), 0.050, 12, ORANGE);
        k.rod(down(c, 0.470), down(c, 0.485), 0.057, 12, IRON);
    }
    for (i, (p, t)) in line.posts(2.4, 0.7f32.min(line.len() * 0.25)).into_iter().enumerate() {
        let s = side_of(t);
        k.rod(down(p, R * 1.6), down(p, POST), 0.030, 9, paint);
        k.rod(down(p, R * 1.7), down(p, R * 1.7 + 0.055), 0.041, 10, IRON);
        k.rod(down(p, 0.40), down(p, 0.48), 0.040, 9, IRON);
        // Gussets hold the pipe along the ride.
        for e in [-1.0f32, 1.0] {
            k.stick(down(p, 0.30), down(p + t * e * 0.19, R * 1.8), Vec2::new(0.007, 0.022), s, paint);
        }
        if i % 2 == 0 {
            k.hat(down(p, 0.425) + t * 0.05, 0.055, 0.055);
        }
    }
    // A little snow on the lower bar, in pieces; the riding pipe is clean.
    let step = 1.1;
    for i in 0..(line.len() / step) as i32 {
        if hash1(i as f32 * 1.9 + line.len()) < 0.42 {
            let (p, _) = line.at((i as f32 + 0.2) * step);
            let (q, _) = line.at((i as f32 + 0.2 + 0.4 + 0.4 * hash1(i as f32 + 0.6)) * step);
            k.cornice(down(p, 0.424), down(q, 0.424), 0.024, 0.040, 5);
        }
    }
}
fn box_rail(k: &mut Kit, line: &Line, width: f32) {
    let h = width * 0.5;
    let len = line.len();
    // A point of the deck: `x` across, `y` down from the line.
    let at = |s: f32, x: f32, y: f32| { let (p, t) = line.at(s.clamp(0.0, len)); p + side_of(t) * x - Vec3::Y * y };
    // A chevron design: stripes at an angle to the ride, in sunset colours.
    let art = [Material::new(0.62, 0.21, 0.040, 0.30), Material::new(0.72, 0.56, 0.34, 0.30), Material::new(0.34, 0.045, 0.040, 0.30), Material::new(0.045, 0.075, 0.16, 0.30), Material::new(0.035, 0.17, 0.18, 0.30)];
    let (skew, step) = (0.55, 0.24);
    let hh = h - 0.018;
    let n = ((len + skew * h) / step).ceil() as i32;
    for i in 0..n {
        // Large fields of dark blue with a bunch of coloured stripes between them.
        let m = match i % 14 { 0 | 4 => art[1], 1 => art[0], 2 | 3 => art[2], 5 => art[4], _ => art[3] };
        for e in [-1.0f32, 1.0] {
            let (s0, s1) = (i as f32 * step, (i + 1) as f32 * step);
            let k0 = skew * h;
            let q = [at(s0, 0.0, 0.0), at(s0 - k0, e * hh, 0.0), at(s1 - k0, e * hh, 0.0), at(s1, 0.0, 0.0)];
            if q[0].distance(q[3]) + q[1].distance(q[2]) < 0.004 {
                continue;
            }
            let mut q: Vec<Vec3> = q.to_vec();
            q.dedup_by(|a, b| a.distance(*b) < 1e-4);
            if e > 0.0 {
                q.reverse();
            }
            if q.len() >= 3 && (q[1] - q[0]).cross(q[2] - q[0]).y < 0.0 {
                q.reverse();
            }
            if q.len() >= 3 {
                k.g.both(|g| g.poly(&q, m));
            }
        }
    }
    // Steel edges, wooden sides of two boards, a lower shelf with snow.
    let run = |k: &mut Kit, x: f32, y: f32, half: Vec2, paint: Paint| {
        for (i, w) in line.s.windows(2).enumerate() {
            let (a, b) = (at(w[0], x, y), at(w[1], x, y));
            k.stick(a, b, half, Vec3::Y, paint.seed(paint.seed + (i / 2) as f32 * 1.7));
        }
    };
    for e in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = line.s.iter().map(|&s| at(s, e * h, 0.018)).collect();
        k.g.tube(&edge, &[0.020], 8, STEEL);
        run(k, e * (h - 0.012), 0.105, Vec2::new(0.016, 0.062), PLANK.seed(1.0 + e));
        run(k, e * (h - 0.016), 0.236, Vec2::new(0.016, 0.062), LOG.seed(4.0 + e));
        run(k, e * (h - 0.010), 0.172, Vec2::new(0.009, 0.0045), IRON.into());
    }
    run(k, 0.0, 0.315, Vec2::new(h + 0.015, 0.018), BEAM.seed(2.0));
    for (s, e) in [(0.0, -1.0f32), (len, 1.0)] {
        let (p, t) = line.at(s);
        let side = side_of(t);
        // The end: a shield with a sun and a steel cap on top.
        let c = p + t * e * 0.012 - Vec3::Y * 0.165;
        k.stick(c - side * h, c + side * h, Vec2::new(0.014, 0.165), Vec3::Y, RED.seed(e));
        k.rod(p - side * h - Vec3::Y * 0.018, p + side * h - Vec3::Y * 0.018, 0.020, 8, STEEL);
        let yaw = (t.x * e).atan2(t.z * e) + PI;
        let old = k.g.x;
        k.g.x = old * turn(c + t * e * 0.018, yaw);
        sun(k, v(0.0, -0.07, 0.0), 0.040, 0.13f32.min(h * 0.9), 7, CREAM);
        k.g.x = old;
    }
    for (p, t) in line.posts(2.2, 0.35f32.min(len * 0.2)) {
        let s = side_of(t);
        for e in [-1.0f32, 1.0] {
            let c = p + s * e * (h - 0.055);
            k.stick(c - Vec3::Y * 0.30, c + s * e * 0.10 - Vec3::Y * POST, Vec2::new(0.042, 0.042), t, BEAM.seed(c.x + c.z));
        }
        k.stick(p - s * h - Vec3::Y * 0.62, p + s * h - Vec3::Y * 0.62, Vec2::new(0.030, 0.045), Vec3::Y, BEAM.seed(p.z));
        k.pillow(p - Vec3::Y * 0.578, h * 0.85, 0.040, 0.055, 3, 1);
    }
}
fn log_rail(k: &mut Kit, line: &Line, width: f32) {
    let r = (width * 0.62).max(0.17);
    let len = line.len();
    // The trunk is hewn on top: a flat track on the sliding line.
    let (cut, sides) = (0.80f32, 13usize);
    let flat = (1.0 - cut * cut).sqrt();
    let a0 = cut.acos();
    let n = (len / 0.42).ceil() as usize;
    let rad = |s: f32| r * (1.04 - 0.10 * s / len);
    let frame = |s: f32| { let (p, t) = line.at(s); (p - Vec3::Y * r * cut, side_of(t)) };
    let bark = bark_paint(3.0);
    let skin = |s: f32, a: f32| {
        // `a` 0..1 goes around the trunk from one edge of the hewn face to the other, underneath.
        let q = a0 + a * (TAU - 2.0 * a0);
        let (c, side) = frame(s);
        let edge = smoothstep(0.0, 0.10, a) * smoothstep(1.0, 0.90, a);
        let rr = mix(r, rad(s) * (1.0 + 0.12 * (noise3(v(s * 2.1, q.cos() * 4.0, q.sin() * 4.0)) - 0.5) + 0.035 * (q * 9.0 + s * 0.8).sin()), edge);
        c + (side * q.sin() + Vec3::Y * q.cos()) * rr
    };
    k.g.grid(n * 2, sides, |u, a| skin(u * len, a), |u, a, p| {
        let m = bark.at(p);
        // Hoarfrost on the shoulders of the trunk.
        let up = (1.0 - (a - 0.5).abs() * 2.0).powi(2);
        lerp(&m, &SNOW, 0.25 * smoothstep(0.75, 0.25, up) * smoothstep(0.52, 0.72, noise3(p * v(3.0, 3.0, 3.0) + u)))
    });
    // The hewn face: axe marks across it, light wood.
    k.g.grid(n * 2, 3, |u, a| { let (c, side) = frame(u * len); c + Vec3::Y * r * cut + side * (1.0 - 2.0 * a) * -flat * r }, |u, a, p| {
        let mut m = CUT.at(p * v(1.0, 1.0, 1.0));
        let hew = hash1((u * len / 0.42 * 2.0).round() * 1.7);
        m.albedo *= (0.62 + 0.42 * hew) * if (0.1..0.9).contains(&a) { 1.0 } else { 0.70 };
        m.roughness = 0.55;
        m
    });
    // The ends follow the outline of the hewn trunk.
    for (s, e) in [(0.0, -1.0f32), (len, 1.0)] {
        let (c, _) = frame(s);
        let t = line.at(s).1 * e;
        let rim: Vec<Vec3> = (0..=sides).map(|i| skin(s, i as f32 / sides as f32)).collect();
        let shade = |q: f32| { let mut m = CUT.seed(s).at(c * 2.0); m.albedo *= q; m };
        let mid = k.g.vert(c, t, &shade(0.60));
        let mut prev: Vec<u32> = vec![];
        for (j, (q, tone)) in [(0.30, 1.0), (0.62, 0.72), (0.90, 1.0), (1.0, 0.35)].into_iter().enumerate() {
            let ids: Vec<u32> = rim.iter().map(|p| k.g.vert(c.lerp(*p, q), t, &shade(tone))).collect();
            let m = ids.len();
            for i in 0..m {
                let l = (i + 1) % m;
                let mut f = if j == 0 { vec![[mid, ids[i], ids[l]]] } else { vec![[prev[i], ids[i], ids[l]], [prev[i], ids[l], prev[l]]] };
                if e > 0.0 {
                    f.iter_mut().for_each(|t| t.swap(1, 2));
                }
                k.g.m.indices.extend(f.iter().flatten());
            }
            prev = ids;
        }
    }
    // Trestles of crossed poles.
    for (i, (p, t)) in line.posts(3.0, 0.8f32.min(len * 0.2)).into_iter().enumerate() {
        let s = side_of(t);
        let low = p - Vec3::Y * (r * cut + r * 0.86);
        for e in [-1.0f32, 1.0] {
            let off = t * e * 0.075;
            let d = (s * e * 0.52 - Vec3::Y * 0.86).normalize();
            let c = low + off - Vec3::Y * 0.03;
            k.g.log(c - d * (r + 0.26), c + d * (POST - r), 0.062, 8, 2, bark_paint(i as f32 + e), CUT.seed(i as f32), false);
            k.hat(c - d * (r + 0.27), 0.068, 0.075);
        }
        // Rope at the crossing.
        for j in 0..3 {
            let c = low - Vec3::Y * (0.01 + 0.028 * j as f32);
            let ring: Vec<Vec3> = (0..=8).map(|q| { let a = q as f32 / 8.0 * TAU; c + s * a.cos() * 0.080 + t * a.sin() * 0.150 }).collect();
            k.g.tube(&ring, &[0.013], 4, Material::new(0.30, 0.20, 0.10, 0.9));
        }
    }
    // Sawn-off knots at the sides.
    for i in 0..(len / 1.3) as i32 {
        let h = hash1(i as f32 * 3.1 + len);
        let s = (i as f32 + 0.3 + 0.4 * h) * 1.3;
        let (c, side) = frame(s);
        let d = (side * if h < 0.5 { 1.0 } else { -1.0 } + Vec3::Y * (0.1 - h * 0.5)).normalize();
        let (a, b) = (c + d * r * 0.8, c + d * (r + 0.05 + 0.10 * h));
        k.drum(a, b, 0.034, 7, bark_paint(h));
        k.fan(b, d, 0.034, 7, h);
    }
}
/// A sun with rays on a plane: a half disc `r` and rays up to `r2`. Faces −Z.
fn sun(k: &mut Kit, c: Vec3, r: f32, r2: f32, rays: usize, m: Material) {
    let at = |a: f32, q: f32| c + v(-a.cos(), a.sin(), 0.0) * q;
    let n = k.pick(10, 4);
    let half: Vec<Vec3> = (0..=n).map(|i| at(i as f32 / n as f32 * PI, r)).collect();
    k.g.both(|g| g.poly(&half, m));
    for i in 0..rays {
        let a = (i as f32 + 0.5) / rays as f32 * PI;
        let w = 0.30 * PI / rays as f32;
        let long = if i % 2 == 0 { r2 } else { r + (r2 - r) * 0.72 };
        k.g.both(|g| g.poly(&[at(a + w, r * 1.35), at(a - w, r * 1.35), at(a, long)], m));
    }
}

// ---------- shared parts ----------
/// A hanging lantern: the centre of the glass is at `c`, `s` is the scale (1: glass of 16 × 32 cm).
pub(crate) fn lantern(k: &mut Kit, c: Vec3, s: f32) {
    let old = k.g.x;
    k.g.x = old * glam::Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::IDENTITY, c);
    k.slat(Vec3::ZERO, v(0.080, 0.150, 0.080), WARM);
    if k.near() {
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            k.slat(v(x * 0.090, 0.0, z * 0.090), v(0.011, 0.165, 0.011), IRON);
        }
        for y in [-0.165, 0.165] {
            k.slat(v(0.0, y, 0.0), v(0.115, 0.014, 0.115), IRON);
        }
        for f in 0..4 {
            let a = f as f32 * FRAC_PI_2;
            let d = v(a.sin(), 0.0, a.cos()) * 0.088;
            let e = v(a.cos(), 0.0, -a.sin()) * 0.08;
            k.stick(d - e, d + e, Vec2::new(0.005, 0.006), Vec3::Y, IRON);
        }
        k.g.tube(&[v(0.0, 0.178, 0.0), v(0.0, 0.225, 0.0), v(0.0, 0.29, 0.0)], &[0.155, 0.085, 0.022], 4, IRON);
        let ring: Vec<Vec3> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; v(0.0, 0.325 - 0.036 * a.cos(), 0.036 * a.sin()) }).collect();
        k.g.tube(&ring, &[0.008], 4, IRON);
        k.hat(v(0.0, 0.20, 0.0), 0.115, 0.10);
    } else {
        k.slat(v(0.0, 0.20, 0.0), v(0.13, 0.035, 0.13), IRON);
    }
    k.g.x = old;
}
/// A strip of faces with seams around it: a closed track belt, a lashing.
fn loop_path(n: usize, f: impl Fn(f32) -> Vec3) -> Vec<Vec3> {
    (0..=n).map(|i| f((i % n) as f32 / n as f32)).collect()
}
/// A roof with an open ridge: a beam whose top is exactly at `top`; the snow starts below it down
/// the slopes.
fn ridge_roof(k: &mut Kit, top: f32, tan: f32, ex: f32, ez: f32, th: f32, tris: (usize, usize), icicles: usize) -> Roof {
    let roof = Roof { ridge: top - 0.10, tan, ex, ez, purlins: ez > 5.0 };
    roof.boards(k, PLANK);
    roof.snow(k, th, &[(v(0.0, top + 0.55, 0.0), v(0.86, 0.72 + 0.55 * tan, ez + 2.0))], tris);
    roof.icicles(k, icicles);
    // The ridge: a smooth hewn beam, worn by riding on top.
    let n = k.pick((ez * 2.0 / 2.2).round() as i32, 1);
    for i in 0..n {
        let w = ez / n as f32;
        let z = -ez + w * (2 * i + 1) as f32;
        let mut p = GREY.seed(i as f32 * 1.3);
        p.a.roughness = 0.5;
        p.b.roughness = 0.5;
        k.slat(v(0.0, top - 0.075, z), v(0.15, 0.075, w * 0.997), p);
    }
    roof
}

// ---------- props ----------
fn gate(mut k: Kit) -> MeshData {
    let near = k.near();
    let k = &mut k;
    for s in [-1.0f32, 1.0] {
        let x = s * 4.78;
        // A support: a thick trunk, a thinner one outside it, a brace and a stone footing.
        let (sides, segs) = k.pick((14, 6), (6, 1));
        k.g.log(v(x, -1.2, 0.0), v(x, 4.62, 0.0), 0.215, sides, segs, LOG.seed(s), CUT, false);
        k.g.log(v(x + s * 0.62, -1.2, 0.0), v(x + s * 0.50, 3.05, 0.0), 0.135, k.pick(10, 5), segs, LOG.seed(s + 4.0), CUT, false);
        k.hat(v(x + s * 0.50, 3.04, 0.0), 0.15, 0.17);
        for y in [0.95, 2.55] {
            k.rod(v(x - s * 0.33, y, 0.0), v(x + s * 0.95, y, 0.0), 0.075, 8, LOG.seed(y));
            if near {
                k.g.at(place(v(x + s * 0.29, y, 0.0), Quat::from_rotation_z(FRAC_PI_2)));
                for q in [-0.075, 0.0, 0.075] {
                    k.g.both(|g| g.lathe(&[Vec2::new(0.090, q - 0.030), Vec2::new(0.098, q), Vec2::new(0.090, q + 0.030)], 9, Material::new(0.32, 0.21, 0.11, 0.9)));
                }
                k.g.home();
            }
        }
        for e in [-1.0f32, 1.0] {
            k.beam(v(x, 1.55, e * 0.16), v(x, -0.35, e * 1.15), Vec2::new(0.07, 0.08), Vec3::X, BEAM.seed(s + e));
            k.beam(v(x - s * 0.12, 3.35, e * 0.02), v(x - s * 1.15, 4.18, e * 0.02), Vec2::new(0.055, 0.075), Vec3::Z, BEAM.seed(s * e + 7.0));
        }
        for i in 0..k.pick(9, 0) {
            let a = i as f32 / 9.0 * TAU;
            let h = hash1(i as f32 + s);
            pebble(k, v(x + s * 0.14 + 0.52 * a.cos(), 0.06 + 0.06 * h, 0.42 * a.sin()), v(0.21, 0.17, 0.19) * (0.8 + 0.4 * h), h * 31.0, STONE);
        }
        k.mound(v(x + s * 0.18, -0.02, 0.0), 1.15, 1.35, 0.20);
        // A banner on the inner side: red with a sun, on both faces.
        for f in [0.0, PI] {
            k.g.at(turn(v(x - s * 0.62, 2.35, 0.0), f));
            let w = 0.27;
            let wave = move |y: f32, u: f32| 0.035 * (y * 3.1 + s).sin() + 0.02 * (u * 4.0 + y * 2.0).sin();
            let sg = if f > 0.0 { -1.0 } else { 1.0 };
            k.both(|k| k.g.grid(k.pick(4, 1), k.pick(9, 2), |u, t| { let (x, y) = ((1.0 - 2.0 * u) * w, (t - 0.5) * 1.65); let tail = if t <= 0.0 { 0.16 * (1.0 - (2.0 * u - 1.0).abs()) } else { 0.0 }; v(x, y + tail, sg * wave(y, sg * (1.0 - 2.0 * u)) - 0.004) }, |u, t, p| {
                let hem = (2.0 * u - 1.0).abs() > 0.9 || t > 0.95;
                let mut m = if hem { GOLD } else { RED.at(p) };
                m.roughness = 0.85;
                m.sheen = 0.5;
                m
            }));
            if near {
                sun(k, v(0.0, 0.18, -0.055), 0.075, 0.20, 9, Material { roughness: 0.8, ..GOLD });
            }
            k.g.home();
        }
        k.rod(v(x, 3.21, 0.0), v(x - s * 0.95, 3.21, 0.0), 0.030, 7, IRON);
        if near {
            k.ball(v(x - s * 0.95, 3.21, 0.0), 0.05, 8, BRASS);
        }
    }
    // The crossbeams: two logs with a carved panel between them.
    for (y, r, half) in [(4.02, 0.135, 5.45), (4.66, 0.150, 5.45)] {
        k.g.log(v(-half, y, 0.0), v(half, y, 0.0), r, k.pick(12, 6), k.pick(10, 1), LOG.seed(y), CUT.seed(y), near);
    }
    k.board(v(0.0, 4.34, 0.0), v(4.55, 0.235, 0.045), PLANK.seed(2.0));
    for f in [0.0, PI] {
        k.g.at(turn(v(0.0, 4.115, 0.0), f));
        sun(k, v(0.0, 0.0, -0.052), 0.155, 0.43, 13, GOLD);
        if near {
            for s in [-1.0f32, 1.0] {
                // Carved diamonds and waves on both sides of the sun.
                for i in 0..8 {
                    let x = s * (0.72 + 0.47 * i as f32);
                    let m = if i % 2 == 0 { CREAM } else { Material::new(0.045, 0.16, 0.15, 0.6) };
                    let q = |dx: f32, dy: f32| v(x + dx, 0.225 + dy, -0.052);
                    k.g.poly(&[q(0.13, 0.0), q(0.0, -0.13), q(-0.13, 0.0), q(0.0, 0.13)], m);
                    k.g.poly(&[q(0.06, 0.0), q(0.0, -0.06), q(-0.06, 0.0), q(0.0, 0.06)].map(|p| p - Vec3::Z * 0.006), RED.seed(i as f32));
                }
            }
            // A toothed fringe under the lower log.
            for i in 0..31 {
                let x = (i as f32 - 15.0) * 0.285;
                k.g.both(|g| g.poly(&[v(x + 0.135, -0.28, -0.030), v(x, -0.40, -0.030), v(x - 0.135, -0.28, -0.030), v(x - 0.135, -0.20, -0.030), v(x + 0.135, -0.20, -0.030)], TRIM.seed(i as f32)));
            }
        }
        k.g.home();
    }
    // A gable roof along the crossbeam.
    k.g.at(turn(Vec3::ZERO, FRAC_PI_2));
    let roof = Roof { ridge: 5.18, tan: 0.62, ex: 0.72, ez: 5.55, purlins: false };
    roof.boards(k, PLANK);
    roof.snow(k, 0.19, &[], (900, 260));
    if near {
        for s in [-1.0f32, 1.0] {
            k.icicles(v(s * 0.69, 4.63, -5.4), v(s * 0.69, 4.63, 5.4), 30, 0.36);
        }
    }
    k.g.home();
    for s in [-1.0f32, 1.0] {
        k.rod(v(s * 3.3, 3.90, 0.0), v(s * 3.3, 3.72, 0.0), 0.013, 4, IRON);
        lantern(k, v(s * 3.3, 3.32, 0.0), 1.15);
    }
    std::mem::replace(k, Kit::new(0)).done(1.0, false)
}

fn flag(mut k: Kit) -> MeshData {
    let near = k.near();
    let r = |y: f32| 0.017 - 0.004 * y / 1.5;
    k.g.tube(&[v(0.0, -0.4, 0.0), v(0.0, 0.55, 0.0), v(0.012, 1.55, 0.0)], &[r(0.0), r(0.5), r(1.5)], k.pick(8, 4), Paint::from(ORANGE));
    for y in k.pick(vec![0.45, 0.62, 0.79], vec![]) {
        k.rod(v(0.0, y, 0.0), v(0.0, y + 0.07, 0.0), 0.0185, 8, CREAM);
    }
    // A pennant with a wave, two faces.
    let (nu, nv) = k.pick((12, 5), (3, 1));
    for s in [-1.0f32, 1.0] {
        k.both(|k| k.g.grid(
            nu,
            nv,
            |u, t| {
                let t = if s > 0.0 { t } else { 1.0 - t };
                let w = 1.0 - 0.62 * u;
                let z = 0.055 * u * (u * 7.0 + 0.6).sin() + s * 0.003;
                v(0.014 + 0.46 * u, 1.36 + (t - 0.5) * 0.30 * w - 0.05 * u * u, z)
            },
            |u, t, p| {
                let mut m = if (t - 0.5).abs() < 0.17 && u < 0.92 { CREAM } else { RED.at(p * 2.0) };
                m.albedo *= 1.25;
                m.roughness = 0.8;
                m.sheen = 0.5;
                m.sss = 0.45;
                m
            },
        ));
    }
    if near {
        k.g.tube(&[v(0.012, 1.55, 0.0), v(0.012, 1.575, 0.0)], &[0.020, 0.012], 8, BRASS);
        k.hat(v(0.012, 1.565, 0.0), 0.026, 0.034);
    }
    k.mound(v(0.0, -0.01, 0.0), 0.30, 0.27, 0.075);
    k.done(0.35, true)
}

fn kicker(mut k: Kit) -> MeshData {
    let near = k.near();
    // The side: three boards with stripes, the upper edge level with the snow, facing down the
    // slope (+Z).
    k.g.at(turn(Vec3::ZERO, PI));
    let stripes = [ORANGE, CREAM, Material::new(0.035, 0.15, 0.16, 0.45), CREAM];
    let rows = k.pick(3, 1);
    for j in 0..rows {
        let h = 0.215 / rows as f32;
        let y = 0.03 - h * (2 * j + 1) as f32;
        k.slat(v(0.0, y, 0.0), v(2.0, h * 0.97, 0.030), PLANK.seed(j as f32 * 2.1));
        let n = 14;
        for i in 0..n {
            let (a, b) = (-2.0 + 4.0 * i as f32 / n as f32, -2.0 + 4.0 * (i + 1) as f32 / n as f32);
            let tilt = |x: f32, y: f32| v((x + 0.35 * (y + 0.19)).clamp(-2.0, 2.0), y, -0.0325);
            let (lo, hi) = (y - h * 0.94, y + h * 0.94);
            k.g.both(|g| g.poly(&[tilt(b, lo), tilt(a, lo), tilt(a, hi), tilt(b, hi)], stripes[i % 4]));
        }
    }
    k.board(v(0.0, 0.022, 0.012), v(2.03, 0.016, 0.052), BEAM);
    for x in [-1.94, -0.65, 0.65, 1.94] {
        k.board(v(x, -0.79, 0.075), v(0.050, 0.80, 0.045), BEAM.seed(x));
        if near {
            for y in [-0.05, -0.19, -0.33] {
                k.g.at(place(v(-x, y, 0.0333), Quat::from_rotation_x(FRAC_PI_2)));
                k.g.lathe(&[Vec2::new(0.015, 0.0), Vec2::new(0.011, 0.006), Vec2::new(0.0, 0.007)], 6, IRON);
            }
            k.g.at(turn(Vec3::ZERO, PI));
        }
    }
    k.g.home();
    // Marker poles at the edges can be seen from the run-up.
    for s in [-1.0f32, 1.0] {
        let c = v(s * 2.09, 0.0, -0.02);
        k.g.tube(&[c - Vec3::Y * 1.2, c + Vec3::Y * 0.30, c + v(0.0, 0.62, 0.0)], &[0.030, 0.030, 0.026], k.pick(9, 4), BEAM.seed(s));
        k.rod(c + Vec3::Y * 0.36, c + Vec3::Y * 0.47, 0.034, 9, ORANGE);
        k.rod(c + Vec3::Y * 0.51, c + Vec3::Y * 0.56, 0.033, 9, CREAM);
        k.hat(c + Vec3::Y * 0.615, 0.036, 0.055);
    }
    // Ice and snow hanging over the side.
    k.cornice(v(-1.98, 0.030, -0.045), v(1.98, 0.030, -0.045), 0.060, 0.050, 22);
    k.icicles(v(-1.9, 0.0, 0.070), v(1.9, 0.0, 0.070), 22, 0.30);
    k.done(0.5, false)
}

fn sleigh(mut k: Kit) -> MeshData {
    let near = k.near();
    let k = &mut k;
    // The silhouette of a side panel: its upper edge along the length. The front (+Z) curls, the
    // back is high.
    let top = |z: f32| {
        let front = smoothstep(0.35, 1.25, z);
        let back = smoothstep(-0.35, -1.15, z);
        0.80 + 0.34 * front * front + 0.42 * back
    };
    let low = |z: f32| 0.42 + 0.10 * smoothstep(0.7, 1.3, z) + 0.05 * smoothstep(-0.8, -1.25, z);
    let half = |z: f32, y: f32| 0.46 + 0.09 * smoothstep(0.40, 1.1, y) - 0.10 * smoothstep(0.75, 1.30, z);
    // The ends of the side panels lean out, following the back and the front.
    let lean = |z: f32| 0.04 * smoothstep(0.75, 1.24, z) - 0.10 * smoothstep(-0.70, -1.18, z);
    let n = k.pick(26, 4);
    let zs = |u: f32| -1.18 + 2.42 * u;
    let green = Paint::new(Material::new(0.030, 0.105, 0.080, 0.40), Material::new(0.042, 0.135, 0.100, 0.40), v(4.0, 4.0, 4.0));
    let red = Paint::new(Material::new(0.36, 0.040, 0.026, 0.40), Material::new(0.44, 0.058, 0.032, 0.40), v(4.0, 4.0, 4.0));
    for s in [-1.0f32, 1.0] {
        let m = k.pick(7, 2);
        let skin = |u: f32, t: f32, off: f32| { let z = zs(u); let y = mix(low(z), top(z), t); v(s * (half(z, y) - off), y, z + lean(z) * t) };
        // The outer and inner faces of a side panel, with an inset of another colour on top.
        k.g.grid(n, m, |u, t| skin(if s > 0.0 { 1.0 - u } else { u }, t, 0.0), |_, _, p| red.at(p));
        k.g.grid(n, m, |u, t| skin(if s > 0.0 { u } else { 1.0 - u }, t, 0.03), |_, _, p| PLANK.at(p));
        if near {
            k.g.grid(n, 2, |u, t| { let u = 0.10 + 0.80 * if s > 0.0 { 1.0 - u } else { u }; skin(u, 0.24 + 0.54 * t, -0.006) }, |_, _, p| green.at(p));
            for t in [0.22, 0.80] {
                let e: Vec<Vec3> = (0..=n).map(|i| skin(0.095 + 0.81 * i as f32 / n as f32, t, -0.008)).collect();
                k.g.tube(&e, &[0.009], 6, GOLD);
                // Upholstery nails along the frame.
                for i in 0..26 {
                    k.ball(skin(0.11 + 0.78 * i as f32 / 25.0, t + if t < 0.5 { -0.055 } else { 0.055 }, -0.003), 0.0075, 5, BRASS);
                }
            }
            for u in [0.095, 0.905] {
                k.g.tube(&[skin(u, 0.22, -0.008), skin(u, 0.51, -0.008), skin(u, 0.80, -0.008)], &[0.009], 6, GOLD);
            }
            // Board joints of the side panel from inside and iron corner plates.
            for i in 1..5 {
                let t = i as f32 / 5.0;
                let e: Vec<Vec3> = (0..=n).map(|j| skin(0.02 + 0.96 * j as f32 / n as f32, t, 0.032)).collect();
                k.g.tube(&e, &[0.004], 3, DARK);
            }
            for (u, d) in [(0.02f32, 1.0f32), (0.98, -1.0)] {
                k.g.tube(&[skin(u + d * 0.055, 0.045, -0.004), skin(u, 0.045, -0.004), skin(u, 0.17, -0.004)], &[0.010], 5, IRON);
            }
            // Acanthus leaves in the corners of the inset: a fan of petals.
            for (u0, d) in [(0.115f32, 1.0f32), (0.885, -1.0)] {
                for i in 0..5 {
                    let a = (-0.95 + 0.475 * i as f32) * 0.95;
                    let long = 0.052 - 0.007 * (i as f32 - 2.0).abs();
                    let at = |q: f32| skin(u0 + d * a.cos() * q, 0.51 + a.sin() * q * 4.2, -0.008);
                    k.g.tube(&[at(0.004), at(long * 0.55), at(long)], &[0.004, 0.012, 0.002], 5, GOLD);
                }
            }
            // Golden scrolls on the inset.
            for c in [0.30f32, 0.52, 0.74] {
                for d in [-1.0f32, 1.0] {
                    let p: Vec<Vec3> = (0..=20).map(|i| { let q = i as f32 / 20.0; let a = q * TAU * 1.75; let r = 0.008 + 0.050 * q; skin(c + d * (0.040 + a.cos() * r * 0.42 - 0.016 * q), 0.51 + a.sin() * r * 2.6, -0.010) }).collect();
                    k.g.tube(&p, &[0.0085, 0.0085, 0.008, 0.008, 0.0075, 0.0075, 0.007, 0.007, 0.0065, 0.0065, 0.006, 0.0055, 0.005], 5, GOLD);
                }
                k.ball(skin(c, 0.51, -0.010), 0.015, 8, BRASS);
            }
        }
        // Corner posts cover the ends of the side panels.
        for u in [0.0f32, 1.0] {
            let e: Vec<Vec3> = (0..=m).map(|i| skin(u, i as f32 / m as f32, 0.013)).collect();
            k.g.tube(&e, &[0.023], k.pick(7, 4), GOLD);
        }
        // The rim of the side panel with a scroll in front.
        let mut e: Vec<Vec3> = (0..=n).map(|i| { let z = zs(i as f32 / n as f32); v(s * (half(z, top(z)) - 0.015), top(z), z + lean(z)) }).collect();
        let c = e[e.len() - 1] + v(0.0, 0.10, 0.015);
        for i in 1..=k.pick(9, 3) {
            let a = i as f32 / k.pick(9.0, 3.0) * TAU * 0.80;
            let r = 0.10 * (1.0 - 0.55 * a / TAU);
            e.push(c + v(0.0, -a.cos() * r, a.sin() * r));
        }
        k.g.tube(&e, &[0.024], k.pick(8, 4), GOLD);
        // A runner: a long tube with a curved nose, and its uprights.
        let x = s * 0.50;
        let run: Vec<Vec3> = [(-1.30, 0.045), (-1.22, 0.022), (0.0, 0.020), (0.95, 0.022), (1.22, 0.085), (1.40, 0.24), (1.42, 0.42), (1.32, 0.53), (1.21, 0.49), (1.20, 0.41)].map(|(z, y)| v(x, y, z)).to_vec();
        k.g.tube(&run, &[0.021], k.pick(8, 4), IRON);
        let wood: Vec<Vec3> = [(-1.20, 0.07), (0.0, 0.065), (0.95, 0.068), (1.20, 0.13), (1.355, 0.26)].map(|(z, y)| v(x, y, z)).to_vec();
        k.g.tube(&wood, &[0.034], k.pick(9, 3), BEAM.seed(s));
        if near {
            for z in [-1.05f32, -0.62, -0.32, 0.20, 0.46, 0.90] {
                k.g.tube(&[v(x, 0.066, z - 0.014), v(x, 0.066, z + 0.014)], &[0.039], 9, IRON);
            }
            // A step on wrought brackets.
            let (sx, sy) = (s * 0.63, 0.30);
            for z in [0.02f32, 0.30] {
                k.g.tube(&[v(s * 0.46, 0.44, z), v(s * 0.56, 0.42, z), v(sx, sy - 0.012, z)], &[0.011], 6, IRON);
            }
            k.board(v(sx, sy, 0.16), v(0.075, 0.012, 0.20), PLANK.seed(s * 3.0));
            for i in 0..3 {
                k.slat(v(sx + 0.04 * (i as f32 - 1.0), sy + 0.014, 0.16), v(0.006, 0.004, 0.18), IRON);
            }
            // Snow on the runner and in the scroll.
            for (z, r) in [(-1.12f32, 0.055f32), (-0.42, 0.040), (0.78, 0.050), (1.16, 0.045)] {
                k.blob(v(x, 0.098 + 0.10 * smoothstep(0.95, 1.25, z), z), v(0.55, 0.42, 1.9) * r, 9, SNOW);
            }
        }
        for z in [-0.85, -0.10, 0.65] {
            k.g.tube(&[v(x, 0.07, z), v(x * 0.98, 0.25, z + 0.03), v(s * 0.42, 0.43, z)], &[0.024, 0.018, 0.024], k.pick(7, 3), IRON);
            if near {
                // A wrought volute between the upright and the floor.
                let p: Vec<Vec3> = (0..=14).map(|i| { let q = i as f32 / 14.0; let a = q * TAU * 0.95; let r = 0.075 * (1.0 - 0.68 * q); v(mix(x, x * 0.96, q), 0.22 - a.cos() * r, z + 0.115 + a.sin() * r) }).collect();
                k.g.tube(&p, &[0.0105, 0.0105, 0.010, 0.010, 0.010, 0.009, 0.009, 0.009, 0.008, 0.008, 0.008, 0.007, 0.007], 5, IRON);
                k.g.tube(&[v(x, 0.09, z + 0.03), v(x, 0.145, z + 0.115), v(x * 0.97, 0.38, z + 0.23)], &[0.010], 5, IRON);
            }
        }
    }
    for z in [-0.85, -0.10, 0.65] {
        k.rod(v(-0.44, 0.40, z), v(0.44, 0.40, z), 0.024, 6, IRON);
    }
    // Floor, back, front.
    k.board(v(0.0, 0.445, 0.02), v(0.46, 0.028, 1.18), PLANK);
    k.board(v(0.0, 0.495, 1.215), v(0.375, 0.042, 0.022), BEAM);
    let m = k.pick(6, 2);
    let cross = |k: &mut Kit, z: f32, lean: f32, up: f32, face: f32, paint: Paint| {
        k.g.grid(4, m, |a, t| { let y = mix(low(z), up, t); let w = half(z, y) - 0.006; v(-face * w * (1.0 - 2.0 * a), y + 0.05 * t * (1.0 - (2.0 * a - 1.0).powi(2)), z + lean * t) }, |_, _, p| paint.at(p));
    };
    let (zb, zf) = (-1.17, 1.22);
    cross(k, zb, -0.10, top(zb), -1.0, red);
    cross(k, zb + 0.035, -0.10, top(zb), 1.0, green);
    cross(k, zf, 0.04, top(zf), 1.0, red);
    cross(k, zf - 0.035, 0.04, top(zf), -1.0, green);
    for (z, lean) in [(zb + 0.015, -0.10), (zf - 0.015, 0.04)] {
        let y = top(z);
        let e: Vec<Vec3> = (0..=8).map(|i| { let a = i as f32 / 4.0 - 1.0; v(a * (half(z, y) - 0.02), y + 0.05 * (1.0 - a * a), z + lean) }).collect();
        k.g.tube(&e, &[0.024], k.pick(7, 4), GOLD);
    }
    // A seat with a cushion, a blanket, a sack and parcels.
    let quilt = |p: Vec3| { let q = (((p.x * 11.0).floor() + (p.z * 11.0 + p.y * 7.0).floor()) as i32).rem_euclid(3); Material { sheen: 0.7, ..[Material::new(0.30, 0.035, 0.028, 0.95), Material::new(0.40, 0.27, 0.13, 0.95), Material::new(0.055, 0.075, 0.12, 0.95)][q as usize] } };
    let soft = |r: f32, g: f32, b: f32| Material { sheen: 0.8, ..Material::new(r, g, b, 0.95) };
    k.board(v(0.0, 0.62, -0.72), v(0.43, 0.16, 0.30), BEAM);
    let (nu, nv) = k.pick((24, 32), (3, 3));
    let bump = |x: f32| (1.0 - x.abs().powi(4)).max(0.0).sqrt();
    // Diamond-quilted upholstery: the cushion is drawn in at the buttons and bulges between them.
    let tuft = |a: f32, b: f32| if near { let (p, q) = (a * 4.0 + b * 3.0, a * 4.0 - b * 3.0); 0.030 * ((p * PI).sin().abs() * (q * PI).sin().abs()).powf(0.45) } else { 0.02 };
    let seat = |z: f32, x: f32| { let (z1, x1) = (2.0 * z - 1.0, 2.0 * x - 1.0); let b = bump(x1) * bump(z1); v(x1 * 0.44, 0.76 + (0.10 + tuft(x, z)) * b, -0.72 + z1 * 0.33) };
    let rest = |t: f32, x: f32| { let x1 = 2.0 * x - 1.0; v(-x1 * 0.41, 0.86 + 0.375 * t, -1.14 + (0.10 + tuft(x, t)) * bump(x1) * bump(2.0 * t - 1.0) - 0.06 * t) };
    k.g.both(|g| {
        g.grid(nu, nv, seat, |_, _, _| soft(0.34, 0.045, 0.035));
        g.grid(nu, nv, rest, |_, _, _| soft(0.34, 0.045, 0.035));
    });
    if near {
        for i in 0..=8 {
            for j in 0..=6 {
                // Buttons where the seams of the diamonds meet.
                let (a, b) = (i as f32 / 8.0, j as f32 / 6.0);
                if (i + j) % 2 == 0 && i > 0 && i < 8 && j > 0 && j < 6 {
                    k.ball(seat(b, a) + Vec3::Y * 0.003, 0.0105, 6, GOLD);
                    k.ball(rest(b, a) + Vec3::Z * 0.003, 0.0105, 6, GOLD);
                }
            }
        }
        // Piping along the back and a sheepskin thrown over the edge.
        let e: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * 2.0 - 1.0; v(-a * 0.41, 1.238 - 0.02 * a.abs().powi(6), -1.195) }).collect();
        k.g.tube(&e, &[0.013], 7, GOLD);
        let wool = |t: f32, x: f32| {
            let e = 0.90 + 0.22 * noise3(v(x * 7.0, t * 6.0, 9.0));
            let c = v(0.235 + (x - 0.5) * 0.36 * e, 0.0, 0.0);
            // It folds over the back: in front it hangs down onto the seat.
            let q = t * 0.78;
            let p = if q < 0.10 { v(0.0, 1.02 + q * 2.4, -1.325) } else if q < 0.16 { let a = (q - 0.10) / 0.06 * PI; v(0.0, 1.265 + 0.035 * a.sin(), -1.265 - 0.060 * a.cos()) } else { v(0.0, 1.265 - (q - 0.16) * 0.62, -1.190 + 0.42 * (q - 0.16).powf(0.6)) };
            c + p + v(0.0, 0.010, 0.022) * (noise3(v(x * 34.0, t * 40.0, 2.0)) + 0.5 * noise3(v(x * 80.0, t * 90.0, 5.0))) * if q > 0.10 { 1.0 } else { -1.0 }
        };
        k.g.both(|g| g.grid(40, 18, wool, |t, x, _| { let h = noise3(v(x * 34.0, t * 40.0, 2.0)); Material { sheen: 1.0, ..Material::new(mix(0.34, 0.62, h), mix(0.27, 0.54, h), mix(0.19, 0.42, h), 0.95) } }));
    }
    if near {
        // The blanket hangs from the seat to the side and forward.
        let fold = |z: f32, x: f32| {
            let hang = smoothstep(0.55, 1.0, z);
            v(-0.40 + 0.46 * x, 0.912 - 0.33 * hang + 0.018 * noise3(v(x * 6.0, z * 6.0, 1.0)), -0.92 + 0.62 * z.min(0.80) - 0.03 * hang + 0.02 * (x * 13.0).sin() * hang)
        };
        k.g.both(|g| g.grid(26, 18, fold, |_, _, p| quilt(p)));
        // Fringe along the hanging edge.
        for i in 0..22 {
            let a = fold(1.0, i as f32 / 21.0);
            k.g.tube(&[a, a + v(0.004 * (i as f32 * 2.1).sin(), -0.022, 0.004), a + v(0.0, -0.046, 0.002)], &[0.0045, 0.004, 0.0025], 4, CREAM);
        }
        // A sack with a gathered neck.
        let c = v(0.16, 0.0, 0.18);
        k.g.grid(26, 12, |a, t| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let r = [0.0, 0.20, 0.27, 0.285, 0.28, 0.25, 0.20, 0.13, 0.065, 0.055, 0.10, 0.115, 0.0][(t * 12.0).round() as usize];
            let y = [0.0, 0.01, 0.08, 0.18, 0.28, 0.38, 0.47, 0.54, 0.585, 0.62, 0.68, 0.70, 0.66][(t * 12.0).round() as usize];
            c + v(a.cos() * r * (1.0 + 0.07 * (a * 5.0).sin()), 0.475 + y, a.sin() * r * (1.0 + 0.06 * (a * 4.0 + 1.0).cos()))
        }, |_, t, p| { let m = Paint::new(soft(0.20, 0.115, 0.055), soft(0.33, 0.205, 0.105), v(16.0, 16.0, 16.0)).at(p); if (0.70..0.80).contains(&t) { GOLD } else { m } });
        // Rope around the neck, a patch, and canes sticking out of the sack.
        for i in 0..3 {
            let y = 1.068 + 0.013 * i as f32;
            let p: Vec<Vec3> = (0..12).map(|j| { let a = j as f32 / 12.0 * TAU; c + v(a.cos() * 0.064, y - 0.0, a.sin() * 0.064) }).collect();
            crate::groomer::ring(&mut k.g, &p, 0.0085, 5, CREAM);
        }
        k.g.tube(&[c + v(0.02, 1.080, 0.066), c + v(0.05, 1.045, 0.120), c + v(0.045, 0.960, 0.200), c + v(0.06, 0.900, 0.245)], &[0.0085, 0.008, 0.008, 0.012], 5, CREAM);
        for (x, z, t, h) in [(0.02f32, -0.01f32, 0.3f32, 0.25f32), (-0.03, 0.02, 2.4, 0.21)] {
            let d = v(t.cos(), 0.0, t.sin());
            let o = c + v(x, 1.10, z);
            let p: Vec<Vec3> = (0..=14).map(|i| { let q = i as f32 / 14.0; if q < 0.55 { o + Vec3::Y * (h * q / 0.55) + d * 0.04 * q } else { let a = (q - 0.55) / 0.45 * PI * 1.05; o + d * (0.022 + 0.045 - 0.045 * a.cos()) + Vec3::Y * (h + 0.045 * a.sin()) } }).collect();
            k.g.tube_with(&p, |_, _| 0.0125, 7, |i, _| if i % 2 == 0 { Material::new(0.72, 0.68, 0.62, 0.25) } else { Material::new(0.52, 0.030, 0.022, 0.25) }, Some(&|_| CREAM));
        }
        for (c, h, a, b) in [(v(0.24, 0.55, -0.24), v(0.11, 0.075, 0.09), TEAL.a, GOLD), (v(-0.26, 0.545, -0.22), v(0.10, 0.07, 0.12), CREAM, TEAL.b), (v(-0.22, 0.60, 0.42), v(0.15, 0.125, 0.13), RED.a, GOLD), (v(-0.20, 0.56, 0.06), v(0.13, 0.09, 0.15), TEAL.b, CREAM), (v(-0.17, 0.80, 0.41), v(0.10, 0.075, 0.085), CREAM, RED.a), (v(0.12, 0.57, 0.72), v(0.17, 0.10, 0.12), GOLD, TEAL.a)] {
            k.g.at(turn(c, c.x * 3.0 + c.z));
            k.board(Vec3::ZERO, h, a);
            k.slat(Vec3::ZERO, v(0.018, h.y + 0.003, h.z + 0.003), b);
            k.slat(Vec3::ZERO, v(h.x + 0.003, h.y + 0.003, 0.018), b);
            for s in [-1.0f32, 1.0] {
                // A bow: a loop and a tail of ribbon.
                k.g.tube(&[v(0.0, h.y + 0.004, 0.0), v(s * 0.030, h.y + 0.046, 0.0), v(s * 0.066, h.y + 0.044, 0.004), v(s * 0.062, h.y + 0.014, 0.004), v(0.0, h.y + 0.006, 0.0)], &[0.006, 0.013, 0.015, 0.011, 0.005], 6, b);
                k.g.tube(&[v(0.0, h.y + 0.006, 0.0), v(s * 0.028, h.y + 0.010, 0.032), v(s * 0.050, h.y + 0.004, 0.062)], &[0.006, 0.011, 0.008], 4, b);
            }
        }
        k.g.home();
        k.pillow(v(0.0, 1.265, -1.27), 0.40, 0.045, 0.06, 6, 1);
    } else {
        k.slat(v(0.0, 0.64, 0.28), v(0.32, 0.17, 0.36), Material::new(0.26, 0.13, 0.06, 0.9));
    }
    // A lantern on a bent bracket in front, and the shafts.
    k.g.tube(&[v(0.40, 1.02, 1.22), v(0.40, 1.42, 1.24), v(0.38, 1.60, 1.33), v(0.34, 1.60, 1.46), v(0.34, 1.55, 1.48)], &[0.014], k.pick(6, 3), IRON);
    lantern(k, v(0.34, 1.33, 1.48), 0.62);
    if near {
        // A sun on the outside of the back, a strap of bells along the front, a second lantern.
        k.g.at(place(v(0.0, 0.80, -1.247), Quat::from_rotation_x(0.10)));
        sun(k, Vec3::ZERO, 0.095, 0.235, 11, GOLD);
        k.slat(v(0.0, -0.030, -0.002), v(0.27, 0.007, 0.006), GOLD);
        k.slat(v(0.0, -0.060, -0.002), v(0.17, 0.005, 0.006), GOLD);
        k.g.home();
        let strap: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 6.0 - 1.0; v(a * 0.40, 0.93 - 0.15 * (1.0 - a * a), 1.268 + 0.012 * (1.0 - a * a)) }).collect();
        k.g.tube(&strap, &[0.015], 6, Material::new(0.115, 0.048, 0.022, 0.5));
        for i in 1..12 {
            let c = strap[i] + v(0.0, -0.022, 0.020);
            k.ball(c, 0.023, 9, BRASS);
            k.slat(c - Vec3::Y * 0.014, v(0.004, 0.011, 0.020), DARK);
        }
        k.g.tube(&[v(-0.40, 1.02, 1.22), v(-0.40, 1.42, 1.24), v(-0.38, 1.60, 1.33), v(-0.34, 1.60, 1.46), v(-0.34, 1.55, 1.48)], &[0.014], 6, IRON);
        lantern(k, v(-0.34, 1.33, 1.48), 0.62);
        // Snow packed into the corners of the floor.
        for (x, z, r) in [(0.30f32, 1.02f32, 0.12f32), (-0.31, 0.98, 0.10), (0.33, 0.52, 0.07)] {
            k.mound(v(x, 0.47, z), r, r * 1.1, r * 0.35);
        }
        for i in 0..5 {
            k.ball(v(-0.30 + 0.12 * i as f32, 1.105 + 0.035 * (1.0 - (i as f32 / 2.0 - 1.0).powi(2)), 1.30), 0.026, 8, BRASS);
        }
    }
    std::mem::replace(k, Kit::new(0)).done(0.6, true)
}

/// The hall of the sawmill: log walls with a passage right through along Z, the saw and lamps
/// inside.
fn hall(mut k: Kit) -> MeshData {
    let near = k.near();
    let k = &mut k;
    let (hx, hz, top) = (5.0, 9.0, 8.0);
    let (tan, pass) = (0.64, 2.6);
    let roof = ridge_roof(k, top, tan, hx + 0.85, hz + 0.9, 0.40, (720, 250), 0);
    let gate = vec![Open { c: 0.0, half: pass, lo: -1.0, hi: 4.15 }, Open { c: 0.0, half: 0.55, lo: 5.35, hi: 6.55 }];
    let win: Vec<Open> = [-6.0, -2.0, 2.0, 6.0].map(|c| Open { c, half: 0.55, lo: 1.5, hi: 2.7 }).to_vec();
    walls(
        k,
        &[
            Wall { at: v(0.0, 0.0, -hz), yaw: 0.0, half: hx, gable: true, opens: gate.clone() },
            Wall { at: v(0.0, 0.0, hz), yaw: PI, half: hx, gable: true, opens: gate },
            Wall { at: v(-hx, 0.0, 0.0), yaw: FRAC_PI_2, half: hz, gable: false, opens: if near { win.clone() } else { vec![] } },
            Wall { at: v(hx, 0.0, 0.0), yaw: -FRAC_PI_2, half: hz, gable: false, opens: if near { win } else { vec![] } },
        ],
        15,
        &roof,
    );
    for s in [-1.0f32, 1.0] {
        for (i, z) in [-6.0, -2.0, 2.0, 6.0].into_iter().enumerate() {
            k.g.at(turn(v(s * hx, 2.10, z), -s * FRAC_PI_2));
            if near && i == 1 && s > 0.0 {
                k.window(0.50, 0.54, 3.0 + s + i as f32 * 4.0, Shutters::None, true);
            } else if !near {
                k.face(v(0.0, 0.0, -0.19), v(0.62, 0.66, 0.02), TRIM.seed(s));
                k.g.poly(&[v(0.50, -0.54, -0.22), v(-0.50, -0.54, -0.22), v(-0.50, 0.54, -0.22), v(0.50, 0.54, -0.22)], glow(Material::new(0.33, 0.165, 0.055, 0.5), 11.0));
            } else {
                // A plain window: light glass in a frame.
                k.g.poly(&[v(0.52, -0.56, -0.12), v(-0.52, -0.56, -0.12), v(-0.52, 0.56, -0.12), v(0.52, 0.56, -0.12)], glow(Material::new(0.33, 0.165, 0.055, 0.5), 11.0));
                for x in [-0.55, 0.0, 0.55] {
                    k.face(v(x, 0.0, -0.16), v(if x == 0.0 { 0.02 } else { 0.05 }, 0.62, 0.06), TRIM.seed(x + s));
                }
                for y in [-0.59, 0.10, 0.59] {
                    k.face(v(0.0, y, -0.16), v(0.60, if y == 0.10 { 0.018 } else { 0.05 }, 0.07), TRIM.seed(y + s));
                }
            }
        }
    }
    k.g.home();
    // Gates at both ends: a frame, open leaves, a window in the gable, a sign, lanterns.
    for (f, z) in [(0.0, -hz), (PI, hz)] {
        k.g.at(turn(v(0.0, 0.0, z), f));
        for s in [-1.0f32, 1.0] {
            k.slat(v(s * (pass + 0.02), 1.98, -0.02), v(0.13, 2.32, 0.24), BEAM.seed(s + z));
            // The leaf is pressed against the wall.
            let c = v(s * (pass + 1.22), 2.05, -0.30);
            let n = k.pick(6, 1);
            for i in 0..n {
                let w = 1.02 / n as f32;
                k.slat(c + v(-1.02 + w * (2 * i + 1) as f32, 0.0, 0.0), v(w * 0.96, 1.92, 0.030), RED.seed(i as f32 * 1.7 + s));
            }
            for y in [-1.45, 1.45] {
                k.face(c + v(0.0, y, -0.045), v(1.0, 0.10, 0.020), TRIM.seed(y));
            }
            k.stick(c + v(-s * 0.95, -1.35, -0.048), c + v(s * 0.95, 1.35, -0.048), Vec2::new(0.018, 0.09), Vec3::NEG_Z.cross(Vec3::X), TRIM.seed(s));
            k.sconce(v(s * (pass + 0.32), 4.42, -0.20));
        }
        k.slat(v(0.0, 4.30, -0.02), v(pass + 0.55, 0.16, 0.27), BEAM.seed(z));
        k.pillow(v(0.0, 4.455, -0.20), pass + 0.45, 0.12, 0.12, 7, 1);
        k.g.at(turn(v(0.0, 5.95, z), f));
        if near && f == 0.0 { k.window(0.50, 0.55, 5.0, Shutters::Red, true) } else { k.face(v(0.0, 0.0, -0.12), v(0.55, 0.60, 0.05), glow(Material::new(0.33, 0.165, 0.055, 0.5), 11.0)) }
        k.g.at(turn(v(0.0, 0.0, z), f));
        k.board(v(0.0, 4.88, -0.24), v(1.75, 0.27, 0.035), PLANK.seed(5.0));
        if near {
            for y in [-0.25, 0.25] {
                k.slat(v(0.0, 4.88 + y, -0.28), v(1.75, 0.020, 0.012), RED.seed(y));
            }
            for (what, x) in [(TIMBER, 0.92), (SAW, 0.0), (TIMBER, -0.92)] {
                drawing(k, what, v(x, 4.88, -0.283), 0.40, CREAM);
            }
            k.pillow(v(0.0, 5.145, -0.24), 1.76, 0.06, 0.08, 8, 1);
            // Snow blown up against the gateposts; the passage is clear.
            for s in [-1.0f32, 1.0] {
                k.mound(v(s * (pass + 1.3), -0.02, -0.75), 1.15, 0.65, 0.30);
            }
        }
    }
    k.g.home();
    // Inner cladding and platforms on both sides of the passage.
    for s in [-1.0f32, 1.0] {
        let n = k.pick(13, 2);
        for i in 0..n {
            let y = 4.55 * (i as f32 + 0.5) / n as f32;
            let h = 4.55 * 0.5 / n as f32;
            let x = s * (hx - 0.16);
            let m = k.pick(6, 1);
            for j in 0..m {
                let w = (hz - 0.1) / m as f32;
                let z = -hz + 0.1 + w * (2 * j + 1) as f32;
                // Overlapping boards: the lower edge sticks out and casts a shadow on the next one.
                let lap = x - s * k.pick(0.026, 0.0);
                let q = [v(lap, y - h, z - w), v(lap, y - h, z + w), v(x, y + h, z + w), v(x, y + h, z - w)];
                if near {
                    let e = [v(x, y - h, z - w), v(x, y - h, z + w), v(lap, y - h, z + w), v(lap, y - h, z - w)];
                    k.g.both(|g| g.poly(&if s > 0.0 { e } else { [e[1], e[0], e[3], e[2]] }, BEAM.seed(i as f32)));
                }
                let q = if s > 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
                k.g.both(|g| g.poly(&q, PLANK.seed(i as f32 * 1.7 + j as f32 * 5.0 + s)));
            }
        }
        let m = k.pick(8, 1);
        for j in 0..m {
            let w = (hz - 0.2) / m as f32;
            k.slat(v(s * (hx + pass + 0.1) * 0.5, 0.05, -hz + 0.2 + w * (2 * j + 1) as f32), v((hx - pass - 0.1) * 0.5, 0.11, w * 0.995), PLANK.seed(s * 5.0 + j as f32 * 1.7));
        }
        for e in [-1.0f32, 1.0] {
            // The wall on both sides of the passage from inside, and the gable above it.
            let z = e * (hz - 0.16);
            let quad = |k: &mut Kit, p: [Vec3; 4], seed: f32| { let p = if e > 0.0 { [p[1], p[0], p[3], p[2]] } else { p }; k.g.both(|g| g.poly(&p, PLANK.seed(seed))) };
            let (a, b) = if s > 0.0 { (pass, hx) } else { (-hx, -pass) };
            quad(k, [v(a, 0.0, z), v(b, 0.0, z), v(b, 4.6, z), v(a, 4.6, z)], s + e);
            let y = |x: f32| roof.y(x) - 0.08;
            let (a, b) = if s > 0.0 { (0.0, hx) } else { (-hx, 0.0) };
            quad(k, [v(a, 4.15, z), v(b, 4.15, z), v(b, y(b), z), v(a, y(a), z)], s * 2.0 + e);
        }
    }
    // Trusses: a tie beam above the passage, a king post, braces, a lamp under every other one.
    let trusses = k.pick(vec![-6.8, -3.4, 0.0, 3.4, 6.8], vec![-3.4, 3.4]);
    for (i, z) in trusses.into_iter().enumerate() {
        let y = 4.72;
        k.slat(v(0.0, y, z), v(hx - 0.1, 0.12, 0.10), BEAM.seed(z));
        k.slat(v(0.0, (y + top) * 0.5 - 0.15, z), v(0.09, (top - y) * 0.5 - 0.15, 0.09), BEAM.seed(z + 1.0));
        for s in [-1.0f32, 1.0] {
            k.stick(v(0.0, y + 0.3, z), v(s * 2.3, roof.y(2.3) - 0.16, z), Vec2::new(0.06, 0.07), Vec3::Z, BEAM.seed(z + s));
            k.stick(v(s * (hx - 0.12), 3.7, z), v(s * (hx - 1.05), y - 0.1, z), Vec2::new(0.06, 0.07), Vec3::Z, BEAM.seed(z - s));
        }
        if i % 2 == 0 || !near {
            for s in [-1.0f32, 1.0] {
                k.rod(v(s * 2.9, y, z), v(s * 2.9, y - 0.75, z), 0.010, 4, IRON);
                k.g.at(turn(v(s * 2.9, y - 0.95, z), 0.0));
                let n = k.pick(16, 5);
                k.g.lathe(&[Vec2::new(0.25, 0.074), Vec2::new(0.25, 0.082), Vec2::new(0.07, 0.21), Vec2::new(0.0, 0.22)], n, TEAL.b);
                k.g.lathe(&[Vec2::new(0.0, 0.074), Vec2::new(0.25, 0.074)], n, glow(Material::new(0.30, 0.19, 0.09, 0.6), 4.0));
                k.ball(v(0.0, 0.03, 0.0), 0.075, k.pick(10, 6), WARM);
                k.g.home();
            }
        }
    }
    if near {
        crate::works::mill(k, hx, hz, |x| roof.y(x));
    } else {
        // From afar the opening shows the saw, the logs and a stack.
        k.slat(v(-3.72, 0.72, 0.9), v(0.46, 0.36, 3.0), TEAL.a);
        k.slat(v(-3.84, 1.38, 2.7), v(0.22, 0.22, 1.5), bark_paint(8.0));
        k.slat(v(3.88, 0.60, 4.4), v(0.82, 0.48, 2.1), bark_paint(3.0));
        k.slat(v(3.80, 0.46, -3.9), v(0.58, 0.32, 1.75), CUT);
    }
    // Drifts along the side walls.
    for s in [-1.0f32, 1.0] {
        let n = k.pick(12, 5);
        let path: Vec<Vec3> = (0..=n).map(|i| v(s * (hx + 0.17), 0.0, -s * (-hz - 0.1 + (2.0 * hz + 0.2) * i as f32 / n as f32))).rev().map(|p| v(p.x, 0.0, p.z)).collect();
        k.drift(&path, |u| 0.45 * (1.0 - (2.0 * u - 1.0).abs().powi(8)) + 0.03, 1.1);
    }
    // The light of the lamps inside is baked: without it the passage would be black.
    let z: &[f32] = if near { &[-6.8, 0.0, 6.8] } else { &[-3.4, 3.4] };
    let gain = k.pick(1.0, 1.4) * 2.2 / 16.0;
    for q in &mut k.g.m.vertices {
        let p = Vec3::from(q.pos);
        if q.params[1] > 0 || p.x.abs() > hx - 0.05 || p.z.abs() > hz - 0.10 || p.y > roof.y(p.x) - 0.05 {
            continue;
        }
        let n = v(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32).normalize_or(Vec3::Y);
        let e: f32 = z.iter().flat_map(|&z| [v(-2.9, 3.80, z), v(2.9, 3.80, z)]).map(|l| { let d = l - p; (0.25 + 0.75 * n.dot(d.normalize()).max(0.0)) / (1.0 + 0.32 * d.length_squared()) }).sum();
        q.params[1] = unorm(e * gain);
    }
    let mut m = std::mem::replace(k, Kit::new(0)).done(1.8, true);
    // The sky shines into both openings and the windows, and the snow in the passage throws light
    // upwards: there is no deep shade inside.
    for q in m.vertices.iter_mut().filter(|q| q.pos[0].abs() < hx - 0.05 && q.pos[2].abs() < hz - 0.10 && q.pos[1] < roof.y(q.pos[0]) - 0.05) {
        q.params[3] = unorm(0.24 + 0.76 * q.params[3] as f32 / 255.0);
    }
    m
}
/// An open shed on posts with stacks of boards. The ridge runs along Z.
fn shed(mut k: Kit) -> MeshData {
    let near = k.near();
    let k = &mut k;
    let (hx, hz, top) = (2.75, 4.2, 4.2);
    let roof = ridge_roof(k, top, 0.50, hx + 0.65, hz + 0.6, 0.34, (800, 200), 18);
    for z in [-hz, 0.0, hz] {
        for s in [-1.0f32, 1.0] {
            let y = roof.y(hx) - 0.10;
            k.g.log(v(s * hx, -1.0, z), v(s * hx, y, z), 0.13, k.pick(9, 5), k.pick(3, 1), LOG.seed(s + z), CUT, false);
            if near {
                for e in [-1.0f32, 1.0] {
                    if (z + e * 0.8).abs() < hz {
                        k.beam(v(s * hx, y - 0.75, z), v(s * hx, y - 0.04, z + e * 0.70), Vec2::new(0.045, 0.055), Vec3::X, BEAM.seed(z + e));
                    }
                }
                k.beam(v(s * hx, y - 0.70, z), v(s * (hx - 0.72), y + 0.02, z), Vec2::new(0.045, 0.055), Vec3::Z, BEAM.seed(z + s));
                k.mound(v(s * (hx + 0.12), -0.02, z), 0.42, 0.45, 0.13);
            }
        }
        k.board(v(0.0, roof.y(hx) - 0.02, z), v(hx + 0.12, 0.10, 0.08), BEAM.seed(z + 2.0));
        k.slat(v(0.0, (roof.y(hx) + top) * 0.5 - 0.15, z), v(0.07, (top - roof.y(hx)) * 0.5 - 0.15, 0.07), BEAM.seed(z + 3.0));
        for s in [-1.0f32, 1.0] {
            k.stick(v(0.0, top - 0.32, z), v(s * (hx - 0.05), roof.y(hx) + 0.02, z), Vec2::new(0.05, 0.07), Vec3::Z, BEAM.seed(z + s * 4.0));
        }
    }
    for s in [-1.0f32, 1.0] {
        k.board(v(s * hx, roof.y(hx) - 0.02, 0.0), v(0.08, 0.10, hz + 0.45), BEAM.seed(s * 6.0));
    }
    // Stacks of boards on spacers.
    for (x, z, rows, wide, long) in [(-1.55, -1.7, 9, 4, 2.0), (-1.5, 2.3, 6, 4, 1.6), (1.6, 0.6, 11, 4, 2.4)] {
        if !near {
            let h = rows as f32 * 0.0475;
            k.slat(v(x, 0.12 + h, z), v(wide as f32 * 0.13, h, long), CUT.seed(x));
            continue;
        }
        for i in [-0.75f32, 0.0, 0.75] {
            k.slat(v(x, 0.07, z + i * long), v(wide as f32 * 0.13 + 0.04, 0.07, 0.07), BEAM.seed(i));
        }
        for j in 0..rows {
            for i in 0..wide {
                let h = hash1((i * 7 + j * 31) as f32 + x);
                if j + 1 == rows && h > 0.6 {
                    continue;
                }
                k.slat(v(x + (i as f32 - (wide as f32 - 1.0) * 0.5) * 0.262, 0.185 + 0.095 * j as f32, z + 0.10 * (h - 0.5)), v(0.124, 0.030, long * (0.96 + 0.04 * h)), Paint::new(PLANK.b, CUT.b, v(5.0, 5.0, 1.5)).seed(h * 13.0));
            }
        }
        for i in [-0.6f32, 0.6] {
            for j in 0..rows - 1 {
                k.slat(v(x, 0.2325 + 0.095 * j as f32, z + i * long), v(wide as f32 * 0.13, 0.0155, 0.022), PLANK.seed(j as f32));
            }
        }
    }
    if near {
        // A lantern under the ridge, a trestle, snow the wind has carried under the edge.
        k.rod(v(0.0, top - 1.15, 0.0), v(0.0, top - 1.50, 0.0), 0.010, 4, IRON);
        for z in [-0.35f32, 0.35] {
            for s in [-1.0f32, 1.0] {
                k.stick(v(0.55 + s * 0.30, 0.0, -2.9 + z), v(0.55 - s * 0.22, 0.86, -2.9 + z), Vec2::new(0.035, 0.035), Vec3::Z, BEAM.seed(s + z));
            }
        }
        k.g.log(v(0.55, 0.72, -3.7), v(0.55, 0.72, -2.0), 0.12, 9, 2, bark_paint(2.0), CUT, true);
        k.mound(v(0.7, -0.02, -2.1), 0.45, 0.35, 0.14);
    }
    lantern(k, v(0.0, top - 1.80, 0.0), 0.85);
    k.g.home();
    for s in [-1.0f32, 1.0] {
        let n = k.pick(14, 4);
        let path: Vec<Vec3> = (0..=n).map(|i| v(s * (hx + 0.55), 0.0, -s * (hz + 0.5) * (1.0 - 2.0 * i as f32 / n as f32))).collect();
        k.drift(&path, |u| 0.26 * (1.0 - (2.0 * u - 1.0).abs().powi(6)), 0.8);
        if near {
            // The far side of the drift, sloping into the shed.
            let path: Vec<Vec3> = path.iter().rev().copied().collect();
            k.drift(&path, |u| 0.26 * (1.0 - (2.0 * u - 1.0).abs().powi(6)), 0.5);
        }
    }
    std::mem::replace(k, Kit::new(0)).done(1.2, true)
}

/// A log along X: grooved bark, cuts with rings. The stack and the rolling log share this look.
fn trunk(k: &mut Kit, c: Vec3, half: f32, r: f32, seed: f32, sides: usize, segs: usize) {
    let bark = bark_paint(seed);
    let skin = |x: f32, a: f32| {
        let a = if a >= 1.0 { 0.0 } else { a } * TAU;
        let q = r * (1.0 - 0.05 * x / half) * (0.985 + 0.10 * (noise3(v(x * 1.7 + seed * 9.0, a.cos() * 4.0, a.sin() * 4.0)) - 0.5) + 0.022 * (a * 9.0 + x * 0.6 + seed).sin());
        c + v(x, a.cos() * q, a.sin() * q)
    };
    let near = k.near();
    k.g.grid(sides, segs, |a, t| skin(half * (2.0 * t - 1.0), a), |_, _, p| {
        let m = bark.at(p);
        // Light bald patches where the bark has come off.
        let bare = if near { smoothstep(0.66, 0.74, noise3((p - c) * v(1.4, 4.0, 4.0) + seed * 5.0)) } else { 0.0 };
        lerp(&m, &Material::new(0.36, 0.215, 0.115, 0.75), bare)
    });
    for e in [-1.0f32, 1.0] {
        let m = c + Vec3::X * e * half;
        let tone = 0.75 + 0.35 * hash1(seed + e);
        k.g.grid(sides, k.pick(4, 1), |a, t| { let q = skin(e * half, if e > 0.0 { a } else { 1.0 - a }); m.lerp(q, 1.0 - t) }, |_, t, p| {
            let mut w = CUT.seed(seed).at(p * 2.0);
            w.albedo *= tone * if t <= 0.0 { 0.40 } else { 0.75 + 0.45 * hash1((t * 4.0).round() * 3.3 + seed) };
            w
        });
    }
}
fn log_stack(mut k: Kit) -> MeshData {
    let near = k.near();
    let r = 0.28;
    let (sides, segs) = k.pick((12, 5), (6, 1));
    let rows = [5, 4, 3, 2];
    let spot = |j: usize, i: usize| v(0.12 * (hash1((j * 9 + i) as f32) - 0.5), r + 0.02 + j as f32 * r * 1.74, (i as f32 - (rows[j] as f32 - 1.0) * 0.5) * r * 2.04);
    for (j, &n) in rows.iter().enumerate() {
        for i in 0..n {
            let c = spot(j, i);
            let h = hash1((j * 9 + i) as f32 + 0.4);
            trunk(&mut k, c, 2.42 + 0.10 * h, r * (0.96 + 0.05 * h), h * 20.0 + j as f32, sides, segs);
            // Snow on the shoulders of the logs, thicker on the top ones.
            let open = i == 0 || i + 1 == n;
            if j + 1 == rows.len() || open {
                let s: f32 = if j + 1 == rows.len() { 0.0 } else if i == 0 { -0.55 } else { 0.55 };
                let y = r * 0.86 - 0.10 * s.abs();
                k.cornice(c + v(-2.35, y, s * r * 0.6), c + v(2.35, y, s * r * 0.6), if s == 0.0 { 0.20 } else { 0.10 }, if s == 0.0 { 0.17 } else { 0.10 }, 14);
            }
        }
    }
    // Stakes hold the stack, with a rope tightened over it.
    for x in [-1.75f32, 1.75] {
        for s in [-1.0f32, 1.0] {
            let z = s * (5.0 * r * 1.02 + 0.09);
            k.g.log(v(x, -0.9, z), v(x, 1.02, z + s * 0.10), 0.065, k.pick(8, 4), 1, BEAM.seed(x + s), CUT, false);
            k.hat(v(x, 1.01, z + s * 0.10), 0.072, 0.085);
        }
        if near {
            let q = r + 0.022;
            let mut path = vec![v(x, 0.06, -5.0 * r * 1.02 - 0.03)];
            for j in 0..4 {
                path.push(spot(j, 0) * v(0.0, 1.0, 1.0) + v(x, 0.12, -q * 0.94));
            }
            path.push(spot(3, 0) * v(0.0, 1.0, 1.0) + v(x, q, 0.0));
            path.push(spot(3, 1) * v(0.0, 1.0, 1.0) + v(x, q, 0.0));
            for j in (0..4).rev() {
                path.push(spot(j, rows[j] - 1) * v(0.0, 1.0, 1.0) + v(x, 0.12, q * 0.94));
            }
            path.push(v(x, 0.06, 5.0 * r * 1.02 + 0.03));
            k.g.tube(&path, &[0.018], 5, Material::new(0.34, 0.23, 0.12, 0.9));
        }
    }
    for s in [-1.0f32, 1.0] {
        let n = k.pick(14, 4);
        let path: Vec<Vec3> = (0..=n).map(|i| v(s * (-2.6 + 5.2 * i as f32 / n as f32), 0.0, s * -1.44)).collect();
        k.drift(&path, |u| 0.24 * (1.0 - (2.0 * u - 1.0).abs().powi(6)), 0.7);
    }
    k.done(0.8, true)
}
/// The origin is on the axis of the log: it rolls around X.
fn rolling_log(mut k: Kit) -> MeshData {
    let r = 0.28;
    let (sides, segs) = k.pick((22, 26), (8, 3));
    trunk(&mut k, Vec3::ZERO, 2.5, r, 4.0, sides, segs);
    // Sawn-off branches all around: they show that it is turning.
    for i in 0..k.pick(9, 3) {
        let h = hash1(i as f32 * 2.3 + 0.1);
        let a = i as f32 * 2.4;
        let c = v(-2.1 + 4.2 * (i as f32 + 0.5) / k.pick(9.0, 3.0), 0.0, 0.0);
        let d = v(0.25, a.cos(), a.sin()).normalize();
        let (p, q) = (c + d * r * 0.85, c + d * (r + 0.06 + 0.10 * h));
        k.drum(p, q, 0.040 + 0.015 * h, k.pick(8, 4), bark_paint(h * 9.0));
        k.fan(q, d, 0.040 + 0.015 * h, k.pick(8, 4), h);
    }
    // Snow stuck on in patches.
    let f = |p: Vec3| {
        let q = v(0.0, p.y, p.z).length();
        let n = noise3(p * v(1.5, 2.6, 2.6) + 13.0);
        smax(q - r * 0.96 - 0.075 * smoothstep(0.52, 0.72, n) + 0.022, p.x.abs() - 2.46, 0.05) * 0.7
    };
    let (cell, t) = k.pick((0.05, 1500), (0.10, 160));
    k.g.solid(&f, v(-2.55, -0.42, -0.42), v(2.55, 0.42, 0.42), cell, t, false, |_, _| SNOW);
    k.done(0.4, false)
}

/// A block of ice: chipped facets, blue inside, snow on top.
fn ice_block(mut k: Kit) -> MeshData {
    let near = k.near();
    let lay = v(0.18, 1.0, -0.12).normalize();
    let crags = [Crag::new(v(0.0, 0.0, 0.0), 0.66, 1.42, lay, 4.0), Crag::new(v(0.52, 0.0, 0.30), 0.42, 0.92, lay, 19.0), Crag::new(v(-0.50, 0.0, -0.28), 0.40, 0.72, lay, 33.0), Crag::new(v(0.10, 0.0, -0.62), 0.30, 0.42, lay, 47.0)];
    let body = |p: Vec3, round: f32| crags.iter().fold(9.0, |d: f32, c| smin(d, c.dist(p, round), 0.02 + round * 0.6));
    let shape = |p: Vec3| {
        let w = noise3(p * v(3.2, 1.3, 3.2) + 2.0);
        // Conchoidal chips: soft dents with crisp edges between them.
        let dent = (w * 5.0).fract();
        (body(p, 0.0) + 0.020 * (dent - 0.5) - 0.03 * (noise3(p * 1.9) - 0.5)) * 0.72
    };
    let (lo, hi) = (v(-1.15, -0.30, -1.15), v(1.25, 1.75, 1.10));
    let (cell, a, b) = k.pick((0.036, 2600, 800), (0.080, 260, 150));
    let raw = simplify(&polygonize(&shape, lo, hi, cell, true), a);
    k.g.facets(&raw, 0.86, |p, n| {
        // The mass is bluer near the bottom and on facets turned away from the sky; lighter on the
        // chips, with whitish cracks.
        let deep = (0.75 - 0.55 * p.y / 1.4 - 0.25 * n.y + 0.5 * (noise3(p * 2.2 + 8.0) - 0.5)).clamp(0.0, 1.0);
        let mut c = v(0.30, 0.60, 0.80).lerp(v(0.030, 0.200, 0.390), deep);
        let crack = 1.0 - ((noise3(p * v(2.6, 1.5, 2.6) + 17.0) - 0.5).abs() * 22.0).min(1.0);
        c = c.lerp(v(0.62, 0.82, 0.92), 0.50 * crack);
        let m = Material { albedo: c, roughness: 0.15, snow: 0.0, emissive: 0.0, sheen: 0.0, sss: 0.95 };
        lerp(&m, &SNOW, smoothstep(0.80, 0.98, n.y) * 0.7)
    });
    let snow = |p: Vec3| {
        let up = 0.05 + 0.09 * noise3(p * v(2.6, 0.5, 2.6) + 40.0);
        let cap = body(p - Vec3::Y * up, 0.10) + 0.055 + 0.05 * (noise3(p * v(3.4, 1.0, 3.4)) - 0.5);
        let d = body(v(p.x, p.y.max(0.04), p.z), 0.12).max(0.0);
        let mound = p.y - (0.17 * (0.5 + 0.9 * noise3(v(p.x * 1.9, 1.0, p.z * 1.9))) * (-7.0 * d).exp() - 0.035);
        smin(cap, mound.max(d - 0.42), 0.07).max(-p.y - 0.08) * 0.70
    };
    k.g.solid(&snow, v(-1.5, -0.3, -1.5), v(1.6, 1.75, 1.5), cell * 1.2, b, false, |_, _| SNOW);
    if near {
        // Fragments around it.
        for i in 0..9 {
            let h = hash1(i as f32 * 1.7 + 0.2);
            let a = i as f32 / 9.0 * TAU + h;
            let c = v(a.cos(), 0.0, a.sin()) * (1.05 + 0.35 * h);
            k.g.at(place(c + Vec3::Y * 0.05, Quat::from_euler(glam::EulerRot::XYZ, h * 5.0, a, h * 3.0)));
            let s = 0.05 + 0.10 * hash1(h * 7.0);
            k.g.block(Vec3::ZERO, v(s, s * 0.7, s * 1.2), s * 0.25, Material { albedo: v(0.16, 0.42, 0.62), roughness: 0.15, ..ICE });
        }
        k.g.home();
    }
    k.done(0.8, true)
}

/// A checkpoint fire: a stone pedestal, an iron basket of embers, a marker pole with a ribbon.
fn beacon(mut k: Kit) -> MeshData {
    let near = k.near();
    let rows = k.pick(4, 2);
    let k = &mut k;
    for j in 0..rows {
        let t = j as f32 / rows as f32;
        let (r, y) = (mix(0.50, 0.33, t), 0.06 + 0.62 * t);
        let n = k.pick(9 - j as usize, 6);
        for i in 0..n {
            let h = hash1((i + j as usize * 11) as f32 * 1.3);
            let a = (i as f32 + 0.5 * (j % 2) as f32) / n as f32 * TAU;
            k.g.at(turn(v(a.sin() * r, y, a.cos() * r), a));
            pebble(k, Vec3::ZERO, v(PI * r / n as f32 * 1.28, k.pick(0.115, 0.20) * (0.9 + 0.3 * h), 0.17), h * 40.0 + j as f32, STONE);
        }
    }
    k.g.home();
    k.g.at(turn(v(0.0, 0.0, 0.0), 0.0));
    let n = k.pick(12, 6);
    k.g.lathe(&[Vec2::new(0.36, 0.40), Vec2::new(0.34, 0.68), Vec2::new(0.0, 0.70)], n, STONE.seed(5.0));
    // The basket: hoops and bars bent outwards.
    let iron = Material::new(0.060, 0.050, 0.046, 0.5);
    k.g.lathe(&[Vec2::new(0.0, 0.70), Vec2::new(0.10, 0.70), Vec2::new(0.10, 0.76), Vec2::new(0.27, 0.80), Vec2::new(0.26, 0.82), Vec2::new(0.0, 0.80)], n, iron);
    for (r, y) in [(0.285, 0.83), (0.325, 0.97), (0.355, 1.10)] {
        k.g.tube(&loop_path(k.pick(16, 7), |t| v((t * TAU).cos() * r, y, (t * TAU).sin() * r)), &[0.014], k.pick(5, 3), iron);
    }
    for i in 0..k.pick(12, 5) {
        let a = i as f32 / k.pick(12.0, 5.0) * TAU;
        let d = v(a.cos(), 0.0, a.sin());
        k.g.tube(&[d * 0.27 + Vec3::Y * 0.80, d * 0.33 + Vec3::Y * 0.98, d * 0.36 + Vec3::Y * 1.12, d * 0.42 + Vec3::Y * 1.20], &[0.013, 0.013, 0.013, 0.005], k.pick(5, 3), iron);
    }
    // A mound of embers and charred logs: fx draws the flame.
    let char = Paint::new(Material::new(0.012, 0.010, 0.010, 0.85), Material::new(0.060, 0.045, 0.038, 0.85), v(12.0, 12.0, 12.0));
    for i in 0..k.pick(34, 8) {
        let h = hash1(i as f32 + 0.3);
        let (q, a) = ((i as f32 / k.pick(34.0, 8.0)).sqrt() * 0.27, i as f32 * 2.4);
        let c = v(a.cos() * q, 1.00 - 0.9 * q * q + 0.03 * h, a.sin() * q);
        let s = k.pick(0.045, 0.085) * (0.8 + 0.5 * h);
        k.g.at(turn(c, h * 6.0));
        let hot = glow(Material::new(0.46, 0.115, 0.018, 0.9), 7.0 + 9.0 * hash1(h * 5.0));
        k.g.block(Vec3::ZERO, v(s, s * 0.7, s * 0.8), if near { s * 0.25 } else { 0.0 }, if hash1(h * 3.0) < 0.72 { hot.into() } else { char.seed(h) });
    }
    k.g.home();
    for i in 0..k.pick(5, 3) {
        let a = i as f32 / k.pick(5.0, 3.0) * TAU + 0.5;
        let (p, q) = (v(a.cos() * 0.24, 0.93, a.sin() * 0.24), v(-a.cos() * 0.07, 1.30 + 0.05 * hash1(a), -a.sin() * 0.07 + 0.02));
        k.g.tube(&[p, p.lerp(q, 0.5), q], &[0.045, 0.042, 0.030], k.pick(7, 4), char.seed(a));
    }
    // The marker pole with ribbons and a carved sun.
    let x = 0.86;
    k.g.log(v(x, -0.8, 0.12), v(x, 2.05, 0.12), 0.062, k.pick(9, 5), k.pick(4, 1), LOG.seed(7.0), CUT, false);
    k.hat(v(x, 2.04, 0.12), 0.072, 0.095);
    k.board(v(x, 1.62, 0.045), v(0.25, 0.20, 0.022), PLANK.seed(3.0));
    k.board(v(x, 1.62, 0.195), v(0.25, 0.20, 0.022), PLANK.seed(4.0));
    for (f, z) in [(0.0, 0.021), (PI, 0.219)] {
        k.g.at(turn(v(x, 1.51, z), f));
        sun(k, Vec3::ZERO, 0.075, 0.23, 9, GOLD);
    }
    k.g.home();
    k.pillow(v(x, 1.825, 0.12), 0.26, 0.10, 0.075, 4, 2);
    if near {
        for (s, long) in [(-1.0f32, 0.52), (1.0, 0.40)] {
            k.g.both(|g| g.grid(6, 1, |t, w| { let w = w - 0.5; v(x + s * (0.06 + 0.10 * t) + 0.02 * (t * 9.0).sin() + w * 0.055, 1.36 - long * t, 0.03 + w * 0.02) }, |_, _, _| Material { sheen: 0.5, ..Material::new(0.42, 0.045, 0.030, 0.8) }));
        }
        k.rod(v(x, 1.30, 0.12), v(x, 1.40, 0.12), 0.072, 9, Material::new(0.42, 0.045, 0.030, 0.8));
        for (i, (px, pz, l)) in [(-0.72f32, 0.42f32, 0.36f32), (-0.80, 0.34, 0.33), (-0.76, 0.38, 0.30)].into_iter().enumerate() {
            let y = 0.07 + if i == 2 { 0.11 } else { 0.0 };
            k.g.log(v(px - l, y, pz - 0.1 * i as f32), v(px + l * 0.3, y, pz + 0.12), 0.062, 8, 1, bark_paint(i as f32), CUT.seed(i as f32), true);
        }
    }
    k.mound(v(x, -0.02, 0.12), 0.36, 0.34, 0.12);
    let m = k.pick(26, 9);
    let ring: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; v(0.60 * a.cos(), 0.0, 0.60 * a.sin()) }).collect();
    k.drift(&ring, |_| 0.13, 0.55);
    std::mem::replace(k, Kit::new(0)).done(0.6, true)
}

/// The den: boulders and an uprooted stump over a black opening. The entrance faces −Z, 1.7 × 1.35
/// m.
fn den(mut k: Kit) -> MeshData {
    let near = k.near();
    let lay = v(0.10, 1.0, 0.16).normalize();
    let c = |x: f32, z: f32, r: f32, h: f32, s: f32| Crag::new(v(x, 0.0, z), r, h, lay, s);
    let crags = [
        c(-1.55, -0.60, 0.95, 1.55, 3.0), c(1.60, -0.55, 0.98, 1.75, 21.0), c(0.05, 0.75, 1.55, 2.25, 38.0), c(-1.75, 1.10, 1.05, 1.35, 55.0),
        c(1.85, 1.05, 1.00, 1.25, 72.0), c(-2.55, 0.10, 0.62, 0.72, 90.0), c(2.65, -0.10, 0.58, 0.80, 107.0), c(0.0, 2.05, 1.20, 1.10, 124.0),
    ];
    // A stone lintel above the entrance.
    let lintel = |p: Vec3| rbox(Quat::from_rotation_z(0.07) * (p - v(0.0, 1.74, -0.55)), v(1.45, 0.34, 0.72), 0.14);
    let hole = |p: Vec3| {
        let t = smoothstep(-1.7, 1.2, p.z);
        let q = v(p.x / mix(0.90, 0.74, t), (p.y - 0.42) / mix(0.98, 0.72, t), (p.z + 0.35).max(0.0) / 1.7);
        (q.length() - 1.0) * 0.72
    };
    let body = |p: Vec3, round: f32| crags.iter().fold(lintel(p), |d: f32, c| smin(d, c.dist(p, round), 0.05 + round));
    let shape = |p: Vec3| {
        let f = p.dot(lay) * 3.2 + 0.5 * noise3(p * 1.1);
        let ledge = hash1(f.floor() * 3.7) - 0.5;
        let crack = (1.0 - ((noise3(v(p.x * 1.5, p.y * 0.5, p.z * 1.5) + 4.0) - 0.5).abs() * 10.0).min(1.0)).powi(2);
        let d = body(p, 0.0) + 0.05 * ledge + 0.06 * crack - 0.09 * (fbm3(p * 2.3) - 0.5);
        smax(d, -hole(p) - 0.05 * (noise3(p * 3.0) - 0.5), 0.10) * 0.62
    };
    let grit = Paint::new(Material::new(0.080, 0.074, 0.080, 0.9), Material::new(0.225, 0.200, 0.190, 0.9), v(2.6, 5.0, 2.6));
    let (lo, hi) = (v(-3.5, -0.4, -2.0), v(3.5, 2.75, 3.5));
    let (cell, a, b) = k.pick((0.078, 4600, 1900), (0.15, 620, 330));
    let raw = simplify(&polygonize(&shape, lo, hi, cell, true), a);
    k.g.facets(&raw, 0.80, |p, n| {
        let mut m = grit.at(p);
        m.albedo *= 0.75 + 0.45 * hash1((p.dot(lay) * 3.2 + 0.5 * noise3(p * 1.1)).floor() * 5.1);
        // Lichen outside, earth and darkness inside.
        m.albedo = m.albedo.lerp(v(0.17, 0.150, 0.070), 0.45 * smoothstep(0.60, 0.80, noise3(p * 2.3 + 30.0)));
        let inside = smoothstep(0.10, -0.12, hole(p) - 0.05) * smoothstep(-1.25, -0.35, p.z);
        m.albedo = m.albedo.lerp(v(0.020, 0.014, 0.010), 0.93 * inside);
        lerp(&m, &SNOW, smoothstep(0.62, 0.95, n.y + 0.4 * (noise3(p * 5.0) - 0.5)) * 0.85 * (1.0 - inside))
    });
    let snow = |p: Vec3| {
        let up = 0.13 + 0.16 * noise3(p * v(1.3, 0.4, 1.3) + 40.0);
        let cap = body(p - Vec3::Y * up, 0.16) + 0.075 + 0.10 * (noise3(p * v(1.8, 0.7, 1.8)) - 0.5);
        let d = body(v(p.x, p.y.max(0.04), p.z), 0.16).max(0.0);
        let mound = p.y - (0.34 * (0.5 + 0.9 * noise3(v(p.x, 1.0, p.z))) * (-3.2 * d).exp() - 0.04);
        let s = smin(cap, mound.max(d - 0.75), 0.12).max(-p.y - 0.10);
        // The entrance and the path in front of it are clear.
        let path = v(p.x / 1.0, (p.y - 0.35) / 1.15, 1.0).truncate().length() - 1.0;
        smax(smax(s, -(path.max(p.z - 0.9)) * 0.8, 0.22), 0.20 - hole(p), 0.10) * 0.66
    };
    k.g.solid(&snow, lo - v(0.5, 0.0, 0.5), hi + v(0.5, 0.6, 0.5), cell * 1.15, b, false, |_, _| SNOW);
    // The stump and its roots hugging the stones.
    let root = Paint::new(Material::new(0.055, 0.032, 0.020, 0.9), Material::new(0.175, 0.105, 0.062, 0.9), v(8.0, 8.0, 8.0));
    let s0 = v(0.25, 2.55, 0.05);
    k.g.tube(&[s0 - v(0.0, 0.55, 0.0), s0, s0 + v(0.06, 0.35, 0.05), s0 + v(0.16, 0.72, 0.10)], &[0.52, 0.36, 0.29, 0.26], k.pick(12, 6), root);
    if near {
        // A ragged break: splinters stick out along the edge, snow inside.
        for i in 0..13 {
            let (a, h) = (i as f32 / 13.0 * TAU, hash1(i as f32 * 1.9 + 0.3));
            let c = s0 + v(0.16 + 0.215 * a.cos(), 0.68, 0.10 + 0.215 * a.sin());
            k.g.tube(&[c, c + v(0.01 * a.cos(), 0.12 + 0.16 * h, 0.01 * a.sin()), c + v(0.03 * a.cos(), 0.20 + 0.36 * h, 0.03 * a.sin())], &[0.066, 0.046, 0.004], 4, if h > 0.6 { Paint::from(Material::new(0.30, 0.18, 0.10, 0.85)) } else { root.seed(h) });
        }
    }
    k.hat(s0 + v(0.16, 0.70, 0.10), 0.215, 0.16);
    let roots: [&[(f32, f32, f32)]; 9] = [
        &[(0.0, 2.45, -0.15), (-0.42, 2.28, -0.95), (-0.80, 1.85, -1.34), (-0.98, 1.10, -1.42), (-1.12, 0.35, -1.52), (-1.30, -0.10, -1.62)],
        &[(0.35, 2.40, -0.20), (0.62, 2.22, -1.00), (0.86, 1.70, -1.38), (1.02, 0.95, -1.46), (1.22, 0.20, -1.58), (1.36, -0.12, -1.70)],
        &[(0.15, 2.38, -0.25), (0.10, 2.18, -1.05), (0.16, 1.80, -1.34), (0.05, 1.42, -1.30), (0.12, 1.18, -1.24)],
        &[(0.30, 2.36, -0.20), (0.42, 2.10, -1.12), (0.46, 1.66, -1.36), (0.40, 1.25, -1.28)],
        &[(-0.10, 2.36, -0.15), (-0.34, 2.12, -1.10), (-0.38, 1.70, -1.38), (-0.44, 1.36, -1.30), (-0.36, 1.10, -1.22)],
        &[(-0.05, 2.45, 0.10), (-0.95, 2.05, 0.10), (-1.75, 1.55, -0.20), (-2.35, 0.85, -0.45), (-2.75, 0.10, -0.62)],
        &[(0.55, 2.45, 0.15), (1.35, 2.02, 0.10), (2.05, 1.50, -0.05), (2.60, 0.80, -0.45), (2.95, 0.05, -0.70)],
        &[(0.30, 2.40, 0.35), (0.65, 2.20, 1.20), (0.95, 1.40, 2.10), (1.25, 0.20, 2.80)],
        &[(0.05, 2.40, 0.35), (-0.45, 2.22, 1.15), (-0.95, 1.35, 2.05), (-1.45, 0.10, 2.65)],
    ];
    for (i, r) in roots.iter().enumerate().take(k.pick(9, 7)) {
        // A smoothed path: a root bends rather than breaks.
        let p: Vec<Vec3> = r.iter().map(|&(x, y, z)| v(x, y, z)).collect();
        let m = k.pick(4, 1);
        let l = p.len();
        let path: Vec<Vec3> = (0..=(l - 1) * m).map(|q| {
            let (j, u) = ((q / m).min(l - 2), if q == (l - 1) * m { 1.0 } else { (q % m) as f32 / m as f32 });
            let g = |o: isize| p[(j as isize + o).clamp(0, l as isize - 1) as usize];
            let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
            0.5 * (2.0 * b + (c - a) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u + (3.0 * b - a - 3.0 * c + d) * u * u * u) + (v(noise3(v(q as f32 * 0.7, i as f32, 0.0)), 0.5, noise3(v(q as f32 * 0.7, i as f32, 9.0))) - 0.5) * 0.10
        }).collect();
        let thick = [0.15, 0.16, 0.075, 0.060, 0.080, 0.13, 0.13, 0.12, 0.12][i];
        let n = path.len() - 1;
        let rr: Vec<f32> = (0..=n).map(|q| thick * (1.0 - 0.72 * q as f32 / n as f32) * (0.85 + 0.3 * hash1(q as f32 + i as f32 * 7.0))).collect();
        k.g.tube(&path, &rr, k.pick(8, 4), root.seed(i as f32));
        if near {
            // Rootlets.
            for q in (2..n).step_by(3) {
                let h = hash1(q as f32 * 1.3 + i as f32);
                let d = v(h - 0.5, -0.75, -0.55).normalize() * (0.18 + 0.22 * h);
                k.g.tube(&[path[q], path[q] + d * 0.55 + Vec3::X * 0.04 * (h - 0.5), path[q] + d], &[rr[q] * 0.35, rr[q] * 0.2, 0.004], 4, root.seed(h));
            }
        }
    }
    if near {
        // Old branches and signs of life by the threshold.
        for i in 0..14 {
            let h = hash1(i as f32 * 2.1 + 0.7);
            let a = v(-0.8 + 1.6 * h, 0.02 + 0.05 * hash1(h * 3.0), -1.55 + 0.9 * hash1(h * 9.0));
            let d = v(hash1(h * 5.0) - 0.5, 0.05, hash1(h * 6.0) - 0.5).normalize() * 0.42;
            k.g.tube(&[a - d * 0.5, a, a + d * 0.5], &[0.012, 0.016, 0.004], 4, root.seed(h));
        }
        k.icicles(v(-0.85, 1.42, -1.27), v(0.85, 1.50, -1.27), 14, 0.36);
    }
    k.done(1.4, true)
}

/// A snow gun: a turbine on a swivelling fork and a sled, blowing towards −Z.
fn snowgun(mut k: Kit) -> MeshData {
    let near = k.near();
    let k = &mut k;
    let teal = Paint::new(Material::new(0.030, 0.150, 0.155, 0.35), Material::new(0.040, 0.180, 0.180, 0.35), v(3.0, 3.0, 3.0));
    let dark = Material::new(0.045, 0.045, 0.050, 0.45);
    let zinc = Material::new(0.300, 0.305, 0.315, 0.32);
    let p2 = |q: &[(f32, f32)]| q.iter().map(|&(r, y)| Vec2::new(r, y)).collect::<Vec<_>>();
    // The sled base and the post.
    for s in [-1.0f32, 1.0] {
        k.g.tube(&[v(s * 0.52, 0.10, 0.78), v(s * 0.52, 0.06, 0.60), v(s * 0.52, 0.06, -0.60), v(s * 0.52, 0.13, -0.84), v(s * 0.52, 0.28, -0.95)], &[0.045], k.pick(10, 4), dark);
        for z in [-0.45f32, 0.45] {
            k.beam(v(s * 0.52, 0.14, z), v(0.0, 0.62, 0.0), Vec2::new(0.045, 0.045), Vec3::Y, teal.seed(s + z));
            if near {
                // A gusset by the post and a clamp on the runner.
                k.g.tube(&[v(s * 0.52, 0.062, z - 0.05), v(s * 0.52, 0.062, z + 0.05)], &[0.054], 10, zinc);
                k.g.both(|g| g.poly(&[v(s * 0.09, 0.66, z * 0.16), v(s * 0.24, 0.42, z * 0.46), v(s * 0.09, 0.44, z * 0.16)], teal));
                for t in [0.12f32, 0.88] {
                    crate::groomer::bolt(k, v(s * 0.52, 0.14, z).lerp(v(0.0, 0.62, 0.0), t) + v(0.0, 0.052, 0.0), v(s * 0.68, 0.74, z), 0.018);
                }
                // A screw jack with its foot.
                k.rod(v(s * 0.66, 0.02, z), v(s * 0.66, 0.30, z), 0.014, 7, zinc);
                k.g.lathe_at(v(s * 0.66, 0.0, z), &p2(&[(0.0, 0.0), (0.075, 0.0), (0.070, 0.016), (0.022, 0.030), (0.0, 0.031)]), 12, zinc);
                k.board(v(s * 0.59, 0.13, z), v(0.085, 0.028, 0.030), dark);
                k.rod(v(s * 0.66 - 0.05, 0.305, z), v(s * 0.66 + 0.05, 0.305, z), 0.008, 5, zinc);
            }
        }
    }
    for z in [-0.45, 0.45] {
        k.board(v(0.0, 0.13, z), v(0.56, 0.045, 0.045), dark);
    }
    let n = k.pick(20, 7);
    k.g.lathe(&p2(&[(0.13, 0.50), (0.11, 0.62), (0.085, 0.70), (0.085, 1.10), (0.15, 1.12), (0.15, 1.20), (0.0, 1.20)]), n, teal);
    if near {
        // A turntable with bolts and a screw lift.
        k.g.lathe(&p2(&[(0.151, 1.135), (0.166, 1.140), (0.166, 1.180), (0.151, 1.185)]), n, zinc);
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            crate::groomer::nut(k, v(a.cos() * 0.125, 1.206, a.sin() * 0.125), 0.013);
        }
        crate::groomer::ring(&mut k.g, &(0..14).map(|i| { let a = i as f32 / 14.0 * TAU; v(-0.21, 0.84 + a.sin() * 0.095, a.cos() * 0.095) }).collect::<Vec<_>>(), 0.010, 6, ORANGE);
        k.rod(v(-0.21, 0.84, 0.0), v(-0.08, 0.84, 0.0), 0.014, 7, zinc);
        for i in 0..3 {
            let a = i as f32 / 3.0 * TAU;
            k.rod(v(-0.21, 0.84, 0.0), v(-0.21, 0.84 + a.sin() * 0.095, a.cos() * 0.095), 0.007, 5, zinc);
        }
    }
    // The fork.
    let hub = v(0.0, 1.92, 0.0);
    for s in [-1.0f32, 1.0] {
        k.beam(v(s * 0.05, 1.20, 0.0), v(s * 0.56, 1.42, 0.0), Vec2::new(0.055, 0.045), Vec3::Y, teal.seed(s));
        k.board(v(s * 0.565, 1.68, 0.0), v(0.030, 0.30, 0.065), teal.seed(s + 5.0));
        k.g.at(place(hub + Vec3::X * s * 0.41, Quat::from_rotation_z(-s * FRAC_PI_2)));
        k.g.lathe(&p2(&[(0.060, 0.0), (0.060, 0.11), (0.0, 0.11)]), k.pick(12, 6), zinc);
        k.g.at(place(hub + Vec3::X * s * 0.52, Quat::from_rotation_z(-s * FRAC_PI_2)));
        k.g.lathe(&p2(&[(0.0, 0.0), (0.095, 0.0), (0.095, 0.085), (0.050, 0.105), (0.0, 0.105)]), k.pick(16, 6), dark);
        if near {
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                crate::groomer::nut(k, v(a.cos() * 0.072, 0.098, a.sin() * 0.072), 0.011);
            }
        }
        k.g.home();
    }
    // The barrel: its axis lies along Y of the turned part, the muzzle points forward and up by
    // 28°.
    let pitch = 0.49f32;
    let aim = Quat::from_rotation_x(-FRAC_PI_2 + pitch);
    k.g.at(place(hub, aim));
    let n = k.pick(32, 9);
    let out = p2(&[(0.36, -0.62), (0.44, -0.58), (0.45, -0.48), (0.42, -0.42), (0.42, 0.30), (0.455, 0.36), (0.455, 0.56), (0.40, 0.60)]);
    k.g.lathe(&out[..5], n, teal);
    k.g.lathe(&out[4..], n, ORANGE);
    k.g.lathe(&p2(&[(0.420, -0.10), (0.426, -0.09), (0.426, 0.02), (0.420, 0.03)]), n, CREAM);
    // The inside: the wall of the barrel from the muzzle down, and a floor deep enough to show the
    // fan.
    k.g.lathe(&p2(&[(0.40, 0.60), (0.37, 0.56), (0.36, -0.10)]), n, dark);
    k.g.lathe(&p2(&[(0.36, -0.10), (0.0, -0.10)]), n, DARK);
    // The engine fairing and the blades.
    k.g.lathe(&p2(&[(0.13, -0.10), (0.13, 0.20), (0.118, 0.27), (0.085, 0.335), (0.040, 0.372), (0.0, 0.38)]), k.pick(18, 6), Material::new(0.20, 0.20, 0.21, 0.35));
    let ringed = |k: &mut Kit, r: f32, y: f32, w: f32, sides: usize, m: Material| { let p: Vec<Vec3> = (0..24).map(|i| { let a = i as f32 / 24.0 * TAU; v(a.cos() * r, y, a.sin() * r) }).collect(); crate::groomer::ring(&mut k.g, &p, w, sides, m) };
    if near {
        // Propeller blades: steeper at the root, flatter towards the tip.
        for i in 0..9 {
            let a = i as f32 / 9.0 * TAU;
            k.g.both(|g| g.grid(3, 4, |c, t| {
                let r = mix(0.115, 0.352, t);
                let (w, pitch) = (mix(0.05, 0.085, t), mix(1.0, 0.45, t));
                let c = (c - 0.5) * 2.0;
                let q = a + c * w * pitch.cos() / r.max(0.05) + 0.12 * t;
                v(q.cos() * r, 0.05 + c * w * pitch.sin() + 0.012 * (1.0 - c * c), q.sin() * r)
            }, |_, t, _| if t > 0.9 { ORANGE } else { Material::new(0.16, 0.16, 0.17, 0.4) }));
        }
        // Guide vanes hold the engine, with three rings of nozzles behind them.
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU + 0.3;
            let d = v(a.cos(), 0.0, a.sin());
            k.stick(d * 0.125 + Vec3::Y * 0.24, d * 0.363 + Vec3::Y * 0.24, Vec2::new(0.006, 0.060), Vec3::Y, dark);
        }
        for (r, y, count, tilt) in [(0.425f32, 0.595f32, 30, 0.10f32), (0.458, 0.52, 24, 0.85), (0.458, 0.42, 24, 0.85)] {
            for i in 0..count {
                let a = (i as f32 + 0.5) / count as f32 * TAU;
                let d = v(a.cos(), 0.0, a.sin());
                let e = d * tilt + Vec3::Y;
                k.g.tube(&[d * r + Vec3::Y * y, d * r + Vec3::Y * y + e.normalize() * 0.030, d * r + Vec3::Y * y + e.normalize() * 0.048], &[0.0165, 0.0150, 0.0070], 6, BRASS);
            }
        }
        // Water and air manifolds, stiffening ribs, a clamping band.
        ringed(k, 0.470, 0.385, 0.013, 6, zinc);
        ringed(k, 0.436, 0.26, 0.018, 7, zinc);
        ringed(k, 0.432, 0.18, 0.012, 6, BRASS);
        ringed(k, 0.424, -0.36, 0.010, 5, dark);
        for i in 0..3 {
            let a = 2.2 + 0.32 * i as f32;
            let d = v(a.cos(), 0.0, a.sin());
            k.g.tube(&[d * 0.436 + Vec3::Y * 0.26, d * 0.475 + Vec3::Y * 0.31, d * 0.478 + Vec3::Y * 0.37], &[0.011], 6, zinc);
            k.g.tube(&[d * 0.45 + Vec3::Y * 0.245, d * 0.52 + Vec3::Y * 0.245], &[0.016, 0.012], 7, BRASS);
            k.g.tube(&[d * 0.515 + Vec3::Y * 0.215, d * 0.515 + Vec3::Y * 0.285], &[0.007], 5, RED.a);
        }
        // The guard grille at the back: rings and curved spokes.
        for i in 0..6 {
            let r = 0.055 + 0.058 * i as f32;
            ringed(k, r, -0.650 + 0.12 * r * r, 0.0055, 4, STEEL);
        }
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let d = v(a.cos(), 0.0, a.sin());
            k.g.tube(&[d * 0.03 - Vec3::Y * 0.650, d * 0.20 - Vec3::Y * 0.645, d * 0.375 - Vec3::Y * 0.625], &[0.0065], 5, STEEL);
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + 0.2;
            let d = v(a.cos(), 0.0, a.sin());
            // Ribs on the housing and flange bolts.
            k.stick(d * 0.418 - Vec3::Y * 0.31, d * 0.418 - Vec3::Y * 0.14, Vec2::new(0.012, 0.026), d, teal.seed(i as f32));
            for y in [-0.53f32, 0.46] {
                crate::groomer::bolt(k, d * 0.4515 + Vec3::Y * y, d, 0.014);
            }
        }
        // Eye bolts, a plate with a sun.
        for y in [-0.25f32, 0.12] {
            let p: Vec<Vec3> = (0..9).map(|i| { let a = i as f32 / 9.0 * TAU; v(a.sin() * 0.032, y, 0.452 + a.cos() * 0.032) }).collect();
            crate::groomer::ring(&mut k.g, &p, 0.009, 5, zinc);
        }
    }
    k.g.lathe(&p2(&[(0.36, -0.62), (0.36, -0.59)]).iter().rev().copied().collect::<Vec<_>>(), n, DARK);
    k.g.lathe(&p2(&[(0.0, -0.585), (0.36, -0.59)]), n, DARK);
    k.g.home();
    // The control cabinet, a hose, snow.
    let cabinet = Material::new(0.55, 0.50, 0.42, 0.45);
    k.board(v(0.0, 0.88, 0.22), v(0.20, 0.27, 0.10), cabinet);
    if near {
        // The door, lock, screen, buttons, hinges, cable glands, a hood.
        k.board(v(0.0, 0.88, 0.326), v(0.182, 0.252, 0.010), Material { albedo: cabinet.albedo * 0.92, ..cabinet });
        k.slat(v(0.0, 0.99, 0.338), v(0.125, 0.075, 0.004), dark);
        for i in 0..5 {
            k.slat(v(-0.08 + 0.04 * i as f32, 0.955 + 0.010 * (i as f32 * 1.7).sin().abs() + 0.012, 0.343), v(0.012, 0.012 + 0.014 * (i % 3) as f32, 0.001), TEAL.b);
        }
        for (i, m) in [ORANGE, TEAL.b, CREAM, RED.a].into_iter().enumerate() {
            k.g.at(place(v(-0.105 + 0.07 * i as f32, 0.855, 0.336), Quat::from_rotation_x(FRAC_PI_2)));
            k.g.lathe(&p2(&[(0.020, 0.0), (0.020, 0.006), (0.014, 0.008), (0.014, 0.018), (0.0, 0.020)]), 10, m);
            k.g.home();
        }
        k.g.tube(&[v(0.135, 0.72, 0.336), v(0.135, 0.72, 0.358), v(0.135, 0.79, 0.358), v(0.135, 0.79, 0.336)], &[0.008], 6, zinc);
        for y in [0.72, 1.04] {
            k.rod(v(-0.190, y - 0.03, 0.332), v(-0.190, y + 0.03, 0.332), 0.010, 6, zinc);
        }
        k.board(v(0.0, 1.155, 0.245), v(0.225, 0.010, 0.135), cabinet);
        k.g.at(turn(v(0.0, 0.70, 0.336), PI));
        text(k, "07", v(0.02, 0.0, -0.002), 0.075, dark);
        k.g.home();
        for (x, to) in [(-0.10f32, v(-0.40, 1.60, 0.20)), (-0.03, v(-0.12, 1.45, 0.30))] {
            k.g.tube(&[v(x, 0.64, 0.24), v(x, 0.58, 0.24)], &[0.018], 7, zinc);
            crate::groomer::hose(k, v(x, 0.60, 0.24), to, v(-0.42, -0.10, 0.34), 0.012, dark);
        }
        let hose: Vec<Vec3> = (0..=40).map(|i| { let t = i as f32 / 40.0; let a = t * TAU * 1.6; v(0.10 + 0.9 * t + 0.16 * a.sin(), (0.72 * (1.0 - t * 2.4)).max(0.045) , 0.36 + 0.55 * t + 0.20 * (1.0 - a.cos())) }).collect();
        k.g.tube(&hose, &[0.036], 9, Material::new(0.36, 0.085, 0.030, 0.6));
        let (a, b) = (hose[40], hose[39]);
        let d = (a - b).normalize();
        k.g.tube(&[a - d * 0.03, a + d * 0.05, a + d * 0.055, a + d * 0.095], &[0.046, 0.046, 0.054, 0.054], 10, BRASS);
        // Snow on the housing: a cap along the upper arc of the barrel.
        k.g.both(|g| g.grid(16, 14, |t, a| {
            let y = -0.50 + 0.80 * t;
            let a = (1.0 - a * 2.0) * (0.70 + 0.45 * noise3(v(y * 5.0, if a > 0.5 { 3.0 } else { 8.0 }, 1.0)));
            let e = (1.0 - (2.0 * t - 1.0).abs().powi(5)).max(0.0) * (1.0 - ((a / 0.95).abs().min(1.0)).powi(3)).max(0.0);
            let r = 0.418 + 0.11 * e.powf(0.6) * (0.6 + 0.8 * noise3(v(y * 4.0, a * 2.0, 3.0)));
            hub + aim * v(a.sin() * r, y, a.cos() * r)
        }, |_, _, _| SNOW));
        k.pillow(v(0.0, 1.163, 0.245), 0.21, 0.12, 0.075, 6, 4);
        for i in 0..9 {
            let a = 0.75 * (i as f32 / 4.0 - 1.0);
            k.g.icicle(hub + aim * v(a.sin() * 0.455, 0.57, a.cos() * 0.455) - Vec3::Y * 0.0, 0.05 + 0.10 * hash1(i as f32 * 1.9), 0.012, 5, ICE);
        }
    }
    k.mound(v(0.0, -0.03, 0.0), 1.05, 1.15, 0.085);
    std::mem::replace(k, Kit::new(0)).done(0.8, true)
}

/// The sag of the rope bridge deck at point `z`: the ends are at y = 0, the middle is 0.45 m lower.
pub fn bridge_sag(z: f32) -> f32 {
    -0.45 * (1.0 - (z / 8.0).powi(2))
}
/// The rope bridge along Z: a 16 m deck, handrails 1 m above it at x = ±1.02.
fn rope_bridge(mut k: Kit) -> MeshData {
    let near = k.near();
    let k = &mut k;
    let (half, w) = (8.0f32, 0.92f32);
    let rope = Paint::new(Material::new(0.20, 0.130, 0.068, 0.92), Material::new(0.38, 0.265, 0.145, 0.92), v(30.0, 30.0, 30.0));
    // The deck: boards of different lengths with gaps, some of them old and light.
    let n = k.pick(50, 8);
    for i in 0..n {
        let z = -half + (i as f32 + 0.5) * 2.0 * half / n as f32;
        let h = hash1(i as f32 * 1.9);
        let slope = 0.9 * z / 64.0;
        k.g.at(place(v(0.03 * (h - 0.5), bridge_sag(z) - 0.030, z), Quat::from_rotation_y(0.05 * (h - 0.5)) * Quat::from_rotation_x(-slope)));
        k.slat(Vec3::ZERO, v(w + 0.07 * (hash1(h * 7.0) - 0.5), 0.026, half / n as f32 * k.pick(0.90, 0.97)), if h < 0.3 { GREY.seed(h * 9.0) } else { PLANK.seed(h * 9.0) });
    }
    k.g.home();
    // Ropes: two load-bearing ones under the deck and the handrails; the top of a handrail is
    // exactly a metre above the boards.
    let m = k.pick(20, 5);
    let along = |x: f32, up: f32| -> Vec<Vec3> { (0..=m).map(|i| { let z = -half - 0.25 + (2.0 * half + 0.5) * i as f32 / m as f32; v(x, bridge_sag(z.clamp(-half, half)) + up, z) }).collect() };
    for s in [-1.0f32, 1.0] {
        k.g.tube(&along(s * 0.72, -0.092), &[0.036], k.pick(6, 3), rope.seed(s));
        k.g.tube(&along(s * 1.02, 0.962), &[0.038], k.pick(8, 4), rope.seed(s + 2.0));
        k.g.tube(&along(s * 1.00, 0.46), &[0.020], k.pick(5, 3), rope.seed(s + 4.0));
        // Vertical lashings with knots.
        let q = k.pick(16, 6);
        for i in 0..q {
            let z = -half + (i as f32 + 0.5) * 2.0 * half / q as f32;
            let y = bridge_sag(z);
            k.g.tube(&[v(s * 1.02, y + 0.95, z), v(s * 1.005, y + 0.46, z + 0.03), v(s * 0.93, y - 0.06, z)], &[0.015], k.pick(5, 3), rope.seed(z));
            if near {
                k.rod(v(s * 1.02, y + 0.962, z - 0.045), v(s * 1.02, y + 0.962, z + 0.045), 0.050, 7, rope.seed(z + 1.0));
                let h = hash1(i as f32 * 2.7 + s * 5.0);
                if h > 0.35 {
                    let (l, x) = (0.25 + 0.55 * hash1(h * 7.0), s * (0.60 + 0.16 * hash1(h * 3.0)));
                    let (a, b) = ((z - l).max(-half), (z + l).min(half));
                    k.cornice(v(x, bridge_sag(a), a), v(x - s * 0.05, bridge_sag(b), b), 0.13 + 0.09 * h, 0.030 + 0.030 * h, 9);
                }
            }
        }
    }
    // Supports on the banks: posts, a crossbeam under the deck, guy ropes, snow.
    for e in [-1.0f32, 1.0] {
        let z = e * (half + 0.22);
        for s in [-1.0f32, 1.0] {
            k.g.log(v(s * 1.12, -1.5, z), v(s * 1.10, 1.42, z), 0.125, k.pick(10, 5), k.pick(4, 1), LOG.seed(s + e * 3.0), CUT, false);
            k.hat(v(s * 1.10, 1.41, z), 0.145, 0.17);
            k.g.tube(&[v(s * 1.10, 1.02, z), v(s * 1.45, 0.45, z + e * 0.85), v(s * 1.62, -0.10, z + e * 1.45)], &[0.028], k.pick(6, 3), rope.seed(e + s));
            if near {
                for y in [0.90, 0.955, 1.01] {
                    k.g.at(turn(v(s * 1.11, y, z), 0.0));
                    k.g.both(|g| g.lathe(&[Vec2::new(0.132, -0.026), Vec2::new(0.152, 0.0), Vec2::new(0.132, 0.026)], 10, rope.seed(y)));
                }
                k.g.home();
                k.rod(v(s * 1.62, -0.45, z + e * 1.45), v(s * 1.66, 0.12, z + e * 1.52), 0.055, 7, BEAM.seed(e));
            }
        }
        k.g.log(v(-1.45, -0.16, z), v(1.45, -0.16, z), 0.13, k.pick(9, 5), k.pick(3, 1), LOG.seed(e * 5.0), CUT, near);
        k.board(v(0.0, -0.020, z + e * 0.12), v(0.95, 0.022, 0.16), PLANK.seed(e));
        if near {
            for s in [-1.0f32, 1.0] {
                for i in 0..3 {
                    let h = hash1(i as f32 + s * 3.0 + e * 7.0);
                    pebble(k, v(s * (1.25 + 0.30 * i as f32), -0.12, z + e * (0.10 + 0.25 * h)), v(0.30, 0.24, 0.28) * (0.8 + 0.4 * h), h * 30.0, STONE);
                }
            }
            k.icicles(v(-1.3, -0.24, z - e * 0.10), v(1.3, -0.24, z - e * 0.10), 12, 0.34);
        }
    }
    if near {
        for s in [-1.0f32, 1.0] {
            for i in 0..6 {
                let (a, b) = (-7.2 + 2.4 * i as f32, -5.4 + 2.4 * i as f32);
                k.icicles(v(s * 0.90, bridge_sag(a) - 0.05, a), v(s * 0.90, bridge_sag(b) - 0.05, b), 6, 0.26);
            }
        }
    }
    std::mem::replace(k, Kit::new(0)).done(0.7, false)
}

/// A light to gather: a living firefly lantern of about 18 cm, the origin at the centre of the
/// glow.
pub fn light_orb() -> MeshData {
    let mut k = Kit::new(0);
    // A glowing drop: a lighter core, warmer towards the bottom.
    k.g.grid(
        14,
        10,
        |a, b| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let s = if b <= 0.0 || b >= 1.0 { 0.0 } else { (b * PI).sin() };
            let y = -(b * PI).cos();
            v(a.cos() * s, y * if y > 0.0 { 1.15 } else { 1.0 }, a.sin() * s) * 0.050
        },
        |_, b, _| { let t = 1.0 - (2.0 * b - 1.0).abs(); glow(Material::new(0.80, mix(0.36, 0.56, t), mix(0.085, 0.23, t), 0.3), 16.0) },
    );
    // A brass cap, a base and bent ribs.
    k.g.lathe(&[Vec2::new(0.044, 0.046), Vec2::new(0.047, 0.050), Vec2::new(0.036, 0.064), Vec2::new(0.014, 0.072), Vec2::new(0.010, 0.080), Vec2::new(0.0, 0.081)], 12, BRASS);
    k.g.lathe(&[Vec2::new(0.0, 0.040), Vec2::new(0.044, 0.046)], 12, BRASS);
    k.g.lathe(&[Vec2::new(0.0, -0.066), Vec2::new(0.012, -0.063), Vec2::new(0.024, -0.054), Vec2::new(0.026, -0.044), Vec2::new(0.0, -0.040)], 12, BRASS);
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        let d = v(a.cos(), 0.0, a.sin());
        k.g.tube(&[d * 0.042 + Vec3::Y * 0.050, d * 0.059 + Vec3::Y * 0.022, d * 0.060 - Vec3::Y * 0.012, d * 0.046 - Vec3::Y * 0.038, d * 0.022 - Vec3::Y * 0.052], &[0.0032], 5, BRASS);
    }
    let ring: Vec<Vec3> = loop_path(12, |t| v((t * TAU).sin() * 0.014, 0.092 - (t * TAU).cos() * 0.014, 0.0));
    k.g.tube(&ring, &[0.0030], 5, BRASS);
    // The little wings glow more faintly than the light.
    for s in [-1.0f32, 1.0] {
        for (up, long, wide) in [(0.62f32, 0.080f32, 0.024f32), (0.05, 0.062, 0.019)] {
            let d = v(s, up, 0.22).normalize();
            let t = v(-up * s, 1.0, 0.0).normalize();
            let root = v(s * 0.040, 0.044, 0.018);
            for f in [-1.0f32, 1.0] {
                k.g.both(|g| g.grid(6, 2, |u, w| { let w = (w - 0.5) * 2.0 * f * s; let q = (u.powf(0.7) * PI).sin().max(0.0) * wide + 0.0008; root + d * long * u + t * w * q + v(0.0, 0.0, -0.010 * u * u) + d.cross(t) * f * s * 0.0005 }, |u, _, _| glow(Material { sss: 0.8, ..Material::new(0.62, 0.40, 0.17, 0.3) }, 6.0 - 3.0 * u)));
            }
        }
    }
    k.done(0.06, false)
}
