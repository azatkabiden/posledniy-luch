//! Rolling logs and machines on the course.
use crate::chase::Prey;
use crate::ground::Field;
use crate::math::*;
use core3d::actors::{List, MAX_DYNAMIC, MAX_MOVING, MovingProp};
use core3d::glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use core3d::level::StageProp;
use core3d::scene::{Collider, World};

/// The size of `StageProp::RollingLog`.
pub const LOG_RADIUS: f32 = 0.28;
const LOG_HALF: f32 = 2.5;
/// The ends the log rests on the snow with.
const ARM: f32 = 1.9;
pub const LOGS: usize = 20;
const CARS: usize = MAX_MOVING - LOGS;

/// A log is two heavy points on a rigid rod: that gives both the yaw and the hopping ends by itself.
#[derive(Clone, Copy, Debug, Default)]
struct Log {
    live: bool,
    /// Waits for its turn in the stack.
    delay: f32,
    a: Vec3,
    b: Vec3,
    va: Vec3,
    vb: Vec3,
    roll: f32,
    spin: f32,
    old: (Vec3, Vec3, f32),
    calm: f32,
    asleep: bool,
    /// Has already rolled out of the stack: while the log lies in it, the box of the stack does not push it
    /// out.
    free: bool,
}

#[derive(Clone, Copy, Debug)]
struct Car {
    prop: StageProp,
    from: Vec2,
    to: Vec2,
    speed: f32,
    v: f32,
    l: f32,
    old: f32,
}
/// Half extents: aside, up, along the heading.
fn size(prop: StageProp) -> Vec3 {
    match prop {
        StageProp::Groomer => Vec3::new(2.1, 1.45, 4.0),
        StageProp::Sleigh => Vec3::new(0.8, 0.8, 1.7),
        _ => Vec3::splat(0.8),
    }
}

/// What the body is made of along its length: half width, top, from and to along the heading. Taken from the
/// model.
type Hull = [(f32, f32, f32, f32)];
fn hull(prop: StageProp) -> &'static Hull {
    match prop {
        // Tiller, bed, cabin, bonnet, blade.
        StageProp::Groomer => &[(2.18, 1.02, -4.0, -2.5), (2.05, 1.98, -2.5, -1.6), (2.05, 2.95, -1.6, 1.6), (2.05, 1.70, 1.6, 2.8), (2.16, 1.45, 2.8, 4.1)],
        StageProp::Sleigh => &[(0.8, 1.6, -1.7, 1.7)],
        _ => &[(0.8, 1.6, -0.8, 0.8)],
    }
}
/// How deep the boxes go into the snow: on a slope the edge of the machine is below its middle.
const SUNK: f32 = 0.6;

#[derive(Clone)]
pub struct Moving {
    logs: [Log; LOGS],
    cars: [Option<Car>; CARS],
}

