//! Кувырок: 12 твёрдых тел с шарнирами и пределами суставов. Решатель позиционный (XPBD):
//! один проход на шаг 240 Гц, этого хватает, потому что шаг мал.
use crate::math::*;
use crate::obstacles::{Obstacles, contact};
use crate::ride::{G, MASS, surface};
use crate::skel::{Rig, Skel};
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone};
use core3d::scene::World;

const N: usize = 12;
const BOARD: usize = 0;
const PELVIS: usize = 1;
const CHEST: usize = 2;
const HEAD: usize = 3;

struct Part {
    bone: Bone,
    com: Vec3,
    mass: f32,
    /// Главные моменты инерции в осях bind-позы.
    inertia: Vec3,
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const fn part(bone: Bone, com: Vec3, mass: f32, inertia: Vec3) -> Part {
    Part { bone, com, mass, inertia }
}
// Инерция конечностей завышена раза в полтора: рывки мягче, а на глаз движение то же.
const PARTS: [Part; N] = [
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

enum Limit {
    /// Конус вокруг позы покоя (вектор поворота) с максимальным углом.
    Cone { rest: Vec3, max: f32 },
    /// Петля: ось в bind-осях, пределы угла и угол покоя.
    Hinge { axis: Vec3, lo: f32, hi: f32, rest: f32 },
}
struct Joint {
    a: usize,
    b: usize,
    at: Vec3,
    limit: Limit,
    /// Мышечный тонус: доля возврата к покою за секунду.
    tone: f32,
}
const fn joint(a: usize, b: usize, at: Vec3, limit: Limit, tone: f32) -> Joint {
    Joint { a, b, at, limit, tone }
}
const fn at(b: Bone) -> Vec3 {
    BIND[b as usize]
}
// Ось колена +Z: положительный угол сгибает голень назад (колено смотрит к носкам, -X).
const JOINTS: [Joint; N - 1] = [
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
/// Вторая нога замыкает цепь на доску.
const LOOP: Joint = joint(11, BOARD, v(0.03, 0.115, -0.27), Limit::Cone { rest: v(0.0, 0.0, -0.15), max: 0.42 }, 4.0);

/// Точки касания: тело, точка в bind-позе, радиус.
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
    b: [Body; N],
    /// Повороты для показа: удары решателя сглажены, иначе голова и кисти щёлкают.
    shown: [Quat; N],
    pub time: f32,
    pub impact: f32,
}

impl Body {
    fn point(&self, i: usize, bind: Vec3) -> Vec3 {
        self.x + self.q * (bind - PARTS[i].com)
    }
    fn inv_inertia(&self, i: usize, t: Vec3) -> Vec3 {
        self.q * ((self.q.inverse() * t) / PARTS[i].inertia)
    }
    fn turn(&mut self, r: Vec3) {
        self.q = (Quat::from_scaled_axis(r.clamp_length_max(0.25)) * self.q).normalize();
    }
}

impl Ragdoll {
    /// Старт из текущей позы: скорости тел берутся из двух последних шагов анимации.
    pub fn new(prev: &Skel, now: &Skel, dt: f32, vel: Vec3, hit: Vec3) -> Self {
        let b: [Body; N] = std::array::from_fn(|i| {
            let p = &PARTS[i];
            let q = now.q(p.bone);
            let (x, x0) = (now.point(p.bone, p.com), prev.point(p.bone, p.com));
            let w = shortest(q * prev.q(p.bone).inverse()).to_scaled_axis() / dt;
            // Удар приходит снизу и по корпусу, голова и руки продолжают лететь: отсюда вращение.
            let share = match i {
                BOARD | 9 | 11 => 1.35,
                PELVIS | 8 | 10 => 1.15,
                CHEST => 0.9,
                _ => 0.35,
            };
            let v = vel + ((x - x0) / dt - vel).clamp_length_max(3.0) + hit * (1.15 * share);
            Body { x, q, v, w: w.clamp_length_max(9.0), x0: x, q0: q }
        });
        Self { shown: b.map(|b| b.q), b, time: 0.0, impact: 0.0 }
    }

    pub fn velocity(&self) -> Vec3 {
        let mut v = Vec3::ZERO;
        let mut m = 0.0;
        for (b, p) in self.b.iter().zip(&PARTS) {
            v += b.v * p.mass;
            m += p.mass;
        }
        v / m
    }

    pub fn step(&mut self, world: &World, obstacles: &Obstacles, dt: f32) {
        self.time += dt;
        for (b, p) in self.b.iter_mut().zip(&PARTS) {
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
            for j in JOINTS.iter().chain([&LOOP]) {
                self.solve_limit(j, dt);
                self.solve_point(j);
            }
        }
        let mut hits = [(0usize, Vec3::ZERO, Vec3::ZERO, 0.0f32); TOUCH.len()];
        let mut count = 0;
        for &(i, bind, r) in &TOUCH {
            let p = self.b[i].point(i, bind);
            let (s, n) = surface(world, p.x, p.z);
            let depth = r - (p - s).dot(n);
            if depth > 0.0 {
                let c = p - n * (r - depth * 0.5);
                self.push(i, c, n * (depth * 0.6));
                hits[count] = (i, bind - PARTS[i].com, n, depth);
                count += 1;
            }
            if r > 0.12 {
                for o in obstacles.near(p) {
                    if let Some((n, depth)) = contact(o, p, r) {
                        self.push(i, p - n * r, n * depth);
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
            *s = s.slerp(b.q, ease(38.0, dt));
        }
        // Трение о снег в скоростях: рыхлый снег быстро гасит ход, но тело ещё перекатывается.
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
            // Вес делится между точками касания; зарывшаяся часть тормозит сильнее.
            let grip = 0.72 * MASS * G * dt / count as f32 * (0.7 + depth * 20.0).min(1.5);
            self.kick(i, r, -vt / sp, grip, sp * 0.45);
        }
    }

    /// Импульс `j` вдоль `dir` в точке `r` от центра тела, но не больше, чем меняет её скорость на `most`.
    fn kick(&mut self, i: usize, r: Vec3, dir: Vec3, j: f32, most: f32) {
        let m = PARTS[i].mass;
        let b = &mut self.b[i];
        let rot = r.cross(dir);
        let k = 1.0 / m + rot.dot(b.inv_inertia(i, rot));
        let j = dir * j.min(most / k);
        b.v += j / m;
        b.w += b.inv_inertia(i, r.cross(j));
    }

    /// Сдвинуть точку `at` тела на `d` с учётом массы и инерции.
    fn push(&mut self, i: usize, at: Vec3, d: Vec3) {
        let l = d.length();
        if l < 1e-7 {
            return;
        }
        let b = &mut self.b[i];
        let n = d / l;
        let r = at - b.x;
        let rot = r.cross(n);
        let w = 1.0 / PARTS[i].mass + rot.dot(b.inv_inertia(i, rot));
        let j = n * (l / w);
        b.x += j / PARTS[i].mass;
        let t = b.inv_inertia(i, r.cross(j));
        b.turn(t);
    }

    fn solve_point(&mut self, j: &Joint) {
        let (a, b) = (self.b[j.a], self.b[j.b]);
        let (pa, pb) = (a.point(j.a, j.at), b.point(j.b, j.at));
        let d = pb - pa;
        let l = d.length();
        if l < 1e-6 {
            return;
        }
        let n = d / l;
        let (ra, rb) = (pa - a.x, pb - b.x);
        let (ta, tb) = (ra.cross(n), rb.cross(n));
        let wa = 1.0 / PARTS[j.a].mass + ta.dot(a.inv_inertia(j.a, ta));
        let wb = 1.0 / PARTS[j.b].mass + tb.dot(b.inv_inertia(j.b, tb));
        let imp = d / (wa + wb);
        let (da, db) = (a.inv_inertia(j.a, ra.cross(imp)), b.inv_inertia(j.b, rb.cross(-imp)));
        self.b[j.a].x += imp / PARTS[j.a].mass;
        self.b[j.a].turn(da);
        self.b[j.b].x -= imp / PARTS[j.b].mass;
        self.b[j.b].turn(db);
    }

    fn solve_limit(&mut self, j: &Joint, dt: f32) {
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
        let (ia, ib) = (n.dot(self.b[j.a].inv_inertia(j.a, n)), n.dot(self.b[j.b].inv_inertia(j.b, n)));
        // Предел не жёсткий: выбирается за несколько шагов, поэтому сустав не щёлкает.
        let r = n * (l * 0.35 / (ia + ib));
        let (ta, tb) = (self.b[j.a].inv_inertia(j.a, -r), self.b[j.b].inv_inertia(j.b, r));
        self.b[j.a].turn(ta);
        self.b[j.b].turn(tb);
    }

    /// Поза кувырка в общих параметрах скелета.
    pub fn rig(&self, hands: &[Quat; 2]) -> Rig {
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
        set(Bone::HandF, hands[0]);
        set(Bone::HandB, hands[1]);
        let knee = [(8, Bone::ThighF, Bone::ShinF, Bone::FootF), (10, Bone::ThighB, Bone::ShinB, Bone::FootB)].map(|(i, thigh, shin, foot)| {
            let t = &self.b[i];
            let hip = t.point(i, at(thigh));
            let ankle = self.b[BOARD].x + q(BOARD) * (at(foot) - PARTS[BOARD].com);
            let knee = t.point(i, at(shin));
            // Почти прямая нога теряет плоскость сгиба: подмешиваем направление носков доски.
            let side = ortho(knee - hip, norm_or(ankle - hip, Vec3::Y)) * (knee - hip).cross(ankle - hip).length().min(0.05) * 20.0;
            norm_or(side + self.b[BOARD].q * -Vec3::X * 0.35, Vec3::X)
        });
        Rig { board_p: self.b[BOARD].x - q(BOARD) * PARTS[BOARD].com, board_q: q(BOARD), pelvis: self.b[PELVIS].x + q(PELVIS) * (at(Bone::Pelvis) - PARTS[PELVIS].com), local, knee }
    }
}
