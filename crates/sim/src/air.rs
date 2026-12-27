//! Flight: ballistics of the centre of mass and rotation that conserves angular momentum.
//!
//! A flip, a roll and everything in between are one angular momentum with a horizontal axis. The
//! rider controls the tuck: knees to the chest reduce the inertia and speed the rotation up,
//! opening slows it down. The opening is timed so that the feet are underneath just as the snow
//! arrives.
use crate::Input;
use crate::math::*;
use crate::ride::{AIR_DENSITY, G, LEG_MAX, MASS, Outcome, Ride, surface};
use core3d::glam::{Quat, Vec3};
use core3d::scene::World;
use std::f32::consts::{PI, TAU};

/// A flight shorter than this is not enough to finish a rotation, so none is started.
const ROUND: f32 = 0.84;
/// The skier needs a flight long enough for a full turn: there is no landing heels first.
const FULL_TURN: f32 = 0.95;
/// Moment of inertia across the body, kg·m²: tightly tucked and opened up.
const TIGHT: f32 = 6.0;
const OPEN: f32 = 15.0;
/// Height of the pelvis above the board in these two poses.
const TUCKED: f32 = 0.42;
const SPREAD: f32 = 0.79;
/// The largest angular momentum the pop and the arms can give, kg·m²/s.
const MOMENTUM: f32 = 74.0;
/// For a double the rider gives everything.
const UTMOST: f32 = 90.0;
/// The last part of the rotation, passed already opened up, rad.
const UNFOLD: f32 = 1.2;
/// The centre of mass above the pelvis: a tucked body turns around the belly, not around the board.
const BELLY: f32 = 0.14;
/// The under-rotation that can still be saved with a crouch, rad. Beyond it is a fall.
const SAVE: f32 = 0.95;
const CLEAN: f32 = 0.62;

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub time: f32,
    /// The predicted time until contact and the normal of the slope at the landing point.
    pub left: f32,
    pub total: f32,
    pub normal: Vec3,
    /// Angles gathered, rad: around the body axis, flip (+ forward), roll (+ right).
    pub spin: f32,
    pub flip: f32,
    pub roll: f32,
    /// The angular momentum of a flip or roll, world axes. Zero if the body is not going over.
    pub momentum: Vec3,
    /// Angular velocity of the flip, rad/s.
    pub whirl: Vec3,
    /// Covered in this flip and left until the feet point at the snow, rad.
    pub turned: f32,
    pub rem: f32,
    /// How many rotations are intended.
    pub goal: f32,
    /// How tight the tuck is, 0..1.
    pub tuck: f32,
    pub popped: bool,
    /// Where it will touch the snow.
    pub spot: Vec3,
    /// The heading at take-off: "forward" and "right" are counted from it.
    travel: Vec3,
    /// The angle of the board to the heading at take-off.
    beta: f32,
    /// Signs of the keys pressed already for a trick (flip, roll).
    keys: [f32; 2],
    /// The key was held since the snow and does not count as a trick until released.
    stale: [bool; 2],
    predict_in: u32,
    /// The angle of the board to the heading chosen for the landing.
    face: Option<f32>,
}
impl Flight {
    pub fn flipping(&self) -> bool {
        self.momentum != Vec3::ZERO
    }
    /// The axis the keys ask for.
    fn asked(&self) -> Vec3 {
        norm_or(Vec3::Y.cross(self.travel) * self.keys[0] + self.travel * self.keys[1], Vec3::ZERO)
    }
}

/// The moment of inertia at this pelvis height, and the inverse.
fn inertia(leg: f32) -> f32 {
    lerp(TIGHT, OPEN, ((leg - TUCKED) / (SPREAD - TUCKED)).clamp(0.0, 1.0))
}

/// The angle around `axis` by which to turn `a` so that it points like `b`, -π..π.
fn around(axis: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (a, b) = (a - axis * a.dot(axis), b - axis * b.dot(axis));
    axis.dot(a.cross(b)).atan2(a.dot(b))
}

impl Ride {
    /// The moment of inertia around the body axis: a tucked rider spins faster.
    fn spin_inertia(&self) -> f32 {
        lerp(2.2, 4.2, smooth((self.leg - 0.42) / 0.42))
    }

