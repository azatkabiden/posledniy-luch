//! Level events: avalanche, pines, bear, rails, logs, beacons, salvos, speed. Here are only the decisions of
//! the processor: what, from where and how much. The particles and puffs live on the GPU (events.metal,
//! particles.metal).
use crate::{
    spray::{BARK, BREATH, Bursts, CHIP, EVENT, Emitter, ICE, NEEDLE, SPARK, TREE, line, mix},
    trail::{Stroke, Strokes, pair},
};
use bytemuck::{Pod, Zeroable};
use core3d::{
    actors::{Actors, Avalanche, Bear, BearBone, FallingTree, MovingProp},
    atmosphere::smooth,
    frame::FrameState,
    grid::Grid,
    level::{LevelData, RailKind, StageProp},
    noise::Rng,
    scene::Surface,
};
use glam::{Quat, Vec2, Vec3, Vec4};

/// The slide along a rail in this frame.
#[derive(Clone, Copy, Debug)]
pub struct Grind {
    pub kind: RailKind,
    /// The point of contact under the board.
    pub pos: Vec3,
    /// The direction of the slide, unit length.
    pub tangent: Vec3,
    pub speed: f32,
}

/// The layout = `AvU` in events.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct AvalancheU {
    pub front: Vec4,
    pub dir: Vec4,
    pub size: Vec4,
    pub view: Vec4,
    pub clock: Vec4,
    pub more: Vec4,
    pub crack: Vec4,
    pub slab: Vec4,
    pub rock: Vec4,
}
/// The layout = `Shell` in events.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Shell {
    pub pos: Vec4,
    pub from: Vec4,
    pub a: Vec4,
    pub b: Vec4,
    pub k: Vec4,
}
/// The layout = `RushU` in events.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct RushU {
    pub v: Vec4,
    pub k: Vec4,
}

pub const MAX_SHELLS: usize = 12;
pub const PUFFS: u32 = 600;
pub const CLODS: u32 = 340;
/// How many metres the front covers while a puff lives.
const PUFF_LIFE: f32 = 47.0;
/// How long the cloud settles after the avalanche ends, s.
const SETTLE: f32 = 4.5;
const SHOT_EVERY: f32 = 0.46;
const FAR: f32 = 110.0;
/// The crack is wider than the coming front: the slab breaks along the whole wall.
const SLAB_WIDE: f32 = 1.7;

/// The cloud of the avalanche: it remembers the last position so as to settle, not vanish.
struct Cloud {
    last: Avalanche,
    travel: f32,
    time: f32,
    /// 1 moving, settling towards 0.
    alive: f32,
    veil: f32,
    covered: f32,
    /// Covered since it appeared: the tail of the cloud is no longer than that. A slide behind the back is at
    /// full height at once.
    ran: f32,
    /// Where the slab cracked, where it went, half width of the crack.
    crack: Option<(Vec3, Vec3, f32)>,
    /// How far the edges of the front are ahead now, 0..1.
    arms: f32,
}

pub struct Events {
    bear: Option<Bear>,
    trees: Vec<FallingTree>,
    avalanche: Option<Avalanche>,
    moving: Vec<MovingProp>,
    picked: Option<Vec3>,
    fireworks: Option<(Vec3, f32)>,
    /// The description came in this frame: one-off events have not been played yet.
    fresh: bool,
    pub grind: Option<Grind>,
    grinding: bool,
    guns: Vec<(Vec3, Vec3)>,
    pub beacons: Vec<Vec4>,
    /// The beacons the rider has already reached and how many seconds ago the last one flared up.
    lit: u32,
    flare: (usize, f32),
    cloud: Option<Cloud>,
    roar: f32,
    breath: f32,
    /// Flashes of the lights picked up: place and age.
    pub glows: [Option<(Vec3, f32)>; 4],
    /// The place of the salvos, the time, and until when rockets are still launched.
    show: Option<(Vec3, f32, f32)>,
    pub shells: Vec<Shell>,
    eye: Option<Vec3>,
    fly: Vec3,
    path: f32,
    pub rush: RushU,
    frame: u32,
    rng: Rng,
    /// Origin and step of the rock map.
    rock: (Vec2, f32),
}

/// The fracture line: `x` across the slope, bent into an arc with its ends downhill. The same arc is in
/// `over_fs`.
fn arc(x: f32, half: f32) -> f32 {
    x * x / (half * 2.6)
}
/// The nearest place above `front` where the fracture lies on snow and not on rock; it does not go over the
/// crest.
fn crown(rock: &Grid<Surface>, height: &Grid<f32>, front: Vec3, dir: Vec3, half: f32) -> Vec3 {
    let side = Vec3::new(dir.z, 0.0, -dir.x);
    let bare = |p: Vec3| {
        (-6..=6).map(|i| {
            let x = i as f32 / 6.0 * half * 0.85;
            let q = (p + side * x + dir * (arc(x, half) + 1.5) - Vec3::new(rock.origin.x, 0.0, rock.origin.y)) / rock.cell;
            rock.at(q.x.round() as i32, q.z.round() as i32).split().0.rock as f32 / 255.0
        }).sum::<f32>() / 13.0
    };
    let (mut best, mut top) = ((f32::MAX, front), f32::NEG_INFINITY);
    for i in 0..18 {
        let q = front - dir * (i as f32 * 2.0);
        let y = height.bspline(Vec2::new(q.x, q.z)).0;
        if y < top {
            break;
        }
        top = y;
        let cost = bare(q) + 0.006 * i as f32;
        if cost < best.0 {
            best = (cost, Vec3::new(q.x, y, q.z));
        }
    }
    best.1
}
/// How long the flare of a beacon lasts, s.
const FLARE: f32 = 1.6;
/// A distant event gets by with a small share of the particles: there they are smaller than a pixel.
fn lod(p: Vec3, eye: Vec3) -> f32 {
    let d = p.distance(eye);
    if d > FAR { 0.0 } else { (26.0 / d.max(1.0)).min(1.0) }
}

