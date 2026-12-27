//! Where the snow flies from and how: the contact of the board becomes emitters for the GPU.
use crate::trail::softness;
use bytemuck::{Pod, Zeroable};
use core3d::{
    atmosphere::smooth,
    frame::{BoardContact, FrameState},
    grid::Grid,
    noise::Rng,
    rig::Bone,
    scene::{TreeInstance, World},
};
use glam::{Vec2, Vec3, Vec4};

/// The layout = `Emitter` in particles.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Emitter {
    pub a0: Vec4,
    pub b0: Vec4,
    pub a1: Vec4,
    pub b1: Vec4,
    pub base: Vec4,
    pub out: Vec4,
    pub up: Vec4,
    pub angle: Vec4,
    pub life: Vec4,
    pub first: u32,
    pub mask: u32,
    pub seed: u32,
    pub kind: u32,
}

/// Roles of the particles (`Emitter::kind`), they match particles.metal. 0 is ordinary snow from the board.
pub const BREATH: u32 = 1;
pub const TREE: u32 = 2;
pub const EVENT: u32 = 3;
pub const CHIP: u32 = 4;
pub const NEEDLE: u32 = 5;
pub const SPARK: u32 = 6;
pub const ICE: u32 = 7;
pub const BARK: u32 = 8;

/// A request for births of particles: how many (fractional) and into which pool.
#[derive(Clone, Copy)]
pub struct Burst {
    pub e: Emitter,
    pub count: f32,
    pub dust: bool,
}

pub const MAX_BURSTS: usize = 96;
pub struct Bursts {
    pub list: [Burst; MAX_BURSTS],
    pub n: usize,
}
impl Bursts {
    pub fn new() -> Self {
        Self { list: [Burst { e: Emitter::zeroed(), count: 0.0, dust: false }; MAX_BURSTS], n: 0 }
    }
    pub fn push(&mut self, dust: bool, count: f32, e: Emitter) {
        if self.n < MAX_BURSTS && count > 0.0 {
            self.list[self.n] = Burst { e, count, dust };
            self.n += 1;
        }
    }
}

pub fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
pub fn line(a: (Vec3, Vec3), b: (Vec3, Vec3), bias: f32, jitter: f32) -> Emitter {
    Emitter { a0: a.0.extend(bias), b0: a.1.extend(jitter), a1: b.0.extend(0.0), b1: b.1.extend(0.0), ..Zeroable::zeroed() }
}

/// A branch shedding its snow.
#[derive(Clone, Copy)]
struct Fall {
    a: Vec3,
    b: Vec3,
    left: f32,
    strength: f32,
}

pub struct Spray {
    /// The edges in the previous frame: a board, or the left and right skis.
    prev: [Option<(Vec3, Vec3)>; 2],
    trees: Vec<TreeInstance>,
    /// Where each row in z begins in `trees`.
    rows: Vec<u32>,
    row_z: f32,
    falls: [Option<Fall>; 3],
    next_fall: f32,
    rng: Rng,
    breath: f32,
}
const ROW: f32 = 8.0;

impl Spray {
    pub fn new(world: &World) -> Self {
        let mut trees = world.trees.clone();
        trees.sort_unstable_by(|a, b| a.pos.z.total_cmp(&b.pos.z));
        let row_z = trees.first().map_or(0.0, |t| t.pos.z);
        let last = trees.last().map_or(0.0, |t| t.pos.z);
        let n = ((last - row_z) / ROW) as usize + 2;
        let rows = (0..=n).map(|i| trees.partition_point(|t| t.pos.z < row_z + i as f32 * ROW) as u32).collect();
        Self { prev: [None; 2], trees, rows, row_z, falls: [None; 3], next_fall: 1.0, rng: Rng(0x51_0e), breath: 0.0 }
    }
    /// The fan from under the edge and the shedding branches continue from the same place.
    pub fn carry_on(&mut self, from: &Spray) {
        (self.prev, self.falls, self.next_fall, self.breath) = (from.prev, from.falls, from.next_fall, from.breath);
        self.rng = Rng(from.rng.0);
    }
    pub fn reset(&mut self) {
        self.prev = [None; 2];
        self.falls = [None; 3];
    }

    pub fn emit(&mut self, s: &FrameState, second: Option<&BoardContact>, height: &Grid<f32>, out: &mut Bursts) {
        let dt = s.dt.min(0.1);
        if dt <= 0.0 {
            return;
        }
        // A ski is narrower than a board and carries half of the weight: each fan is half as dense.
        let share = if second.is_some() { 0.58 } else { 1.0 };
        self.board(s, &s.contact, 0, share, height, dt, out);
        match second {
            Some(c) => self.board(s, c, 1, share, height, dt, out),
            None => self.prev[1] = None,
        }
        self.fallen(s, height, dt, out);
        self.shed(s, dt, out);
        self.breathe(s, dt, out);
    }

