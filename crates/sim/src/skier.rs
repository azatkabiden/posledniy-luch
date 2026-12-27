//! The skier's animation: the feet are placed on two independent skis, the torso stays calm above
//! them.
//!
//! Each ski finds the snow under itself, so the knees work separately. The shoulders face where the skier
//! is going on average, and the legs turn under them. The poles get only a desired direction from here
//! (`Aim`).
use crate::Input;
use crate::math::*;
use crate::poles::{Aim, REACH};
use crate::ride::{G, Ride, surface};
use crate::rider::{SQ, clear_arm};
use crate::skel::*;
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone};
use core3d::scene::World;
use std::f32::consts::{FRAC_PI_2, PI};

/// The torso bend, the hand from the shoulder and the pole direction. Triples: outwards, up,
/// forward.
#[derive(Clone, Copy)]
struct Style {
    flex: f32,
    hand: Vec3,
    pole: Vec3,
}
impl Style {
    fn mix(self, o: Style, t: f32) -> Style {
        Style { flex: lerp(self.flex, o.flex, t), hand: self.hand.lerp(o.hand, t), pole: self.pole.lerp(o.pole, t) }
    }
}
const fn st(flex: f32, hand: [f32; 3], pole: [f32; 3]) -> Style {
    Style { flex, hand: Vec3::from_array(hand), pole: Vec3::from_array(pole) }
}
//                          flex   hand                  pole
const RIDE: Style = st(0.34, [0.15, -0.21, 0.29], [0.16, -0.62, -0.76]);
const CARVE: Style = st(0.40, [0.19, -0.19, 0.30], [0.26, -0.55, -0.79]);
const TUCK: Style = st(1.00, [-0.05, -0.13, 0.36], [0.10, -0.06, -0.99]);
const LOAD: Style = st(0.78, [0.19, -0.36, 0.00], [0.34, -0.18, -0.92]);
const POP: Style = st(0.08, [0.17, 0.05, 0.37], [0.22, -0.78, -0.58]);
const AIR: Style = st(0.48, [0.25, -0.15, 0.25], [0.30, -0.56, -0.77]);
const LAND: Style = st(0.58, [0.22, -0.18, 0.30], [0.28, -0.52, -0.80]);
const PLOUGH: Style = st(0.44, [0.20, -0.22, 0.29], [0.32, -0.52, -0.79]);
// Sideways: the arms are wider and lower, the chest faces downhill.
const SKID: Style = st(0.52, [0.23, -0.19, 0.27], [0.36, -0.56, -0.74]);
const SWING: Style = st(0.06, [0.18, 0.36, 0.16], [0.35, 0.10, -0.93]);
const BALL: Style = st(1.42, [0.04, -0.34, 0.25], [0.28, -0.22, -0.93]);
const OPENED: Style = st(0.34, [0.34, -0.04, 0.18], [0.50, -0.50, -0.70]);
const BEAM: Style = st(0.46, [0.35, -0.03, 0.14], [0.62, -0.50, -0.60]);
const IDLE: Style = st(0.13, [0.16, -0.27, 0.24], [0.10, -0.98, 0.10]);
const CHEER: Style = st(-0.06, [0.31, 0.30, 0.10], [0.55, 0.30, -0.78]);
// A push with both poles: the swing and the follow-through.
const REACH_OUT: Style = st(0.16, [0.13, -0.02, 0.40], [0.10, -0.95, 0.10]);
const PUSHED: Style = st(0.72, [0.17, -0.38, -0.14], [0.10, -0.55, -0.83]);
/// The hand before a pole plant.
const PRICK: Vec3 = Vec3::new(0.14, -0.13, 0.39);

/// Half-width of the ski track.
const HALF: f32 = 0.125;
/// The plough: half-width and the turn of each ski.
const WEDGE: (f32, f32) = (0.30, 0.27);
/// The shin, the thigh and the ankle height above the ski.
const SHIN: f32 = 0.36;
const THIGH: f32 = 0.395;
const ANKLE: f32 = 0.135;

#[derive(Clone, Copy, PartialEq)]
enum Grab {
    Safety,
    Nose,
    Tail,
}
impl Grab {
    /// The grip point from the middle of the ski: forward, up, outwards.
    fn hold(self) -> Vec3 {
        match self {
            Grab::Safety => Vec3::new(-0.10, 0.06, 0.10),
            Grab::Nose => Vec3::new(0.33, 0.06, 0.05),
            Grab::Tail => Vec3::new(-0.36, 0.07, 0.06),
        }
    }
    /// The tilt of the ski tip up and the torso bend.
    fn tweak(self) -> (f32, f32) {
        match self {
            Grab::Safety => (0.10, 1.60),
            Grab::Nose => (0.42, 1.48),
            Grab::Tail => (-0.66, 1.44),
        }
    }
}

/// A ski: height above the support plane, pitch tip up, edge, turn.
#[derive(Clone, Copy, Default)]
struct Ski {
    high: S1,
    pitch: S1,
    edge: S1,
    yaw: S1,
}
/// A pole plant in the transition.
#[derive(Clone, Copy)]
struct Prick {
    side: usize,
    t: f32,
    /// The tip has set into the snow.
    tip: Option<Vec3>,
    done: bool,
}

