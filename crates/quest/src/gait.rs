//! Тело медведя: ритм шага, опора лап на рельеф, позвоночник и решение скелета.
//!
//! Галоп ротационный, как у крупных хищников: задняя, другая задняя, передняя с той же стороны, другая
//! передняя, затем полёт в сборе. Частота на рывке ~2.4 Гц, скорость растёт длиной шага. На малом ходу
//! фазы полёта нет, лапа стоит на снегу дольше: так же ходят живые гризли.
use crate::math::*;
use core3d::actors::{BEAR_BIND, BEAR_BONES, BEAR_SCALE as S, BearBone};
use core3d::glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use core3d::scene::World;
use std::f32::consts::TAU;

// Все длины ниже умножены на рост зверя `S`: шаг, подъём лап и ход корпуса растут вместе с телом.
/// Высоты таза и груди в стойке, вынос опорных точек рельефа вперёд и назад от начала координат.
const HIPS: f32 = b(BearBone::Hips).y;
const CHEST: f32 = b(BearBone::Chest).y;
/// Самая низкая посадка на бегу: под животом остаётся просвет, лапы видно.
const LOW: f32 = 0.87 * S;
const FRONT: f32 = b(BearBone::PawL).z + 0.05 * S;
const BACK: f32 = 0.02 * S - b(BearBone::FootL).z;
/// Порядок лап везде: перед Л, перед П, зад Л, зад П (как в `Bear::steps`).
pub const LEGS: usize = 4;
/// Высота сустава лапы над поверхностью: подушечки чуть утоплены в снег.
pub const PAW: f32 = 0.05 * S;

const fn b(i: BearBone) -> Vec3 {
    BEAR_BIND[i as usize]
}
struct Limb {
    hip: BearBone,
    knee: BearBone,
    ankle: BearBone,
    paw: BearBone,
    /// Куда складывается средний сустав: -1 назад (локоть), +1 вперёд (колено).
    bend: f32,
}
const LIMBS: [Limb; LEGS] = [
    Limb { hip: BearBone::ShoulderL, knee: BearBone::ElbowL, ankle: BearBone::WristL, paw: BearBone::PawL, bend: -1.0 },
    Limb { hip: BearBone::ShoulderR, knee: BearBone::ElbowR, ankle: BearBone::WristR, paw: BearBone::PawR, bend: -1.0 },
    Limb { hip: BearBone::ThighL, knee: BearBone::KneeL, ankle: BearBone::HockL, paw: BearBone::FootL, bend: 1.0 },
    Limb { hip: BearBone::ThighR, knee: BearBone::KneeR, ankle: BearBone::HockR, paw: BearBone::FootR, bend: 1.0 },
];
impl Limb {
    fn lengths(&self) -> (f32, f32, f32) {
        ((b(self.knee) - b(self.hip)).length(), (b(self.ankle) - b(self.knee)).length(), (b(self.paw) - b(self.ankle)).length())
    }
    fn reach(&self) -> f32 {
        let (a, c, d) = self.lengths();
        a + c + d
    }
}

