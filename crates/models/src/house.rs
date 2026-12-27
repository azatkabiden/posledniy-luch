//! Houses: walls of separate logs, roof boards, a snow cap from a distance field, windows with
//! rooms behind them.
use crate::{geo::hash1, kit::*, sdf::*};
use core3d::{mesh::*, noise::noise3};
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// The corner of the log walls from afar: the average of bark and light log ends.
const LOG_ENDS: Material = Material::new(0.270, 0.148, 0.072, 0.8);

/// A gable roof: the ridge runs along Z.
#[derive(Clone, Copy)]
pub(crate) struct Roof {
    pub ridge: f32,
    /// The tangent of the slope and the overhangs beyond the walls.
    pub tan: f32,
    pub ex: f32,
    pub ez: f32,
    /// Whether there are purlins under the gable overhang: on an open shed their ends would hang in
    /// the air.
    pub purlins: bool,
}
impl Roof {
    /// The top of the boards above point x.
    pub fn y(&self, x: f32) -> f32 {
        self.ridge - self.tan * x.abs()
    }
    /// The normal of the right slope.
    fn n(&self) -> Vec2 {
        Vec2::new(self.tan, 1.0).normalize()
    }
    pub fn boards(&self, k: &mut Kit, paint: crate::geo::Paint) {
        let n = self.n();
        let planks = k.pick(7, 1);
        for s in [-1.0f32, 1.0] {
            let along = v(s * n.y, -n.x, 0.0);
            let up = v(s * n.x, n.y, 0.0);
            let len = self.ex / n.y;
            for i in 0..planks {
                let w = len / planks as f32;
                let c = v(0.0, self.ridge, 0.0) + along * (w * (i as f32 + 0.5)) - up * 0.035;
                k.stick(c - Vec3::Z * self.ez, c + Vec3::Z * self.ez, Vec2::new(w * 0.49, 0.035), up, paint.seed(i as f32 + s));
            }
            // Rafter tails under the overhang and bargeboards at the ends.
            if k.near() {
                let m = (self.ez * 2.0 / 1.15).round() as i32;
                for i in 0..=m {
                    let z = -self.ez + 0.16 + (2.0 * self.ez - 0.32) * i as f32 / m as f32;
                    let a = v(0.0, self.ridge, z) + along * (len - 1.05) - up * 0.13;
                    k.stick(a, a + along * 0.98, Vec2::new(0.040, 0.058), up, BEAM.seed(i as f32 * 1.7 + s));
                }
            }
            for e in [-1.0, 1.0] {
                let a = v(0.0, self.ridge + 0.02, e * (self.ez + 0.02)) - up * 0.10;
                k.stick(a, a + along * (len + 0.02), Vec2::new(0.022, 0.115), up, TRIM.seed(s * 3.0 + e));
            }
        }
        // Purlins extended under the gable overhang.
        if k.near() && self.purlins {
            for x in [0.0, 0.52 * self.ex, -0.52 * self.ex] {
                for e in [-1.0f32, 1.0] {
                    let a = v(x, self.y(x) - 0.21, e * (self.ez - 0.95));
                    k.stub(a, v(0.0, 0.0, e * 0.88), 0.085, LOG.seed(x + e), e < 0.0);
                }
            }
        }
    }
    /// The snow cap: thick, with a soft edge, hanging from the eaves like a tongue.
    pub fn snow(&self, k: &mut Kit, th: f32, holes: &[(Vec3, Vec3)], tris: (usize, usize)) {
        let n = self.n();
        let (rx, rz) = (0.17, 0.15);
        let f = |p: Vec3| {
            let ax = (p.x * p.x + 0.05).sqrt();
            let seed = self.ridge;
            // By the eaves the layer sags and gathers into a roll.
            let edge = smoothstep(self.ex - 0.30, self.ex + 0.25, ax);
            let lump = noise3(v(p.x * 0.9 + seed, 0.0, p.z * 0.9)) - 0.5;
            let small = noise3(v(p.x * 2.6, seed, p.z * 2.6)) - 0.5;
            let rf = ax * n.x + (p.y - self.ridge + 0.13 * edge * edge) * n.y;
            let t = th * (1.0 + 0.25 * edge) + 0.16 * lump + 0.05 * small;
            let ex = self.ex - 0.10 + 0.20 * (noise3(v(p.z * 1.1, p.x.signum() * 3.0, seed)) - 0.4);
            let ez = self.ez - 0.05 + 0.10 * (noise3(v(p.x * 1.6, p.z.signum() * 3.0, seed)) - 0.5);
            let q = v((ax - ex).max(0.0), ((rf - t * 0.5 - 0.03).abs() - t * 0.5 + rx - 0.06).max(0.0), (p.z.abs() - ez).max(0.0));
            let mut d = v(q.x, q.y, q.z * rx / rz).length() - rx;
            for &(c, h) in holes {
                d = smax(d, -rbox(p - c, h, 0.10), 0.22);
            }
            d * 0.82
        };
        let e = v(self.ex + 0.35, 0.0, self.ez + 0.35);
        let lo = v(-e.x, self.y(self.ex) - 0.55, -e.z);
        let hi = v(e.x, self.ridge + th + 0.45, e.z);
        let cell = k.pick(0.105, 0.16);
        let target = k.pick(tris.0, tris.1);
        k.g.solid(&f, lo, hi, cell, target, false, |_, _| SNOW);
    }
    pub fn icicles(&self, k: &mut Kit, n: usize) {
        for s in [-1.0f32, 1.0] {
            let (x, y) = (s * (self.ex - 0.02), self.y(self.ex) - 0.10);
            k.icicles(v(x, y, -self.ez + 0.1), v(x, y, self.ez - 0.1), n, 0.52);
        }
    }
}

pub(crate) struct Wall {
    pub at: Vec3,
    pub yaw: f32,
    pub half: f32,
    /// The gable: the wall continues up to the ridge.
    pub gable: bool,
    pub opens: Vec<Open>,
}
const PITCH: f32 = 0.30;
pub(crate) fn walls(k: &mut Kit, list: &[Wall], rows: usize, roof: &Roof) {
    for (i, w) in list.iter().enumerate() {
        k.g.at(turn(w.at, w.yaw));
        let base = if w.gable { 0.5 * PITCH } else { PITCH };
        for r in 0..rows {
            let y = base + r as f32 * PITCH;
            let course = |k: &mut Kit| k.course(y, w.half, 0.168, &w.opens, i as f32 * 17.3 + r as f32 * 1.37, 0.27, i == 0);
            // The bottom course is visible from below too, where the drift leaves the wall.
            if r == 0 { k.both(course) } else { course(k) }
        }
        if !w.gable {
            continue;
        }
        let mut r = rows;
        loop {
            let y = base + r as f32 * PITCH;
            let half = (roof.ridge - 0.10 - y) / roof.tan;
            if half < 0.25 {
                break;
            }
            k.both(|k| k.course(y, half, 0.168, &w.opens, i as f32 * 17.3 + r as f32 * 1.37, 0.0, false));
            r += 1;
        }
    }
    k.g.home();
    // From afar the corner joints are two beams per course.
    if !k.near() {
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (x, z) = (list.iter().map(|w| w.at.x).fold(0.0, f32::max), list.iter().map(|w| w.at.z).fold(0.0, f32::max));
            let h = rows as f32 * PITCH * 0.5;
            k.slat(v(sx * x, h, sz * z), v(0.13, h, 0.30), LOG_ENDS);
            k.slat(v(sx * x, h, sz * z), v(0.30, h, 0.13), LOG_ENDS);
        }
    }
}

