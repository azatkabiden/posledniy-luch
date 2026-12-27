//! Physics of the board and skis, the rider, procedural animation, the camera and the autopilot.
//!
//! A fixed step of 240 Hz inside; the frame outside is interpolated between the last two steps, so
//! motion is the same at any frame rate. `update` allocates no memory.
mod air;
mod autopilot;
mod camera;
mod cloth;
pub mod crew;
mod grind;
mod math;
mod obstacles;
mod poles;
mod ragdoll;
mod ride;
mod rider;
mod route;
mod scout;
mod shapes;
mod skel;
mod skier;
mod tape;

pub use autopilot::{Autopilot, Pilot};
pub use tape::Moment;
pub use camera::Framing;

use camera::{Chase, Subject, View};
use cloth::Cloth;
use core3d::actors::{Actors, MAX_DYNAMIC};
use core3d::frame::{BoardContact, FrameState};
use core3d::glam::{Quat, Vec2, Vec3};
use core3d::level::{Character, LevelData, RailKind, StageProp};
use core3d::ride::Conditions;
use core3d::rig::{BONES, Bone, SKIS};
use core3d::scene::{Collider, World};
use grind::Rails;
use math::*;
use obstacles::{Hazards, Obstacles};
use poles::Aim;
use ragdoll::Ragdoll;
use ride::{Outcome, Ride};
use rider::Rider;
use skel::{Rig, Skel};
use skier::Skier;

/// The physics step.
pub const STEP: f32 = 1.0 / 240.0;
/// A frame longer than this is not caught up: the game slows down instead of falling into a spiral.
const MAX_FRAME: f32 = 0.1;
/// The tumble and getting up take at most 2.2 s together: a fall must not break the run.
const TUMBLE_MIN: f32 = 0.75;
const TUMBLE_MAX: f32 = 1.25;
const RISE: f32 = 0.92;
/// Every how many steps the camera looks ahead again.
const LOOK_EVERY: u64 = 12;

/// The player's intent for this frame. No smoothing needed: the physics takes care of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// -1..1, + right on the screen. In the air it twists the torso.
    pub steer: f32,
    /// -1 brake .. +1 crouch and speed up. With the jump held: back flip / front flip.
    pub pitch: f32,
    /// A roll in flight, + right. On a rail it turns the board by a quarter.
    pub roll: f32,
    /// Holding crouches, releasing pops.
    pub jump: bool,
    /// Grab the board in flight.
    pub grab: bool,
    /// The turn of the view in this frame, rad: x right, y up. It returns behind the back by itself in about
    /// a second.
    pub look: Vec2,
}

/// A slide along a rail.
#[derive(Clone, Copy, Debug)]
pub struct Grind {
    pub kind: RailKind,
    /// The contact point under the board and the direction of travel.
    pub pos: Vec3,
    pub tangent: Vec3,
    pub speed: f32,
    /// The length of the rail, m, and the share covered, 0..1.
    pub length: f32,
    pub at: f32,
    /// 0 board along the rail .. 1 sideways.
    pub side: f32,
    /// The tilt of the body to the right, rad: balance.
    pub lean: f32,
}

/// The pose at the end of the tumble and the sides of the rotations, for a smooth way out of it.
#[derive(Clone)]
struct Past {
    rig: Rig,
    sides: [Quat; BONES],
}
impl Past {
    fn new(rig: Rig) -> Self {
        Self { rig, sides: rig.sides() }
    }
}

/// Kinds of grabs. The snowboarder alternates the first two, only the skier has `Safety`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grab {
    Indy,
    Melon,
    Nose,
    Tail,
    Safety,
}