/// Всё, из чего получается поза. Кадр строится смесью двух соседних шагов, поэтому кости не растягиваются.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// Точка под грудью на уровне снега (в прыжке выше него).
    pub pos: Vec3,
    pub yaw: f32,
    /// + нос вниз.
    pub pitch: f32,
    pub roll: f32,
    /// Высоты таза и груди в системе тела.
    pub hips: f32,
    pub chest: f32,
    /// Изгиб спины: + собран (дугой вверх), - растянут.
    pub flex: f32,
    /// Насколько стоит на дыбах / сидит.
    pub rear: f32,
    pub sit: f32,
    pub sway: f32,
    pub look: Vec2,
    pub neck: f32,
    pub jaw: f32,
    pub ears: f32,
    pub foot: [Vec3; LEGS],
    /// Наклон пясти/плюсны от вертикали вперёд, рад.
    pub ankle: [f32; LEGS],
}
impl Body {
    pub fn mix(&self, o: &Self, t: f32) -> Self {
        let l = |a: f32, b: f32| lerp(a, b, t);
        Self {
            pos: self.pos.lerp(o.pos, t),
            yaw: self.yaw + turn(o.yaw - self.yaw) * t,
            pitch: l(self.pitch, o.pitch),
            roll: l(self.roll, o.roll),
            hips: l(self.hips, o.hips),
            chest: l(self.chest, o.chest),
            flex: l(self.flex, o.flex),
            rear: l(self.rear, o.rear),
            sit: l(self.sit, o.sit),
            sway: l(self.sway, o.sway),
            look: self.look.lerp(o.look, t),
            neck: l(self.neck, o.neck),
            jaw: l(self.jaw, o.jaw),
            ears: l(self.ears, o.ears),
            foot: std::array::from_fn(|i| self.foot[i].lerp(o.foot[i], t)),
            ankle: std::array::from_fn(|i| l(self.ankle[i], o.ankle[i])),
        }
    }
    fn base(&self) -> Quat {
        let up = 1.0 - self.rear;
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch * up) * Quat::from_rotation_z(self.roll)
    }
    /// Таз, поясница, грудь: положения и повороты.
    pub fn trunk(&self) -> [(Vec3, Quat); 3] {
        let base = self.base();
        let (hs, sc) = (b(BearBone::Spine) - b(BearBone::Hips), b(BearBone::Chest) - b(BearBone::Spine));
        // Наклон туловища берём из разницы высот, а изгиб раскладываем на таз и грудь в разные стороны.
        let theta = -((self.chest - self.hips - (hs.y + sc.y)) / (hs.z + sc.z)).clamp(-0.6, 0.6).asin();
        let mut a = [theta - self.flex, theta - 0.12 * self.flex, theta + 0.85 * self.flex];
        // Собранное тело короче: таз подъезжает вперёд, грудь назад.
        let short = 0.5 * (hs.z + sc.z - (hs.z * a[0].cos() + sc.z * a[1].cos()));
        let mut p = Vec3::new(self.sway * 0.6, self.hips, b(BearBone::Hips).z + short);
        for (w, at, to) in [(self.sit, Vec3::new(0.0, 0.43, -0.46) * S, [-0.78, -0.72, -0.55]), (self.rear, Vec3::new(self.sway, 0.82 * S, -0.45 * S), [-1.05, -1.22, -1.30])] {
            p = p.lerp(at, w);
            for k in 0..3 {
                a[k] = lerp(a[k], to[k], w);
            }
        }
        let twist = self.sway * (1.2 / S);
        let q = |i: usize| base * Quat::from_rotation_y(twist * (1.0 - i as f32)) * Quat::from_rotation_x(a[i]);
        let (q0, q1, q2) = (q(0), q(1), q(2));
        let p0 = self.pos + base * p;
        let p1 = p0 + q0 * hs;
        [(p0, q0), (p1, q1), (p1 + q1 * sc, q2)]
    }
    /// Плечо или тазобедренный сустав в мире.
    pub fn hip(&self, leg: usize, trunk: &[(Vec3, Quat); 3]) -> Vec3 {
        let (p, q, o) = if leg < 2 { (trunk[2].0, trunk[2].1, BearBone::Chest) } else { (trunk[0].0, trunk[0].1, BearBone::Hips) };
        p + q * (b(LIMBS[leg].hip) - b(o))
    }

    pub fn solve(&self) -> [Mat4; BEAR_BONES] {
        use BearBone::*;
        let mut out = [Mat4::IDENTITY; BEAR_BONES];
        let mut put = |i: BearBone, p: Vec3, q: Mat3| out[i as usize] = Mat4::from_translation(p) * Mat4::from_mat3(q);
        let trunk = self.trunk();
        for (i, (p, q)) in [Hips, Spine, Chest].into_iter().zip(trunk) {
            put(i, p, Mat3::from_quat(q));
        }
        // Голова держит взгляд сама, шея раскладывает разницу между ней и грудью.
        let (cp, cq) = trunk[2];
        // В стойке морда задрана: рычит вверх, а не себе в грудь.
        let head = Quat::from_rotation_y(self.yaw + self.look.x) * Quat::from_rotation_x(self.look.y - 0.42 * self.rear) * Quat::from_rotation_z(self.roll * 0.3);
        let np = cp + cq * (b(Neck) - b(Chest));
        let nq = cq.slerp(head, 0.5) * Quat::from_rotation_x(self.neck);
        let hp = np + nq * (b(Head) - b(Neck));
        put(Neck, np, Mat3::from_quat(nq));
        put(Head, hp, Mat3::from_quat(head));
        put(Jaw, hp + head * (b(Jaw) - b(Head)), Mat3::from_quat(head * Quat::from_rotation_x(self.jaw * 0.62)));
        for (e, s) in [(EarL, 1.0), (EarR, -1.0)] {
            put(e, hp + head * (b(e) - b(Head)), Mat3::from_quat(head * Quat::from_rotation_y(-0.5 * s * self.ears) * Quat::from_rotation_x(-0.9 * self.ears)));
        }
        let base = self.base();
        for (i, l) in LIMBS.iter().enumerate() {
            let h = self.hip(i, &trunk);
            let q = if i < 2 { trunk[2].1 } else { trunk[0].1 };
            let side = (q * Vec3::X).lerp(base * Vec3::X, 0.5).normalize();
            let (l1, l2, l3) = l.lengths();
            let paw = self.foot[i];
            let level = Quat::from_rotation_y(self.yaw);
            // Пясть тянется к плечу ровно настолько, насколько не хватает длины остальным костям.
            let wish = level * Vec3::new(0.0, self.ankle[i].cos(), self.ankle[i].sin());
            let to = (h - paw).normalize_or(Vec3::Y);
            let (far, near) = ((l1 + l2) * 0.997, (l1 * l1 + l2 * l2 - 2.0 * l1 * l2 * MIN_FOLD.cos()).sqrt());
            let at = |k: f32| wish.lerp(to, k).normalize_or(to);
            let reach = |k: f32| (h - paw - at(k) * l3).length();
            let mut k = 0.0;
            if reach(0.0) > far {
                let (mut lo, mut hi) = (0.0, 1.0);
                for _ in 0..8 {
                    k = 0.5 * (lo + hi);
                    if reach(k) > far { lo = k } else { hi = k }
                }
                k = hi;
            }
            let ankle = paw + at(k) * l3;
            let line = h - ankle;
            let dist = line.length().clamp(near, far);
            // Недостижимую лапу подтягиваем к телу целиком: длины костей важнее.
            let shift = (h - line.normalize_or(Vec3::Y) * dist) - ankle;
            let (ankle, paw) = (ankle + shift, paw + shift);
            let d = (ankle - h) / dist;
            let x = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
            let y = (l1 * l1 - x * x).max(0.0).sqrt();
            let out = side.cross(d).normalize_or(Vec3::Z) * -l.bend;
            let knee = h + d * x + out * y;
            let bone = |from: Vec3, to: Vec3, a: BearBone, c: BearBone| basis((to - from).normalize_or(Vec3::NEG_Y), side) * basis((b(c) - b(a)).normalize(), Vec3::X).transpose();
            put(l.hip, h, bone(h, knee, l.hip, l.knee));
            put(l.knee, knee, bone(knee, ankle, l.knee, l.ankle));
            put(l.ankle, ankle, bone(ankle, paw, l.ankle, l.paw));
            // Подошва плоская, пока пясть близка к стойке, и закручивается вслед за ней на махе.
            let stand = b(l.ankle) - b(l.paw);
            let now = level.inverse() * (ankle - paw);
            let roll = turn(now.z.atan2(now.y) - stand.z.atan2(stand.y));
            let curl = (roll.abs() - 0.75).max(0.0) * roll.signum();
            let slope = self.pitch * (1.0 - smooth(curl.abs()));
            put(l.paw, paw, Mat3::from_quat(level * Quat::from_rotation_x(slope + curl)));
        }
        out
    }
}
/// Локоть и колено не складываются острее этого.
pub const MIN_FOLD: f32 = 0.62;

