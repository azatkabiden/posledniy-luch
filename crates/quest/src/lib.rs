//! Story levels: events, chases, falling pines, lights, checkpoints, goals and progress.
//!
//! The crate draws nothing and makes no sound: the outcome of a frame is in `Actors`, and requests to the
//! game are in the queue of `Order`. Inside there is a fixed step of 120 Hz, and outside a frame is blended
//! between the last two steps, so what happens does not depend on the frame rate. `update` allocates no
//! memory.
mod avalanche;
mod bear;
mod chase;
mod crew;
#[doc(hidden)]
pub mod gait;
mod ground;
pub mod journal;
mod lane;
mod math;
mod moving;
mod pines;
mod progress;
mod tape;
mod view;

pub use progress::{Best, Progress, Record};
pub use journal::{Entry, Page};
pub use tape::Moment;
pub use view::Boom;

use avalanche::{Slab, Slide};
use bear::Bear;
use chase::Prey;
use crew::{Crew, Pack};
use core3d::actors::{Actors, List, MAX_FALLING};
use core3d::frame::FrameState;
use core3d::glam::Vec3;
use core3d::level::{Character, Checkpoint, EventKind, Goal, Level, LevelId, Phrase};
use core3d::ride::{Mode, ModeInfo, Ride};
use core3d::rig::Bone;
use ground::{Field, Route};
use lane::Lanes;
use math::*;
use moving::Moving;
use pines::Pines;

/// The step of events and chases.
pub const STEP: f32 = 1.0 / 120.0;
const MAX_FRAME: f32 = 0.1;
/// The radius within which a light jumps into your hands by itself: on the snow and in flight.
const PICK: f32 = 1.6;
const PICK_AIR: f32 = 2.2;
/// A flight shorter than this is a bump, not a jump.
const REAL_AIR: f32 = 0.3;
/// The bear climbs out this many seconds before the den.
const WAKE: f32 = 5.2;
/// A return is not awaited longer than this: the game may have put the rider back without a camera cut.
const PATIENCE: f32 = 8.0;
const SHOW: f32 = 16.0;

/// What the rider did in the frame. The app fills it in from `sim`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RideFacts {
    /// Completed in this frame with a clean landing: flips, barrel rolls, full spins.
    pub flips: u8,
    pub barrels: u8,
    pub spins: u8,
    /// Metres along rails in this frame.
    pub grind: f32,
    /// Time of the current flight, s; 0 on the snow (`Sim::air_time`).
    pub air: f32,
    /// Has fallen and is not back on the board yet (`Sim::down`).
    pub down: bool,
    /// How many tricks in a row the landing of this frame linked.
    pub combo: u8,
    /// Share of the route 0..1 (`Sim::progress`).
    pub progress: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caught {
    Bear,
    Avalanche,
    /// Pinned by a trunk, there is no getting out alone.
    Tree,
    /// Rode off the mountain or fell somewhere there is no riding out of.
    Off,
}

#[derive(Clone, Copy, Debug)]
pub enum Order {
    /// Fade to dark and return the rider here. Once `sim` has moved them (`camera.cut`), the chase starts
    /// again with a head start.
    ReturnTo(Checkpoint, Caught),
    Finished(Report),
    Hint(Phrase),
    CheckpointReached(u8),
    /// Half of a long goal, once per run.
    GoalHalf(Aim),
    /// The last step is left: one light, one trick, a tenth of the metres or seconds.
    GoalLast(Aim),
    GoalDone(Goal),
    /// Fell.
    Fell,
    /// A place or an encounter from the journal. It comes once per run; whether it was known before is up to
    /// `Progress`.
    Met(&'static Entry),
}

/// The progress of one goal: `have` out of `of`. For time and the chase these are the current value and the
/// limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub goal: Goal,
    pub have: f32,
    pub of: f32,
    pub done: bool,
}
impl Aim {
    /// It adds up along the way. The rest is decided only at the finish.
    pub fn grows(&self) -> bool {
        !matches!(self.goal, Goal::Clean | Goal::Time(_) | Goal::Lead(_))
    }
    /// (half, the last step).
    fn marks(&self) -> (bool, bool) {
        let counted = matches!(self.goal, Goal::Lights(_) | Goal::Flips(_) | Goal::Spins(_));
        let last = if counted { self.of >= 2.0 && self.have >= self.of - 1.0 } else { self.have >= self.of * 0.9 };
        // Half of two is already the last step.
        (self.of >= 4.0 && self.have * 2.0 >= self.of, last)
    }
}

