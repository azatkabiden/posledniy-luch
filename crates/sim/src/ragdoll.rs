//! The tumble: 12 rigid bodies (13 for the skier, who has two skis) with joints and joint limits. The solver is
//! position-based (XPBD): one pass per 240 Hz step, which is enough because the step is small.
use crate::math::*;
use crate::obstacles::{Hazards, contact};
use crate::ride::{G, MASS, surface};
use crate::skel::{Rig, Skel};
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone, PARENT};
use core3d::scene::World;

/// The largest number of bodies.
const N: usize = 13;
const BOARD: usize = 0;
/// The right ski; the left one lies in place of the board.
const OTHER: usize = 12;
const PELVIS: usize = 1;
const CHEST: usize = 2;
const HEAD: usize = 3;
const THIGHS: [(usize, Bone, Bone, Bone); 2] = [(8, Bone::ThighF, Bone::ShinF, Bone::FootF), (10, Bone::ThighB, Bone::ShinB, Bone::FootB)];
const LOOSE: [Bone; 4] = [Bone::HandF, Bone::HandB, Bone::FingersF, Bone::FingersB];

struct Part {
    bone: Bone,
    com: Vec3,
    mass: f32,
    /// Principal moments of inertia in the axes of the bind pose.
    inertia: Vec3,
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const fn part(bone: Bone, com: Vec3, mass: f32, inertia: Vec3) -> Part {
    Part { bone, com, mass, inertia }
}
// The inertia of the limbs is exaggerated about one and a half times: the jerks are softer, and to
// the eye the motion is the same.
const PARTS: [Part; 12] = [
    part(Bone::Board, v(0.0, 0.05, 0.0), 6.5, v(0.95, 0.95, 0.09)),
    part(Bone::Pelvis, v(0.05, 0.88, 0.0), 14.0, v(0.16, 0.14, 0.14)),
    part(Bone::Chest, v(0.06, 1.23, 0.0), 27.0, v(0.62, 0.42, 0.50)),
    part(Bone::Head, v(0.02, 1.55, 0.0), 5.5, v(0.05, 0.04, 0.05)),
    part(Bone::UpperArmF, v(0.015, 1.20, 0.255), 2.6, v(0.030, 0.022, 0.030)),
    part(Bone::ForeArmF, v(-0.05, 0.98, 0.40), 2.2, v(0.030, 0.022, 0.030)),
    part(Bone::UpperArmB, v(0.015, 1.20, -0.255), 2.6, v(0.030, 0.022, 0.030)),
    part(Bone::ForeArmB, v(-0.05, 0.98, -0.40), 2.2, v(0.030, 0.022, 0.030)),
    part(Bone::ThighF, v(0.0, 0.65, 0.16), 8.5, v(0.17, 0.06, 0.17)),
    part(Bone::ShinF, v(-0.02, 0.29, 0.24), 4.5, v(0.08, 0.03, 0.08)),
    part(Bone::ThighB, v(0.0, 0.65, -0.16), 8.5, v(0.17, 0.06, 0.17)),
    part(Bone::ShinB, v(-0.02, 0.29, -0.24), 4.5, v(0.08, 0.03, 0.08)),
];

const SKI_INERTIA: Vec3 = v(0.06, 0.62, 0.62);
/// The skier: the same bodies, the left ski instead of the board, the right one last.
const SKI_PARTS: [Part; N] = {
    let mut t = [const { part(Bone::SkiR, v(-0.05, 0.02, -0.27), 4.6, SKI_INERTIA) }; N];
    let mut i = 1;
    while i < 12 {
        t[i] = part(PARTS[i].bone, PARTS[i].com, PARTS[i].mass, PARTS[i].inertia);
        i += 1;
    }
    t[BOARD] = part(Bone::SkiL, v(-0.05, 0.02, 0.27), 4.6, SKI_INERTIA);
    t
};

enum Limit {
    /// A cone around the rest pose (a rotation vector) with a maximum angle.
    Cone { rest: Vec3, max: f32 },
    /// A hinge: the axis in bind axes, the angle limits and the rest angle.
    Hinge { axis: Vec3, lo: f32, hi: f32, rest: f32 },
}
struct Joint {
    a: usize,
    b: usize,
    at: Vec3,
    limit: Limit,
    /// Muscle tone: the share of the return to rest per second.
    tone: f32,
}
const fn joint(a: usize, b: usize, at: Vec3, limit: Limit, tone: f32) -> Joint {
    Joint { a, b, at, limit, tone }
}
const fn at(b: Bone) -> Vec3 {
    BIND[b as usize]
}
// The knee axis is +Z: a positive angle bends the shin back (the knee points to the toes, -X).
const JOINTS: [Joint; 11] = [
    joint(PELVIS, CHEST, v(0.04, 1.06, 0.0), Limit::Cone { rest: v(0.0, 0.0, 0.45), max: 0.75 }, 5.0),
    joint(CHEST, HEAD, v(0.028, 1.42, 0.0), Limit::Cone { rest: v(0.0, 0.0, 0.25), max: 0.65 }, 6.0),
    joint(CHEST, 4, at(Bone::UpperArmF), Limit::Cone { rest: v(-0.3, 0.0, -0.9), max: 1.35 }, 3.0),
    joint(4, 5, at(Bone::ForeArmF), Limit::Hinge { axis: v(-0.08, -0.53, -0.85), lo: -0.1, hi: 2.2, rest: 1.0 }, 3.0),
    joint(CHEST, 6, at(Bone::UpperArmB), Limit::Cone { rest: v(0.3, 0.0, -0.9), max: 1.35 }, 3.0),
    joint(6, 7, at(Bone::ForeArmB), Limit::Hinge { axis: v(0.08, 0.53, -0.85), lo: -0.1, hi: 2.2, rest: 1.0 }, 3.0),
    joint(PELVIS, 8, at(Bone::ThighF), Limit::Cone { rest: v(0.0, 0.0, -0.9), max: 0.95 }, 3.0),
    joint(8, 9, at(Bone::ShinF), Limit::Hinge { axis: v(0.31, 0.21, 0.93), lo: -0.5, hi: 1.75, rest: 0.6 }, 3.0),
    joint(PELVIS, 10, at(Bone::ThighB), Limit::Cone { rest: v(0.0, 0.0, -0.9), max: 0.95 }, 3.0),
    joint(10, 11, at(Bone::ShinB), Limit::Hinge { axis: v(-0.31, -0.21, 0.93), lo: -0.5, hi: 1.75, rest: 0.6 }, 3.0),
    joint(9, BOARD, at(Bone::FootF), Limit::Cone { rest: v(0.0, 0.0, -0.15), max: 0.42 }, 4.0),
];
/// The second leg closes the chain onto the board.
const LOOP: Joint = joint(11, BOARD, v(0.03, 0.115, -0.27), Limit::Cone { rest: v(0.0, 0.0, -0.15), max: 0.42 }, 4.0);

/// A ski boot holds harder than a soft one in the bindings of a board: the shin moves only forward
/// and back.
const BOOTS: [Joint; 2] = [
    joint(9, BOARD, at(Bone::FootF), Limit::Cone { rest: v(0.0, 0.0, 0.22), max: 0.30 }, 5.0),
    joint(11, OTHER, at(Bone::FootB), Limit::Cone { rest: v(0.0, 0.0, 0.22), max: 0.30 }, 5.0),
];
/// The knees are the same as the snowboarder's.
const KNEES: [Joint; 2] = [
    joint(8, 9, at(Bone::ShinF), Limit::Hinge { axis: v(0.31, 0.21, 0.93), lo: -0.5, hi: 1.75, rest: 0.6 }, 3.0),
    joint(10, 11, at(Bone::ShinB), Limit::Hinge { axis: v(-0.31, -0.21, 0.93), lo: -0.5, hi: 1.75, rest: 0.6 }, 3.0),
];
/// The hips keep the skis together: otherwise the legs would slide into the splits.
const HIPS: [Joint; 2] = [
    joint(PELVIS, 8, at(Bone::ThighF), Limit::Cone { rest: v(0.0, 0.0, -0.9), max: 0.62 }, 5.0),
    joint(PELVIS, 10, at(Bone::ThighB), Limit::Cone { rest: v(0.0, 0.0, -0.9), max: 0.62 }, 5.0),
];

/// Contact points: body, point in the bind pose, radius.
const TOUCH: [(usize, Vec3, f32); 15] = [
    (PELVIS, v(0.05, 0.86, 0.0), 0.16),
    (CHEST, v(0.05, 1.12, 0.0), 0.17),
    (CHEST, v(0.05, 1.30, 0.10), 0.13),
    (CHEST, v(0.05, 1.30, -0.10), 0.13),
    (CHEST, v(0.20, 1.16, 0.0), 0.14),
    (HEAD, v(0.02, 1.57, 0.0), 0.14),
    (5, v(-0.10, 0.88, 0.46), 0.05),
    (7, v(-0.10, 0.88, -0.46), 0.05),
    (4, v(0.0, 1.08, 0.33), 0.06),
    (6, v(0.0, 1.08, -0.33), 0.06),
    (9, v(-0.06, 0.46, 0.22), 0.08),
    (11, v(-0.06, 0.46, -0.22), 0.08),
    (BOARD, v(0.0, 0.03, 0.74), 0.03),
    (BOARD, v(0.0, 0.03, -0.74), 0.03),
    (BOARD, v(0.0, 0.02, 0.0), 0.05),
];
const SKI_TOUCH: [(usize, Vec3, f32); 18] = {
    let mut t = [TOUCH[0]; 18];
    let mut i = 0;
    while i < 12 {
        t[i] = TOUCH[i];
        i += 1;
    }
    t[12] = (BOARD, v(-0.86, 0.02, 0.27), 0.03);
    t[13] = (BOARD, v(0.72, 0.0, 0.27), 0.03);
    t[14] = (BOARD, v(-0.02, 0.02, 0.27), 0.05);
    t[15] = (OTHER, v(-0.86, 0.02, -0.27), 0.03);
    t[16] = (OTHER, v(0.72, 0.0, -0.27), 0.03);
    t[17] = (OTHER, v(-0.02, 0.02, -0.27), 0.05);
    t
};
/// How close the skis come together.
const APART: f32 = 0.12;

#[derive(Clone, Copy)]
struct Body {
    x: Vec3,
    q: Quat,
    v: Vec3,
    w: Vec3,
    x0: Vec3,
    q0: Quat,
}

#[derive(Clone)]
pub struct Ragdoll {
    parts: &'static [Part],
    b: [Body; N],
    /// Rotations for display: the solver's jolts are smoothed, otherwise the head and hands twitch.
    shown: [Quat; N],
    /// Hands and fingers: they relax from the pose the fall caught them in.
    loose: [Quat; 4],
    /// Knee directions: they turn around the leg axis at a finite speed.
    knee: [Vec3; 2],
    pub time: f32,
    pub impact: f32,
    /// The strongest hit against an obstacle since the last read, m/s.
    pub crash: f32,
}

impl Body {
    fn point(&self, p: &Part, bind: Vec3) -> Vec3 {
        self.x + self.q * (bind - p.com)
    }
    fn inv_inertia(&self, p: &Part, t: Vec3) -> Vec3 {
        self.q * ((self.q.inverse() * t) / p.inertia)
    }
    fn turn(&mut self, r: Vec3) {
        self.q = (Quat::from_scaled_axis(r.clamp_length_max(0.25)) * self.q).normalize();
    }
}

impl Ragdoll {
    /// Start from the current pose: the velocities of the bodies are taken from the last two
    /// animation steps.
    pub fn new(prev: &Skel, now: &Skel, dt: f32, vel: Vec3, hit: Vec3, ski: bool) -> Self {
        let parts: &'static [Part] = if ski { &SKI_PARTS } else { &PARTS };
        let b: [Body; N] = std::array::from_fn(|i| {
            let p = &parts[i.min(parts.len() - 1)];
            let q = now.q(p.bone);
            let (x, x0) = (now.point(p.bone, p.com), prev.point(p.bone, p.com));
            let w = shortest(q * prev.q(p.bone).inverse()).to_scaled_axis() / dt;
            // The hit comes from below and on the torso, the head and arms fly on: hence the
            // rotation.
            let share = match i {
                BOARD | OTHER | 9 | 11 => 1.35,
                PELVIS | 8 | 10 => 1.15,
                CHEST => 0.9,
                _ => 0.35,
            };
            let v = vel + ((x - x0) / dt - vel).clamp_length_max(3.0) + hit * (1.15 * share);
            Body { x, q, v, w: w.clamp_length_max(9.0), x0: x, q0: q }
        });
        let loose = LOOSE.map(|b| (now.q(PARENT[b as usize]).inverse() * now.q(b)).normalize());
        let knee = THIGHS.map(|(_, thigh, shin, foot)| now.p(shin) - now.p(thigh).lerp(now.p(foot), 0.5)).map(|k| norm_or(k, Vec3::X));
        Self { parts, shown: b.map(|b| b.q), loose, knee, b, time: 0.0, impact: 0.0, crash: 0.0 }
    }

