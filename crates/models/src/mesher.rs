//! Distance field -> mesh: surface nets with QEF for sharp edges, quadric simplification, cuts
//! along material borders, index order for the vertex cache.
use glam::{Mat3, Vec3};
use rayon::prelude::*;
use std::{cmp::Reverse, collections::BinaryHeap, collections::HashMap};

/// A bare closed mesh: material and normals are added later from functions of a point.
#[derive(Clone, Default)]
pub struct Raw {
    pub p: Vec<Vec3>,
    pub t: Vec<[u32; 3]>,
}
/// The gradient of a field (unit length), four samples on a tetrahedron.
pub fn gradient(f: &impl Fn(Vec3) -> f32, p: Vec3, e: f32) -> Vec3 {
    let k = [Vec3::new(1., -1., -1.), Vec3::new(-1., -1., 1.), Vec3::new(-1., 1., -1.), Vec3::ONE];
    k.iter().map(|&d| d * f(p + d * e)).sum::<Vec3>().normalize_or(Vec3::Y)
}

const B: usize = 8;
const S: usize = B + 1;

/// Turns a field into a closed mesh. The field is positive outside and on the border of the box.
/// Blocks of 8³ far from the surface are dropped by a single value at their centre, so the field
/// must not grow faster than ~1.35 per unit of length.
pub fn polygonize(f: &(impl Fn(Vec3) -> f32 + Sync), lo: Vec3, hi: Vec3, cell: f32, sharp: bool) -> Raw {
    let lo = lo - cell * 1.5;
    let n = ((hi + cell * 1.5 - lo) / cell / B as f32).ceil().as_uvec3().max(glam::UVec3::ONE);
    let nb = [n.x as usize, n.y as usize, n.z as usize];
    let dim = nb.map(|x| x * B);
    let at = |i: usize, j: usize, k: usize| lo + Vec3::new(i as f32, j as f32, k as f32) * cell;
    struct Block {
        o: [usize; 3],
        s: Box<[f32; S * S * S]>,
        verts: Vec<(u32, Vec3)>,
    }
    let si = |i: usize, j: usize, k: usize| i + S * (j + S * k);
    let reach = cell * B as f32 * 0.866 * 1.35;
    let blocks: Vec<Block> = (0..nb[0] * nb[1] * nb[2])
        .into_par_iter()
        .filter_map(|bi| {
            let o = [bi % nb[0] * B, bi / nb[0] % nb[1] * B, bi / nb[0] / nb[1] * B];
            if f(at(o[0], o[1], o[2]) + cell * B as f32 * 0.5).abs() > reach {
                return None;
            }
            let mut s = Box::new([0f32; S * S * S]);
            for k in 0..S {
                for j in 0..S {
                    for i in 0..S {
                        s[si(i, j, k)] = f(at(o[0] + i, o[1] + j, o[2] + k));
                    }
                }
            }
            let mut verts = Vec::new();
            for k in 0..B {
                for j in 0..B {
                    for i in 0..B {
                        let c = |q: usize| s[si(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))];
                        let mask = (0..8).fold(0u32, |m, q| m | ((c(q) < 0.0) as u32) << q);
                        if mask == 0 || mask == 255 {
                            continue;
                        }
                        let base = at(o[0] + i, o[1] + j, o[2] + k);
                        let corner = |q: usize| base + Vec3::new((q & 1) as f32, (q >> 1 & 1) as f32, (q >> 2) as f32) * cell;
                        let (mut hits, mut nh) = ([Vec3::ZERO; 12], 0);
                        for a in 0..8usize {
                            for d in 0..3 {
                                let b = a | 1 << d;
                                if b != a && (mask >> a ^ mask >> b) & 1 == 1 {
                                    let (x, y) = (c(a), c(b));
                                    hits[nh] = corner(a).lerp(corner(b), x / (x - y));
                                    nh += 1;
                                }
                            }
                        }
                        let mid = hits[..nh].iter().sum::<Vec3>() / nh as f32;
                        let p = if sharp { qef(f, &hits[..nh], mid, cell) } else {
                            let g = gradient(f, mid, cell * 0.3);
                            mid - g * f(mid).clamp(-0.5 * cell, 0.5 * cell)
                        };
                        let p = p.clamp(base + cell * 0.02, base + cell * 0.98);
                        verts.push(((o[0] + i + dim[0] * (o[1] + j + dim[1] * (o[2] + k))) as u32, p));
                    }
                }
            }
            Some(Block { o, s, verts })
        })
        .collect();

    let mut index = vec![u32::MAX; dim[0] * dim[1] * dim[2]];
    let mut out = Raw::default();
    for b in &blocks {
        for &(c, p) in &b.verts {
            index[c as usize] = out.p.len() as u32;
            out.p.push(p);
        }
    }
    let stride = [1, dim[0], dim[0] * dim[1]];
    let sstride = [1, S, S * S];
    for b in &blocks {
        for k in 0..B {
            for j in 0..B {
                for i in 0..B {
                    let (q, g) = (si(i, j, k), [b.o[0] + i, b.o[1] + j, b.o[2] + k]);
                    let c = g[0] + dim[0] * (g[1] + dim[1] * g[2]);
                    for a in 0..3 {
                        let (d0, d1) = (b.s[q] < 0.0, b.s[q + sstride[a]] < 0.0);
                        let (u, w) = ((a + 1) % 3, (a + 2) % 3);
                        if d0 == d1 || g[u] == 0 || g[w] == 0 {
                            continue;
                        }
                        let mut v = [index[c - stride[u] - stride[w]], index[c - stride[w]], index[c], index[c - stride[u]]];
                        debug_assert!(!v.contains(&u32::MAX), "a block near the surface was dropped: the field is too steep");
                        if v.contains(&u32::MAX) {
                            continue;
                        }
                        if !d0 {
                            v.reverse();
                        }
                        let p = v.map(|i| out.p[i as usize]);
                        if p[0].distance_squared(p[2]) <= p[1].distance_squared(p[3]) {
                            out.t.extend([[v[0], v[1], v[2]], [v[0], v[2], v[3]]]);
                        } else {
                            out.t.extend([[v[0], v[1], v[3]], [v[1], v[2], v[3]]]);
                        }
                    }
                }
            }
        }
    }
    out
}

