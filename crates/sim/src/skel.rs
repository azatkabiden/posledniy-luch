//! Скелет: прямая кинематика от таза, аналитическая IK ног к доске, смешивание поз.
use crate::math::*;
use core3d::glam::{Mat4, Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone, PARENT, RiderPose, SKIS};

/// Готовые мировые положения и повороты костей.
#[derive(Clone, Copy)]
pub struct Skel {
    pub pos: [Vec3; BONES],
    pub rot: [Quat; BONES],
}
impl Skel {
    pub fn p(&self, b: Bone) -> Vec3 {
        self.pos[b as usize]
    }
    pub fn q(&self, b: Bone) -> Quat {
        self.rot[b as usize]
    }
    /// Точка bind-позы, закреплённая на кости.
    pub fn point(&self, b: Bone, bind: Vec3) -> Vec3 {
        self.p(b) + self.q(b) * (bind - BIND[b as usize])
    }
    pub fn place(&mut self, b: Bone) {
        let par = PARENT[b as usize];
        self.pos[b as usize] = self.point(par, BIND[b as usize]);
    }
    /// Кадр между двумя шагами физики.
    pub fn pose(&self, next: &Skel, t: f32) -> RiderPose {
        RiderPose {
            bones: std::array::from_fn(|i| {
                Mat4::from_rotation_translation(self.rot[i].slerp(next.rot[i], t), self.pos[i].lerp(next.pos[i], t))
            }),
        }
    }
}

/// Поза в параметрах: их можно смешивать, длины костей при этом сохраняются.
#[derive(Clone, Copy)]
pub struct Rig {
    pub board_p: Vec3,
    pub board_q: Quat,
    pub pelvis: Vec3,
    /// Повороты относительно родителя (у таза мировой). Ноги считаются IK.
    pub local: [Quat; BONES],
    /// Куда смотрит колено, мировые направления: передняя, задняя.
    pub knee: [Vec3; 2],
    /// Две лыжи: положение и поворот левой и правой. Тогда доска это точка между ними.
    pub skis: Option<[(Vec3, Quat); 2]>,
}

const fn l(a: Bone) -> usize {
    a as usize
}
pub fn bind_vec(a: Bone, b: Bone) -> Vec3 {
    BIND[l(b)] - BIND[l(a)]
}

/// Положение среднего сустава двухзвенной цепи. Возвращает (сустав, достижимая цель).
pub fn two_bone(root: Vec3, target: Vec3, a: f32, b: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = target - root;
    let len = d.length().clamp((a - b).abs() + 0.02, (a + b) * 0.9985);
    let dir = norm_or(d, -Vec3::Y);
    let x = (a * a - b * b + len * len) / (2.0 * len);
    let y = (a * a - x * x).max(0.0).sqrt();
    (root + dir * x + ortho(pole, dir) * y, root + dir * len)
}

/// Повороты двух костей по трём точкам сустава; `pole` задаёт плоскость сгиба.
fn chain_rot(bind: [Vec3; 3], now: [Vec3; 3], pole: Vec3) -> (Quat, Quat) {
    let axis = |p: &[Vec3; 3], pole: Vec3| (p[2] - p[0]).cross(pole);
    let bind_pole = {
        let d = (bind[2] - bind[0]).normalize();
        let e = bind[1] - bind[0];
        e - d * e.dot(d)
    };
    let (a0, a1) = (axis(&bind, bind_pole), axis(&now, pole));
    let rot = |u: Vec3, v: Vec3| {
        Quat::from_mat3(&(basis(v.normalize(), a1) * basis(u.normalize(), a0).transpose())).normalize()
    };
    (rot(bind[1] - bind[0], now[1] - now[0]), rot(bind[2] - bind[1], now[2] - now[1]))
}

