//! A part of a character: mesh, colour borders, material and bone weights.
use crate::mesher::{Raw, cut, gradient, polygonize, refine, simplify, simplify_regions};
use core3d::{
    mesh::{Dye, Material, MeshData, SkinWeights, Vertex},
    rig::{BONES, Bone},
};
use glam::Vec3;
use std::collections::HashMap;

/// Weights before packing: one number per bone.
#[derive(Clone, Copy)]
pub struct W(pub [f32; BONES]);
impl W {
    pub fn one(b: Bone) -> Self {
        Self::of(&[(b, 1.0)])
    }
    pub fn of(l: &[(Bone, f32)]) -> Self {
        let mut w = Self([0.0; BONES]);
        l.iter().for_each(|&(b, x)| w.0[b as usize] += x);
        w
    }
    pub fn mix(mut self, o: Self, t: f32) -> Self {
        self.0.iter_mut().zip(o.0).for_each(|(a, b)| *a += (b - *a) * t);
        self
    }
    /// The four strongest bones, summing to exactly 255.
    pub fn pack(&self) -> SkinWeights {
        let mut top: Vec<(usize, f32)> = self.0.iter().copied().enumerate().filter(|x| x.1 > 0.004).collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        top.truncate(4);
        let sum: f32 = top.iter().map(|x| x.1).sum();
        let (mut j, mut w, mut left) = ([0u8; 4], [0u8; 4], 255i32);
        for (k, &(b, x)) in top.iter().enumerate() {
            j[k] = b as u8;
            w[k] = ((x / sum * 255.0).round() as i32).min(left) as u8;
            left -= w[k] as i32;
        }
        w[0] += left as u8;
        SkinWeights { joints: j, weights: w }
    }
}

pub enum Normal {
    /// The gradient of a field with the given step.
    Field(f32),
    /// By faces; edges steeper than the angle (cosine) stay sharp.
    Crease(f32),
}