#[derive(Clone)]
pub struct Skier {
    time: f32,
    flex: S1,
    chest: S1,
    hips: S1,
    side: S1,
    counter: S1,
    leg: S1,
    back: S1,
    /// The calm direction of the shoulders: a smoothed heading.
    calm: Vec3,
    half: S1,
    lead: S1,
    skis: [Ski; 2],
    knee: [S1; 2],
    hands: [S3; 2],
    elbow: [Vec3; 2],
    wrist: [S3; 2],
    look: S3,
    eyes: Vec3,
    head: SQ,
    air: S1,
    land: S1,
    load: S1,
    pop: S1,
    idle: S1,
    grab: S1,
    ball: S1,
    open: S1,
    rail: S1,
    tilt: S1,
    stagger: S1,
    bend: S1,
    skid: S1,
    float: S1,
    /// Standing on a support: in flight the knees and shoulders let go of the arc gradually.
    firm: S1,
    /// Getting up from a crouch after a fall.
    low: S1,
    grab_kind: Grab,
    grab_side: usize,
    grab_count: u32,
    roll_was: f32,
    roll_rate: S1,
    prick: Option<Prick>,
    prick_rest: f32,
    /// Pushes with the poles: phase and weight.
    skate: f32,
    skate_w: S1,
    push_tip: [Option<Vec3>; 2],
    /// The poles are stuck in beside the skier while standing.
    stand_tip: [Option<Vec3>; 2],
    cheer: S1,
    cheered: f32,
    aims: [Aim; 2],
}

impl Skier {
    pub fn new(ride: &Ride) -> Self {
        let idle = if ride.parked { 1.0 } else { 0.0 };
        let s = RIDE.mix(IDLE, idle);
        let hand = |k: f32| S3::at(Vec3::new(-s.hand.z, s.hand.y, s.hand.x * k));
        let edge = S1::at(ride.lean_roll());
        Self {
            time: 0.0,
            flex: S1::at(s.flex),
            chest: S1::default(),
            hips: S1::default(),
            side: S1::default(),
            counter: S1::default(),
            leg: S1::at(ride.leg + 0.14),
            back: S1::at(0.13),
            calm: ride.heading,
            half: S1::at(lerp(HALF, WEDGE.0, ride.plough)),
            lead: S1::default(),
            skis: [Ski { edge, ..Ski::default() }; 2],
            knee: [S1::default(); 2],
            hands: [hand(1.0), hand(-1.0)],
            elbow: [Vec3::new(0.8, -0.6, 0.0); 2],
            wrist: [hand(1.0), hand(-1.0)],
            look: S3::at(ride.heading),
            eyes: ride.pos + ride.up * 1.5,
            head: SQ { q: Quat::IDENTITY, w: Vec3::ZERO },
            air: S1::default(),
            land: S1::default(),
            load: S1::default(),
            pop: S1::default(),
            idle: S1::at(idle),
            grab: S1::default(),
            ball: S1::default(),
            open: S1::default(),
            rail: S1::default(),
            tilt: S1::default(),
            stagger: S1::default(),
            bend: S1::default(),
            skid: S1::default(),
            float: S1::default(),
            firm: S1::at(1.0),
            low: S1::default(),
            grab_kind: Grab::Safety,
            grab_side: 0,
            grab_count: 0,
            roll_was: ride.lean_roll(),
            roll_rate: S1::default(),
            prick: None,
            prick_rest: 0.0,
            skate: 0.0,
            skate_w: S1::default(),
            push_tip: [None; 2],
            stand_tip: [None; 2],
            cheer: S1::default(),
            cheered: 0.0,
            aims: [Aim::default(); 2],
        }
    }
    pub fn grab_weight(&self) -> f32 {
        self.grab.x
    }
    pub fn grab_kind(&self) -> crate::Grab {
        match self.grab_kind {
            Grab::Safety => crate::Grab::Safety,
            Grab::Nose => crate::Grab::Nose,
            Grab::Tail => crate::Grab::Tail,
        }
    }
    pub fn next_grab(&mut self) {
        self.grab_count += 1;
    }
    /// Rising from a deep crouch.
    pub fn crouched(&mut self) {
        self.low = S1::at(1.0);
    }
    pub fn aims(&self) -> [Aim; 2] {
        self.aims
    }
    pub fn bend(&self) -> f32 {
        self.bend.x.clamp(-0.05, 0.12)
    }