/// A stone chimney: staggered courses, a slab, snow. `c` is the centre in x and z, from `lo` to
/// `hi`.
fn chimney(k: &mut Kit, c: Vec2, r: f32, lo: f32, hi: f32) {
    let top = hi - 0.34;
    k.slat(v(c.x, (lo + top) * 0.5, c.y), v(r * 0.93, (top - lo) * 0.5, r * 0.93), Material::new(0.10, 0.085, 0.075, 0.95));
    if k.near() {
        let rows = ((top - lo) / 0.21).round() as i32;
        let h = (top - lo) / rows as f32;
        for i in 0..rows {
            let y = lo + h * (i as f32 + 0.5);
            for side in 0..4 {
                let a = side as f32 * FRAC_PI_2;
                let split = if (i + side) % 2 == 0 { 0.42 } else { 0.60 };
                k.g.at(turn(v(c.x, y, c.y), a));
                for (x0, x1, s) in [(0.0, split, 0.0), (split, 1.0, 1.0)] {
                    let seed = (i * 8 + side) as f32 * 2.3 + s;
                    // At a corner the stone reaches the neighbouring face: no gap shows from the
                    // side.
                    let end = |x: f32| (-r + 2.0 * r * x).clamp(-r * 0.93 - 0.022, r * 0.93 + 0.022);
                    let (a, b) = (if x0 > 0.0 { end(x0) + 0.010 } else { end(x0) }, if x1 < 1.0 { end(x1) - 0.010 } else { end(x1) });
                    let paint = if hash1(seed) < 0.35 { STONE } else { crate::geo::Paint::new(Material::new(0.150, 0.092, 0.070, 0.9), Material::new(0.330, 0.215, 0.165, 0.9), v(6.0, 6.0, 6.0)) };
                    k.face(v((a + b) * 0.5, 0.0, -r * 0.93 - 0.004), v((b - a) * 0.5, h * 0.5 - 0.010, 0.022 + 0.018 * hash1(seed + 0.5)), paint.seed(seed));
                }
            }
        }
        k.g.home();
    }
    k.board(v(c.x, top + 0.045, c.y), v(r + 0.09, 0.045, r + 0.09), STONE.seed(3.0));
    k.slat(v(c.x, top + 0.13, c.y), v(r * 0.52, 0.05, r * 0.52), DARK);
    k.pillow(v(c.x, top + 0.085, c.y), r + 0.08, r + 0.08, 0.20, 4, 4);
}

/// The porch: deck, steps, railing, posts. Returns the front edge in z.
struct Porch {
    half: f32,
    /// The wall and the front edge (both along −Z).
    z0: f32,
    z1: f32,
    y: f32,
    /// Height of the posts up to the beam.
    top: f32,
    posts: &'static [f32],
}
fn porch(k: &mut Kit, p: &Porch) {
    let deep = p.z0 - p.z1;
    let n = k.pick((p.half * 2.0 / 0.30) as i32, 1);
    for i in 0..n {
        let w = p.half / n as f32;
        k.slat(v(-p.half + w * (2 * i + 1) as f32, p.y - 0.03, (p.z0 + p.z1) * 0.5), v(w * 0.96, 0.03, deep * 0.5), PLANK.seed(i as f32 * 1.9));
    }
    for z in [p.z1 + 0.10, p.z0 - 0.10] {
        k.slat(v(0.0, p.y * 0.5 - 0.06, z), v(p.half - 0.05, p.y * 0.5, 0.07), BEAM);
    }
    // The steps.
    for i in 0..2 {
        let y = p.y * (0.64 - 0.34 * i as f32);
        k.board(v(0.0, y - 0.05, p.z1 - 0.17 - 0.29 * i as f32), v(0.70, 0.05, 0.16), PLANK.seed(30.0 + i as f32));
        if k.near() && p.half < 2.0 {
            for s in [-1.0, 1.0] {
                k.pillow(v(s * 0.53, y, p.z1 - 0.18 - 0.29 * i as f32), 0.18, 0.14, 0.06, 2, 2);
            }
        }
    }
    for &x in p.posts {
        k.g.tube(&[v(x, p.y - 0.1, p.z1 + 0.13), v(x, p.top, p.z1 + 0.13)], &[0.082, 0.072], k.pick(8, 4), LOG.seed(x * 3.3));
        // Braces under the beam.
        if k.near() {
            for s in [-1.0f32, 1.0] {
                if (x + s * 0.4).abs() < p.half {
                    k.stick(v(x, p.top - 0.46, p.z1 + 0.13), v(x + s * 0.38, p.top - 0.04, p.z1 + 0.13), Vec2::new(0.030, 0.035), Vec3::Z, BEAM.seed(x + s));
                }
            }
        }
    }
    // The railing: at the sides and in front, except for the entrance.
    let (rail, foot) = (p.y + 0.82, p.y + 0.16);
    let mut runs = vec![];
    let end = p.posts[p.posts.len() - 1];
    for s in [-1.0f32, 1.0] {
        runs.push((v(s * end, 0.0, p.z1 + 0.13), v(s * end, 0.0, p.z0 - 0.18)));
        if let Some(&inner) = p.posts.iter().find(|x| **x > 0.0 && **x < end - 0.1) {
            runs.push((v(s * inner, 0.0, p.z1 + 0.13), v(s * end, 0.0, p.z1 + 0.13)));
        }
    }
    for (a, b) in runs {
        railing(k, a, b, foot, rail);
    }
}
fn railing(k: &mut Kit, a: Vec3, b: Vec3, foot: f32, rail: f32) {
    let up = Vec3::Y;
    k.stick(a + up * rail, b + up * rail, Vec2::new(0.042, 0.030), up, PLANK.seed(a.x + a.z));
    if k.near() {
        k.stick(a + up * foot, b + up * foot, Vec2::new(0.028, 0.026), up, PLANK.seed(a.x + 2.0));
        let n = (a.distance(b) / 0.23).round() as i32;
        for i in 1..n {
            let q = a.lerp(b, i as f32 / n as f32);
            // Flat balusters with a cut-out: three slats of different widths.
            let side = if (b - a).x.abs() > (b - a).z.abs() { Vec2::new(1.0, 0.0) } else { Vec2::new(0.0, 1.0) };
            let mid = (rail + foot) * 0.5;
            let w = 0.036;
            let hs = v(side.x * w + side.y * 0.010, (rail - foot) * 0.5, side.y * w + side.x * 0.010);
            k.post(q + up * mid, hs, PLANK.seed(i as f32 * 0.7 + a.x));
        }
        k.cornice(a + up * (rail + 0.028), b + up * (rail + 0.028), 0.050, 0.065, 5);
    }
}