#[derive(Clone, Copy, Debug)]
struct Step {
    planted: bool,
    /// Ход маха 0..1 и место отрыва относительно тела (вбок, вперёд).
    t: f32,
    from: Vec2,
    /// Высота отрыва над снегом: ненулевая, когда лапа опускается после стойки на дыбах.
    lift: f32,
}

/// Что хочет поведение от тела в этот шаг.
#[derive(Clone, Copy, Debug, Default)]
pub struct Will {
    /// Горизонтальная скорость, курс и угловая скорость курса.
    pub speed: f32,
    pub course: f32,
    pub rate: f32,
    pub rear: f32,
    pub sit: f32,
    pub jaw: f32,
    /// Прижать уши: 0 настороже, 1 в погоне.
    pub ears: f32,
    /// Куда смотреть.
    pub gaze: Option<Vec3>,
    /// Прыжок прямо сейчас: скорость вверх.
    pub leap: Option<f32>,
    /// Подстройка частоты шага перед препятствием.
    pub tempo: f32,
    /// Замах правой или левой лапой: сторона (+1 левая) и ход 0..1.
    pub swipe: Option<(f32, f32)>,
}

#[derive(Clone, Copy)]
pub struct Gait {
    pub body: Body,
    pub phase: f32,
    legs: [Step; LEGS],
    /// Доля галопа: 0 шаг, 1 галоп.
    gallop: Spring,
    lead: Spring,
    slope: Spring,
    slip: Spring,
    bank: Spring,
    ground: Spring,
    squash: Spring,
    look: [Spring; 2],
    rear: Spring,
    sit: Spring,
    jaw: Spring,
    ears: Spring,
    pub vy: f32,
    /// Высота над снегом.
    pub air: f32,
    /// Настоящий прыжок: вес позы полёта и доля пройденной дуги.
    leap: (f32, f32),
    /// Лапы, коснувшиеся снега в этом шаге.
    pub touched: u8,
    /// Скорость удара о снег после прыжка в этом шаге.
    pub thud: f32,
}