impl Moving {
    pub fn new() -> Self {
        Self { logs: [Log::default(); LOGS], cars: [None; CARS] }
    }
    pub fn clear(&mut self) {
        *self = Self::new();
    }
    /// The stack rolls apart from the top: the upper logs break loose first.
    pub fn spill(&mut self, world: &World, from: Vec3, dir: Vec2, count: u8) {
        let d = dir.normalize_or(Vec2::Y);
        // The axis of the log lies across its path.
        let side = Vec3::new(d.y, 0.0, -d.x);
        let f = Vec3::new(d.x, 0.0, d.y);
        let mut n = 0;
        let (mut row, mut left) = (4i32, 4i32);
        let mut level = 0;
        for l in self.logs.iter_mut().filter(|l| !l.live).take(count as usize) {
            let k = row - left;
            let at = from + f * ((k as f32 - (row - 1) as f32 * 0.5) * LOG_RADIUS * 2.06);
            let y = world.height(at.x, at.z).max(from.y - 0.5) + LOG_RADIUS + level as f32 * LOG_RADIUS * 1.75;
            let c = Vec3::new(at.x, y, at.z) + side * (0.22 * wobble(n as f32 * 3.7, 1.0));
            let v = f * (2.6 + 0.6 * wobble(n as f32 * 2.3, 4.0)) + Vec3::Y * 0.4;
            let yaw = side + f * (0.05 * wobble(n as f32 * 5.1, 9.0));
            *l = Log { live: true, delay: (count as i32 - 1 - n) as f32 * 0.16, a: c + yaw * ARM, b: c - yaw * ARM, va: v, vb: v, ..Log::default() };
            l.old = (l.a, l.b, 0.0);
            n += 1;
            left -= 1;
            if left == 0 {
                row = (row - 1).max(1);
                left = row;
                level += 1;
            }
        }
    }
    pub fn cross(&mut self, prop: StageProp, from: Vec3, to: Vec3, speed: f32) {
        let car = Car { prop, from: xz(from), to: xz(to), speed: speed.clamp(0.0, 25.0), v: 0.0, l: 0.0, old: 0.0 };
        if let Some(s) = self.cars.iter_mut().find(|c| c.is_none()) {
            *s = Some(car);
        }
    }

    pub fn step(&mut self, world: &World, field: &Field, prey: &Prey, dt: f32) {
        for l in self.logs.iter_mut().filter(|l| l.live) {
            l.old = (l.a, l.b, l.roll);
            if l.delay > 0.0 {
                l.delay -= dt;
            } else if !l.asleep {
                l.step(world, field, dt);
            }
            // They have rolled away far behind: no longer needed.
            if (l.a - prey.pos).length_squared() > 250.0 * 250.0 || !l.a.is_finite() || !l.b.is_finite() {
                l.live = false;
            }
        }
        for i in 0..LOGS {
            for j in i + 1..LOGS {
                let (p, q) = self.logs.split_at_mut(j);
                collide(&mut p[i], &mut q[0]);
            }
        }
        for c in self.cars.iter_mut().flatten() {
            c.step(prey, dt);
        }
    }
    pub fn view(&self, world: &World, t: f32, out: &mut List<MovingProp, MAX_MOVING>) {
        out.clear();
        for l in self.logs.iter().filter(|l| l.live) {
            let (a, b) = (l.old.0.lerp(l.a, t), l.old.1.lerp(l.b, t));
            let x = (a - b).normalize_or(Vec3::X);
            let q = Quat::from_axis_angle(x, lerp(l.old.2, l.roll, t)) * Quat::from_mat3(&basis(x, Vec3::Y));
            out.push(MovingProp { prop: StageProp::RollingLog, transform: Mat4::from_rotation_translation(q, (a + b) * 0.5), vel: (l.va + l.vb) * 0.5 });
        }
        for c in self.cars.iter().flatten() {
            let (m, vel) = c.place(world, lerp(c.old, c.l, t));
            out.push(MovingProp { prop: c.prop, transform: m, vel });
        }
    }
    pub fn colliders(&self, world: &World, near: Vec3, out: &mut List<Collider, MAX_DYNAMIC>) {
        for c in self.cars.iter().flatten() {
            let (m, _) = c.place(world, c.l);
            if (m.w_axis.truncate() - near).length() < 45.0 {
                // Boxes cannot tilt, so the body lies on the slope in steps.
                for &(wide, top, a, b) in hull(c.prop) {
                    let half = Vec3::new(wide, (top + SUNK) * 0.5, (b - a) * 0.5);
                    let base = m.transform_point3(Vec3::Z * ((a + b) * 0.5));
                    out.push(Collider::Box { center: base + Vec3::Y * (top - half.y), half, yaw: yaw_of(c.to - c.from) });
                }
            }
        }
        for l in self.logs.iter().filter(|l| l.live) {
            let c = (l.a + l.b) * 0.5;
            if (c - near).length() < 35.0 {
                let x = l.a - l.b;
                // A tilted log as two boxes: on a hump its middle does not hang above the snow.
                for k in [-0.5f32, 0.5] {
                    let half = Vec3::new(LOG_HALF * 0.5, LOG_RADIUS, LOG_RADIUS);
                    out.push(Collider::Box { center: c + x.normalize_or(Vec3::X) * (LOG_HALF * k), half, yaw: (-x.z).atan2(x.x) });
                }
            }
        }
    }
}