/// A woodpile by the wall: `x` is the wall, rows along Z, log ends outwards.
fn stack(k: &mut Kit, x: f32, z: f32, len: f32, rows: i32) {
    let s = x.signum();
    let r = 0.070;
    let n = (len / (r * 2.05)) as i32;
    if !k.near() {
        k.slat(v(x + s * 0.17, rows as f32 * r * 0.9, z), v(0.17, rows as f32 * r * 0.9, len * 0.5), CUT.seed(2.0));
        k.pillow(v(x + s * 0.17, rows as f32 * r * 1.8, z), 0.22, len * 0.5 + 0.03, 0.12, 2, 4);
        return;
    }
    for j in 0..rows {
        for i in 0..n - (j % 2) {
            let h = hash1((i * 13 + j * 7) as f32 + z);
            let c = v(x + s * (0.30 + 0.05 * h), r + j as f32 * r * 1.78, z - len * 0.5 + r * (2.05 * i as f32 + 1.0 + (j % 2) as f32));
            let q = r * (0.86 + 0.16 * h);
            let n = 6;
            k.drum(c - Vec3::X * s * 0.12, c, q, n, BEAM.seed(h * 9.0));
            k.fan(c, Vec3::X * s, q, n, h * 31.0);
        }
    }
    let top = rows as f32 * r * 1.78 + 0.02;
    k.slat(v(x + s * 0.09, top * 0.5, z), v(0.09, top * 0.5, len * 0.5 - 0.03), DARK);
    for e in [-1.0, 1.0] {
        k.slat(v(x + s * 0.20, top * 0.5 + 0.05, z + e * (len * 0.5 + 0.04)), v(0.14, top * 0.5 + 0.05, 0.03), BEAM.seed(e));
    }
    k.pillow(v(x + s * 0.17, top, z), 0.24, len * 0.5 + 0.08, 0.15, 3, 6);
}

/// Drifts around the log walls with a gap at the door.
fn drifts(k: &mut Kit, hx: f32, hz: f32, gap: f32, h: f32) {
    let r = 0.17;
    let (x, z) = (hx + r, hz + r);
    let mut path = vec![];
    let corners = [v(-gap, 0.0, -z), v(-x, 0.0, -z), v(-x, 0.0, z), v(x, 0.0, z), v(x, 0.0, -z), v(gap, 0.0, -z)];
    let step = k.pick(0.72, 1.9);
    for w in corners.windows(2) {
        let n = (w[0].distance(w[1]) / step).ceil() as usize;
        path.extend((0..n).map(|i| w[0].lerp(w[1], i as f32 / n as f32)));
    }
    path.push(corners[5]);
    path.reverse();
    k.drift(&path, |u| h * smoothstep(0.0, 0.05, u) * smoothstep(1.0, 0.95, u) + 0.05, 0.85);
}

pub fn cabin_small(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (hx, hz) = (2.5, 3.0);
    let roof = Roof { ridge: 4.86, tan: 0.70, ex: hx + 0.68, ez: hz + 0.72, purlins: true };
    let front = vec![
        Open { c: 0.0, half: 0.50, lo: 0.24, hi: 2.4 },
        Open { c: -1.42, half: 0.46, lo: 1.2, hi: 2.4 },
        Open { c: 1.42, half: 0.46, lo: 1.2, hi: 2.4 },
        Open { c: 0.0, half: 0.40, lo: 3.3, hi: 4.05 },
    ];
    let side = vec![Open { c: -1.3, half: 0.46, lo: 1.35, hi: 2.55 }, Open { c: 1.3, half: 0.46, lo: 1.35, hi: 2.55 }];
    let back = vec![Open { c: 0.0, half: 0.46, lo: 1.2, hi: 2.4 }];
    walls(
        &mut k,
        &[
            Wall { at: v(0.0, 0.0, -hz), yaw: 0.0, half: hx, gable: true, opens: front },
            Wall { at: v(0.0, 0.0, hz), yaw: PI, half: hx, gable: true, opens: back },
            Wall { at: v(-hx, 0.0, 0.0), yaw: FRAC_PI_2, half: hz, gable: false, opens: side.clone() },
            Wall { at: v(hx, 0.0, 0.0), yaw: -FRAC_PI_2, half: hz, gable: false, opens: side },
        ],
        10,
        &roof,
    );
    // The windows.
    for s in [-1.0f32, 1.0] {
        k.g.at(turn(v(s * 1.42, 1.80, -hz), 0.0));
        k.window(0.42, 0.54, 3.0 + s, Shutters::Red, true);
        for z in [-1.3, 1.3] {
            k.g.at(turn(v(s * hx, 1.95, z), -s * FRAC_PI_2));
            k.window(0.42, 0.54, 11.0 + s * 3.0 + z, Shutters::None, true);
        }
    }
    k.g.at(turn(v(0.0, 3.62, -hz), 0.0));
    k.window(0.34, 0.30, 8.0, Shutters::None, true);
    k.g.at(turn(v(0.0, 1.80, hz), PI));
    k.window(0.42, 0.54, 21.0, Shutters::None, false);
    k.g.at(turn(v(0.0, 0.29, -hz - 0.02), 0.0));
    k.door(0.44, 2.04, RED);
    k.g.home();
    k.wreath(v(0.0, 1.36, -hz - 0.10), 0.13);
    k.sconce(v(0.72, 2.08, -hz - 0.16));
    // A porch under a canopy.
    let p = Porch { half: 1.32, z0: -hz - 0.14, z1: -hz - 1.45, y: 0.28, top: 2.52, posts: &[-1.18, 1.18] };
    porch(&mut k, &p);
    canopy(&mut k, 1.45, -hz - 0.12, -hz - 1.72, 3.02, 2.58);
    roof.boards(&mut k, PLANK);
    roof.snow(&mut k, 0.40, &[(v(1.1, 4.3, 0.9), v(0.46, 1.6, 0.46))], (1100, 330));
    roof.icicles(&mut k, 24);
    chimney(&mut k, Vec2::new(1.1, 0.9), 0.36, 4.35, 6.1);
    stack(&mut k, -hx - 0.17, 0.0, 1.35, 6);
    drifts(&mut k, hx, hz, 1.35, 0.26);
    k.done(1.3, true)
}