/// The point that lies best on the tangent planes: preserves edges and corners.
fn qef(f: &impl Fn(Vec3) -> f32, hits: &[Vec3], mid: Vec3, cell: f32) -> Vec3 {
    let (mut m, mut r) = (Mat3::from_diagonal(Vec3::splat(0.08)), Vec3::ZERO);
    for &h in hits {
        let n = gradient(f, h, cell * 0.08);
        m += Mat3::from_cols(n * n.x, n * n.y, n * n.z);
        r += n * n.dot(h - mid);
    }
    mid + (m.inverse() * r).clamp_length_max(cell)
}

#[derive(Clone, Copy, Default)]
struct Quadric([f64; 10]);
impl Quadric {
    fn plane(n: Vec3, d: f32, w: f32) -> Self {
        let (a, b, c, d, w) = (n.x as f64, n.y as f64, n.z as f64, d as f64, w as f64);
        Self([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|x| x * w))
    }
    fn add(&self, o: &Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + o.0[i]))
    }
    fn eval(&self, p: Vec3) -> f64 {
        let (x, y, z, q) = (p.x as f64, p.y as f64, p.z as f64, &self.0);
        q[0] * x * x + 2.0 * q[1] * x * y + 2.0 * q[2] * x * z + 2.0 * q[3] * x + q[4] * y * y + 2.0 * q[5] * y * z + 2.0 * q[6] * y + q[7] * z * z + 2.0 * q[8] * z + q[9]
    }
    fn best(&self, a: Vec3, b: Vec3) -> Vec3 {
        let q = &self.0;
        let mid = (a + b) * 0.5;
        // Pull slightly towards the middle of the edge: on flat areas the point is undefined.
        let l = 1e-3 * (q[0] + q[4] + q[7]) + 1e-18;
        let m = glam::DMat3::from_cols_array(&[q[0] + l, q[1], q[2], q[1], q[4] + l, q[5], q[2], q[5], q[7] + l]);
        let r = glam::DVec3::new(-q[3], -q[6], -q[8]) + mid.as_dvec3() * l;
        let p = (m.inverse() * r).as_vec3();
        if p.is_finite() && p.distance(mid) < a.distance(b) { p } else { mid }
    }
}