    pub(crate) fn take_off(&mut self, world: &World, input: &Input) {
        self.mass = self.pos + self.up * self.leg;
        let (left, normal, spot) = self.predict(world, self.base);
        let popped = self.popping > 0.0;
        let travel = norm_or(Vec3::new(self.vel.x, 0.0, self.vel.z), self.heading);
        let held = [input.pitch, input.roll].map(|v| if v.abs() > 0.6 { v.signum() } else { 0.0 });
        // A key pressed while the jump charges is a trick; the tuck or brake carried onto the jump is not.
        let stale = [held[0] != 0.0 && !(popped && (held[0] < 0.0 || !self.was_tucked)), false];
        let mut fl = Flight {
            time: 0.0,
            left,
            total: left,
            normal,
            spin: 0.0,
            flip: 0.0,
            roll: 0.0,
            momentum: Vec3::ZERO,
            whirl: Vec3::ZERO,
            turned: 0.0,
            rem: 0.0,
            goal: 0.0,
            tuck: 0.0,
            popped,
            spot,
            travel,
            beta: 0.0,
            keys: [if stale[0] { 0.0 } else { held[0] }, held[1]],
            stale,
            predict_in: 0,
            face: None,
        };
        // The key may have been released together with the jump: the wind-up is done, the trick
        // will happen.
        for (k, v) in fl.keys.iter_mut().zip(self.pop_trick) {
            if *k == 0.0 && popped {
                *k = v;
            }
        }
        self.pop_trick = [0.0; 2];
        // The spin is wound up on the snow: the steering at the moment of the pop sets the angular
        // momentum.
        let wind = if popped { self.pop_steer } else { 0.0 };
        self.yaw_rate = self.yaw_rate.clamp(-2.0, 2.0);
        if left > if self.ski { FULL_TURN } else { 0.45 } && wind.abs() > 0.3 {
            self.yaw_rate += 4.2 * wind * smooth((left - 0.35) / 0.4);
        }
        let axis = fl.asked();
        if popped && left > ROUND && axis != Vec3::ZERO {
            // The push is just enough for a rotation in an average tuck.
            fl.start(axis, (1.25 * TIGHT * (TAU - UNFOLD) + OPEN * UNFOLD) / (left - 0.1));
        }
        self.spin_momentum = self.yaw_rate * self.spin_inertia();
        self.crouch = false;
        self.crouch_time = 0.0;
        self.parked = false;
        self.load = 0.0;
        self.push = Vec3::ZERO;
        let e = ortho(travel, self.base);
        fl.beta = self.fwd.dot(e.cross(self.base)).atan2(self.fwd.dot(e));
        self.flight = Some(fl);
    }

    /// A ballistic prediction: time until contact, the normal and the landing point. `up` is where
    /// the feet will be.
    fn predict(&self, world: &World, up: Vec3) -> (f32, Vec3, Vec3) {
        let feet = self.mass - up * 0.74;
        let mut last = 0.02f32;
        let step = 0.06;
        let mut t = 0.0;
        while t < 4.0 {
            t += step;
            let p = feet + self.vel * t - Vec3::Y * (0.5 * G * t * t);
            let gap = p.y - world.height(p.x, p.z);
            if gap <= 0.0 && t > 0.1 {
                t -= step * (-gap / (last - gap).max(1e-3)).clamp(0.0, 1.0);
                break;
            }
            last = gap.max(0.0);
        }
        let p = feet + self.vel * t - Vec3::Y * (0.5 * G * t * t);
        (t.max(0.02), world.normal(p.x, p.z), p)
    }