/// A scatter: a shared sketch of an emitter. `size` are radii, `life` seconds.
struct Puff {
    out: Vec3,
    throw: f32,
    base: Vec3,
    wild: f32,
    up: Vec3,
    ring: bool,
    lift: (f32, f32),
    size: (f32, f32),
    life: (f32, f32),
    mass: f32,
    grow: f32,
    kind: u32,
}
impl Puff {
    fn at(&self, a: Vec3, b: Vec3, jitter: f32, seed: u32) -> Emitter {
        let mut e = line((a, b), (a, b), 1.0, jitter);
        e.base = self.base.extend(self.wild);
        e.out = self.out.normalize_or(Vec3::X).extend(self.throw);
        e.up = self.up.extend(self.ring as u32 as f32);
        e.angle = Vec4::new(self.lift.0, self.lift.1, self.size.0, self.size.1);
        e.life = Vec4::new(self.life.0, self.life.1, self.mass, self.grow);
        e.seed = seed;
        e.kind = self.kind;
        e
    }
}
const SNOW: Puff = Puff { out: Vec3::X, throw: 2.0, base: Vec3::ZERO, wild: 0.6, up: Vec3::Y, ring: false, lift: (0.2, 1.2), size: (0.10, 0.30), life: (0.8, 2.0), mass: 0.5, grow: 0.6, kind: EVENT };
const CRUMBS: Puff = Puff { size: (0.0012, 0.011), life: (0.7, 1.6), mass: 0.95, grow: 0.0, kind: 0, ..SNOW };

impl Events {
    pub fn new(origin: Vec2, cell: f32) -> Self {
        Self {
            rock: (origin, cell),
            bear: None,
            trees: Vec::with_capacity(core3d::actors::MAX_FALLING),
            avalanche: None,
            moving: Vec::with_capacity(core3d::actors::MAX_MOVING),
            picked: None,
            fireworks: None,
            fresh: false,
            grind: None,
            grinding: false,
            guns: vec![],
            beacons: vec![],
            lit: 0,
            flare: (0, FLARE),
            cloud: None,
            roar: 0.0,
            breath: 0.0,
            glows: [None; 4],
            show: None,
            shells: Vec::with_capacity(MAX_SHELLS),
            eye: None,
            fly: Vec3::ZERO,
            path: 0.0,
            rush: RushU::default(),
            frame: 0,
            rng: Rng(0xe7e7),
        }
    }
    /// The camera's motion, streaks and flashes of the previous section: they belong to the neighbouring
    /// world just as well.
    pub fn carry_on(&mut self, from: &Events) {
        (self.eye, self.fly, self.path, self.rush, self.frame, self.breath) = (from.eye, from.fly, from.path, from.rush, from.frame, from.breath);
        (self.glows, self.grind, self.grinding) = (from.glows, from.grind, from.grinding);
        self.rng = Rng(from.rng.0);
    }
    pub fn level(&mut self, l: &LevelData) {
        self.beacons = l.stage.iter().filter(|s| s.kind == StageProp::Beacon).map(|s| (s.pos + Vec3::Y * 0.92 * s.scale).extend(0.52 * s.scale)).collect();
        // The muzzle of the gun: the barrel is raised by 28 degrees and points along -Z of the model.
        self.guns = l.stage.iter().filter(|s| s.kind == StageProp::Snowgun).map(|s| {
            let dir = Quat::from_rotation_y(s.yaw) * Vec3::new(0.0, 0.47, -0.88);
            (s.pos + (Vec3::Y * 1.92 + dir * 0.65) * s.scale, dir)
        }).collect();
        self.reset();
    }
    pub fn reset(&mut self) {
        (self.cloud, self.show, self.eye) = (None, None, None);
        self.shells.clear();
        self.glows = [None; 4];
        (self.roar, self.grinding) = (0.0, false);
        (self.lit, self.flare) = (0, (0, FLARE));
    }
    pub fn set(&mut self, a: &Actors) {
        self.bear = a.bear;
        self.trees.clear();
        self.trees.extend(a.trees.iter());
        self.avalanche = a.avalanche;
        self.moving.clear();
        self.moving.extend(a.moving.iter());
        (self.picked, self.fireworks) = (a.light_picked, a.fireworks);
        self.fresh = true;
    }

    /// A frame of the rewind: no new particles, the flashes fade, the rockets fly backwards, the avalanche
    /// cloud follows the front back.
    pub fn unwind(&mut self, dt: f32, back: f32) {
        for g in &mut self.glows {
            *g = g.map(|(p, t)| (p, t + dt * 2.0)).filter(|g| g.1 < 0.9);
        }
        self.rush.k.y *= (-dt * 9.0).exp();
        self.fly *= (-dt * 9.0).exp();
        (self.eye, self.grinding) = (None, false);
        self.salvo(0.0);
        match (self.avalanche, &mut self.cloud) {
            (Some(a), Some(c)) => {
                let step = a.speed.max(0.0) * back;
                (c.travel, c.ran, c.time) = ((c.travel - step).max(0.0), (c.ran - step).max(0.0), (c.time - back).max(0.0));
                (c.last, c.alive) = (a, 1.0);
            }
            (Some(a), none) => *none = Some(Cloud { last: a, travel: 400.0, time: 9.0, alive: 1.0, veil: 0.0, covered: 0.0, ran: 60.0, crack: None, arms: 0.0 }),
            (None, Some(c)) => c.alive -= dt * 2.5,
            _ => {}
        }
        if let Some(c) = &mut self.cloud {
            let k = (-dt * 5.0).exp();
            (c.veil, c.covered) = (c.veil * k, c.covered * k);
        }
        if self.cloud.as_ref().is_some_and(|c| c.alive <= 0.0) {
            self.cloud = None;
        }
        self.fresh = false;
    }
    /// The rewind ended where there is no avalanche yet: its cloud has no business here.
    pub fn settle(&mut self) {
        if self.avalanche.is_none() {
            self.cloud = None;
        }
    }
    /// Whose tracks the rewind erases: place and radius.
    pub fn prints(&self) -> impl Iterator<Item = (Vec3, f32)> {
        self.bear.iter().map(|b| (b.pos, 1.5)).chain(self.moving.iter().map(|m| (m.transform.w_axis.truncate(), if m.prop == StageProp::Groomer { 4.5 } else { 2.2 })))
    }