/// A canopy on a beam with a pillow of snow: from the wall `z0` at height `y0` to `z1` at `y1`.
fn canopy(k: &mut Kit, half: f32, z0: f32, z1: f32, y0: f32, y1: f32) {
    let d = v(0.0, y1 - y0, z1 - z0);
    let up = Vec3::X.cross(d).normalize() * -1.0;
    let up = if up.y < 0.0 { -up } else { up };
    k.beam(v(-half + 0.05, y1 - 0.06, z1 + 0.40), v(half - 0.05, y1 - 0.06, z1 + 0.40), Vec2::new(0.055, 0.075), Vec3::Y, BEAM);
    let n = k.pick(6, 1);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = v(0.0, y0, z0) + d * t;
        k.stick(c - Vec3::X * half, c + Vec3::X * half, Vec2::new(d.length() * 0.485 / n as f32, 0.026), up, PLANK.seed(i as f32 * 2.1));
    }
    if k.near() {
        for i in 0..5 {
            let x = (i as f32 / 4.0 * 2.0 - 1.0) * (half - 0.12);
            k.stick(v(x, y0 - 0.09, z0), v(x, y1 - 0.09, z1 + 0.02), Vec2::new(0.032, 0.045), up, BEAM.seed(i as f32));
        }
    }
    let f = |p: Vec3| {
        let t = ((p.z - z0) / (z1 - z0)).clamp(-0.2, 1.3);
        let y = p.y - (y0 + (y1 - y0) * t) + 0.06 * smoothstep(0.7, 1.1, t);
        let th = 0.25 + 0.12 * (noise3(v(p.x * 1.4, 2.0, p.z * 1.4)) - 0.5);
        let ex = half - 0.04 + 0.10 * (noise3(v(p.z * 2.0, p.x.signum(), 1.0)) - 0.5);
        let z = z1 - 0.02 + 0.10 * (noise3(v(p.x * 1.7, 7.0, 0.0)) - 0.5);
        let q = v((p.x.abs() - ex).max(0.0), ((y - th * 0.5).abs() - th * 0.5 + 0.10).max(0.0), (z - p.z).max(0.0).max(p.z - z0 - 0.05));
        (q.length() - 0.13) * 0.85
    };
    let cell = k.pick(0.075, 0.12);
    let target = k.pick(320, 80);
    k.g.solid(&f, v(-half - 0.3, y1 - 0.4, z1 - 0.35), v(half + 0.3, y0 + 0.6, z0 + 0.25), cell, target, false, |_, _| SNOW);
    k.icicles(v(-half + 0.05, y1 - 0.05, z1 - 0.02), v(half - 0.05, y1 - 0.05, z1 - 0.02), 14, 0.30);
}

pub fn cabin_large(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (hx, hz) = (4.0, 5.0);
    let roof = Roof { ridge: 6.75, tan: 0.70, ex: hx + 0.80, ez: hz + 0.85, purlins: true };
    let front = vec![
        Open { c: 0.0, half: 0.60, lo: 0.24, hi: 2.4 },
        Open { c: -2.35, half: 0.62, lo: 0.9, hi: 2.4 },
        Open { c: 2.35, half: 0.62, lo: 0.9, hi: 2.4 },
        Open { c: -1.05, half: 0.46, lo: 3.9, hi: 5.1 },
        Open { c: 1.05, half: 0.46, lo: 3.9, hi: 5.1 },
    ];
    let side: Vec<Open> = [-2.3, 2.3].map(|c| Open { c, half: 0.55, lo: 1.05, hi: 2.55 }).to_vec();
    let back = vec![Open { c: -1.8, half: 0.55, lo: 1.2, hi: 2.4 }, Open { c: 1.8, half: 0.55, lo: 1.2, hi: 2.4 }];
    walls(
        &mut k,
        &[
            Wall { at: v(0.0, 0.0, -hz), yaw: 0.0, half: hx, gable: true, opens: front },
            Wall { at: v(0.0, 0.0, hz), yaw: PI, half: hx, gable: true, opens: back },
            Wall { at: v(-hx, 0.0, 0.0), yaw: FRAC_PI_2, half: hz, gable: false, opens: side.clone() },
            Wall { at: v(hx, 0.0, 0.0), yaw: -FRAC_PI_2, half: hz, gable: false, opens: side },
        ],
        13,
        &roof,
    );
    for s in [-1.0f32, 1.0] {
        k.g.at(turn(v(s * 2.35, 1.65, -hz), 0.0));
        k.window(0.57, 0.69, 4.0 + s, Shutters::Teal, true);
        k.g.at(turn(v(s * 1.05, 4.50, -hz), 0.0));
        k.window(0.41, 0.54, 14.0 + s, Shutters::None, true);
        for (i, z) in [-2.3, 2.3].into_iter().enumerate() {
            k.g.at(turn(v(s * hx, 1.80, z), -s * FRAC_PI_2));
            k.window(0.50, 0.69, 23.0 + s * 5.0 + i as f32, Shutters::None, i == 0);
        }
        k.g.at(turn(v(s * 1.8, 1.80, hz), PI));
        k.window(0.50, 0.54, 31.0 + s, Shutters::None, false);
    }
    k.g.at(turn(v(0.0, 0.34, -hz - 0.02), 0.0));
    k.door(0.54, 1.98, TEAL);
    k.g.home();
    k.wreath(v(0.0, 1.38, -hz - 0.10), 0.14);
    for s in [-1.0, 1.0] {
        k.sconce(v(s * 0.92, 2.06, -hz - 0.16));
    }
    // A porch along the whole facade, a balcony above it.
    let p = Porch { half: 3.35, z0: -hz - 0.14, z1: -hz - 1.65, y: 0.33, top: 2.92, posts: &[-3.15, -1.05, 1.05, 3.15] };
    porch(&mut k, &p);
    let (y, z0, z1) = (3.12, -hz - 0.14, -hz - 1.62);
    k.beam(v(-3.42, 2.99, p.z1 + 0.13), v(3.42, 2.99, p.z1 + 0.13), Vec2::new(0.07, 0.085), Vec3::Y, BEAM);
    let n = k.pick(8, 1);
    for i in 0..n {
        let w = 3.40 / n as f32;
        k.slat(v(-3.40 + w * (2 * i + 1) as f32, y, (z0 + z1) * 0.5), v(w * 0.96, 0.03, (z0 - z1) * 0.5), PLANK.seed(i as f32 * 1.3));
    }
    if k.near() {
        for i in 0..5 {
            let x = (i as f32 / 4.0 * 2.0 - 1.0) * 3.15;
            k.stub(v(x, 3.0, z0), v(0.0, 0.0, z1 - z0 - 0.10), 0.075, LOG.seed(i as f32), true);
        }
    }
    let (zr, foot, rail) = (z1 + 0.09, y + 0.12, y + 0.86);
    for x in [-3.3, -1.1, 1.1, 3.3] {
        k.slat(v(x, y + 0.46, zr), v(0.05, 0.48, 0.05), BEAM.seed(x));
        if k.near() {
            k.hat(v(x, y + 0.935, zr), 0.066, 0.075);
        }
    }
    for i in 0..3 {
        let x = -3.3 + 2.2 * i as f32;
        railing(&mut k, v(x, 0.0, zr), v(x + 2.2, 0.0, zr), foot, rail);
    }
    for s in [-1.0, 1.0] {
        railing(&mut k, v(s * 3.3, 0.0, zr), v(s * 3.3, 0.0, z0 - 0.05), foot, rail);
    }
    k.pillow(v(0.0, y + 0.025, (z0 + z1) * 0.5 + 0.02), 3.30, 0.64, 0.20, 8, 2);
    k.icicles(v(-3.3, y - 0.02, z1 - 0.01), v(3.3, y - 0.02, z1 - 0.01), 10, 0.30);
    roof.boards(&mut k, PLANK);
    roof.snow(&mut k, 0.46, &[(v(1.7, 6.0, 1.5), v(0.54, 2.0, 0.54))], (680, 240));
    roof.icicles(&mut k, 12);
    chimney(&mut k, Vec2::new(1.7, 1.5), 0.44, 5.85, 8.2);
    drifts(&mut k, hx, hz, 3.4, 0.30);
    k.done(1.5, true)
}

