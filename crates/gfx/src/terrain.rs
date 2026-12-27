//! Terrain: textures from `World` and quadtree node selection (CDLOD).
use crate::cull::Frustum;
use core3d::{grid::Grid, noise, scene::*};
use glam::{Vec2, Vec3, Vec4, vec2, vec3};
use gpu::{mtl::*, *};
use rayon::prelude::*;

/// Cells along the side of one mesh patch.
pub const PATCH: usize = 32;
/// Cell of the finest level next to the rider, m.
pub const NEAR_CELL: f32 = 0.0625;
pub const FAR_CELL: f32 = 8.0;

pub fn grid_u(g: &Grid<impl Copy>) -> (Vec4, Vec4) {
    (Vec4::new(g.origin.x, g.origin.y, 1.0 / g.cell, g.cell), Vec4::new(g.w as f32, g.h as f32, 1.0 / g.w as f32, 1.0 / g.h as f32))
}
fn half(v: f32) -> u16 {
    core3d::mesh::f16(v)
}
fn r32(gpu: &Gpu, g: &Grid<f32>) -> Texture {
    gpu.texture_from(MTLPixelFormat::R32Float, g.w, g.h, 4, bytemuck::cast_slice(&g.data), false)
}
/// Height of the far mountains: 16 bits over their full range give a step of a couple of centimetres with a
/// 16 metre cell. Returns the bottom and the span.
fn r16_height(gpu: &Gpu, g: &Grid<f32>) -> (Texture, Vec2) {
    let (lo, hi) = g.data.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let k = 65535.0 / (hi - lo).max(1.0);
    let d: Vec<u16> = g.data.par_iter().map(|v| ((v - lo) * k + 0.5) as u16).collect();
    (gpu.texture_from(MTLPixelFormat::R16Unorm, g.w, g.h, 2, bytemuck::cast_slice(&d), false), vec2(lo, (hi - lo).max(1.0)))
}
/// Every `k`-th grid node. The nodes stay where they are, only the step changes.
pub fn thin<T: Copy + Send + Sync>(g: &Grid<T>, k: usize) -> Grid<T> {
    let (w, h) = (g.w.div_ceil(k), g.h.div_ceil(k));
    Grid { origin: g.origin, cell: g.cell * k as f32, w, h, data: (0..w * h).into_par_iter().map(|i| g.data[i / w * k * g.w + i % w * k]).collect() }
}
fn r16(gpu: &Gpu, g: &Grid<f32>) -> Texture {
    let d: Vec<u16> = g.data.par_iter().map(|v| half(*v)).collect();
    gpu.texture_from(MTLPixelFormat::R16Float, g.w, g.h, 2, bytemuck::cast_slice(&d), false)
}
/// A copy in GPU memory with lossless hardware compression, about half the size. The M1 lacks it and keeps
/// the source texture. The source is released at once: on the long way down a new section is built while the
/// old one is still in memory.
fn compact(gpu: &Gpu, t: Texture) -> Texture {
    if !gpu.device.supportsFamily(MTLGPUFamily::Apple8) {
        return t;
    }
    let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(t.pixelFormat(), t.width(), t.height(), t.mipmapLevelCount() > 1) };
    d.setUsage(MTLTextureUsage::ShaderRead);
    d.setStorageMode(MTLStorageMode::Private);
    d.setCompressionType(MTLTextureCompressionType::Lossy);
    let Some(out) = gpu.device.newTextureWithDescriptor(&d) else { return t };
    // In strips: the whole thing is too large to finish uploading within a frame.
    const ROWS: usize = 256;
    for level in 0..t.mipmapLevelCount() {
        let h = (t.height() >> level).max(1);
        for y in (0..h).step_by(ROWS) {
            let (t, out) = (t.clone(), out.clone());
            gpu.run(move |cb| {
                let e = cb.blitCommandEncoder().unwrap();
                gpu::copy_rows(&e, &t, &out, level, y, (h - y).min(ROWS));
                e.endEncoding();
            });
        }
    }
    out
}
/// Gradient of the B-spline surface at every `s`-th node, with mips.
fn gradient(gpu: &Gpu, g: &Grid<f32>, s: usize) -> Texture {
    let (w, h) = (g.w.div_ceil(s), g.h.div_ceil(s));
    let t = gpu.texture(MTLPixelFormat::RG16Float, w, h, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, true);
    // In strips: for the far mountains the whole grid would add another fifteen megabytes at the peak.
    for y in (0..h).step_by(256) {
        let rows = (h - y).min(256);
        let d: Vec<[u16; 2]> = (y * w..(y + rows) * w)
            .into_par_iter()
            .map(|k| {
                let (i, j) = ((k % w * s) as i32, (k / w * s) as i32);
                // Derivative of a cubic B-spline exactly at a node.
                let row = |b: i32| (g.at(i + 1, j + b) - g.at(i - 1, j + b)) * 0.5;
                let col = |a: i32| (g.at(i + a, j + 1) - g.at(i + a, j - 1)) * 0.5;
                let f = |x: &dyn Fn(i32) -> f32| (x(-1) + 4.0 * x(0) + x(1)) / (6.0 * g.cell);
                [half(f(&row)), half(f(&col))]
            })
            .collect();
        let part = MTLRegion { origin: MTLOrigin { x: 0, y, z: 0 }, size: MTLSize { width: w, height: rows, depth: 1 } };
        unsafe { t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(part, 0, std::ptr::NonNull::new(d.as_ptr() as *mut _).unwrap(), w * 4) };
    }
    gpu.mips(&t);
    t
}