impl Log {
    fn step(&mut self, world: &World, field: &Field, dt: f32) {
        let x = (self.a - self.b).normalize_or(Vec3::X);
        let (mut ground, mut clear) = (0, true);
        for (p, v) in [(&mut self.a, &mut self.va), (&mut self.b, &mut self.vb)] {
            let (h, g) = world.near.bspline(Vec2::new(p.x, p.z));
            let n = Vec3::new(-g.x, 1.0, -g.y).normalize();
            let deep = (h + LOG_RADIUS - p.y) * n.y;
            if deep > -0.01 {
                ground += 1;
                p.y += deep.max(0.0) / n.y;
                let vn = v.dot(n);
                let mut slip = *v - n * vn;
                // Across its axis it rolls, along it it ploughs the snow.
                let along = x * slip.dot(x);
                slip -= along * ease(2.2, dt);
                // A solid cylinder: a third of the force goes into the spin. Loose snow slows it down.
                let pull = Vec3::NEG_Y * G;
                let down = pull - n * pull.dot(n);
                slip += down * (2.0 / 3.0) * dt;
                let speed = slip.length();
                slip *= (1.0 - (0.55 + 0.012 * speed * speed) * dt / speed.max(0.4)).max(0.0);
                *v = slip + n * if vn < -0.7 { -vn * 0.38 } else { vn.max(0.0) };
            } else {
                v.y -= G * dt;
            }
            *p += *v * dt;
            let mut q = xz(*p);
            if !self.free {
                clear &= field.push_out(&mut q, LOG_RADIUS).is_none();
            } else if let Some(n) = field.push_out(&mut q, LOG_RADIUS) {
                (p.x, p.z) = (q.x, q.y);
                let into = xz(*v).dot(n).min(0.0);
                v.x -= n.x * into * 1.35;
                v.z -= n.y * into * 1.35;
            }
        }
        self.free |= clear;
        // A rod: the length is constant, the speed along the axis is shared.
        let d = self.a - self.b;
        let l = d.length().max(1e-4);
        let x = d / l;
        let fix = x * ((2.0 * ARM - l) * 0.5);
        self.a += fix;
        self.b -= fix;
        let rel = x * ((self.va - self.vb).dot(x) * 0.5);
        self.va -= rel;
        self.vb += rel;

        let v = (self.va + self.vb) * 0.5;
        if ground > 0 {
            // No slipping: the rotation follows the motion.
            let want = Vec3::Y.cross(v).dot(x) / LOG_RADIUS;
            self.spin += (want - self.spin) * ease(12.0, dt);
        }
        self.roll = turn(self.roll + self.spin * dt);
        self.old.2 = self.roll - self.spin * dt;
        self.calm = if self.va.length() + self.vb.length() < 0.25 && ground == 2 { self.calm + dt } else { 0.0 };
        if self.calm > 0.6 {
            (self.asleep, self.va, self.vb, self.spin) = (true, Vec3::ZERO, Vec3::ZERO, 0.0);
            self.old = (self.a, self.b, self.roll);
        }
    }
}

