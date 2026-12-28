//! The camera: on springs, behind and slightly above, looking where the rider is going.
use crate::math::*;
use crate::obstacles::{Hazards, contact, foliage};
use crate::scout::Ahead;
use core3d::frame::Camera;
use core3d::glam::{Quat, Vec2, Vec3};
use core3d::scene::World;

/// What the camera knows about the rider.
pub struct Subject {
    /// The point of attention (the lower chest).
    pub at: Vec3,
    pub vel: Vec3,
    /// The direction down the route and the direction of motion (unit, horizontal).
    pub route: Vec3,
    pub travel: Vec3,
    pub path_rate: f32,
    pub lean: f32,
    pub airborne: bool,
    /// When and where it will touch the snow, if flying.
    pub landing: Option<(f32, Vec3)>,
    /// Tumbling: legs and board are spread out, and the camera needs a little more room.
    pub fallen: bool,
    /// Skis are longer than a board: how much farther to stay so as not to crop the tails, m.
    pub long: f32,
    /// 1 standing, 2 sitting: the camera is closer and lower.
    pub calm: f32,
}

/// The player's choice: how many times farther than usual to stay, an addition to the field of view, rad, and
/// "reduce motion".
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Framing {
    pub distance: f32,
    pub fov: f32,
    pub still: bool,
}
impl Default for Framing {
    fn default() -> Self {
        Self { distance: 1.0, fov: 0.0, still: false }
    }
}

#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub dir: Vec3,
    pub up: Vec3,
    pub fov: f32,
}
impl View {
    pub fn blend(&self, o: &View, t: f32, cut: bool) -> Camera {
        Camera {
            eye: self.eye.lerp(o.eye, t),
            dir: self.dir.lerp(o.dir, t).normalize(),
            up: self.up.lerp(o.up, t).normalize(),
            fov_y: lerp(self.fov, o.fov, t),
            cut,
        }
    }
}

/// Limits of looking around by hand: ±110° sideways, down almost to the snow, up short of the
/// zenith.
const YAW: f32 = 1.92;
const TILT: (f32, f32) = (-0.44, 0.58);
/// The greatest speed (rad/s) and acceleration with which the hand turns the camera.
const SPIN: Vec2 = Vec2::new(3.0, 1.6);
const SPIN_UP: f32 = 45.0;
/// The frame for the rider's centre: shares of the frame height from the middle. The width limit is
/// worked out for a square window, so any wider one meets it with a margin.
const SIDE: (f32, f32) = (0.045, 0.073);
const HIGH: (f32, f32) = (-0.085, -0.046);
const LOW: (f32, f32) = (-0.140, -0.156);
/// How sharply the view may change its rate of turn, rad/s². Riding and the hand stay below this; it is for the
/// moment the rider or the camera itself meets a trunk.
const JOLT: f32 = 55.0;
/// While the jolt is being absorbed the rider may come closer to the edge of the frame, but only this far.
const SLACK: (f32, f32) = (0.073, 0.078);
const SLACK_HIGH: (f32, f32) = (-0.046, -0.0425);
const SLACK_LOW: (f32, f32) = (-0.156, -0.159);

/// How far the camera moves aside and up by itself so that the hero does not cover the way, rad.
const ASIDE: f32 = 0.25;
const RISE: f32 = 0.06;
/// How much higher than right behind the back the camera rides, rad: the way shows over the hero's head.
const ABOVE: f32 = 0.22;