    pub fn velocity(&self) -> Vec3 {
        let mut v = Vec3::ZERO;
        let mut m = 0.0;
        for (b, p) in self.b.iter().zip(self.parts) {
            v += b.v * p.mass;
            m += p.mass;
        }
        v / m
    }

    pub fn step(&mut self, world: &World, obstacles: &Hazards, dt: f32) {
        self.time += dt;
        for (b, p) in self.b.iter_mut().zip(self.parts) {
            b.x0 = b.x;
            b.q0 = b.q;
            b.v -= Vec3::Y * (G * dt);
            b.v *= 1.0 - 0.05 * dt;
            b.w *= 1.0 - 0.9 * dt;
            b.x += b.v * dt;
            let _ = p;
            b.turn(b.w * dt);
        }
        for _ in 0..2 {
            let (ski, base) = (self.ski(), &JOINTS);
            let own: [&[Joint]; 3] = if ski { [&base[..6], &HIPS, &BOOTS] } else { [base, std::slice::from_ref(&LOOP), &[]] };
            let knees: &[Joint] = if ski { &KNEES } else { &[] };
            for j in own.into_iter().chain([knees]).flatten() {
                self.solve_limit(j, dt);
                self.solve_point(j);
            }
            if ski {
                self.keep_apart();
            }
        }
        let mut hits = [(0usize, Vec3::ZERO, Vec3::ZERO, 0.0f32); SKI_TOUCH.len()];
        let mut count = 0;
        let touch: &[(usize, Vec3, f32)] = if self.ski() { &SKI_TOUCH } else { &TOUCH };
        for &(i, bind, r) in touch {
            let p = self.b[i].point(&self.parts[i], bind);
            let (s, n) = surface(world, p.x, p.z);
            let depth = r - (p - s).dot(n);
            if depth > 0.0 {
                let c = p - n * (r - depth * 0.5);
                // The snow gives way, but deeper than a palm it already holds hard.
                self.push(i, c, n * (depth * 0.6).max(depth - 0.04));
                hits[count] = (i, bind - self.parts[i].com, n, depth);
                count += 1;
            }
            if r > 0.12 {
                for (o, drive) in obstacles.around(p) {
                    if let Some((n, depth)) = contact(o, p, r) {
                        let into = (drive - self.b[i].v).dot(n);
                        self.crash = self.crash.max(into);
                        // The oncoming velocity is damped entirely, while what is stuck inside comes out slowly:
                        // otherwise the body shoots off.
                        self.push(i, p - n * r, n * depth.min(into.max(0.0) * 1.1 * dt + 0.012));
                    }
                }
            }
        }
        for b in &mut self.b {
            b.v = (b.x - b.x0) / dt;
            b.w = shortest(b.q * b.q0.inverse()).to_scaled_axis() / dt;
            b.w = b.w.clamp_length_max(16.0);
            b.v = b.v.clamp_length_max(45.0);
        }
        for (s, b) in self.shown.iter_mut().zip(&self.b) {
            *s = s.slerp(b.q, ease(46.0, dt));
        }
        for (i, leg) in THIGHS.into_iter().enumerate() {
            let (want, axis) = self.bend(leg);
            let now = ortho(self.knee[i], axis);
            let turn = axis.dot(now.cross(want)).atan2(now.dot(want));
            self.knee[i] = Quat::from_axis_angle(axis, (turn * ease(40.0, dt)).clamp(-22.0 * dt, 22.0 * dt)) * now;
        }
        for q in &mut self.loose {
            *q = q.slerp(Quat::IDENTITY, ease(5.0, dt));
        }
        // Friction against snow in velocities: loose snow kills the speed quickly, but the body
        // still rolls over.
        for &(i, arm, n, depth) in &hits[..count] {
            let b = &self.b[i];
            let r = b.q * arm - n * 0.05;
            let v = b.v + b.w.cross(r);
            let vn = v.dot(n);
            let vt = v - n * vn;
            let sp = vt.length();
            self.impact = self.impact.max(-vn);
            if sp < 1e-3 {
                continue;
            }
            // The weight is shared among the contact points; a part dug into the snow brakes
            // harder.
            let grip = 0.72 * MASS * G * dt / count as f32 * (0.7 + depth * 20.0).min(1.5);
            self.kick(i, r, -vt / sp, grip, sp * 0.45);
        }
    }