    pub fn emit(&mut self, s: &FrameState, height: &Grid<f32>, rock: &Grid<Surface>, out: &mut Bursts, pen: &mut Strokes) {
        let dt = s.dt.min(0.1);
        self.frame = self.frame.wrapping_add(1);
        self.speed(s, dt);
        if dt <= 0.0 {
            return;
        }
        self.slide(s, dt, out);
        self.slope(s, height, rock, dt, out);
        self.pines(s, dt, out, pen);
        self.beast(s, height, dt, out, pen);
        self.carts(s, height, dt, out, pen);
        self.welcome(s, dt, out);
        self.lights(dt, out);
        self.salvo(dt);
        self.guns(s, dt, out);
        self.fresh = false;
    }

    // ---- speed ----
    fn speed(&mut self, s: &FrameState, dt: f32) {
        let eye = s.camera.eye;
        let was = self.eye.replace(eye);
        let v = match was {
            Some(e) if dt > 0.0 && !s.camera.cut && e.distance(eye) < 6.0 => (eye - e) / dt,
            _ => self.fly,
        };
        // The camera shakes, the streaks must not: the direction is smoothed.
        self.fly = self.fly.lerp(v, 1.0 - (-dt * 7.0).exp());
        let speed = self.fly.length();
        self.path += speed * dt;
        let air = !s.contact.grounded && !s.tumbling && self.grind.is_none();
        let k = smooth((speed - 12.0) / 12.0) * if air { 1.0 } else { 0.8 };
        let ahead = self.fly.normalize_or(Vec3::Z);
        self.rush = RushU { v: ahead.extend(speed), k: Vec4::new(self.path, k, 0.0, 0.0) };
    }

    // ---- rails ----
    fn slide(&mut self, s: &FrameState, dt: f32, out: &mut Bursts) {
        let Some(g) = self.grind else {
            self.grinding = false;
            return;
        };
        let first = !std::mem::replace(&mut self.grinding, true);
        let hard = smooth((g.speed - 1.5) / 9.0);
        // The impact on the rail: a single handful, then an even stream.
        let n = dt * hard + if first { 0.10 } else { 0.0 };
        let side = g.tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        let (a, b) = (g.pos - g.tangent * (g.speed * dt), g.pos);
        let v = s.velocity;
        let (steel, wood) = match g.kind {
            RailKind::Steel => (1.0, 0.0),
            RailKind::Box => (0.45, 0.0),
            RailKind::Log => (0.0, 1.0),
            RailKind::Edge => (0.0, 0.45),
        };
        if steel > 0.0 {
            // Sparks fly back and down off the edge, ice crumbs fan out to the sides.
            let e = Puff { out: -g.tangent, throw: 1.6 + 0.12 * g.speed, base: v * 0.62, wild: 0.9, lift: (-0.5, 0.75), size: (0.0022, 0.0050), life: (0.18, 0.60), mass: 1.0, kind: SPARK, ..CRUMBS };
            out.push(false, n * 420.0 * steel, e.at(a, b, 0.03, self.rng.next_u32()));
        }
        for sign in [-1.0f32, 1.0] {
            let to = side * sign;
            let (p, q) = (a + to * 0.10, b + to * 0.10);
            let ice = Puff { out: to - g.tangent * 0.4, throw: 1.5 + 0.10 * g.speed, base: v * 0.72, wild: 0.5, lift: (-0.2, 0.9), size: (0.0010, 0.0065), life: (0.5, 1.1), kind: ICE, ..CRUMBS };
            out.push(false, n * mix(520.0, 260.0, wood), ice.at(p, q, 0.05, self.rng.next_u32()));
            let haze = Puff { out: to, throw: 0.8, base: v * 0.62, wild: 0.3, lift: (0.0, 0.7), size: (0.025, 0.07), life: (0.35, 0.9), mass: 0.26, grow: 0.30, kind: EVENT, ..SNOW };
            out.push(true, n * 46.0, haze.at(p, q, 0.05, self.rng.next_u32()));
            if wood > 0.0 {
                let chip = Puff { out: to * 0.7 - g.tangent, throw: 2.0 + 0.10 * g.speed, base: v * 0.60, wild: 0.8, lift: (0.1, 1.1), size: (0.004, 0.013), life: (0.8, 1.7), kind: CHIP, ..CRUMBS };
                out.push(false, n * 170.0 * wood, chip.at(p, q, 0.05, self.rng.next_u32()));
                out.push(false, n * 110.0 * wood, Puff { kind: BARK, size: (0.006, 0.020), ..chip }.at(p, q, 0.06, self.rng.next_u32()));
            }
        }
    }