/// The hand on the mouse: damps shaking, lets a calm turn through as it is.
#[derive(Clone, Copy)]
struct Hand {
    /// The mean speed with and without its sign: when shaking the first is small and the second
    /// large.
    net: Vec2,
    gross: f32,
    /// Where the turn is asked to go: x around the vertical, y the rise of the camera.
    want: Vec2,
    idle: f32,
    yaw: S1,
    tilt: S1,
}
impl Hand {
    fn push(&mut self, look: Vec2, dt: f32) {
        let dt = dt.clamp(1e-3, 0.1);
        let v = if look.is_finite() { look / dt } else { Vec2::ZERO };
        let k = ease(5.0, dt);
        self.net += (v - self.net) * k;
        self.gross += (v.length() - self.gross) * k;
        if v.length_squared() < 1e-6 {
            return;
        }
        let steady = self.net.length() / self.gross.max(1e-3);
        let calm = lerp(1.0, smooth((steady - 0.4) / 0.45), smooth((self.gross - 3.0) / 5.0));
        let v = v * calm / (1.0 + (v.length() / 9.0).powi(4)).powf(0.25);
        // Looking up lowers the camera. The target never runs far ahead of the camera, so after a jerk it soon
        // comes to rest.
        self.want.x = (self.want.x + v.x * dt).clamp(self.yaw.x - 0.7, self.yaw.x + 0.7).clamp(-YAW, YAW);
        self.want.y = (self.want.y - v.y * dt).clamp(self.tilt.x - 0.4, self.tilt.x + 0.4).clamp(TILT.0, TILT.1);
        self.idle = 0.0;
    }
    /// The turn and rise of the camera. It returns behind the back by itself, faster on the move.
    fn step(&mut self, speed: f32, dt: f32) -> (f32, f32) {
        self.idle += dt;
        let back = smooth((self.idle - 0.8) / 0.7) * lerp(0.7, 3.6, smooth(speed / 14.0));
        self.want *= 1.0 - ease(back, dt);
        for (s, want, top) in [(&mut self.yaw, self.want.x, SPIN.x), (&mut self.tilt, self.want.y, SPIN.y)] {
            // The same critical spring, but with saturated speed and acceleration.
            const W: f32 = 50.0;
            let v = (want - s.x) * W * 0.5;
            let v = v / (1.0 + (v / top).powi(4)).powf(0.25);
            s.v += (2.0 * W * (v - s.v)).clamp(-SPIN_UP, SPIN_UP) * dt;
            s.x += s.v * dt;
        }
        (self.yaw.x, self.tilt.x)
    }
}

/// The view at which a point in direction `to` is seen at these tangents (x right, y up) from the middle
/// of the frame.
fn gaze(to: Vec3, x: f32, y: f32) -> Vec3 {
    let to = norm_or(to, Vec3::Z);
    let s = to.y * (1.0 + x * x + y * y).sqrt() / (1.0 + y * y).sqrt();
    let pitch = s.clamp(-1.0, 1.0).asin() - y.atan();
    let turn = x.atan2(pitch.cos() - y * pitch.sin());
    let flat = Quat::from_rotation_y(turn) * Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z);
    flat * pitch.cos() + Vec3::Y * pitch.sin()
}
/// The inverse of `gaze`: where in the frame a point is when looking along `dir`.
fn seen(to: Vec3, dir: Vec3) -> (f32, f32) {
    let r = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let z = to.dot(dir).max(0.05);
    (to.dot(r) / z, to.dot(r.cross(dir)) / z)
}

/// The view without jolts: it repeats the wanted one exactly until that turns too sharply, then catches up softly.
#[derive(Clone, Copy)]
struct Gimbal {
    dir: Vec3,
    /// The wanted view a step ago.
    want: Vec3,
    /// The rate of turn, rad/s.
    spin: Vec3,
}
impl Gimbal {
    fn step(&mut self, want: Vec3, dt: f32) -> Vec3 {
        let turn = |a: Vec3, b: Vec3| {
            let n = a.cross(b);
            n.normalize_or_zero() * n.length().atan2(a.dot(b))
        };
        let late = turn(self.dir, self.want);
        let angle = late.length();
        // It catches up no faster than it can brake.
        let rate = turn(self.want, want) / dt + late.normalize_or_zero() * (angle / dt).min((JOLT * angle).sqrt());
        self.spin += (rate - self.spin).clamp_length_max(JOLT * dt);
        self.want = want;
        self.dir = (Quat::from_scaled_axis(self.spin * dt) * self.dir).normalize_or(want);
        self.dir
    }
}

/// The whole state of the camera. A plain copy: rewinding saves and restores it whole.
#[derive(Clone, Copy)]
pub struct Chase {
    /// The horizontal direction from the camera to the rider.
    dir: S3,
    /// The lag of the point of attention behind the rider.
    focus: S3,
    dist: S1,
    /// The rise above the desired height when the terrain is in the way.
    lift: S1,
    dodge: S3,
    shove: S3,
    /// The share of the distance that crowns and trunks leave when looking around by hand.
    reach: S1,
    /// The camera does not come closer to the rider than this: in flight and in a tumble the rider
    /// needs more room.
    room: S1,
    /// How far below the middle of the frame to keep the rider (tangent).
    drop: S1,
    fov: S1,
    roll: S1,
    height: S1,
    /// A shift of the camera to the outside of the arc: the rider leaves the centre of the frame
    /// towards the turn.
    drift: S1,
    /// Going around crowns about the rider, rad, and where it is heading.
    round: S1,
    way: f32,
    /// What is ahead and how the camera stands for it: aside and higher, rad. The side is kept until the target is
    /// passed.
    pub ahead: Ahead,
    aside: S1,
    rise: S1,
    /// The sign is the side (+ to the hero's left), half for a flight, whole for a rail.
    side: f32,
    hand: Hand,
    prev_v: Vec3,
    /// Where the camera was and how fast it moves: it goes around trunks in advance.
    eye: Option<Vec3>,
    eye_v: Vec3,
    view: Option<Gimbal>,
}