    fn board(&mut self, s: &FrameState, c: &BoardContact, i: usize, share: f32, height: &Grid<f32>, dt: f32, out: &mut Bursts) {
        let now = (c.tail, c.nose);
        if !c.grounded || s.tumbling {
            self.prev[i] = None;
            return;
        }
        let was = self.prev[i].filter(|p| p.0.distance(now.0) < 7.0).unwrap_or(now);
        self.prev[i] = Some(now);
        let up = height.normal(Vec2::new(c.tail.x, c.tail.z));
        let axis = (c.nose - c.tail).normalize_or(Vec3::Z);
        let heel = up.cross(axis).normalize_or(Vec3::X);
        let skid = c.skid.abs();
        let side = (c.edge * 10.0 - c.skid * 0.4).clamp(-1.0, 1.0);
        let side = if side == 0.0 { 1.0 } else { side };
        let outward = heel * side.signum();
        let speed = c.speed.max(0.0);
        let load = c.load.clamp(0.0, 3.0);
        let bite = c.edge.abs().sin() * load;
        let pw = softness(c.powder, c.groomed);
        let deep = (c.depth / 0.18).clamp(0.0, 1.6) * pw;
        let seed = (s.time * 1000.0) as u32 ^ (i as u32 * 0x9e5);
        let wide = if share < 1.0 { 0.4 } else { 1.0 };

        // How much snow is cut (notional m/s of flow): a skid scrapes, carving cuts, deep snow is pushed
        // apart.
        let cut = share * (skid * (0.35 + 0.65 * load) + speed * bite * mix(0.12, 0.26, pw)) * mix(0.55, 1.0, pw);
        let plough = share * speed * deep * 0.24;
        // The speed of the throw: the snow leaves the edge at almost the speed the edge pushes it with.
        let throw = (0.62 * skid + 0.19 * speed * bite.min(1.6) + 0.05 * speed * deep).min(6.0) + 0.25;
        let low = (6f32 + 10.0 * pw).to_radians();
        let high = (38f32 + 7.0 * smooth(skid / 8.0) + 10.0 * pw).to_radians();
        let v = s.velocity;

        if cut > 0.15 {
            let work = smooth(cut / 1.2);
            // Dust: a cloud. The share of the rider's speed the snow carries away grows with the skid.
            let mut e = line(was, now, mix(1.9, 1.1, smooth(skid / 6.0)), 0.06 + 0.06 * pw);
            e.base = (v * 0.42).extend(0.30 + 0.05 * throw);
            e.out = outward.extend(throw * mix(1.0, 0.78, smooth(skid / 9.0)));
            e.up = up.extend(0.0);
            e.angle = Vec4::new(low, high, mix(0.035, 0.05, pw), mix(0.10, 0.17, pw));
            e.life = Vec4::new(mix(0.55, 0.6, pw), mix(1.5, 1.9, pw), mix(0.46, 0.62, pw) * work, mix(0.34, 0.42, pw));
            e.seed = seed;
            out.push(true, dt * (cut * mix(190.0, 100.0, pw)).min(mix(600.0, 600.0, pw)), e);
            // Grains: they fly farther and sharper.
            e.base = (v * 0.50).extend(0.25 + 0.09 * throw);
            e.out.w = throw * 1.25;
            e.angle = Vec4::new(low * 0.6, high * 1.05, 0.0008, mix(0.0055, 0.0075, pw));
            e.life = Vec4::new(0.7, 1.7, 0.9, 0.0);
            e.seed = seed ^ 0x5bd1;
            out.push(false, dt * (cut * mix(700.0, 2300.0, pw)).min(mix(5000.0, 16000.0, pw)), e);
        }
        if plough > 0.1 {
            // Deep snow parts: a plume behind the tail and two low waves from under the nose.
            let tail = |p: (Vec3, Vec3)| (p.0 - heel * 0.13 * wide, p.0 + heel * 0.13 * wide);
            let mut e = line(tail(was), tail(now), 1.0, 0.07);
            e.base = (v * 0.50).extend(0.55);
            e.out = (-axis * 0.55 + up).normalize().extend(0.8 + 0.055 * speed);
            e.up = up.extend(0.0);
            e.angle = Vec4::new(0.3, 1.2, 0.05, 0.15);
            e.life = Vec4::new(0.8, 2.1, 0.46, 0.55);
            e.seed = seed ^ 0x77;
            out.push(true, dt * (plough * 75.0).min(330.0), e);
            e.angle = Vec4::new(0.2, 1.3, 0.001, 0.007);
            e.life = Vec4::new(0.6, 1.4, 0.9, 0.0);
            out.push(false, dt * (plough * 1300.0).min(5000.0), e);
            for sign in [-1.0f32, 1.0] {
                let wave = |p: (Vec3, Vec3)| (p.0.lerp(p.1, 0.25) + heel * 0.12 * wide * sign, p.1 + heel * 0.10 * wide * sign);
                let mut e = line(wave(was), wave(now), 0.7, 0.04);
                e.base = (v * 0.62).extend(0.30);
                e.out = (heel * sign).extend(0.7 + 0.075 * speed);
                e.up = up.extend(0.0);
                e.angle = Vec4::new(0.35, 0.95, 0.03, 0.09);
                e.life = Vec4::new(0.35, 0.9, 0.36, 0.45);
                e.seed = seed ^ (sign as i32 as u32);
                out.push(true, dt * (plough * 32.0).min(140.0), e);
                e.angle = Vec4::new(0.3, 1.0, 0.001, 0.006);
                e.life = Vec4::new(0.5, 1.1, 0.9, 0.0);
                out.push(false, dt * (plough * 800.0).min(2600.0), e);
            }
        }
        if c.impact > 0.8 {
            let hit = (c.impact / 6.0).min(1.6);
            let mid = (c.tail + c.nose) * 0.5;
            let mut e = line((mid, mid), (mid, mid), 1.0, 0.45);
            e.base = (v * 0.45).extend(0.5);
            e.out = Vec3::X.extend(1.6 + 2.2 * hit);
            e.up = up.extend(1.0);
            e.angle = Vec4::new(0.05, 0.80, 0.07, mix(0.13, 0.22, pw));
            e.life = Vec4::new(0.7, mix(1.3, 2.4, pw), mix(0.34, 0.60, pw), 0.75);
            e.seed = seed ^ 0xabc;
            out.push(true, 150.0 * share * hit * mix(0.45, 1.0, pw), e);
            e.out.w *= 1.35;
            e.angle = Vec4::new(0.3, 1.25, 0.0012, 0.009);
            e.life = Vec4::new(0.7, 1.6, 0.95, 0.0);
            out.push(false, 3400.0 * share * hit * mix(0.5, 1.0, pw), e);
        }
    }