/// Simplifies a closed mesh to `target` triangles by collapsing edges.
pub fn simplify(m: &Raw, target: usize) -> Raw {
    simplify_regions(m, &mut Vec::new(), target)
}
/// The same with colour regions of faces: the borders of the regions stay in place.
pub fn simplify_regions(m: &Raw, reg: &mut Vec<u32>, target: usize) -> Raw {
    let (mut p, mut t) = (m.p.clone(), m.t.clone());
    let mut q = vec![Quadric::default(); p.len()];
    let mut facing = vec![Vec3::ZERO; p.len()];
    let mut adj: Vec<Vec<u32>> = vec![Vec::new(); p.len()];
    for (i, f) in t.iter().enumerate() {
        let [a, b, c] = f.map(|v| p[v as usize]);
        let n = (b - a).cross(c - a);
        let area = n.length();
        let n = n.normalize_or_zero();
        let k = Quadric::plane(n, -n.dot(a), area);
        for &v in f {
            q[v as usize] = q[v as usize].add(&k);
            facing[v as usize] += n * area;
            adj[v as usize].push(i as u32);
        }
    }
    // Vertex kind: 0 inside a region, 1 on the border of two regions, 2 a junction of borders (does
    // not move).
    let mut kind = vec![0u8; p.len()];
    let mut seam: std::collections::HashSet<(u32, u32)> = Default::default();
    if !reg.is_empty() {
        let mut half: HashMap<(u32, u32), usize> = HashMap::with_capacity(t.len() * 3);
        for (i, f) in t.iter().enumerate() {
            for e in 0..3 {
                half.insert((f[e], f[(e + 1) % 3]), i);
            }
        }
        let mut deg = vec![0u8; p.len()];
        for (i, f) in t.iter().enumerate() {
            for e in 0..3 {
                let (a, b) = (f[e], f[(e + 1) % 3]);
                if half.get(&(b, a)).is_some_and(|&j| reg[j] != reg[i]) {
                    seam.insert((a.min(b), a.max(b)));
                    // A plane along the border, across the face: moving a colour line is expensive.
                    let [x, y, z] = f.map(|v| p[v as usize]);
                    let d = p[b as usize] - p[a as usize];
                    let n = d.cross((y - x).cross(z - x)).normalize_or_zero();
                    let k = Quadric::plane(n, -n.dot(p[a as usize]), 60.0 * d.length_squared());
                    for v in [a, b] {
                        q[v as usize] = q[v as usize].add(&k);
                        deg[v as usize] += 1;
                    }
                }
            }
        }
        kind = deg.iter().map(|&d| if d == 0 { 0 } else if d == 4 { 1 } else { 2 }).collect();
    }
    let place = |p: &[Vec3], kind: &[u8], s: &Quadric, a: usize, b: usize| match kind[a].cmp(&kind[b]) {
        std::cmp::Ordering::Greater => p[a],
        std::cmp::Ordering::Less => p[b],
        _ => s.best(p[a], p[b]),
    };
    let mut stamp = vec![0u32; p.len()];
    let mut heap = BinaryHeap::new();
    let cost = |p: &[Vec3], q: &[Quadric], kind: &[u8], a: u32, b: u32| {
        let s = q[a as usize].add(&q[b as usize]);
        let l = p[a as usize].distance_squared(p[b as usize]) as f64;
        ((s.eval(place(p, kind, &s, a as usize, b as usize)).max(0.0) + 2e-5 * l * l) as f32).to_bits()
    };
    for f in &t {
        for e in 0..3 {
            let (a, b) = (f[e], f[(e + 1) % 3]);
            if a < b {
                heap.push(Reverse((cost(&p, &q, &kind, a, b), a, b, 0u32, 0u32)));
            }
        }
    }
    let mut left = t.len();
    let (mut na, mut nb): (Vec<u32>, Vec<u32>) = (Vec::new(), Vec::new());
    while left > target {
        let Some(Reverse((c, a, b, sa, sb))) = heap.pop() else { break };
        if !reg.is_empty() && f32::from_bits(c) > 3e-7 {
            break; // beyond this the pattern suffers
        }
        let (ia, ib) = (a as usize, b as usize);
        if stamp[ia] != sa || stamp[ib] != sb {
            continue;
        }
        let on_seam = kind[ia] == 1 && kind[ib] == 1 || kind[ia].max(kind[ib]) == 2;
        if kind[ia].min(kind[ib]) == 2 || kind[ia].min(kind[ib]) == 1 && on_seam && !seam.contains(&(a.min(b), a.max(b))) {
            continue;
        }
        let ring = |v: u32, out: &mut Vec<u32>, t: &[[u32; 3]], adj: &[Vec<u32>]| {
            out.clear();
            for &f in &adj[v as usize] {
                out.extend(t[f as usize].iter().filter(|&&w| w != v));
            }
            out.sort_unstable();
            out.dedup();
        };
        ring(a, &mut na, &t, &adj);
        ring(b, &mut nb, &t, &adj);
        // The connectivity condition: an edge has exactly two common neighbours, otherwise the mesh
        // stops being closed.
        if na.iter().filter(|v| nb.binary_search(v).is_ok()).count() != 2 || na.len() + nb.len() < 9 {
            continue;
        }
        let s = q[ia].add(&q[ib]);
        let x = place(&p, &kind, &s, ia, ib);
        let ok = |v: u32, o: u32| {
            adj[v as usize].iter().all(|&f| {
                let f = t[f as usize];
                if f.contains(&o) {
                    return true;
                }
                let old = f.map(|w| p[w as usize]);
                let new = f.map(|w| if w == v { x } else { p[w as usize] });
                let (n0, n1) = ((old[1] - old[0]).cross(old[2] - old[0]), (new[1] - new[0]).cross(new[2] - new[0]));
                let long = |f: &[Vec3; 3]| (f[1] - f[0]).length_squared().max((f[2] - f[1]).length_squared()).max((f[0] - f[2]).length_squared());
                // Narrow faces are tolerated only if they do not get narrower.
                let (q0, q1) = (n0.length() / long(&old).max(1e-20), n1.length() / long(&new).max(1e-20));
                // A face must not turn against the original surface, even over many steps.
                let up = f.iter().map(|&w| if w == v { (facing[ia] + facing[ib]).normalize_or_zero() } else { facing[w as usize].normalize_or_zero() }).sum::<Vec3>();
                n0.dot(n1) > 0.35 * n0.length() * n1.length() && q1 > 0.08f32.min(q0 * 0.75) && n1.dot(up) > 0.5 * n1.length()
            })
        };
        if !ok(a, b) || !ok(b, a) {
            continue;
        }
        p[ia] = x;
        q[ia] = s;
        kind[ia] = kind[ia].max(kind[ib]);
        facing[ia] = facing[ia] + facing[ib];
        stamp[ia] += 1;
        stamp[ib] = u32::MAX;
        for f in std::mem::take(&mut adj[ib]) {
            let tri = &mut t[f as usize];
            if tri.contains(&a) {
                let c = *tri.iter().find(|&&w| w != a && w != b).unwrap();
                adj[ia].retain(|&g| g != f);
                adj[c as usize].retain(|&g| g != f);
                *tri = [u32::MAX; 3];
                left -= 1;
            } else {
                tri.iter_mut().filter(|w| **w == b).for_each(|w| *w = a);
                adj[ia].push(f);
            }
        }
        ring(a, &mut na, &t, &adj);
        for &c in &na {
            let (u, w) = (a.min(c), a.max(c));
            if !seam.is_empty() && seam.remove(&(b.min(c), b.max(c))) {
                seam.insert((u, w));
            }
            heap.push(Reverse((cost(&p, &q, &kind, u, w), u, w, stamp[u as usize], stamp[w as usize])));
        }
    }
    if !reg.is_empty() {
        *reg = reg.iter().zip(&t).filter(|(_, f)| f[0] != u32::MAX).map(|x| *x.0).collect();
    }
    compact(&p, t.into_iter().filter(|f| f[0] != u32::MAX))
}

