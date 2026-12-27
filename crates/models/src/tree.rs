//! A snowy fir of height 1. The shape of the boughs, the lean and the tufts come from `fir()` in
//! the reference: drooping tiers of boughs, a pillow of snow on top, dark needles with a ragged
//! edge below.
use crate::{
    geo::{Geo, Paint, bake_ao, finish, hash1, lerp},
    sdf::*,
};
use core3d::{
    mesh::*,
    noise::{Rng, noise3},
};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// The colour of needles without snow: the shader returns to it where there is less snow than the
/// threshold.
pub const NEEDLE: Vec3 = v(0.034, 0.054, 0.036);
const SNOW: Material = Material { albedo: v(0.88, 0.91, 0.95), roughness: 0.85, snow: 1.0, emissive: 0.0, sheen: 0.0, sss: 0.30 };
const BARK: Paint = Paint::new(Material::new(0.10, 0.056, 0.034, 0.85), Material::new(0.19, 0.115, 0.075, 0.85), v(60.0, 9.0, 60.0));
fn needles(tone: f32) -> Material {
    let mut m = Material::new(0.0, 0.0, 0.0, 0.85);
    m.albedo = v(0.036, 0.070, 0.055).lerp(v(0.074, 0.104, 0.058), tone);
    m.sheen = 0.15;
    m
}

struct Spec {
    /// Radius of the lower boughs and the share of the height where they begin.
    radius: f32,
    base: f32,
    /// Spacing of the tiers and the number of boughs per tier.
    step: f32,
    count: f32,
    /// Bend of the trunk, droop of the boughs, thickness of the snow, tone of the needles.
    crook: f32,
    droop: f32,
    puff: f32,
    tone: f32,
    /// Above this share of the height the tree is dry.
    dry: f32,
}
const SPECS: [Spec; core3d::scene::TREE_VARIANTS] = [
    Spec { radius: 0.170, base: 0.085, step: 0.050, count: 5.2, crook: 0.006, droop: 0.62, puff: 1.00, tone: 0.35, dry: 2.0 }, // slender
    Spec { radius: 0.222, base: 0.070, step: 0.060, count: 5.6, crook: 0.008, droop: 0.52, puff: 1.05, tone: 0.55, dry: 2.0 }, // wide
    Spec { radius: 0.198, base: 0.095, step: 0.053, count: 5.4, crook: 0.050, droop: 0.58, puff: 0.95, tone: 0.20, dry: 2.0 }, // crooked
    Spec { radius: 0.238, base: 0.060, step: 0.082, count: 5.0, crook: 0.012, droop: 0.42, puff: 1.35, tone: 0.90, dry: 2.0 }, // young
    Spec { radius: 0.190, base: 0.110, step: 0.054, count: 5.0, crook: 0.020, droop: 0.66, puff: 0.80, tone: 0.10, dry: 0.80 }, // dry top
    Spec { radius: 0.186, base: 0.075, step: 0.056, count: 5.6, crook: 0.014, droop: 0.98, puff: 1.80, tone: 0.45, dry: 2.0 }, // under heavy snow
];

/// One bough: a point on the trunk, a direction, sizes.
#[derive(Clone, Copy)]
struct Paw {
    root: Vec3,
    dir: Vec3,
    side: Vec3,
    len: f32,
    wide: f32,
    droop: f32,
    curl: f32,
    puff: f32,
    /// The share of the bough's width that is under snow.
    cover: f32,
    thick: f32,
    seed: f32,
    phase: u8,
    tone: f32,
}
impl Paw {
    fn spine(&self, u: f32) -> Vec3 {
        let x = u * self.len;
        self.root + self.dir * x + Vec3::Y * (-self.droop * x + self.curl * x * u * u) + self.side * (0.22 * self.len * (hash1(self.seed) - 0.5) * u * u)
    }
    /// Half width of the bed of needles; the left and right sides are uneven in their own ways.
    fn half(&self, u: f32, s: f32) -> f32 {
        let lobe = 0.72 + 0.56 * noise3(v(u * 3.4 + self.seed * 1.7, s * 3.0 + self.seed, 4.0));
        self.wide * self.len * lobe * (u + 0.02).sqrt() * (1.22 - u * 0.98).max(0.0)
    }
    /// A point of the bed: the edges of the bough droop.
    fn bed(&self, u: f32, w: f32) -> Vec3 {
        let h = self.half(u, w.signum());
        self.spine(u) + self.side * (w * h) - Vec3::Y * (h * 0.42 * w * w)
    }
    /// The top of the snow pillow: v = −1..1 across. It is narrower than the bed, with a rounded,
    /// uneven edge.
    fn snow(&self, u: f32, w: f32) -> Vec3 {
        let e = w.abs();
        let lump = 0.62 + 0.76 * noise3(v(u * 3.7 + self.seed, w * 1.9 + self.seed * 3.0, 0.0));
        let dome = (1.0 - e.powf(2.4)).max(0.0).powf(0.55);
        let along = (1.0 - ((u - 0.40) / 0.62).abs().powf(3.0)).max(0.0).powf(0.6);
        let inset = self.cover * (0.70 + 0.55 * hash1(self.seed + (u * 7.0).round() * 1.3 + w.signum()));
        let b = self.bed(u * 0.95, w * inset);
        // Ridges across the bough: the snow lies in lumps between the twigs.
        let clump = 0.80 + 0.32 * (u * 12.0 + self.seed + 1.3 * w).sin();
        b + Vec3::Y * (self.puff * (1.0 - 0.45 * u) * lump * clump * dome * along + self.puff * 0.10 * (1.0 - e))
    }
}