pub const MAX_GOALS: usize = 8;
/// The bit of the day's goal in `Quest::done`: right after the level's goals.
fn today(level: &Level) -> usize {
    level.data.goals.len().min(MAX_GOALS - 1)
}
#[derive(Clone, Copy, Debug)]
pub struct Report {
    pub level: LevelId,
    pub character: Character,
    pub mode: Mode,
    pub time: f32,
    pub lights: u8,
    pub lights_total: u8,
    pub goals: List<Aim, MAX_GOALS>,
    /// The goal of the run of the day. Only this one is mentioned, but the level's goals are counted as
    /// always.
    pub today: Option<Aim>,
    pub falls: u16,
    /// How many times the rider was returned to a checkpoint.
    pub returns: u16,
    /// The longest flight, s, the longest slide, m, and the most tricks in a row.
    pub air: f32,
    pub rail: f32,
    pub combo: u8,
    /// The best time including this run. `Progress::record` fills in this and the two fields below.
    pub best_time: Option<f32>,
    /// How much longer this run is than the previous best, s; below zero if faster.
    pub pace: Option<f32>,
    pub fresh: Fresh,
}
/// What is better in this run than before.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fresh {
    pub time: bool,
    pub air: bool,
    pub rail: bool,
    pub combo: bool,
}

/// How much has been gathered towards the goals during the run.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub lights: u8,
    pub flips: u16,
    pub spins: u16,
    pub grind: f32,
    pub air: f32,
    pub falls: u16,
    pub returns: u16,
    /// The closest distance of the chase, m; `None` while nobody has given chase.
    pub lead: Option<f32>,
    /// The longest clean flight, s, the longest slide, m, and the current slide.
    pub longest_air: f32,
    pub longest_rail: f32,
    pub slide: f32,
    pub combo: u8,
}

/// What was ridden on the previous sections of the long way down. The next section starts from this tally,
/// and the save holds it too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carry {
    pub time: f32,
    pub lights: u8,
    /// How many lights there were on those sections in all.
    pub lights_total: u8,
    pub falls: u16,
    pub returns: u16,
    pub air: f32,
    pub rail: f32,
    pub combo: u8,
}

/// Where the rider is at the start and at the end of a frame: the steps inside the frame go along the segment
/// between them.
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    pos: Vec3,
    body: Vec3,
    vel: Vec3,
    progress: f32,
}

/// A queue of requests without memory allocations.
struct Orders {
    items: [Option<Order>; 16],
    head: usize,
    len: usize,
}
impl Orders {
    fn push(&mut self, o: Order) {
        if self.len < self.items.len() {
            let n = self.items.len();
            self.items[(self.head + self.len) % n] = Some(o);
            self.len += 1;
        }
    }
    fn pop(&mut self) -> Option<Order> {
        if self.len == 0 {
            return None;
        }
        let o = self.items[self.head].take();
        self.head = (self.head + 1) % self.items.len();
        self.len -= 1;
        o
    }
}

type Flash = [(bool, f32, Vec3); MAX_FALLING];

pub struct Quest {
    character: Character,
    today: Option<Goal>,
    /// What this mode has: a chase, goals, captions.
    rules: &'static ModeInfo,
    /// The long way down, and whether another section lies beyond the gate. It has no chase: the bear and the
    /// avalanche hurry you, and this ride is about moving and watching the sun go down. The snowcats, the
    /// sleigh and the fireworks live their own lives and stay.
    trip: Option<LevelId>,
    onward: bool,
    chase: bool,
    before: Carry,
    route: Route,
    field: Field,
    lanes: Lanes,
    actors: Actors,
    orders: Orders,

    was: Spot,
    prey: Prey,
    /// Time left over until the next step.
    rest: f32,
    steps: u64,
    /// Ride time: it runs from the first movement and stands still while the rider is being returned.
    time: f32,
    moving: bool,
    fresh: bool,