impl Chase {
    pub fn new(s: &Subject) -> Self {
        Self {
            dir: S3::at(norm_or(s.travel + s.route, s.route)),
            focus: S3::default(),
            dist: S1::at(5.0),
            lift: S1::at(0.0),
            dodge: S3::default(),
            shove: S3::default(),
            reach: S1::at(1.0),
            room: S1::at(3.8),
            drop: S1::at(-0.1),
            fov: S1::at(0.90),
            roll: S1::default(),
            height: S1::at(1.0),
            drift: S1::default(),
            round: S1::default(),
            way: 0.0,
            ahead: Ahead::default(),
            aside: S1::default(),
            rise: S1::at(ABOVE * (1.0 - s.calm.min(1.0))),
            side: 0.0,
            hand: Hand { net: Vec2::ZERO, gross: 0.0, want: Vec2::ZERO, idle: 10.0, yaw: S1::default(), tilt: S1::default() },
            prev_v: s.vel,
            eye: None,
            eye_v: s.vel,
            view: None,
        }
    }

    /// The increment of looking around by hand in a frame, rad.
    pub fn turn(&mut self, look: Vec2, dt: f32) {
        self.hand.push(look, dt);
    }

    /// Where to turn the camera around the rider so that needles do not cover them now and in half
    /// a second, and how covered even the best path is (0..1).
    fn around(&self, world: &World, sight: &Hazards, pivot: Vec3, flow: Vec3, eye: impl Fn(f32) -> Vec3) -> (f32, f32) {
        const TURNS: i32 = 5;
        let hidden = |turn: f32| {
            let arm = eye(turn);
            let mut sum = 0.0f32;
            for (t, share) in [(0.0, 1.0f32), (0.15, 1.0), (0.3, 0.9), (0.45, 0.7), (0.6, 0.4)] {
                let p = pivot + flow * t;
                let p = p + Vec3::Y * (world.height(p.x, p.z) - world.height(pivot.x, pivot.z));
                let mut worst = 0.0f32;
                for k in [0.25, 0.45, 0.65, 0.85, 1.0] {
                    let q = p + arm * k;
                    for o in sight.near(q) {
                        worst = worst.max(((foliage(o, q) + 0.35) / 0.6).clamp(0.0, 1.0));
                    }
                }
                sum = sum.max(worst * share);
            }
            sum
        };
        let straight = hidden(0.0);
        let mut best = (straight + 0.10 * self.way.abs(), 0.0, straight);
        if straight > 0.0 || self.way.abs() > 0.02 {
            for i in 1..=TURNS {
                for side in [-1.0, 1.0] {
                    let turn = side * i as f32 * 0.13;
                    let h = hidden(turn);
                    // A smaller turn is better, and so is the side it is already going to.
                    let cost = h + 0.30 * turn.abs() + 0.35 * (turn - self.way).abs();
                    if cost < best.0 {
                        best = (cost, turn, h);
                    }
                }
            }
        }
        (best.1, best.2)
    }