/// Who is animated. They are close in size, and an extra pointer in the frame is not needed.
#[derive(Clone)]
#[allow(clippy::large_enum_variant)]
enum Hero {
    Board(Rider),
    Ski(Skier),
}
impl Hero {
    fn new(ride: &Ride) -> Self {
        if ride.ski { Hero::Ski(Skier::new(ride)) } else { Hero::Board(Rider::new(ride)) }
    }
    fn step(&mut self, world: &World, ride: &Ride, input: &Input, relax: bool, dt: f32) -> Rig {
        match self {
            Hero::Board(r) => r.step(world, ride, input, relax, dt),
            Hero::Ski(r) => r.step(world, ride, input, relax, dt),
        }
    }
    fn grab_weight(&self) -> f32 {
        match self {
            Hero::Board(r) => r.grab_weight(),
            Hero::Ski(r) => r.grab_weight(),
        }
    }
    /// How far the hero sits on the snow. The skier does not sit down: it is awkward with skis on.
    fn sit(&self) -> f32 {
        match self {
            Hero::Board(r) => r.sit.x,
            Hero::Ski(_) => 0.0,
        }
    }
    fn grab_kind(&self) -> Grab {
        match self {
            Hero::Board(r) => r.grab_kind(),
            Hero::Ski(r) => r.grab_kind(),
        }
    }
    fn wake(&mut self) {
        if let Hero::Board(r) = self {
            r.wake();
        }
    }
    fn next_grab(&mut self) {
        match self {
            Hero::Board(r) => r.next_grab(),
            Hero::Ski(r) => r.next_grab(),
        }
    }
    /// Starts getting up from the very bottom.
    fn from_the_ground(&mut self) {
        match self {
            Hero::Board(r) => r.sit = S1::at(0.85),
            Hero::Ski(r) => r.crouched(),
        }
    }
    fn bend(&self) -> f32 {
        match self {
            Hero::Board(r) => r.board_bend(),
            Hero::Ski(r) => r.bend(),
        }
    }
    fn aims(&self) -> [Aim; 2] {
        match self {
            Hero::Board(_) => Default::default(),
            Hero::Ski(r) => r.aims(),
        }
    }
}

#[derive(Clone)]
enum Mode {
    Ride,
    Tumble(Box<Ragdoll>),
    /// Getting up: the pose of the tumble flows into the stance. `over` is how far to rise when
    /// climbing over the trunk the rider was lying under.
    Rise { from: Box<Past>, origin: Vec3, over: f32, t: f32 },
}

#[derive(Clone, Copy)]
struct Snapshot {
    skel: Skel,
    view: View,
    vel: Vec3,
    /// The working edges (tail, nose): the board or the left ski, and the right ski.
    edge: [(Vec3, Vec3); 2],
    /// The point under the board.
    sole: Vec3,
}

pub struct Sim {
    solid: Obstacles,
    sight: Obstacles,
    /// Moving obstacles nearby and their velocities. The memory is allocated in advance.
    live: Vec<(Collider, Vec3)>,
    rails: Rails,
    ride: Ride,
    rider: Hero,
    cloth: Cloth,
    chase: Chase,
    framing: Framing,
    mode: Mode,
    /// Memory for a tumble, so as not to allocate it in the middle of a run.
    spare: (Option<Box<Ragdoll>>, Option<Box<Past>>),
    prev: Snapshot,
    now: Snapshot,
    rest: f32,
    steps: u64,
    time: f32,
    tod: f32,
    conditions: Conditions,
    at: f32,
    route_dir: Vec3,
    stuck: f32,
    cut: bool,
    finishing: bool,
    finish_left: bool,
    /// Whether the player has let go of the controls after stopping in the square.
    rested: bool,
    /// The ride goes on beyond the finish of this world: do not brake at the gate.
    through: bool,
    /// How much quieter the wind still is than this place calls for: a remainder of the previous
    /// stretch.
    hush: f32,
}

impl Sim {
    pub fn new(world: &World) -> Self {
        Self::with(world, Character::Snowboarder)
    }

    /// The same for the chosen hero.
    pub fn with(world: &World, who: Character) -> Self {
        let ski = who == Character::Skier;
        let dir = Quat::from_rotation_y(world.spawn_yaw) * Vec3::Z;
        let ride = Ride::new(world, world.spawn, dir, 0.0, ski);
        let mut rider = Hero::new(&ride);
        let mut rig = rider.step(world, &ride, &Input::default(), false, STEP);
        // The springs come to rest in advance so that the first frame does not "settle".
        for _ in 0..240 {
            rig = rider.step(world, &ride, &Input::default(), false, STEP);
        }
        let skel = rig.assemble();
        let place = route::locate(&world.route, ride.pos, None);
        let chase = Chase::new(&subject(&ride, &skel, dir, 1.0));
        let view = View { eye: ride.pos, dir, up: Vec3::Y, fov: 0.9 };
        let snap = Snapshot { skel, view, vel: Vec3::ZERO, edge: edges(&ride, &skel), sole: ride.pos };
        let mut out = Self {
            solid: Obstacles::new(world.colliders.clone()),
            sight: Obstacles::for_camera(world),
            live: Vec::with_capacity(MAX_DYNAMIC + 1),
            rails: Rails::default(),
            cloth: Cloth::new(&skel, ski),
            mode: Mode::Ride,
            spare: (Some(Box::new(Ragdoll::new(&skel, &skel, STEP, Vec3::ZERO, Vec3::ZERO, ski))), Some(Box::new(Past::new(rig)))),
            prev: snap,
            now: snap,
            rest: 0.0,
            steps: 0,
            time: 0.0,
            tod: route::tod(world, place.at),
            conditions: Conditions::default(),
            at: place.at,
            route_dir: place.dir,
            stuck: 0.0,
            cut: true,
            finishing: false,
            finish_left: false,
            rested: false,
            through: false,
            hush: 0.0,
            ride,
            rider,
            chase,
            framing: Framing::default(),
        };
        out.settle(world);
        out
    }