fn compact(p: &[Vec3], t: impl Iterator<Item = [u32; 3]>) -> Raw {
    let mut map = vec![u32::MAX; p.len()];
    let mut out = Raw::default();
    out.t = t
        .map(|f| {
            f.map(|v| {
                if map[v as usize] == u32::MAX {
                    map[v as usize] = out.p.len() as u32;
                    out.p.push(p[v as usize]);
                }
                map[v as usize]
            })
        })
        .collect();
    out
}

/// Cuts triangles along the line `g = 0`: the colour border becomes crisp at any mesh density. `locked`
/// remembers the vertices on borders already drawn, so a new cut does not move them.
pub fn cut(m: &mut Raw, locked: &mut Vec<bool>, g: impl Fn(Vec3) -> f32) {
    let mut val: Vec<f32> = m.p.iter().map(|&p| g(p)).collect();
    locked.resize(m.p.len(), false);
    // A vertex near the line is moved onto it, so as not to breed needles.
    for f in &m.t {
        for e in 0..3 {
            let (a, b) = (f[e] as usize, f[(e + 1) % 3] as usize);
            if val[a] * val[b] < 0.0 {
                let k = val[a] / (val[a] - val[b]);
                let (i, k) = if k < 0.12 { (a, k) } else if k > 0.88 { (b, k) } else { continue };
                if locked[i] {
                    continue;
                }
                locked[i] = true;
                m.p[i] = m.p[a].lerp(m.p[b], k);
                val[i] = 0.0;
            }
        }
    }
    let mut mids: HashMap<(u32, u32), u32> = HashMap::new();
    let mut out = Vec::with_capacity(m.t.len());
    let p = &mut m.p;
    for f in &m.t {
        let s = f.map(|v| val[v as usize]);
        if !(s.iter().any(|&x| x > 0.0) && s.iter().any(|&x| x < 0.0)) {
            out.push(*f);
            continue;
        }
        let mut split = |a: u32, b: u32| {
            let (a, b) = (a.min(b), a.max(b));
            *mids.entry((a, b)).or_insert_with(|| {
                let (pa, pb) = (p[a as usize], p[b as usize]);
                // The field along an edge is not linear: refine by bisection.
                let (mut lo, mut hi, sa) = (0.0f32, 1.0f32, val[a as usize] > 0.0);
                for _ in 0..7 {
                    let k = (lo + hi) * 0.5;
                    if (g(pa.lerp(pb, k)) > 0.0) == sa { lo = k } else { hi = k }
                }
                p.push(pa.lerp(pb, ((lo + hi) * 0.5).clamp(0.04, 0.96)));
                p.len() as u32 - 1
            })
        };
        // Rotate so that the lone vertex (or the zero one) comes first.
        let k = (0..3).find(|&k| s[k] == 0.0).unwrap_or_else(|| (0..3).find(|&k| s[k] * s[(k + 1) % 3] < 0.0 && s[k] * s[(k + 2) % 3] < 0.0).unwrap());
        let [a, b, c] = [f[k], f[(k + 1) % 3], f[(k + 2) % 3]];
        if s[k] == 0.0 {
            let x = split(b, c);
            out.extend([[a, b, x], [a, x, c]]);
        } else {
            let (x, y) = (split(a, b), split(a, c));
            out.extend([[a, x, y], [x, b, c], [x, c, y]]);
        }
    }
    m.t = out;
    locked.resize(m.p.len(), true);
}