pub struct Arm {
    pub shoulder: Bone,
    pub upper: Bone,
    pub fore: Bone,
    pub hand: Bone,
    pub fingers: Bone,
}
pub const ARMS: [Arm; 2] = [
    Arm { shoulder: Bone::ShoulderF, upper: Bone::UpperArmF, fore: Bone::ForeArmF, hand: Bone::HandF, fingers: Bone::FingersF },
    Arm { shoulder: Bone::ShoulderB, upper: Bone::UpperArmB, fore: Bone::ForeArmB, hand: Bone::HandB, fingers: Bone::FingersB },
];
pub const LEGS: [(Bone, Bone, Bone); 2] = [(Bone::ThighF, Bone::ShinF, Bone::FootF), (Bone::ThighB, Bone::ShinB, Bone::FootB)];

/// IK руки: мировые повороты плеча и предплечья к точке `target`.
pub fn arm_ik(arm: &Arm, root: Vec3, target: Vec3, pole: Vec3) -> (Quat, Quat) {
    let (b, c, d) = (BIND[l(arm.upper)], BIND[l(arm.fore)], BIND[l(arm.hand)]);
    let (elbow, end) = two_bone(root, target, (c - b).length(), (d - c).length(), pole);
    chain_rot([b, c, d], [root, elbow, end], pole)
}

impl Rig {
    /// Передвинуть доску или лыжи.
    pub fn shift(&mut self, d: Vec3) {
        self.board_p += d;
        self.skis.iter_mut().flatten().for_each(|s| s.0 += d);
    }
    /// Голеностоп ноги `i`: на доске или на своей лыже.
    pub fn ankle(&self, i: usize) -> Vec3 {
        let foot = LEGS[i].2;
        match &self.skis {
            Some(s) => s[i].0 + s[i].1 * bind_vec(SKIS[i].0, foot),
            None => self.board_p + self.board_q * BIND[l(foot)],
        }
    }
    /// Куда «наружу» от передней (левой) ноги.
    pub fn aside(&self) -> Vec3 {
        self.skis.as_ref().map_or(self.board_q, |s| s[0].1) * Vec3::Z
    }
    pub fn assemble(&self) -> Skel {
        let mut s = Skel { pos: BIND, rot: [Quat::IDENTITY; BONES] };
        s.pos[l(Bone::Board)] = self.board_p;
        s.rot[l(Bone::Board)] = self.board_q;
        s.pos[l(Bone::Pelvis)] = self.fitted();
        s.rot[l(Bone::Pelvis)] = self.local[l(Bone::Pelvis)];
        for &b in Bone::ALL {
            let i = l(b);
            if PARENT[i] == b {
                continue;
            }
            let par = PARENT[i];
            s.place(b);
            s.rot[i] = (s.rot[l(par)] * self.local[i]).normalize();
        }
        for (i, &(thigh, shin, foot)) in LEGS.iter().enumerate() {
            s.rot[l(foot)] = self.board_q;
            if let Some(skis) = &self.skis {
                let (ski, tip, tail) = SKIS[i];
                (s.pos[l(ski)], s.rot[l(ski)]) = skis[i];
                for b in [tip, tail, foot] {
                    s.pos[l(b)] = s.point(ski, BIND[l(b)]);
                    s.rot[l(b)] = skis[i].1;
                }
            }
            let (b, c, d) = (BIND[l(thigh)], BIND[l(shin)], BIND[l(foot)]);
            let hip = s.p(thigh);
            let (knee, end) = two_bone(hip, s.p(foot), (c - b).length(), (d - c).length(), self.knee[i]);
            let (qt, qs) = chain_rot([b, c, d], [hip, knee, end], self.knee[i]);
            s.rot[l(thigh)] = qt;
            s.rot[l(shin)] = qs;
            s.pos[l(shin)] = knee;
        }
        s
    }