    /// Changes the hero: place, speed and route stay.
    pub fn set_character(&mut self, world: &World, who: Character) {
        let ski = who == Character::Skier;
        if ski == self.ride.ski {
            return;
        }
        let (at, tod, left) = (self.at, self.tod, self.finish_left);
        let speed = if self.ride.parked { 0.0 } else { self.ride.speed() };
        self.ride.ski = ski;
        self.place(world, self.ride.pos, self.ride.heading, speed);
        (self.at, self.tod, self.finish_left) = (at, tod, left);
    }
    /// The hero and the conditions of the run. Place, speed and route stay.
    pub fn set_ride(&mut self, world: &World, ride: &core3d::ride::Ride) {
        self.set_character(world, ride.hero);
        self.conditions = ride.conditions;
        self.tod = self.hour(world, self.at);
    }
    /// How to hold the camera: the player's choice. On the move it changes smoothly.
    pub fn set_framing(&mut self, f: Framing) {
        self.framing = f;
    }
    /// The time of day at a point of the way: each place has its own unless the conditions have
    /// stopped it.
    fn hour(&self, world: &World, at: f32) -> f32 {
        self.conditions.tod.unwrap_or_else(|| route::tod(world, at))
    }
    pub fn character(&self) -> Character {
        if self.ride.ski { Character::Skier } else { Character::Snowboarder }
    }

    /// The rails of the level. Call once after creation.
    pub fn set_level(&mut self, data: &LevelData) {
        self.rails = Rails::new(data);
        self.ride.slide = None;
    }

    /// The falling pines, logs, machines and bear of this frame. Distant ones are dropped.
    pub fn set_actors(&mut self, a: &Actors) {
        let near = self.ride.pos;
        self.live.clear();
        for c in a.colliders.iter() {
            let (p, r) = obstacles::bounds(c);
            if p.distance(xz(near)) > 18.0 + r {
                continue;
            }
            let at = match *c {
                Collider::Cylinder { base, .. } => base,
                Collider::Box { center, .. } | Collider::Sphere { center, .. } => center,
            };
            let mut v = Vec3::ZERO;
            for m in a.moving.iter() {
                // A snowcat is longer than a log: the blade, over three metres from the middle, moves with the
                // whole body.
                let far = if m.prop == StageProp::Groomer { 4.6f32 } else { 3.0 };
                if m.transform.w_axis.truncate().distance_squared(at) < far * far {
                    v = m.vel;
                }
            }
            for t in a.trees.iter().filter(|t| t.spin.abs() > 0.02) {
                // A point of the trunk moves along an arc around the root.
                let (up, arm) = (t.transform.y_axis.truncate(), at - t.transform.w_axis.truncate());
                let up = norm_or(up, Vec3::Y);
                if (arm - up * arm.dot(up)).length_squared() < 0.09 && arm.dot(up) > 0.0 {
                    v = Vec3::Y.cross(up).normalize_or_zero().cross(arm) * t.spin.abs();
                }
            }
            self.live.push((*c, v.clamp_length_max(30.0)));
        }
        if let Some(b) = &a.bear
            && b.pos.distance(near) < 14.0
        {
            self.live.push((Collider::Sphere { center: b.pos + Vec3::Y * 0.75, radius: 0.55 }, b.vel));
        }
    }

    /// Starts the run again.
    pub fn respawn(&mut self, world: &World) {
        let dir = Quat::from_rotation_y(world.spawn_yaw) * Vec3::Z;
        self.place(world, world.spawn, dir, 0.0);
        self.at = route::locate(&world.route, world.spawn, None).at;
        self.tod = self.hour(world, self.at);
        self.finish_left = false;
    }