/// The chapel: log walls with a steep roof, and above the door a small tower with a belfry and a
/// spire.
pub fn chapel(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (hx, hz) = (3.0, 5.0);
    let roof = Roof { ridge: 6.45, tan: 1.02, ex: hx + 0.55, ez: hz + 0.45, purlins: true };
    let front = vec![Open { c: 0.0, half: 1.05, lo: 0.0, hi: 9.0 }];
    let side: Vec<Open> = [-2.4, 0.4, 3.2].map(|c| Open { c, half: 0.40, lo: 1.05, hi: 2.85 }).to_vec();
    // The walls face each other, so on the left the axis along the wall is reversed.
    let left: Vec<Open> = side.iter().map(|o| Open { c: -o.c, ..*o }).collect();
    walls(
        &mut k,
        &[
            Wall { at: v(0.0, 0.0, -hz), yaw: 0.0, half: hx, gable: true, opens: front },
            Wall { at: v(0.0, 0.0, hz), yaw: PI, half: hx, gable: true, opens: vec![] },
            Wall { at: v(-hx, 0.0, 0.0), yaw: FRAC_PI_2, half: hz, gable: false, opens: left },
            Wall { at: v(hx, 0.0, 0.0), yaw: -FRAC_PI_2, half: hz, gable: false, opens: side },
        ],
        11,
        &roof,
    );
    // Lancet windows: an ordinary box with coloured glass and a pointed top.
    for s in [-1.0f32, 1.0] {
        for (i, z) in [-2.4, 0.4, 3.2].into_iter().enumerate() {
            k.g.at(turn(v(s * hx, 1.95, z), -s * FRAC_PI_2));
            lancet(&mut k, 0.36, 0.86, i as f32 + s, 0.20);
        }
    }
    k.g.home();
    // The tower.
    let (t, z) = (1.12, -hz + 0.25);
    let (belfry, eave) = (7.15, 8.55);
    let lap = |k: &mut Kit, y0: f32, y1: f32, half: f32| {
        // Cladding of vertical boards with battens.
        let n = k.pick(7, 1);
        for f in 0..4 {
            k.g.at(turn(v(0.0, 0.0, z), f as f32 * FRAC_PI_2));
            for i in 0..n {
                let w = half / n as f32;
                let x = -half + w * (2 * i + 1) as f32;
                let paint = PLANK.seed(i as f32 * 1.7 + f as f32 * 9.0);
                k.slat(v(x, (y0 + y1) * 0.5, -half + 0.03), v(w * 0.98, (y1 - y0) * 0.5, 0.03), paint);
                if k.near() && i > 0 {
                    k.face(v(x - w, (y0 + y1) * 0.5, -half - 0.012), v(0.028, (y1 - y0) * 0.5, 0.016), BEAM.seed(i as f32));
                }
            }
        }
        k.g.home();
    };
    lap(&mut k, 0.0, belfry, t);
    for (y, h, o) in [(belfry, 0.075, 0.12), (4.55, 0.06, 0.07), (eave, 0.075, 0.10), (0.18, 0.22, 0.06)] {
        k.board(v(0.0, y, z), v(t + o, h, t + o), if y < 1.0 { STONE } else { BEAM.seed(y) });
        if y > 1.0 && y < eave {
            for f in 0..k.pick(4, 0) {
                k.g.at(turn(v(0.0, y + h - 0.01, z), f as f32 * FRAC_PI_2));
                k.pillow(v(0.0, 0.0, -t - o * 0.45), t + o, o * 0.62, 0.075, 3, 1);
            }
            k.g.home();
        }
    }
    // The belfry: posts with arches, a bell and a warm lamp inside.
    for (x, zz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        k.board(v(x * (t - 0.10), (belfry + eave) * 0.5, z + zz * (t - 0.10)), v(0.10, (eave - belfry) * 0.5, 0.10), TRIM.seed(x + zz * 2.0));
    }
    for f in 0..4 {
        k.g.at(turn(v(0.0, 0.0, z), f as f32 * FRAC_PI_2));
        for s in [-1.0f32, 1.0] {
            k.stick(v(s * (t - 0.18), eave - 0.62, -t + 0.10), v(s * 0.12, eave - 0.06, -t + 0.10), Vec2::new(0.05, 0.06), Vec3::Z, TRIM.seed(s));
        }
        railing(&mut k, v(-t + 0.18, 0.0, -t + 0.08), v(t - 0.18, 0.0, -t + 0.08), belfry + 0.12, belfry + 0.48);
    }
    k.g.at(turn(v(0.0, 0.0, z), 0.0));
    let sides = k.pick(14, 6);
    k.rod(v(-t, eave - 0.14, 0.0), v(t, eave - 0.14, 0.0), 0.05, 6, BEAM);
    let bell: Vec<Vec2> = [(0.30, -0.02), (0.285, 0.03), (0.23, 0.12), (0.19, 0.27), (0.175, 0.38), (0.11, 0.46), (0.0, 0.49)].map(|(r, y)| Vec2::new(r, eave - 0.72 + y)).to_vec();
    k.g.lathe(&bell, sides, BRASS);
    k.g.lathe(&[Vec2::new(0.0, eave - 0.60), Vec2::new(0.27, eave - 0.72)], sides, DARK);
    k.ball(v(0.0, eave - 0.78, 0.0), 0.055, 6, IRON);
    k.ball(v(0.0, belfry + 0.30, 0.0), 0.085, 8, glow(Material::new(0.34, 0.17, 0.056, 0.5), 15.0));
    // The spire: faceted, with rows of shingles and snow on the lee faces.
    k.g.home();
    spire(&mut k, v(0.0, eave + 0.06, z), t + 0.34, 11.42 - eave);
    // The cross.
    let c = v(0.0, 11.40, z);
    k.slat(c + v(0.0, 0.30, 0.0), v(0.022, 0.32, 0.022), BRASS);
    k.slat(c + v(0.0, 0.40, 0.0), v(0.14, 0.020, 0.020), BRASS);
    k.ball(c + v(0.0, 0.02, 0.0), 0.065, 8, BRASS);
    // The entrance: a door, a round window, a lantern, a canopy.
    k.g.at(turn(v(0.0, 0.30, z - t - 0.02), 0.0));
    k.door(0.52, 2.0, RED);
    k.g.home();
    rose(&mut k, v(0.0, 5.55, z - t), 0.46);
    k.g.at(turn(v(0.0, 3.68, z - t - 0.03), 0.0));
    lancet(&mut k, 0.30, 0.50, 7.0, 0.05);
    k.g.home();
    k.sconce(v(-0.86, 2.05, z - t));
    k.sconce(v(0.86, 2.05, z - t));
    canopy(&mut k, 1.05, z - t, z - t - 1.0, 2.98, 2.62);
    for s in [-1.0, 1.0] {
        k.beam(v(s * 0.88, 2.05, z - t - 0.02), v(s * 0.88, 2.60, z - t - 0.60), Vec2::new(0.04, 0.04), Vec3::X, BEAM);
    }
    for i in 0..3 {
        k.board(v(0.0, 0.22 - 0.09 * i as f32, z - t - 0.28 - 0.30 * i as f32), v(0.95 + 0.12 * i as f32, 0.05, 0.30), STONE.seed(i as f32));
    }
    roof.boards(&mut k, PLANK);
    roof.snow(&mut k, 0.34, &[(v(0.0, 6.0, z), v(t + 0.10, 3.0, t + 0.10))], (950, 230));
    roof.icicles(&mut k, 18);
    drifts(&mut k, hx, hz, 1.6, 0.30);
    k.done(1.4, true)
}