    /// The next event; everything up to `seen` has happened at least once.
    cursor: usize,
    seen: usize,
    bear: Option<Bear>,
    slide: Option<Slide>,
    /// The slab that will come down in plain view and the number of the avalanche event.
    slab: Option<(usize, f32, Slab)>,
    pines: Pines,
    things: Moving,
    /// The companions with torches: who they are and where they are now.
    crew: Crew,
    pack: Pack,
    flash: Flash,
    bear_steps: u8,
    bear_roar: bool,
    lights: [Vec3; 64],
    lights_total: u8,
    /// Collected but not shown yet: they are handed out one per frame.
    pending: u64,
    show: Option<(Vec3, f32)>,

    start: Checkpoint,
    reached: Option<u8>,
    /// A return was requested this many seconds ago.
    returning: Option<f32>,
    pinned: f32,
    lost: f32,
    finished: bool,

    tally: Tally,
    air: f32,
    was_down: bool,
    done: u8,
    /// Which halves (low byte) and last steps of goals have already been mentioned.
    told: u16,
    watch: journal::Watch,
    /// Shaking: jolts that die down, and the smoothed result.
    jolt: f32,
    rumble: f32,
}

impl Quest {
    pub fn new(level: &Level, character: Character) -> Self {
        Self::with(level, &Ride::new(level.data.id, character))
    }
    /// A run with the chosen rider and mode.
    pub fn with(level: &Level, ride: &Ride) -> Self {
        let rules = ride.mode.info();
        let chase = rules.chase && ride.trip.is_none();
        let w = &level.world;
        let route = Route::new(w);
        let mut lights = [Vec3::ZERO; 64];
        let (crew, pack) = Crew::new(w, &route, level.data.id.info().mates as usize);
        let field = Field::new(level);
        let pines = Pines::new(level, &route);
        let lanes = Lanes::new(level, &route, &field, &pines.crossings());
        let slab = level.data.events.iter().enumerate().find_map(|(i, e)| match e.kind {
            EventKind::AvalancheStart { gap } if chase => Slab::find(w, &route, route.meters(e.at)).map(|p| (i, gap, p)),
            _ => None,
        });
        let n = level.data.lights.len().min(64);
        lights[..n].copy_from_slice(&level.data.lights[..n]);
        let mut out = Self {
            character: ride.hero,
            today: ride.goal.filter(|_| rules.goals),
            rules,
            trip: ride.trip,
            onward: ride.onward().is_some(),
            chase,
            before: Carry::default(),
            field,
            lanes,
            pines,
            route,
            actors: Actors::default(),
            orders: Orders { items: [None; 16], head: 0, len: 0 },
            was: Spot { pos: w.spawn, body: w.spawn, ..Default::default() },
            prey: Prey { pos: w.spawn, axis: heading(w.spawn_yaw), ..Default::default() },
            rest: 0.0,
            steps: 0,
            time: 0.0,
            moving: false,
            fresh: true,
            cursor: 0,
            seen: 0,
            bear: None,
            slide: None,
            slab,
            things: Moving::new(),
            crew,
            pack,
            flash: [(false, 0.0, Vec3::ZERO); MAX_FALLING],
            bear_steps: 0,
            bear_roar: false,
            lights,
            lights_total: n as u8,
            pending: 0,
            show: None,
            start: Checkpoint { pos: w.spawn, yaw: w.spawn_yaw, progress: 0.0 },
            reached: None,
            returning: None,
            pinned: 0.0,
            lost: 0.0,
            finished: false,
            tally: Tally::default(),
            air: 0.0,
            was_down: false,
            done: 0,
            told: 0,
            watch: Default::default(),
            jolt: 0.0,
            rumble: 0.0,
        };
        out.publish(level, 1.0);
        out
    }