/// Splits edges longer than `max(middle)`: fine patterns do not get lost inside large faces.
pub fn refine(m: &mut Raw, max: impl Fn(Vec3) -> f32) {
    for _ in 0..4 {
        let mut mids: HashMap<(u32, u32), u32> = HashMap::new();
        let mut out = Vec::with_capacity(m.t.len());
        let p = &mut m.p;
        for f in &m.t {
            let e: [Option<u32>; 3] = std::array::from_fn(|k| {
                let (a, b) = (f[k].min(f[(k + 1) % 3]), f[k].max(f[(k + 1) % 3]));
                let (pa, pb) = (p[a as usize], p[b as usize]);
                let c = (pa + pb) * 0.5;
                (pa.distance(pb) > max(c)).then(|| *mids.entry((a, b)).or_insert_with(|| { p.push(c); p.len() as u32 - 1 }))
            });
            let n = e.iter().flatten().count();
            if n == 0 {
                out.push(*f);
            } else if n == 3 {
                let [x, y, z] = e.map(Option::unwrap);
                out.extend([[f[0], x, z], [x, f[1], y], [z, y, f[2]], [x, y, z]]);
            } else {
                // Rotate: the first edge is cut, and with two cuts the last one is untouched.
                let k = (0..3).find(|&k| e[k].is_some() && (n == 1 || e[(k + 1) % 3].is_some())).unwrap();
                let [a, b, c] = [f[k], f[(k + 1) % 3], f[(k + 2) % 3]];
                let x = e[k].unwrap();
                if n == 1 {
                    out.extend([[a, x, c], [x, b, c]]);
                } else {
                    let y = e[(k + 1) % 3].unwrap();
                    out.extend([[x, b, y], [a, x, y], [a, y, c]]);
                }
            }
        }
        let done = out.len() == m.t.len();
        m.t = out;
        if done {
            break;
        }
    }
}

