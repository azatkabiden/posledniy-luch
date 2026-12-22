//! Скелет: прямая кинематика от таза, аналитическая IK ног к доске, смешивание поз.
use crate::math::*;
use core3d::glam::{Mat4, Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone, PARENT, RiderPose};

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
        let shift = |p: Vec3, cap: &dyn Fn(f32, f32) -> f32| {
            LEGS.map(|(thigh, shin, foot)| {
                let hip = p + q * bind_vec(Bone::Pelvis, thigh);
                let d = self.board_p + self.board_q * BIND[l(foot)] - hip;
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

    pub fn blend(&self, o: &Rig, t: f32) -> Rig {
        Rig {
            board_p: self.board_p.lerp(o.board_p, t),
            board_q: self.board_q.slerp(o.board_q, t),
            pelvis: self.pelvis.lerp(o.pelvis, t),
            local: std::array::from_fn(|i| self.local[i].slerp(o.local[i], t)),
            knee: std::array::from_fn(|i| norm_or(self.knee[i].lerp(o.knee[i], t), o.knee[i])),
        }
    }
}