    pub fn step(&mut self, world: &World, ride: &Ride, input: &Input, relax: bool, dt: f32) -> Rig {
        self.time += dt;
        let t = self.time;
        let fl = ride.flight.as_ref();
        let speed = ride.speed();
        let roll = ride.lean_roll();
        let snowy = fl.is_none() && ride.slide.is_none();

        // --- style weights ---
        let rest = ride.parked || (speed < 0.8 && fl.is_none() && ride.brake > 0.2);
        let idle = self.idle.step(if rest { 1.0 } else { 0.0 }, 5.0, 1.0, dt).clamp(0.0, 1.0);
        let (air_to, land_to) = match fl {
            Some(f) => (smooth((f.total - 0.18) / 0.4), smooth((0.42 - f.left) / 0.3) * smooth((f.total - 0.3) / 0.4)),
            None => (0.0, smooth((0.30 - ride.ground_time) / 0.3) * self.land.x.min(1.0)),
        };
        let air = self.air.step(air_to, 9.0, 1.0, dt).clamp(0.0, 1.0);
        let land = self.land.step(land_to, 10.0, 1.0, dt).clamp(0.0, 1.0);
        let load = self.load.step(smooth(ride.crouch_time / 0.16), 10.0, 1.0, dt).clamp(0.0, 1.0);
        let pop = self.pop.step(if ride.popping > 0.0 || fl.is_some_and(|f| f.popped && f.time < 0.14) { 1.0 } else { 0.0 }, 13.0, 1.0, dt).clamp(0.0, 1.0);
        let grabbing = input.grab && fl.is_some_and(|f| f.left > 0.32 && f.total > 0.55 && f.time > 0.08);
        if grabbing && self.grab.x < 0.03 && self.grab.v <= 0.05 {
            self.grab_count += 1;
            self.grab_side = (self.grab_count % 2) as usize;
            self.grab_kind = if fl.is_some_and(|f| f.goal > 0.0) {
                Grab::Safety
            } else if input.pitch > 0.5 {
                Grab::Nose
            } else if input.pitch < -0.5 {
                Grab::Tail
            } else {
                Grab::Safety
            };
        }
        let grab = self.grab.step(if grabbing { 1.0 } else { 0.0 }, if grabbing { 10.0 } else { 7.0 }, 1.0, dt).clamp(0.0, 1.0);
        let flip = fl.filter(|f| f.flipping());
        let ball = self.ball.step(flip.map_or(0.0, |f| f.tuck), 14.0, 1.0, dt).clamp(0.0, 1.0);
        let open = self.open.step(flip.map_or(0.0, |f| smooth((1.9 - f.rem) / 1.2)), 10.0, 1.0, dt).clamp(0.0, 1.0);
        let rail = self.rail.step(if ride.slide.is_some() { 1.0 } else { 0.0 }, 9.0, 1.0, dt).clamp(0.0, 1.0);
        let tilt = self.tilt.step(ride.slide.map_or(0.0, |s| s.tilt.x + 0.12 * s.tilt.v), 14.0, 0.8, dt);
        let across = ride.slide.map_or(0.0, |s| s.across());
        let low = self.low.step(0.0, 3.6, 1.0, dt).clamp(0.0, 1.0);
        let plough = ride.plough * (1.0 - air) * (1.0 - rail);
        let drift = ortho(ride.fwd, ride.base).dot(ride.heading).clamp(-1.0, 1.0).acos();
        let skid = self.skid.step(if snowy { smooth((drift - 0.35) / 0.6) * smooth(speed / 3.0) } else { 0.0 }, 9.0, 1.0, dt).clamp(0.0, 1.0);
        self.cheered = if relax && ride.parked { self.cheered + dt } else { 0.0 };
        let cheer = self.cheer.step(if relax && ride.parked && (0.35..3.1).contains(&self.cheered) { 1.0 } else { 0.0 }, 6.5, 0.8, dt).clamp(0.0, 1.05);
        // The speed of the transition: it tells when a new arc begins.
        let rate = self.roll_rate.step(((roll - self.roll_was) / dt).clamp(-9.0, 9.0), 40.0, 1.0, dt);
        self.roll_was = roll;

        // --- style ---
        let deep = smooth(roll.abs() / 0.75);
        let tuck = smooth(ride.tuck) * (1.0 - 0.75 * deep);
        let mut s = RIDE.mix(CARVE, deep);
        s = s.mix(TUCK, tuck * smooth((speed - 5.0) / 6.0));
        s = s.mix(PLOUGH, plough * (1.0 - idle));
        s = s.mix(SKID, skid);
        s = s.mix(AIR, air);
        if rail > 0.001 {
            s = s.mix(BEAM, rail);
        }
        let skating = self.skate(world, ride, speed, dt);
        s = s.mix(skating.0, skating.1);
        s = s.mix(LOAD, load);
        s = s.mix(POP, pop);
        s = s.mix(LAND, land);
        s = s.mix(IDLE, idle);
        if let Some(f) = flip {
            let local = frame(ride.up, ride.fwd).inverse() * f.whirl;
            let mut w = SWING;
            w.flex += 0.40 * (local.x / 7.0).clamp(-1.0, 1.0);
            s = s.mix(w, smooth((0.9 - f.turned) / 0.7) * (1.0 - ball));
        }
        s = s.mix(BALL, ball);
        s = s.mix(OPENED, open * (1.0 - ball));
        let (grab_pitch, grab_flex) = self.grab_kind.tweak();
        s.flex = lerp(s.flex, grab_flex - 0.70 * ball, grab);
        s = s.mix(CHEER, cheer);

        // --- liveliness ---
        let breath = (t * 1.65).sin();
        s.flex += 0.014 * breath * (0.4 + idle) + 0.45 * low;
        let chatter = smooth(speed / 14.0) * if snowy { 1.0 } else { 0.0 };
        s.flex += 0.022 * wobble(t * 1.7, 9.0) * chatter;
        let buzz = if snowy { smooth((speed - 16.0) / 10.0) * lerp(0.6, 1.0, ride.snow.groomed) } else { 0.0 };
        let hum = (t * 71.0).sin() * (0.7 + 0.3 * wobble(t * 3.0, 2.0)) * buzz;
        self.stagger.v += ride.bump.length().min(6.0) * 2.2 * dt * 6.0;
        let stagger = self.stagger.step(0.0, 7.0, 0.28, dt).clamp(-0.5, 0.5);
        let mut lean_side = idle * 0.03 * wobble(t * 0.45, 2.0) + 0.028 * wobble(t * 2.1, 5.0) * chatter + stagger * 0.5;
        if ride.slide.is_some() {
            // On a rail the torso leans against the tilt.
            lean_side += 0.7 * tilt.clamp(-0.6, 0.6) * (1.0 - across);
            s.flex += 0.5 * tilt.clamp(-0.6, 0.6) * across * ride.fwd.dot(ride.heading.cross(ride.base)).signum();
        }

        // The whole side reaches for the ski: the shoulder drops, and the pelvis does not sink to
        // the raised foot.
        let reach = match self.grab_kind {
            Grab::Safety => 0.75,
            Grab::Nose => 0.0,
            Grab::Tail => 0.20,
        };
        let reach = reach * grab * (1.0 - ball) * if self.grab_side == 0 { 1.0 } else { -1.0 };

        // --- separation of the upper and lower body ---
        let body = frame(ride.up, ride.fwd) * Quat::from_rotation_y(FRAC_PI_2);
        let hold = if fl.is_some() { 0.0 } else { 1.0 };
        let firm = self.firm.step(hold, 13.0, 1.0, dt);
        let turn = Quat::from_axis_angle(ride.base, -ride.yaw_rate * dt * (1.0 - hold));
        self.calm = turn * self.calm;
        self.calm = norm_or(self.calm + (ride.heading - self.calm) * ease(lerp(1.9, 5.0, skid.max(1.0 - hold)), dt), ride.heading);
        let calm = ortho(self.calm, ride.base);
        let twist = ride.fwd.cross(calm).dot(ride.base).atan2(ride.fwd.dot(calm));
        let loose = 1.0 - 0.9 * grab.max(ball);
        let lag = soft_cap(soft_cap(twist, 0.62, 0.95), -0.62, -0.95);
        let mut chest_to = if fl.is_some() { -(ride.yaw_rate * 0.10).clamp(-0.5, 0.5) * loose + lag * 0.35 * loose } else { lag * (1.0 - 0.3 * tuck) };
        // The wind-up for a spin and the look of the shoulders into the start of the arc.
        chest_to += 0.50 * input.steer * load * (1.0 - air);
        chest_to -= 0.14 * ride.steer * firm * smooth(speed / 4.0) * (1.0 - rail);
        chest_to += stagger * 0.3;
        let chest = self.chest.step(chest_to, 9.5, 0.8, dt);
        let hips = self.hips.step(chest_to * 0.45, 8.0, 0.9, dt);

        // --- torso height ---
        let mut high = ride.leg + lerp(0.07, 0.145, smooth((ride.leg - 0.42) / 0.25)) + 0.008 * hum - 0.30 * low;
        high = lerp(high, 0.86 + 0.006 * breath, idle * (1.0 - low));
        high -= skating.2;
        let tight = grab.max(ball);
        // In a grab one ski is already raised to the hands: the pelvis sits less, otherwise the
        // knee has nowhere to go.
        let room = if self.grab_kind == Grab::Nose { 0.0 } else { 0.045 } * grab * (1.0 - ball);
        high = soft_cap(soft_cap(high, 0.80, 0.872), lerp(0.58, 0.48, ball) + room, lerp(0.50, 0.40, ball) + room);
        let high = self.leg.step(high, 48.0, 1.0, dt);
        let squat = (0.82 - high).max(0.0);
        let flex = self.flex.step(s.flex + 0.85 * squat * (1.0 - 0.8 * tight), 10.0, 0.85, dt);
        let side = self.side.step(lean_side, 8.0, 0.8, dt);
        // Angulation: the legs lie in the arc, the torso is closer to the vertical.
        let counter = self.counter.step(roll * lerp(0.42, 0.0, air), 9.0, 0.9, dt);
        let q_hips = body * Quat::from_rotation_x(counter * 0.3) * Quat::from_rotation_y(hips) * Quat::from_rotation_z(flex * (0.45 - 0.09 * tight)) * Quat::from_rotation_x(side * 0.35);
        let mut q_chest = body * Quat::from_rotation_x(counter) * Quat::from_rotation_y(chest) * Quat::from_rotation_z(flex) * Quat::from_rotation_x(side + reach);

        // The shin leans forward as far as the boot allows; this tells where the pelvis sits.
        let shin = lerp(0.24, 0.52, smooth((0.88 - high) / 0.36));
        let rise = (high - ANKLE - 0.02 - SHIN * shin.cos()).clamp(-THIGH, THIGH);
        let sit = (THIGH * THIGH - rise * rise).max(0.0).sqrt() - SHIN * shin.sin() + 0.045 + 0.05 * tight + 0.07 * deep;
        let back = self.back.step(sit, 16.0, 1.0, dt);

        // --- skis ---
        let left = ride.base.cross(ride.fwd);
        let gap = lerp(HALF + 0.025 * smooth((speed - 10.0) / 12.0) + 0.035 * deep, WEDGE.0, plough);
        let gap = lerp(lerp(gap, 0.105, air), 0.16, rail * across.max(0.3));
        let half = self.half.step(lerp(gap, 0.10 + 0.012 * grab, tight), 11.0, 1.0, dt);
        // The inner ski is pushed forward.
        let lead = self.lead.step(0.08 * (roll * 1.6).tanh() * (1.0 - air) * (1.0 - plough) + 0.045 * air * (1.0 - tight), 10.0, 1.0, dt);
        // The ripples and small bumps of the snow are drawn by the renderer, and the physics does not
        // know their heights: in powder the ski rides slightly higher.
        let float = self.float.step(if snowy { 0.012 + 0.020 * smooth(ride.snow.powder / 0.5) } else { 0.0 }, if ride.slide.is_some() { 34.0 } else { 12.0 }, 1.0, dt);
        let mid = ride.pos + ride.base * (0.015 + float);
        let pelvis = mid + ride.up * high + body * Vec3::new(back, 0.0, 0.02 * idle * wobble(t * 0.45, 2.0));
        let grab_ski = self.grab_side;
        let mut skis = [(Vec3::ZERO, Quat::IDENTITY); 2];
        for (i, k) in [1.0f32, -1.0].into_iter().enumerate() {
            let ski = &mut self.skis[i];
            let yaw = ski.yaw.step(-k * WEDGE.1 * plough + 0.03 * k * air * (1.0 - tight), 11.0, 1.0, dt);
            let dir = Quat::from_axis_angle(ride.base, yaw) * ride.fwd;
            // The tip is raised by moving the foot forward: the boot does not let the ankle simply
            // bend.
            let at = ride.pos + left * (k * half) - ride.fwd * (k * lead) + ride.fwd * (0.22 * grab_pitch.max(0.0) * grab);
            let up = |p: Vec3| (surface(world, p.x, p.z).0 - ride.pos).dot(ride.base);
            let (mut floor, mut pitch, mut bow) = (up(at), 0.0, 0.0);
            if snowy {
                let (a, b) = (up(at + dir * 0.55), up(at - dir * 0.55));
                pitch = ((a - b) / 1.1).clamp(-0.5, 0.5) + 0.012 + 0.035 * smooth(ride.snow.powder / 0.5);
                bow = ((a + b) * 0.5 - floor).clamp(0.0, 0.10);
                floor = floor.clamp(-0.22, 0.22);
            }
            let free = 0.020 * wobble(t * 2.3, 13.0 + 4.0 * i as f32) * air;
            let to = if ride.slide.is_some() { 0.0 } else if snowy { floor + bow } else { free + if i == grab_ski { lerp(0.15, 0.135, ball) * grab } else { 0.0 } };
            let mut h = ski.high.step(to, if snowy { 60.0 } else if ride.slide.is_some() { 34.0 } else { 16.0 }, 1.0, dt);
            // The snow does not let a ski below itself; upside down and far from it this rule does
            // not apply.
            let floor = if snowy { floor } else { floor.min(0.15) - 2.0 * (1.0 - smooth((ride.base.y - 0.5) / 0.3)) };
            if ride.slide.is_none() && h < floor - 0.02 {
                h = floor - 0.02;
                ski.high.x = h;
            }
            if !snowy && ride.slide.is_none() {
                // In flight the tips are raised, in a grab the ski is pulled to the hand; near the snow
                // both lie along the slope.
                let near = fl.map_or(1.0, |f| smooth((0.35 - f.left) / 0.25));
                let pop = if fl.is_some_and(|f| f.popped && f.time < 0.22) { 0.20 } else { 0.0 };
                pitch = (0.05 + 0.05 * wobble(t * 1.7, 7.0 * i as f32) + pop) * (1.0 - near) + grab_pitch * grab;
            }
            let pitch = ski.pitch.step(pitch, if snowy { 34.0 } else { 13.0 }, 1.0, dt);
            // The boot is stiff sideways: the edge is whatever the leg makes it from the pelvis to
            // the ski.
            let hip = pelvis + q_hips * (bind_vec(Bone::Pelvis, LEGS[i].0));
            let (o, right) = (hip - at - ride.base * h, dir.cross(ride.base));
            let leg = o.dot(right).atan2(o.dot(ride.base).max(0.05));
            let knees = 0.10 * (roll / 0.3).tanh() * firm * (1.0 - rail);
            let flat = if ride.slide.is_some() { 0.0 } else { 1.0 };
            let edge = ski.edge.step(((leg + knees) * flat).clamp(-1.15, 1.15), 30.0, 1.0, dt);
            let q = frame(ride.base, dir) * Quat::from_rotation_x(-pitch) * Quat::from_rotation_z(edge);
            skis[i] = (at + ride.base * (h + 0.015 + 0.043 * edge.sin().abs() + float), q * Quat::from_rotation_y(FRAC_PI_2));
        }
        let bend = 0.050 * (ride.load - 0.4).clamp(-0.4, 2.5) * smooth(ride.edge.x.abs() / 0.7) * hold + if ride.popping > 0.0 { 0.04 } else { 0.0 };
        self.bend.step(bend, 25.0, 0.4, dt);

        // --- knees: forward along the skis and into the arc ---
        let out = 0.10 - 0.16 * plough;
        let into = -0.30 * roll.clamp(-0.8, 0.8) * firm;
        let q_knee = body * Quat::from_rotation_y(hips * 0.3);
        let mut rig = Rig {
            board_p: mid,
            board_q: frame(ride.base, ride.fwd) * Quat::from_rotation_z(ride.edge.x),
            pelvis,
            local: [Quat::IDENTITY; BONES],
            knee: std::array::from_fn(|i| {
                let k = [1.0f32, -1.0][i];
                // The arm reaches the ski outside the knee, so on its side the knee points inwards.
                let out = if i == self.grab_side { lerp(out, if self.grab_kind == Grab::Nose { 0.05 } else { lerp(-0.32, -0.23, ball) }, grab) } else { out };
                q_knee * Vec3::new(-1.0, 0.1, out * k + into)
            }),
            skis: Some(skis),
        };
        rig.local[Bone::Pelvis as usize] = q_hips;
        rig.bend_spine(q_chest);
        let straight = rig.knee;
        let mut apart = [0.0; 2];
        let give = (0.55 * tight).max(0.5 * low);
        let mut room = [1.0; 2];
        room[self.grab_side] = 1.0 - 0.6 * grab;
        for _ in 0..6 {
            let up = rig.clear_knees(q_chest, &straight, &mut apart, give, room);
            q_chest = up * q_chest;
            rig.bend_spine(q_chest);
        }
        for (i, now) in self.knee.iter_mut().enumerate() {
            rig.knee[i] = rig.splay(i, straight[i], now.step(apart[i], 45.0, 1.0, dt)).0;
        }

        self.head(&mut rig, ride, q_chest, idle, ball, dt);
        self.prick(world, ride, roll, rate, speed, load.max(tuck).max(skid).max(plough), dt);
        self.arms(world, ride, &mut rig, s, (body, q_chest), Pull { counter, chest, roll, idle, cheer, grab, rail, tilt, across, chatter, hum, stagger, skating: skating.1 }, dt);
        rig
    }