    /// Moves the rider to the share `progress` of the route (for shots, measurements and
    /// debugging).
    pub fn teleport(&mut self, world: &World, progress: f32, speed: f32) {
        let at = progress.clamp(0.0, 1.0) * world.route.len().saturating_sub(1) as f32;
        let p = route::point(&world.route, at);
        let dir = route::locate(&world.route, p, Some(at)).dir;
        self.place(world, p, dir, speed);
        self.at = at;
        self.tod = self.hour(world, at);
        self.finish_left = false;
    }

    /// Puts the rider at a point with a direction and speed (for filming and checks).
    pub fn place_at(&mut self, world: &World, p: Vec3, dir: Vec3, speed: f32) {
        self.place(world, p, norm_or(dir, Vec3::Z), speed);
        let place = route::locate(&world.route, p, None);
        (self.at, self.tod) = (place.at, self.hour(world, place.at));
    }

    fn place(&mut self, world: &World, p: Vec3, dir: Vec3, speed: f32) {
        self.ride = Ride::new(world, p, dir, speed, self.ride.ski);
        self.rider = Hero::new(&self.ride);
        if let Mode::Tumble(b) = std::mem::replace(&mut self.mode, Mode::Ride) {
            self.spare.0 = Some(b);
        }
        self.route_dir = dir;
        self.stuck = 0.0;
        self.rest = 0.0;
        self.live.clear();
        self.finishing = false;
        self.cut = true;
        let rig = self.rider.step(world, &self.ride, &Input::default(), false, STEP);
        let skel = rig.assemble();
        self.cloth = Cloth::new(&skel, self.ride.ski);
        self.chase = Chase::new(&subject(&self.ride, &skel, dir, if speed < 1.0 { 1.0 } else { 0.0 }));
        self.settle(world);
    }

    /// Warms up the camera and the cloth on the spot.
    fn settle(&mut self, world: &World) {
        let still = self.ride.parked;
        for _ in 0..if still { 720 } else { 1 } {
            self.advance(world, &Input::default());
        }
        if !still {
            // On the move only the camera is warmed up: the rider must not ride away.
            let s = subject(&self.ride, &self.now.skel, self.route_dir, 0.0);
            let still = Subject { vel: s.vel * Vec3::new(1.0, 0.0, 1.0), ..s };
            let (solid, sight) = (Hazards { fixed: &self.solid, live: &self.live }, Hazards { fixed: &self.sight, live: &self.live });
            for _ in 0..720 {
                self.now.view = self.chase.step(world, &solid, &sight, &still, self.framing, STEP);
            }
        }
        self.prev = self.now;
    }

    pub fn update(&mut self, world: &World, input: &Input, dt: f32) -> FrameState {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.chase.turn(input.look, dt);
        self.rest += dt.min(MAX_FRAME);
        let start = self.time;
        while self.rest >= STEP {
            self.rest -= STEP;
            self.advance(world, input);
        }
        self.frame(self.time - start, dt)
    }