    // ---- avalanche ----
    fn slope(&mut self, s: &FrameState, height: &Grid<f32>, rock: &Grid<Surface>, dt: f32, out: &mut Bursts) {
        match (self.avalanche, &mut self.cloud) {
            (Some(a), Some(c)) => {
                c.travel += a.speed.max(0.0) * dt;
                c.ran += a.speed.max(0.0) * dt;
                (c.last, c.alive) = (a, 1.0);
            }
            (Some(a), none) => {
                // The slab cracks ahead, on the wall; behind the back the cloud appears with a tail already.
                let ahead = (a.front - s.camera.eye).dot(s.camera.dir) > 20.0;
                let crack = (ahead && a.speed < 3.0).then(|| {
                    let (dir, half) = (Vec3::new(a.dir.x, 0.0, a.dir.z).normalize_or(Vec3::Z), a.half_width * SLAB_WIDE);
                    (crown(rock, height, a.front, dir, half), dir, half)
                });
                *none = Some(Cloud { last: a, travel: 400.0, time: 0.0, alive: 1.0, veil: 0.0, covered: 0.0, ran: if crack.is_some() { 0.0 } else { 60.0 }, crack, arms: 0.0 });
            }
            (None, Some(c)) => {
                // The front has stopped: the puffs still roll on by inertia, then melt away.
                let v = c.last.speed * (-2.2 * dt).exp();
                c.last.front += c.last.dir * v * dt;
                c.last.speed = v;
                c.travel += v * dt;
                c.alive -= dt / SETTLE;
                c.last.gap = 99.0;
            }
            _ => {}
        }
        if self.cloud.as_ref().is_some_and(|c| c.alive <= 0.0 && c.covered < 0.01) {
            self.cloud = None;
        }
        let Some(c) = &mut self.cloud else { return };
        c.time += dt;
        let a = c.last;
        let near = smooth((13.0 - a.gap) / 12.0) * smooth(a.height / 6.0);
        c.veil += (near - c.veil) * (1.0 - (-dt * 4.0).exp());
        let arms = smooth((27.0 - a.gap) / 11.0) * smooth(a.height / 8.0) * smooth(c.ran / 40.0);
        c.arms += (arms - c.arms) * (1.0 - (-dt * 2.2).exp());
        if let Some((p, dir, half)) = c.crack.filter(|_| c.ran < 30.0) {
            // The crack itself is seen first: there is only fine dust at the fracture, and it rises into a
            // front at the lower edge once the slab has started creeping.
            let side = Vec3::new(dir.z, 0.0, -dir.x);
            let on = |u: f32, v: f32| {
                let q = p + side * u + dir * v;
                Vec3::new(q.x, height.bspline(Vec2::new(q.x, q.z)).0 + 0.3, q.z)
            };
            let hiss = smooth(c.time / 0.25) * (1.0 - smooth((c.time - 0.9) / 0.8));
            let toe = smooth((c.ran - 0.6) / 5.0) * (1.0 - smooth((c.ran - 22.0) / 8.0));
            let down = c.ran + 26.0;
            for i in 0..4 {
                let u = |x: f32| (x / 2.0 - 1.0) * half;
                let edge = |x: f32, v: f32| on(u(x), v + arc(u(x), half));
                let (a, b) = (edge(i as f32, down), edge(i as f32 + 1.0, down));
                let e = Puff { out: dir, throw: 3.0, base: dir * 2.5, wild: 0.9, lift: (0.1, 1.3), size: (0.45, 1.3), life: (1.0, 2.6), mass: 0.35, grow: 1.6, ..SNOW };
                out.push(true, dt * 80.0 * toe, e.at(a, b, 1.2, self.rng.next_u32()));
                let (a, b) = (edge(i as f32, 0.0), edge(i as f32 + 1.0, 0.0));
                let e = Puff { throw: 1.2, base: dir * 0.8, size: (0.2, 0.5), life: (0.5, 1.2), mass: 0.22, grow: 0.8, wild: 0.4, lift: (0.1, 1.0), out: dir, ..SNOW };
                out.push(true, dt * 16.0 * hiss, e.at(a, b, 0.3, self.rng.next_u32()));
                // Sluffs run down from under the seam before the slab itself: they show that the slope has
                // started to go.
                let slide = smooth((c.time - 0.25) / 0.4) * (1.0 - smooth((c.ran - 4.0) / 8.0));
                let (a, b) = (edge(i as f32, 9.0), edge(i as f32 + 1.0, 24.0));
                let e = Puff { out: dir, throw: 5.0, base: dir * 5.0 - Vec3::Y * 3.0, wild: 0.8, lift: (0.0, 0.4), size: (0.7, 1.9), life: (1.0, 2.2), mass: 0.62, grow: 1.5, ..SNOW };
                out.push(true, dt * 48.0 * slide, e.at(a, b, 1.0, self.rng.next_u32()));
            }
        }
        if c.arms > 0.03 && s.camera.eye.is_finite() {
            // Drifting snow and clods at the sides roll over the snow faster than the rider.
            let eye = s.camera.eye;
            let fwd = Vec3::new(a.dir.x, 0.0, a.dir.z).normalize_or(Vec3::Z);
            let side = Vec3::new(fwd.z, 0.0, -fwd.x);
            let on = |u: f32, v: f32| {
                let q = eye + side * u + fwd * v;
                Vec3::new(q.x, height.bspline(Vec2::new(q.x, q.z)).0 + 0.12, q.z)
            };
            for sign in [-1.0f32, 1.0] {
                let (p, q) = (on(sign * 3.6, 0.5), on(sign * 9.0, 7.0));
                let run = fwd * a.speed.clamp(14.0, 34.0);
                let e = Puff { out: fwd, throw: 2.5, base: run * 1.1, wild: 1.0, lift: (0.0, 0.18), size: (0.16, 0.5), life: (0.6, 1.4), mass: 0.30, grow: 1.1, ..SNOW };
                out.push(true, dt * 46.0 * c.arms, e.at(p, q, 0.6, self.rng.next_u32()));
                let e = Puff { out: fwd, throw: 3.5, base: run * 1.18, wild: 1.6, lift: (0.05, 0.9), size: (0.004, 0.055), life: (0.7, 1.6), ..CRUMBS };
                out.push(false, dt * 260.0 * c.arms, e.at(p, q, 0.6, self.rng.next_u32()));
            }
        }
        // Buried: white within a third of a second, clearing more slowly.
        let over = a.gap < 0.9 && a.height > 1.0;
        c.covered = if over { (c.covered + dt / 0.35).min(1.0) } else { (c.covered - dt / 1.4).max(0.0) };
        if near > 0.02 {
            // Tongues of dust overtake the rider at the sides and through the frame.
            let eye = s.camera.eye;
            let side = Vec3::new(a.dir.z, 0.0, -a.dir.x);
            for sign in [-1.0f32, 1.0] {
                let p = eye + side * sign * mix(4.5, 3.0, near) - a.dir * 1.0 - Vec3::Y * 1.1;
                let q = p + side * sign * 5.0 + a.dir * 4.0;
                let e = Puff { out: a.dir, throw: 3.0, base: a.dir * (a.speed.max(8.0) * 1.12), wild: 1.6, lift: (0.0, 0.5), size: (0.25, 0.7), life: (0.7, 1.5), mass: 0.34, grow: 1.5, ..SNOW };
                out.push(true, dt * 95.0 * near, e.at(p, q, 0.8, self.rng.next_u32()));
                let e = Puff { base: a.dir * (a.speed.max(8.0) * 1.2), out: a.dir, throw: 3.0, wild: 2.0, lift: (0.0, 0.8), size: (0.001, 0.016), ..CRUMBS };
                out.push(false, dt * 1500.0 * near, e.at(p, q, 0.9, self.rng.next_u32()));
            }
        }
    }
    /// What to draw of the avalanche: `None` if it is all behind the back and there is no veil. The second:
    /// whether the front itself is visible.
    pub fn avalanche(&self, s: &FrameState, fwd: Vec3) -> Option<(AvalancheU, bool)> {
        let c = self.cloud.as_ref()?;
        let a = &c.last;
        let side = Vec3::new(a.dir.z, 0.0, -a.dir.x);
        let eye = s.camera.eye;
        let seen = (0..8).any(|i| {
            let k = |b: i32| (i >> b & 1) as f32;
            let p = a.front + side * a.half_width * (k(0) * 2.0 - 1.0) + a.dir * mix(-34.0, 24.0 + 24.0 * c.arms, k(1)) + Vec3::Y * mix(-12.0, a.height * 1.3 + 8.0, k(2));
            (p - eye).dot(fwd) > 1.0
        });
        // The cloud rises only once the slab has started moving: otherwise it would cover the crack.
        let risen = if c.crack.is_some() { smooth((c.ran - 1.5) / 10.0) } else { 1.0 };
        let dense = smooth(a.height / 3.0) * smooth(c.alive * 1.15) * risen;
        let births = PUFFS as f32 * c.travel / PUFF_LIFE + c.time * 9.0;
        let ahead = (eye - a.front).dot(a.dir) > -8.0;
        let u = AvalancheU {
            front: a.front.extend(births.floor()),
            dir: a.dir.extend(a.speed),
            size: Vec4::new(a.half_width, a.height.max(1.0), dense, births.fract()),
            view: Vec4::new(ahead as u32 as f32, c.veil.max(c.covered), 1.0, 1.0),
            clock: Vec4::new(c.travel, c.time, PUFFS as f32, c.covered),
            more: Vec4::new(c.arms, (c.ran / 30.0).clamp(0.10, 1.0), 0.55 * dense * smooth(c.ran / 25.0), smooth(c.time / 0.35)),
            crack: c.crack.map_or(Vec4::ZERO, |k| k.0.extend(1.0 - smooth((c.time - 14.0) / 4.0))),
            rock: self.rock.0.extend(1.0 / self.rock.1).extend(c.veil.max(c.covered)),
            slab: c.crack.map_or(Vec4::ZERO, |k| Vec4::new(k.1.x, k.1.z, k.2, (c.ran + 4.0 * smooth((c.time - 0.3) / 1.5)).min(44.0))),
        };
        (seen || u.view.y > 0.004).then_some((u, seen && (dense > 0.01 || u.crack.w > 0.01)))
    }