    pub(crate) fn step_air(&mut self, world: &World, input: &Input, dt: f32) -> Outcome {
        let mut fl = self.flight.unwrap();
        fl.time += dt;
        fl.left -= dt;
        if fl.predict_in == 0 {
            (fl.left, fl.normal, fl.spot) = self.predict(world, if fl.flipping() { fl.normal } else { self.base });
            fl.total = fl.time + fl.left;
            fl.predict_in = 6;
        }
        fl.predict_in -= 1;
        for (i, v) in [input.pitch, input.roll].into_iter().enumerate() {
            fl.stale[i] &= v.abs() > 0.4;
            let hold = v.abs() > 0.6 && !fl.stale[i] && !(i == 0 && input.grab && !fl.flipping());
            fl.keys[i] = if hold { v.signum() } else { 0.0 };
        }

        // The ballistics are exact, the air slows slightly.
        let speed = self.vel.length();
        let acc = -Vec3::Y * G - self.vel * (0.5 * AIR_DENSITY * 0.5 / MASS * speed);
        self.mass += self.vel * dt + acc * (0.5 * dt * dt);
        self.vel += acc * dt;
        let e = norm_or(Vec3::new(self.vel.x, 0.0, self.vel.z), self.heading);
        self.heading = ortho(e, if fl.flipping() { Vec3::Y } else { self.base });

        // --- flip ---
        let n_land = norm_or(fl.normal * 0.85 + Vec3::Y * 0.15, Vec3::Y);
        let axis = fl.asked();
        if !fl.flipping() && axis != Vec3::ZERO && fl.left > ROUND + 0.10 {
            fl.start(axis, 8.0);
        }
        let turning = fl.flipping();
        if turning {
            self.tumble(&mut fl, axis, n_land, dt);
        }

        // --- rotation around the body axis ---
        let spin_i = self.spin_inertia();
        self.yaw_rate = self.spin_momentum / spin_i;
        // The heading of the board cannot be measured upside down: there it is counted from the
        // angle at take-off.
        let beta = if fl.flipping() {
            fl.beta + fl.spin
        } else {
            let flat = ortho(e, self.base);
            self.fwd.dot(flat.cross(self.base)).atan2(self.fwd.dot(flat))
        };
        let settle = fl.left - 0.10;
        let steer = if fl.total > 0.5 { self.steer } else { 0.0 };
        // Where the board will have turned by contact if nothing changes, and the nearest straight
        // position.
        let end = beta + self.yaw_rate * settle.max(0.0);
        let near = |g: f32| g + ((beta - g) / TAU).round() * TAU;
        let goal = match fl.face.map(near) {
            // Which side to land on is decided: halfway between the two it does not waver.
            Some(g) if steer.abs() < 0.3 && (g - beta).abs() < if self.ski { 4.6 } else { 2.4 } => g,
            _ if self.ski => self.ski_goal(&fl, beta, settle, steer),
            _ => {
                let g = (end / PI).round() * PI;
                if steer.abs() > 0.3 && (g - end) * steer < -0.7 && fl.left > 0.35 { g + PI * steer.signum() } else { g }
            }
        };
        fl.face = (fl.left < 0.6).then_some(goal);
        let guided = ((goal - beta) / settle.max(0.08)).clamp(-9.0, 9.0);
        let free = if steer.abs() > 0.2 { steer * 6.6 } else { self.yaw_rate };
        let spinning = self.yaw_rate.abs() > 1.5 || steer.abs() > 0.2;
        let mut help = if spinning { smooth((0.75 - fl.left) / 0.45) } else { 1.0 };
        let mut want = lerp(free, guided, help);
        if self.ski && !fl.flipping() && fl.total < FULL_TURN && (goal - beta).abs() < 2.0 {
            // There is no height for a full turn: skis go sideways and back.
            let shifty = 0.75 * steer * smooth((fl.left - 0.22) / 0.25);
            want = ((goal + shifty - beta) * 8.5).clamp(-6.0, 6.0);
            help = 1.0;
        }
        // A twist by the torso and arms: a finite torque, not an instant speed.
        let torque = lerp(11.0, 34.0, help);
        self.yaw_rate += (want - self.yaw_rate).clamp(-torque * dt, torque * dt);
        self.spin_momentum = self.yaw_rate * spin_i;
        fl.spin += self.yaw_rate * dt;
        // Body and board turn as one around the body axis.
        let q = Quat::from_axis_angle(self.up, -self.yaw_rate * dt);
        self.fwd = q * self.fwd;
        self.base = q * self.base;
        self.base_rate = q * self.base_rate;

        // --- the body's position for the landing ---
        if !turning {
            let near = smooth((0.7 - fl.left) / 0.6);
            let omega = lerp(2.6, 9.0, near) + 5.0 * (fl.goal.min(1.0)) * near;
            // In a short flight the keys only tilt the body slightly: style, not a trick.
            let style = (Vec3::Y.cross(fl.travel) * fl.keys[0] + fl.travel * fl.keys[1]).cross(Vec3::Y) * (0.22 * (1.0 - near));
            self.lean_to(norm_or(n_land + style + Vec3::Y * 0.25 * (1.0 - near), Vec3::Y), omega, 1.0, 9.0, dt);
            // In flight the board points along the trajectory, and by contact it lies along the
            // slope.
            let path = ortho(Vec3::Y, norm_or(self.vel, e));
            let n = norm_or(path * 0.6 * (1.0 - near) + n_land * (0.4 + near) + style * 0.7, n_land);
            self.follow_base(n, lerp(5.0, 15.0, near), dt);
        }
        self.fwd = ortho(self.fwd, self.base);
        self.edge.step(self.lean_roll() * 0.6, 8.0, 1.0, dt);

        // --- legs ---
        let reach = smooth((0.42 - fl.left) / 0.30);
        let tucked = if fl.flipping() {
            lerp(SPREAD, TUCKED, fl.tuck)
        } else if input.grab && fl.left > 0.32 {
            0.37
        } else {
            lerp(0.66, 0.54, smooth(fl.total / 0.9))
        };
        let mut leg = S1 { x: self.leg, v: self.leg_v };
        leg.step(lerp(tucked, SPREAD, if fl.flipping() { 0.0 } else { reach }), if fl.flipping() { 13.0 } else { 9.0 }, 1.0, dt);
        // The legs fold to the belly, not the belly to the legs: the centre of mass stays on its
        // arc.
        let share = if fl.flipping() { 0.35 } else { 0.0 };
        let x = leg.x.clamp(0.34, LEG_MAX);
        self.mass += self.up * ((x - self.leg) * share);
        self.leg = x;
        self.leg_v = leg.v;
        self.pos = self.mass - self.up * self.leg;
        self.depth *= 1.0 - ease(20.0, dt);
        self.skid = self.vel.dot(self.toe());
        self.path_rate *= 1.0 - ease(4.0, dt);
        self.flight = Some(fl);

        // --- contact ---
        let (s, n) = surface(world, self.pos.x, self.pos.z);
        let gap = (self.pos - s).dot(n);
        if gap <= 0.0 && self.vel.dot(n) < 0.0 {
            return self.touch_down(world, fl, s, n);
        }
        // Upside down, the head is the first to touch the snow.
        let (b, n) = surface(world, self.mass.x, self.mass.z);
        if fl.flipping() && (self.mass - b).dot(n) < 0.42 && self.up.dot(n) < 0.3 {
            self.flight = None;
            return Outcome::Crash(n * (-self.vel.dot(n)).clamp(0.5, 4.0));
        }
        Outcome::Riding
    }