    fn advance(&mut self, world: &World, input: &Input) {
        self.steps += 1;
        self.time = (self.steps as f64 * STEP as f64) as f32;
        self.prev = self.now;
        let mut input = Input {
            steer: if input.steer.is_finite() { input.steer.clamp(-1.0, 1.0) } else { 0.0 },
            pitch: if input.pitch.is_finite() { input.pitch.clamp(-1.0, 1.0) } else { 0.0 },
            roll: if input.roll.is_finite() { input.roll.clamp(-1.0, 1.0) } else { 0.0 },
            ..*input
        };
        self.finish(world, &mut input);
        // No riding while sitting: first the rider stands up.
        if self.rider.sit() > 0.25 && self.ride.parked {
            let wants = input.steer.abs() > 0.12 || input.pitch > 0.15 || input.jump;
            if wants {
                self.finishing = false;
                self.rider.wake();
            }
            input = Input { look: input.look, ..Input::default() };
        }

        let solid = Hazards { fixed: &self.solid, live: &self.live };
        let mut rig;
        match &mut self.mode {
            Mode::Tumble(doll) => {
                doll.step(world, &solid, STEP);
                self.ride.impact = self.ride.impact.max(doll.impact);
                self.ride.crash = self.ride.crash.max(doll.crash);
                (doll.impact, doll.crash) = (0.0, 0.0);
                rig = doll.rig();
                let v = doll.velocity();
                self.ride.pos = rig.board_p;
                self.ride.vel = v;
                let calm = v.length() < 2.0 && doll.time > TUMBLE_MIN;
                let low = rig.pelvis.y - world.height(rig.pelvis.x, rig.pelvis.z) < 0.9;
                if low && (calm || doll.time > TUMBLE_MAX) || doll.time > 5.0 {
                    self.stand_up(world, rig, v);
                }
            }
            Mode::Ride | Mode::Rise { .. } => {
                let mut risen = 1.0;
                if let Mode::Rise { t, .. } = &mut self.mode {
                    *t += STEP;
                    risen = *t / RISE;
                    // While getting up, control returns gradually.
                    let k = smooth((risen - 0.35) / 0.5);
                    input = Input { steer: input.steer * k, pitch: input.pitch.max(0.0) * k, jump: input.jump && risen > 0.9, grab: false, roll: 0.0, ..input };
                }
                let out = self.ride.step(world, &solid, &self.rails, &input, STEP);
                rig = self.rider.step(world, &self.ride, &input, self.finishing, STEP);
                if let Mode::Rise { from, origin, over, .. } = &mut self.mode {
                    let mut a = from.rig;
                    let shift = self.ride.pos - *origin;
                    a.shift(shift);
                    a.pelvis += shift;
                    // Pushing off the snow: an arc upwards so that the head and hands do not pass
                    // through it.
                    let arc = self.ride.base * (smooth(risen) * std::f32::consts::PI).sin();
                    a.pelvis += arc * (0.20 + *over);
                    a.shift(arc * *over);
                    rig = a.blend(&rig, smooth(risen), &mut from.sides);
                }
                // On a steep slope in a deep arc the rider sits almost on the snow, but not in it.
                let (p, n) = ride::surface(world, rig.pelvis.x, rig.pelvis.z);
                let gap = (rig.pelvis - p).dot(n);
                let near = (0.30 - gap).clamp(0.0, 0.30);
                rig.pelvis += n * (near * near / 0.60 + (gap.min(0.0)).abs());
                if risen >= 1.0
                    && let Mode::Rise { from, .. } = std::mem::replace(&mut self.mode, Mode::Ride)
                {
                    self.spare.1 = Some(from);
                }
                if let Outcome::Crash(hit) = out {
                    let doll = Ragdoll::new(&self.prev.skel, &self.now.skel, STEP, self.ride.vel, hit, self.ride.ski);
                    if let Mode::Rise { from, .. } = std::mem::replace(&mut self.mode, Mode::Ride) {
                        self.spare.1 = Some(from);
                    }
                    let mut spare = self.spare.0.take().unwrap_or_else(|| Box::new(doll.clone()));
                    *spare = doll;
                    rig = spare.rig();
                    self.cloth.fall();
                    self.mode = Mode::Tumble(spare);
                }
            }
        }

        let mut skel = rig.assemble();
        let tumbling = matches!(self.mode, Mode::Tumble(_));
        let vel = self.ride.vel;
        let aims = if tumbling { Default::default() } else { self.rider.aims() };
        self.cloth.step(world, &mut skel, self.rider.bend(), self.rider.grab_weight().max(self.rider.sit()).clamp(0.0, 1.0), &aims, vel, self.wind(), STEP);

        // --- route, time of day, getting stuck ---
        let place = route::locate(&world.route, self.ride.pos, Some(self.at));
        self.at = place.at;
        self.route_dir = norm_or(self.route_dir + (place.dir - self.route_dir) * ease(1.5, STEP), place.dir);
        let ahead = (self.hour(world, self.at) - self.tod).max(0.0);
        self.tod = (self.tod + (ahead * ease(1.2, STEP)).min(0.03 * STEP)).min(1.0);
        self.hush -= self.hush * ease(0.5, STEP);

        let calm = if self.ride.parked && !tumbling { 1.0 + self.rider.sit().clamp(0.0, 1.0) } else { 0.0 };
        if self.steps.is_multiple_of(LOOK_EVERY) {
            self.chase.ahead = if tumbling { Default::default() } else { scout::look(world, &self.rails, &self.ride, self.at) };
        }
        let subj = Subject { fallen: tumbling, ..subject(&self.ride, &skel, self.route_dir, calm) };
        let (solid, sight) = (Hazards { fixed: &self.solid, live: &self.live }, Hazards { fixed: &self.sight, live: &self.live });
        let view = self.chase.step(world, &solid, &sight, &subj, self.framing, STEP);
        let edge = edges(&self.ride, &skel);
        self.now = Snapshot { skel, view, vel, edge, sole: self.ride.pos };
        self.recover(world, &input);
    }