struct Trunk {
    crook: f32,
    a: f32,
    b: f32,
}
impl Trunk {
    fn at(&self, y: f32) -> Vec3 {
        let k = self.crook;
        // The bend starts from zero at the ground, and the top returns to vertical.
        v(k * ((y * 3.6 + self.a).sin() - self.a.sin()), y, k * ((y * 3.1 + self.b).sin() - self.b.sin()))
    }
}

fn paws(s: &Spec, trunk: &Trunk, rng: &mut Rng) -> Vec<Vec<Paw>> {
    let mut out = Vec::new();
    let mut y = s.base;
    let mut turn = rng.f() * TAU;
    while y < 0.975 {
        let rl = s.radius * (1.0 - y).powf(0.76) * (0.88 + 0.26 * rng.f());
        let n = (s.count - 1.2 + (rl * 24.0).min(4.6)).floor().max(4.0) as usize;
        let mut level = Vec::new();
        for i in 0..n {
            let a = turn + (i as f32 + 0.5 * (rng.f() - 0.5)) / n as f32 * TAU;
            let len = (rl * rng.range(0.60, 1.18)).clamp(0.020, 0.235);
            let dir = v(a.cos(), 0.0, a.sin());
            level.push(Paw {
                root: trunk.at((y + (rng.f() - 0.5) * s.step * 1.1).clamp(0.03, 0.985)),
                dir,
                side: v(-dir.z, 0.0, dir.x),
                len,
                wide: 0.37 * (8.5 / n as f32).min(1.25) * rng.range(0.85, 1.2),
                droop: s.droop * rng.range(0.82, 1.28),
                curl: 0.20 * rng.range(0.2, 1.4) * s.droop.min(0.7) / 0.6,
                puff: s.puff * (0.0050 + 0.150 * len) * rng.range(0.75, 1.3),
                cover: rng.range(0.62, 0.92) * s.puff.clamp(0.9, 1.15),
                thick: 0.0035 + 0.105 * len,
                seed: rng.f() * 97.0,
                phase: (rng.f() * 255.0) as u8,
                tone: (s.tone + 0.5 * (rng.f() - 0.5)).clamp(0.0, 1.0),
            });
        }
        out.push(level);
        turn += TAU / n as f32 * 0.5 + rng.f() * 0.7;
        y += s.step * (1.0 - 0.42 * y) * rng.range(0.92, 1.08);
    }
    out
}

