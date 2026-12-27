//! The game thread: turns `FrameState`, `Actors` and `World` into `Controls` and events.
use crate::cast::{Cast, Head};
use crate::dsp::{Rng, step};
use crate::link::*;
use core3d::actors::Actors;
use core3d::frame::FrameState;
use core3d::level::{LevelData, LevelId, StageProp};
use core3d::ride::{Ride, Weather};
use core3d::rig::Bone;
use core3d::scene::{Collider, PropKind, World};
use glam::{Vec2, Vec3};

const CELL: f32 = 12.0;
const LIMBS: [Bone; 4] = [Bone::HandF, Bone::HandB, Bone::Chest, Bone::ShinF];

/// Forest density and the nearest trees by cells: only nine cells are looked at per frame.
struct Forest {
    origin: Vec2,
    w: usize,
    h: usize,
    start: Vec<u32>,
    pos: Vec<Vec2>,
    density: Vec<f32>,
}
impl Forest {
    fn new(world: &World) -> Self {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for t in &world.trees {
            let p = Vec2::new(t.pos.x, t.pos.z);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        if world.trees.is_empty() || !(hi - lo).is_finite() {
            return Self { origin: Vec2::ZERO, w: 0, h: 0, start: vec![0], pos: vec![], density: vec![] };
        }
        let (w, h) = (((hi.x - lo.x) / CELL) as usize + 1, ((hi.y - lo.y) / CELL) as usize + 1);
        let cell = |p: Vec2| ((p.y - lo.y) / CELL) as usize * w + ((p.x - lo.x) / CELL) as usize;
        let mut start = vec![0u32; w * h + 1];
        for t in &world.trees {
            start[cell(Vec2::new(t.pos.x, t.pos.z)) + 1] += 1;
        }
        // Full density: a tree per 200 m², as many as there are around the clearing; beyond that the forest
        // gets no duller.
        let mut density: Vec<f32> = start[1..].iter().map(|n| *n as f32 * 200.0 / (CELL * CELL)).collect();
        for _ in 0..2 {
            let d = density.clone();
            for j in 0..h {
                for i in 0..w {
                    let (mut s, mut n) = (0.0, 0.0);
                    for y in j.saturating_sub(1)..(j + 2).min(h) {
                        for x in i.saturating_sub(1)..(i + 2).min(w) {
                            s += d[y * w + x];
                            n += 1.0;
                        }
                    }
                    density[j * w + i] = s / n;
                }
            }
        }
        for i in 0..w * h {
            start[i + 1] += start[i];
        }
        let mut at = start.clone();
        let mut pos = vec![Vec2::ZERO; world.trees.len()];
        for t in &world.trees {
            let p = Vec2::new(t.pos.x, t.pos.z);
            let c = cell(p);
            pos[at[c] as usize] = p;
            at[c] += 1;
        }
        Self { origin: lo, w, h, start, pos, density }
    }
    fn density(&self, p: Vec2) -> f32 {
        let q = (p - self.origin) / CELL - 0.5;
        let (i, j) = (q.x.floor(), q.y.floor());
        let at = |x: f32, y: f32| {
            if x < 0.0 || y < 0.0 || x >= self.w as f32 || y >= self.h as f32 { 0.0 } else { self.density[y as usize * self.w + x as usize] }
        };
        let (u, v) = (q.x - i, q.y - j);
        let a = at(i, j) * (1.0 - u) + at(i + 1.0, j) * u;
        let b = at(i, j + 1.0) * (1.0 - u) + at(i + 1.0, j + 1.0) * u;
        step(0.08, 1.15, a * (1.0 - v) + b * v)
    }
    fn around(&self, p: Vec2, mut f: impl FnMut(Vec2)) {
        let q = (p - self.origin) / CELL;
        if self.w == 0 || !q.is_finite() {
            return;
        }
        let (ci, cj) = (q.x.floor() as i64, q.y.floor() as i64);
        for j in (cj - 1).max(0)..(cj + 2).min(self.h as i64) {
            for i in (ci - 1).max(0)..(ci + 2).min(self.w as i64) {
                let c = j as usize * self.w + i as usize;
                for t in &self.pos[self.start[c] as usize..self.start[c + 1] as usize] {
                    f(*t);
                }
            }
        }
    }
}

struct Kind {
    /// Points in the world this sound is heard from.
    points: Vec<Vec3>,
    /// The distance at which the loudness is full and where the sound is no longer heard.
    near: f32,
    far: f32,
    slots: std::ops::Range<usize>,
}

pub struct Tracker {
    /// What kind of run it is: weather and the aurora will get their sound from here.
    pub ride: Ride,
    forest: Forest,
    kinds: Vec<Kind>,
    village: (Vec3, f32),
    chosen: [usize; SOURCES],
    prev_limbs: [Vec3; 4],
    prev_lantern: (Vec3, Vec3),
    prev_tumble: bool,
    grounded: bool,
    airtime: f32,
    since_hit: f32,
    since_crash: f32,
    since_tinkle: f32,
    tinkle_gap: f32,
    first: bool,
    rng: Rng,
    pub cast: Cast,
    pub ctl: Controls,
}

/// Everything that comes from the game is checked here: neither NaN nor infinity gets into the audio
/// thread.
pub fn ok(x: f32, lo: f32, hi: f32) -> f32 {
    if x.is_finite() { x.clamp(lo, hi) } else { lo.max(0.0).min(hi) }
}

impl Tracker {
    /// There is no `level` in Free Ride and before a level is chosen.
    pub fn new(world: &World, level: Option<&LevelData>) -> Self {
        let props = |f: &dyn Fn(PropKind) -> bool, up: f32| -> Vec<Vec3> { world.props.iter().filter(|p| f(p.kind)).map(|p| p.pos + Vec3::Y * up).collect() };
        let cabins = props(&|k| matches!(k, PropKind::CabinSmall | PropKind::CabinLarge), 1.5);
        let centre = if cabins.is_empty() { world.finish } else { cabins.iter().sum::<Vec3>() / cabins.len() as f32 };
        let spread = cabins.iter().map(|c| c.distance(centre)).fold(60.0, f32::max);
        let mut chapel = props(&|k| k == PropKind::Chapel, 9.0);
        if chapel.is_empty() && !cabins.is_empty() {
            chapel.push(centre + Vec3::new(40.0, 10.0, 60.0));
        }
        // Voices are heard in the middle of the street and in the square by the fire.
        let hum = if cabins.is_empty() { vec![] } else { vec![centre, world.finish + Vec3::new(18.0, 2.0, 22.0)] };
        let stage = |kind: StageProp, up: f32| -> Vec<Vec3> { level.map_or(vec![], |l| l.stage.iter().filter(|s| s.kind == kind).map(|s| s.pos + Vec3::Y * up).collect()) };
        let mut fires = props(&|k| k == PropKind::FirePit, 0.4);
        // The beacon of a checkpoint is a fire too.
        fires.extend(stage(StageProp::Beacon, 1.2));
        let k = |points, near, far, slots| Kind { points, near, far, slots };
        let kinds = vec![
            k(fires, 7.0, 110.0, FIRE..FIRE + 1),
            k(cabins, 7.0, 60.0, HEARTH..HEARTH + 1),
            k(chapel, 90.0, 1600.0, CHAPEL..CHAPEL + 1),
            k(props(&|k| k == PropKind::LampPost, 2.7), 4.0, 38.0, LAMP_A..LAMP_B + 1),
            k(props(&|k| k == PropKind::LiftPylon, 8.0), 9.0, 130.0, LIFT_A..LIFT_B + 1),
            k(hum, 40.0, 700.0, HUM..HUM + 1),
            k(props(&|k| k == PropKind::Bridge, 0.0), 6.0, 70.0, BROOK..BROOK + 1),
            k(stage(StageProp::SawmillHall, 4.0), 22.0, 420.0, SAW..SAW + 1),
            k(stage(StageProp::RopeBridge, 0.5), 6.0, 60.0, BRIDGE..BRIDGE + 1),
            k(stage(StageProp::Snowgun, 1.8), 7.0, 120.0, SNOWGUN..SNOWGUN + 1),
        ];
        Self {
            forest: Forest::new(world),
            kinds,
            village: (centre, spread),
            chosen: [usize::MAX; SOURCES],
            prev_limbs: [Vec3::ZERO; 4],
            prev_lantern: (Vec3::ZERO, Vec3::ZERO),
            prev_tumble: false,
            grounded: true,
            airtime: 0.0,
            since_hit: 9.0,
            since_crash: 9.0,
            since_tinkle: 9.0,
            tinkle_gap: 1.0,
            first: true,
            rng: Rng::new(71),
            cast: Cast::new(level),
            ride: Ride::default(),
            ctl: Controls { level: level.map_or(LevelId::Free, |l| l.id), ..Default::default() },
        }
    }