/// Minimum and maximum heights in blocks, as a pyramid: node bounds without walking the grid during a frame.
struct Bounds {
    origin: Vec2,
    block: f32,
    levels: Vec<Grid<Vec2>>,
}
impl Bounds {
    fn new(g: &Grid<f32>, nodes: usize) -> Self {
        let (w, h) = (g.w.div_ceil(nodes), g.h.div_ceil(nodes));
        let data = (0..w * h)
            .into_par_iter()
            .map(|k| {
                let (i, j) = ((k % w * nodes) as i32, (k / w * nodes) as i32);
                let mut m = vec2(f32::MAX, f32::MIN);
                for b in -1..=nodes as i32 + 1 {
                    for a in -1..=nodes as i32 + 1 {
                        let v = g.at(i + a, j + b);
                        m = vec2(m.x.min(v), m.y.max(v));
                    }
                }
                m
            })
            .collect();
        let mut levels = vec![Grid { origin: Vec2::ZERO, cell: 1.0, w, h, data }];
        while levels.last().unwrap().w > 1 || levels.last().unwrap().h > 1 {
            let p = levels.last().unwrap();
            let (w, h) = (p.w.div_ceil(2), p.h.div_ceil(2));
            let mut n = Grid::filled(Vec2::ZERO, 1.0, w, h, Vec2::ZERO);
            for j in 0..h {
                for i in 0..w {
                    let c = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| p.at((i * 2 + a) as i32, (j * 2 + b) as i32));
                    n.data[j * w + i] = vec2(c.iter().map(|c| c.x).fold(f32::MAX, f32::min), c.iter().map(|c| c.y).fold(f32::MIN, f32::max));
                }
            }
            levels.push(n);
        }
        Self { origin: g.origin, block: g.cell * nodes as f32, levels }
    }
    fn get(&self, p: Vec2, size: f32) -> Vec2 {
        let l = ((size / self.block).log2().ceil().max(0.0) as usize).min(self.levels.len() - 1);
        let g = &self.levels[l];
        let c = ((p + 0.01 - self.origin) / (self.block * (1u32 << l) as f32)).floor();
        let (i, j) = (c.x as i32, c.y as i32);
        // A node may lie on a block boundary.
        [(0, 0), (1, 0), (0, 1), (1, 1)].iter().fold(vec2(f32::MAX, f32::MIN), |m, (a, b)| {
            let v = g.at(i + a, j + b);
            vec2(m.x.min(v.x), m.y.max(v.y))
        })
    }
}