/// A fir. `lod`: 0 up close, 1 middle distance, 2 far away.
pub fn tree(variant: u8, lod: u8) -> MeshData {
    let s = &SPECS[variant as usize % SPECS.len()];
    let mut rng = Rng(0x51ab ^ (variant as u32) << 9);
    let trunk = Trunk { crook: s.crook, a: rng.f() * TAU, b: rng.f() * TAU };
    let levels = paws(s, &trunk, &mut rng);
    let mut g = Geo::default();

    // A trunk that widens at the ground.
    let (sides, segs) = [(7, 9), (5, 4), (3, 1)][lod as usize];
    let top = if s.dry < 1.0 { 0.985 } else { 0.965 };
    let path: Vec<Vec3> = (0..=segs).map(|i| trunk.at(-0.02 + (top + 0.02) * i as f32 / segs as f32)).collect();
    let rad: Vec<f32> = path.iter().map(|p| 0.0165 * (1.0 - p.y).max(0.02).powf(0.8) + 0.010 * (-(p.y.max(0.0)) * 40.0).exp()).collect();
    g.tube(&path, &rad, sides, BARK.seed(variant as f32));
    // A dark core closes the gaps between the boughs near the trunk.
    let live = s.dry.min(0.93);
    let (cs, cn) = [(9, 6), (6, 3), (3, 1)][lod as usize];
    let core: Vec<Vec3> = (0..=cn).map(|i| trunk.at(s.base * 0.8 + (live - s.base * 0.8) * i as f32 / cn as f32)).collect();
    let mut dark = needles(s.tone);
    dark.albedo *= 0.55;
    g.tube_with(&core, |i, a| s.radius * 0.24 * (1.0 - core[i].y / live).max(0.0).powf(0.85) * (0.75 + 0.5 * hash1(i as f32 * 3.0 + (a * cs as f32).round())), cs, |_, _| dark, None);
    g.m.vertices.iter_mut().for_each(|v| v.params[3] = unorm(0.35));
    // A mound of snow at the roots.
    if lod < 2 {
        let k = [10, 6][lod as usize];
        g.lathe(&[Vec2::new(0.085, -0.022), Vec2::new(0.052, 0.004), Vec2::new(0.022, 0.026), Vec2::new(0.0, 0.034)], k, SNOW);
        let from = g.m.vertices.len() - (k + 1) * 6;
        for q in &mut g.m.vertices[from..] {
            let p = Vec3::from(q.pos);
            let n = (v(p.x, 0.0, p.z).normalize_or_zero() * 0.55 + Vec3::Y).normalize() * 127.0;
            q.normal[..3].copy_from_slice(&[n.x as i8, n.y as i8, n.z as i8]);
        }
    }

    for (li, level) in levels.iter().enumerate() {
        let y = level[0].root.y;
        if y > s.dry {
            dry_ring(&mut g, level, lod);
            continue;
        }
        // The lower the tier, the less light reaches it.
        let depth = 0.62 + 0.38 * smoothstep(0.0, 0.85, y);
        match lod {
            0 | 1 => level.iter().for_each(|p| paw(&mut g, p, depth, lod, li * 100 > levels.len() * if lod == 0 { 52 } else { 45 })),
            _ if y > 0.60 && li % 3 == 2 => {}
            _ => tier(&mut g, level, depth, &trunk, s),
        }
    }
    // The crown: a cap of snow on the leader.
    if s.dry > 1.0 {
        let (a, b) = (trunk.at(0.945), trunk.at(1.0));
        let mut m = SNOW;
        m.snow = 0.8;
        let from = g.m.vertices.len();
        g.tube(&[a, a.lerp(b, 0.45), b], &[0.0055 * s.puff.min(1.4), 0.0042 * s.puff.min(1.4), 0.0], [6, 4, 3][lod as usize], m);
        g.m.vertices[from..].iter_mut().for_each(|v| v.wind[1] = 60);
    }
    for v in &mut g.m.vertices {
        v.wind[0] = unorm(v.pos[1].max(0.0).powf(1.6));
    }
    if lod == 0 {
        bake_ao(&mut g.m, 0.10, false, 20, 0.42);
    }
    finish(&mut g.m);
    g.m
}

/// A normal blended towards a sphere around the crown: light falls on the whole fir rather than on
/// each face.
fn soft(n: Vec3, p: Vec3, root: Vec3, k: f32) -> Vec3 {
    let out = v(p.x - root.x, 0.0, p.z - root.z).normalize_or(Vec3::Y);
    n.lerp((out * 0.85 + Vec3::Y * 0.55).normalize(), k).normalize_or(Vec3::Y)
}

