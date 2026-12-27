//! Rewind: the last seconds of the run in full, in memory allocated once on loading.
//!
//! Twenty times a second an exact snapshot of the physics, the level events, the autopilot and the camera
//! goes into the ring. While the button is held, the screen shows a blend of two neighbouring snapshots; let
//! go, and the tape runs on to the nearest earlier snapshot, from which everything continues bit for bit. So
//! the same key presses after a rewind give the same run.
use crate::moves::Moves;
use core3d::{
    actors::{Actors, Bear, FallingTree, MovingProp},
    atmosphere::smooth,
    crew::Mate,
    frame::{BoardContact, Camera, FrameState},
    glam::Mat4,
};
use quest::{Boom, Quest};
use sim::{Autopilot, Pilot, Sim};

/// Snapshots in the ring: nine and a half seconds, about nine megabytes.
const SHOTS: usize = 190;
const EVERY: f32 = 0.05;
/// The tape goes no faster than this: the eye still recognises what happened.
const TOP: f32 = 2.4;
/// How long the world takes to get back to its normal pace after a rewind.
const EASE: f32 = 0.35;
/// The darkness around the place where the rider was moved: the same as it was then.
const DARK: f32 = 0.22;

/// Everything the rewind saves and brings back.
pub struct Parts<'a> {
    pub sim: &'a mut Sim,
    pub quest: &'a mut Quest,
    pub auto: &'a mut Autopilot,
    pub moves: &'a mut Moves,
    pub boom: &'a mut Boom,
    pub push: &'a mut f32,
    pub state: &'a mut FrameState,
}

#[derive(Clone)]
struct Shot {
    at: f32,
    /// The rider was moved before this snapshot: it cannot be blended with the previous one.
    cut: bool,
    /// It is possible to stay here. It is not while a return to the checkpoint is requested.
    firm: bool,
    state: FrameState,
    second: Option<BoardContact>,
    sim: sim::Moment,
    quest: quest::Moment,
    auto: Pilot,
    moves: Moves,
    boom: Boom,
    push: f32,
}

#[derive(Clone, Copy)]
struct Back {
    at: f32,
    speed: f32,
    /// Up to which snapshot the trail has been restored.
    drawn: usize,
    /// Which snapshot is closest to the frame shown.
    shown: usize,
}

/// What to show in this frame of the rewind.
pub struct View {
    pub state: FrameState,
    pub second: Option<BoardContact>,
    /// How many times faster than usual it goes backwards.
    pub pace: f32,
}
/// A point of the old trail, in order; the last argument: a new line starts from it.
pub type Trail<'a> = &'a mut dyn FnMut(&FrameState, Option<&BoardContact>, bool);
#[allow(clippy::large_enum_variant)]
pub enum Turn {
    /// The ordinary ride; frame time after a rewind is slightly slowed down.
    Ride(f32),
    Show(View),
}

pub struct Rewind {
    ring: Vec<Shot>,
    first: usize,
    len: usize,
    clock: f32,
    since: f32,
    jumped: bool,
    back: Option<Back>,
    ease: f32,
    /// What is alive and moving at the moment shown.
    pub actors: Actors,
}

