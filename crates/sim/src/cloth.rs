//! Вторичное движение: шарф, помпон, фонарик, рюкзак, полы куртки, прогиб доски.
use crate::math::*;
use crate::ride::G;
use crate::skel::Skel;
use core3d::glam::{Mat3, Quat, Vec3};
use core3d::rig::{BIND, Bone};
use core3d::scene::World;

const LINKS: usize = 7;
const SCARF: [Bone; LINKS] = [Bone::Scarf0, Bone::Scarf1, Bone::Scarf2, Bone::Scarf3, Bone::Scarf4, Bone::Scarf5, Bone::Scarf6];

/// Груз на пружине, который отстаёт от ускорений точки крепления.
#[derive(Clone, Copy, Default)]
struct Lag {
    at: Vec3,
    v: Vec3,
    off: S3,
}
impl Lag {
    fn new(at: Vec3) -> Self {
        Self { at, v: Vec3::ZERO, off: S3::default() }
    }
    fn accel(&mut self, at: Vec3, dt: f32) -> Vec3 {
        let v = (at - self.at) / dt;
        let a = (v - self.v) / dt;
        self.at = at;
        self.v = v;
        a.clamp_length_max(120.0)
    }
    fn step(&mut self, at: Vec3, omega: f32, zeta: f32, dt: f32) -> Vec3 {
        let a = self.accel(at, dt);
        self.off.v -= a * dt;
        self.off.step(Vec3::ZERO, omega, zeta, dt)
    }
}

#[derive(Clone)]
pub struct Cloth {
    time: f32,
    p: [Vec3; LINKS + 1],
    v: [Vec3; LINKS + 1],
    /// Ось ширины ленты: переносится во времени, поэтому лента не перекручивается скачком.
    wide: [Vec3; LINKS],
    /// Сглаженные направления звеньев: касания тела не дёргают ленту.
    dir: [Vec3; LINKS],
    pom: Lag,
    pack: Lag,
    hood: Lag,
    lamp: Lag,
    lamp_dir: Vec3,
    lamp_v: Vec3,
    hem: S1,
}

fn link(i: usize) -> Vec3 {
    let i = i.min(LINKS - 2);
    BIND[SCARF[i + 1] as usize] - BIND[SCARF[i] as usize]
}

impl Cloth {
    pub fn new(s: &Skel) -> Self {
        let root = s.point(Bone::Neck, BIND[Bone::Scarf0 as usize]);
        let mut p = [root; LINKS + 1];
        for i in 0..LINKS {
            p[i + 1] = p[i] + s.q(Bone::Neck) * link(i);
        }
        Self {
            time: 0.0,
            p,
            v: [Vec3::ZERO; LINKS + 1],
            wide: [Vec3::Y; LINKS],
            dir: std::array::from_fn(|i| s.q(Bone::Neck) * link(i).normalize()),
            pom: Lag::new(s.p(Bone::Pom)),
            pack: Lag::new(s.p(Bone::Pack)),
            hood: Lag::new(s.p(Bone::HoodTip)),
            lamp: Lag::new(s.p(Bone::Lantern)),
            lamp_dir: -Vec3::Y,
            lamp_v: Vec3::ZERO,
            hem: S1::default(),
        }
    }