fn paw(g: &mut Geo, p: &Paw, depth: f32, lod: u8, small: bool) {
    let (nu, nv) = if lod == 1 { (2, 2) } else if small { (2, 4) } else if p.len > 0.13 { (5, 4) } else { (4, 4) };
    let from = g.m.vertices.len();
    // The snow pillow.
    let us = |i: usize| if nu == 2 && lod == 0 { [0.06, 0.52, 1.0][i] } else if nu == 2 { [0.04, 0.55, 1.0][i] } else { (i as f32 / nu as f32).powf(0.85) * 0.98 + 0.02 };
    let grid = |i: usize, j: usize| if i == nu { p.snow(1.0, 0.0) } else { p.snow(us(i), j as f32 / nv as f32 * 2.0 - 1.0) };
    let mut idx = vec![[0u32; 5]; nu + 1];
    for (i, row) in idx.iter_mut().enumerate() {
        for (j, id) in row.iter_mut().enumerate().take(nv + 1) {
            let (q, w) = (grid(i, j), j as f32 / nv as f32 * 2.0 - 1.0);
            let du = grid((i + 1).min(nu), j) - grid(i.saturating_sub(1), j);
            let dv = grid(i.min(nu - 1), (j + 1).min(nv)) - grid(i.min(nu - 1), j.saturating_sub(1));
            let mut n = dv.cross(du).normalize_or(Vec3::Y);
            if n.y < 0.0 {
                n = -n;
            }
            // The edge faces sideways and forward: light wraps around the pillow.
            let u = us(i.min(nu));
            n = (n + p.side * w * w * w * 0.9 + p.dir * smoothstep(0.7, 1.0, u) * 0.9).normalize();
            let edge = (w.abs()).max(smoothstep(0.6, 1.1, u));
            let mut m = lerp(&SNOW, &needles(p.tone), 0.16 * smoothstep(0.7, 1.0, edge));
            m.snow = 1.0 - 0.42 * edge * edge;
            m.sss = 0.30;
            let k = g.vert(q, soft(n, q, p.root, 0.30), &m);
            let ao = depth * mix(0.45, 1.0, smoothstep(0.0, 0.55, u)) * mix(1.0, 0.80, smoothstep(0.6, 1.0, w.abs()));
            let vtx = &mut g.m.vertices[k as usize];
            vtx.params[3] = unorm(ao);
            vtx.wind[1] = unorm(u * u);
            *id = k;
        }
    }
    for i in 0..nu {
        for j in 0..nv {
            let (a, b, c, d) = (idx[i][j], idx[i + 1][j], idx[i + 1][j + 1], idx[i][j + 1]);
            if i + 1 == nu {
                g.m.indices.extend([a, d, b]);
            } else if j * 2 < nv {
                g.m.indices.extend([a, c, b, a, d, c]);
            } else {
                g.m.indices.extend([a, d, b, b, d, c]);
            }
        }
    }
    // The bed of needles under the snow (up close) and the fringe hanging from its edges.
    let tone = needles(p.tone);
    let card = |g: &mut Geo, q: Vec3, n: Vec3, uv: Vec2, u: f32, ao: f32, snow: f32| {
        let mut m = tone;
        m.snow = snow;
        let k = g.vert(q, n, &m);
        let vtx = &mut g.m.vertices[k as usize];
        *vtx = vtx.with_uv(uv * NEEDLE_HALF);
        vtx.params[3] = unorm(ao * depth * mix(0.45, 1.0, u));
        vtx.wind = [0, unorm(u * u), 0, FLAG_ALPHA_TEST | FLAG_TWO_SIDED];
        k
    };
    let uv0 = hash1(p.seed + 0.5) * 0.45;
    let span = (0.16 + 0.34 * (p.len / 0.2)).min(0.52);
    let hang = |u: f32, s: f32| p.thick * (0.75 + 0.8 * hash1(p.seed + (u * 9.0).round() + s * 0.31)) * (0.50 + 0.50 * (1.0 - u));
    let fu = if lod == 1 { if small { 1 } else { 2 } } else { nu };
    let fus = |i: usize| if fu == 1 { [0.10, 1.0][i] } else { us(i) };
    for s in [-1.0f32, 1.0] {
        let mut prev: Option<[u32; 2]> = None;
        for i in 0..=fu {
            let u = fus(i);
            let e = p.bed(u, if i == fu { 0.0 } else { 0.86 * s });
            // The top of a card lies on the edge of the snow, and its ragged edge gives a soft
            // uneven border.
            let rim = p.snow(u.min(0.985), if i == fu { 0.0 } else { s });
            let out = (p.side * s * (1.0 - smoothstep(0.8, 1.0, u)) + p.dir * (0.35 + smoothstep(0.7, 1.0, u))).normalize();
            let low = e + out * (0.42 * p.thick) - Vec3::Y * hang(u, s);
            let nn = soft(out, e, p.root, 0.35);
            let ids = [card(g, rim + Vec3::Y * (0.30 * p.puff * (1.0 - u * u) + 0.0006) + out * 0.03 * p.half(u.min(0.8), s), nn, Vec2::new(uv0 + span * u, 0.02), u, 0.78, 0.25), card(g, low, nn, Vec2::new(uv0 + span * u, 0.97 * FRINGE), u, 0.55, 0.0)];
            if let Some(q) = prev {
                if s > 0.0 { g.m.indices.extend([q[0], ids[1], ids[0], q[0], q[1], ids[1]]) } else { g.m.indices.extend([q[0], ids[0], ids[1], q[0], ids[1], q[1]]) }
            }
            prev = Some(ids);
        }
        if lod == 1 {
            continue;
        }
        // The bed: a whole twig, half on each side, its end reaching past the snow.
        let mut prev: Option<[u32; 2]> = None;
        for i in 0..=nu {
            let u = i as f32 / nu as f32;
            let k = u * 1.10;
            let (c, e) = (p.spine(k) - Vec3::Y * p.puff * 0.05, p.bed(k.min(0.9), s * 1.35) + p.dir * p.len * (0.10 + (k - 0.9).max(0.0)));
            let n = |q: Vec3| soft(Vec3::Y + p.side * s * 0.4, q, p.root, 0.4);
            let ids = [card(g, c, n(c), Vec2::new(u, SPRAY_MID), u, 0.6, 0.35), card(g, e, n(e), Vec2::new(u, if s > 0.0 { 1.0 } else { FRINGE + 0.02 }), u, 0.85, 0.45)];
            if let Some(q) = prev {
                if s > 0.0 { g.m.indices.extend([q[0], q[1], ids[1], q[0], ids[1], ids[0]]) } else { g.m.indices.extend([q[0], ids[1], q[1], q[0], ids[0], ids[1]]) }
            }
            prev = Some(ids);
        }
    }
    // A twig sticking out from under the snow.
    if lod == 0 && !small && hash1(p.seed + 3.0) > 0.45 {
        let w = 0.22 * p.len + 0.006;
        let k = hash1(p.seed + 4.0) - 0.5;
        let d = (p.dir + p.side * k * 1.1).normalize();
        let sd = v(-d.z, 0.0, d.x);
        let a = p.spine(0.62) - Vec3::Y * p.thick * 0.35 + p.side * k * p.half(0.6, k.signum());
        let b = a + d * (0.50 * p.len + 0.012) - Vec3::Y * 0.16 * p.len;
        let ids = [(a - sd * w, 0.0, FRINGE + 0.04), (a + sd * w, 0.0, 1.0), (b + sd * w, 1.0, 1.0), (b - sd * w, 1.0, FRINGE + 0.04)].map(|(q, tu, tv)| {
            let mut m = tone;
            m.snow = 0.45;
            let k = g.vert(q, soft(Vec3::Y, q, p.root, 0.4), &m);
            let vtx = &mut g.m.vertices[k as usize];
            *vtx = vtx.with_uv(Vec2::new(tu, tv) * NEEDLE_HALF);
            vtx.params[3] = unorm(0.8 * depth);
            vtx.wind = [0, unorm(0.5 + 0.5 * tu), 0, FLAG_ALPHA_TEST | FLAG_TWO_SIDED];
            k
        });
        g.m.indices.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
    }
    g.m.vertices[from..].iter_mut().for_each(|v| v.wind[2] = p.phase);
}