type Fun<'a, T> = Box<dyn Fn(Vec3) -> T + Sync + 'a>;
/// The description of one part. `region` gives the number of a colour region, and the borders of
/// regions are drawn along `cuts`.
pub struct Piece<'a> {
    pub raw: Raw,
    pub field: Option<Fun<'a, f32>>,
    pub normal: Normal,
    pub cuts: Vec<Fun<'a, f32>>,
    pub region: Fun<'a, u32>,
    pub mat: Box<dyn Fn(u32, Vec3, Vec3) -> Material + Sync + 'a>,
    pub skin: Fun<'a, W>,
    /// The dye of each colour region.
    pub dye: Box<dyn Fn(u32) -> Dye + Sync + 'a>,
    /// How many triangles to keep after the colour cuts (0 = do not simplify).
    pub target: usize,
}
impl<'a> Piece<'a> {
    /// A part from a field. `lod1` gives a coarse mesh without colour cuts: it is used only for
    /// shadows and at a distance.
    pub fn sdf(field: impl Fn(Vec3) -> f32 + Sync + 'a, lo: Vec3, hi: Vec3, cell: f32, target: usize, sharp: bool, lod1: bool) -> Self {
        let raw = if lod1 { simplify(&polygonize(&field, lo, hi, cell * 1.5, sharp), target / 6) } else { simplify(&polygonize(&field, lo, hi, cell, sharp), target * 2) };
        Self::raw(raw, Normal::Field(cell * 0.7)).with_field(field).target(if lod1 { 0 } else { target })
    }
    pub fn raw(raw: Raw, normal: Normal) -> Self {
        Self { raw, field: None, normal, cuts: vec![], region: Box::new(|_| 0), mat: Box::new(|_, _, _| Material::SNOW), skin: Box::new(|_| W::one(Bone::Chest)), dye: Box::new(|_| Dye::None), target: 0 }
    }
    pub fn target(mut self, n: usize) -> Self {
        self.target = n;
        self
    }
    fn with_field(mut self, f: impl Fn(Vec3) -> f32 + Sync + 'a) -> Self {
        self.field = Some(Box::new(f));
        self
    }
    pub fn cut(mut self, f: impl Fn(Vec3) -> f32 + Sync + 'a) -> Self {
        self.cuts.push(Box::new(f));
        self
    }
    /// A band |f| < w: two separate borders, so that a narrow band is not lost inside a face.
    pub fn band(self, f: impl Fn(Vec3) -> f32 + Sync + Copy + 'a, w: f32) -> Self {
        self.cut(move |p| f(p) - w).cut(move |p| f(p) + w)
    }
    /// Refines the mesh where the pattern is finer than the faces.
    pub fn fine(mut self, max: impl Fn(Vec3) -> f32) -> Self {
        refine(&mut self.raw, max);
        self
    }
    pub fn region(mut self, f: impl Fn(Vec3) -> u32 + Sync + 'a) -> Self {
        self.region = Box::new(f);
        self
    }
    pub fn mat(mut self, f: impl Fn(u32, Vec3, Vec3) -> Material + Sync + 'a) -> Self {
        self.mat = Box::new(f);
        self
    }
    pub fn skin(mut self, f: impl Fn(Vec3) -> W + Sync + 'a) -> Self {
        self.skin = Box::new(f);
        self
    }
    pub fn dye(mut self, f: impl Fn(u32) -> Dye + Sync + 'a) -> Self {
        self.dye = Box::new(f);
        self
    }
    pub fn build(mut self, lod1: bool) -> (MeshData, Vec<SkinWeights>) {
        if !lod1 {
            let mut locked = Vec::new();
            for c in &self.cuts {
                cut(&mut self.raw, &mut locked, c);
            }
        }
        let mut regs: Vec<u32> = self.raw.t.iter().map(|t| (self.region)(t.iter().map(|&v| self.raw.p[v as usize]).sum::<Vec3>() / 3.0)).collect();
        if self.target > 0 {
            self.raw = simplify_regions(&self.raw, &mut regs, self.target);
        }
        let r = &self.raw;
        let face: Vec<Vec3> = r.t.iter().map(|t| { let [a, b, c] = t.map(|i| r.p[i as usize]); (b - a).cross(c - a) }).collect();
        let mut around: Vec<Vec<u32>> = vec![vec![]; if matches!(self.normal, Normal::Crease(_)) { r.p.len() } else { 0 }];
        if !around.is_empty() {
            r.t.iter().enumerate().for_each(|(i, t)| t.iter().for_each(|&v| around[v as usize].push(i as u32)));
        }
        let fixed: Vec<Vec3> = match (&self.normal, &self.field) {
            (Normal::Field(e), Some(f)) => r.p.iter().map(|&p| gradient(f, p, *e)).collect(),
            _ => vec![],
        };
        let mut seen: HashMap<(u32, u32, [i16; 3]), u32> = HashMap::new();
        let (mut m, mut skin) = (MeshData::default(), Vec::new());
        for (i, t) in r.t.iter().enumerate() {
            let reg = regs[i];
            for &v in t {
                let p = r.p[v as usize];
                let n = match self.normal {
                    Normal::Field(_) => fixed[v as usize],
                    Normal::Crease(k) => around[v as usize].iter().map(|&g| face[g as usize]).filter(|g| g.dot(face[i]) >= k * g.length() * face[i].length()).sum::<Vec3>().normalize_or(Vec3::Y),
                };
                let id = *seen.entry((v, reg, (n * 900.0).to_array().map(|x| x as i16))).or_insert_with(|| {
                    let mut q = Vertex::new(p, n, &(self.mat)(reg, p, n), 1.0);
                    q.wind[1] = (self.dye)(reg) as u8;
                    m.vertices.push(q);
                    skin.push((self.skin)(p).pack());
                    m.vertices.len() as u32 - 1
                });
                m.indices.push(id);
            }
        }
        (m, skin)
    }
}

/// A closed mesh from a function: u goes around, v along. `poles` closes the ends with a fan.
pub fn sleeve(nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3) -> Raw {
    let mut r = Raw::default();
    for j in 0..=nv {
        for i in 0..nu {
            r.p.push(f(i as f32 / nu as f32, j as f32 / nv as f32));
        }
    }
    let w = nu as u32;
    for j in 0..nv as u32 {
        for i in 0..w {
            let (a, b) = (j * w + i, j * w + (i + 1) % w);
            let (c, d) = (b + w, a + w);
            let q = [a, b, c, d].map(|i| r.p[i as usize]);
            if q[0].distance_squared(q[2]) <= q[1].distance_squared(q[3]) * 1.0001 { r.t.extend([[a, b, c], [a, c, d]]) } else { r.t.extend([[a, b, d], [b, c, d]]) }
        }
    }
    for (row, flip) in [(0, true), (nv, false)] {
        let ring: Vec<u32> = (0..w).map(|i| row as u32 * w + i).collect();
        let c = ring.iter().map(|&i| r.p[i as usize]).sum::<Vec3>() / w as f32;
        r.p.push(c);
        let ci = r.p.len() as u32 - 1;
        for i in 0..nu {
            let (a, b) = (ring[i], ring[(i + 1) % nu]);
            r.t.push(if flip { [ci, b, a] } else { [ci, a, b] });
        }
    }
    weld(r)
}
/// Merges coinciding points and removes degenerate triangles.
pub fn weld(r: Raw) -> Raw {
    let mut at: HashMap<[i32; 3], u32> = HashMap::new();
    let mut o = Raw::default();
    let map: Vec<u32> = r
        .p
        .iter()
        .map(|&p| {
            *at.entry((p * 2e5).round().as_ivec3().to_array()).or_insert_with(|| {
                o.p.push(p);
                o.p.len() as u32 - 1
            })
        })
        .collect();
    o.t = r.t.iter().map(|t| t.map(|i| map[i as usize])).filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).collect();
    o
}