    /// In the square the rider brakes and rests unaided; any input lets them go on.
    fn finish(&mut self, world: &World, input: &mut Input) {
        if self.through {
            return;
        }
        let d = xz(world.finish) - xz(self.ride.pos);
        let v = xz(self.ride.vel);
        let dist = d.length();
        if dist > 60.0 {
            self.finish_left = false;
        }
        let stop = v.length_squared() / (2.0 * 5.2) + 3.0;
        let reached = dist < 14.0 || (dist < stop.min(40.0) && v.dot(d) > 0.8 * v.length() * dist);
        if !self.finishing && !self.finish_left && reached && world.route.len() > 1 {
            self.finishing = true;
        }
        if self.finishing {
            let wants = input.steer.abs() > 0.3 || input.pitch > 0.3 || input.jump;
            // A key held since the ride does not count as a wish to go on: a new press is needed.
            self.rested = self.ride.parked && (self.rested || !wants);
            if self.ride.parked && !self.rested {
                *input = Input { look: input.look, ..Input::default() };
            } else if wants && self.ride.parked && self.rider.sit() < 0.25 {
                self.finishing = false;
                self.finish_left = true;
            } else if !self.ride.parked {
                *input = Input { steer: input.steer * 0.3, pitch: -1.0, look: input.look, ..Input::default() };
            }
        }
        if !self.finishing {
            self.rested = false;
            if self.rider.sit() > 0.25 && dist < 60.0 {
                self.finish_left = true;
            }
        }
    }

    fn stand_up(&mut self, world: &World, rig: Rig, v: Vec3) {
        // There is no standing up under a trunk or beside a snowcat: first the rider climbs to a free spot,
        // preferably downhill.
        let hazards = Hazards { fixed: &self.solid, live: &self.live };
        let blocked = |at: Vec3| {
            let mut out = Vec3::ZERO;
            for high in [0.35, 0.95] {
                let p = Vec3::new(at.x, world.height(at.x, at.z) + high, at.z);
                for c in hazards.near(p) {
                    if let Some((n, d)) = obstacles::contact(c, p, 0.40) {
                        let n = norm_or(Vec3::new(n.x, 0.0, n.z), self.route_dir);
                        out += n * (d + 0.01);
                    }
                }
            }
            out
        };
        let start = rig.board_p;
        let free = |k: &usize| (0..4).all(|j| blocked(start + self.route_dir * (0.25 * (k + 2 * j) as f32)) == Vec3::ZERO);
        let mut at = start + self.route_dir * (0.25 * (0..13).find(free).unwrap_or(0) as f32);
        for _ in 0..6 {
            let out = blocked(at);
            if out == Vec3::ZERO {
                break;
            }
            at += out.clamp_length_max(0.8);
        }
        let over = (0.35 * (xz(at) - xz(start)).length()).min(0.7);
        let (p, n) = ride::surface(world, at.x, at.z);
        let nose = ortho(rig.board_q * Vec3::Z, n);
        let slide = (v - n * v.dot(n)).clamp_length_max(5.0);
        let travel = norm_or(slide, self.route_dir);
        let mut ride = Ride::new(world, p, travel, slide.length().max(0.5), self.ride.ski);
        ride.fwd = nose;
        ride.dir = if nose.dot(ride.heading) < 0.0 && !ride.ski { -1.0 } else { 1.0 };
        ride.leg = 0.44;
        ride.mass = p + n * ride.leg;
        ride.impact = self.ride.impact;
        ride.crash = self.ride.crash;
        self.ride = ride;
        self.rider = Hero::new(&self.ride);
        self.rider.from_the_ground();
        let mut from = self.spare.1.take().unwrap_or_else(|| Box::new(Past::new(rig)));
        *from = Past::new(rig);
        if let Mode::Tumble(b) = std::mem::replace(&mut self.mode, Mode::Rise { from, origin: p, over, t: 0.0 }) {
            self.spare.0 = Some(b);
        }
    }