impl Rewind {
    pub fn new(p: &Parts) -> Self {
        let shot = Shot {
            at: 0.0,
            cut: false,
            firm: true,
            state: *p.state,
            second: None,
            sim: p.sim.moment(),
            quest: p.quest.moment(),
            auto: p.auto.moment(),
            moves: p.moves.clone(),
            boom: p.boom.clone(),
            push: 0.0,
        };
        // `vec!` would copy the sample without the spare room in its lists, so each snapshot is cloned
        // separately.
        let ring = (0..SHOTS).map(|_| shot.clone()).collect();
        Self { ring, first: 0, len: 0, clock: 0.0, since: 0.0, jumped: false, back: None, ease: 1.0, actors: Actors::default() }
    }
    /// A new run: the past cannot be brought back.
    pub fn clear(&mut self) {
        (self.first, self.len, self.clock, self.since) = (0, 0, 0.0, 0.0);
        (self.jumped, self.back, self.ease) = (false, None, 1.0);
    }
    pub fn active(&self) -> bool {
        self.back.is_some()
    }
    /// How much of the past is still left, 0..1.
    pub fn stock(&self) -> f32 {
        if self.len < 2 {
            return 0.0;
        }
        let now = self.back.map_or(self.shot(self.len - 1).at, |b| b.at);
        ((now - self.shot(0).at) / ((SHOTS - 1) as f32 * EVERY)).clamp(0.0, 1.0)
    }
    /// The fade around the place where the rider was moved.
    pub fn dark(&self) -> f32 {
        let Some(b) = self.back else { return 0.0 };
        (1..self.len).filter(|&i| self.shot(i).cut).map(|i| 1.0 - (self.shot(i).at - b.at).abs() / DARK).fold(0.0, f32::max)
    }
    fn shot(&self, i: usize) -> &Shot {
        &self.ring[(self.first + i) % SHOTS]
    }

    /// Call it after every step. A snapshot is taken when its time has come or the rider has just been moved.
    pub fn record(&mut self, p: &Parts, second: Option<BoardContact>, dt: f32) {
        self.clock += dt;
        self.since += dt;
        self.jumped |= p.state.camera.cut;
        if self.since > EVERY - 1e-3 || self.jumped || self.len == 0 {
            self.push(p, second);
        }
    }
    fn push(&mut self, p: &Parts, second: Option<BoardContact>) {
        let i = (self.first + self.len) % SHOTS;
        if self.len == SHOTS {
            self.first = (self.first + 1) % SHOTS;
        } else {
            self.len += 1;
        }
        let s = &mut self.ring[i];
        (s.at, s.cut, s.firm) = (self.clock, self.jumped, !p.quest.returning());
        (s.state, s.second, s.push) = (*p.state, second, *p.push);
        p.sim.save(&mut s.sim);
        p.quest.save(&mut s.quest);
        p.auto.save(&mut s.auto);
        s.moves.clone_from(p.moves);
        s.boom.clone_from(p.boom);
        (self.since, self.jumped) = (0.0, false);
    }