    /// A tumble: every part of the body that hits the snow raises a puff of its own.
    fn fallen(&mut self, s: &FrameState, height: &Grid<f32>, dt: f32, out: &mut Bursts) {
        let speed = s.velocity.length();
        if !s.tumbling || speed < 0.8 {
            return;
        }
        for (bone, r) in [(Bone::Pelvis, 0.30f32), (Bone::Head, 0.24), (Bone::Board, 0.35)] {
            let p = s.pose.pos(bone);
            let (h, _) = height.bspline(Vec2::new(p.x, p.z));
            let near = 1.0 - smooth((p.y - h - r) / 0.25);
            if near <= 0.0 {
                continue;
            }
            let q = Vec3::new(p.x, h + 0.04, p.z);
            let mut e = line((q - s.velocity * dt, q - s.velocity * dt), (q, q), 1.0, r);
            e.base = (s.velocity * 0.55).extend(0.9 + 0.08 * speed);
            e.out = s.velocity.normalize_or(Vec3::Z).extend(0.8 + 0.12 * speed);
            e.up = Vec3::Y.extend(0.0);
            e.angle = Vec4::new(0.3, 1.4, 0.06, 0.18);
            e.life = Vec4::new(0.7, 1.9, 0.55, 0.6);
            e.seed = (s.time * 977.0) as u32 ^ bone as u32;
            let k = near * (speed / 9.0).min(1.3);
            out.push(true, dt * 150.0 * k, e);
            e.angle = Vec4::new(0.2, 1.4, 0.001, 0.009);
            e.life = Vec4::new(0.6, 1.5, 0.95, 0.0);
            out.push(false, dt * 3200.0 * k, e);
        }
    }