    pub fn step(&mut self, world: &World, s: &mut Skel, bend: f32, vel: Vec3, wind: Vec3, dt: f32) {
        self.time += dt;
        let t = self.time;
        let dot = |a: Quat, b: Vec3| a * b;

        // Концы доски.
        let qb = s.q(Bone::Board);
        s.rot[Bone::BoardNose as usize] = qb * Quat::from_rotation_x(-bend);
        s.rot[Bone::BoardTail as usize] = qb * Quat::from_rotation_x(bend);

        // Рюкзак чуть запаздывает за грудью, помпон болтается, капюшон покачивается.
        let qc = s.q(Bone::Chest);
        let off = qc.inverse() * self.pack.step(s.p(Bone::Pack), 19.0, 0.35, dt);
        s.rot[Bone::Pack as usize] = qc * Quat::from_rotation_z(tilt(-off.y * 1.6, 0.09)) * Quat::from_rotation_y(tilt(off.z * 1.6, 0.09));
        s.place(Bone::Lantern);
        let qh = s.q(Bone::Head);
        let off = qh.inverse() * self.pom.step(s.p(Bone::Pom), 24.0, 0.16, dt);
        s.rot[Bone::Pom as usize] = qh * Quat::from_rotation_z(tilt(-off.x * 9.0, 0.5)) * Quat::from_rotation_x(tilt(off.z * 9.0, 0.5));
        let air = wind - vel;
        let off = qc.inverse() * self.hood.step(s.p(Bone::HoodTip), 20.0, 0.3, dt);
        let gust = smooth(air.length() / 18.0) * 0.06 * wobble(t * 17.0, 3.0);
        s.rot[Bone::HoodTip as usize] = qc * Quat::from_rotation_z(tilt(-off.y * 3.0, 0.2) + gust);

        // Полы куртки отдувает встречным воздухом.
        let qp = s.q(Bone::Pelvis);
        let blow = (qp.inverse() * air).x.clamp(-10.0, 20.0) * 0.018 + 0.05;
        let flap = smooth(air.length() / 16.0) * 0.10 * wobble(t * 21.0, 7.0);
        let hem = self.hem.step(blow + flap, 16.0, 0.4, dt).clamp(-0.12, 0.5);
        s.rot[Bone::BackHem as usize] = qp * Quat::from_rotation_z(hem);

        // Фонарик: маятник длиной ~12 см под точкой подвеса.
        let a = self.lamp.accel(s.p(Bone::Lantern), dt);
        let pull = -Vec3::Y * G - a + air * 0.2;
        self.lamp_v += (pull / 0.12 - self.lamp_v * 2.6) * dt;
        self.lamp_v = self.lamp_v.clamp_length_max(14.0);
        self.lamp_dir = (self.lamp_dir + self.lamp_v * dt).normalize();
        // Не даём фонарю пройти сквозь рюкзак и встать вверх дном.
        let qk = s.q(Bone::Pack);
        let mut d = qk.inverse() * self.lamp_dir;
        let ok = Vec3::new(d.x.max(-0.05), d.y.min(-0.35), d.z).normalize();
        d += (ok - d) * ease(60.0, dt);
        self.lamp_dir = (qk * d).normalize();
        self.lamp_v -= self.lamp_dir * self.lamp_v.dot(self.lamp_dir);
        s.rot[Bone::Lantern as usize] = (Quat::from_rotation_arc(dot(qk, -Vec3::Y), self.lamp_dir) * qk).normalize();

        self.scarf(world, s, vel, wind, dt);
    }