    /// At low speed the skier speeds up with pushes of both poles. Returns the pose, its weight and
    /// the crouch of the follow-through.
    fn skate(&mut self, world: &World, ride: &Ride, speed: f32, dt: f32) -> (Style, f32, f32) {
        let on = !ride.parked && ride.flight.is_none() && ride.slide.is_none() && !ride.crouch && ride.popping <= 0.0 && ride.brake < 0.1 && ride.plough < 0.3 && speed < 5.6 && ride.fwd.dot(ride.heading) > 0.8;
        let w = self.skate_w.step(if on { 1.0 } else { 0.0 }, 8.0, 1.0, dt).clamp(0.0, 1.0);
        if w < 0.02 && !on {
            self.skate = 0.0;
            self.push_tip = [None; 2];
            return (RIDE, 0.0, 0.0);
        }
        self.skate = (self.skate + dt / 1.05).fract();
        let u = self.skate;
        // Swing, push, return.
        let k = if u < 0.34 { 0.0 } else if u < 0.72 { smooth((u - 0.34) / 0.38) } else { 1.0 - smooth((u - 0.72) / 0.28) };
        let left = ride.base.cross(ride.fwd);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let set = on && (0.30..0.72).contains(&u);
            self.push_tip[i] = match self.push_tip[i] {
                Some(p) if set && (p - ride.pos).dot(ride.fwd) > -0.95 => Some(p),
                None if set && u < 0.40 => {
                    let p = ride.pos + ride.fwd * 0.28 + left * (s * 0.42);
                    Some(surface(world, p.x, p.z).0)
                }
                _ => None,
            };
        }
        (REACH_OUT.mix(PUSHED, k), w, 0.10 * k * w)
    }

    /// A plant: before the edge change the pole on the side of the new arc goes forward, touches the snow
    /// and stays behind.
    #[allow(clippy::too_many_arguments)]
    fn prick(&mut self, world: &World, ride: &Ride, roll: f32, rate: f32, speed: f32, busy: f32, dt: f32) {
        self.prick_rest = (self.prick_rest - dt).max(0.0);
        let snowy = ride.flight.is_none() && ride.slide.is_none();
        let next = roll + 0.20 * rate;
        if self.prick.is_none() && self.prick_rest == 0.0 && snowy && busy < 0.4 && speed > 4.5 && roll * next < 0.0 && rate.abs() > 0.8 && ride.steer * rate > 0.25 * rate.abs() {
            // The lean will go right, so it is the right pole.
            self.prick = Some(Prick { side: if next > 0.0 { 1 } else { 0 }, t: 0.0, tip: None, done: false });
            self.prick_rest = 0.75;
        }
        let Some(p) = &mut self.prick else { return };
        p.t += dt;
        let k = if p.side == 0 { 1.0 } else { -1.0 };
        if !p.done && p.tip.is_none() && p.t > 0.17 {
            // A point ahead and to the side, with a lead for the speed: the tip meets the snow
            // instead of dragging.
            let left = ride.base.cross(ride.fwd);
            let q = ride.pos + ride.heading * (0.62 + 0.012 * speed) + left * (k * 0.50);
            p.tip = Some(surface(world, q.x, q.z).0);
        }
        if let Some(tip) = p.tip
            && (tip - ride.pos).dot(ride.heading) < -0.25
        {
            p.tip = None;
            p.done = true;
        }
        if !snowy || busy > 0.6 || p.t > 0.62 {
            self.prick = None;
        }
    }

    fn head(&mut self, rig: &mut Rig, ride: &Ride, q_chest: Quat, idle: f32, ball: f32, dt: f32) {
        let t = self.time;
        let fl = ride.flight.as_ref();
        let speed = ride.speed();
        let lead = ride.path_rate.clamp(-1.2, 1.2) * 0.5;
        let lead = (lead + 0.34 * ride.steer * if fl.is_some() { 0.0 } else { smooth(speed / 4.0) }).clamp(-0.9, 0.9);
        let mut gaze = Quat::from_axis_angle(ride.base, -lead) * ride.heading;
        gaze += Vec3::Y * 0.06;
        let front = q_chest * -Vec3::X;
        if let Some(f) = fl {
            gaze = norm_or(ride.vel, gaze) - Vec3::Y * 0.1;
            let ahead = Quat::from_axis_angle(ride.up, -(ride.yaw_rate * 0.16).clamp(-0.9, 0.9)) * front;
            gaze = gaze.lerp(ahead, smooth((ride.yaw_rate.abs() - 1.5) / 2.0));
            if f.flipping() {
                let over = norm_or(f.whirl.cross(ride.up), front) * 0.9 + front * 0.6 - ride.up * 0.25 * ball;
                gaze = norm_or(over, front).lerp(norm_or(f.spot - self.eyes, ride.heading), smooth((3.6 - f.rem) / 1.4));
            }
        }
        if idle > 0.01 {
            let slow = |seed: f32| {
                let u = t * 0.21 + seed;
                let k = u.floor();
                let h = |k: f32| ((k * 12.9898 + seed * 78.2).sin() * 43758.547).fract();
                lerp(h(k), h(k + 1.0), smooth((u - k) * 3.5))
            };
            let look = Quat::from_rotation_y(slow(1.0) * 0.8) * ortho(ride.fwd, Vec3::Y) + Vec3::Y * (0.10 * slow(4.0) - 0.05);
            gaze = norm_or(gaze, look).lerp(look, idle);
        }
        self.eyes = rig.torso() + q_chest * Vec3::Y * 0.4;
        let gaze = self.look.step(norm_or(gaze, ride.heading), 11.0, 1.0, dt);
        let head_up = norm_or(Vec3::Y * if fl.is_some_and(|f| f.flipping()) { 0.15 } else { 0.75 } + q_chest * Vec3::Y * 0.45, ride.up);
        let want = Quat::from_mat3(&basis(-norm_or(gaze, front), head_up)).normalize();
        let rel = self.head.step(soft_limit_angle(q_chest.inverse() * want, 1.50), 13.0, 7.0, dt);
        let neck = Quat::IDENTITY.slerp(rel, 0.38);
        rig.local[Bone::Neck as usize] = neck;
        rig.local[Bone::Head as usize] = neck.inverse() * rel;
    }

    #[allow(clippy::too_many_arguments)]
    fn arms(&mut self, world: &World, ride: &Ride, rig: &mut Rig, s: Style, (body, q_chest): (Quat, Quat), w: Pull, dt: f32) {
        let t = self.time;
        let fl = ride.flight.as_ref();
        let jolt = body.inverse() * (ride.push - ride.up * G);
        let jolt = if fl.is_some() { Vec3::Y * 2.0 } else { -jolt.clamp_length_max(30.0) };
        let base = rig.torso();
        let legs = rig.legs();
        let left = ride.base.cross(ride.fwd);
        // The arms follow the shoulders but stay more level than the torso.
        let follow = body * Quat::from_rotation_x(w.counter * 0.7) * Quat::from_rotation_y(w.chest * 0.85);
        for (i, arm) in ARMS.iter().enumerate() {
            let sh = if i == 0 { 1.0f32 } else { -1.0 };
            let (mut hand, mut pole) = (s.hand, s.pole);
            // In an arc the inner hand is higher and the outer one slightly ahead.
            let inner = (-w.roll * sh / 0.8).clamp(-1.0, 1.0);
            hand += Vec3::new(0.0, 0.085 * inner.max(0.0), 0.045 * (-inner).max(0.0)) * (1.0 - w.cheer);
            if w.rail > 0.001 {
                // The arms catch the tilt: one up, the other down; right at the edge they wave.
                let lean = w.tilt.clamp(-0.6, 0.6) * lerp(1.0, (ride.fwd.dot(ride.heading.cross(ride.base))).signum() * 0.4, w.across);
                let wave = smooth((w.tilt.abs() - 0.18) / 0.3) * (t * 15.0).sin() * 0.14;
                hand.y += (0.75 * lean * sh + wave * sh).clamp(-0.28, 0.36) * w.rail;
                pole.y += 0.8 * (lean * sh).max(0.0) * w.rail;
            }
            hand.y += 0.012 * w.hum * sh + w.stagger.abs() * if i == 0 { 0.35 } else { 0.45 };
            let mut quick = 9.0;
            let mut tip = self.push_tip[i];
            if let Some(p) = self.prick.filter(|p| p.side == i) {
                let k = smooth(p.t / 0.16) * smooth((0.62 - p.t) / 0.26);
                hand = hand.lerp(PRICK, k);
                pole = pole.lerp(Vec3::new(0.18, -0.90, 0.38), smooth(p.t / 0.13) * if p.done { 0.0 } else { 1.0 });
                tip = p.tip;
                quick = 15.0;
            }
            if w.skating > 0.3 {
                quick = 13.0;
            }
            if fl.is_some_and(|f| f.flipping()) || w.cheer > 0.1 {
                quick = 12.0;
            }
            let chatter = w.chatter;
            let sway = Vec3::new(wobble(t * 1.3, 11.0 + i as f32), wobble(t * 1.9, 21.0 + i as f32), 0.0) * 0.022 * (0.4 + chatter);
            let state = &mut self.hands[i];
            state.v += jolt * (0.36 * dt);
            let k = t * (9.0 + 4.0 * i as f32);
            let rough = chatter * (0.35 + 0.65 * ride.snow.groomed + ride.snow.rock) * 5.0;
            state.v += Vec3::new(0.4 * wobble(k, 31.0 + i as f32), wobble(k * 1.2, 41.0 + i as f32), 0.0) * (rough * dt);
            let off = state.step(Vec3::new(-hand.z, hand.y, hand.x * sh) + sway, quick, 0.62, dt);
            let shrug = Quat::from_rotation_x(-sh * (0.30 * off.y + 0.06).clamp(-0.06, 0.2));
            let q_sh = q_chest * shrug;
            let root = base + q_chest * (BIND[arm.shoulder as usize] - BIND[Bone::Chest as usize]) + q_sh * bind_vec(arm.shoulder, arm.upper);
            let mut target = root + follow * off;
            let mut elbow = q_chest * Vec3::new(0.75, -0.45, 0.30 * sh) + body * Vec3::new(0.15, -0.45, 0.10 * sh);

            // Standing, leaning on the poles: the hand hangs above the planted tip.
            let lean_on = w.idle * (1.0 - w.cheer.min(1.0));
            self.stand_tip[i] = if lean_on > 0.6 {
                Some(self.stand_tip[i].unwrap_or_else(|| {
                    // From the shoulders, not from the skis: after a sideways stop the torso faces aside, and the
                    // hand would go into the jacket.
                    let d = follow * Vec3::new(-0.26, 0.0, 0.47 * sh);
                    // But not onto a ski.
                    let side = (d.dot(left) * sh).max(0.30) * sh;
                    let p = ride.pos + left * side + ride.fwd * d.dot(ride.fwd);
                    surface(world, p.x, p.z).0
                }))
            } else {
                None
            };
            if let Some(p) = self.stand_tip[i] {
                let up = norm_or(target - p, Vec3::Y);
                let k = smooth((lean_on - 0.6) / 0.4);
                target = target.lerp(p + up * (REACH - 0.02), k);
                tip = Some(p);
            }
            let grabs = if i == self.grab_side { w.grab } else { 0.0 };
            if grabs > 0.001 {
                let (p, q) = rig.skis.unwrap()[i];
                let g = self.grab_kind.hold();
                let hold = p + q * Vec3::new(-g.x, g.y, g.z * sh);
                let over = (grabs * PI).sin();
                target = target.lerp(hold, smooth(grabs / 0.85)) + q_chest * Vec3::new(-0.06, 0.10, 0.12 * sh) * over;
                elbow = elbow.lerp(q_chest * Vec3::new(0.2, 0.2, sh), grabs);
                pole = pole.lerp(Vec3::new(0.75, 0.25, -0.60), grabs);
            } else if w.grab > 0.001 {
                // The free arm goes up and to the side.
                target = target.lerp(root + follow * Vec3::new(-0.06, 0.14, 0.40 * sh), w.grab);
                pole = pole.lerp(Vec3::new(0.8, 0.2, -0.5), w.grab);
            }
            let held = self.wrist[i].step(body.inverse() * (target - root), 30.0, 1.0, dt);
            self.wrist[i].v = self.wrist[i].v.clamp_length_max(4.2);
            let target = root + body * held;
            let ground = world.height(target.x, target.z);
            let target = Vec3::new(target.x, ground + soft_cap(target.y - ground, 0.20, 0.08), target.z);
            let reach = bind_vec(arm.upper, arm.fore).length() + bind_vec(arm.fore, arm.hand).length();
            let axis = norm_or(target - root, -Vec3::Y);
            let far = (target - root).length();
            let target = root + axis * soft_cap(soft_cap(far, reach * 0.87, reach * 0.97), 0.30, 0.21);
            let now = ortho(q_chest * self.elbow[i], axis);
            let want = clear_arm(root, target, arm, ortho(elbow, axis), &legs);
            let turn = axis.dot(now.cross(want)).atan2(now.dot(want));
            let bent = Quat::from_axis_angle(axis, (turn * ease(12.0, dt)).clamp(-7.0 * dt, 7.0 * dt)) * now;
            self.elbow[i] = q_chest.inverse() * bent;
            let (qu, qf) = arm_ik(arm, root, target, bent);
            rig.local[arm.shoulder as usize] = shrug;
            rig.local[arm.upper as usize] = q_sh.inverse() * qu;
            rig.local[arm.fore as usize] = qu.inverse() * qf;
            self.aims[i] = Aim { dir: norm_or(follow * Vec3::new(-pole.z, pole.y, pole.x * sh), -Vec3::Y), tip };
        }
    }
}

/// What pulls the arms in this step.
#[derive(Clone, Copy)]
struct Pull {
    counter: f32,
    chest: f32,
    roll: f32,
    idle: f32,
    cheer: f32,
    grab: f32,
    rail: f32,
    tilt: f32,
    across: f32,
    chatter: f32,
    hum: f32,
    stagger: f32,
    skating: f32,
}