/// A lancet window with coloured tracery, facing −Z.
fn lancet(k: &mut Kit, w: f32, h: f32, seed: f32, deep: f32) {
    let near = k.near();
    let spring = h - w * 1.25;
    // The outline: counter-clockwise from the bottom left as seen from outside (−Z).
    let arch = |t: f32| {
        // t 0..1 runs along the arch from the right springing to the apex and down.
        let u = t * 2.0 - 1.0;
        let y = (1.0 - u.abs().powf(1.7)).max(0.0);
        Vec2::new(-u * w, spring + (h - spring) * y)
    };
    let m = k.pick(6, 2);
    let mut rim = vec![Vec2::new(w, -h), Vec2::new(-w, -h)];
    rim.extend((0..=m).rev().map(|i| arch(i as f32 / m as f32)).map(|p| Vec2::new(p.x, p.y)));
    let face = |k: &mut Kit, z: f32, s: f32, m: &dyn Fn(Vec2) -> Material| {
        let c = Vec2::new(0.0, -h * 0.15);
        let mid = k.g.vert(v(c.x, c.y, z), Vec3::NEG_Z, &m(c));
        let ids: Vec<u32> = rim.iter().map(|p| { let q = c + (*p - c) * s; k.g.vert(v(q.x, q.y, z), Vec3::NEG_Z, &m(q)) }).collect();
        for i in 0..ids.len() {
            k.g.m.indices.extend([mid, ids[i], ids[(i + 1) % ids.len()]]);
        }
    };
    // The wall above the arch: a board behind the frame.
    k.slat(v(0.0, 0.0, if near { 0.03 } else { 0.07 - deep }), v(w + 0.06, h + 0.06, 0.03), BEAM.seed(seed));
    if !near {
        face(k, -deep, 1.0, &|_| glow(Material::new(0.33, 0.16, 0.055, 0.5), 14.0));
        return;
    }
    // The panes: diamonds in three colours, each in a flat tone of its own.
    let tint = [v(0.36, 0.17, 0.05), v(0.36, 0.085, 0.030), v(0.30, 0.20, 0.09), v(0.10, 0.17, 0.13)];
    let inside = |p: Vec2| p.x.abs() <= w * 1.02 && p.y >= -h * 1.02 && (p.y <= spring || { let u = (p.x / w).abs(); p.y <= spring + (h - spring) * (1.0 - u.powf(1.7)) * 1.02 });
    face(k, -0.02, 1.0, &|_| glow(Material::new(0.20, 0.10, 0.035, 0.5), 9.0));
    let (nx, ny) = (3, (h * 2.0 / 0.21).round() as i32);
    for j in 0..ny {
        for i in 0..nx {
            let (sx, sy) = (w * 2.0 / nx as f32, h * 2.0 / ny as f32);
            let c = Vec2::new(-w + sx * (i as f32 + 0.5), -h + sy * (j as f32 + 0.5));
            let q = [Vec2::new(0.46, 0.0), Vec2::new(0.0, -0.46), Vec2::new(-0.46, 0.0), Vec2::new(0.0, 0.46)].map(|d| c + d * Vec2::new(sx, sy) * 1.02);
            if q.iter().all(|p| inside(*p)) {
                let t = tint[((hash1(seed * 7.0 + (i * 5 + j * 3) as f32) * 4.0) as usize).min(3)];
                k.g.poly(&q.map(|p| v(p.x, p.y, -0.035)), glow(Material { albedo: t, ..Material::new(0.0, 0.0, 0.0, 0.35) }, 15.0));
            }
        }
    }
    // A stone frame along the outline.
    let n = rim.len();
    let path: Vec<Vec3> = (0..=n).map(|i| { let p = rim[i % n]; v(p.x * 1.10, p.y * 1.04, -deep) }).collect();
    for e in path.windows(2) {
        k.stick(e[0], e[1] + (e[1] - e[0]).normalize() * 0.03, Vec2::new(0.045, deep), Vec3::Z, TRIM.seed(e[0].x + e[0].y));
    }
    k.board(v(0.0, -h - 0.07, -deep - 0.02), v(w + 0.12, 0.035, deep), TRIM.seed(1.0));
    k.pillow(v(0.0, -h - 0.035, -deep * 1.5), w + 0.10, 0.09, 0.08, 3, 1);
}

/// A round rose window.
fn rose(k: &mut Kit, c: Vec3, r: f32) {
    let n = k.pick(16, 8);
    let ring = |q: f32, z: f32| -> Vec<Vec3> { (0..n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU; c + v(a.cos() * r * q, a.sin() * r * q, z) }).collect() };
    let lit = |t: Vec3, e: f32| glow(Material { albedo: t, ..Material::new(0.0, 0.0, 0.0, 0.4) }, e);
    let (inner, mid, outer) = (ring(0.34, -0.03), ring(0.62, -0.03), ring(1.0, -0.03));
    let mut core = inner.clone();
    core.reverse();
    k.g.poly(&core, lit(v(0.36, 0.20, 0.07), 15.0));
    for i in 0..n {
        let j = (i + 1) % n;
        let t = if i / 2 % 2 == 0 { v(0.36, 0.085, 0.030) } else { v(0.36, 0.17, 0.05) };
        k.g.poly(&[mid[j], mid[i], inner[i], inner[j]], lit(t, 14.0));
        k.g.poly(&[outer[j], outer[i], mid[i], mid[j]], lit(if i / 2 % 2 == 0 { v(0.30, 0.20, 0.09) } else { v(0.10, 0.17, 0.13) }, 13.0));
    }
    let hoop: Vec<Vec3> = (0..=n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU; c + v(a.cos() * r, a.sin() * r, -0.05) }).collect();
    k.g.tube(&hoop, &[0.055], k.pick(6, 3), TRIM);
    if k.near() {
        let hoop: Vec<Vec3> = hoop.iter().map(|p| c + (*p - c) * v(0.34, 0.34, 1.0)).collect();
        k.g.tube(&hoop, &[0.022], 4, TRIM.seed(2.0));
        for i in 0..8 {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            let d = v(a.cos(), a.sin(), 0.0) * r;
            k.stick(c + d * 0.34 - Vec3::Z * 0.05, c + d - Vec3::Z * 0.05, Vec2::new(0.016, 0.016), Vec3::Z, TRIM.seed(a));
        }
    }
}

