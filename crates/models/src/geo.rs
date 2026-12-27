//! Assembles models from simple solids: planks, logs, tubes, turned parts, snow pillows from
//! fields.
use crate::mesher::{Raw, gradient, optimize, polygonize, simplify};
use core3d::{
    mesh::{FLAG_ALPHA_TEST, FLAG_GLASS, FLAG_TWO_SIDED, Material, MeshData, Vertex, unorm},
    noise::{hu, noise3},
};
use glam::{Affine3A, Vec2, Vec3};
use rayon::prelude::*;
use std::{collections::HashMap, f32::consts::TAU};

/// Two shades and noise between them in the part's local coordinates: wood grain, stains on metal.
#[derive(Clone, Copy)]
pub struct Paint {
    pub a: Material,
    pub b: Material,
    pub freq: Vec3,
    pub seed: f32,
}
impl From<Material> for Paint {
    fn from(a: Material) -> Self {
        Self { a, b: a, freq: Vec3::ZERO, seed: 0.0 }
    }
}
impl Paint {
    pub const fn new(a: Material, b: Material, freq: Vec3) -> Self {
        Self { a, b, freq, seed: 0.0 }
    }
    pub fn seed(mut self, s: f32) -> Self {
        self.seed = s;
        self
    }
    pub fn at(&self, p: Vec3) -> Material {
        if self.freq == Vec3::ZERO {
            return self.a;
        }
        // Every part has its own shade, plus grain inside it.
        let own = hu((self.seed * 977.0) as i32 as u32 ^ 0x51) as f32 / u32::MAX as f32;
        lerp(&self.a, &self.b, (0.35 * own + 0.65 * noise3(p * self.freq + self.seed * 7.31)).clamp(0.0, 1.0))
    }
}
pub fn lerp(a: &Material, b: &Material, t: f32) -> Material {
    let f = |x: f32, y: f32| x + (y - x) * t;
    Material {
        albedo: a.albedo.lerp(b.albedo, t),
        roughness: f(a.roughness, b.roughness),
        snow: f(a.snow, b.snow),
        emissive: f(a.emissive, b.emissive),
        sheen: f(a.sheen, b.sheen),
        sss: f(a.sss, b.sss),
    }
}