    // ---- pines ----
    fn pines(&mut self, s: &FrameState, dt: f32, out: &mut Bursts, pen: &mut Strokes) {
        let (eye, fresh) = (s.camera.eye, self.fresh);
        for i in 0..self.trees.len() {
            let t = self.trees[i];
            let (base, axis) = (t.transform.w_axis.truncate(), t.transform.y_axis.truncate());
            let tall = axis.length();
            let near = lod(base + axis * 0.5, eye);
            if near <= 0.0 || tall < 0.5 {
                continue;
            }
            let k = near * (tall / 11.0).clamp(0.4, 1.5);
            let along = |f: f32| base + axis * f;
            let to = Vec3::new(axis.x, 0.0, axis.z).normalize_or(Vec3::Z);
            let side = Vec3::new(to.z, 0.0, -to.x);
            let reach = tall * 0.13;
            if t.crack && fresh {
                // The trunk has snapped: splinters from the butt, and the snow comes off the crown all at
                // once.
                let p = base + Vec3::Y * 0.55;
                let chip = Puff { ring: true, throw: 4.2, wild: 1.0, lift: (0.1, 1.2), size: (0.007, 0.030), life: (1.2, 2.4), kind: CHIP, ..CRUMBS };
                out.push(false, 130.0 * near, chip.at(p, p, 0.12, self.rng.next_u32()));
                out.push(false, 110.0 * near, Puff { kind: BARK, throw: 3.0, ..chip }.at(p, p, 0.14, self.rng.next_u32()));
                let e = Puff { ring: true, throw: 1.4, size: (0.08, 0.22), mass: 0.45, ..SNOW };
                out.push(true, 34.0 * near, e.at(p, p, 0.25, self.rng.next_u32()));
                self.shed(&t, 1.0, k * 90.0, out);
            }
            if t.spin.abs() > 0.03 {
                self.shed(&t, 1.0, dt * k * 260.0 * smooth(t.spin.abs() / 0.7).max(0.12), out);
            }
            if t.impact > 0.5 && fresh {
                let hit = (t.impact / 9.0).clamp(0.35, 1.5);
                for sign in [-1.0f32, 1.0] {
                    let (a, b) = (along(0.10) + side * sign * 0.2, along(0.98) + side * sign * 0.2);
                    let e = Puff { out: side * sign, throw: 3.0 + 4.5 * hit, base: to * 1.2, wild: 1.0, lift: (0.12, 1.25), size: (0.20, 0.66), life: (1.1, 3.4), mass: 0.46, grow: 1.1, ..SNOW };
                    out.push(true, 160.0 * hit * k, e.at(a, b, reach * 0.5, self.rng.next_u32()));
                    let g = Puff { throw: 4.5 + 5.0 * hit, size: (0.0015, 0.018), life: (0.9, 2.2), out: side * sign, ..CRUMBS };
                    out.push(false, 2300.0 * hit * k, g.at(a, b, reach * 0.4, self.rng.next_u32()));
                    let n = Puff { throw: 3.6, size: (0.003, 0.008), life: (1.4, 3.2), out: side * sign, wild: 1.2, kind: NEEDLE, ..CRUMBS };
                    out.push(false, 420.0 * hit * k, n.at(along(0.3), along(0.95), reach, self.rng.next_u32()));
                    out.push(false, 70.0 * hit * k, Puff { kind: BARK, size: (0.006, 0.022), ..n }.at(along(0.15), along(0.9), reach, self.rng.next_u32()));
                }
                // The top lashes the hardest.
                let tip = Puff { ring: true, throw: 5.0 * hit, size: (0.2, 0.5), life: (1.0, 2.6), mass: 0.6, grow: 1.0, ..SNOW };
                out.push(true, 60.0 * hit * k, tip.at(t.at, t.at, 0.5, self.rng.next_u32()));
            }
            // It is down: a dent along the trunk. The map moves with the rider and forgets, so the stroke is
            // repeated.
            let down = t.spin.abs() < 0.05 && axis.y / tall < 0.6;
            if down && (self.frame as usize + i) % 8 == 0 || t.impact > 0.5 && fresh {
                let mid = along(0.5);
                if mid.distance(s.pose.bones[0].w_axis.truncate()) < 24.0 + tall {
                    let q = pair(along(0.02), along(0.97));
                    pen.push(Stroke {
                        foot: [q; 2],
                        edge: [q; 2],
                        cut: Vec4::new(0.16 + tall * 0.018, 0.35, 0.16, 0.0),
                        berm: Vec4::new(0.0, 0.0, 0.085, 0.085),
                        look: Vec4::new(0.24, 1.0, 1.0, 0.0),
                    });
                }
            }
        }
    }
    /// Snow from the crown: `n` puffs along the trunk.
    fn shed(&mut self, t: &FallingTree, mass: f32, n: f32, out: &mut Bursts) {
        let (base, axis) = (t.transform.w_axis.truncate(), t.transform.y_axis.truncate());
        let r = axis.length() * 0.13;
        let to = Vec3::new(axis.x, 0.0, axis.z).normalize_or(Vec3::Z);
        let v = to * t.spin.abs() * axis.length() * 0.22;
        let e = Puff { out: Vec3::NEG_Y, throw: 0.4, base: v + Vec3::NEG_Y * 0.4, wild: 0.6, lift: (0.0, 0.4), size: (0.22, 0.62), life: (1.3, 3.0), mass: 0.15 * mass, grow: 0.55, kind: TREE, ..SNOW };
        out.push(true, n, e.at(base + axis * 0.28, base + axis * 0.95, r, self.rng.next_u32()));
        let g = Puff { out: Vec3::NEG_Y, throw: 0.4, base: v, wild: 0.8, lift: (0.0, 0.4), size: (0.0012, 0.016), life: (1.2, 2.6), ..CRUMBS };
        out.push(false, n * 15.0, g.at(base + axis * 0.28, base + axis * 0.95, r, self.rng.next_u32()));
        let n1 = Puff { size: (0.003, 0.007), kind: NEEDLE, ..g };
        out.push(false, n * 1.2, n1.at(base + axis * 0.3, base + axis * 0.95, r, self.rng.next_u32()));
    }