/// Triangle order for the vertex cache (Forsyth) and vertex order for sequential reading. Returns
/// the permutation: new vertex i used to be vertex `order[i]`.
pub fn optimize(indices: &mut [u32], vertices: usize) -> Vec<u32> {
    const CACHE: usize = 32;
    let nt = indices.len() / 3;
    let mut live = vec![0u32; vertices];
    indices.iter().for_each(|&i| live[i as usize] += 1);
    let mut start = vec![0u32; vertices + 1];
    for i in 0..vertices {
        start[i + 1] = start[i] + live[i];
    }
    let mut fill = start.clone();
    let mut tris = vec![0u32; indices.len()];
    for (i, &v) in indices.iter().enumerate() {
        tris[fill[v as usize] as usize] = (i / 3) as u32;
        fill[v as usize] += 1;
    }
    let vscore = |pos: usize, live: u32| -> f32 {
        if live == 0 {
            return -1.0;
        }
        let c = if pos < 3 { 0.75 } else if pos < CACHE { (1.0 - (pos - 3) as f32 / (CACHE - 3) as f32).powf(1.5) } else { 0.0 };
        c + 2.0 / (live as f32).sqrt()
    };
    let mut score: Vec<f32> = live.iter().map(|&l| vscore(usize::MAX, l)).collect();
    let mut done = vec![false; nt];
    let mut cache: Vec<u32> = Vec::with_capacity(CACHE + 3);
    let mut out = Vec::with_capacity(indices.len());
    let (mut scan, mut best) = (0usize, None);
    for _ in 0..nt {
        let t = best.unwrap_or_else(|| {
            while done[scan] {
                scan += 1;
            }
            scan
        });
        done[t] = true;
        let f = [indices[t * 3], indices[t * 3 + 1], indices[t * 3 + 2]];
        out.extend(f);
        for v in f {
            live[v as usize] -= 1;
            cache.retain(|&c| c != v);
        }
        cache.splice(0..0, f);
        for (i, &v) in cache.iter().enumerate() {
            score[v as usize] = vscore(if i < CACHE { i } else { usize::MAX }, live[v as usize]);
        }
        cache.truncate(CACHE);
        let mut top = -1.0;
        best = None;
        for &v in &cache {
            for &t in &tris[start[v as usize] as usize..start[v as usize + 1] as usize] {
                if !done[t as usize] {
                    let s: f32 = (0..3).map(|k| score[indices[t as usize * 3 + k] as usize]).sum();
                    if s > top {
                        (top, best) = (s, Some(t as usize));
                    }
                }
            }
        }
    }
    let (mut map, mut order) = (vec![u32::MAX; vertices], Vec::with_capacity(vertices));
    for (o, i) in indices.iter_mut().zip(out) {
        if map[i as usize] == u32::MAX {
            map[i as usize] = order.len() as u32;
            order.push(i);
        }
        *o = map[i as usize];
    }
    order
}
