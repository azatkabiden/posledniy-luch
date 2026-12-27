//! Physics of riding and flight: the board as an edge on snow, the rider as a mass on leg
//! suspension.
//!
//! The snow force always points along the lean of the body, so lean and arc agree physically: the
//! player controls the lean, the lean calls for a side force, the edge provides it, and the
//! trajectory bends.
use crate::Input;
use crate::math::*;
pub use crate::air::Flight;
use crate::grind::{Rails, Slide};
use crate::obstacles::{Hazards, contact};
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BOARD_SIDECUT_RADIUS, BOARD_WAIST};
use core3d::scene::World;
use std::f32::consts::TAU;

pub const G: f32 = 9.81;
pub const MASS: f32 = 82.0;
/// Leg length (pelvis above the board): the limit, the calm stance, the crouch.
pub const LEG_MAX: f32 = 0.86;
pub const LEG_RIDE: f32 = 0.71;
pub const LEG_TUCK: f32 = 0.49;
pub const LEG_LOAD: f32 = 0.47;
pub const LEG_MIN: f32 = 0.38;
/// Half of the working edge.
pub const HALF_EDGE: f32 = 0.60;
/// The greatest body lean in an arc at full steering, rad: in powder and on corduroy.
const LEAN_MAX: [f32; 2] = [0.84, 0.97];
pub const AIR_DENSITY: f32 = 1.05;
/// Ice: the edge holds less and the board drifts noticeably in an arc, but all of it is smooth and the same on
/// every metre. The ice is asked for less than it can give, so it never lets go: the arc is only wider.
const ICE_GRIP: f32 = 0.70;
const ICE_LEAN: f32 = 0.52;
const ICE_SLIP: f32 = 0.030;
const ICE_GLIDE: f32 = 0.009;
const ICE_AIR: f32 = 0.38;

/// The snow under the board, smoothed over time.
#[derive(Clone, Copy, Default, Debug)]
pub struct Snow {
    pub groomed: f32,
    /// The depth of loose snow, m.
    pub powder: f32,
    pub rock: f32,
    pub ice: f32,
}

#[derive(Clone, Debug)]
pub struct Ride {
    /// The centre of the board on the surface of the snow.
    pub pos: Vec3,
    pub vel: Vec3,
    /// The point of mass: on snow above the board along the normal, in the air along the body axis.
    pub mass: Vec3,
    /// The normal of the board's base without edging.
    pub base: Vec3,
    pub base_rate: Vec3,
    /// The body axis from the board to the pelvis.
    pub up: Vec3,
    pub up_v: Vec3,
    /// The direction of the board's nose.
    pub fwd: Vec3,
    /// Yaw rate, + right along the way.
    pub yaw_rate: f32,
    pub leg: f32,
    pub leg_v: f32,
    pub edge: S1,
    /// +1 riding nose first, -1 switch.
    pub dir: f32,
    /// The unit direction of motion along the slope.
    pub heading: Vec3,
    pub snow: Snow,
    pub load: f32,
    pub depth: f32,
    /// The speed of slipping towards the toes.
    pub skid: f32,
    /// The acceleration the snow gives now (for the animation), m/s².
    pub push: Vec3,
    pub path_rate: f32,
    pub parked: bool,
    pub flight: Option<Flight>,
    /// Riding a rail.
    pub slide: Option<Slide>,
    /// Which rail was left and how long ago, s.
    pub last_rail: (usize, f32),
    pub off_rail: f32,
    /// Got onto a rail after a flip or roll.
    pub landed: bool,
    /// Climbing over something lying: how much longer to reach forward, s.
    climb: f32,
    /// How long on the snow since the last flight.
    pub ground_time: f32,
    /// The player's steering, slightly smoothed; it also winds up the shoulders and the gaze in
    /// advance.
    pub steer: f32,
    /// Rocking from edge to edge while the player simply rides straight.
    sway: f32,
    sway_t: f32,
    pub crouch: bool,
    /// Whether there was a tuck before the jump: then "forward" does not mean a flip.
    pub(crate) was_tucked: bool,
    pub crouch_time: f32,
    pub popping: f32,
    pub(crate) pop_steer: f32,
    /// What was pressed at the moment of the pop: flip and roll, -1, 0, 1.
    pub(crate) pop_trick: [f32; 2],
    pub(crate) brake_side: f32,
    pub brake: f32,
    pub tuck: f32,
    pub(crate) spin_momentum: f32,
    /// The landing, m/s, accumulates until the end of the frame.
    pub impact: f32,
    /// The hit against an obstacle, m/s, accumulates until the end of the frame.
    pub crash: f32,
    /// Two skis instead of a board: always tips first, braking with a plough or sideways.
    pub ski: bool,
    /// How far the skis are spread in a plough, 0..1. How to brake is decided when braking starts.
    pub plough: f32,
    plough_to: Option<bool>,
    /// Touched an obstacle: the impulse the animation sees.
    pub bump: Vec3,
}