    /// An impulse `j` along `dir` at the point `r` from the body's centre, but no more than changes its
    /// velocity by `most`.
    fn kick(&mut self, i: usize, r: Vec3, dir: Vec3, j: f32, most: f32) {
        let parts = self.parts;
        let m = self.parts[i].mass;
        let b = &mut self.b[i];
        let rot = r.cross(dir);
        let k = 1.0 / m + rot.dot(b.inv_inertia(&parts[i], rot));
        let j = dir * j.min(most / k);
        b.v += j / m;
        b.w += b.inv_inertia(&parts[i], r.cross(j));
    }

    /// Moves the point `at` of a body by `d`, taking mass and inertia into account.
    fn push(&mut self, i: usize, at: Vec3, d: Vec3) {
        let parts = self.parts;
        let l = d.length();
        if l < 1e-7 {
            return;
        }
        let b = &mut self.b[i];
        let n = d / l;
        let r = at - b.x;
        let rot = r.cross(n);
        let w = 1.0 / self.parts[i].mass + rot.dot(b.inv_inertia(&parts[i], rot));
        let j = n * (l / w);
        b.x += j / self.parts[i].mass;
        let t = b.inv_inertia(&parts[i], r.cross(j));
        b.turn(t);
    }

    fn solve_point(&mut self, j: &Joint) {
        let parts = self.parts;
        let (a, b) = (self.b[j.a], self.b[j.b]);
        let (pa, pb) = (a.point(&self.parts[j.a], j.at), b.point(&self.parts[j.b], j.at));
        let d = pb - pa;
        let l = d.length();
        if l < 1e-6 {
            return;
        }
        let n = d / l;
        let (ra, rb) = (pa - a.x, pb - b.x);
        let (ta, tb) = (ra.cross(n), rb.cross(n));
        let wa = 1.0 / self.parts[j.a].mass + ta.dot(a.inv_inertia(&parts[j.a], ta));
        let wb = 1.0 / self.parts[j.b].mass + tb.dot(b.inv_inertia(&parts[j.b], tb));
        let imp = d / (wa + wb);
        let (da, db) = (a.inv_inertia(&parts[j.a], ra.cross(imp)), b.inv_inertia(&parts[j.b], rb.cross(-imp)));
        self.b[j.a].x += imp / self.parts[j.a].mass;
        self.b[j.a].turn(da);
        self.b[j.b].x -= imp / self.parts[j.b].mass;
        self.b[j.b].turn(db);
    }