    /// Stuck or beyond the edge of the map: return to the route with some speed.
    fn recover(&mut self, world: &World, input: &Input) {
        let p = xz(self.ride.pos) - world.near.origin;
        let s = world.near.size();
        let edge = p.x.min(p.y).min(s.x - p.x).min(s.y - p.y);
        let still = matches!(self.mode, Mode::Ride) && !self.ride.parked && self.ride.slide.is_none() && self.ride.speed() < 0.7;
        let blocked = still && (input.steer != 0.0 || input.pitch > 0.0 || self.stuck > 2.0);
        self.stuck = if blocked || still { self.stuck + STEP } else { 0.0 };
        if edge < 6.0 || self.stuck > 4.0 || !self.ride.pos.is_finite() {
            let last = world.route.len().saturating_sub(1) as f32;
            let mut at = (self.at + 1.0).min(last);
            // Look nearby for a place without obstacles.
            for k in 0..8 {
                let p = route::point(&world.route, at);
                let p = Vec3::new(p.x, world.height(p.x, p.z), p.z) + Vec3::Y * 0.7;
                if !(Hazards { fixed: &self.solid, live: &self.live }).near(p).any(|c| obstacles::contact(c, p, 1.4).is_some()) {
                    break;
                }
                at = (self.at + 1.0 + k as f32 * 0.5).min(last);
            }
            let p = route::point(&world.route, at);
            let dir = route::locate(&world.route, p, Some(at)).dir;
            self.place(world, p, dir, if at >= last { 0.0 } else { 5.0 });
            self.at = at;
        }
    }

    /// Gusty wind: stronger on the ridge, almost still in the village.
    fn wind(&self) -> Vec3 {
        let t = self.time;
        let base = lerp(3.4, 0.9, smooth((self.tod + self.hush) / 0.8));
        let gust = 1.0 + 0.45 * wobble(t * 0.35, 1.0) + 0.2 * wobble(t * 1.1, 4.0);
        // It blows from the valley, head-on and slightly from the right.
        let a = 3.9 + 0.35 * wobble(t * 0.08, 8.0);
        Vec3::new(a.sin(), 0.05 * wobble(t * 0.5, 6.0), a.cos()) * (base * gust)
    }

    fn frame(&mut self, stepped: f32, dt: f32) -> FrameState {
        let t = (self.rest / STEP).clamp(0.0, 1.0);
        let (a, b) = (&self.prev, &self.now);
        let tumbling = matches!(self.mode, Mode::Tumble(_));
        // Accumulated between frames and handed over once. Weak touches do not count as an event.
        let mut event = |v: fn(&mut Ride) -> &mut f32| if stepped > 0.0 { Some(std::mem::take(v(&mut self.ride))).filter(|&v| v > 0.8).unwrap_or(0.0) } else { 0.0 };
        let (impact, crash) = (event(|r| &mut r.impact), event(|r| &mut r.crash));
        let r = &self.ride;
        let contact = BoardContact {
            // Metal or wood under the board: no track and no spray of snow.
            grounded: r.flight.is_none() && r.slide.is_none() && !tumbling,
            tail: a.edge[0].0.lerp(b.edge[0].0, t),
            nose: a.edge[0].1.lerp(b.edge[0].1, t),
            edge: r.edge.x,
            skid: r.skid,
            speed: a.vel.lerp(b.vel, t).length(),
            depth: r.depth,
            load: if r.flight.is_none() && r.slide.is_none() { r.load } else { 0.0 },
            impact,
            crash,
            groomed: r.snow.groomed,
            powder: r.snow.powder,
            ice: r.snow.ice,
        };
        FrameState {
            time: self.time + self.rest - STEP,
            dt,
            tod: self.tod,
            camera: a.view.blend(&b.view, t, std::mem::take(&mut self.cut)),
            pose: a.skel.pose(&b.skel, t),
            velocity: a.vel.lerp(b.vel, t),
            contact,
            tumbling,
            wind: self.wind(),
            storm: 0.0,
        }
    }

    /// The contact of the right ski; the board has none. The left one is in `FrameState::contact`.
    pub fn ski_contact(&self, f: &FrameState) -> Option<BoardContact> {
        let t = (self.rest / STEP).clamp(0.0, 1.0);
        let (a, b) = (self.prev.edge[1], self.now.edge[1]);
        self.ride.ski.then(|| BoardContact { tail: a.0.lerp(b.0, t), nose: a.1.lerp(b.1, t), ..f.contact })
    }