    /// One step of a flip or roll: how far to turn, how tight to tuck, when to open.
    fn tumble(&mut self, fl: &mut Flight, asked: Vec3, n_land: Vec3, dt: f32) {
        let mut axis = fl.momentum.normalize();
        let held = asked.dot(axis) > 0.6;
        // While the body is still almost straight the axis can be changed or tilted: from a flip
        // into a cork.
        if asked != Vec3::ZERO && !held && fl.turned < 0.9 {
            axis = norm_or(axis + (asked - axis) * ease(14.0, dt), asked);
            axis = norm_or(Vec3::new(axis.x, 0.0, axis.z), asked);
        }
        let mut l = fl.momentum.length();
        let ready = fl.left - 0.08;
        // Until the feet point at the snow; as many full rotations as intended.
        let gap = around(axis, self.up, n_land);
        let rem = |goal: f32| {
            let plan = goal * TAU - fl.turned;
            gap + ((plan - gap) / TAU).round() * TAU
        };
        if held && fl.turned > 1.6 {
            // The key was never released: keep rotating while the height allows.
            let more = rem(fl.goal + 1.0);
            if (UNFOLD * OPEN + (more - UNFOLD) * TIGHT) / UTMOST < ready - 0.06 {
                fl.goal += 1.0;
            }
        } else if fl.goal > 1.0 {
            // Released: the nearest rotation is enough, if it can still be fitted in.
            let less = rem(fl.goal - 1.0);
            if less > 0.16 * fl.whirl.length() && less > 0.4 {
                fl.goal -= 1.0;
            }
        }
        let most = if fl.goal > 1.0 { UTMOST } else { MOMENTUM };
        let quick = most / TIGHT;
        let rem = rem(fl.goal);
        fl.rem = rem.max(0.0);

        // The time for the rest of the way and the momentum are known: hence the inertia needed, that is,
        // the tuck.
        let t = (ready * 0.94).max(0.04);
        let rest = (rem - UNFOLD).max(0.0);
        let last = rem.clamp(0.0, UNFOLD) * OPEN;
        let need = if rest > 0.02 { (l * t - last) / rest } else { OPEN };
        // Arms and torso are enough to correct the momentum itself a little.
        let aim = if need < TIGHT * 1.08 {
            (TIGHT * 1.08 * rest + last) / t
        } else if need > 1.7 * TIGHT && rest > 0.02 {
            (1.7 * TIGHT * rest + last) / t
        } else if rest <= 0.02 {
            (last / t).min(l)
        } else {
            l
        };
        let force = if held || fl.turned < 0.6 { 190.0 } else { 80.0 };
        l = (l + (aim - l).clamp(-0.5 * force * dt, force * dt)).min(most.max(l));
        let tight = 1.0 - (need.clamp(TIGHT, OPEN) - TIGHT) / (OPEN - TIGHT);
        // First stretched and wound up, then knees to the chest.
        fl.tuck = tight * smooth((fl.turned + 0.15) / 0.5);

        let rate = (l / inertia(self.leg)).min(quick);
        let da = rate * dt;
        fl.momentum = axis * l;
        fl.whirl = axis * rate;
        fl.turned += da;
        let side = Vec3::Y.cross(fl.travel);
        // An oblique axis is both tricks at once, so the shares are counted from the larger one.
        let (f, r) = (axis.dot(side), axis.dot(fl.travel));
        let top = f.abs().max(r.abs());
        fl.flip += da * f / top;
        fl.roll += da * r / top;
        let q = Quat::from_axis_angle(axis, da);
        let up = q * self.up;
        self.mass += (self.up - up) * BELLY;
        self.up = up;
        self.base = q * self.base;
        self.fwd = q * self.fwd;
        self.up_v = fl.whirl.cross(self.up);
        self.base_rate = fl.whirl.cross(self.base);

        // The feet are almost under the body: the torso and the landing absorb the rest of the
        // rotation. Near the snow the help is more generous.
        if fl.turned > 2.0 && rem < if fl.left < 0.30 { 0.72 } else { 0.30 } {
            // The landing makes up the missing degrees: the rotation counts in full.
            let rest = (fl.goal * TAU - fl.turned).max(0.0);
            fl.flip += rest * f / top;
            fl.roll += rest * r / top;
            fl.end();
        }
    }