    fn solve_limit(&mut self, j: &Joint, dt: f32) {
        let parts = self.parts;
        let (qa, qb) = (self.b[j.a].q, self.b[j.b].q);
        let rel = shortest(qa.inverse() * qb);
        let (goal, rest) = match j.limit {
            Limit::Cone { rest, max } => {
                let c = Quat::from_scaled_axis(rest);
                (c * limit_angle(c.inverse() * rel, max), c)
            }
            Limit::Hinge { axis, lo, hi, rest } => {
                let axis = axis.normalize();
                let ang = 2.0 * Vec3::new(rel.x, rel.y, rel.z).dot(axis).atan2(rel.w);
                (Quat::from_axis_angle(axis, ang.clamp(lo, hi)), Quat::from_axis_angle(axis, rest))
            }
        };
        let goal = goal.slerp(rest, ease(j.tone, dt));
        let e = qa * shortest(goal * rel.inverse()).to_scaled_axis();
        let l = e.length();
        if l < 1e-6 {
            return;
        }
        let n = e / l;
        let (ia, ib) = (n.dot(self.b[j.a].inv_inertia(&parts[j.a], n)), n.dot(self.b[j.b].inv_inertia(&parts[j.b], n)));
        // The limit is not hard: it is taken up over several steps, so the joint does not snap.
        let r = n * (l * 0.35 / (ia + ib));
        let (ta, tb) = (self.b[j.a].inv_inertia(&parts[j.a], -r), self.b[j.b].inv_inertia(&parts[j.b], r));
        self.b[j.a].turn(ta);
        self.b[j.b].turn(tb);
    }