pub enum Outcome {
    Riding,
    /// Fell: the normal and the strength of the hit (m/s).
    Crash(Vec3),
}

pub fn surface(world: &World, x: f32, z: f32) -> (Vec3, Vec3) {
    let (h, g) = world.near.bspline(core3d::glam::Vec2::new(x, z));
    (Vec3::new(x, h, z), Vec3::new(-g.x, 1.0, -g.y).normalize())
}

impl Ride {
    pub fn new(world: &World, at: Vec3, travel: Vec3, speed: f32, ski: bool) -> Self {
        let (pos, n) = surface(world, at.x, at.z);
        let heading = ortho(travel, n);
        let parked = speed < 0.3;
        // At the start the board stands across the slope, the rider faces downhill, on the heel
        // edge. The skier waits in a plough, tips down.
        let fwd = if parked && !ski { Quat::from_axis_angle(n, 1.25) * heading } else { heading };
        let up = if parked { Vec3::Y } else { n };
        let leg = LEG_RIDE;
        let mut out = Self {
            pos,
            vel: heading * speed,
            mass: pos + n * leg * up.dot(n),
            base: n,
            base_rate: Vec3::ZERO,
            up,
            up_v: Vec3::ZERO,
            fwd,
            yaw_rate: 0.0,
            leg,
            leg_v: 0.0,
            edge: S1::default(),
            dir: 1.0,
            heading,
            snow: Snow::default(),
            load: 1.0,
            depth: 0.0,
            skid: 0.0,
            push: Vec3::ZERO,
            path_rate: 0.0,
            parked,
            flight: None,
            slide: None,
            last_rail: (usize::MAX, 0.0),
            off_rail: 10.0,
            landed: false,
            climb: 0.0,
            ground_time: 10.0,
            steer: 0.0,
            sway: 0.0,
            sway_t: 0.0,
            crouch: false,
            was_tucked: false,
            crouch_time: 0.0,
            popping: 0.0,
            pop_steer: 0.0,
            pop_trick: [0.0; 2],
            brake_side: 0.0,
            brake: 0.0,
            tuck: 0.0,
            spin_momentum: 0.0,
            impact: 0.0,
            crash: 0.0,
            ski,
            plough: if ski && parked { 1.0 } else { 0.0 },
            plough_to: None,
            bump: Vec3::ZERO,
        };
        out.snow = out.sample_snow(world);
        if parked {
            out.edge.x = out.lean_roll();
        }
        out
    }

    /// The board's toe direction in the plane of the slope.
    pub fn toe(&self) -> Vec3 {
        self.fwd.cross(self.base)
    }
    /// The body lean relative to the normal around the board axis, + towards the toes.
    pub fn lean_roll(&self) -> f32 {
        self.up.dot(self.toe()).atan2(self.up.dot(self.base))
    }
    pub fn speed(&self) -> f32 {
        self.vel.length()
    }

    pub(crate) fn sample_snow(&self, world: &World) -> Snow {
        let (s, ice) = world.surface_at(self.pos.x, self.pos.z).split();
        Snow { groomed: s.groomed as f32 / 255.0, powder: s.powder as f32 / 255.0, rock: s.rock as f32 / 255.0, ice: ice as f32 / 255.0 }
    }