    /// Requests to the game, in order. Take them until `None` after every `update`.
    pub fn take_order(&mut self) -> Option<Order> {
        self.orders.pop()
    }
    /// A place worth looking back at right now: the avalanche has surged for the first time and the rider is
    /// on the snow.
    pub fn glance(&self) -> Option<Vec3> {
        let v = self.actors.avalanche.as_ref()?;
        let calm = self.air <= 0.0 && !self.prey.down && self.returning.is_none();
        (calm && self.slide.as_ref().is_some_and(|a| a.looms())).then(|| v.front + Vec3::Y * v.height * 0.45)
    }
    pub fn actors(&self) -> &Actors {
        &self.actors
    }
    pub fn tally(&self) -> &Tally {
        &self.tally
    }
    /// Ride time, s.
    pub fn time(&self) -> f32 {
        self.time
    }
    /// Where the rider will be returned to if caught now.
    pub fn checkpoint(&self, level: &Level) -> Checkpoint {
        self.reached.and_then(|i| level.data.checkpoints.get(i as usize).copied()).unwrap_or(self.start)
    }
    /// Has ridden through the gate beyond which the next section starts.
    pub fn at_gate(&self, level: &Level) -> bool {
        self.onward && self.returning.is_none() && self.at_finish(level, &self.prey)
    }
    /// A gust of air in front of the avalanche, m/s: to be added to the wind of the frame.
    pub fn gust(&self) -> Vec3 {
        match (&self.slide, &self.actors.avalanche) {
            (Some(s), Some(a)) => a.dir * s.gust(&self.prey),
            _ => Vec3::ZERO,
        }
    }
    /// What the bear is up to: for logs and checks.
    #[doc(hidden)]
    pub fn mood(&self) -> String {
        self.bear.as_ref().map_or(String::new(), |b| b.mood())
    }
    /// Which paws of the bear are on the snow (bits as in `Bear::steps`).
    pub fn bear_planted(&self) -> u8 {
        self.bear.as_ref().map_or(0, |b| b.gait.planted())
    }
    /// Asking for a return oneself (the "to the checkpoint" button, being stuck).
    pub fn give_up(&mut self, level: &Level) {
        self.send_back(level, Caught::Off);
    }