/// Моменты касания в долях шага: галоп и шаг (латеральная последовательность).
const GALLOP: [f32; LEGS] = [0.55, 0.43, 0.0, 0.11];
const WALK: [f32; LEGS] = [0.25, 0.75, 0.0, 0.5];
/// Задние оторвались, передние ещё не встали: отсюда прыгает.
pub const TAKEOFF: f32 = 0.30;
const LANDING: f32 = 0.43;

/// Частота шага, Гц: у медведя она почти не растёт на высокой скорости. Крупный зверь шагает реже, как маятник: в корень из роста раз.
pub fn cadence(v: f32) -> f32 {
    const T: [(f32, f32); 7] = [(0.0, 0.75), (1.5, 1.05), (4.0, 1.65), (8.0, 2.0), (12.0, 2.25), (15.0, 2.4), (19.0, 2.5)];
    // 1 / sqrt(1.2)
    const SLOW: f32 = 0.913;
    const _: () = assert!(SLOW * SLOW * S > 0.99 && SLOW * SLOW * S < 1.01);
    let i = T.partition_point(|p| p.0 <= v).clamp(1, T.len() - 1);
    let ((x0, y0), (x1, y1)) = (T[i - 1], T[i]);
    lerp(y0, y1, ((v - x0) / (x1 - x0)).clamp(0.0, 1.0)) * SLOW
}

fn home(leg: usize, g: f32, sit: f32) -> Vec2 {
    let side = if leg % 2 == 0 { 1.0 } else { -1.0 };
    let (fore, hind) = (b(BearBone::PawL), b(BearBone::FootL));
    if leg < 2 { Vec2::new(side * lerp(fore.x, 0.16 * S, g), lerp(fore.z, 0.10 * S, sit)) } else { Vec2::new(side * lerp(hind.x, 0.17 * S, g) * (1.0 + 0.4 * sit), lerp(hind.z, -0.21 * S, sit)) }
}

impl Gait {
    pub fn new(world: &World, at: Vec2, yaw: f32) -> Self {
        let y = world.height(at.x, at.y);
        let body = Body {
            pos: Vec3::new(at.x, y, at.y), yaw, pitch: 0.0, roll: 0.0, hips: HIPS, chest: CHEST, flex: 0.0, rear: 0.0, sit: 0.0, sway: 0.0,
            look: Vec2::ZERO, neck: -0.15, jaw: 0.0, ears: 0.0, foot: [Vec3::ZERO; LEGS], ankle: [-0.4, -0.4, -0.785, -0.785],
        };
        let mut out = Self {
            body, phase: 0.0, legs: [Step { planted: true, t: 0.0, from: Vec2::ZERO, lift: 0.0 }; LEGS], gallop: Spring::default(), lead: Spring::default(), slope: Spring::default(),
            slip: Spring::default(), bank: Spring::default(), ground: Spring::at(y), squash: Spring::default(), look: [Spring::default(); 2], rear: Spring::default(),
            sit: Spring::default(), jaw: Spring::default(), ears: Spring::default(), vy: 0.0, air: 0.0, leap: (0.0, 0.0), touched: 0, thud: 0.0,
        };
        for i in 0..LEGS {
            let p = out.place(home(i, 0.0, 0.0));
            out.body.foot[i] = Vec3::new(p.x, world.height(p.x, p.y) + PAW, p.y);
        }
        let (h, g) = out.support(world);
        (out.ground.x, out.slope.x) = (h, g);
        out.body.pos.y = h;
        out.body.pitch = -g.atan();
        out
    }
    /// Мир из системы тела (вбок, вперёд).
    fn place(&self, q: Vec2) -> Vec2 {
        let f = heading(self.body.yaw);
        xz(self.body.pos) + f * q.y + Vec2::new(f.y, -f.x) * q.x
    }
    fn local(&self, p: Vec2) -> Vec2 {
        let f = heading(self.body.yaw);
        let d = p - xz(self.body.pos);
        Vec2::new(d.dot(Vec2::new(f.y, -f.x)), d.dot(f))
    }
    /// Высота под серединой тела и уклон по ходу: по точкам под передними и задними лапами.
    fn support(&self, world: &World) -> (f32, f32) {
        let h = |z: f32| {
            let p = self.place(Vec2::new(0.0, z));
            world.height(p.x, p.y)
        };
        let (f, r) = (h(FRONT), h(-BACK));
        let g = (f - r) / (FRONT + BACK);
        (r + g * BACK, g)
    }
    /// Опирающиеся лапы.
    pub fn planted(&self) -> u8 {
        self.legs.iter().enumerate().fold(0, |m, (i, l)| m | (l.planted as u8) << i)
    }
    pub fn on_snow(&self) -> bool {
        self.air < 0.12
    }