    // ---- bear ----
    fn beast(&mut self, s: &FrameState, height: &Grid<f32>, dt: f32, out: &mut Bursts, pen: &mut Strokes) {
        let Some(b) = self.bear else {
            self.roar = 0.0;
            return;
        };
        let near = lod(b.pos, s.camera.eye);
        if near <= 0.0 {
            return;
        }
        let speed = b.vel.length();
        let ahead = b.vel.normalize_or(Vec3::Z);
        let pace = (speed / 11.0).clamp(0.15, 1.3);
        for (i, paw) in [BearBone::PawL, BearBone::PawR, BearBone::FootL, BearBone::FootR].into_iter().enumerate() {
            if !self.fresh || b.steps >> i & 1 == 0 {
                continue;
            }
            let p = b.bones[paw as usize].w_axis.truncate();
            let p = Vec3::new(p.x, height.bspline(Vec2::new(p.x, p.z)).0 + 0.05, p.z);
            let rear = i > 1;
            // The paw scoops: snow flies back and up, with a short crown around it.
            let e = Puff { out: -ahead, throw: (1.4 + 3.4 * pace) * if rear { 1.25 } else { 1.0 }, base: b.vel * 0.34, wild: 0.7, lift: (0.35, 1.25), size: (0.07, 0.20), life: (0.6, 1.7), mass: 0.58, grow: 0.62, ..SNOW };
            out.push(true, 30.0 * pace * near, e.at(p, p, 0.16, self.rng.next_u32()));
            let g = Puff { throw: e.throw * 1.45, size: (0.0012, 0.017), out: -ahead, base: b.vel * 0.38, lift: (0.4, 1.3), wild: 0.9, ..CRUMBS };
            out.push(false, 780.0 * pace * near, g.at(p, p, 0.14, self.rng.next_u32()));
            let ring = Puff { ring: true, throw: 1.2 + 1.3 * pace, base: b.vel * 0.2, size: (0.05, 0.12), life: (0.4, 1.0), mass: 0.42, grow: 0.5, ..SNOW };
            out.push(true, 12.0 * pace * near, ring.at(p, p, 0.12, self.rng.next_u32()));
            let a = pair(p - ahead * 0.05, p + ahead * 0.09);
            pen.push(Stroke { foot: [a; 2], edge: [a; 2], cut: Vec4::new(0.125, 0.09, 0.13, 0.0), berm: Vec4::new(0.0, 0.0, 0.060, 0.0), look: Vec4::new(0.085, 1.0, 1.0, 1.0) });
        }
        if b.roar && self.fresh {
            self.roar = 0.95;
        }
        let head = b.bones[BearBone::Head as usize];
        let face = head.transform_vector3(Vec3::Z).normalize_or(ahead);
        let mouth = b.bones[BearBone::Jaw as usize].w_axis.truncate() + face * 0.24;
        self.roar = (self.roar - dt).max(0.0);
        self.breath = (self.breath + dt / mix(1.6, 0.62, pace.min(1.0))).fract();
        let puff = |strength: f32, throw: f32, size: f32| Puff { out: face, throw, base: b.vel * 0.88 + face * throw * 0.4, wild: 0.15, lift: (-0.2, 0.35), size: (size, size * 1.9), life: (0.6, 1.5), mass: strength, grow: 0.50, kind: BREATH, ..SNOW };
        if self.roar > 0.0 {
            let k = smooth(self.roar / 0.35);
            out.push(true, dt * 95.0 * near.max(0.4), puff(0.30 * k, 4.2, 0.07).at(mouth, mouth, 0.05, self.rng.next_u32()));
        } else if self.breath < 0.42 {
            out.push(true, dt * 40.0 * near, puff(0.17, 1.7, 0.045).at(mouth, mouth, 0.03, self.rng.next_u32()));
        }
    }

