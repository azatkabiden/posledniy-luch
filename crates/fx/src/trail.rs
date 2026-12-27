//! The track of the board: strokes of the edge into two toroidal maps.
use bytemuck::{Pod, Zeroable};
use core3d::{
    atmosphere::smooth,
    frame::{BoardContact, FrameState},
    grid::Grid,
    rig::Bone,
};
use glam::{IVec2, Vec2, Vec3, Vec4, Vec4Swizzles};
use gpu::{Gpu, TRAIL_EXTENT, TRAIL_SIZE, Texture, mtl::*};

/// A rectangle in the world cells of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub org: IVec2,
    pub size: IVec2,
}

/// A window of a toroidal map that moves with the rider.
pub struct Window {
    pub n: i32,
    pub texel: f32,
    center: Option<IVec2>,
}
impl Window {
    pub fn new(i: usize) -> Self {
        Self { n: TRAIL_SIZE[i] as i32, texel: TRAIL_EXTENT[i] / TRAIL_SIZE[i] as f32, center: None }
    }
    pub fn invalidate(&mut self) {
        self.center = None;
    }
    /// Moves the window to a point and returns the cells that have come into it and hold someone's old trail.
    pub fn advance(&mut self, p: Vec2) -> [Option<Rect>; 2] {
        let c = (p / self.texel).floor().as_ivec2();
        let (n, half) = (self.n, self.n / 2);
        let lo = c - half;
        let whole = Rect { org: lo, size: IVec2::splat(n) };
        let Some(old) = self.center.replace(c) else { return [Some(whole), None] };
        let d = c - old;
        if d.x.abs() >= n || d.y.abs() >= n {
            return [Some(whole), None];
        }
        let strip = |d: i32, lo: i32| if d > 0 { (lo + n - d, d) } else { (lo, -d) };
        let (x, w) = strip(d.x, lo.x);
        let (y, h) = strip(d.y, lo.y);
        [
            (w > 0).then_some(Rect { org: IVec2::new(x, lo.y), size: IVec2::new(w, n) }),
            (h > 0).then_some(Rect { org: IVec2::new(lo.x, y), size: IVec2::new(n, h) }),
        ]
    }
    pub fn rect(&self) -> Rect {
        Rect { org: self.center.unwrap_or(IVec2::ZERO) - self.n / 2, size: IVec2::splat(self.n) }
    }
}