    pub fn step(&mut self, world: &World, hazards: &Hazards, rails: &Rails, input: &Input, dt: f32) -> Outcome {
        self.steer += (input.steer.clamp(-1.0, 1.0) - self.steer) * ease(32.0, dt);
        let pitch = input.pitch.clamp(-1.0, 1.0);
        let grounded = self.flight.is_none();
        // While a jump is charging, "back" means a flip, not the brake.
        let brake = if self.crouch || self.popping > 0.0 { 0.0 } else { (-pitch).max(0.0) };
        self.brake += (brake - self.brake) * ease(7.0, dt);
        self.tuck += (pitch.max(0.0) - self.tuck) * ease(5.0, dt);
        let hop = self.climb(world, hazards, dt) || !input.jump && self.hop(world, rails);
        let input = &Input { jump: input.jump || hop, ..*input };
        self.jump_state(input, pitch, grounded, dt);
        self.bump *= 1.0 - ease(6.0, dt);

        if self.slide.is_none() {
            self.meet_rails(rails, input, dt);
        }
        let mut out = if self.slide.is_some() {
            self.step_rail(world, rails, input, dt)
        } else if self.flight.is_none() {
            self.step_ground(world, input, dt)
        } else {
            self.step_air(world, input, dt)
        };
        if let Outcome::Riding = out {
            out = self.collide(world, hazards, rails, dt);
        }
        out
    }