    fn row(&self, z: f32) -> usize {
        let i = ((z - self.row_z) / ROW).clamp(0.0, (self.rows.len() - 1) as f32) as usize;
        self.rows[i] as usize
    }
    /// Snow comes off the branches here and there; riding right past is sure to shake it off.
    fn shed(&mut self, s: &FrameState, dt: f32, out: &mut Bursts) {
        if self.trees.is_empty() {
            return;
        }
        let p = s.pose.pos(Bone::Board);
        self.next_fall -= dt * (1.0 + s.wind.length() * 0.25);
        if self.next_fall <= 0.0 {
            self.next_fall = self.rng.range(0.9, 3.2);
            let ahead = s.camera.dir.z.signum() * 14.0;
            let (lo, hi) = (self.row(p.z + ahead - 22.0), self.row(p.z + ahead + 26.0));
            for _ in 0..8 {
                if hi <= lo {
                    break;
                }
                let t = self.trees[lo + (self.rng.f() * (hi - lo) as f32) as usize % (hi - lo)];
                let near = (t.pos - p).length();
                if near < 32.0 && t.height > 2.5 && t.snow > 0.15 {
                    let strength = self.rng.range(0.55, 1.0);
                    self.drop_from(&t, strength);
                    break;
                }
            }
        }
        let speed = s.velocity.length();
        if speed > 6.0 {
            for i in self.row(p.z)..self.row(p.z + ROW * 1.5) {
                let t = self.trees[i];
                let d = Vec2::new(t.pos.x - p.x, t.pos.z - p.z).length();
                if d < 0.9 + t.height * 0.14 && t.snow > 0.15 && self.falls.iter().any(Option::is_none) && self.rng.f() < dt * 6.0 {
                    self.drop_from(&t, 1.0);
                }
            }
        }
        for slot in &mut self.falls {
            let Some(f) = slot else { continue };
            let k = (f.left / 0.7).min(1.0) * f.strength;
            let mut e = line((f.a, f.b), (f.a, f.b), 1.0, 0.22);
            e.base = Vec3::new(0.0, -0.5, 0.0).extend(0.25);
            e.out = Vec3::NEG_Y.extend(0.35);
            e.up = Vec3::Y.extend(0.0);
            e.angle = Vec4::new(0.0, 0.4, 0.07, 0.20);
            e.life = Vec4::new(1.6, 3.4, 0.30, 0.22);
            e.seed = (s.time * 811.0) as u32;
            e.kind = TREE;
            out.push(true, dt * 70.0 * k, e);
            e.angle = Vec4::new(0.0, 0.4, 0.0012, 0.011);
            e.life = Vec4::new(1.4, 2.6, 0.9, 0.0);
            out.push(false, dt * 1100.0 * k, e);
            f.left -= dt;
            if f.left <= 0.0 {
                *slot = None;
            }
        }
    }
    fn drop_from(&mut self, t: &TreeInstance, strength: f32) {
        let y = self.rng.range(0.30, 0.72);
        let a = self.rng.range(0.0, std::f32::consts::TAU);
        let reach = t.height * 0.20 * (1.0 - y) + 0.15;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let root = t.pos + Vec3::Y * t.height * y;
        let fall = Fall { a: root + dir * reach * 0.35, b: root + dir * reach * 1.15 - Vec3::Y * 0.25 * reach, left: self.rng.range(0.35, 0.8), strength };
        if let Some(slot) = self.falls.iter_mut().find(|f| f.is_none()) {
            *slot = Some(fall);
        }
    }

    /// Breath steaming in the evening at low speed: at high speed it is blown away at once anyway.
    fn breathe(&mut self, s: &FrameState, dt: f32, out: &mut Bursts) {
        let speed = s.velocity.length();
        let cold = smooth((s.tod - 0.45) / 0.3) * (1.0 - smooth((speed - 4.0) / 5.0));
        self.breath = (self.breath + dt / 3.4).fract();
        let phase = self.breath / 0.28;
        if cold < 0.05 || phase > 1.0 || s.tumbling {
            return;
        }
        let head = s.pose.bones[Bone::Head as usize];
        // In the bind pose the head looks towards the toes (-X).
        let face = head.transform_vector3(Vec3::NEG_X).normalize_or(Vec3::Z);
        let p = head.transform_point3(Vec3::new(-0.13, 0.04, 0.0));
        let mut e = line((p, p), (p, p), 1.0, 0.012);
        e.base = (s.velocity * 0.9 + face * 0.7).extend(0.05);
        e.out = face.extend(0.25);
        e.up = Vec3::Y.extend(0.0);
        e.angle = Vec4::new(0.0, 0.3, 0.025, 0.045);
        e.life = Vec4::new(0.9, 1.7, 0.16 * cold * (phase * std::f32::consts::PI).sin(), 0.16);
        e.seed = (s.time * 613.0) as u32;
        e.kind = BREATH;
        out.push(true, dt * 26.0, e);
    }
}