/// The spire of the tower: eight faces from a square to the tip, rows of shingles, snow.
fn spire(k: &mut Kit, c: Vec3, half: f32, h: f32) {
    let rows = k.pick(10, 3);
    // The cross-section: a square at the bottom, an octagon above; at the base the faces flare
    // outwards.
    let ring = |t: f32, grow: f32| -> [Vec3; 8] {
        let r = half * (1.0 - t).powf(1.0) * (0.80 + 0.20 * (1.0 - t).powi(6)) + grow;
        let cut = 0.42 + 0.0 * t;
        [(1.0, cut), (cut, 1.0), (-cut, 1.0), (-1.0, cut), (-1.0, -cut), (-cut, -1.0), (cut, -1.0), (1.0, -cut)].map(|(x, z)| c + v(x * r, h * t, z * r))
    };
    let tile = crate::geo::Paint::new(Material::new(0.075, 0.046, 0.034, 0.8), Material::new(0.175, 0.105, 0.070, 0.8), v(5.0, 5.0, 5.0));
    let mut under = ring(0.0, 0.0).to_vec();
    under.rotate_left(1);
    k.g.poly(&under, PLANK);
    for j in 0..rows {
        let (t0, t1) = (j as f32 / rows as f32, (j + 1) as f32 / rows as f32);
        // The lower edge of a row overhangs the one before.
        let (a, b) = (ring(t0, k.pick(0.035, 0.0)), ring(t1, 0.0));
        let low = ring(t0, 0.0);
        for i in 0..8 {
            let n = (i + 1) % 8;
            // A row is white where snow holds: every other shingle is different.
            let paint = tile.seed((j * 9 + i) as f32);
            if j + 1 == rows {
                k.g.poly(&[a[n], a[i], b[i]], paint);
            } else {
                k.g.poly(&[a[n], a[i], b[i], b[n]], paint);
            }
            if k.near() {
                k.g.poly(&[low[n], low[i], a[i], a[n]], paint);
            }
        }
    }
    // Snow in slabs: the field is "the spire raised by the thickness", thinned with noise.
    let f = |p: Vec3| {
        let q = p - c;
        let t = (q.y / h).clamp(0.0, 1.0);
        let r = half * (1.0 - t) * (0.80 + 0.20 * (1.0 - t).powi(6));
        let (x, z) = (q.x.abs(), q.z.abs());
        let d = (x.max(z) - r).max((x + z) * 0.7042 - r) * 0.90;
        // Where the noise is low the snow surface goes under the shingles, leaving patches with a
        // soft edge.
        let n = 0.7 * noise3(p * v(1.3, 0.8, 1.3) + 3.0) + 0.3 * noise3(p * v(3.0, 1.8, 3.0));
        let th = 0.17 * smoothstep(0.30, 0.66, n + 0.30 * smoothstep(0.22, 0.0, t)) * (1.0 - smoothstep(0.80, 1.0, t)) - 0.045;
        smax(d - th, (-q.y - 0.04).max(q.y - h * 0.97), 0.05) * 0.70
    };
    let (cell, target) = k.pick((0.080, 700), (0.13, 110));
    k.g.solid(&f, c + v(-half - 0.2, -0.2, -half - 0.2), c + v(half + 0.2, h + 0.1, half + 0.2), cell, target, false, |_, _| SNOW);
}