/// A simplified collision: the nearest points of the axes, pushing apart and an exchange of speed along the
/// normal.
fn collide(p: &mut Log, q: &mut Log) {
    if !p.live || !q.live || p.delay > 0.0 && q.delay > 0.0 || p.asleep && q.asleep {
        return;
    }
    let (cp, cq) = ((p.a + p.b) * 0.5, (q.a + q.b) * 0.5);
    if (cp - cq).length_squared() > (2.0 * LOG_HALF + 0.6).powi(2) {
        return;
    }
    let (u, v) = ((p.a - p.b).normalize_or(Vec3::X), (q.a - q.b).normalize_or(Vec3::X));
    let w = cp - cq;
    let k = u.dot(v);
    let den = 1.0 - k * k;
    let s = if den > 1e-3 { ((k * v.dot(w) - u.dot(w)) / den).clamp(-LOG_HALF, LOG_HALF) } else { 0.0 };
    let t = (v.dot(w) + k * s).clamp(-LOG_HALF, LOG_HALF);
    let s = (k * t - u.dot(w)).clamp(-LOG_HALF, LOG_HALF);
    let d = cp + u * s - cq - v * t;
    let l = d.length();
    if l >= 2.0 * LOG_RADIUS || l < 1e-4 {
        return;
    }
    let n = d / l;
    // The ones still lying in the stack cannot be moved: they act as the support.
    let (mp, mq) = (p.delay <= 0.0, q.delay <= 0.0);
    let share = if mp && mq { 0.5 } else { 1.0 };
    let push = n * (2.0 * LOG_RADIUS - l) * share;
    let vr = ((p.va + p.vb) * 0.5 - (q.va + q.vb) * 0.5).dot(n).min(0.0) * 1.3 * share;
    if mp {
        let e = 0.5 * s / ARM;
        (p.a, p.b) = (p.a + push * (1.0 + e), p.b + push * (1.0 - e));
        (p.va, p.vb) = (p.va - n * vr * (1.0 + e), p.vb - n * vr * (1.0 - e));
        p.asleep = false;
    }
    if mq {
        let e = 0.5 * t / ARM;
        (q.a, q.b) = (q.a - push * (1.0 + e), q.b - push * (1.0 - e));
        (q.va, q.vb) = (q.va + n * vr * (1.0 + e), q.vb + n * vr * (1.0 - e));
        q.asleep = false;
    }
}

impl Car {
    fn step(&mut self, prey: &Prey, dt: f32) {
        self.old = self.l;
        let (d, len) = ((self.to - self.from).normalize_or(Vec2::Y), (self.to - self.from).length());
        let stop = (len - self.l).max(0.0);
        let mut want = self.speed.min((2.0 * 1.6 * stop).sqrt());
        // The driver sees a person lying in the way and waits.
        let half = size(self.prop);
        let q = xz(prey.pos) - self.from - d * self.l;
        let (ahead, side) = (q.dot(d) - half.z, q.perp_dot(d).abs() - half.x);
        if side < 1.2 && ahead > -0.5 && ahead < 9.0 && prey.pace < 6.0 {
            want = 0.0;
        }
        self.v += (want - self.v).clamp(-4.0 * dt, 2.0 * dt);
        self.l = (self.l + self.v * dt).min(len);
    }
    /// Sits on the terrain with its four corners.
    fn place(&self, world: &World, l: f32) -> (Mat4, Vec3) {
        let d = (self.to - self.from).normalize_or(Vec2::Y);
        let c = self.from + d * l;
        let r = Vec2::new(d.y, -d.x);
        let half = size(self.prop) * 0.8;
        let h = |a: f32, b: f32| {
            let p = c + d * (a * half.z) + r * (b * half.x);
            world.height(p.x, p.y)
        };
        let (fl, fr, bl, br) = (h(1.0, 1.0), h(1.0, -1.0), h(-1.0, 1.0), h(-1.0, -1.0));
        let f = Vec3::new(d.x, (fl + fr - bl - br) / (4.0 * half.z), d.y).normalize();
        let s = Vec3::new(r.x, (fl + bl - fr - br) / (4.0 * half.x), r.y);
        let up = f.cross(s).normalize_or(Vec3::Y);
        let m = Mat3::from_cols(up.cross(f).normalize(), up, f);
        (Mat4::from_translation(Vec3::new(c.x, (fl + fr + bl + br) * 0.25, c.y)) * Mat4::from_mat3(m), f * self.v)
    }
}