/// The layout = `Stroke` in trail.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Stroke {
    pub foot: [Vec4; 2],
    pub edge: [Vec4; 2],
    pub cut: Vec4,
    pub berm: Vec4,
    pub look: Vec4,
}
impl Stroke {
    pub fn bounds(&self) -> (Vec2, Vec2) {
        let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for q in self.foot.iter().chain(&self.edge) {
            for p in [q.xy(), q.zw()] {
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        let pad = Vec2::splat(self.cut.x + self.cut.y + self.look.x * 6.0 + 0.12);
        (lo - pad, hi + pad)
    }
}

fn xz(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}
pub fn pair(a: Vec3, b: Vec3) -> Vec4 {
    Vec4::new(a.x, a.z, b.x, b.z)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// How much the snow is like deep untouched snow: 0 corduroy .. 1 powder.
pub fn softness(powder: f32, groomed: f32) -> f32 {
    smooth((powder - 0.04) / 0.30) * (1.0 - groomed)
}

const DRAGGED: [(Bone, f32); 6] = [(Bone::Pelvis, 0.17), (Bone::Head, 0.13), (Bone::HandF, 0.05), (Bone::HandB, 0.05), (Bone::BoardNose, 0.07), (Bone::BoardTail, 0.07)];
pub const MAX_STROKES: usize = 32;

/// The strokes of one frame. Extra ones are dropped.
pub struct Strokes {
    list: [Stroke; MAX_STROKES],
    n: usize,
}
impl Strokes {
    pub fn new() -> Self {
        Self { list: [Stroke::zeroed(); MAX_STROKES], n: 0 }
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn push(&mut self, s: Stroke) {
        if self.n < MAX_STROKES {
            self.list[self.n] = s;
            self.n += 1;
        }
    }
    pub fn as_slice(&self) -> &[Stroke] {
        &self.list[..self.n]
    }
}

/// Remembers the previous frame and turns the contact into strokes.
#[derive(Default)]
pub struct Pen {
    foot: [Option<(Vec4, Vec4)>; 2],
    body: [Option<Vec2>; DRAGGED.len()],
}
impl Pen {
    /// The board does not go farther than this in a frame: so the rider was moved, and the points must not be
    /// joined.
    const JUMP: f32 = 7.0;

    pub fn strokes(&mut self, s: &FrameState, second: Option<&BoardContact>, height: &Grid<f32>, out: &mut Strokes) {
        let board = s.pose.bones[Bone::Board as usize];
        match second {
            None => {
                self.edge(s, &s.contact, 0, (board.w_axis.truncate(), board.z_axis.truncate().normalize_or(Vec3::Z)), 1.0, out);
                self.foot[1] = None;
            }
            // Skis: the middle of the base is taken from the contact itself, and the strip is three times
            // narrower.
            Some(right) => {
                for (i, c) in [&s.contact, right].into_iter().enumerate() {
                    self.edge(s, c, i, ((c.tail + c.nose) * 0.5, (c.nose - c.tail).normalize_or(Vec3::Z)), 0.36, out);
                }
            }
        }
        self.drag(s, height, out);
    }
    /// The track of one board or ski; `slim` is its width relative to the board.
    fn edge(&mut self, s: &FrameState, c: &BoardContact, i: usize, (mid, fwd): (Vec3, Vec3), slim: f32, out: &mut Strokes) {
        let pw = softness(c.powder, c.groomed);
        if c.grounded && !s.tumbling {
            let tilt = smooth((c.edge.abs() - 0.06) / 0.40);
            let skid = smooth((c.skid.abs() - 0.5) / 3.5);
            let heel = Vec3::Y.cross(c.nose - c.tail).normalize_or_zero();
            let outward = heel * (c.edge * 12.0 + -c.skid * 0.3 * (1.0 - tilt)).clamp(-1.0, 1.0);
            // A flat board leaves a ribbon of its full width, an edged one cuts in with one side.
            let hw = mix(0.135, mix(0.095, 0.085, pw), tilt) * slim;
            let k = tilt;
            let foot = |edge: Vec3, side: f32| (mid + fwd * side).lerp(edge + outward * hw * 0.7, k);
            let foot = pair(foot(c.tail, -0.60), foot(c.nose, 0.60));
            let edge = pair(c.tail, c.nose);
            let (f0, e0) = match self.foot[i] {
                Some((f, e)) if (f.xy() - foot.xy()).length() < Self::JUMP => (f, e),
                _ => (foot, edge),
            };
            let load = c.load.clamp(0.0, 3.0);
            let press = (0.35 + 0.65 * load).min(1.6);
            let depth = mix(0.018 + 0.040 * tilt.max(skid) + 0.012 * skid, c.depth.max(0.035), pw) * mix(1.0, press, 0.4);
            let line = mix(0.046 + 0.024 * press, depth * 1.15, pw) * tilt * (1.0 - 0.85 * skid);
            let berm = mix(0.012 + 0.022 * tilt.max(skid) + 0.010 * skid, 0.034 + 0.16 * depth + 0.025 * skid, pw) * press.min(1.25);
            let inner = berm * mix(0.75, 0.40, tilt.max(skid));
            out.push(Stroke {
                foot: [f0, foot],
                edge: [e0, edge],
                cut: Vec4::new(hw, mix(0.03, 0.10, pw), depth.min(0.35), line.min(0.35)),
                berm: Vec4::new(outward.x, outward.z, berm.min(0.12), inner),
                look: Vec4::new(mix(0.045 + 0.040 * skid, 0.095 + 0.03 * skid, pw) * mix(0.6, 1.0, slim), mix(0.70 + 0.25 * skid, 1.0, pw), mix(0.50 + 0.35 * skid, 0.45 + 0.4 * skid, pw), 0.0),
            });
            if c.impact > 0.8 {
                let hit = (c.impact / 6.0).min(1.5);
                let a = pair(mid, mid + fwd * 0.55);
                let r = mix(0.16 + 0.05 * hit, 0.24 + 0.22 * hit, pw) * mix(0.5, 1.0, slim);
                out.push(Stroke {
                    foot: [a; 2],
                    edge: [a; 2],
                    cut: Vec4::new(r, 0.12, mix(0.012 + 0.02 * hit, (depth + 0.12 * hit).min(0.33), pw), 0.0),
                    berm: Vec4::new(0.0, 0.0, mix(0.014, 0.045 + 0.035 * hit, pw), 0.0),
                    look: Vec4::new(mix(0.07, 0.15, pw), 1.0, 0.9, 1.0),
                });
            }
            self.foot[i] = Some((foot, edge));
        } else {
            self.foot[i] = None;
        }
    }
    /// Furrows from a body tumbling over the snow.
    fn drag(&mut self, s: &FrameState, height: &Grid<f32>, out: &mut Strokes) {
        let pw = softness(s.contact.powder, s.contact.groomed);
        for (i, (bone, r)) in DRAGGED.iter().enumerate() {
            let p = s.pose.pos(*bone);
            let touching = s.tumbling && p.y - height.bspline(xz(p)).0 < r + 0.14;
            let now = xz(p);
            if touching {
                let from = self.body[i].filter(|q| q.distance(now) < Self::JUMP).unwrap_or(now);
                let (a, b) = (Vec4::new(from.x, from.y, from.x, from.y), Vec4::new(now.x, now.y, now.x, now.y));
                let deep = mix(0.012, 0.05 + r * 0.6, pw);
                out.push(Stroke {
                    foot: [a, b],
                    edge: [a, b],
                    cut: Vec4::new(*r, 0.05 + r * 0.3, deep, 0.0),
                    berm: Vec4::new(0.0, 0.0, mix(0.018, 0.075, pw), 0.0),
                    look: Vec4::new(0.05 + r * 0.35, 1.0, 0.9, 0.0),
                });
            }
            self.body[i] = touching.then_some(now);
        }
    }
}

/// The layout = `TrailWindow` in trail.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WindowU {
    org: IVec2,
    mask: i32,
    texel: f32,
}

pub struct Trail {
    pub maps: [Texture; 2],
    windows: [Window; 2],
    pub pen: Pen,
}
pub struct Pipes {
    clear: gpu::ComputePso,
    stroke: gpu::ComputePso,
}
impl Pipes {
    pub fn new(gpu: &Gpu, lib: &gpu::Library) -> Self {
        Self { clear: gpu.compute(lib, "trail_clear"), stroke: gpu.compute(lib, "trail_stroke") }
    }
}
impl Trail {
    pub fn maps(gpu: &Gpu) -> [Texture; 2] {
        let usage = MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite;
        std::array::from_fn(|i| gpu.texture(MTLPixelFormat::RGBA8Unorm, TRAIL_SIZE[i], TRAIL_SIZE[i], usage, MTLStorageMode::Private, false))
    }
    pub fn on(maps: [Texture; 2]) -> Self {
        Self {
            maps,
            windows: std::array::from_fn(Window::new),
            pen: Pen::default(),
        }
    }
    pub fn reset(&mut self) {
        self.windows.iter_mut().for_each(Window::invalidate);
        self.pen = Pen::default();
    }
    pub fn encode(&mut self, p: &Pipes, e: &gpu::ComputeEncoder, center: Vec3, strokes: &[Stroke]) {
        let center = xz(center);
        for (map, w) in self.maps.iter().zip(&mut self.windows) {
            let fresh = w.advance(center);
            unsafe { e.setTexture_atIndex(Some(map), 0) };
            if fresh.iter().any(Option::is_some) {
                e.setComputePipelineState(&p.clear);
                fresh.iter().flatten().for_each(|r| Self::fill(e, w, r));
            }
            if !strokes.is_empty() {
                e.setComputePipelineState(&p.stroke);
            }
            let all = w.rect();
            for k in strokes {
                let (lo, hi) = k.bounds();
                let a = (lo / w.texel).floor().as_ivec2().max(all.org);
                let b = (hi / w.texel).ceil().as_ivec2().min(all.org + all.size);
                if (b - a).min_element() > 0 {
                    crate::bytes(e, 3, k);
                    // A stroke reads what already lies under it. Metal can do that by itself, the others need
                    // a snapshot of the area.
                    #[cfg(not(metal))]
                    e.snapshot(map, a.into(), (b - a).into(), w.n);
                    Self::fill(e, w, &Rect { org: a, size: b - a });
                }
            }
        }
    }
    /// Erases the trail in a circle: the rewind takes off it what had not happened yet.
    pub fn wipe(&mut self, p: &Pipes, e: &gpu::ComputeEncoder, at: Vec3, r: f32) {
        for (map, w) in self.maps.iter().zip(&self.windows) {
            let all = w.rect();
            let a = ((xz(at) - r) / w.texel).floor().as_ivec2().max(all.org);
            let b = ((xz(at) + r) / w.texel).ceil().as_ivec2().min(all.org + all.size);
            if w.center.is_some() && (b - a).min_element() > 0 {
                unsafe { e.setTexture_atIndex(Some(map), 0) };
                e.setComputePipelineState(&p.clear);
                Self::fill(e, w, &Rect { org: a, size: b - a });
            }
        }
    }
    fn fill(e: &gpu::ComputeEncoder, w: &Window, r: &Rect) {
        crate::bytes(e, 2, &WindowU { org: r.org, mask: w.n - 1, texel: w.texel });
        e.dispatchThreads_threadsPerThreadgroup(gpu::size(r.size.x as usize, r.size.y as usize, 1), gpu::size(8, 8, 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torus_never_shows_stale_cells() {
        // The model: every cell of the torus records which world cell it holds.
        let n = 32;
        let mut w = Window { n, texel: 0.5, center: None };
        let mut store = vec![IVec2::MAX; (n * n) as usize];
        let at = |c: IVec2| ((c.y & (n - 1)) * n + (c.x & (n - 1))) as usize;
        let path = [(0.0, 0.0), (0.3, 0.2), (3.1, -2.0), (3.1, 6.0), (-9.0, 6.0), (-9.4, 5.0), (400.0, 90.0), (401.0, 104.0), (390.0, 120.0)];
        for (x, y) in path {
            for r in w.advance(Vec2::new(x, y)).into_iter().flatten() {
                assert!(r.size.x <= n && r.size.y <= n);
                for j in 0..r.size.y {
                    for i in 0..r.size.x {
                        let c = r.org + IVec2::new(i, j);
                        store[at(c)] = c;
                    }
                }
            }
            let v = w.rect();
            for j in 0..n {
                for i in 0..n {
                    let c = v.org + IVec2::new(i, j);
                    assert_eq!(store[at(c)], c, "cell {c} holds someone else's trail");
                }
            }
        }
    }

    /// A straight pass at the speed `v` with the board at the angle `yaw`; returns the near map.
    fn ride(v: f32, yaw: f32, dt: f32, distance: f32) -> (Vec<u8>, f32) {
        use core3d::{frame::*, rig::RiderPose};
        use glam::{Mat4, Quat};
        let gpu = Gpu::new();
        let lib = gpu.library("trail", include_str!("../shaders/trail.metal"));
        let (pipes, mut trail) = (Pipes::new(&gpu, &lib), Trail::on(Trail::maps(&gpu)));
        let mut strokes = Strokes::new();
        let flat = Grid::filled(Vec2::ZERO, 1.0, 8, 8, 0.0f32);
        let axis = Quat::from_rotation_y(yaw) * Vec3::Z;
        let (mut z, mut i) = (3000.0f32, 0);
        let start = z;
        while z < start + distance {
            let pos = Vec3::new(-700.3, 0.0, z);
            let s = FrameState {
                time: i as f32 * dt,
                dt,
                tod: 0.0,
                camera: Camera { eye: pos, dir: Vec3::Z, up: Vec3::Y, fov_y: 1.0, cut: false },
                pose: RiderPose::bind(Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), pos)),
                velocity: Vec3::Z * v,
                contact: BoardContact { grounded: true, tail: pos - axis * 0.6, nose: pos + axis * 0.6, edge: 0.5, speed: v, depth: 0.12, load: 1.2, powder: 0.5, ..Default::default() },
                tumbling: false,
                wind: Vec3::ZERO,
                storm: 0.0,
            };
            let cb = gpu.queue.commandBuffer().unwrap();
            let e = cb.computeCommandEncoder().unwrap();
            strokes.clear();
            trail.pen.strokes(&s, None, &flat, &mut strokes);
            trail.encode(&pipes, &e, pos, strokes.as_slice());
            e.endEncoding();
            cb.commit();
            z += v * dt;
            i += 1;
        }
        let n = TRAIL_SIZE[0];
        let copy = gpu.texture(MTLPixelFormat::RGBA8Unorm, n, n, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
        let cb = gpu.queue.commandBuffer().unwrap();
        let e = cb.blitCommandEncoder().unwrap();
        unsafe { e.copyFromTexture_toTexture(&trail.maps[0], &copy) };
        e.endEncoding();
        cb.commit();
        cb.waitUntilCompleted();
        (gpu.read_rgba8(&copy), z - v * dt)
    }
    fn texel(map: &[u8], x: f32, z: f32) -> [u8; 4] {
        let t = TRAIL_EXTENT[0] / TRAIL_SIZE[0] as f32;
        let m = TRAIL_SIZE[0] as i32 - 1;
        let (i, j) = ((x / t).floor() as i32 & m, (z / t).floor() as i32 & m);
        let k = (j as usize * TRAIL_SIZE[0] + i as usize) * 4;
        [map[k], map[k + 1], map[k + 2], map[k + 3]]
    }

    #[test]
    fn groove_has_no_gaps_at_any_speed_and_frame_rate() {
        for (v, dt, yaw) in [(14.0, 1.0 / 120.0, 0.0), (32.0, 1.0 / 30.0, 0.0), (32.0, 1.0 / 10.0, 0.0), (25.0, 1.0 / 20.0, 1.3), (6.0, 1.0 / 240.0, 0.6)] {
            let (map, z) = ride(v, yaw, dt, 60.0);
            let mut min = 255;
            for k in 0..400 {
                // The bottom of the track is looked for across it: its edge is uneven, but the track itself
                // must not break.
                let at = z - 0.5 - k as f32 * 0.04;
                let deepest = (-12..=12).map(|i| texel(&map, -700.3 + i as f32 * 0.04, at)[0]).max().unwrap();
                min = min.min(deepest);
            }
            assert!(min > 40, "a gap at v = {v}, dt = {dt}: depth {min}");
            // The snow ahead of the rider is untouched: the torus has scrolled and its rows are cleared.
            for k in 0..400 {
                let at = z + 2.0 + k as f32 * 0.04;
                assert_eq!(texel(&map, -700.3, at)[3], 0, "an old trail ahead");
            }
        }
    }
}