    pub fn step(&mut self, world: &World, w: &Will, dt: f32) {
        let v = w.speed.max(0.0);
        self.touched = 0;
        self.thud = 0.0;
        let g = self.gallop.step(smooth((v - 2.6) / 3.4), 7.0, 1.0, dt);
        let rear = self.rear.step(w.rear, 6.5, 0.85, dt).clamp(-0.05, 1.06);
        let sit = self.sit.step(w.sit, 5.0, 1.0, dt).clamp(0.0, 1.0);
        // Крутой поворот: нос уже смотрит в дугу, зад выносит наружу, корпус ложится внутрь.
        let hard = (w.rate * v / 9.0).clamp(-1.2, 1.2) * g;
        let slip = self.slip.step(hard * hard.abs() * 0.34, 6.0, 0.8, dt);
        let bank = self.bank.step(hard * 0.17, 6.0, 0.9, dt);
        self.lead.step(if w.rate > 0.25 { 1.0 } else if w.rate < -0.25 { 0.0 } else { self.lead.x.round() }, 5.0, 1.0, dt);

        let f = heading(w.course);
        self.body.pos.x += f.x * v * dt;
        self.body.pos.z += f.y * v * dt;
        self.body.yaw = w.course + slip;

        // --- высота: рельеф под лапами, в прыжке баллистика ---
        let (gh, gs) = self.support(world);
        let before = self.ground.x;
        // Уклон ведёт опору сразу, пружина гасит только кочки: иначе на склоне тело отставало бы и висело.
        self.ground.x += gs * v * dt;
        self.ground.step(gh, 26.0, 1.0, dt);
        let climb = (self.ground.x - before) / dt;
        let mut y = self.body.pos.y;
        if let Some(up) = w.leap.filter(|_| self.on_snow()) {
            self.vy = climb + up;
            self.air = 0.02;
            y = self.ground.x + 0.02;
        }
        if self.air > 0.0 {
            self.vy -= G * dt;
            y += self.vy * dt;
            if y <= self.ground.x {
                let hit = (climb - self.vy).max(0.0);
                self.thud = hit;
                self.squash.v -= hit * 0.55 * S;
                y = self.ground.x;
                self.vy = climb;
            }
        } else {
            // Мелкие перегибы гасят лапы, с крупных медведь слетает.
            let fly = y + (self.vy - G * dt) * dt;
            if fly > self.ground.x + 0.035 && v > 4.0 {
                self.vy -= G * dt;
                y = fly;
            } else {
                y = self.ground.x;
                self.vy = climb;
            }
        }
        self.air = (y - self.ground.x).max(0.0);
        let air = self.air;
        self.body.pos.y = y;
        let squash = self.squash.step(0.0, 13.0, 0.6, dt).clamp(-0.11 * S, 0.08 * S);

        // --- ритм ---
        let old = self.phase;
        let mut hz = cadence(v) * if w.tempo > 0.0 { w.tempo } else { 1.0 };
        if air > 0.10 {
            // В полёте шаг ждёт земли: передние встают ровно к приземлению.
            let up = self.vy - climb;
            let left = ((up + (up * up + 2.0 * G * air).sqrt()) / G).max(dt);
            let need = (LANDING - self.phase).rem_euclid(1.0);
            hz = if need < 0.6 { (need / left).clamp(0.0, hz) } else { hz * 0.5 };
            let top = (up * up + 2.0 * G * air).sqrt().max(0.5);
            self.leap = (smooth((air - 0.08) / 0.20), (0.5 - 0.5 * up / top).clamp(0.0, 1.0));
        } else {
            self.leap.0 = 0.0;
            if v < 0.12 {
                hz = 0.0;
            }
        }
        self.phase = (old + hz * dt).fract();

        // --- корпус по фазе шага ---
        let wave = |at: f32| ((self.phase - at) * TAU).cos();
        let moving = smooth(v / 1.2);
        let walk = (1.0 - g) * moving;
        let full = g * smooth(air * -8.0 + 1.6).max(0.25);
        let power = lerp(0.65, 1.0, smooth((v - 5.0) / 8.0));
        let hips = HIPS - S * (0.02 * moving + 0.01 * g + 0.045 * power * wave(0.15) * full + 0.012 * walk * ((self.phase * 2.0) * TAU).cos());
        let chest = CHEST - S * (0.04 * moving + 0.01 * g + 0.045 * power * wave(0.55) * full + 0.012 * walk * ((self.phase * 2.0 + 0.5) * TAU).cos() + 0.06 * self.body.pitch.clamp(0.0, 0.5));
        // Ниже этого туша легла бы на снег и спрятала лапы.
        self.body.hips = (hips + squash * 0.8).max(LOW);
        self.body.chest = (chest + squash).max(LOW);
        self.body.flex = g * power * (0.06 + 0.42 * wave(0.87)) * (1.0 - self.leap.0) + self.leap.0 * lerp(-0.30, 0.22, smooth(self.leap.1 * 1.3 - 0.15));
        self.body.sway = 0.055 * S * walk * (self.phase * TAU).sin();
        self.slope.step(gs, 13.0, 1.0, dt);
        let arc = if air > 0.05 { (-(self.vy - climb) / v.max(5.0)).atan() * 0.75 * smooth(air / 0.25) } else { 0.0 };
        let pitch = -self.slope.x.atan() * 0.95 + arc;
        self.body.pitch += (pitch - self.body.pitch) * ease(16.0, dt);
        let f = heading(self.body.yaw);
        let side = world.normal(self.body.pos.x, self.body.pos.z).dot(Vec3::new(f.y, 0.0, -f.x));
        self.body.roll += ((-side * 0.45 - bank) + 0.045 * walk * (self.phase * TAU).cos() - self.body.roll) * ease(9.0, dt);
        self.body.rear = rear;
        self.body.sit = sit;

        // --- лапы ---
        let trunk = self.body.trunk();
        let lead = self.lead.x.clamp(0.0, 1.0);
        for i in 0..LEGS {
            self.leg(world, w, i, &trunk, (old, hz, g, lead, v), dt);
        }

        // --- голова ---
        let (np, nq) = (trunk[2].0, self.body.yaw);
        let mut want = Vec2::new(0.0, lerp(0.10, 0.05, g));
        if let Some(p) = w.gaze {
            let d = p - np;
            want = Vec2::new(turn(yaw_of(xz(d)) - nq), -(d.y / xz(d).length().max(0.5)).atan());
            // За спину шею не выворачивает: смотрит вперёд, пока не развернётся.
            if want.x.abs() > 2.4 {
                want.x = 0.0;
            }
        }
        want.x = want.x.clamp(-0.95, 0.95);
        want.y = want.y.clamp(-0.45, 0.55);
        self.body.look = Vec2::new(self.look[0].step(want.x, 8.0, 0.9, dt), self.look[1].step(want.y, 8.0, 0.9, dt));
        self.body.jaw = self.jaw.step(w.jaw, 16.0, 0.8, dt).clamp(0.0, 1.0);
        self.body.ears = self.ears.step(w.ears, 9.0, 0.7, dt).clamp(-0.2, 1.1);
        // Стоя держит голову высоко, на ходу опускает её в линию спины.
        self.body.neck = lerp(lerp(-0.18, 0.08, moving), 0.32, g) * (1.0 - rear) - 0.12 * self.body.jaw + 0.05 * walk * ((self.phase * 2.0 + 0.2) * TAU).sin();
    }