    /// Continues from the same place in the neighbouring world: the flight, the motion and the last contacts stay, and
    /// only the surroundings change.
    pub fn carry_on(&mut self, from: &Tracker) {
        self.ride = from.ride;
        self.cast.skier = from.cast.skier;
        (self.prev_limbs, self.prev_lantern, self.prev_tumble) = (from.prev_limbs, from.prev_lantern, from.prev_tumble);
        (self.grounded, self.airtime, self.first) = (from.grounded, from.airtime, from.first);
        (self.since_hit, self.since_crash, self.since_tinkle, self.tinkle_gap) = (from.since_hit, from.since_crash, from.since_tinkle, from.tinkle_gap);
        self.ctl = Controls { level: self.ctl.level, ..from.ctl };
    }

    pub fn update(&mut self, fs: &FrameState, actors: &Actors, world: &World, mut emit: impl FnMut(Event)) {
        if !(fs.dt > 0.0) || !fs.dt.is_finite() {
            return; // time stands still: keep the past state
        }
        let dt = fs.dt.clamp(1e-3, 0.1);
        let cam = &fs.camera;
        let k = &fs.contact;
        let pelvis = fs.pose.pos(Bone::Pelvis);
        let eye = cam.eye;
        if !(eye.is_finite() && pelvis.is_finite() && fs.velocity.is_finite() && cam.dir.is_finite() && cam.up.is_finite() && fs.wind.is_finite()) {
            return;
        }
        let fresh = self.first || cam.cut;
        let right = cam.dir.cross(cam.up).normalize_or(-Vec3::X);
        let ahead = cam.dir.normalize_or(Vec3::Z);
        let head = Head { eye, right, ahead };
        let c = &mut self.ctl;

        c.tod = ok(fs.tod, 0.0, 1.0);
        c.speed = ok(k.speed.abs(), 0.0, 45.0);
        c.edge = ok(k.edge.abs(), 0.0, 1.4);
        c.skid = ok(k.skid.abs(), 0.0, 20.0);
        c.depth = ok(k.depth, 0.0, 1.0);
        c.load = ok(k.load, 0.0, 4.0);
        c.groomed = ok(k.groomed, 0.0, 1.0);
        c.powder = ok(k.powder, 0.0, 1.0);
        c.ice = ok(k.ice, 0.0, 1.0);
        c.ground = if k.grounded { 1.0 } else { 0.0 };
        c.tumble = if fs.tumbling { 1.0 } else { 0.0 };
        c.height = if k.grounded { 0.0 } else { ok(pelvis.y - 0.9 - world.height(pelvis.x, pelvis.z), 0.0, 60.0) };
        // Camera tilt = head tilt: it turns both the edge and the wind in the ears.
        let roll = ok(right.y, -1.0, 1.0);
        c.lean = ok(-roll * 2.5, -1.0, 1.0);
        // A snowstorm hums separately and low, so its wind does not drive up the whistle of the
        // oncoming air.
        let storm = self.ride.now(fs.storm).amount(Weather::Storm);
        c.storm = if storm > 0.0 { storm * (0.35 + 0.65 * core3d::atmosphere::gust(fs.time, false)) } else { 0.0 };
        let wind = if storm > 0.0 { fs.wind.clamp_length_max(5.0) } else { fs.wind };
        let flow = wind - fs.velocity;
        c.air = ok(flow.length(), 0.0, 60.0);
        let from = -flow.normalize_or(Vec3::ZERO);
        // In still air the wind has no side, otherwise it would hang in one ear when standing.
        c.air_side = ok((from.dot(right) * 1.4 - roll * 1.2) * step(0.5, 9.0, c.air).max(0.15), -1.0, 1.0);

        // The forest: density and the rustle of crowns rushing past.
        let here = Vec2::new(pelvis.x, pelvis.z);
        c.forest = self.forest.density(here);
        let (mut l, mut r) = (0.0f32, 0.0f32);
        let right2 = Vec2::new(right.x, right.z).normalize_or(Vec2::NEG_X);
        self.forest.around(here, |t| {
            let d = t - here;
            // The clearing is wide: a crown eight metres away should rustle, one at fifteen should
            // not.
            let g = 1.0 / (1.0 + (d.length() / 7.0).powi(4));
            let side = d.dot(right2) / d.length().max(0.5);
            l += g * (0.5 - 0.5 * side);
            r += g * (0.5 + 0.5 * side);
        });
        (c.near_l, c.near_r) = (l.min(1.0), r.min(1.0));

        let (vc, vr) = self.village;
        c.village = if self.kinds[1].points.is_empty() { step(0.62, 0.8, c.tod) } else { 1.0 - step(vr * 0.9, vr * 1.8 + 120.0, eye.distance(vc)) };

        // Sources: the nearest point for every slot; a neighbour takes a slot over only with a margin, so that the
        // sound does not dart about.
        for kind in &self.kinds {
            let mut taken = usize::MAX;
            for slot in kind.slots.clone() {
                let mut best = (f32::MAX, usize::MAX);
                for (i, p) in kind.points.iter().enumerate() {
                    let d = p.distance_squared(eye) * if self.chosen[slot] == i { 0.7 } else { 1.0 };
                    if i != taken && d < best.0 {
                        best = (d, i);
                    }
                }
                taken = best.1;
                self.chosen[slot] = best.1;
                c.src[slot] = if let Some(p) = kind.points.get(best.1) {
                    head.hear(*p, kind.near, kind.far)
                } else {
                    Source::default()
                };
            }
        }

        // The rustle of the jacket: how fast the arms and torso move relative to the pelvis.
        let mut limbs = 0.0;
        for (b, p) in LIMBS.iter().zip(&mut self.prev_limbs) {
            let q = fs.pose.pos(*b) - pelvis;
            limbs += (q - *p).length() / dt;
            *p = q;
        }
        let body = if fresh { 0.0 } else { ok(limbs / 9.0, 0.0, 1.0) };
        c.body += (body - c.body) * (dt / 0.05).min(1.0);

        // The lantern jingles from jerks. After a teleport the pendulum is still settling: that is
        // not a jerk.
        self.since_tinkle = if fresh { 0.0 } else { self.since_tinkle + dt };
        let q = fs.pose.bones[Bone::Pack as usize].inverse().transform_point3(fs.pose.bones[Bone::Lantern as usize].transform_point3(Vec3::NEG_Y * 0.25));
        let q = if q.is_finite() { q } else { Vec3::ZERO };
        let v = ((q - self.prev_lantern.0) / dt).clamp_length_max(20.0);
        let jerk = ok((v - self.prev_lantern.1).length(), 0.0, 20.0);
        self.prev_lantern = (q, if fresh { Vec3::ZERO } else { self.prev_lantern.1 + (v - self.prev_lantern.1) * (dt / 0.04).min(1.0) });
        // Calm riding swings it at 0.1–0.3 m/s, a jerk or a landing at 1–5.
        if !fresh && jerk > 0.55 && self.since_tinkle > self.tinkle_gap {
            self.since_tinkle = 0.0;
            self.tinkle_gap = self.rng.range(0.7, 2.6);
            emit(Event::Tinkle { s: (jerk / 4.0).min(1.0) });
        }

        self.since_hit += dt;
        if !fresh {
            let impact = ok(k.impact, 0.0, 25.0);
            if impact > 0.8 && self.since_hit > 0.11 {
                self.since_hit = 0.0;
                // A landing from a jump arrives at 6–7 m/s, from a cliff at 10 and more.
                emit(if fs.tumbling { Event::Bump { s: (impact / 8.0).min(1.0) } } else { Event::Land { s: (impact / 11.0).min(1.0).powf(0.9), hard: c.groomed * (1.0 - 0.7 * c.powder) } });
            }
            let crash = ok(k.crash, 0.0, 30.0);
            self.since_crash += dt;
            if crash > 1.0 && self.since_crash > 0.22 {
                self.since_crash = 0.0;
                let s = (crash / 13.0).min(1.0).powf(0.8);
                let (wood, pan) = touched(world, pelvis, right).unwrap_or((true, 0.0));
                emit(if wood { Event::Wood { s, pan } } else { Event::Land { s, hard: 0.8 } });
            }
            // A pop is heard only when the board has really gone up, not on every bump.
            let lift = fs.velocity.dot(world.normal(pelvis.x, pelvis.z));
            if self.grounded && !k.grounded && self.cast.rail.is_none() && lift.is_finite() && lift > 1.0 && self.airtime == 0.0 {
                emit(Event::Jump { s: (lift / 6.0).min(1.0) });
            }
            if fs.tumbling && !self.prev_tumble {
                emit(Event::Fall { s: ((c.speed + 0.6 * crash) / 20.0).clamp(0.25, 1.0) });
            }
        }
        self.airtime = if k.grounded { 0.0 } else { self.airtime + dt };
        self.ctl.flight = if fs.tumbling { 0.0 } else { self.airtime };
        self.cast.update(actors, &head, k.edge, dt, fresh, &mut self.ctl, &mut emit);
        self.grounded = k.grounded;
        self.prev_tumble = fs.tumbling;
        self.first = false;
    }
}

/// What was hit: (whether it is a tree, the side).
fn touched(world: &World, p: Vec3, right: Vec3) -> Option<(bool, f32)> {
    let mut best: Option<(f32, bool, Vec3)> = None;
    for c in &world.colliders {
        let (centre, reach, wood) = match *c {
            Collider::Cylinder { base, radius, height } if p.y < base.y + height + 1.5 => (base, radius, true),
            Collider::Cylinder { .. } => continue,
            Collider::Box { center, half, .. } => (center, half.x.max(half.z), true),
            Collider::Sphere { center, radius } => (center, radius, false),
        };
        let d = Vec2::new(centre.x - p.x, centre.z - p.z).length() - reach;
        if d < 2.5 && best.is_none_or(|b| d < b.0) {
            best = Some((d, wood, centre - p));
        }
    }
    best.map(|(_, wood, rel)| (wood, (rel.normalize_or_zero().dot(right) * 0.6).clamp(-0.6, 0.6)))
}