/// A tier from afar: a snowy star of bough tips, with dark needles between the boughs and below.
fn tier(g: &mut Geo, level: &[Paw], depth: f32, trunk: &Trunk, s: &Spec) {
    let y = level[0].root.y;
    let n = if y < 0.20 { 6 } else if y < 0.42 { 5 } else { 4 };
    let from = g.m.vertices.len();
    let lean = trunk.at(y);
    let green = needles(s.tone);
    let len = level.iter().map(|p| p.len).sum::<f32>() / level.len() as f32;
    let put = |g: &mut Geo, p: Vec3, snow: f32, ao: f32, tip: f32| {
        let mut m = lerp(&green, &SNOW, snow);
        m.snow = snow;
        let k = g.vert(p, soft(Vec3::Y, p, lean, 0.62), &m);
        let q = &mut g.m.vertices[k as usize];
        q.params[3] = unorm(ao * depth);
        q.wind[1] = unorm(tip);
        k
    };
    let top = put(g, trunk.at(y + 0.30 * s.step + 0.10 * len), 0.80, 0.70, 0.0);
    let low = put(g, trunk.at(y - s.droop * len * 1.15 - (0.70 * s.step).min(0.30 * len)), 0.0, 0.30, 0.0);
    // The top of a tier is white and its underside dark: each side has its own vertex at the edge,
    // so the border is sharp.
    let mut rim = Vec::new();
    for i in 0..n {
        let q = &level[i * level.len() / n];
        let a = level[0].seed + (i as f32 + 0.40 * (hash1(q.seed) - 0.5)) / n as f32 * TAU;
        let mut edge = |a: f32, r: f32, d: f32, snow: f32, tip: f32| {
            let p = lean + v(a.cos(), 0.0, a.sin()) * r - Vec3::Y * d;
            rim.push((put(g, p, snow, 0.75 + 0.25 * tip, tip), put(g, p, 0.0, 0.50, tip)));
        };
        let l = (0.30 * len + 0.70 * q.len) * 1.08;
        let d = q.droop * l * 0.95;
        edge(a, l, d, (0.90 + 0.15 * hash1(q.seed + 2.0)).min(1.0), 1.0);
        edge(a + 0.5 / n as f32 * TAU, l * 0.46, d * 0.40 + 0.004, 0.55, 0.3);
    }
    for i in 0..rim.len() {
        let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
        g.m.indices.extend([top, b.0, a.0, low, a.1, b.1]);
    }
    g.m.vertices[from..].iter_mut().for_each(|v| v.wind[2] = level[0].phase);
}

/// Bare branches of a dry top with a thin strip of snow.
fn dry_ring(g: &mut Geo, level: &[Paw], lod: u8) {
    let from = g.m.vertices.len();
    let bark = Paint::new(Material::new(0.17, 0.125, 0.10, 0.85), Material::new(0.27, 0.215, 0.18, 0.85), v(90.0, 90.0, 90.0));
    for p in level.iter().step_by(if lod == 2 { 3 } else { 1 }) {
        let k = 0.75 + 0.5 * hash1(p.seed);
        let pt = |u: f32| p.root + p.dir * p.len * k * u + Vec3::Y * (-0.30 * p.len * u + 0.30 * p.len * u * u) + p.side * 0.12 * p.len * (hash1(p.seed + 1.0) - 0.5) * u;
        let r = 0.0024;
        if lod == 2 {
            g.tube(&[pt(0.0), pt(1.0)], &[r, 0.0], 3, bark);
            continue;
        }
        g.tube(&[pt(0.0), pt(0.5), pt(1.0)], &[r, r * 0.7, 0.0], if lod == 0 { 4 } else { 3 }, bark);
        if lod == 0 {
            g.tube(&[pt(0.55), pt(0.75) + p.side * 0.18 * p.len + Vec3::Y * 0.05 * p.len], &[r * 0.6, 0.0], 3, bark);
            let up = Vec3::Y * 0.0022;
            g.tube(&[pt(0.05) + up, pt(0.45) + up * 1.3, pt(0.8) + up], &[0.0016, 0.0027, 0.0], 4, SNOW);
        }
    }
    let phase = level[0].phase;
    g.m.vertices[from..].iter_mut().for_each(|v| v.wind = [0, 60, phase, 0]);
}