/// A sheet with thickness: the front side is du × dv, the back is shifted inwards by `th`, the edge
/// is closed.
pub fn sheet(nu: usize, nv: usize, th: impl Fn(f32, f32) -> f32, f: impl Fn(f32, f32) -> Vec3) -> Raw {
    let w = nu + 1;
    let uv = |k: usize| ((k % w) as f32 / nu as f32, (k / w) as f32 / nv as f32);
    let n = w * (nv + 1);
    let front: Vec<Vec3> = (0..n).map(|k| f(uv(k).0, uv(k).1)).collect();
    let mut t = Vec::new();
    for j in 0..nv {
        for i in 0..nu {
            let a = (j * w + i) as u32;
            let (b, c, d) = (a + 1, a + 1 + w as u32, a + w as u32);
            t.extend([[a, b, c], [a, c, d]]);
        }
    }
    let nrm = crate::geo::smooth_normals(&front, &t);
    let mut r = Raw { p: front.clone(), t: t.clone() };
    r.p.extend((0..n).map(|k| front[k] - nrm[k] * th(uv(k).0, uv(k).1)));
    r.t.extend(t.iter().map(|f| [f[0] + n as u32, f[2] + n as u32, f[1] + n as u32]));
    let mut rim: Vec<usize> = (0..w).collect();
    rim.extend((1..=nv).map(|j| j * w + nu));
    rim.extend((0..nu).rev().map(|i| nv * w + i));
    rim.extend((1..nv).rev().map(|j| j * w));
    for k in 0..rim.len() {
        let (a, b) = (rim[k] as u32, rim[(k + 1) % rim.len()] as u32);
        r.t.extend([[a, a + n as u32, b], [b, a + n as u32, b + n as u32]]);
    }
    weld(r)
}

/// A ribbon along a guide, pressed to the surface of the field `f` at height `off`. `width(t)` is
/// half the width, `th` the thickness. Returns a mesh with a convex front.
pub fn ribbon(f: &dyn Fn(Vec3) -> f32, guide: &[Vec3], n: usize, off: f32, width: &dyn Fn(f32) -> f32, th: f32) -> Raw {
    let press = |mut p: Vec3| {
        for _ in 0..12 {
            p -= gradient(&|q| f(q), p, 0.004) * (f(p) - off) * 0.8;
        }
        p
    };
    let k = guide.len() - 1;
    let spline = |t: f32| {
        let x = (t * k as f32).min(k as f32 - 1e-4);
        let (i, u) = (x as usize, x.fract());
        let g = |j: isize| guide[(i as isize + j).clamp(0, k as isize) as usize];
        let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
        0.5 * (2.0 * b + (c - a) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u + (3.0 * b - a - 3.0 * c + d) * u * u * u)
    };
    let c: Vec<Vec3> = (0..=n).map(|i| press(spline(i as f32 / n as f32))).collect();
    const PROF: [(f32, f32); 10] = [(1.0, 0.5), (0.90, 1.0), (0.45, 1.12), (0.0, 1.15), (-0.45, 1.12), (-0.90, 1.0), (-1.0, 0.5), (-0.92, 0.0), (0.0, 0.0), (0.92, 0.0)];
    let rows: Vec<[Vec3; 10]> = (0..=n)
        .map(|i| {
            let t = (c[(i + 1).min(n)] - c[i.saturating_sub(1)]).normalize();
            let nn = gradient(&|q| f(q), c[i], 0.01);
            let s = nn.cross(t).normalize();
            PROF.map(|(x, h)| {
                let b = press(c[i] + s * x * width(i as f32 / n as f32));
                b + gradient(&|q| f(q), b, 0.01) * h * th
            })
        })
        .collect();
    sleeve(10, n, |u, t| rows[(t * n as f32).round() as usize][(u * 10.0).round() as usize % 10])
}