    // ---- logs, snowcat, sleigh ----
    fn carts(&mut self, s: &FrameState, height: &Grid<f32>, dt: f32, out: &mut Bursts, pen: &mut Strokes) {
        for i in 0..self.moving.len() {
            let m = self.moving[i];
            let p = m.transform.w_axis.truncate();
            let near = lod(p, s.camera.eye);
            let speed = m.vel.length();
            if near <= 0.0 || speed < 0.4 {
                continue;
            }
            let ground = |q: Vec3| Vec3::new(q.x, height.bspline(Vec2::new(q.x, q.z)).0 + 0.05, q.z);
            let (x, z) = (m.transform.x_axis.truncate(), m.transform.z_axis.truncate());
            let go = m.vel / speed;
            let pace = (speed / 9.0).min(1.5);
            let on = |q: Vec3, r: f32| 1.0 - smooth((q.y - ground(q).y - r) / 0.35);
            let mark = p.distance(s.pose.bones[0].w_axis.truncate()) < 26.0;
            match m.prop {
                StageProp::RollingLog => {
                    let touch = on(p, 0.34);
                    if touch <= 0.0 {
                        continue;
                    }
                    let (a, b) = (ground(p - x * 2.45), ground(p + x * 2.45));
                    let e = Puff { out: go, throw: 1.0 + 1.6 * pace, base: m.vel * 0.42, wild: 0.6, lift: (0.35, 1.4), size: (0.08, 0.24), life: (0.6, 1.7), mass: 0.46, grow: 0.65, ..SNOW };
                    out.push(true, dt * 210.0 * pace * near * touch, e.at(a, b, 0.12, self.rng.next_u32()));
                    let g = Puff { out: go, throw: 1.6 + 2.4 * pace, base: m.vel * 0.5, lift: (0.3, 1.4), size: (0.0012, 0.017), ..CRUMBS };
                    out.push(false, dt * 2600.0 * pace * near * touch, g.at(a, b, 0.10, self.rng.next_u32()));
                    out.push(false, dt * 60.0 * pace * near * touch, Puff { size: (0.006, 0.022), life: (0.9, 2.0), kind: BARK, ..g }.at(a, b, 0.2, self.rng.next_u32()));
                    if mark {
                        let back = m.vel * dt;
                        pen.push(Stroke { foot: [pair(a - back, b - back), pair(a, b)], edge: [pair(a - back, b - back), pair(a, b)], cut: Vec4::new(0.07, 0.10, 0.045, 0.0), berm: Vec4::new(0.0, 0.0, 0.03, 0.03), look: Vec4::new(0.10, 1.0, 0.7, 0.0) });
                    }
                }
                StageProp::Groomer | StageProp::Sleigh => {
                    let sled = m.prop == StageProp::Sleigh;
                    let (half, tail) = if sled { (0.42, 0.9) } else { (1.55, 3.2) };
                    let rear = p - z * z.dot(go).signum() * tail;
                    for sign in [-1.0f32, 1.0] {
                        let c = ground(rear + x * sign * half);
                        let w = x * if sled { 0.05 } else { 0.42 };
                        let e = Puff { out: -go, throw: 0.8 + 1.5 * pace, base: m.vel * 0.45, wild: 0.5, lift: (0.3, 1.2), size: (0.08, 0.22), life: (0.7, 2.0), mass: 0.42, grow: 0.62, ..SNOW };
                        out.push(true, dt * near * pace * if sled { 34.0 } else { 90.0 }, e.at(c - w, c + w, 0.10, self.rng.next_u32()));
                        let g = Puff { out: -go, throw: 1.5 + 2.0 * pace, base: m.vel * 0.5, size: (0.0012, 0.014), ..CRUMBS };
                        out.push(false, dt * near * pace * if sled { 700.0 } else { 2200.0 }, g.at(c - w, c + w, 0.08, self.rng.next_u32()));
                        if mark && sled {
                            let (a, b) = (ground(p + x * sign * half - z * tail), ground(p + x * sign * half + z * tail));
                            let back = m.vel * dt;
                            pen.push(Stroke { foot: [pair(a - back, b - back), pair(a, b)], edge: [pair(a - back, b - back), pair(a, b)], cut: Vec4::new(0.045, 0.04, 0.04, 0.0), berm: Vec4::new(0.0, 0.0, 0.02, 0.02), look: Vec4::new(0.05, 0.8, 0.5, 0.0) });
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // ---- lights, beacons, snow guns ----
    /// A beacon greets the rider: the flame leaps up and sinks. This stands in for the word "checkpoint".
    fn welcome(&mut self, s: &FrameState, dt: f32, out: &mut Bursts) {
        self.flare.1 = (self.flare.1 + dt).min(FLARE);
        let (from, way) = (s.pose.pos(core3d::rig::Bone::Pelvis), s.velocity.with_y(0.0));
        let (dir, speed) = (way.normalize_or_zero(), way.length());
        for (i, b) in self.beacons.iter().enumerate().take(32) {
            let at = b.truncate();
            let d = (at - from).with_y(0.0);
            let along = d.dot(dir);
            // A second before the beacon itself: it is still in the frame and already close.
            if self.lit >> i & 1 == 1 || !(-4.0..speed.max(6.0)).contains(&along) || d.length_squared() - along * along > 30.0 * 30.0 {
                continue;
            }
            self.lit |= 1 << i;
            self.flare = (i, 0.0);
            let slot = self.glows.iter().position(Option::is_none).unwrap_or(0);
            self.glows[slot] = Some((at + Vec3::Y * 0.5, 0.0));
            let e = Puff { ring: true, throw: 1.6, wild: 1.0, lift: (1.6, 4.2), size: (0.003, 0.008), life: (0.7, 1.7), mass: 1.0, kind: SPARK, ..CRUMBS };
            out.push(false, 140.0, e.at(at, at, 0.18, self.rng.next_u32()));
        }
    }
    /// A beacon corrected for its flare: `w` is the size of the flame.
    pub fn fire(&self, i: usize) -> Vec4 {
        let (b, (n, t)) = (self.beacons[i], self.flare);
        let k = if n == i { smooth(t / 0.18) * (1.0 - smooth((t - 0.35) / (FLARE - 0.35))) } else { 0.0 };
        b.truncate().extend(b.w * (1.0 + 1.3 * k))
    }
    fn lights(&mut self, dt: f32, out: &mut Bursts) {
        for g in &mut self.glows {
            if let Some((_, t)) = g {
                *t += dt;
                if *t > 0.9 {
                    *g = None;
                }
            }
        }
        if let (Some(p), true) = (self.picked, self.fresh) {
            let slot = self.glows.iter().position(Option::is_none).unwrap_or(0);
            self.glows[slot] = Some((p, 0.0));
            let e = Puff { ring: true, throw: 2.4, wild: 1.2, lift: (-0.5, 1.4), size: (0.0025, 0.0060), life: (0.5, 1.25), mass: 1.0, kind: SPARK, ..CRUMBS };
            out.push(false, 90.0, e.at(p, p, 0.05, self.rng.next_u32()));
        }
    }
    fn guns(&mut self, s: &FrameState, dt: f32, out: &mut Bursts) {
        for i in 0..self.guns.len() {
            let (p, d) = self.guns[i];
            let near = lod(p, s.camera.eye);
            if near <= 0.0 {
                continue;
            }
            let e = Puff { out: d, throw: 9.0, base: d * 4.0, wild: 0.8, lift: (-0.12, 0.12), size: (0.10, 0.22), life: (1.4, 3.2), mass: 0.50, grow: 0.95, ..SNOW };
            out.push(true, dt * 80.0 * near.max(0.5), e.at(p, p, 0.20, self.rng.next_u32()));
            let g = Puff { out: d, throw: 11.0, base: d * 4.0, wild: 1.2, lift: (-0.15, 0.2), size: (0.0009, 0.004), life: (1.0, 2.2), ..CRUMBS };
            out.push(false, dt * 900.0 * near, g.at(p, p, 0.25, self.rng.next_u32()));
        }
    }

    // ---- salvos ----
    fn salvo(&mut self, dt: f32) {
        match (self.fireworks, self.fresh) {
            (Some((at, t)), true) => self.show = Some((at, t, t)),
            // There are no new rockets, but those already launched burn out.
            _ => {
                if let Some((_, t, _)) = &mut self.show {
                    *t += dt;
                }
            }
        }
        self.shells.clear();
        let Some((at, now, until)) = self.show else { return };
        if now > until + 5.0 {
            self.show = None;
            return;
        }
        let last = (until / SHOT_EVERY) as u32;
        for i in last.saturating_sub(MAX_SHELLS as u32 - 1)..=last {
            let mut r = Rng(0x9e37 ^ i.wrapping_mul(0x2f0b_1a35));
            let _ = (r.f(), r.f());
            let start = i as f32 * SHOT_EVERY + r.f() * 0.3;
            let flight = r.range(0.95, 1.25);
            let kind = [0u32, 1, 3, 2, 4, 0, 5, 2][(r.next_u32() >> 9) as usize % 8];
            let life = if kind == 2 { 3.1 } else { r.range(1.7, 2.1) };
            let age = now - start;
            if start > until || age < 0.0 || age - flight > life * 1.25 {
                continue;
            }
            let a = r.range(0.0, std::f32::consts::TAU);
            let from = at + Vec3::new(a.cos(), 0.0, a.sin()) * r.range(3.0, 13.0);
            let to = from + Vec3::new(r.range(-20.0, 20.0), r.range(30.0, 54.0), r.range(-14.0, 14.0));
            const PALETTE: [Vec3; 6] = [Vec3::new(1.0, 0.58, 0.20), Vec3::new(1.0, 0.20, 0.12), Vec3::new(0.22, 1.0, 0.42), Vec3::new(0.25, 0.50, 1.0), Vec3::new(1.0, 0.28, 0.55), Vec3::new(0.85, 0.80, 0.65)];
            let pick = (r.next_u32() >> 9) as usize;
            self.shells.push(Shell {
                pos: to.extend(age),
                from: from.extend(flight),
                a: PALETTE[pick % 6].extend(kind as f32),
                b: PALETTE[(pick / 6 % 5 + pick + 1) % 6].extend((i * 97 + 13) as f32),
                k: Vec4::new(r.range(10.0, 17.0) * if kind == 2 { 1.1 } else { 1.0 }, life, 0.0, 0.0),
            });
        }
    }
    /// The light of a salvo on the snow: colour with brightness (1 = one close burst at its peak).
    pub fn flash(&self) -> Vec3 {
        self.shells.iter().map(|s| {
            let t = s.pos.w - s.from.w;
            if t < 0.0 { Vec3::ZERO } else { s.a.truncate().lerp(Vec3::new(1.0, 0.9, 0.75), (-t * 8.0).exp()) * ((-t * 3.2).exp() * smooth(t / 0.04)) }
        }).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salvo_never_overflows_and_burns_out() {
        let mut e = Events::new(Vec2::ZERO, 1.0);
        let dt = 1.0 / 60.0;
        let mut peak = 0;
        for i in 0..(16.0 / dt) as u32 {
            let a = Actors { fireworks: Some((Vec3::ZERO, i as f32 * dt)), ..Default::default() };
            e.set(&a);
            e.salvo(dt);
            e.fresh = false;
            peak = peak.max(e.shells.len());
            assert!(e.flash().is_finite());
        }
        assert!((4..=MAX_SHELLS).contains(&peak), "in the air {peak}");
        e.set(&Actors::default());
        for _ in 0..(5.2 / dt) as u32 {
            e.salvo(dt);
        }
        assert!(e.shells.is_empty() && e.show.is_none());
    }

    #[test]
    fn one_shot_events_fire_once_per_description() {
        // The renderer may compute two frames from one description: the pick-up sparks must not double.
        let mut e = Events::new(Vec2::ZERO, 1.0);
        e.set(&Actors { light_picked: Some(Vec3::ONE), ..Default::default() });
        let mut b = Bursts::new();
        e.lights(0.01, &mut b);
        e.fresh = false;
        e.lights(0.01, &mut b);
        assert_eq!(b.n, 1);
    }
}