/// Needles take the left half of the atlas, the right one is given to strands of fur.
const NEEDLE_HALF: Vec2 = Vec2::new(0.5, 1.0);
/// The share of the atlas height for the fringe; below it lies a whole twig, its stem at height
/// `SPRAY_MID`.
const FRINGE: f32 = 0.375;
const SPRAY_MID: f32 = 0.697;
/// The atlas of needles and fur: RGBA8, linear. rgb multiplies the vertex colour, a is coverage
/// (threshold 0.5).
pub struct Atlas {
    pub w: u32,
    pub h: u32,
    pub mips: u32,
    /// All levels in a row, starting with the full one.
    pub rgba: Vec<u8>,
}
impl Atlas {
    pub fn levels(&self) -> impl Iterator<Item = &[u8]> {
        let mut at = 0;
        (0..self.mips).map(move |i| {
            let n = ((self.w >> i).max(1) * (self.h >> i).max(1) * 4) as usize;
            at += n;
            &self.rgba[at - n..at]
        })
    }
}
struct Canvas {
    n: usize,
    px: Vec<[f32; 4]>,
}
impl Canvas {
    /// A needle: a tapering stroke over those already drawn.
    fn needle(&mut self, a: Vec2, b: Vec2, w: f32, c: Vec3) {
        let (lo, hi) = (a.min(b) - w - 1.0, a.max(b) + w + 1.0);
        let n = self.n as f32;
        for y in lo.y.max(0.0) as usize..=hi.y.clamp(0.0, n - 1.0) as usize {
            for x in lo.x.max(0.0) as usize..=hi.x.clamp(0.0, n - 1.0) as usize {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                let d = p.distance(a.lerp(b, t)) - w * (1.0 - 0.75 * t * t);
                let k = (0.5 - d).clamp(0.0, 1.0);
                if k <= 0.0 {
                    continue;
                }
                let q = &mut self.px[y * self.n + x];
                let shade = 0.75 + 0.35 * t;
                for (e, v) in q[..3].iter_mut().zip((c * shade).to_array()) {
                    *e = mix(*e, v, k);
                }
                q[3] = q[3].max(k);
            }
        }
    }
}
impl Canvas {
    /// A segment of hair with its width at both ends.
    fn hair(&mut self, a: Vec2, b: Vec2, wa: f32, wb: f32, c: Vec3) {
        let w = wa.max(wb) + 1.0;
        let (lo, hi, n) = (a.min(b) - w, a.max(b) + w, self.n as f32);
        for y in lo.y.max(0.0) as usize..=hi.y.clamp(0.0, n - 1.0) as usize {
            for x in lo.x.max(0.0) as usize..=hi.x.clamp(0.0, n - 1.0) as usize {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
                let k = (0.5 + mix(wa, wb, t) * 0.5 - p.distance(a.lerp(b, t))).clamp(0.0, 1.0);
                if k > 0.0 {
                    let q = &mut self.px[y * self.n + x];
                    q[..3].iter_mut().zip(c.to_array()).for_each(|(e, v)| *e = mix(*e, v, k));
                    q[3] = q[3].max(k);
                }
            }
        }
    }
}
/// Strands of fur: four in each of two rows, roots at the top. The upper row is thick, the lower one is of
/// sparse guard hairs.
pub const LOCKS: (usize, usize) = (4, 2);
/// The rectangle of a strand in the atlas: (u0, v0, u1, v1).
pub fn lock_uv(i: usize, wispy: bool) -> [f32; 4] {
    let (w, h) = (0.5 / LOCKS.0 as f32, 1.0 / LOCKS.1 as f32);
    let (u, v) = (0.5 + (i % LOCKS.0) as f32 * w, if wispy { h } else { 0.0 });
    [u + 0.006, v + 0.004, u + w - 0.006, v + h - 0.004]
}
fn fur(n: usize) -> Vec<[f32; 4]> {
    let mut c = Canvas { n, px: vec![[0.75, 0.75, 0.75, 0.0]; n * n] };
    let mut r = Rng(1913);
    let (w, h) = ((n / LOCKS.0) as f32, (n / LOCKS.1) as f32);
    for row in 0..LOCKS.1 {
        for col in 0..LOCKS.0 {
            let o = Vec2::new(col as f32 * w, row as f32 * h);
            // A strand is several tufts, and the hairs of each converge on its own tip. A thick one thins out
            // towards the end with no common edge, otherwise the card would read as a leaf.
            let tips: Vec<(f32, f32, f32)> = (0..if row == 0 { 8 } else { 4 }).map(|i| { let k = (i as f32 + 0.5) / if row == 0 { 8.0 } else { 4.0 }; (k + r.range(-0.05, 0.05), 0.5 + 0.72 * (k - 0.5) + r.range(-0.05, 0.05), if row == 0 { r.range(0.52, 0.985) } else { r.range(0.80, 0.985) }) }).collect();
            // Tufts of different lengths and slightly different tones: one card reads as several fine
            // locks.
            let tones: Vec<f32> = tips.iter().map(|_| r.range(0.74, 1.18)).collect();
            let layers: &[(usize, f32, f32)] = if row == 0 { &[(90, 0.80, 0.62), (100, 1.0, 0.82), (90, 1.0, 1.04)] } else { &[(16, 0.80, 0.70), (24, 1.0, 1.04)] };
            for &(count, reach, shade) in layers {
                for _ in 0..count {
                    let x = r.range(0.10, 0.90);
                    let (t, own) = tips.iter().zip(&tones).min_by(|a, b| (a.0.0 - x).abs().total_cmp(&(b.0.0 - x).abs())).map(|(t, o)| (*t, *o)).unwrap();
                    let pull = if row == 0 { r.range(0.40, 0.90) } else { r.range(0.45, 0.95) };
                    let end = Vec2::new(mix(x, t.1, pull).clamp(0.06, 0.94), t.2 * reach * if row == 0 { r.range(0.50, 1.0) } else { r.range(0.80, 1.0) });
                    let (a, bow) = (Vec2::new(x, 0.0), r.range(-0.05, 0.05));
                    let tone = v(1.0, 0.985, 0.96) * shade * own * r.range(0.70, 1.22);
                    let wide = r.range(1.3, 2.2) * n as f32 / 512.0;
                    let at = |t: f32| { let p = a.lerp(end, t); Vec2::new((mix(a.x, end.x, t * t * (1.6 - 0.6 * t)) + bow * (t * std::f32::consts::PI).sin()).clamp(0.03, 0.97), p.y) * Vec2::new(w, h) + o };
                    const K: usize = 7;
                    for k in 0..K {
                        let (t0, t1) = (k as f32 / K as f32, (k + 1) as f32 / K as f32);
                        let thin = |t: f32| 1.0 - 0.72 * t * t;
                        c.hair(at(t0), at(t1), wide * thin(t0), wide * thin(t1), tone * mix(0.90, 1.08, t0));
                    }
                }
            }
        }
    }
    c.px
}
/// Needles on the left: the fringe hanging from the edge of a bough on top, a twig with side shoots
/// below. Fur on the right.
pub fn needle_atlas() -> Atlas {
    const N: usize = 512;
    let mut c = Canvas { n: N, px: vec![[0.55, 0.55, 0.55, 0.0]; N * N] };
    let mut r = Rng(77);
    let tint = |r: &mut Rng, k: f32| v(1.0, 1.0, 0.92).lerp(v(0.80, 1.0, 0.95), r.f()) * k * r.range(0.72, 1.1);
    let fh = N as f32 * FRINGE;
    // A fringe in three layers: dark and solid at the back, light and sparse in front, the edge
    // ragged in tufts.
    for (count, reach, shade) in [(700, 0.70, 0.45), (620, 0.86, 0.70), (420, 1.0, 0.95)] {
        for _ in 0..count {
            let x = r.range(-20.0, N as f32 + 20.0);
            let tuft = 0.55 + 0.45 * noise3(v(x / 26.0, 0.5, 2.0));
            let y0 = r.f() * fh * 0.55 * reach;
            let len = r.range(0.20, 0.40) * fh;
            let y1 = (y0 + len).min(fh * 0.97 * tuft * reach);
            if y1 < y0 + 8.0 {
                continue;
            }
            let lean = 0.55 * (noise3(v(x / 40.0, 9.0, 0.0)) - 0.5) + r.range(-0.35, 0.35);
            let col = tint(&mut r, shade);
            c.needle(Vec2::new(x, y0 - 6.0), Vec2::new(x + lean * (y1 - y0), y1), r.range(2.0, 3.4), col);
        }
    }
    // A scalloped upper edge: the snow of the pillow shows through the cut-outs.
    for x in 0..N {
        let t = x as f32 / N as f32 * 512.0;
        let bite = fh * (0.03 + 0.22 * noise3(v(t / 21.0, 3.0, 7.0)).powi(2) + 0.10 * noise3(v(t / 7.0, 5.0, 7.0)) + 0.02 * (hash1(x as f32) - 0.5));
        for y in 0..(fh * 0.40) as usize {
            let k = (y as f32 - bite + 0.5).clamp(0.0, 1.0);
            let q = &mut c.px[y * N + x];
            q[3] = k * if (y as f32) < fh * 0.30 { 1.0 } else { q[3] };
        }
    }
    // The twig: a stem from left to right, shoots at an angle, needles along them.
    let (y0, y1) = (fh + 14.0, N as f32 - 4.0);
    let mid = (y0 + y1) * 0.5;
    let half = (y1 - y0) * 0.5;
    let sprig = |c: &mut Canvas, r: &mut Rng, a: Vec2, b: Vec2, size: f32| {
        let d = (b - a).normalize();
        let n = (a.distance(b) / 3.4) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            for s in [-1.0, 1.0] {
                let dir = (d * r.range(0.65, 1.0) + d.perp() * s * r.range(0.55, 0.95)).normalize();
                let len = size * r.range(0.7, 1.1) * (1.0 - 0.45 * t);
                let p = a.lerp(b, t);
                let q = p + dir * len;
                let q = q.clamp(Vec2::new(2.0, fh + 8.0), Vec2::new(N as f32 - 2.0, N as f32 - 2.0));
                let col = tint(r, 0.62 + 0.38 * t);
                c.needle(p, q, r.range(1.9, 2.9), col);
            }
        }
        c.needle(a, b, 3.2, v(0.75, 0.55, 0.40));
    };
    for i in 0..14 {
        let t = 0.03 + 0.064 * i as f32;
        for s in [-1.0, 1.0] {
            let a = Vec2::new(t * N as f32, mid);
            let l = half * (1.12 * (t + 0.10).sqrt() * (1.25 - t)).min(1.06) * r.range(0.80, 1.05);
            sprig(&mut c, &mut r, a, a + Vec2::new(l * 0.62, s * l * 0.84), 34.0);
        }
    }
    sprig(&mut c, &mut r, Vec2::new(2.0, mid), Vec2::new(N as f32 - 26.0, mid), 30.0);

    // Mips: colour is averaged weighted by alpha, then alpha is stretched so that the share of
    // visible points at a threshold of 0.5 stays the same as in the full level. Otherwise distant
    // firs "go bald".
    let right = fur(N);
    let px: Vec<[f32; 4]> = (0..N).flat_map(|y| c.px[y * N..(y + 1) * N].iter().chain(&right[y * N..(y + 1) * N]).copied().collect::<Vec<_>>()).collect();
    // Areas with a coverage of their own: columns and rows in shares of the side.
    let zones = [(0.0f32, 1.0f32, 0.0f32, FRINGE), (0.0, 1.0, FRINGE, 1.0), (1.0, 2.0, 0.0, 0.5), (1.0, 2.0, 0.5, 1.0)];
    let cells = |z: (f32, f32, f32, f32), n: usize| {
        let q = move |k: f32| (n as f32 * k).round() as usize;
        (q(z.2)..q(z.3)).flat_map(move |y| (q(z.0)..q(z.1)).map(move |x| y * 2 * n + x))
    };
    let coverage = |px: &[[f32; 4]], n: usize, z: (f32, f32, f32, f32), k: f32| cells(z, n).filter(|&i| px[i][3] * k >= 0.5).count() as f32 / cells(z, n).count().max(1) as f32;
    let want = zones.map(|z| coverage(&px, N, z, 1.0));
    let mut out = Atlas { w: 2 * N as u32, h: N as u32, mips: 0, rgba: Vec::new() };
    let (mut n, mut px) = (N, px);
    loop {
        let mut lvl = px.clone();
        if out.mips > 0 && n >= 8 {
            for (z, want) in zones.into_iter().zip(want) {
                let (mut lo, mut hi) = (0.2f32, 8.0f32);
                for _ in 0..18 {
                    let k = (lo + hi) * 0.5;
                    if coverage(&px, n, z, k) < want { lo = k } else { hi = k }
                }
                cells(z, n).for_each(|i| lvl[i][3] = (lvl[i][3] * hi).min(1.0));
            }
        }
        out.rgba.extend(lvl.iter().flat_map(|p| p.map(unorm)));
        out.mips += 1;
        let average = |q: &[[f32; 4]]| {
            let w: f32 = q.iter().map(|p| p[3] + 1e-3).sum();
            let mut o = [0.0; 4];
            for p in q {
                for c in 0..3 {
                    o[c] += p[c] * (p[3] + 1e-3) / w;
                }
                o[3] += p[3] / q.len() as f32;
            }
            o
        };
        if n == 1 {
            // The last level is 1x1: the atlas is twice as wide as it is high.
            out.rgba.extend(average(&px).map(unorm));
            out.mips += 1;
            return out;
        }
        let m = n / 2;
        px = (0..2 * m * m)
            .map(|i| {
                let (x, y, w) = (i % (2 * m) * 2, i / (2 * m) * 2, 2 * n);
                average(&[px[y * w + x], px[y * w + x + 1], px[(y + 1) * w + x], px[(y + 1) * w + x + 1]])
            })
            .collect();
        n = m;
    }
}