    fn leg(&mut self, world: &World, w: &Will, i: usize, trunk: &[(Vec3, Quat); 3], (old, hz, g, lead, v): (f32, f32, f32, f32, f32), dt: f32) {
        let fore = i < 2;
        let hip = self.body.hip(i, trunk);
        let reach = LIMBS[i].reach();
        let span = S * lerp(0.62, if fore { 0.96 } else { 1.12 }, smooth(v / 9.0));
        // Опорная доля: сколько времени лапа проходит под телом свой `span`.
        let duty = (span * cadence(v) / v.max(0.3)).clamp(0.12, 0.64);
        let on = lerp(WALK[i], lerp(GALLOP[i], GALLOP[i ^ 1], lead), g);
        let ph = (self.phase - on).rem_euclid(1.0);
        let wrapped = ph < (old - on).rem_euclid(1.0) - 0.5;
        let moving = v > 0.12;
        // На склоне тело наклонено вперёд, и опора уходит вслед за плечами.
        let home = home(i, g, self.body.sit) + Vec2::Y * (0.60 * S * self.body.pitch.clamp(-0.6, 0.6).sin() * (1.0 - self.body.rear));
        let goal = home + Vec2::new(0.0, if moving { span * 0.5 } else { 0.0 });
        let free = fore && self.body.rear > 0.35;
        let busy = (0..LEGS).filter(|&k| k != i && !self.legs[k].planted).count();
        let foot = self.body.foot[i];
        let mut s = self.legs[i];

        if s.planted {
            let here = self.local(xz(foot));
            let over = (hip - foot).length() > reach * 0.988;
            let behind = here.y < home.y;
            let leave = if free {
                true
            } else if moving {
                (ph > duty && ph < 0.95 && behind) || over || self.air > 0.10
            } else {
                over || (busy == 0 && (here - home).length() > 0.16 * S)
            };
            if leave {
                s = Step { planted: false, t: 0.0, from: here, lift: (foot.y - PAW - world.height(foot.x, foot.z)).max(0.0) };
            }
        }
        let mut angle;
        if s.planted {
            // Лапа стоит на месте, тело проезжает над ней; пятка отрывается к концу опоры.
            let u = ((home.y + span * 0.5 - self.local(xz(foot)).y) / span).clamp(0.0, 1.0);
            let u = if moving { u } else { 0.35 };
            angle = if fore { lerp(-0.62, 0.42, u) } else { lerp(-0.92, 0.38, u * u) };
        } else {
            // Перенос не короче 0.09 с: лапа, оторвавшаяся у самого касания, шагает, а не скачет на новое место.
            let least = (1.0 - s.t) * 0.09;
            let late = moving && s.t < 0.6 && (wrapped || ph < 0.2);
            let left = if late { least } else if moving && hz > 0.0 { ((1.0 - ph) / hz).max(least) } else { (1.0 - s.t) * 0.26 }.max(dt);
            s.t = if wrapped && moving && !late { 1.0 } else { (s.t + (1.0 - s.t) * dt / left).min(1.0) };
            let t = s.t;
            let (h1, h2) = (t * t * (3.0 - 2.0 * t), t * (1.0 - t));
            let pull = g * moving as u8 as f32;
            let ahead = if fore { 1.35 } else { 0.7 };
            // Эрмит: лапа уходит назад по инерции и перед касанием уже движется навстречу телу.
            let q = s.from + (goal - s.from) * h1 + Vec2::Y * pull * S * h2 * (ahead * t - 0.45 * (1.0 - t));
            let p = self.place(q);
            let arch = if fore { 2.6 * t.powf(0.75) * (1.0 - t).powf(1.2) } else { 3.4 * t * (1.0 - t).powf(1.3) };
            let high = S * lerp(0.11, if fore { 0.24 } else { 0.24 }, g) * arch + s.lift * (1.0 - smooth(t * 1.4));
            let floor = world.height(p.x, p.y) + PAW;
            let mut at = Vec3::new(p.x, floor + high + (self.air - 0.04).max(0.0), p.y);
            let fold = if fore { 1.75 } else { 0.95 };
            let (td, lo) = if fore { (-0.62, 0.42) } else { (-0.92, 0.38) };
            angle = if t < 0.32 { lerp(lo, lerp(0.5, fold, g), smooth(t / 0.32)) } else { lerp(lerp(0.5, fold, g), td, smooth((t - 0.32) / 0.55)) };
            if self.leap.0 > 0.0 {
                // Дуга прыжка: передние сначала поджаты, потом тянутся к земле; задние
                // толкнулись, вытянулись назад и к приземлению подбираются под живот.
                let u = self.leap.1;
                let (fwd, lift, bent) = if fore {
                    (lerp(0.34, 0.80, smooth(u * 1.4 - 0.2)), lerp(0.17, 0.05, smooth(u * 1.5 - 0.4)), lerp(1.7, -0.5, smooth(u * 1.6 - 0.2)))
                } else {
                    (lerp(-1.18, -0.48, smooth(u * 1.3 - 0.25)), lerp(0.10, 0.14, smooth(u * 2.0)), lerp(0.9, 0.2, u))
                };
                let (fwd, lift) = (fwd * S, lift * S);
                let q = self.place(Vec2::new(home.x, fwd + S * if i % 2 == 0 { 0.06 } else { -0.06 }));
                let base = self.body.pos.y + self.slope.x * fwd;
                at = at.lerp(Vec3::new(q.x, base + PAW + lift, q.y), self.leap.0);
                angle = lerp(angle, bent, self.leap.0);
            }
            if free {
                // На дыбах передние висят перед грудью и чуть перебирают воздух.
                let side = if i == 0 { 1.0 } else { -1.0 };
                let (cp, cq) = trunk[2];
                let paddle = (self.body.jaw * 2.0 + side).sin() * 0.05;
                let air = cp + cq * Vec3::new(side * 0.24, -0.50 + paddle, 0.04) * S;
                let k = smooth((self.body.rear - 0.35) / 0.35);
                at = foot.lerp(at.lerp(air, k), ease(14.0, dt));
                angle = lerp(angle, 0.75, k);
                s.t = 0.4;
                s.from = self.local(xz(at));
                s.lift = (at.y - PAW - world.height(at.x, at.z)).max(0.0);
            }
            if let Some((side, k)) = w.swipe.filter(|(side, _)| (*side > 0.0) == (i == 0) && fore) {
                // Замах: лапа уходит вверх и назад, затем рубит вперёд, внутрь и вниз.
                let (cp, cq) = trunk[2];
                let up = Vec3::new(side * 0.50, 0.30, 0.42);
                let hit = Vec3::new(side * -0.12, -0.18, 1.00);
                let low = Vec3::new(side * -0.28, -0.62, 0.62);
                let a = smooth(k / 0.42);
                let c = smooth((k - 0.42) / 0.26);
                let d = smooth((k - 0.68) / 0.32);
                let arm = up.lerp(hit, c).lerp(low, d);
                let weight = a * (1.0 - smooth((k - 0.85) / 0.15));
                at = at.lerp(cp + cq * arm * S, weight);
                angle = lerp(angle, lerp(-0.2, 0.7, d), weight);
            }
            // Дальше собственной длины лапа не тянется.
            let d = at - hip;
            let max = reach * 0.985;
            if d.length() > max {
                let flat = (max * max - d.y * d.y).max(0.01).sqrt();
                let l = xz(d).length().max(1e-4);
                if flat < l {
                    let e = xz(d) * (flat / l);
                    at = Vec3::new(hip.x + e.x, at.y, hip.z + e.y);
                }
                let d = at - hip;
                at = hip + d.clamp_length_max(max);
                at.y = at.y.max(world.height(at.x, at.z) + PAW);
            }
            let held = free || w.swipe.is_some_and(|(side, _)| fore && (side > 0.0) == (i == 0));
            if s.t >= 1.0 && !held && self.air < 0.06 {
                // Не достаёт до снега: ставит лапу ближе к себе, а над ямой ждёт следующего шага тела.
                for _ in 0..4 {
                    at.y = world.height(at.x, at.z) + PAW;
                    let k = reach * 0.97 / (hip - at).length();
                    if k < 1.0 {
                        let e = (xz(at) - xz(hip)) * (1.0 - 2.2 * (1.0 - k)).max(0.0);
                        (at.x, at.z) = (hip.x + e.x, hip.z + e.y);
                    }
                }
                at.y = world.height(at.x, at.z) + PAW;
                if (hip - at).length() <= reach * 0.985 {
                    s.planted = true;
                    self.touched |= 1 << i;
                }
            }
            self.body.foot[i] = at;
        }
        let rate = if g > 0.5 { 34.0 } else { 18.0 };
        self.body.ankle[i] += (angle - self.body.ankle[i]) * ease(rate, dt);
        self.legs[i] = s;
    }
}