struct Tree {
    origin: Vec2,
    lo: Vec2,
    hi: Vec2,
    /// A hole: the near mesh draws here.
    skip: Option<(Vec2, Vec2)>,
    cell: f32,
    levels: u32,
    bounds: Bounds,
    pad: f32,
}
impl Tree {
    fn select(&self, out: &mut Vec<Vec4>, fr: &Frustum, eye: Vec2, focus: Vec2, eye_h: f32, range: f32, reach: f32) {
        let root = self.cell * PATCH as f32 * (1u32 << (self.levels - 1)) as f32;
        let size = self.hi - self.origin;
        for j in 0..(size.y / root).ceil() as i32 {
            for i in 0..(size.x / root).ceil() as i32 {
                self.visit(out, fr, eye, focus, eye_h, range, reach, self.origin + vec2(i as f32, j as f32) * root, self.levels - 1);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn visit(&self, out: &mut Vec<Vec4>, fr: &Frustum, eye: Vec2, focus: Vec2, eye_h: f32, range: f32, reach: f32, p: Vec2, l: u32) {
        let size = self.cell * (PATCH << l) as f32;
        let (a, b) = (p.max(self.lo), (p + size).min(self.hi));
        if a.x >= b.x || a.y >= b.y {
            return;
        }
        if let Some((s, t)) = self.skip
            && a.x >= s.x && a.y >= s.y && b.x <= t.x && b.y <= t.y
        {
            return;
        }
        let y = self.bounds.get(p, size);
        if !fr.aabb(vec3(a.x, y.x - self.pad, a.y), vec3(b.x, y.y + self.pad, b.y)) {
            return;
        }
        // The same distance measure as in terrain_vs.
        let near = |c: Vec2| (c - c.clamp(p, p + size)).length();
        // Nothing to draw beyond the visibility range of the fog.
        if near(eye) > reach {
            return;
        }
        let d = near(eye).hypot(eye_h).min(near(focus) + 2.5);
        if l > 0 && d < range * (1u32 << (l - 1)) as f32 {
            for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                self.visit(out, fr, eye, focus, eye_h, range, reach, p + vec2(i, j) * size * 0.5, l - 1);
            }
        } else {
            out.push(Vec4::new(p.x, p.y, size / PATCH as f32, l as f32));
        }
    }
}

pub struct FarTrees {
    pub buffer: Buffer,
    /// Cells: bounds, first instance, count.
    cells: Vec<(Vec3, Vec3, u32, u32)>,
}

pub struct Terrain {
    pub near_h: Texture,
    pub near_grad: Texture,
    pub surface: Texture,
    pub far_h: Texture,
    pub far_grad: Texture,
    pub cover: Texture,
    pub sun_h: Texture,
    pub far_sun: Texture,
    pub lamp_map: Texture,
    pub lamp_dir: Texture,
    pub hollow: Texture,
    pub groom: Buffer,
    pub groom_u: Vec4,
    pub indices: Buffer,
    pub index_count: usize,
    pub forest: FarTrees,
    /// Small lights in the valley.
    pub sparks: Buffer,
    pub spark_count: usize,
    pub valley_y: f32,
    /// Bottom and span of the heights in `far_h`.
    pub far_range: Vec2,
    pub lamp_color: Vec4,
    /// The world has ice: the near terrain is drawn with the variant that can show it.
    pub ice: bool,
    near: Tree,
    far: Tree,
    pub nodes: Vec<Vec4>,
    pub near_count: usize,
}

/// Forest limit on the far mountains: no cards beyond it, only a pattern on the slope.
pub const FOREST_RANGE: f32 = 2200.0;

/// Everything derived from the far mountains. Kept apart from the rest of the terrain so that the mountain
/// grid can be released before the near textures take their memory: on the long way down the previous section
/// is still alive at that point.
pub struct Far {
    height: Texture,
    range: Vec2,
    grad: Texture,
    cover: Texture,
    sun: Texture,
    forest: FarTrees,
    sparks: Vec<f32>,
    valley_y: f32,
    bounds: Bounds,
    pub(crate) clouds: Vec4,
}
// Metal objects may be moved between threads; objc2 just does not declare it for resources.
unsafe impl Send for Far {}
unsafe impl Sync for Far {}
impl Far {
    pub fn new(gpu: &Gpu, w: &World, homes: &[Vec2], clouds: Vec4) -> Self {
        let bottom = |home: Vec2| {
            let mut v: Vec<f32> = (0..w.far.data.len()).step_by(7).filter(|k| (w.far.node(k % w.far.w, k / w.far.w) - home).length() < 4500.0).map(|k| w.far.data[k]).collect();
            v.sort_unstable_by(f32::total_cmp);
            v.get(v.len() / 25).copied().unwrap_or(0.0)
        };
        let valley_y = bottom(vec2(w.finish.x, w.finish.z));
        let steps: Vec<(f32, f32)> = homes.iter().map(|h| (h.y - 1000.0, bottom(*h))).collect();
        let valley = |z: f32| match steps.iter().position(|s| s.0 > z) {
            _ if steps.is_empty() => valley_y,
            Some(0) => steps[0].1,
            Some(i) => {
                let (a, b) = (steps[i - 1], steps[i]);
                a.1 + (b.1 - a.1) * (z - a.0) / (b.0 - a.0)
            }
            None => steps[steps.len() - 1].1,
        };
        let grad = compact(gpu, gradient(gpu, &w.far, 1));
        let (height, range) = r16_height(gpu, &w.far);

        // Forest density of the far slopes: the reference's farTrees() formula, tied to the floor of this
        // valley.
        let (lo, hi) = (w.near.origin, w.near.origin + w.near.size());
        let cover: Vec<u8> = (0..w.far.data.len())
            .into_par_iter()
            .map(|k| {
                let p = w.far.node(k % w.far.w, k / w.far.w);
                let y = w.far.data[k] - valley(p.y);
                let (i, j) = ((k % w.far.w) as i32, (k / w.far.w) as i32);
                let g = vec2(w.far.at(i + 1, j) - w.far.at(i - 1, j), w.far.at(i, j + 1) - w.far.at(i, j - 1)) / (2.0 * w.far.cell);
                let inside = (p - lo).min(hi - p).min_element();
                let n = noise::noise2(p / 230.0 + 2.0, 0);
                let d = step(0.34, 0.58, n) * step(560.0, 330.0, y + 90.0 * noise::noise2(p / 90.0, 0)) * step(1.0, 0.75, g.length()) * step(8.0, 30.0, y) * step(20.0, -10.0, inside);
                core3d::mesh::unorm(d)
            })
            .collect();
        let forest = forest(gpu, w, &cover, lo, hi);
        let cover = thin(&Grid { origin: w.far.origin, cell: w.far.cell, w: w.far.w, h: w.far.h, data: cover }, 2);
        let cover = gpu.texture_from(MTLPixelFormat::R8Unorm, cover.w, cover.h, 1, &cover.data, true);
        let sparks = if homes.is_empty() {
            sparks(w, vec2(w.finish.x, w.finish.z), valley_y, lo, hi)
        } else {
            // The slope that will be ridden later is already clear of lights: otherwise they would go out on
            // arrival.
            let (lo, hi) = homes.iter().fold((lo, hi), |(a, b), h| (a.min(vec2(lo.x, h.y - 2160.0)), b.max(vec2(hi.x, h.y + 384.0))));
            homes[homes.len() - 2..].iter().flat_map(|h| sparks(w, *h, valley(h.y - 1000.0), lo, hi)).collect()
        };
        Self { height, range, grad, cover, sun: r16(gpu, &w.far_sun_horizon), forest, sparks, valley_y, bounds: Bounds::new(&w.far, 8), clouds }
    }
}

impl Terrain {
    pub fn new(gpu: &Gpu, w: &World, far: Far) -> Self {
        let Far { height: far_h, range: far_range, grad: far_grad, cover, sun: far_sun, forest, sparks, valley_y, bounds: far_bounds, .. } = far;
        let (lo, hi) = (w.near.origin, w.near.origin + w.near.size());
        // Slope and surface take every other node: up close the terrain mesh itself gives the normal, and
        // this needs a quarter of the memory.
        let sf = thin(&w.surface, 2);
        let (near_h, near_grad, surface) = (r32(gpu, &w.near), gradient(gpu, &w.near, 2), gpu.texture_from(MTLPixelFormat::RGBA8Unorm, sf.w, sf.h, 4, &surface_bytes(&sf), true));

        // Corduroy direction: the smoothed course centre line x(z) and its slope.
        let gz0 = w.near.origin.y;
        let n = (w.near.size().y / 4.0) as usize + 2;
        let xs: Vec<f32> = (0..n)
            .map(|k| {
                let z = gz0 + k as f32 * 4.0;
                let r = &w.route;
                if r.is_empty() {
                    return 0.0;
                }
                let i = r.partition_point(|p| p.z < z);
                match i {
                    0 => r[0].x,
                    i if i >= r.len() => r[r.len() - 1].x,
                    i => {
                        let (a, b) = (r[i - 1], r[i]);
                        a.x + (b.x - a.x) * ((z - a.z) / (b.z - a.z).max(1e-3))
                    }
                }
            })
            .collect();
        let at = |i: i32| xs[i.clamp(0, n as i32 - 1) as usize];
        let sm: Vec<f32> = (0..n as i32).map(|i| (-4..=4).map(|o| at(i + o) * (5 - o.abs()) as f32).sum::<f32>() / 25.0).collect();
        let groom: Vec<Vec2> = (0..n).map(|i| vec2(sm[i], (sm[(i + 1).min(n - 1)] - sm[i.saturating_sub(1)]) / 8.0)).collect();

        let mut index: Vec<u16> = vec![];
        let s = PATCH as u16 + 1;
        for j in 0..PATCH as u16 {
            for i in 0..PATCH as u16 {
                let a = j * s + i;
                if (i + j) & 1 == 0 {
                    index.extend([a, a + s, a + s + 1, a, a + s + 1, a + 1]);
                } else {
                    index.extend([a, a + s, a + 1, a + 1, a + s, a + s + 1]);
                }
            }
        }

        let near_levels = ((w.near.size().max_element() / (NEAR_CELL * PATCH as f32)).log2().ceil() as u32 + 1).clamp(1, 11);
        let far_levels = ((w.far.size().max_element() / (FAR_CELL * PATCH as f32)).log2().ceil() as u32 + 1).clamp(1, 6);
        let lamp_color = if w.lamps.is_empty() || w.lamp_map.data.is_empty() {
            Vec4::ZERO
        } else {
            (w.lamps.iter().map(|l| l.color * l.intensity).sum::<Vec3>() / w.lamps.iter().map(|l| l.intensity).sum::<f32>()).extend(1.0)
        };
        Self {
            near_h,
            near_grad,
            surface,
            far_h,
            far_range,
            far_grad,
            cover,
            sun_h: r16(gpu, &w.sun_horizon),
            far_sun,
            lamp_map: if lamp_color.w > 0.0 { r16(gpu, &w.lamp_map) } else { gpu.texture_from(MTLPixelFormat::R16Float, 1, 1, 2, &[0, 0], false) },
            lamp_dir: lamp_dir(gpu, w),
            hollow: hollow(gpu, w),
            groom: gpu.buffer(&groom),
            groom_u: Vec4::new(gz0, 0.25, n as f32, 0.0),
            index_count: index.len(),
            indices: gpu.buffer(&index),
            forest,
            spark_count: sparks.len() / 8,
            sparks: gpu.buffer(&sparks),
            valley_y,
            lamp_color,
            ice: w.surface.data.iter().any(|s| s.ice() > 0.0),
            near: Tree { origin: lo, lo, hi, skip: None, cell: NEAR_CELL, levels: near_levels, bounds: Bounds::new(&w.near, 8), pad: 0.6 },
            far: Tree {
                origin: w.far.origin,
                lo: w.far.origin,
                hi: w.far.origin + w.far.size(),
                skip: Some((lo + 40.0, hi - 40.0)),
                cell: FAR_CELL,
                levels: far_levels,
                bounds: far_bounds,
                pad: 60.0,
            },
            nodes: Vec::with_capacity(4096),
            near_count: 0,
        }
    }

    /// Collect the visible nodes: near first, then far. Nothing is visible beyond `reach` metres.
    #[allow(clippy::too_many_arguments)]
    pub fn select(&mut self, fr: &Frustum, eye: Vec3, focus: Vec3, eye_h: f32, near_range: f32, far_range: f32, reach: f32) {
        let (e, f) = (vec2(eye.x, eye.z), vec2(focus.x, focus.z));
        self.nodes.clear();
        self.near.select(&mut self.nodes, fr, e, f, eye_h, near_range, reach);
        self.near_count = self.nodes.len();
        self.far.select(&mut self.nodes, fr, e, f, eye_h, far_range, reach);
    }
}

impl FarTrees {
    /// Visible instance ranges; adjacent cells merge into one call.
    pub fn visible(&self, out: &mut Vec<(u32, u32)>, fr: &Frustum, eye: Vec3, range: f32) {
        out.clear();
        for (a, b, first, n) in &self.cells {
            let d = eye.clamp(*a, *b).distance(eye);
            if d > range || !fr.aabb(*a, *b) {
                continue;
            }
            // Only some of the trees are drawn far away: thresholds are sorted within a cell.
            match out.last_mut() {
                Some((f, c)) if *f + *c == *first => *c += n,
                _ => out.push((*first, *n)),
            }
        }
    }
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn surface_bytes(g: &Grid<Surface>) -> Vec<u8> {
    // The shader does not need snow softness, so ice travels in its place.
    g.data.iter().map(|s| s.split()).flat_map(|(s, ice)| [s.groomed, ice, s.rock, s.sky]).collect()
}

fn forest(gpu: &Gpu, w: &World, cover: &[u8], lo: Vec2, hi: Vec2) -> FarTrees {
    const SPACING: f32 = 11.5;
    const CELL: f32 = 256.0;
    let (a, b) = (lo - FOREST_RANGE, hi + FOREST_RANGE);
    let (nx, ny) = (((b.x - a.x) / CELL).ceil() as usize, ((b.y - a.y) / CELL).ceil() as usize);
    let cells: Vec<Vec<[u32; 4]>> = (0..nx * ny)
        .into_par_iter()
        .map(|k| {
            let c = a + vec2((k % nx) as f32, (k / nx) as f32) * CELL;
            let m = (CELL / SPACING) as i32;
            let s = CELL / m as f32;
            let mut v = vec![];
            for j in 0..m {
                for i in 0..m {
                    let id = (k as i32 * 977 + j * 31 + i * 7 + i * j, k as i32 ^ (j * 131 + i));
                    let h = |n: u32| noise::hash2i(id.0, id.1, n);
                    let p = c + (vec2(i as f32, j as f32) + vec2(0.1 + 0.8 * h(1), 0.1 + 0.8 * h(2))) * s;
                    let inside = (p - lo).min(hi - p).min_element();
                    if inside > 0.0 || !w.far.contains(p) {
                        continue;
                    }
                    let q = ((p - w.far.origin) / w.far.cell).round();
                    if h(3) * 255.0 >= cover[q.y as usize * w.far.w + q.x as usize] as f32 * 0.92 {
                        continue;
                    }
                    let y = w.far.bspline(p).0 - 0.5;
                    let height = 8.0 + 9.0 * h(4);
                    let pack = (height * 10.2) as u32 | (((h(5) * TREE_VARIANTS as f32) as u32 % TREE_VARIANTS as u32) << 8) | (((h(6) * 255.0) as u32) << 16) | (((h(7) * 255.0) as u32) << 24);
                    v.push([p.x.to_bits(), y.to_bits(), p.y.to_bits(), pack]);
                }
            }
            v
        })
        .collect();
    let mut all = vec![];
    let mut out = vec![];
    for c in cells.iter().filter(|c| !c.is_empty()) {
        let (mut p, mut q) = (Vec3::MAX, Vec3::MIN);
        for t in c {
            let v = vec3(f32::from_bits(t[0]), f32::from_bits(t[1]), f32::from_bits(t[2]));
            p = p.min(v - vec3(4.0, 0.0, 4.0));
            q = q.max(v + vec3(4.0, 18.0, 4.0));
        }
        out.push((p, q, all.len() as u32, c.len() as u32));
        all.extend_from_slice(c);
    }
    FarTrees { buffer: gpu.buffer(&all), cells: out }
}

/// Average direction to the lamps and the moment they come on: the world's light map stores only the sum.
fn lamp_dir(gpu: &Gpu, w: &World) -> Texture {
    if w.lamps.is_empty() || w.lamp_map.data.is_empty() {
        return gpu.texture_from(MTLPixelFormat::RGBA16Float, 1, 1, 8, &[0; 8], false);
    }
    let g = &w.lamp_map;
    let k = 2usize;
    let (nx, ny) = (g.w.div_ceil(k), g.h.div_ceil(k));
    let data: Vec<[u16; 4]> = (0..ny)
        .into_par_iter()
        .flat_map_iter(|j| {
            let z = g.origin.y + (j as f32 + 0.5) * g.cell * k as f32 - 0.5 * g.cell;
            let hot: Vec<&Lamp> = w.lamps.iter().filter(|l| (l.pos.z - z).abs() < 36.0).collect();
            (0..nx).map(move |i| {
                let x = g.origin.x + (i as f32 + 0.5) * g.cell * k as f32 - 0.5 * g.cell;
                let p = vec3(x, w.near.bilinear(vec2(x, z)), z);
                let (mut d, mut s, mut on) = (Vec3::ZERO, 0.0f32, 0.0f32);
                for l in &hot {
                    let v = l.pos - p;
                    let r2 = v.length_squared().max(0.05);
                    // Weight squared: the most noticeable lamp decides when the light comes on.
                    let e = l.intensity / r2;
                    d += v / r2.sqrt() * e;
                    on += l.on_at * e * e;
                    s += e * e;
                }
                let d = d / hot.iter().map(|l| l.intensity / (l.pos - p).length_squared().max(0.05)).sum::<f32>().max(1e-9);
                let on = if s > 0.0 { on / s } else { 0.7 };
                [half(d.x), half(d.y), half(d.z), half(on)]
            })
        })
        .collect();
    gpu.texture_from(MTLPixelFormat::RGBA16Float, nx, ny, 8, bytemuck::cast_slice(&data), false)
}

/// r is snow height, g is the forest "hollow" where fog gathers.
fn hollow(gpu: &Gpu, w: &World) -> Texture {
    let k = 4usize;
    let (nx, ny) = (w.near.w.div_ceil(k), w.near.h.div_ceil(k));
    let h: Vec<f32> = (0..nx * ny).into_par_iter().map(|i| w.near.at((i % nx * k) as i32, (i / nx * k) as i32)).collect();
    let g = Grid { origin: Vec2::ZERO, cell: 1.0, w: nx, h: ny, data: h };
    // Average over a strip across the slope: it falls along Z, so heights must be compared crosswise.
    let mut wood = Grid::filled(Vec2::ZERO, 1.0, nx, ny, 0.0f32);
    for t in &w.trees {
        let c = (vec2(t.pos.x, t.pos.z) - w.near.origin) / (w.near.cell * k as f32);
        let (i, j) = (c.x as usize, c.y as usize);
        if i < nx && j < ny {
            wood.data[j * nx + i] += 1.0;
        }
    }
    let data: Vec<[u16; 2]> = (0..nx * ny)
        .into_par_iter()
        .map(|q| {
            let (i, j) = ((q % nx) as i32, (q / nx) as i32);
            let mean = (-14..=14).map(|o| g.at(i + o, j)).sum::<f32>() / 29.0;
            let trees = (-6..=6).flat_map(|b| (-6..=6).map(move |a| (a, b))).map(|(a, b)| wood.at(i + a, j + b)).sum::<f32>();
            let v = step(0.2, 3.5, mean - g.at(i, j)) * step(4.0, 26.0, trees);
            [half(g.at(i, j)), half(v)]
        })
        .collect();
    gpu.texture_from(MTLPixelFormat::RG16Float, nx, ny, 4, bytemuck::cast_slice(&data), false)
}

/// Village lights on the valley floor: clusters from noise, as in the reference.
fn sparks(w: &World, home: Vec2, valley: f32, lo: Vec2, hi: Vec2) -> Vec<f32> {
    let mut v = vec![];
    for j in -160..260 {
        for i in -170..170 {
            let c = home + vec2(i as f32, j as f32) * 17.0;
            let r = c.distance(home);
            if r > 2700.0 || (c - lo).min(hi - c).min_element() > -10.0 || !w.far.contains(c) {
                continue;
            }
            let h = |n: u32| noise::hash2i(i, j, n + 40);
            let cluster = step(0.52, 0.74, noise::noise2(c / 300.0 + 1.5, 5));
            if h(1) > 0.15 * cluster {
                continue;
            }
            let p = c + vec2(h(2) - 0.5, h(3) - 0.5) * 12.0;
            let (y, g) = w.far.bspline(p);
            if y > valley + 130.0 || g.length() > 0.24 {
                continue;
            }
            let warm = vec3(1.0, 0.50 + 0.14 * h(5), 0.18 + 0.16 * h(5)) * (6.5 * (0.25 + 1.3 * h(4) * h(4)));
            v.extend([p.x, y + 2.0 + 2.0 * h(6), p.y, 0.60 + 0.22 * h(7), warm.x, warm.y, warm.z, 0.7 + 0.8 * h(8)]);
        }
    }
    v
}