    /// The start of a frame. While the button is held, the tape goes backwards. Once released, the state goes
    /// back into `p`, and this very frame already rides. `trail` receives pairs of neighbouring snapshots
    /// between which the old trail has to be drawn again.
    pub fn turn(&mut self, held: bool, p: &mut Parts, second: Option<BoardContact>, dt: f32, trail: Trail) -> Turn {
        if self.back.is_none() {
            if !held || self.len < 2 || dt <= 0.0 {
                return Turn::Ride(self.flow(dt));
            }
            // The tape starts exactly from what is on the screen now.
            if self.since > 0.0 {
                self.push(p, second);
            }
            self.back = Some(Back { at: self.clock, speed: 0.7, drawn: self.len, shown: self.len - 1 });
        }
        let Some(mut b) = self.back else { return Turn::Ride(dt) };
        let oldest = self.shot(0).at;
        if held {
            // The start is gentle, and near the end of the stock the tape slows down by itself.
            b.speed += (TOP - b.speed) * (1.0 - (-dt * 2.2).exp());
            b.at = (b.at - b.speed.min((b.at - oldest) * 4.0 + 0.05) * dt).max(oldest);
        } else {
            let mut i = self.under(b.at);
            while i > 0 && !self.shot(i).firm {
                i -= 1;
            }
            let to = self.shot(i).at;
            b.at -= b.speed.max(1.0) * dt;
            if b.at <= to {
                self.land(i, p, trail);
                return Turn::Ride(self.flow(dt));
            }
        }
        let i = self.under(b.at);
        let len = self.len;
        self.len = (i + 2).min(self.len);
        b.drawn = self.retrace(i, b.drawn, trail);
        let (mut v, near) = self.view(i, b, dt);
        // The tape may have skipped a move completely within a frame.
        v.state.camera.cut = (near + 1..=b.shown.min(len - 1)).any(|k| self.shot(k).cut);
        b.shown = near;
        self.back = Some(b);
        self.tail(i, trail);
        if !v.state.camera.cut {
            trail(&v.state, v.second.as_ref(), false);
        }
        Turn::Show(v)
    }
    /// The last snapshot no later than `at`.
    fn under(&self, at: f32) -> usize {
        (0..self.len).rev().find(|&i| self.shot(i).at <= at).unwrap_or(0)
    }
    fn land(&mut self, i: usize, p: &mut Parts, trail: Trail) {
        let s = &self.ring[(self.first + i) % SHOTS];
        p.sim.load(&s.sim);
        p.quest.load(&s.quest);
        p.auto.load(&s.auto);
        p.moves.clone_from(&s.moves);
        p.boom.clone_from(&s.boom);
        (*p.state, *p.push) = (s.state, s.push);
        (self.clock, self.since, self.len) = (s.at, 0.0, i + 1);
        (self.back, self.ease, self.jumped) = (None, 0.0, false);
        self.tail(i, trail);
    }
    /// The trail right under the board and just behind it: the rewind erases in circles and touches it. The
    /// pen stays at snapshot `i`, so the new trail begins without a gap.
    fn tail(&self, i: usize, trail: Trail) {
        let mut j = i;
        while j > 0 && !self.shot(j).cut && self.apart(j, i) < 1.7 && i - j < 8 {
            j -= 1;
        }
        (j..=i).for_each(|k| trail(&self.shot(k).state, self.shot(k).second.as_ref(), k == j));
    }
    fn apart(&self, a: usize, b: usize) -> f32 {
        self.shot(a).state.contact.nose.distance(self.shot(b).state.contact.nose)
    }
    /// The near trail map moves with the rider and is empty behind them: the old trail is drawn again while
    /// it is still some fifteen metres away.
    fn retrace(&self, now: usize, drawn: usize, trail: Trail) -> usize {
        const AHEAD: f32 = 15.0;
        let mut j = drawn.min(now);
        while j > 0 && !self.shot(j).cut && self.apart(j, now) < AHEAD {
            j -= 1;
        }
        // No more than six per frame: the next one will catch up with the rest.
        let from = drawn.min(now);
        let j = j.max(from.saturating_sub(6));
        (j..=from).filter(|_| j < from).for_each(|k| trail(&self.shot(k).state, self.shot(k).second.as_ref(), k == j));
        j
    }

    fn view(&mut self, i: usize, b: Back, dt: f32) -> (View, usize) {
        let next = (i + 1).min(self.len - 1);
        let (x, y) = (&self.ring[(self.first + i) % SHOTS], &self.ring[(self.first + next) % SHOTS]);
        let t = if next == i { 0.0 } else { ((b.at - x.at) / (y.at - x.at).max(1e-4)).clamp(0.0, 1.0) };
        // There is no blending across a move: one place is seen up to the middle, the other after it, with
        // darkness between them.
        let t = if y.cut && next != i { t.round() } else { t };
        let state = blend(&x.state, &y.state, t, dt);
        let second = x.second.zip(y.second).map(|(a, b)| contact(&a, &b, t));
        actors(x.quest.actors(), y.quest.actors(), t, &mut self.actors);
        let still = b.at <= self.ring[self.first].at + 1e-4;
        (View { state, second, pace: if still { 0.0 } else { b.speed } }, if t < 0.5 { i } else { next })
    }
    fn flow(&mut self, dt: f32) -> f32 {
        if self.ease >= 1.0 {
            return dt;
        }
        self.ease += dt / EASE;
        dt * (0.35 + 0.65 * smooth(self.ease))
    }
    /// How much memory the ring holds, bytes.
    #[cfg(test)]
    fn bytes(&self) -> usize {
        // The lists of pines lie apart: 48 places each.
        SHOTS * (size_of::<Shot>() + quest::Moment::HEAP)
    }
}