    /// Подтянуть таз, если ноги не достают до креплений: стопы важнее, они не отрываются от доски.
    pub fn fitted(&self) -> Vec3 {
        let q = self.local[l(Bone::Pelvis)];
        let mut p = self.pelvis;
        let shift = |p: Vec3, cap: &dyn Fn(f32, f32) -> f32| -> [Vec3; 2] {
            std::array::from_fn(|i| {
                let (thigh, shin, foot) = LEGS[i];
                let hip = p + q * bind_vec(Bone::Pelvis, thigh);
                let d = self.ankle(i) - hip;
                let len = d.length().max(1e-4);
                let full = bind_vec(thigh, shin).length() + bind_vec(shin, foot).length();
                d * ((len - cap(len, full)) / len)
            })
        };
        // Сначала мягко, чтобы у предела колено не дёргалось, потом наверняка.
        let [a, b] = shift(p, &|len, full| soft_cap(len, full * 0.88, full * 0.97));
        p += a + b;
        for _ in 0..3 {
            let [a, b] = shift(p, &|len, full| len.min(full * 0.985));
            p += if a.length_squared() > b.length_squared() { a } else { b };
        }
        p
    }

    /// Смесь с позой `o`. `seen` помнит, с какой стороны шёл поворот каждой кости: пока цель движется,
    /// кратчайший путь может смениться на противоположный, и сустав прыгнул бы.
    pub fn blend(&self, o: &Rig, t: f32, seen: &mut [Quat; BONES]) -> Rig {
        let mut turn = |i: usize, a: Quat, b: Quat| {
            let b = if b.dot(seen[i]) < 0.0 { -b } else { b };
            seen[i] = b;
            arc(a, b, t)
        };
        Rig {
            board_p: self.board_p.lerp(o.board_p, t),
            board_q: turn(l(Bone::Board), self.board_q, o.board_q),
            pelvis: self.pelvis.lerp(o.pelvis, t),
            local: std::array::from_fn(|i| if i == l(Bone::Board) { self.local[i] } else { turn(i, self.local[i], o.local[i]) }),
            knee: std::array::from_fn(|i| {
                let (a, b) = (self.knee[i], o.knee[i]);
                if o.skis.is_none() {
                    return norm_or(a.lerp(b, t), b);
                }
                // После кувырка колено может смотреть почти назад: идёт по дуге, а не сквозь ноль.
                let (a, b) = (norm_or(a, b), norm_or(b, a));
                Quat::from_axis_angle(norm_or(a.cross(b), a.any_orthonormal_vector()), a.dot(b).clamp(-1.0, 1.0).acos() * t) * a
            }),
            skis: match (&self.skis, &o.skis) {
                (Some(a), Some(b)) => {
                    let mut s: [(Vec3, Quat); 2] = std::array::from_fn(|i| (a[i].0.lerp(b[i].0, t), turn(l(SKIS[i].0), a[i].1, b[i].1)));
                    // Из кувырка лыжи приходят в любом порядке: на полпути они не должны пройти друг сквозь друга.
                    let along = norm_or(s[0].1 * Vec3::X + s[1].1 * Vec3::X, Vec3::X);
                    let gap = (s[0].0 - s[1].0).reject_from_normalized(along);
                    let push = gap.normalize_or(s[0].1 * Vec3::Z) * ((gap.length().clamp(0.17, lerp(1.6, 0.7, t)) - gap.length()) * 0.5);
                    s[0].0 += push;
                    s[1].0 -= push;
                    Some(s)
                }
                _ => o.skis,
            },
        }
    }
    /// Начальные стороны поворотов для `blend`.
    pub fn sides(&self) -> [Quat; BONES] {
        let mut s = self.local;
        s[l(Bone::Board)] = self.board_q;
        for (ski, bones) in self.skis.iter().flatten().zip(SKIS) {
            s[l(bones.0)] = ski.1;
        }
        s
    }
}

/// Поворот от `a` к `b` по дуге как есть, без выбора кратчайшей.
fn arc(a: Quat, b: Quat, t: f32) -> Quat {
    let angle = a.dot(b).clamp(-1.0, 1.0).acos();
    let s = angle.sin();
    if s < 1e-3 { a.lerp(b, t) } else { (a * ((angle * (1.0 - t)).sin() / s) + b * ((angle * t).sin() / s)).normalize() }
}