    pub fn step(&mut self, world: &World, solid: &Hazards, sight: &Hazards, s: &Subject, taste: Framing, dt: f32) -> View {
        let speed = s.vel.length();
        let calm = s.calm.min(1.0);
        let (yaw, tilt) = self.hand.step(speed, dt);
        // The farther the player has looked around, the more tightly the camera is tied to the rider: no
        // lead and no lag.
        let free = 1.0 - smooth(Vec2::new(yaw, tilt * 1.4).length() / 0.55);

        // The hero covers whatever is right behind them. So the camera approaches rails slightly from the side and
        // rises before a flight. The hand on the mouse matters more: once the player looks around, the camera lets
        // go of its own movement.
        if self.ahead.aside > 0.05 && (self.side == 0.0 || self.ahead.rail && self.side.abs() < 1.0) {
            // The rail is on the left, and so is the camera: then the rail comes out from behind
            // the hero's back even farther.
            self.side = if self.ahead.lies > 0.0 { -1.0 } else { 1.0 } * if self.ahead.rail { 1.0 } else { 0.5 };
        } else if self.ahead.aside == 0.0 && self.aside.x.abs() < 0.03 {
            self.side = 0.0;
        }
        let gentle = if taste.still { 0.5 } else { 1.0 };
        let aside = self.aside.step(self.side.signum() * self.ahead.aside * (self.side != 0.0) as u32 as f32 * ASIDE * gentle * free, 2.1, 1.0, dt);
        let rise = self.rise.step(self.ahead.rise * RISE * free + ABOVE * (1.0 - calm), 2.1, 1.0, dt);
        let (yaw, tilt) = (yaw + aside, tilt + rise);

        // Between the fall line and the trajectory: arcs read well and the horizon does not dart
        // about.
        let ahead = Quat::from_rotation_y(-(s.path_rate * 0.55).clamp(-0.5, 0.5)) * s.travel;
        let along = lerp(0.0, 0.52, smooth(speed / 5.0));
        let want = norm_or(s.route * (1.0 - along) + ahead * along, s.route);
        self.dir.step(want, if s.airborne { 1.2 } else { 1.9 }, 1.0, dt);
        let dir = norm_or(Vec3::new(self.dir.x.x, 0.0, self.dir.x.z), s.route);

        // The point of attention keeps the rider's speed but softens jolts; in a jump it lags in
        // height. Sideways too: in an arc the rider moves slightly off centre, into the turn.
        let dv = (s.vel - self.prev_v).clamp_length_max(1.5);
        self.prev_v = s.vel;
        self.focus.v -= dv * Vec3::new(0.55, if s.airborne { 0.55 } else { 0.75 }, 0.35);
        self.focus.step(Vec3::ZERO, if s.airborne { 2.6 } else { 4.2 }, 1.0, dt);
        self.focus.x = self.focus.x.clamp_length_max(1.3);
        let high = self.focus.x.y;
        let lag = Vec3::new(self.focus.x.x * free, soft_cap(high.abs(), 0.12, 0.36).copysign(high) * lerp(0.4, 1.0, free), self.focus.x.z * free);
        let mut pivot = s.at + lag;
        // A fallen rider is kept in the frame just like a standing one: otherwise the camera would
        // run into the snow.
        pivot.y = pivot.y.max(world.height(pivot.x, pivot.z) + 0.62);

        // At speed the frame is wider while the camera itself hardly falls behind: the ground flies
        // faster and the rider does not shrink.
        let far = 4.05 * taste.distance + s.long + 0.085 * speed.min(26.0);
        let dist = self.dist.step(lerp(far, 5.0, calm) - 0.9 * (s.calm - 1.0).max(0.0) + if s.fallen { 1.1 } else if s.airborne { 0.8 } else { 0.0 }, 1.6, 1.0, dt);
        let height = self.height.step(lerp((0.86 + 0.006 * speed) * taste.distance, 0.72, calm), 1.6, 1.0, dt);
        let out = free * self.drift.step(-0.8 * (s.lean * 1.5).tanh() * smooth(speed / 8.0) * (1.0 - calm) * if taste.still { 0.4 } else { 1.0 }, 1.7, 1.0, dt);
        pivot += dir.cross(Vec3::Y) * out;
        // An arm of constant length: looking around moves the camera over a sphere about the chest.
        let arm = Vec2::new(dist, height).length();
        let place = |yaw: f32, tilt: f32, arm: f32| {
            let up = (height.atan2(dist) + tilt).clamp(-0.1, 0.95);
            pivot + (Quat::from_rotation_y(-yaw) * -dir * up.cos() + Vec3::Y * up.sin()) * arm
        };
        let flow = Vec3::new(s.vel.x, 0.0, s.vel.z);
        let (way, shut) = self.around(world, sight, pivot, flow, |turn| place(yaw + turn, tilt, arm) - pivot);
        self.way += (way * free - self.way) * ease(8.0, dt);
        self.round.step(self.way, 3.6, 1.0, dt);
        let yaw = yaw + self.round.x;
        let back = Quat::from_rotation_y(-yaw) * -dir;
        let across = back.cross(Vec3::Y);

        // Off the course the forest is thicker: when looking around the camera comes closer so that
        // branches do not cover the rider.
        let whole = place(yaw, tilt, arm);
        // Closer than 3.8 m the rider with the board no longer fits in the frame.
        let room = self.room.step(if s.fallen { 4.7 } else if s.airborne { 4.8 } else { 4.15 } + s.long, 7.0, 1.0, dt);
        let least = (room / arm).clamp(0.6, 1.0);
        let mut open = lerp(1.0, least, shut);
        if free < 1.0 {
            for i in 0..8 {
                let k = 0.62 + i as f32 * 0.055;
                let q = pivot.lerp(whole, k);
                if sight.near(q).any(|o| contact(o, q, 0.35).is_some()) {
                    open = lerp(k - 0.03, 1.0, free).clamp(least, open);
                    break;
                }
            }
        }
        let reach = self.reach.step(open, if open < self.reach.x { 9.0 } else { 2.0 }, 1.0, dt).clamp(least, 1.0);
        let arm = arm * reach;
        let mut eye = place(yaw, tilt, arm);

        // Obstacles: go around smoothly in advance, push out hard at close range.
        let mut push = Vec3::ZERO;
        let p = eye + self.dodge.x;
        for o in sight.near(p) {
            if let Some((n, d)) = contact(o, p, 1.5) {
                push += Vec3::new(n.x, n.y.max(0.0) * 0.5, n.z) * d * (0.35 + 0.65 * free);
            }
        }
        // A crown between the camera and the rider: go around it sideways until the rider is seen
        // again.
        let wide = lerp(1.4, 0.5, smooth((speed - 3.0) / 5.0));
        for (k, share) in [(0.3, 1.0), (0.55, 0.8), (0.75, 0.6)] {
            let q = p.lerp(pivot, k);
            for o in sight.near(q) {
                if let Some((n, d)) = contact(o, q, wide) {
                    let side = n.dot(across);
                    let side = if side.abs() < 0.15 { -out.signum() } else { side.signum() };
                    push += across * (side * d * share * (0.4 + 0.6 * free));
                }
            }
        }
        // A trunk in the way of the camera itself: step off its line a third of a second before
        // meeting it.
        let mut rush = false;
        let fast = Vec3::new(self.eye_v.x, 0.0, self.eye_v.z);
        let lane = norm_or(fast, back).cross(Vec3::Y);
        for i in 0..5 {
            let q = p + fast * (0.07 * i as f32);
            for o in solid.near(q) {
                if let Some((n, d)) = contact(o, q, 0.75) {
                    let side = n.dot(lane);
                    push += lane * (if side < 0.0 { -1.0 } else { 1.0 } * d * 1.6);
                    rush = true;
                }
            }
        }
        let goal = (self.dodge.x + push.clamp_length_max(2.0)) * if push == Vec3::ZERO { 0.0 } else { 1.0 };
        self.dodge.step(goal.clamp_length_max(4.0), if push == Vec3::ZERO { 1.8 } else if rush { 9.0 } else { 6.5 }, 1.0, dt);
        eye += self.dodge.x;

        // Terrain: under the camera, between it and the rider, and where the hand is leading it.
        let mut need: f32 = 0.0;
        let turning = place(yaw + self.hand.yaw.v * 0.14, tilt + self.hand.tilt.v * 0.10, arm);
        for (k, clear) in [(0.0, 0.85), (0.25, 0.70), (0.5, 0.45)] {
            for e in [eye, turning] {
                let q = e.lerp(pivot, k);
                need = need.max((clear - q.y + world.height(q.x, q.z)) / (1.0 - k));
            }
        }
        let near = eye + back * 1.2;
        need = need.max(world.height(near.x, near.z) + 0.7 - eye.y);
        // The slope behind the hero is higher than the one below: by the landing the camera would run into the snow at
        // full speed and dip sharply. So it rises through the whole flight, just enough to come down together with the
        // hero but not to touch the snow.
        let mut soft = 0.0f32;
        if let Some((left, spot)) = s.landing {
            let run = eye - s.at + spot;
            for back_to in [0.0, 0.25] {
                let q = run.lerp(spot, back_to);
                soft = soft.max((world.height(q.x, q.z) + 1.05 - (q.y + 0.85)) / (1.0 - back_to));
            }
            soft *= smooth((1.6 - left) / 0.5);
        }
        let (goal, pace) = if need > soft { (need, 9.0) } else { (soft, 4.5) };
        self.lift.step(goal, if self.lift.x < goal { pace } else { 2.2 }, 1.0, dt);
        eye.y += self.lift.x.max(0.0);
        // Going around and rising change the direction to the camera, not the distance.
        let d = eye - pivot;
        let l = d.length().max(0.1);
        eye = pivot + d * (l.clamp(0.95 * arm, 1.06 * arm) / l);
        let d = eye - s.at;
        let l = d.length().max(0.1);
        // And not to the zenith: however tightly walls and branches press, the view stays tilted.
        let flat = Vec3::new(d.x, 0.0, d.z).normalize_or(back);
        let up = soft_cap((d.y / l).clamp(-1.0, 1.0).asin(), 0.90, 1.08);
        eye = s.at + (flat * up.cos() + Vec3::Y * up.sin()) * soft_cap(l, room, room - 0.4);
        // The last line of defence: early and gentle at first, certain right at the bark.
        let mut shove = Vec3::ZERO;
        for o in solid.near(eye) {
            if let Some((n, d)) = contact(o, eye, 0.90) {
                shove += n * d;
            }
        }
        eye += self.shove.step(shove, 12.0, 1.0, dt);
        for o in solid.near(eye) {
            if let Some((n, d)) = contact(o, eye, 0.15) {
                eye += n * d;
            }
        }
        let ground = world.height(eye.x, eye.z);
        eye.y = ground + soft_cap(eye.y - ground, 0.95, 0.55);
        let moved = self.eye.map_or(s.vel, |e| (eye - e) / dt);
        self.eye = Some(eye);
        self.eye_v += (moved.clamp_length_max(40.0) - self.eye_v) * ease(16.0, dt);

        // The horizon with the mountains stays in the upper third and the rider never drops below
        // the lower one: on a steep slope the rider wins, on a gentle one the horizon does. When
        // looking around only the rider matters.
        let fov = self.fov.step(0.85 + taste.fov + if taste.still { 0.05 } else { 0.16 * smooth((speed - 6.0) / 22.0) }, 1.8, 1.0, dt);
        let half = (fov * 0.5).tan();
        let body = norm_or(pivot - eye, dir).y.clamp(-0.99, 0.99).asin();
        let sky = -(0.38 * half).atan();
        let low = body + (0.24 * half).atan();
        let k = 0.05;
        let aim = low - k * (1.0 + ((low - sky) / k).clamp(-20.0, 20.0).exp()).ln();
        // If the camera looks steeply down, the board sticks out towards it: the rider stands higher so that
        // its edge is not cropped.
        let steep = 1.0 - 0.25 * smooth((-body.sin() - 0.34) / 0.24);
        // The rest position is inside the limits below: pressed against them, the view would repeat every crouch
        // of the rider in a turn.
        let drop = lerp(-0.20 * half, (body - aim).clamp(-0.6, 0.6).tan(), free).clamp(-0.26 * steep * half, -0.08 * half);
        let drop = self.drop.step(drop, 5.0, 1.0, dt);
        let lead = dir * ((0.6 + 0.05 * speed) * free);
        let to = Vec3::new(pivot.x + lead.x - eye.x, 0.0, pivot.z + lead.z - eye.z).normalize_or(dir) * body.cos() + Vec3::Y * body.sin();
        let look = gaze(to, 0.0, drop);

        // The frame has the last word: wherever the camera and the rider end up, the rider is seen slightly
        // below the middle.
        let c = s.at - eye;
        let (x, y) = seen(c, look);
        let full = 2.0 * half;
        let x = soft_cap(x.abs(), SIDE.0 * full, SIDE.1 * full).copysign(x);
        let y = soft_cap(soft_cap(y, HIGH.0 * full, HIGH.1 * full), LOW.0 * steep * full, LOW.1 * steep * full);
        let look = gaze(c, x, y);
        let look = self.view.get_or_insert(Gimbal { dir: look, want: look, spin: Vec3::ZERO }).step(look, dt);
        let (x, y) = seen(c, look);
        let x = soft_cap(x.abs(), SLACK.0 * full, SLACK.1 * full).copysign(x);
        let y = soft_cap(soft_cap(y, SLACK_HIGH.0 * full, SLACK_HIGH.1 * full), SLACK_LOW.0 * full, SLACK_LOW.1 * full);
        let look = gaze(c, x, y);
        if let Some(v) = &mut self.view {
            v.dir = look;
        }
        // The roll is barely noticeable: anything more makes one seasick.
        let roll = self.roll.step(if taste.still { 0.0 } else { (s.lean * 0.05 * free).clamp(-0.045, 0.045) }, 2.5, 1.0, dt);
        let up = Quat::from_axis_angle(look, roll) * Vec3::Y;
        View { eye, dir: look, up, fov }
    }
}