pub struct Geo {
    pub m: MeshData,
    /// The current position of the part in the model.
    pub x: Affine3A,
}
impl Default for Geo {
    fn default() -> Self {
        Self { m: MeshData::default(), x: Affine3A::IDENTITY }
    }
}
impl Geo {
    pub fn at(&mut self, x: Affine3A) -> &mut Self {
        self.x = x;
        self
    }
    /// A thin sheet with no thickness (fabric, tin): visible from both sides.
    pub fn both(&mut self, f: impl FnOnce(&mut Self)) {
        let from = self.m.vertices.len();
        f(self);
        self.m.vertices[from..].iter_mut().for_each(|q| q.wind[3] |= FLAG_TWO_SIDED);
    }
    pub fn home(&mut self) -> &mut Self {
        self.at(Affine3A::IDENTITY)
    }
    pub fn vert(&mut self, p: Vec3, n: Vec3, m: &Material) -> u32 {
        let n = self.x.transform_vector3(n).normalize_or(Vec3::Y);
        self.m.vertices.push(Vertex::new(self.x.transform_point3(p), n, m, 1.0));
        self.m.vertices.len() as u32 - 1
    }
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.m.indices.extend([a, b, c]);
    }
    /// A flat convex polygon, counter-clockwise as seen from outside.
    pub fn poly(&mut self, p: &[Vec3], paint: impl Into<Paint>) {
        let paint = paint.into();
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let i: Vec<u32> = p.iter().map(|&q| self.vert(q, n, &paint.at(q))).collect();
        for k in 1..p.len() - 1 {
            self.tri(i[0], i[k], i[k + 1]);
        }
    }
    /// A box with a `bevel` (0 for none). Normals on the bevels are smoothed, so the edge catches a
    /// glint.
    pub fn block(&mut self, c: Vec3, half: Vec3, bevel: f32, paint: impl Into<Paint>) {
        let paint = paint.into();
        let inner = half - bevel;
        let mut id = [[0u32; 3]; 8];
        for q in 0..8 {
            let s = Vec3::new(if q & 1 == 0 { -1. } else { 1. }, if q & 2 == 0 { -1. } else { 1. }, if q & 4 == 0 { -1. } else { 1. });
            for a in 0..3 {
                let mut p = inner * s;
                p[a] = half[a] * s[a];
                let mut n = Vec3::ZERO;
                n[a] = s[a];
                id[q][a] = self.vert(c + p, n, &paint.at(c + p));
            }
        }
        for a in 0..3 {
            let (u, w) = (1 << ((a + 1) % 3), 1 << ((a + 2) % 3));
            for s in 0..2usize {
                let b = s << a;
                let f = [b, b | u, b | u | w, b | w].map(|q| id[q][a]);
                if s == 1 {
                    self.m.indices.extend([f[0], f[1], f[2], f[0], f[2], f[3]]);
                } else {
                    self.m.indices.extend([f[0], f[2], f[1], f[0], f[3], f[2]]);
                }
            }
        }
        if bevel <= 0.0 {
            return;
        }
        for a in 0..3 {
            // The edge along axis a between faces u and w.
            let (iu, iw) = ((a + 1) % 3, (a + 2) % 3);
            for s in 0..4usize {
                let b = (s & 1) << iu | (s >> 1) << iw;
                let (q0, q1) = (b, b | 1 << a);
                let f = [id[q0][iu], id[q1][iu], id[q1][iw], id[q0][iw]];
                if (s & 1) ^ (s >> 1) == 1 {
                    self.m.indices.extend([f[0], f[1], f[2], f[0], f[2], f[3]]);
                } else {
                    self.m.indices.extend([f[0], f[2], f[1], f[0], f[3], f[2]]);
                }
            }
        }
        for q in 0..8usize {
            if q.count_ones() % 2 == 1 {
                self.tri(id[q][0], id[q][1], id[q][2]);
            } else {
                self.tri(id[q][0], id[q][2], id[q][1]);
            }
        }
    }
    /// A smooth nu×nv mesh from a function (u, v) -> point. The front side is du × dv.
    pub fn grid(&mut self, nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3, mat: impl Fn(f32, f32, Vec3) -> Material) {
        let w = nu + 1;
        let uv = |i: usize, j: usize| (i as f32 / nu as f32, j as f32 / nv as f32);
        let p: Vec<Vec3> = (0..w * (nv + 1)).map(|k| { let (u, v) = uv(k % w, k / w); f(u, v) }).collect();
        let mut t = Vec::with_capacity(nu * nv * 2);
        for j in 0..nv {
            for i in 0..nu {
                let a = (j * w + i) as u32;
                let (b, c, d) = (a + 1, a + w as u32 + 1, a + w as u32);
                if p[a as usize].distance_squared(p[c as usize]) <= p[b as usize].distance_squared(p[d as usize]) * 1.0001 {
                    t.extend([[a, b, c], [a, c, d]]);
                } else {
                    t.extend([[a, b, d], [b, c, d]]);
                }
            }
        }
        // Degenerate triangles at the poles are not needed; normals are summed over coinciding points (seam,
        // pole).
        t.retain(|f| f.map(|i| p[i as usize]).windows(2).all(|e| e[0] != e[1]) && p[f[0] as usize] != p[f[2] as usize]);
        let n = smooth_normals(&p, &t);
        let base = self.m.vertices.len() as u32;
        for k in 0..p.len() {
            let (u, v) = uv(k % w, k / w);
            self.vert(p[k], n[k], &mat(u, v, p[k]));
        }
        self.m.indices.extend(t.iter().flatten().map(|i| i + base));
    }
    /// A tube along points with radii. The ends are closed.
    pub fn tube(&mut self, path: &[Vec3], r: &[f32], sides: usize, paint: impl Into<Paint>) {
        let paint = paint.into();
        self.tube_with(path, |i, _| r[i.min(r.len() - 1)], sides, |_, p| paint.at(p), Some(&|p| paint.at(p)));
    }
    pub fn tube_with(&mut self, path: &[Vec3], r: impl Fn(usize, f32) -> f32, sides: usize, mat: impl Fn(usize, Vec3) -> Material, cap: Option<&dyn Fn(Vec3) -> Material>) {
        let k = path.len();
        let tangent = |i: usize| (path[(i + 1).min(k - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let mut nrm = tangent(0).any_orthonormal_vector();
        let base = self.m.vertices.len() as u32;
        for i in 0..k {
            let t = tangent(i);
            nrm = (nrm - t * nrm.dot(t)).normalize_or(t.any_orthonormal_vector());
            let b = t.cross(nrm);
            let (r0, r1) = (r(i.saturating_sub(1), 0.0), r((i + 1).min(k - 1), 0.0));
            let slope = (r0 - r1) / path[(i + 1).min(k - 1)].distance(path[i.saturating_sub(1)]).max(1e-6);
            for s in 0..=sides {
                let a = (s % sides) as f32 / sides as f32;
                let d = nrm * (a * TAU).cos() + b * (a * TAU).sin();
                let p = path[i] + d * r(i, a);
                self.vert(p, d + t * slope, &mat(i, p));
            }
        }
        let w = sides as u32 + 1;
        for i in 0..k as u32 - 1 {
            for s in 0..sides as u32 {
                let a = base + i * w + s;
                self.m.indices.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
        let Some(cap) = cap else { return };
        for end in [0, k - 1] {
            if r(end, 0.0) < 1e-4 {
                continue;
            }
            let t = if end == 0 { -tangent(0) } else { tangent(k - 1) };
            let c = self.vert(path[end], t, &cap(path[end]));
            let ring: Vec<u32> = (0..=sides as u32)
                .map(|s| {
                    let world = self.m.vertices[(base + end as u32 * w + s) as usize].pos;
                    let p = self.x.inverse().transform_point3(world.into());
                    let id = self.vert(p, t, &cap(p));
                    // Exactly the same point as on the wall: the inverse transform loses the low
                    // bits.
                    self.m.vertices[id as usize].pos = world;
                    id
                })
                .collect();
            for s in 0..sides {
                if end == 0 { self.tri(c, ring[s + 1], ring[s]) } else { self.tri(c, ring[s], ring[s + 1]) }
            }
        }
    }
    /// A log from a to b: taper, unevenness, ends with growth rings.
    pub fn log(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize, segs: usize, bark: Paint, wood: Paint, rings: bool) {
        let seed = bark.seed;
        let path: Vec<Vec3> = (0..=segs).map(|i| a.lerp(b, i as f32 / segs as f32)).collect();
        let d = (b - a).normalize();
        let shape = |i: usize, u: f32| r * (0.965 + 0.07 * hash1(seed * 31.7 + (i.min(segs)) as f32 * 3.1 + (u * sides as f32).round() * 5.3));
        let base = self.m.vertices.len();
        let end = |p: Vec3| wood.at(p);
        self.tube_with(&path, shape, sides, |_, p| bark.at(p), if rings { None } else { Some(&end) });
        if !rings {
            return;
        }
        // The end: heartwood, light and dark rings, bark along the edge.
        let w = sides + 1;
        for (end, dir) in [(0, -d), (segs, d)] {
            let c = path[end];
            let ring0 = base + end * w;
            let shade = [0.62, 1.12, 0.78, 1.2, 0.9];
            let rr = [0.0, 0.3, 0.58, 0.84, 1.0];
            let mut prev: Vec<u32> = Vec::new();
            for (k, (&q, &sh)) in rr.iter().zip(&shade).enumerate() {
                let ids: Vec<u32> = (0..sides)
                    .map(|s| {
                        let e = self.x.inverse().transform_point3(Vec3::from(self.m.vertices[ring0 + s].pos));
                        let p = c.lerp(e, q);
                        let mut m = wood.at(p);
                        m.albedo *= sh;
                        self.vert(p, dir, &m)
                    })
                    .collect();
                if k > 0 {
                    for s in 0..sides {
                        let (a0, a1, b0, b1) = (prev[s], prev[(s + 1) % sides], ids[s], ids[(s + 1) % sides]);
                        let mut f = vec![[a0, b0, b1]];
                        if k > 1 {
                            f.push([a0, b1, a1]);
                        }
                        for t in f {
                            if end == 0 { self.tri(t[0], t[2], t[1]) } else { self.tri(t[0], t[1], t[2]) }
                        }
                    }
                }
                prev = ids;
            }
        }
    }
    /// A turned part: a profile (radius, height) around the Y axis, from the bottom up along the
    /// outside.
    pub fn lathe(&mut self, prof: &[Vec2], sides: usize, paint: impl Into<Paint>) {
        let paint = paint.into();
        for w in prof.windows(2) {
            // Every link has its own normals: turned parts have crisp edges.
            let (a, b) = (w[0], w[1]);
            if a.x < 1e-5 && b.x < 1e-5 {
                continue;
            }
            let d = b - a;
            let n = Vec2::new(d.y, -d.x).normalize_or(Vec2::X);
            let base = self.m.vertices.len() as u32;
            for s in 0..=sides {
                let t = (s % sides) as f32 / sides as f32 * TAU;
                let dir = Vec3::new(t.cos(), 0.0, t.sin());
                for q in [a, b] {
                    let p = dir * q.x + Vec3::Y * q.y;
                    self.vert(p, dir * n.x + Vec3::Y * n.y, &paint.at(p));
                }
            }
            for s in 0..sides as u32 {
                let i = base + s * 2;
                if a.x > 1e-5 {
                    self.tri(i, i + 1, i + 2);
                }
                if b.x > 1e-5 {
                    self.tri(i + 2, i + 1, i + 3);
                }
            }
        }
    }
    pub fn lathe_at(&mut self, c: Vec3, prof: &[Vec2], sides: usize, paint: impl Into<Paint>) {
        let old = self.x;
        self.x = old * Affine3A::from_translation(c);
        self.lathe(prof, sides, paint);
        self.x = old;
    }
    /// A solid from a distance field, simplified to `target` triangles.
    pub fn solid(&mut self, f: &(impl Fn(Vec3) -> f32 + Sync), lo: Vec3, hi: Vec3, cell: f32, target: usize, sharp: bool, mat: impl Fn(Vec3, Vec3) -> Material) {
        let raw = simplify(&polygonize(f, lo, hi, cell, sharp), target);
        self.raw(&raw, |p| gradient(f, p, cell * 0.6), mat);
    }
    pub fn raw(&mut self, raw: &Raw, normal: impl Fn(Vec3) -> Vec3, mat: impl Fn(Vec3, Vec3) -> Material) {
        let base = self.m.vertices.len() as u32;
        for &p in &raw.p {
            let n = normal(p);
            self.vert(p, n, &mat(p, n));
        }
        self.m.indices.extend(raw.t.iter().flatten().map(|i| i + base));
    }
    /// A mesh with sharp edges: a vertex has its own normal for each group of faces that diverge by less than the angle
    /// with cosine `cos`.
    pub fn facets(&mut self, raw: &Raw, cos: f32, mat: impl Fn(Vec3, Vec3) -> Material) {
        let face: Vec<Vec3> = raw.t.iter().map(|t| { let [a, b, c] = t.map(|i| raw.p[i as usize]); (b - a).cross(c - a) }).collect();
        let unit: Vec<Vec3> = face.iter().map(|n| n.normalize_or(Vec3::Y)).collect();
        let mut at = vec![Vec::new(); raw.p.len()];
        for (k, t) in raw.t.iter().enumerate() {
            t.iter().for_each(|&i| at[i as usize].push(k));
        }
        for (k, t) in raw.t.iter().enumerate() {
            let ids = t.map(|i| {
                let n: Vec3 = at[i as usize].iter().filter(|&&o| unit[o].dot(unit[k]) > cos).map(|&o| face[o]).sum();
                let (p, n) = (raw.p[i as usize], n.normalize_or(unit[k]));
                self.vert(p, n, &mat(p, n))
            });
            self.m.indices.extend(ids);
            // On a sharp crest simplification occasionally folds a face inside out: such a face is visible
            // from both sides.
            let near = t.iter().flat_map(|&i| &at[i as usize]).filter(|&&o| o != k && unit[o].dot(unit[k]) < -0.2 && raw.t[o].iter().filter(|i| t.contains(i)).count() == 2);
            if near.count() >= 4 {
                ids.iter().for_each(|&i| self.m.vertices[i as usize].wind[3] |= FLAG_TWO_SIDED);
            }
        }
    }
    /// An icicle: a slightly crooked cone pointing down.
    pub fn icicle(&mut self, p: Vec3, len: f32, r: f32, sides: usize, m: Material) {
        let k = hash1(p.x * 91.7 + p.z * 37.3) - 0.5;
        let path = [p + Vec3::Y * 0.02, p - Vec3::Y * len * 0.45 + Vec3::X * k * 0.02, p - Vec3::Y * len + Vec3::X * k * 0.05];
        self.tube(&path, &[r, r * 0.55, 0.0], sides, m);
    }
}

pub fn hash1(x: f32) -> f32 {
    hu((x * 1024.0).round() as i32 as u32) as f32 / 4_294_967_296.0
}
/// Normals weighted by face area; coinciding points (seams, poles) count as one.
pub fn smooth_normals(p: &[Vec3], t: &[[u32; 3]]) -> Vec<Vec3> {
    let mut at: HashMap<[u32; 3], Vec3> = HashMap::new();
    let key = |v: Vec3| (v + 0.0).to_array().map(f32::to_bits);
    for f in t {
        let [a, b, c] = f.map(|i| p[i as usize]);
        let n = (b - a).cross(c - a);
        for q in [a, b, c] {
            *at.entry(key(q)).or_default() += n;
        }
    }
    p.iter().map(|&q| at.get(&key(q)).copied().unwrap_or(Vec3::Y).normalize_or(Vec3::Y)).collect()
}

/// Brings a mesh into the form the renderer needs: merges equal vertices, puts opaque faces first, then alpha cards,
/// glass last, each part ordered for the vertex cache.
pub fn finish(m: &mut MeshData) {
    finish_with(m, &mut Vec::<u8>::new());
}
pub fn finish_with<T: Copy>(m: &mut MeshData, extra: &mut Vec<T>) {
    let mut seen: HashMap<[u8; 32], u32> = HashMap::with_capacity(m.vertices.len());
    let map: Vec<u32> = m.vertices.iter().enumerate().map(|(i, v)| *seen.entry(bytemuck::cast(*v)).or_insert(i as u32)).collect();
    m.indices.iter_mut().for_each(|i| *i = map[*i as usize]);
    let tris: Vec<[u32; 3]> = m.indices.as_chunks::<3>().0.iter().copied().filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect();
    let class = |t: &[u32; 3]| { let f = m.vertices[t[0] as usize].wind[3]; if f & FLAG_GLASS != 0 { 2 } else { (f & FLAG_ALPHA_TEST != 0) as usize } };
    let mut parts: [Vec<u32>; 3] = [0, 1, 2].map(|k| tris.iter().filter(|t| class(t) == k).flatten().copied().collect());
    let (old, old_extra) = (std::mem::take(&mut m.vertices), std::mem::take(extra));
    m.indices.clear();
    for part in &mut parts {
        let order = optimize(part, old.len());
        let b = m.vertices.len() as u32;
        m.vertices.extend(order.iter().map(|&i| old[i as usize]));
        if !old_extra.is_empty() {
            extra.extend(order.iter().map(|&i| old_extra[i as usize]));
        }
        m.indices.extend(part.iter().map(|i| i + b));
    }
}

/// A box tree for the shading rays.
struct Bvh {
    nodes: Vec<(Vec3, Vec3, u32, u32)>, // box, start, count (0 = inner node: children start and start+1)
    tris: Vec<[Vec3; 3]>,
}
impl Bvh {
    fn new(mut tris: Vec<[Vec3; 3]>) -> Self {
        let mut nodes = vec![(Vec3::ZERO, Vec3::ZERO, 0, tris.len() as u32)];
        let mut stack = vec![(0usize, 0usize, tris.len())];
        while let Some((n, a, b)) = stack.pop() {
            let s = &mut tris[a..b];
            let (lo, hi) = s.iter().flatten().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), &p| (l.min(p), h.max(p)));
            if b - a <= 4 {
                nodes[n] = (lo, hi, a as u32, (b - a) as u32);
                continue;
            }
            let ax = (hi - lo).max_position();
            let mid = (b - a) / 2;
            s.select_nth_unstable_by(mid, |x, y| (x[0][ax] + x[1][ax] + x[2][ax]).total_cmp(&(y[0][ax] + y[1][ax] + y[2][ax])));
            let c = nodes.len();
            nodes.extend([(lo, hi, 0, 0); 2]);
            nodes[n] = (lo, hi, c as u32, 0);
            stack.extend([(c, a, a + mid), (c + 1, a + mid, b)]);
        }
        Self { nodes, tris }
    }
    /// Distance to the nearest hit no further than `max`.
    fn hit(&self, o: Vec3, d: Vec3, max: f32) -> f32 {
        let inv = d.recip();
        let (mut best, mut stack, mut sp) = (max, [0u32; 48], 1);
        while sp > 0 {
            sp -= 1;
            let (lo, hi, s, n) = self.nodes[stack[sp] as usize];
            let (a, b) = ((lo - o) * inv, (hi - o) * inv);
            let (t0, t1) = (a.min(b).max_element().max(0.0), a.max(b).min_element().min(best));
            if t0 > t1 {
                continue;
            }
            if n == 0 {
                stack[sp] = s;
                stack[sp + 1] = s + 1;
                sp += 2;
                continue;
            }
            for [a, b, c] in &self.tris[s as usize..(s + n) as usize] {
                let (e1, e2) = (*b - *a, *c - *a);
                let h = d.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-12 {
                    continue;
                }
                let s = (o - *a) / det;
                let u = s.dot(h);
                let q = s.cross(e1);
                let v = d.dot(q);
                let t = e2.dot(q);
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1e-5 && t < best {
                    best = t;
                }
            }
        }
        best
    }
}
/// Bakes sky visibility into params.a (multiplied by what is already there). `reach` is the ray
/// length, `ground` whether to count snow at y = 0, `rays` the number of rays.
pub fn bake_ao(m: &mut MeshData, reach: f32, ground: bool, rays: usize, floor: f32) {
    let vs = &m.vertices;
    let tris: Vec<[Vec3; 3]> = m.indices.as_chunks::<3>().0.iter().filter(|t| vs[t[0] as usize].wind[3] & (FLAG_ALPHA_TEST | FLAG_GLASS) == 0).map(|t| t.map(|i| Vec3::from(vs[i as usize].pos))).collect();
    if tris.is_empty() {
        return;
    }
    let bvh = Bvh::new(tris);
    m.vertices.par_iter_mut().for_each(|v| {
        let n = Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).normalize_or(Vec3::Y);
        let p = Vec3::from(v.pos);
        let o = p + n * reach * 0.004 + n * 1e-4;
        let (t, b) = n.any_orthonormal_pair();
        let turn = hash1(p.x * 13.1 + p.y * 71.7 + p.z * 37.9) * TAU;
        let mut open = 0.0;
        for i in 0..rays {
            let (u, a) = ((i as f32 + 0.5) / rays as f32, i as f32 * 2.399_963 + turn);
            let (r, z) = (u.sqrt(), (1.0 - u).sqrt());
            let d = t * r * a.cos() + b * r * a.sin() + n * z;
            let h = bvh.hit(o, d, reach) / reach;
            let mut w = h * h;
            if ground && d.y < 0.0 {
                // The snow under a model is bright: it only dims the light close up.
                w = w.min(0.45 + 0.55 * (o.y.max(0.0) / -d.y / reach).min(1.0));
            }
            open += w;
        }
        let ao = floor + (1.0 - floor) * open / rays as f32;
        v.params[3] = unorm(ao * v.params[3] as f32 / 255.0);
    });
}

/// Opaque faces whose back can be seen from outside: (middle, area, share of sky visible from the front and from the
/// back, material). `ground`: rays below the snow (y = 0) are not counted.
#[cfg(test)]
pub fn open_backs(m: &MeshData, ground: bool) -> Vec<(Vec3, f32, f32, f32, [u8; 4])> {
    let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
    let solid: Vec<&[u32; 3]> = m.indices.as_chunks::<3>().0.iter().filter(|t| m.vertices[t[0] as usize].wind[3] == 0).collect();
    let bvh = Bvh::new(m.indices.as_chunks::<3>().0.iter().filter(|t| m.vertices[t[0] as usize].wind[3] & (FLAG_ALPHA_TEST | FLAG_GLASS) == 0).map(|t| t.map(p)).collect());
    let (lo, hi) = m.bounds();
    let far = (hi - lo).length() * 2.0;
    let seen = |a: Vec3, n: Vec3| {
        let (t, b) = n.any_orthonormal_pair();
        (0..48)
            .filter(|&i| {
                let (u, a2) = ((i as f32 + 0.5) / 48.0, i as f32 * 2.399_963);
                let (r, z) = (u.sqrt(), (1.0 - u).sqrt());
                let d = t * r * a2.cos() + b * r * a2.sin() + n * z;
                let reach = if ground && d.y < 0.0 { return false } else { far };
                bvh.hit(a + n * 1e-4, d, reach) >= reach
            })
            .count() as f32
            / 48.0
    };
    solid
        .par_iter()
        .filter_map(|t| {
            let [a, b, c] = t.map(p);
            let n = (b - a).cross(c - a);
            let (mid, area, n) = ((a + b + c) / 3.0, n.length() * 0.5, n.normalize_or_zero());
            if area < 1e-7 || (ground && mid.y < 0.03) {
                return None;
            }
            let back = seen(mid, -n);
            (back > 0.0).then(|| (mid, area, seen(mid, n), back, m.vertices[t[0] as usize].albedo))
        })
        .collect()
}