    fn touch_down(&mut self, world: &World, fl: Flight, at: Vec3, n: Vec3) -> Outcome {
        let hit = -self.vel.dot(n);
        let tilt = self.up.dot(n).clamp(-1.0, 1.0).acos();
        let flat = self.base.dot(n).clamp(-1.0, 1.0).acos();
        self.flight = None;
        self.ground_time = 0.0;
        self.impact = self.impact.max(hit);
        self.pos = at;
        self.mass = at + n * (self.leg * tilt.cos().max(0.35));
        self.snow = self.sample_snow(world);
        let v = self.vel + n * hit;
        self.heading = ortho(norm_or(v, self.heading), n);
        let fwd = ortho(self.fwd, n);
        let along = fwd.dot(self.heading);
        self.dir = if along < 0.0 && !self.ski { -1.0 } else { 1.0 };
        self.popping = 0.0;
        self.brake_side = 0.0;
        // Loose snow forgives more.
        let limit = 10.5 + 3.0 * self.snow.powder;
        let off = tilt.max(flat - 0.1);
        if hit > limit || off > if fl.goal > 0.0 { SAVE } else { 1.05 } || (along.abs() < 0.42 && v.length() > 8.0) {
            return Outcome::Crash(n * hit.min(4.0));
        }
        // A board across the velocity scrapes until it straightens out.
        self.vel -= v * (0.22 * (1.0 - along * along));
        if fl.goal > 0.0 && off > CLEAN {
            // Under-rotated: saved with a crouch, at the cost of speed.
            let bad = smooth((off - CLEAN) / (SAVE - CLEAN));
            self.vel -= v * (0.18 * bad);
            self.bump += (self.up - n * self.up.dot(n)) * (5.0 * bad);
        }
        self.up_v = self.up_v.clamp_length_max(4.0);
        self.yaw_rate = self.yaw_rate.clamp(-3.0, 3.0);
        Outcome::Riding
    }
}

impl Ride {
    /// Skis land only tips first: picks the full turn that needs the smaller change of rotation.
    fn ski_goal(&self, fl: &Flight, beta: f32, settle: f32, steer: f32) -> f32 {
        let t = settle.max(0.08);
        let base = (beta / TAU).round() * TAU;
        let mut best = (f32::MAX, base);
        for g in [base - TAU, base, base + TAU] {
            let rate = (g - beta) / t;
            let mut cost = (rate - self.yaw_rate).abs();
            if fl.total >= FULL_TURN && steer.abs() > 0.3 && (g - beta) * steer < 0.0 {
                // Steering is held: keep spinning while there is time.
                cost += 9.0;
            }
            cost += 6.0 * (rate.abs() - 8.0).max(0.0);
            if cost < best.0 {
                best = (cost, g);
            }
        }
        best.1
    }
}

impl Flight {
    fn start(&mut self, axis: Vec3, momentum: f32) {
        self.momentum = axis * momentum.min(MOMENTUM);
        self.turned = 0.0;
        self.goal = 1.0;
        self.rem = TAU;
    }
    fn end(&mut self) {
        self.momentum = Vec3::ZERO;
        self.whirl = Vec3::ZERO;
        self.rem = 0.0;
        self.tuck = 0.0;
        // The next flip only with a new press.
        self.stale = [true; 2];
    }
}