    fn scarf(&mut self, world: &World, s: &mut Skel, vel: Vec3, wind: Vec3, dt: f32) {
        let t = self.time;
        let qn = s.q(Bone::Neck);
        let root = s.point(Bone::Neck, BIND[Bone::Scarf0 as usize]);
        let old = self.p;
        self.p[0] = root;
        let gust = Vec3::new(wobble(t * 9.0, 1.0), wobble(t * 11.0, 2.0), wobble(t * 7.0, 3.0));
        let flow = wind + gust * (0.35 + 0.07 * vel.length());
        // Лента полощется поперёк своей плоскости: волна бежит от узла к концу.
        let side = norm_or(vel.cross(Vec3::Y), Vec3::X);
        for i in 1..=LINKS {
            // За спиной воздух увлечён телом: ближние звенья чувствуют поток слабее.
            let open = lerp(0.45, 0.9, i as f32 / LINKS as f32);
            let k = i as f32;
            let wave = (side * (t * 12.0 - k * 1.05).sin() + Vec3::Y * (0.85 * (t * 8.6 - k * 0.8).sin())) * (0.08 + 0.058 * k) * vel.length();
            let rel = vel * (1.0 - open) + flow * open + wave - self.v[i];
            // На слабом ветру шарф висит, на ходу вытягивается: сопротивление растёт со скоростью.
            let drag = rel * (1.6 + 0.6 * rel.length()).min(10.0);
            self.v[i] += (drag - Vec3::Y * G) * dt;
            self.p[i] += self.v[i] * dt;
        }
        // Из узла на шее шарф выходит назад, а не вбок сквозь плечо.
        self.p[1] = self.p[1].lerp(root + qn * link(0), ease(14.0, dt));
        let mid = |a: Bone, b: Bone, k: f32| s.p(a).lerp(s.p(b), k);
        let balls = [
            (s.p(Bone::Head) + s.q(Bone::Head) * Vec3::Y * 0.08, 0.155),
            (mid(Bone::Chest, Bone::Neck, 0.72), 0.16),
            (mid(Bone::Chest, Bone::Neck, 0.15), 0.185),
            (s.p(Bone::Pelvis), 0.19),
            (s.point(Bone::Pack, Vec3::new(0.19, 1.14, 0.0)), 0.17),
            (s.p(Bone::UpperArmF), 0.09),
            (s.p(Bone::UpperArmB), 0.09),
        ];
        for _ in 0..3 {
            for i in 0..LINKS {
                let d = self.p[i + 1] - self.p[i];
                let len = d.length().max(1e-4);
                let e = d * ((len - link(i).length()) / len);
                if i == 0 {
                    self.p[1] -= e;
                } else {
                    self.p[i] += e * 0.5;
                    self.p[i + 1] -= e * 0.5;
                }
            }
            for i in 0..LINKS - 1 {
                // Ткань не складывается острым углом.
                let min = (link(i).length() + link(i + 1).length()) * 0.80;
                let d = self.p[i + 2] - self.p[i];
                let len = d.length().max(1e-4);
                if len < min {
                    self.p[i + 2] += d * ((min - len) / len * 0.5);
                }
            }
            for p in &mut self.p[2..] {
                for (c, r) in balls {
                    let d = *p - c;
                    let l = d.length();
                    if l < r {
                        *p = c + norm_or(d, Vec3::Y) * r;
                    }
                }
            }
        }
        for i in 1..=LINKS {
            let p = &mut self.p[i];
            p.y = p.y.max(world.height(p.x, p.z) + 0.03);
            self.v[i] = ((*p - old[i]) / dt).clamp_length_max(60.0);
        }

        // Кости: точные длины звеньев и плавная ось ширины.
        let mut at = root;
        let mut above = qn * Vec3::Y;
        for i in 0..LINKS {
            let raw = norm_or(self.p[i + 1] - self.p[i], self.dir[i]);
            // Почти обратное направление обходим через ось ширины, иначе среднее вырождается в ноль.
            let raw = if raw.dot(self.dir[i]) < -0.9 { norm_or(raw + self.wide[i], raw) } else { raw };
            self.dir[i] = norm_or(self.dir[i] + (raw - self.dir[i]) * ease(32.0, dt), raw);
            let dir = self.dir[i];
            let carried = ortho(self.wide[i], dir);
            let want = ortho(above, dir);
            self.wide[i] = ortho(carried + (want - carried) * ease(5.0, dt), dir);
            above = self.wide[i];
            let bind = link(i).normalize();
            let b0: Mat3 = basis(bind, Vec3::Y);
            s.pos[SCARF[i] as usize] = at;
            s.rot[SCARF[i] as usize] = Quat::from_mat3(&(basis(dir, self.wide[i]) * b0.transpose())).normalize();
            at += dir * link(i).length();
        }
    }
}

/// Мягкое ограничение угла.
fn tilt(x: f32, max: f32) -> f32 {
    max * (x / max).tanh()
}