/// The lower lift station: a platform, a canopy on trusses, the drive wheel, the operator's booth. The line
/// leaves towards +Z.
pub fn station(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let roof = Roof { ridge: 6.35, tan: 0.42, ex: 3.35, ez: 5.15, purlins: false };
    // Foundation and platform.
    k.board(v(0.0, 0.10, 0.0), v(3.0, 0.16, 5.0), STONE);
    let n = k.pick(16, 1);
    for i in 0..n {
        let w = 5.0 / n as f32;
        k.slat(v(0.0, 0.28, -5.0 + w * (2 * i + 1) as f32), v(2.92, 0.03, w * 0.96), PLANK.seed(i as f32 * 1.1));
    }
    // Posts, beams, trusses.
    for z in [-4.6, -1.5, 1.5, 4.6] {
        for s in [-1.0f32, 1.0] {
            k.board(v(s * 2.75, 2.55, z), v(0.12, 2.30, 0.12), BEAM.seed(s + z));
            k.slat(v(s * 2.75, 0.42, z), v(0.17, 0.14, 0.17), IRON);
            if k.near() {
                k.beam(v(s * 2.75, 3.75, z), v(s * 1.75, 4.88, z), Vec2::new(0.055, 0.07), Vec3::Z, BEAM.seed(z));
                for e in [-1.0f32, 1.0] {
                    if (z + e * 0.9).abs() < 4.7 {
                        k.beam(v(s * 2.75, 4.0, z), v(s * 2.75, 4.86, z + e * 0.86), Vec2::new(0.05, 0.06), Vec3::X, BEAM.seed(z + e));
                    }
                }
            }
        }
        k.board(v(0.0, 4.93, z), v(3.0, 0.10, 0.09), BEAM.seed(z + 3.0));
        if k.near() {
            k.board(v(0.0, 5.55, z), v(0.07, 0.62, 0.07), BEAM.seed(z + 5.0));
            for s in [-1.0, 1.0] {
                k.beam(v(0.0, 6.10, z), v(s * 2.9, 4.98, z), Vec2::new(0.05, 0.075), Vec3::Z, BEAM.seed(z + s));
                k.beam(v(0.0, 5.05, z), v(s * 1.45, 5.55, z), Vec2::new(0.04, 0.05), Vec3::Z, BEAM.seed(z + s * 2.0));
            }
        }
    }
    for s in [-1.0, 1.0] {
        k.board(v(s * 2.75, 4.92, 0.0), v(0.10, 0.10, 5.0), BEAM.seed(s * 9.0));
    }
    roof.boards(&mut k, PLANK);
    roof.snow(&mut k, 0.42, &[], (1300, 320));
    roof.icicles(&mut k, 26);
    // The drive wheel: the cable enters at a height of 4.2 at x = ±2 in the plane z = 1.
    let hub = v(0.0, 4.2, 1.0);
    let steel = Material::new(0.20, 0.055, 0.030, 0.45);
    let m = k.pick(36, 12);
    let hoop = |r: f32, y: f32| -> Vec<Vec3> { (0..=m).map(|i| { let a = -(i as f32) / m as f32 * std::f32::consts::TAU; hub + v(a.cos() * r, y, a.sin() * r) }).collect() };
    k.g.tube(&hoop(1.95, 0.0), &[0.055], k.pick(6, 4), IRON);
    if k.near() {
        for y in [-0.075, 0.075] {
            k.g.tube(&hoop(1.99, y), &[0.028], 5, steel);
        }
        let grey = Material::new(0.09, 0.085, 0.085, 0.45);
        k.g.tube(&hoop(2.0, 0.0), &[0.022], 4, grey);
    }
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let d = v(a.cos(), 0.0, a.sin());
        k.beam(hub + d * 0.18, hub + d * 1.93, Vec2::new(0.035, 0.050), Vec3::Y, steel);
    }
    let s = k.pick(14, 6);
    k.g.at(turn(hub, 0.0));
    k.g.lathe(&[Vec2::new(0.0, -0.22), Vec2::new(0.26, -0.22), Vec2::new(0.26, 0.10), Vec2::new(0.16, 0.10), Vec2::new(0.16, 0.74), Vec2::new(0.0, 0.74)], s, steel);
    k.g.home();
    k.board(hub + v(0.0, 0.62, 0.0), v(0.55, 0.12, 0.85), IRON);
    k.board(hub + v(0.0, 0.60, -1.25), v(0.30, 0.22, 0.42), Material::new(0.12, 0.17, 0.15, 0.5));
    // The drive mast, up from the platform.
    k.board(v(0.0, 2.15, 1.0), v(0.17, 1.86, 0.17), steel);
    // The operator's booth.
    let (bx, bz) = (-1.55, -3.35);
    booth(&mut k, v(bx, 0.30, bz));
    // Queue railings and a plate.
    for x in [0.2, 1.3, 2.4] {
        k.rod(v(x, 0.3, -4.4), v(x, 1.25, -4.4), 0.032, 6, IRON);
        k.rod(v(x, 0.3, -2.2), v(x, 1.25, -2.2), 0.032, 6, IRON);
        k.rod(v(x, 1.22, -4.4), v(x, 1.22, -2.2), 0.028, 6, Material::new(0.42, 0.075, 0.035, 0.5));
        k.rod(v(x, 0.78, -4.4), v(x, 0.78, -2.2), 0.020, 5, IRON);
    }
    // Lamps under the canopy.
    for (x, z) in [(1.2, -4.95), (-1.2, 4.6), (1.2, 4.6)] {
        k.rod(v(x, 4.85, z), v(x, 4.52, z), 0.010, 4, IRON);
        k.g.at(turn(v(x, 4.36, z), 0.0));
        let n = k.pick(10, 5);
        k.g.lathe(&[Vec2::new(0.17, 0.08), Vec2::new(0.05, 0.17), Vec2::new(0.0, 0.18)], n, Material::new(0.05, 0.10, 0.085, 0.45));
        k.g.lathe(&[Vec2::new(0.0, 0.075), Vec2::new(0.17, 0.08)], n, Material::new(0.30, 0.24, 0.17, 0.5));
        k.ball(v(0.0, 0.035, 0.0), 0.055, 8, glow(Material::new(0.34, 0.18, 0.062, 0.4), 16.0));
        k.g.home();
    }
    // The sign on the facade.
    k.board(v(0.0, 5.42, -5.24), v(1.25, 0.26, 0.035), RED.seed(4.0));
    if k.near() {
        for y in [-0.24, 0.24] {
            k.slat(v(0.0, 5.42 + y, -5.275), v(1.25, 0.018, 0.012), TRIM);
        }
        crate::props::drawing(&mut k, crate::props::GONDOLA, v(0.0, 5.41, -5.28), 0.36, Material::new(0.80, 0.74, 0.62, 0.6));
        k.pillow(v(0.0, 5.675, -5.24), 1.27, 0.06, 0.08, 8, 1);
    }
    let edge = |k: &mut Kit, a: Vec3, b: Vec3| {
        let n = k.pick(9, 3);
        let path: Vec<Vec3> = (0..=n).map(|i| a.lerp(b, i as f32 / n as f32)).collect();
        k.drift(&path, |u| 0.30 * (1.0 - (2.0 * u - 1.0).abs().powi(6)), 0.9);
    };
    edge(&mut k, v(3.0, 0.0, -5.0), v(3.0, 0.0, 5.0));
    edge(&mut k, v(-3.0, 0.0, 5.0), v(-3.0, 0.0, -5.0));
    k.done(1.4, true)
}

fn booth(k: &mut Kit, c: Vec3) {
    let (w, h, d) = (0.95, 2.25, 1.0);
    let n = k.pick(6, 1);
    for f in 0..4 {
        k.g.at(turn(c, f as f32 * FRAC_PI_2));
        let (half, off) = if f % 2 == 0 { (w, d) } else { (d, w) };
        let glass = f != 2;
        let top = if glass { 0.98 } else { h };
        for i in 0..n {
            let q = half / n as f32;
            k.slat(v(-half + q * (2 * i + 1) as f32, top * 0.5, -off + 0.03), v(q * 0.97, top * 0.5, 0.03), TEAL.seed(i as f32 + f as f32 * 7.0));
        }
        if glass {
            k.g.poly(&[v(half - 0.05, 0.98, -off + 0.05), v(-half + 0.05, 0.98, -off + 0.05), v(-half + 0.05, 2.0, -off + 0.05), v(half - 0.05, 2.0, -off + 0.05)], glow(Material::new(0.33, 0.165, 0.055, 0.4), 13.0));
            k.slat(v(0.0, 2.12, -off + 0.03), v(half, 0.13, 0.035), TEAL.seed(40.0));
            k.slat(v(0.0, 0.98, -off - 0.03), v(half + 0.02, 0.025, 0.07), TRIM);
            k.slat(v(0.0, 1.50, -off + 0.03), v(0.020, 0.52, 0.025), TRIM);
            if k.near() && f == 0 {
                // The operator's silhouette in a warm window.
                let s = glow(Material::new(0.05, 0.022, 0.010, 0.9), 3.0);
                k.blob(v(0.36, 1.36, -off + 0.04), v(0.11, 0.13, 0.012), 8, s);
                k.blob(v(0.36, 1.08, -off + 0.04), v(0.20, 0.20, 0.012), 8, s);
            }
        }
        k.board(v(half, h * 0.5, -off), v(0.045, h * 0.5, 0.045), TRIM.seed(f as f32));
    }
    k.g.at(turn(c, 0.0));
    k.board(v(0.0, h + 0.03, 0.0), v(w + 0.18, 0.045, d + 0.18), BEAM);
    k.g.home();
}