    /// The share of the route, 0..1.
    pub fn progress(&self, world: &World) -> f32 {
        self.at / (world.route.len().max(2) - 1) as f32
    }
    /// Reached the square and stopped.
    pub fn finished(&self) -> bool {
        self.finishing && self.ride.parked
    }
    /// Standing on the edge and waiting.
    pub fn parked(&self) -> bool {
        self.ride.parked
    }
    /// Fallen and not back on the board yet: tumbling or getting up.
    pub fn down(&self) -> bool {
        !matches!(self.mode, Mode::Ride)
    }
    /// Time in flight, s (0 on the snow).
    pub fn air_time(&self) -> f32 {
        self.ride.flight.map_or(0.0, |f| f.time)
    }
    /// Riding tail first.
    pub fn switch(&self) -> bool {
        self.ride.dir < 0.0
    }
    /// The spin and flip gathered in the current flight, rad.
    pub fn trick(&self) -> (f32, f32) {
        let (spin, flip, _) = self.turns();
        (spin, flip)
    }
    /// The same with the roll, rad: around the body axis, flip (+ forward), roll (+ right).
    pub fn turns(&self) -> (f32, f32, f32) {
        self.ride.flight.map_or((0.0, 0.0, 0.0), |f| (f.spin, f.flip, f.roll))
    }
    /// Whether the rider is sliding on a rail.
    pub fn grind(&self) -> Option<Grind> {
        let s = self.ride.slide.filter(|_| matches!(self.mode, Mode::Ride))?;
        let t = (self.rest / STEP).clamp(0.0, 1.0);
        Some(Grind { kind: s.kind, pos: self.prev.sole.lerp(self.now.sole, t), tangent: s.tangent, speed: s.v, length: s.length, at: (s.s / s.length).clamp(0.0, 1.0), side: s.across(), lean: s.tilt.x })
    }
    /// The tremble from speed and hard snow, 0..1. It adds to the shaking of the ground where the game
    /// shakes the camera.
    pub fn rattle(&self) -> f32 {
        let r = &self.ride;
        if self.down() || r.flight.is_some() {
            return 0.0;
        }
        let hard = if r.slide.is_some() { 0.8 } else { lerp(0.6, 1.0, r.snow.groomed) };
        smooth((r.speed() - 17.0) / 11.0) * hard * 0.22 + smooth((r.load - 1.6) / 3.0) * 0.12
    }
    /// Switches the turn between the indy / melon grabs (for filming).
    pub fn next_grab(&mut self) {
        self.rider.next_grab();
    }
    /// Whether the hand is holding the board, 0..1.
    pub fn grab(&self) -> f32 {
        self.rider.grab_weight()
    }
    /// What the hand holds. Makes sense while `grab()` is above zero.
    pub fn grab_kind(&self) -> Grab {
        self.rider.grab_kind()
    }
}

/// The working edges: the board has one, each ski has its own, on the side it is edged to.
fn edges(ride: &Ride, skel: &Skel) -> [(Vec3, Vec3); 2] {
    if !ride.ski {
        return [ride.edge_line(); 2];
    }
    SKIS.map(|(ski, ..)| {
        // The ski tip points along the bone's -X, the left side along +Z.
        let side = if (skel.q(ski) * Vec3::Z).y > (ride.base.cross(ride.fwd)).y { -1.0 } else { 1.0 };
        let p = |x: f32| skel.p(ski) + skel.q(ski) * Vec3::new(x, -0.015, 0.045 * side);
        (p(0.62), p(-0.72))
    })
}

fn subject(ride: &Ride, skel: &Skel, route: Vec3, calm: f32) -> Subject {
    let at = skel.p(Bone::Pelvis).lerp(skel.p(Bone::Chest), 0.4);
    let flat = Vec3::new(route.x, 0.0, route.z).normalize_or(Vec3::Z);
    let v = Vec3::new(ride.vel.x, 0.0, ride.vel.z);
    Subject {
        at,
        vel: ride.vel,
        route: flat,
        travel: if v.length() > 0.8 { v.normalize() } else { flat },
        path_rate: ride.path_rate,
        lean: ride.up.dot(norm_or(ride.heading.cross(Vec3::Y), Vec3::X)),
        airborne: ride.flight.is_some(),
        landing: ride.flight.map(|f| (f.left, f.spot)),
        long: if ride.ski { 0.3 } else { 0.0 },
        fallen: false,
        calm,
    }
}