    /// At low speed a lying trunk is not a wall: the rider crouches and jumps over it unaided. Returns whether to
    /// crouch now.
    fn climb(&mut self, world: &World, hazards: &Hazards, dt: f32) -> bool {
        self.climb = (self.climb - dt).max(0.0);
        let speed = Vec3::new(self.vel.x, 0.0, self.vel.z).length();
        let ahead = norm_or(Vec3::new(self.heading.x, 0.0, self.heading.z), Vec3::Z);
        if self.climb > 0.0 && (self.flight.is_some() || self.popping > 0.0) {
            let slow = 2.8 - self.vel.dot(ahead);
            self.vel += ahead * slow.clamp(0.0, 14.0 * dt);
        }
        if speed > 5.0 || self.flight.is_some() || self.slide.is_some() || self.popping > 0.0 || self.brake > 0.3 || self.parked || hazards.live.is_empty() {
            return false;
        }
        let low = |d: f32| {
            let p = self.pos + ahead * d;
            let p = Vec3::new(p.x, world.height(p.x, p.z) + 0.32, p.z);
            let hit = |p: Vec3| hazards.live.iter().any(|(c, v)| v.length_squared() < 1.0 && contact(c, p, 0.16).is_some());
            hit(p) && !hit(p + Vec3::Y * 0.62)
        };
        match (1..11).map(|i| i as f32 * 0.28).find(|&d| low(d)) {
            Some(d) if self.crouch && self.crouch_time > 0.2 && d < 0.8 + 0.34 * speed => {
                self.climb = 0.9;
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    fn jump_state(&mut self, input: &Input, pitch: f32, grounded: bool, dt: f32) {
        if input.jump && grounded {
            if !self.crouch {
                self.was_tucked = self.tuck > 0.4;
            }
            self.crouch = true;
            self.parked = false;
        }
        if self.crouch {
            self.crouch_time += dt;
            // A short press still has time to crouch, otherwise there is nothing to push from.
            if !grounded {
                self.crouch = false;
                self.crouch_time = 0.0;
            } else if !input.jump && self.crouch_time > 0.12 {
                self.crouch = false;
                self.crouch_time = 0.0;
                self.popping = 0.34;
                self.pop_steer = self.steer;
                let pitch = if pitch < -0.6 { -1.0 } else if pitch > 0.6 && !self.was_tucked { 1.0 } else { 0.0 };
                self.pop_trick = [pitch, if input.roll.abs() > 0.5 { input.roll.signum() } else { 0.0 }];
            }
        }
        self.popping = (self.popping - dt).max(0.0);
    }

    fn leg_target(&self) -> f32 {
        if self.crouch {
            return LEG_LOAD;
        }
        if let Some(s) = &self.slide {
            return LEG_RIDE - 0.08 - 0.10 * s.tilt.x.abs();
        }
        let lean = self.up.dot(self.base).clamp(0.3, 1.0).acos();
        // At high speed the stance is lower by itself: the legs need room for bumps.
        let fast = smooth((self.speed() - 12.0) / 12.0);
        let ride = lerp(LEG_RIDE - 0.05 * fast, LEG_TUCK, smooth(self.tuck));
        // In a deep arc the legs bend more, and on the heel edge the rider "sits on a chair".
        let heel = if self.ski { 0.5 * smooth(self.lean_roll().abs() / 0.8) } else { smooth(-self.lean_roll() / 0.8) };
        // On firm corduroy the arc is deeper, so the stance is lower too; in the transition the legs
        // unload slightly.
        let deep = lerp(0.05, 0.11, self.snow.groomed) * smooth(lean / 0.8);
        let rise = 0.035 * smooth(self.up_v.length() / 2.5) * smooth(1.0 - lean / 0.5);
        ride - deep - 0.05 * heel + rise + if self.parked { 0.09 } else { 0.0 }
    }

    /// The force of the legs: a spring with a damper, the push of the jump and the stop of a deep crouch. `h` is the
    /// mass above the support, `vn` its velocity.
    pub(crate) fn legs(&self, h: f32, cos: f32, vn: f32, gn: f32) -> f32 {
        let (mut omega, mut zeta) = (9.5, 0.8);
        if self.ground_time < 0.7 {
            // After a landing the legs stretch more gently so as not to throw the rider up.
            zeta = lerp(1.6, zeta, self.ground_time / 0.7);
            omega = lerp(7.5, omega, self.ground_time / 0.7);
        }
        let mut lift = if self.popping > 0.0 {
            let pop = lerp(15.5, 12.0, self.snow.powder * (1.0 - self.snow.groomed));
            if vn < 3.3 { gn + pop * smooth((0.34 - self.popping) / 0.05) } else { gn }
        } else {
            gn + omega * omega * (self.leg_target() * cos - h) - 2.0 * zeta * omega * vn
        };
        lift = lift.clamp(0.0, 5.2 * G);
        let leg = h / cos;
        if leg < LEG_MIN + 0.05 {
            // A deep crouch resists but does not spring back: muscles absorb the hit instead of
            // returning it.
            let stiff = if vn < 0.0 { 2200.0 } else { 150.0 };
            lift = (lift + (LEG_MIN + 0.05 - leg) * stiff * cos - vn.min(0.0) * 25.0).min(16.0 * G);
        }
        lift
    }

    fn step_ground(&mut self, world: &World, input: &Input, dt: f32) -> Outcome {
        self.ground_time += dt;
        let (_, n) = surface(world, self.pos.x, self.pos.z);
        let gn = G * n.y;
        let gt = n * gn - Vec3::Y * G;
        let slope = gt.length();
        let fall = if slope > 0.25 { gt / slope } else { self.heading };
        let vt = self.vel - n * self.vel.dot(n);
        let speed = vt.length();

        let s = self.sample_snow(world);
        let k = ease(9.0, dt);
        self.snow.groomed += (s.groomed - self.snow.groomed) * k;
        self.snow.powder += (s.powder - self.snow.powder) * k;
        self.snow.rock += (s.rock - self.snow.rock) * k;
        // From snow to ice the grip leaves smoothly, in a third of a second: nothing lets go
        // suddenly at the border.
        self.snow.ice += (s.ice - self.snow.ice) * ease(5.0, dt);
        let snow = self.snow;

        // --- direction of motion ---
        let moving = smooth((speed - 0.5) / 1.8);
        let slow_ref = if self.parked { self.heading } else { fall };
        let want = norm_or(vt * moving + slow_ref * (1.0 - moving) * 1.0, fall);
        let k = if speed > 2.5 { 1.0 } else { ease(4.0 + 20.0 * moving, dt) };
        self.heading = ortho(self.heading + (want - self.heading) * k, n);
        let e = self.heading;
        let right = e.cross(n);
        // The board has not settled on the slope yet: the heading is carried over by a rotation, a
        // projection would pull the nose aside.
        self.fwd = ortho(Quat::from_rotation_arc(self.base, n) * self.fwd, n);
        let along = self.fwd.dot(e);
        if along * self.dir < -0.2 && !self.ski {
            self.dir = -self.dir;
        }
        let f = self.fwd * self.dir;

        // --- the rider's intent: what acceleration to ask of the snow ---
        let idle = self.steer.abs() < 0.12 && input.pitch < 0.15;
        if self.parked && !idle {
            self.parked = false;
        }
        if !self.parked && speed < 0.7 && self.brake > 0.3 {
            self.parked = true;
        }
        let edge = self.edge.x.abs();
        let grip = lerp(0.92, 1.05, snow.groomed) * lerp(1.0, 0.4, snow.rock) * lerp(1.0, ICE_GRIP, snow.ice);
        // A carved arc: R = Rsc·cos(angle); extra load bends the board slightly more.
        let flex = 1.0 + 0.07 * (self.load - 1.0).clamp(-0.5, 2.0);
        let carve = flex / (BOARD_SIDECUT_RADIUS * edge.min(1.2).cos());
        // At low speed the board can be turned by the legs with a skid.
        let pivot = 1.0 + 1.6 * smooth((6.0 - speed) / 4.0);
        let limit = soft_min(gn * lerp(LEAN_MAX[0], LEAN_MAX[1], snow.groomed).tan() * lerp(1.0, 0.7, snow.rock) * lerp(1.0, ICE_LEAN, snow.ice), (speed * speed + 0.4) * carve * pivot);
        // In the crouch before a jump the steering mostly winds up the shoulders instead of pulling
        // off the take-off line.
        let shaped = self.steer * (0.6 + 0.4 * self.steer.abs()) * if self.crouch { 0.4 } else { 1.0 };
        // Nobody rides straight on a flat board: light shifts from edge to edge while the steering
        // is free.
        let free = smooth(1.0 - self.steer.abs() / 0.15) * smooth((speed - 5.0) / 5.0) * (1.0 - self.brake) * (1.0 - 0.6 * self.tuck);
        self.sway += (if self.crouch || self.ground_time < 0.6 { 0.0 } else { free } - self.sway) * ease(2.0, dt);
        self.sway_t += dt * (2.3 + 0.4 * wobble(self.sway_t * 0.3, 3.0));
        let mut lat = shaped * limit + 0.18 * gn * self.sway * self.sway_t.sin();
        // A turn away from the fall line does not lead uphill: the arc turns into a traverse by
        // itself.
        let off = e.dot(fall.cross(n)).atan2(e.dot(fall));
        if lat * off > 0.0 {
            let w = smooth((off.abs() - 1.0) / 0.5) * smooth(slope / 1.5);
            let hold = (-gt.dot(right)).clamp(-limit, limit);
            lat = lerp(lat, hold, w);
        }
        let brake = 0.62 * gn * self.brake * smooth((speed - 0.2) / 1.6);
        let ask = if self.parked { -gt } else { right * lat - e * brake };
        // From arc to arc the body is thrown across more vigorously: the unloading of the board
        // helps.
        let cross = smooth(-self.up.dot(right) * self.steer / 0.5);
        self.lean_to(norm_or(n + ask / gn, n), 8.6 + 2.6 * cross, 0.92, 5.0, dt);

        // --- what the current lean really requires ---
        let lean = self.up / self.up.dot(n).max(0.3) - n;
        let lead = (self.up_v - n * self.up_v.dot(n)) * 0.07;
        let need = (lean + lead) * gn;
        let (lat, slow) = (need.dot(right), (-need.dot(e)).max(0.0) * smooth(self.brake * 5.0).max(if self.parked { 1.0 } else { 0.0 }));
        let toe = self.fwd.cross(n);
        if self.ski {
            self.choose_brake(speed, dt);
        }

        // Edging: the lean plus the work of knees and ankles, which lead the edge ahead of the
        // torso.
        let roll = ((lean + lead * 1.6).dot(toe)).atan();
        // The ankle answers the steering first, before the body has leaned over.
        let ankle = shaped * right.dot(toe) * 0.16 * smooth(speed / 5.0);
        let extra = 0.13 * (roll / 0.3).tanh() + ankle * (1.0 - smooth(roll * ankle.signum() / 0.6));
        self.edge.step((roll + extra).clamp(-1.18, 1.18), 22.0, 1.0, dt);
        let edge = self.edge.x;
        let mu = 0.07 + 0.10 * snow.powder + grip * edge.abs().min(1.15).tan();

        // --- heading of the board ---
        let mut beta = f.dot(right).atan2(f.dot(e));
        if !self.ski {
            beta = beta.clamp(-1.6, 1.6);
        } else if beta.abs() > 2.4 && beta * self.yaw_rate > 0.5 {
            // The skis have been turned tails first: they go on turning the way they were turning.
            beta -= TAU * beta.signum();
        }
        if self.brake < 0.08 && !self.parked {
            self.brake_side = 0.0;
        } else if lat.abs() > 0.16 * gn && speed > 2.0 {
            // Steering without letting go of the brake: the board switches to the right edge, as in
            // linked turns.
            self.brake_side = lat.signum();
        } else if self.brake_side == 0.0 {
            // The braking side: where the board is already turned, or from straight onto the heel
            // edge, facing down.
            self.brake_side = if lat.abs() > 0.12 * gn { lat.signum() } else if beta.abs() > 0.25 { beta.signum() } else if self.ski { self.sway_t.sin().signum() } else { -self.dir };
        }
        // The slip angle at which the edge holds at full strength: on corduroy it is almost a clean
        // carve.
        let slip = lerp(0.105, 0.060, snow.groomed) + 0.05 * snow.rock + ICE_SLIP * snow.ice;
        let ratio = (lat.abs() / (gn * mu)).min(0.94);
        let across = slow.atan2(lat.abs() + 0.08 * gn) * (1.0 - self.plough);
        let side = if self.brake_side != 0.0 { self.brake_side } else { lat.signum() };
        let mut aim = (slip * ratio.atanh() * lat.signum() + across * side).clamp(-1.5, 1.5);
        if self.parked {
            aim = beta;
        }
        let snow_push = self.push - n * self.push.dot(n);
        self.path_rate = if speed > 1.0 { (snow_push + gt).dot(right) / speed.max(2.0) } else { 0.0 };
        let max_rate = lerp(2.6, 5.5, smooth(speed / 5.0));
        let rate = (self.path_rate + 7.5 * (aim - beta)).clamp(-max_rate, max_rate);
        self.yaw_rate += (rate - self.yaw_rate) * ease(17.0, dt);
        if self.parked {
            self.yaw_rate *= 1.0 - ease(12.0, dt);
        }
        self.fwd = Quat::from_axis_angle(n, -self.yaw_rate * dt) * self.fwd;

        // --- support: legs as a spring with a damper ---
        let cos = self.up.dot(n).max(0.35);
        let h = (self.mass - self.pos).dot(n);
        let vn = self.vel.dot(n);
        let lift = self.legs(h, cos, vn, gn);
        let load = lift / gn;

        // --- snow forces ---
        let vf = self.vel.dot(self.fwd);
        let slide = self.vel.dot(toe);
        // The edge holds when the body is on the inside; the opposite edge simply slides and does
        // not catch.
        let right_edge = smooth(0.5 - slide * edge * 4.0);
        let held = mu * lerp(0.3, 1.0, right_edge);
        let stiff = (slide / (slip * speed.max(3.0))).tanh();
        let mut push = toe * (-lift * held * stiff);
        if self.plough > 0.01 && !self.parked {
            // The plough: the inner edges of both skis scrape against the motion.
            push -= e * (0.62 * lift * self.brake * self.plough).min(speed / dt);
        }

        // Floating up: at low speed the board sinks, at high speed it planes.
        let float = 1.0 / (1.0 + (speed / 7.5).powi(2));
        let sink = snow.powder * (0.06 + 0.30 * float) * load.min(2.5).sqrt() + 0.012 * edge.abs() * load.min(3.0);
        self.depth += (sink - self.depth) * ease(20.0, dt);
        let glide = lerp(0.040 + 0.022 * snow.powder.min(0.6) + 0.35 * snow.rock + 0.018 * edge.abs(), ICE_GLIDE + 0.012 * edge.abs(), snow.ice);
        let plough = snow.powder * (0.16 * float + 0.045) * smooth(speed / 2.0);
        let rub = (lift * (glide + plough)).min(vf.abs() / dt);
        push -= self.fwd * (rub * vf.signum());

        // Air: a crouch reduces the area; near top speed the jacket balloons.
        let area = lerp(0.62, 0.30, smooth(self.tuck)) - 0.05 * smooth(edge.abs());
        let over = (speed - 27.0).max(0.0);
        // Over the ice a tailwind from the glacier pulls along: on the almost level lake the speed
        // holds right to the shore.
        let air = 0.5 * AIR_DENSITY * area / MASS * speed * speed * lerp(1.0, ICE_AIR, snow.ice) + 0.10 * over * over;
        let mut acc = gt + push - e * air;
        // From a standstill the rider pushes on with the torso: the start is livelier and there is
        // no getting stuck on the flat.
        if !self.parked && self.brake < 0.1 && speed < 5.0 {
            acc += f * (1.9 * (1.0 - speed / 5.0) * smooth(f.dot(e)));
        }
        self.push = push + n * lift;
        // The full reaction of the snow, not only the normal one: in an arc the rider is pressed in
        // by more than their weight.
        self.load += (self.push.length() / G - self.load) * ease(60.0, dt);
        self.skid = slide;
        if self.parked {
            acc = Vec3::ZERO;
        }
        self.vel += (acc + n * (lift - gn)) * dt;
        if self.parked {
            // Standing on the edge: static friction.
            let hold = ease(14.0, dt);
            let vn = self.vel.dot(n);
            self.vel -= (self.vel - n * vn) * hold;
            self.push = -gt + n * lift;
            self.skid *= 0.5;
        }

        // --- transport and contact ---
        self.mass += self.vel * dt;
        let mut foot = self.mass - n * h;
        let (mut p, mut m) = surface(world, foot.x, foot.z);
        for _ in 0..2 {
            let d = self.mass - p;
            foot = p + (d - m * d.dot(m));
            (p, m) = surface(world, foot.x, foot.z);
        }
        let h = (self.mass - p).dot(m);
        self.pos = p;
        self.fwd = ortho(Quat::from_rotation_arc(n, self.base) * self.fwd, self.base);
        self.follow_base(m, 32.0, dt);
        let leg = h / self.up.dot(m).max(0.35);
        self.leg_v = (leg - self.leg) / dt;
        self.leg = leg;
        if leg < 0.16 {
            // The legs have folded completely: the hit is stronger than can be absorbed.
            self.mass += m * (0.16 - leg);
            let vn = self.vel.dot(m).min(0.0);
            self.vel -= m * vn;
            self.leg = 0.16;
            self.leg_v = 0.0;
        }
        if leg > LEG_MAX && self.vel.dot(m) > 0.0 {
            self.take_off(world, input);
        }
        Outcome::Riding
    }

    /// A plough kills a slow pace, a fast one only yields to skis put sideways. The choice holds
    /// until braking ends.
    fn choose_brake(&mut self, speed: f32, dt: f32) {
        if self.brake < 0.08 && !self.parked {
            self.plough_to = None;
        } else if self.plough_to.is_none() {
            self.plough_to = Some(speed < 8.5 || self.parked);
        }
        let to = if self.plough_to == Some(true) { 1.0 } else { 0.0 };
        self.plough += (to - self.plough) * ease(if to > 0.0 { 7.0 } else { 4.5 }, dt);
    }

    /// Turning the body axis towards the target: a spring on a sphere, the angular velocity is
    /// continuous.
    pub(crate) fn lean_to(&mut self, target: Vec3, omega: f32, zeta: f32, most: f32, dt: f32) {
        // The fast rotation left over from a flip dies down in several steps instead of being cut
        // off.
        let most = most.max(self.up_v.length() - 700.0 * dt);
        let k = omega * omega * dt;
        self.up_v = (self.up_v + (target - self.up) * k) / (1.0 + 2.0 * zeta * omega * dt + k * dt);
        self.up_v = self.up_v.clamp_length_max(most);
        let up = (self.up + self.up_v * dt).normalize();
        self.up_v -= up * self.up_v.dot(up);
        self.up = up;
    }

    /// The board's base catches up with the slope normal quickly but without a jump.
    pub(crate) fn follow_base(&mut self, n: Vec3, rate: f32, dt: f32) {
        let mut s = S3 { x: self.base, v: self.base_rate };
        s.step(n, rate, 1.0, dt);
        s.v = s.v.clamp_length_max((self.base_rate.length() - 700.0 * dt).max(9.0));
        self.base = norm_or(self.base + s.v * dt, n);
        self.base_rate = s.v - self.base * s.v.dot(self.base);
        self.fwd = ortho(self.fwd, self.base);
    }

    fn collide(&mut self, world: &World, hazards: &Hazards, rails: &Rails, dt: f32) -> Outcome {
        let body = self.pos + self.up * (self.leg + 0.12);
        let shin = self.pos + self.up * 0.30;
        let mut moved = false;
        for (p, r) in [(body, 0.36), (shin, 0.24)] {
            for (c, drive) in hazards.around(p) {
                let Some((n, depth)) = contact(c, p, r) else { continue };
                // A trunk on top does not press into the snow: the rider gets out from under it
                // sideways.
                let n = if n.y < -0.2 { ortho(if n.x.abs() + n.z.abs() > 0.1 { n } else { self.heading }, Vec3::Y) } else { n };
                // What lies right up close pushes out smoothly, what flies towards the rider does
                // so at once.
                let out = depth.min(0.02 + 5.0 * dt + (drive - self.vel).dot(n).max(0.0) * dt);
                self.mass += n * out;
                self.pos += n * out;
                moved = true;
                let vn = (drive - self.vel).dot(n);
                if vn <= 0.0 {
                    continue;
                }
                self.crash = self.crash.max(vn);
                let speed = (self.vel - drive).length();
                if n.y < 0.6 && vn > 4.5 && vn > 0.5 * speed && self.climb <= 0.0 {
                    return Outcome::Crash(n * vn);
                }
                // A glancing hit: the oncoming component is damped, the rider pushes off slightly and
                // loses a little speed.
                self.vel += n * (vn * 1.25);
                self.vel -= (self.vel - drive) * (0.025 * vn).min(0.25);
                self.bump += n * vn;
            }
        }
        if self.slide.is_none()
            && let Some((n, depth)) = self.rail_wall(rails, shin, 0.18)
        {
            self.mass += n * depth.min(0.03);
            self.pos += n * depth.min(0.03);
            moved = true;
            let vn = -self.vel.dot(n);
            if vn > 0.0 {
                self.crash = self.crash.max(0.6 * vn);
                self.vel += n * (vn * 1.2);
                self.bump += n * (0.8 * vn);
            }
        }
        if let Some(s) = &mut self.slide {
            if moved {
                // Bumped on a rail: speed and balance change, the line stays.
                s.v = self.vel.dot(s.tangent).max(0.0);
                s.tilt.v += self.bump.dot(s.tangent.cross(s.normal)).clamp(-3.0, 3.0) * 0.3;
            }
        } else if self.flight.is_none() && moved {
            // Moving aside takes the board off the surface: put it back on the snow.
            let (p, n) = surface(world, self.pos.x, self.pos.z);
            self.mass = p + n * (self.mass - self.pos).dot(n);
            self.pos = p;
        }
        Outcome::Riding
    }

    /// Stops the rocking from edge to edge: rails need a level board.
    pub(crate) fn sway_off(&mut self) {
        self.sway = 0.0;
    }

    /// The working edge of the board in the world: (tail, nose).
    pub fn edge_line(&self) -> (Vec3, Vec3) {
        let side = if self.edge.x >= 0.0 { 1.0 } else { -1.0 };
        let across = self.toe() * (side * BOARD_WAIST * 0.53);
        (self.pos + across - self.fwd * HALF_EDGE, self.pos + across + self.fwd * HALF_EDGE)
    }
}