    pub fn update(&mut self, level: &Level, f: &FrameState, facts: &RideFacts, dt: f32) -> &Actors {
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_FRAME) } else { 0.0 };
        let mut now = Spot { pos: f.pose.pos(Bone::Board), body: f.pose.pos(Bone::Pelvis), vel: f.velocity, progress: facts.progress };
        // NaNs and points outside any world must get neither into the chase nor into the terrain.
        let sane = |p: Vec3| p.is_finite() && p.abs().max_element() < 1e5;
        if !(sane(now.pos) && sane(now.body) && now.vel.is_finite() && now.progress.is_finite()) {
            now = self.was;
        }
        now.vel = now.vel.clamp_length_max(70.0);
        now.progress = now.progress.clamp(0.0, 1.0);

        self.flash = [(false, 0.0, Vec3::ZERO); MAX_FALLING];
        (self.bear_steps, self.bear_roar) = (0, false);
        self.actors.light_picked = None;

        if self.fresh || f.camera.cut {
            self.moved(level, &now);
        }
        self.score(facts, dt);
        self.rest += dt;
        let was = self.was;
        while self.rest >= STEP {
            self.rest -= STEP;
            let t = if dt > 0.0 { (1.0 - self.rest / dt).clamp(0.0, 1.0) } else { 1.0 };
            let r = Spot { pos: was.pos.lerp(now.pos, t), body: was.body.lerp(now.body, t), vel: was.vel.lerp(now.vel, t), progress: lerp(was.progress, now.progress, t) };
            self.step(level, &r, facts, f.camera.eye, f.camera.dir);
        }
        self.was = now;
        self.publish(level, self.rest / STEP);
        if self.moving && self.returning.is_none() {
            let chased = (self.bear.as_ref().is_some_and(|b| b.hunting()), self.slide.as_ref().is_some_and(|a| a.hunting()));
            let Self { watch, orders, actors, .. } = self;
            watch.look(level, actors, now.pos, chased, |e| orders.push(Order::Met(e)));
        }
        &self.actors
    }

    /// The rider was moved: at our request, or the physics itself put them back.
    fn moved(&mut self, level: &Level, now: &Spot) {
        self.fresh = false;
        self.was = *now;
        self.prey.pos = now.pos;
        self.prey.vel = now.vel;
        self.prey.s = self.route.meters(now.progress);
        self.prey.pace = now.vel.length();
        self.prey.along = self.prey.pace;
        self.prey.axis = self.route.dir(self.prey.s, 6.0);
        if self.returning.take().is_some() {
            self.rewind(level, now.progress);
        }
    }

    /// The world at the moment of the checkpoint: what is ahead has not happened yet; the chase starts with a
    /// head start.
    fn rewind(&mut self, level: &Level, progress: f32) {
        self.prey.down = false;
        (self.pinned, self.lost, self.jolt) = (0.0, 0.0, 0.0);
        self.cursor = level.data.events.partition_point(|e| e.at <= progress);
        self.pines.rewind(level, progress);
        self.things.clear();
        (self.bear, self.slide) = (None, None);
        let (mut bear, mut slide) = (None, None);
        for e in level.data.events[..self.cursor].iter().filter(|_| self.chase) {
            match e.kind {
                EventKind::BearStart { gap, .. } => bear = Some(gap),
                EventKind::BearStop => bear = None,
                EventKind::AvalancheStart { gap } => slide = Some(gap),
                EventKind::AvalancheStop => slide = None,
                _ => {}
            }
        }
        self.bear = bear.map(|g| Bear::behind(&level.world, &self.route, &self.lanes, g, &self.prey));
        self.slide = slide.map(|g| Slide::new(g, &self.prey, true));
    }

    fn send_back(&mut self, level: &Level, why: Caught) {
        if self.returning.is_none() && !self.finished {
            self.returning = Some(0.0);
            self.tally.returns += 1;
            if matches!(why, Caught::Bear | Caught::Avalanche) {
                self.tally.lead = Some(0.0);
            }
            self.orders.push(Order::ReturnTo(self.checkpoint(level), why));
        }
    }

    /// The tally for the frame: one-off facts must not be handed out to the steps, or they would be counted
    /// twice.
    fn score(&mut self, facts: &RideFacts, _dt: f32) {
        if self.finished {
            return;
        }
        let t = &mut self.tally;
        t.flips = t.flips.saturating_add(facts.flips as u16 + facts.barrels as u16);
        t.spins = t.spins.saturating_add(facts.spins as u16);
        if facts.grind.is_finite() {
            t.grind += facts.grind.clamp(0.0, 10.0);
            t.slide += facts.grind.clamp(0.0, 10.0);
        }
        // A slide or a flight counts as the best only if it did not end in a fall.
        if !(facts.grind > 0.0) {
            if !facts.down {
                t.longest_rail = t.longest_rail.max(t.slide);
            }
            t.slide = 0.0;
        }
        t.combo = t.combo.max(facts.combo);
        let air = if facts.air.is_finite() { facts.air.max(0.0) } else { 0.0 };
        if air > REAL_AIR {
            // A flight counts in full as soon as it is no longer a bump.
            t.air += if self.air > REAL_AIR && air >= self.air { air - self.air } else { air };
        }
        if air < self.air && self.air > REAL_AIR && !facts.down {
            t.longest_air = t.longest_air.max(self.air);
        }
        self.air = air;
        if facts.down && !self.was_down {
            t.falls += 1;
            self.orders.push(Order::Fell);
        }
        self.was_down = facts.down;
    }

    fn step(&mut self, level: &Level, r: &Spot, facts: &RideFacts, eye: Vec3, look: Vec3) {
        let dt = STEP;
        let w = &level.world;
        self.steps += 1;
        let speed = xz(r.vel).length();
        self.moving |= speed > 1.0;
        if self.moving && !self.finished && self.returning.is_none() {
            self.time += dt;
        }
        let s = self.route.meters(r.progress);
        let p = &mut self.prey;
        let along = ((s - p.s) / dt).clamp(-5.0, 40.0);
        let way = self.route.dir(s, 6.0);
        // The camera keeps between the line of the slope and the rider's heading: the staged runs look the
        // same way.
        let aim = way * 0.48 + xz(r.vel).normalize_or(way) * 0.52;
        let axis = (p.axis + (aim.normalize_or(way) - p.axis) * ease(1.7, dt)).normalize_or(way);
        let off = (xz(r.pos) - self.route.at(s)).dot(lane::side(way));
        *p = Prey { off, axis, pos: r.pos, vel: r.vel, pace: p.pace + (speed - p.pace) * ease(1.6, dt), along: p.along + (along - p.along) * ease(1.6, dt), s, down: facts.down };
        let prey = *p;

        if self.returning.is_none() && !self.finished {
            if self.chase {
                self.wake(level);
            }
            self.fire(level, r.progress);
            self.checkpoints(level, r.progress);
        }

        // --- the chase ---
        if let Some(b) = &mut self.bear {
            let seen = (b.gait.body.pos - eye).dot(look) > 0.0;
            b.step(w, &self.route, &self.lanes, &self.field, &self.pines.fallen, &prey, seen, dt);
            self.bear_steps |= b.gait.touched;
            self.bear_roar |= b.roar;
            let near = 1.0 - smooth(((b.gait.body.pos - prey.pos).length() - 2.0) / 16.0);
            let beats = b.gait.touched.count_ones() as f32 * 0.10 * smooth(b.vel.length() / 9.0) + b.gait.thud * 0.05;
            self.jolt = (self.jolt + beats * near).min(1.0);
            let caught = b.caught;
            if b.gone(&prey) {
                self.bear = None;
            }
            if caught {
                self.jolt = 1.0;
                self.send_back(level, Caught::Bear);
            }
        }
        if let Some(a) = &mut self.slide {
            a.step(&prey, &self.lanes.lips, dt);
            let caught = a.caught;
            if a.gone() {
                self.slide = None;
            }
            if caught {
                self.send_back(level, Caught::Avalanche);
            }
        }
        if !self.finished && self.returning.is_none() {
            for c in [self.bear.as_ref().filter(|b| b.hunting()).map(|b| b.closest), self.slide.as_ref().filter(|a| a.hunting()).map(|a| a.closest)].into_iter().flatten() {
                if c < f32::MAX {
                    self.tally.lead = Some(self.tally.lead.map_or(c, |v| v.min(c)));
                }
            }
        }

        // --- pines, logs, machines ---
        self.pines.step(level, s, prey.along.max(prey.pace * 0.6), dt);
        for (i, crack, impact, at) in self.pines.events() {
            let f = &mut self.flash[i];
            *f = (f.0 | crack, f.1.max(impact), if impact > 0.0 { at } else { f.2 });
        }
        for (v, at) in self.pines.impacts() {
            let near = 1.0 - smooth(((at - prey.pos).length() - 6.0) / 60.0);
            self.jolt = (self.jolt + v / 16.0 * near).min(1.0);
        }
        self.things.step(w, &self.field, &prey, dt);
        self.crew.step(&self.route, &mut self.pack, &prey, self.moving, self.finished, dt);

        self.collect(r.body, if facts.air > 0.12 { PICK_AIR } else { PICK });
        self.trouble(level, &prey, dt);
        self.goals(level, false);
        if !self.finished && !self.onward && self.returning.is_none() && self.at_finish(level, &prey) {
            self.finish(level);
        }
        if let Some((_, t)) = &mut self.show {
            *t += dt;
        }
        self.show = self.show.filter(|(_, t)| *t < SHOW);

        // --- shaking: jolts die down, the avalanche rumbles all the time ---
        self.jolt *= (-4.5 * dt).exp();
        let hum = self.slide.as_ref().map_or(0.0, |a| a.threat * a.threat * (0.62 + 0.12 * wobble(self.steps as f32 * dt * 9.0, 2.0)));
        let aim = (self.jolt + hum).clamp(0.0, 1.0);
        self.rumble += (aim - self.rumble) * ease(if aim > self.rumble { 28.0 } else { 6.0 }, dt);
    }

    /// The bear wakes before the event: the rider has to see it ahead, not behind.
    fn wake(&mut self, level: &Level) {
        if let Some((event, gap, slab)) = &self.slab
            && self.slide.is_none()
            && self.cursor <= *event
            && self.moving
            && Slide::due(slab, &self.prey)
        {
            self.slide = Some(Slide::from_slab(*gap, *slab, &self.prey));
            self.jolt = (self.jolt + 0.5).min(1.0);
        }
        let Some(l) = &self.lanes.lair else { return };
        let left = l.s - self.prey.s;
        if self.bear.is_none() && self.cursor <= l.event && self.moving && (8.0..self.prey.pace.max(6.0) * WAKE + 5.0).contains(&left) {
            self.bear = Some(Bear::from_den(&level.world, &self.route, &self.lanes, l, &self.prey));
        }
    }

    fn fire(&mut self, level: &Level, progress: f32) {
        while let Some(e) = level.data.events.get(self.cursor).filter(|e| e.at <= progress) {
            let first = self.cursor >= self.seen;
            self.cursor += 1;
            self.seen = self.seen.max(self.cursor);
            // There are no hints on the long way down: it has nothing to teach and nothing to scare with.
            let (chase, words) = (self.chase, self.rules.words && self.trip.is_none());
            match e.kind {
                EventKind::BearStart { .. } | EventKind::TreeFall { .. } | EventKind::AvalancheStart { .. } | EventKind::LogRoll { .. } if !chase => {}
                EventKind::BearStart { .. } => {
                    if self.bear.is_none()
                        && let Some(l) = &self.lanes.lair
                    {
                        self.bear = Some(Bear::from_den(&level.world, &self.route, &self.lanes, l, &self.prey));
                    }
                }
                EventKind::BearStop => {
                    if let Some(b) = &mut self.bear {
                        b.quit();
                    }
                }
                EventKind::TreeFall { tree, .. } => self.pines.arm(tree, self.prey.s, self.prey.along),
                EventKind::AvalancheStart { gap } => {
                    if self.slide.is_none() {
                        let slab = self.slab.as_ref().map(|s| s.2).filter(|s| Slide::due(s, &self.prey));
                        self.slide = Some(slab.map_or_else(|| Slide::new(gap, &self.prey, false), |s| Slide::from_slab(gap, s, &self.prey)));
                        self.jolt = (self.jolt + 0.5).min(1.0);
                    }
                }
                EventKind::AvalancheStop => {
                    if let Some(a) = &mut self.slide {
                        a.halt(&self.prey);
                    }
                }
                EventKind::LogRoll { from, dir, count } => self.things.spill(&level.world, from, dir, count),
                EventKind::Crossing { prop, from, to, speed } => self.things.cross(prop, from, to, speed),
                EventKind::Fireworks { at } => self.show = Some((at, 0.0)),
                EventKind::Hint(text) => {
                    if first && words {
                        self.orders.push(Order::Hint(text));
                    }
                }
            }
        }
    }

    fn checkpoints(&mut self, level: &Level, progress: f32) {
        let next = self.reached.map_or(0, |i| i as usize + 1);
        for (i, c) in level.data.checkpoints.iter().enumerate().skip(next) {
            if c.progress <= progress {
                self.reached = Some(i as u8);
                if self.rules.words {
                    self.orders.push(Order::CheckpointReached(i as u8));
                }
            }
        }
    }

    fn collect(&mut self, body: Vec3, radius: f32) {
        if self.returning.is_some() {
            return;
        }
        for i in 0..self.lights_total as usize {
            if self.actors.lights_taken >> i & 1 == 0 && (self.lights[i] - body).length_squared() < radius * radius {
                self.actors.lights_taken |= 1 << i;
                self.pending |= 1 << i;
                self.tally.lights += 1;
            }
        }
    }

    /// Trouble without a chase: pinned by a trunk, rode off the map, fell into a pit.
    fn trouble(&mut self, level: &Level, prey: &Prey, dt: f32) {
        if let Some(t) = &mut self.returning {
            *t += dt;
            if *t > PATIENCE {
                self.returning = None;
                self.rewind(level, self.route.progress(prey.s));
            }
            return;
        }
        let pinned = prey.pace < 2.0 && self.pines.pins(prey.pos + Vec3::Y * 0.3);
        self.pinned = if pinned { self.pinned + dt } else { 0.0 };
        if self.pinned > 2.5 {
            self.pinned = 0.0;
            self.send_back(level, Caught::Tree);
        }
        let g = &level.world.near;
        let q = xz(prey.pos) - g.origin;
        let e = g.size() - q;
        let mut bad = q.min(e).min_element() < 12.0;
        if !bad && prey.pace < 1.5 && !prey.down && self.moving {
            // Standing at the bottom of a pit: the snow is noticeably higher on every side.
            let h = |k: usize| {
                let d = heading(k as f32 * std::f32::consts::FRAC_PI_4) * 5.0;
                level.world.height(prey.pos.x + d.x, prey.pos.z + d.y)
            };
            bad = (0..8).all(|k| h(k) > prey.pos.y + 1.6);
        }
        self.lost = if bad { self.lost + dt } else { 0.0 };
        if self.lost > 1.2 {
            self.lost = 0.0;
            self.send_back(level, Caught::Off);
        }
    }

    fn aim(&self, goal: Goal, done: bool) -> Aim {
        let t = &self.tally;
        let (have, of) = match goal {
            Goal::Lights(n) => (t.lights as f32, n as f32),
            Goal::Clean => ((t.falls == 0 && t.returns == 0) as u8 as f32, 1.0),
            Goal::Grind(m) => (t.grind, m),
            Goal::Flips(n) => (t.flips as f32, n as f32),
            Goal::Spins(n) => (t.spins as f32, n as f32),
            Goal::Air(s) => (t.air, s),
            Goal::Time(s) => (self.time, s),
            Goal::Lead(m) => (t.lead.unwrap_or(m), m),
        };
        Aim { goal, have, of, done }
    }
    /// What the level asks for. The goals of the sections do not apply to the long way down.
    fn asked<'a>(&self, level: &'a Level) -> &'a [Goal] {
        if self.rules.goals && self.trip.is_none() { &level.data.goals } else { &[] }
    }
    /// The level's goals and how much is gathered towards them; empty if this mode has no goals.
    pub fn aims(&self, level: &Level) -> List<Aim, MAX_GOALS> {
        let mut out = List::default();
        for (i, g) in self.asked(level).iter().take(MAX_GOALS - 1).enumerate() {
            out.push(self.aim(*g, self.done >> i & 1 == 1));
        }
        out
    }
    /// The outcome of the run as of this minute.
    pub fn report(&self, level: &Level) -> Report {
        Report {
            level: self.trip.unwrap_or(level.data.id),
            character: self.character,
            mode: self.rules.mode,
            time: self.time,
            lights: self.tally.lights,
            lights_total: self.before.lights_total.saturating_add(self.lights_total),
            goals: self.aims(level),
            today: self.today.map(|g| self.aim(g, self.done >> today(level) & 1 == 1)),
            falls: self.tally.falls,
            returns: self.tally.returns,
            air: self.tally.longest_air,
            rail: self.tally.longest_rail,
            combo: self.tally.combo,
            best_time: None,
            pace: None,
            fresh: Fresh::default(),
        }
    }
    /// Cumulative goals count at once, the rest only at the finish.
    fn goals(&mut self, level: &Level, end: bool) {
        if !self.rules.goals {
            return;
        }
        let (own, today) = (today(level), self.today);
        for (i, g) in self.asked(level).iter().take(own).enumerate().chain(today.iter().map(|g| (own, g))) {
            // In the run of the day only its own goal is spoken aloud, or the same thing would be said twice.
            let aloud = today.is_none() || i == own;
            if self.done >> i & 1 == 1 {
                continue;
            }
            let aim = self.aim(*g, false);
            let reached = if matches!(g, Goal::Time(_)) { aim.have <= aim.of } else { aim.have >= aim.of };
            if reached && (end || aim.grows()) {
                self.done |= 1 << i;
                if aloud {
                    self.orders.push(Order::GoalDone(*g));
                }
            } else if aloud && aim.grows() && !end {
                let (half, last) = aim.marks();
                let new = ((half as u16) << i | (last as u16) << (i + 8)) & !self.told;
                self.told |= new;
                // Went straight to the last step: too late to mention the half.
                if new >> 8 != 0 {
                    self.orders.push(Order::GoalLast(aim));
                } else if new != 0 {
                    self.orders.push(Order::GoalHalf(aim));
                }
            }
        }
    }
    fn at_finish(&self, level: &Level, prey: &Prey) -> bool {
        self.moving && (prey.s > self.route.length() - 10.0 || xz(prey.pos - level.world.finish).length() < 14.0)
    }
    fn finish(&mut self, level: &Level) {
        self.finished = true;
        self.goals(level, true);
        if let Some(b) = &mut self.bear {
            b.quit();
        }
        if level.data.id.info().fireworks && self.show.is_none() {
            self.show = Some((level.world.finish, 0.0));
        }
        self.orders.push(Order::Finished(self.report(level)));
    }

    fn publish(&mut self, level: &Level, t: f32) {
        let a = &mut self.actors;
        a.bear = self.bear.as_ref().map(|b| b.view(t, &self.prey, self.bear_steps, self.bear_roar));
        a.avalanche = self.slide.as_ref().map(|s| s.view(&level.world, &self.route, &self.prey, t));
        self.pines.view(t, &self.flash, &mut a.trees);
        self.things.view(&level.world, t, &mut a.moving);
        if !self.crew.is_empty() {
            self.crew.view(&level.world, &self.pack, t, &mut a.mates);
        }
        a.colliders.clear();
        self.things.colliders(&level.world, self.was.pos, &mut a.colliders);
        self.pines.colliders(self.was.pos, &mut a.colliders);
        if self.pending != 0 {
            let i = self.pending.trailing_zeros();
            self.pending &= self.pending - 1;
            a.light_picked = Some(self.lights[i as usize]);
        }
        a.fireworks = self.show;
        a.rumble = self.rumble;
    }
}