fn matrix(a: &Mat4, b: &Mat4, t: f32) -> Mat4 {
    if a == b {
        return *a;
    }
    let ((sa, ra, pa), (sb, rb, pb)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Mat4::from_scale_rotation_translation(sa.lerp(sb, t), ra.slerp(rb, t), pa.lerp(pb, t))
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Impacts and jolts make neither sound nor dust in the opposite direction.
fn contact(a: &BoardContact, b: &BoardContact, t: f32) -> BoardContact {
    let near = if t < 0.5 { a } else { b };
    BoardContact { tail: a.tail.lerp(b.tail, t), nose: a.nose.lerp(b.nose, t), speed: mix(a.speed, b.speed, t), impact: 0.0, crash: 0.0, ..*near }
}
fn blend(a: &FrameState, b: &FrameState, t: f32, dt: f32) -> FrameState {
    let near = if t < 0.5 { a } else { b };
    let (c, d) = (&a.camera, &b.camera);
    let mut out = FrameState {
        time: mix(a.time, b.time, t),
        dt,
        tod: mix(a.tod, b.tod, t),
        camera: Camera { eye: c.eye.lerp(d.eye, t), dir: c.dir.lerp(d.dir, t).normalize_or(c.dir), up: c.up.lerp(d.up, t).normalize_or(c.up), fov_y: mix(c.fov_y, d.fov_y, t), cut: false },
        velocity: a.velocity.lerp(b.velocity, t),
        contact: contact(&a.contact, &b.contact, t),
        wind: a.wind.lerp(b.wind, t),
        storm: mix(a.storm, b.storm, t),
        ..*near
    };
    for ((o, x), y) in out.pose.bones.iter_mut().zip(&a.pose.bones).zip(&b.pose.bones) {
        *o = matrix(x, y, t);
    }
    out
}
fn actors(a: &Actors, b: &Actors, t: f32, out: &mut Actors) {
    let near = if t < 0.5 { a } else { b };
    out.bear = match (&a.bear, &b.bear) {
        (Some(x), Some(y)) if x.pos.distance(y.pos) < 4.0 => {
            Some(Bear { bones: std::array::from_fn(|i| matrix(&x.bones[i], &y.bones[i], t)), pos: x.pos.lerp(y.pos, t), gap: mix(x.gap, y.gap, t), threat: mix(x.threat, y.threat, t), steps: 0, roar: false, ..*x })
        }
        _ => near.bear.map(|b| Bear { steps: 0, roar: false, ..b }),
    };
    out.trees.clear();
    for (x, y) in a.trees.iter().zip(b.trees.iter()) {
        out.trees.push(FallingTree { transform: matrix(&x.transform, &y.transform, t), impact: 0.0, crack: false, ..*x });
    }
    out.avalanche = match (a.avalanche, b.avalanche) {
        (Some(x), Some(y)) if x.front.distance(y.front) < 8.0 => {
            let mut v = x;
            (v.front, v.dir) = (x.front.lerp(y.front, t), x.dir.lerp(y.dir, t).normalize_or(x.dir));
            (v.half_width, v.height, v.gap, v.threat) = (mix(x.half_width, y.half_width, t), mix(x.height, y.height, t), mix(x.gap, y.gap, t), mix(x.threat, y.threat, t));
            Some(v)
        }
        _ => near.avalanche,
    };
    out.moving.clear();
    let mut other = b.moving.iter();
    for x in a.moving.iter() {
        let y = other.next().filter(|y| y.prop == x.prop && y.transform.w_axis.distance(x.transform.w_axis) < 3.0);
        out.moving.push(MovingProp { transform: y.map_or(x.transform, |y| matrix(&x.transform, &y.transform, t)), ..*x });
    }
    out.mates.clear();
    for (x, y) in a.mates.iter().zip(b.mates.iter()) {
        // Yaw and place in the weave accumulate without wrapping, so they are blended directly.
        out.mates.push(Mate { pos: x.pos.lerp(y.pos, t), up: x.up.lerp(y.up, t), yaw: mix(x.yaw, y.yaw, t), beat: mix(x.beat, y.beat, t), rest: mix(x.rest, y.rest, t), idle: mix(x.idle, y.idle, t), ..*x });
    }
    out.fireworks = match (a.fireworks, b.fireworks) {
        (Some((p, x)), Some((_, y))) => Some((p, mix(x, y, t))),
        _ => near.fireworks,
    };
    (out.lights_taken, out.light_picked) = (near.lights_taken, None);
    // The ground shakes only forwards.
    out.rumble = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{moves, paths::Paths};
    use core3d::{
        level::{Character, Level, LevelId},
        ride::Ride,
        rig::Bone,
    };
    use quest::Order;
    use sim::Input;

    const DT: f32 = 1.0 / 60.0;
    type Put = Option<(core3d::glam::Vec3, core3d::glam::Vec3)>;

    /// The game without a graphics card: the same order of a step as in `Game::step`.
    struct Run {
        level: Level,
        sim: Sim,
        quest: Quest,
        auto: Autopilot,
        moves: Moves,
        boom: Boom,
        push: f32,
        state: FrameState,
        tape: Rewind,
        /// The key presses and the fingerprint of every frame.
        log: Vec<(Input, u64, Put)>,
        /// Where the test itself will move the rider before the next step.
        put: Put,
        swap: Option<(f32, f32)>,
    }
    fn print(s: &FrameState, q: &Quest) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        let a = q.actors();
        format!("{:?} {:?} {:?} {:?} {:?} {:?} {} {:?}", s, a.bear, a.avalanche, a.trees, a.moving, a.mates, a.lights_taken, q.tally()).hash(&mut h);
        h.finish()
    }
    impl Run {
        fn new(id: LevelId, hero: Character) -> Self {
            let mut level = world::load_level(&Paths::find().cache(), id);
            (level.world.far, level.world.far_sun_horizon) = Default::default();
            let mut sim = Sim::with(&level.world, hero);
            sim.set_level(&level.data);
            let (mut auto, mut quest) = (Autopilot::new(&level.world), Quest::with(&level, &Ride::new(id, hero)));
            let mut state = sim.update(&level.world, &Input::default(), DT);
            let (mut moves, mut boom, mut push) = (Moves::default(), Boom::default(), 0.0);
            let tape = Rewind::new(&Parts { sim: &mut sim, quest: &mut quest, auto: &mut auto, moves: &mut moves, boom: &mut boom, push: &mut push, state: &mut state });
            Self { level, sim, quest, auto, moves, boom, push, state, tape, log: vec![], put: None, swap: None }
        }
        fn step(&mut self, input: Input) {
            let w = &self.level.world;
            let put = self.put.take();
            if let Some((p, dir)) = put {
                self.sim.place_at(w, p, dir, 12.0);
            }
            self.sim.set_actors(self.quest.actors());
            let mut s = self.sim.update(w, &input, DT);
            let (at, grind) = (self.sim.progress(w), moves::grind(&self.sim));
            let (facts, _) = self.moves.update(&self.sim, grind.as_ref(), at, DT);
            self.quest.update(&self.level, &s, &facts, DT);
            s.camera = self.boom.lift(s.camera, s.pose.pos(Bone::Pelvis), &self.quest.actors().trees, DT);
            self.state = s;
            let second = self.sim.ski_contact(&s);
            self.tape.record(&Parts { sim: &mut self.sim, quest: &mut self.quest, auto: &mut self.auto, moves: &mut self.moves, boom: &mut self.boom, push: &mut self.push, state: &mut self.state }, second, DT);
            self.log.push((input, print(&s, &self.quest), put));
            while let Some(o) = self.quest.take_order() {
                if let Order::ReturnTo(c, _) = o {
                    self.swap = Some((0.18, c.progress));
                }
            }
            if let Some((left, to)) = &mut self.swap {
                *left -= DT;
                if *left <= 0.0 {
                    self.sim.teleport(&self.level.world, *to, 5.0);
                    self.moves.reset();
                    self.swap = None;
                }
            }
        }
        fn drive(&mut self) -> Input {
            self.auto.watch(&self.level.world, self.quest.actors());
            self.auto.input(&self.level.world, &self.state)
        }
        /// The autopilot until an event. Returns whether it happened.
        fn until(&mut self, secs: f32, mut done: impl FnMut(&Self) -> bool) -> bool {
            for _ in 0..(secs / DT) as u32 {
                let i = self.drive();
                self.step(i);
                if done(self) {
                    return true;
                }
            }
            false
        }
        /// A frame with the button held or released. true if the tape is still going.
        fn turn(&mut self, held: bool) -> bool {
            let second = self.sim.ski_contact(&self.state);
            let mut p = Parts { sim: &mut self.sim, quest: &mut self.quest, auto: &mut self.auto, moves: &mut self.moves, boom: &mut self.boom, push: &mut self.push, state: &mut self.state };
            match self.tape.turn(held, &mut p, second, DT, &mut |_, _, _| {}) {
                Turn::Ride(_) => false,
                Turn::Show(v) => {
                    self.state = v.state;
                    true
                }
            }
        }
        /// Hold the button for `secs`, let go, repeat the same key presses and compare every frame. Returns
        /// how much was rewound, s.
        fn check(&mut self, name: &str, secs: f32) -> f32 {
            let before = self.log.len();
            let mut last = self.state;
            for _ in 0..(secs / DT) as u32 {
                assert!(self.turn(true));
                let (a, b) = (last.pose.pos(Bone::Pelvis), self.state.pose.pos(Bone::Pelvis));
                assert!(self.state.camera.cut || a.distance(b) < 2.6, "{name}: jolt {}", a.distance(b));
                last = self.state;
            }
            let mut n = 0;
            while self.turn(false) {
                n += 1;
                assert!(n < 40, "{name}: the tape did not stop");
            }
            // The fingerprint of the snapshot is in the log: it leads to the frame that was returned to.
            let here = print(&self.state, &self.quest);
            let at = self.log.iter().rposition(|l| l.1 == here).unwrap_or_else(|| panic!("{name}: there was no such frame"));
            let again: Vec<_> = self.log.drain(at + 1..).collect();
            assert_eq!(at + 1 + again.len(), before);
            self.swap = None;
            for (i, (input, was, put)) in again.iter().enumerate() {
                self.put = *put;
                self.step(*input);
                assert_eq!(self.log.last().unwrap().1, *was, "{name}: diverged {i} frames after the return");
            }
            again.len() as f32 * DT
        }
    }

    fn whole(id: LevelId, hero: Character, wanted: &[&str]) {
        let mut r = Run::new(id, hero);
        let mut seen: Vec<&str> = vec![];
        let (mut spins, mut t) = (0.0f32, 0);
        while !r.sim.finished() && t < 60 * 300 {
            t += 1;
            let mut i = r.drive();
            // One deliberate fall: full speed into the forest.
            if t > 1200 && !seen.contains(&"fall") && wanted.contains(&"fall") {
                i = Input { steer: 1.0, pitch: 1.0, ..Input::default() };
            }
            // The autopilot goes around rails: we put it right in front of one.
            if t % 240 == 239 && !seen.contains(&"rail") && wanted.contains(&"rail") {
                let rail = &r.level.data.rails[t / 240 % r.level.data.rails.len()];
                let (a, b) = (rail.points[0], rail.points[1]);
                let dir = (b - a).normalize();
                r.put = Some((a - dir * 2.5, dir));
            }
            // Stands and waits for the bear or the avalanche.
            let chased = r.quest.actors().bear.is_some() || r.quest.actors().avalanche.is_some_and(|a| a.gap < 60.0);
            if chased && !seen.contains(&"caught") && wanted.contains(&"caught") {
                i = Input { pitch: -1.0, ..Input::default() };
            }
            r.step(i);
            spins = spins.max(r.sim.air_time());
            let a = r.quest.actors();
            let now = [
                ("jump", r.sim.air_time() > 0.6),
                ("rail", moves::grind(&r.sim).is_some_and(|g| g.at > 0.4)),
                ("fall", r.sim.down() && r.state.velocity.length() < 4.0),
                ("caught", r.swap.is_some()),
                ("chase", a.bear.is_some_and(|b| b.gap < 25.0) || a.avalanche.is_some_and(|v| v.gap < 45.0)),
                ("pine", a.trees.iter().any(|t| t.spin.abs() > 0.3)),
                ("checkpoint", r.quest.checkpoint(&r.level).progress > 0.0 && r.sim.progress(&r.level.world) - r.quest.checkpoint(&r.level).progress < 0.01),
                ("light", a.light_picked.is_some()),
            ];
            for (name, on) in now {
                if on && !seen.contains(&name) && t > 90 {
                    seen.push(name);
                    // A little later: the event has to end up inside what is rewound.
                    r.until(0.3, |_| false);
                    let back = r.check(name, 0.9);
                    assert!(back > 0.6, "{name}: rewound {back}");
                    let back = r.check(name, 6.0);
                    println!("{id:?} {hero:?} {name}: {back:.1} s");
                }
            }
        }
        for w in wanted {
            assert!(seen.contains(w), "{id:?}: {w} did not come up, there were {seen:?}");
        }
    }

    #[test]
    #[ignore = "builds the world"]
    fn same_keys_after_a_rewind_give_the_same_run_on_summit() {
        whole(LevelId::Summit, Character::Skier, &["jump", "fall", "checkpoint", "light"]);
    }
    #[test]
    #[ignore = "builds the world"]
    fn same_keys_after_a_rewind_give_the_same_run_from_the_bear() {
        whole(LevelId::BearForest, Character::Snowboarder, &["jump", "caught", "chase", "pine", "checkpoint"]);
    }
    #[test]
    #[ignore = "builds the world"]
    fn same_keys_after_a_rewind_give_the_same_run_from_the_avalanche() {
        whole(LevelId::Avalanche, Character::Snowboarder, &["jump", "caught", "chase", "checkpoint"]);
    }
    #[test]
    #[ignore = "builds the world"]
    fn same_keys_after_a_rewind_give_the_same_run_by_torchlight() {
        whole(LevelId::Torchlight, Character::Skier, &["checkpoint"]);
    }
    #[test]
    #[ignore = "builds the world"]
    fn same_keys_after_a_rewind_give_the_same_run_on_rails() {
        whole(LevelId::Sawmill, Character::Snowboarder, &["rail", "checkpoint"]);
    }

    /// The fall, the light and the goal come back, ride time does not; the stock ends gently; memory does not
    /// grow.
    #[test]
    #[ignore = "builds the world"]
    fn rewind_gives_back_a_clean_run_and_never_allocates() {
        let mut r = Run::new(LevelId::Summit, Character::Snowboarder);
        assert!(r.tape.bytes() <= 10 << 20, "the ring is {} bytes", r.tape.bytes());
        assert!(!r.turn(true), "there is nothing to rewind at the very beginning");
        r.until(20.0, |_| false);
        let clean = r.quest.tally().falls;
        for _ in 0..600 {
            r.step(Input { steer: 1.0, pitch: 1.0, ..Input::default() });
            if r.sim.down() {
                break;
            }
        }
        assert!(r.quest.tally().falls > clean, "did not fall");
        let time = r.quest.time();
        let (mut stock, mut slow) = (r.tape.stock(), false);
        assert!(stock > 0.98);
        for _ in 0..600 {
            r.turn(true);
            assert!(r.tape.stock() <= stock);
            slow |= stock > 0.0 && stock - r.tape.stock() < 0.001;
            stock = r.tape.stock();
        }
        assert!(stock < 0.01 && slow && r.tape.active(), "holds at the edge of the stock: {stock}");
        while r.turn(false) {}
        assert_eq!((r.quest.tally().falls, r.quest.time()), (clean, time), "there is no fall, time goes on");
        assert!(!r.sim.down());
        // The counter is shared with neighbouring tests, so one quiet time out of many is enough.
        let quiet = (0..40).any(|_| {
            r.until(0.6, |_| false);
            let was = crate::system::allocations();
            (0..20).for_each(|_| _ = r.turn(true));
            while r.turn(false) {}
            crate::system::allocations() == was
        });
        assert!(quiet, "the rewind allocates memory");
        println!("ring {:.1} MB, snapshot {} bytes", r.tape.bytes() as f32 / (1 << 20) as f32, size_of::<Shot>());
    }
}