    fn ski(&self) -> bool {
        self.parts.len() > OTHER
    }
    /// The skis do not pass through each other.
    fn keep_apart(&mut self) {
        let parts = self.parts;
        let line = |s: &Self, i: usize, z: f32| (s.b[i].point(&parts[i], v(-0.86, 0.0, z)), s.b[i].point(&parts[i], v(0.72, 0.0, z)));
        let ((a, b), (c, d)) = (line(self, BOARD, 0.27), line(self, OTHER, -0.27));
        let (p, q) = nearest(a, b, c, d);
        // The left one stays on the left.
        let left = self.b[PELVIS].q * Vec3::Z;
        let e = p - q;
        let deep = APART - e.dot(left);
        if deep > 0.0 && e.length() < 3.0 * APART {
            let n = left * (deep * 0.2).min(0.01);
            self.push(BOARD, p, n);
            self.push(OTHER, q, -n);
        }
    }

    /// The pose of the tumble in the common parameters of the skeleton.
    pub fn rig(&self) -> Rig {
        let q = |i: usize| self.shown[i];
        let mut local = [Quat::IDENTITY; BONES];
        let mut set = |b: Bone, r: Quat| local[b as usize] = r;
        set(Bone::Pelvis, q(PELVIS));
        let half = Quat::IDENTITY.slerp(shortest(q(PELVIS).inverse() * q(CHEST)), 0.5);
        set(Bone::Spine, half);
        set(Bone::Chest, half);
        let turn = shortest(q(CHEST).inverse() * q(HEAD));
        let neck = Quat::IDENTITY.slerp(turn, 0.38);
        set(Bone::Neck, neck);
        set(Bone::Head, neck.inverse() * turn);
        set(Bone::UpperArmF, q(CHEST).inverse() * q(4));
        set(Bone::ForeArmF, q(4).inverse() * q(5));
        set(Bone::UpperArmB, q(CHEST).inverse() * q(6));
        set(Bone::ForeArmB, q(6).inverse() * q(7));
        for (b, q) in LOOSE.into_iter().zip(self.loose) {
            set(b, q);
        }
        if self.ski() {
            // The skier's "board" is the point between the skis, its nose along them.
            let ski = |i: usize| (self.b[i].x + q(i) * (at(self.parts[i].bone) - self.parts[i].com), q(i));
            let skis = [ski(BOARD), ski(OTHER)];
            let fwd = norm_or(skis[0].1 * -Vec3::X + skis[1].1 * -Vec3::X, skis[0].1 * -Vec3::X);
            let up = norm_or(skis[0].1 * Vec3::Y + skis[1].1 * Vec3::Y, skis[0].1 * Vec3::Y);
            return Rig { board_p: (skis[0].0 + skis[1].0) * 0.5, board_q: frame(ortho(up, fwd), fwd), pelvis: self.b[PELVIS].x + q(PELVIS) * (at(Bone::Pelvis) - self.parts[PELVIS].com), local, knee: self.knee, skis: Some(skis) };
        }
        Rig { board_p: self.b[BOARD].x - q(BOARD) * self.parts[BOARD].com, board_q: q(BOARD), pelvis: self.b[PELVIS].x + q(PELVIS) * (at(Bone::Pelvis) - self.parts[PELVIS].com), local, knee: self.knee, skis: None }
    }

    /// Where the physics points the knee, and the leg axis (hip -> ankle).
    fn bend(&self, (i, thigh, shin, foot): (usize, Bone, Bone, Bone)) -> (Vec3, Vec3) {
        let t = &self.b[i];
        let hip = t.point(&self.parts[i], at(thigh));
        let on = if self.ski() && foot == Bone::FootB { OTHER } else { BOARD };
        let ankle = self.b[on].x + self.shown[on] * (at(foot) - self.parts[on].com);
        let knee = t.point(&self.parts[i], at(shin));
        let axis = norm_or(ankle - hip, -Vec3::Y);
        // An almost straight leg loses its bending plane: the direction of the board's toe edge is
        // mixed in.
        let side = ortho(knee - hip, axis) * (knee - hip).cross(ankle - hip).length().min(0.05) * 20.0;
        (ortho(side + self.b[on].q * -Vec3::X * 0.35, axis), axis)
    }
}
