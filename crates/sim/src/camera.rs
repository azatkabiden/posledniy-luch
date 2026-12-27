//! Камера: пружинная, сзади и чуть выше, смотрит туда, куда райдер едет.
use crate::math::*;
use crate::obstacles::{Hazards, contact, foliage};
use crate::scout::Ahead;
use core3d::frame::Camera;
use core3d::glam::{Quat, Vec2, Vec3};
use core3d::scene::World;

/// Что камера знает о райдере.
pub struct Subject {
    /// Точка внимания (низ груди).
    pub at: Vec3,
    pub vel: Vec3,
    /// Направление вниз по маршруту и направление движения (единичные, горизонтальные).
    pub route: Vec3,
    pub travel: Vec3,
    pub path_rate: f32,
    pub lean: f32,
    pub airborne: bool,
    /// Когда и где коснётся снега, если летит.
    pub landing: Option<(f32, Vec3)>,
    /// Кувыркается: ноги с доской раскинуты, камере нужно чуть больше места.
    pub fallen: bool,
    /// Лыжи длиннее доски: насколько дальше держаться, чтобы не обрезать пятки, м.
    pub long: f32,
    /// 1 стоит, 2 сидит: камера ближе и ниже.
    pub calm: f32,
}

/// Выбор игрока: во сколько раз дальше обычного держаться, прибавка угла обзора, рад, и «уменьшить движение».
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

/// Пределы ручного обзора: вбок ±110°, вниз почти до снега, вверх не до зенита.
const YAW: f32 = 1.92;
const TILT: (f32, f32) = (-0.22, 0.80);
/// Самая большая скорость (рад/с) и ускорение, с которыми камеру поворачивает рука.
const SPIN: Vec2 = Vec2::new(3.0, 1.6);
const SPIN_UP: f32 = 45.0;
/// Рамка для центра райдера: доли высоты кадра от середины. По ширине предел посчитан
/// для квадратного окна, поэтому в любом более широком он выполняется с запасом.
const SIDE: (f32, f32) = (0.045, 0.073);
const HIGH: (f32, f32) = (-0.085, -0.046);
const LOW: (f32, f32) = (-0.125, -0.152);

/// Насколько камера сама отходит вбок и поднимается, чтобы герой не закрывал путь, рад.
const ASIDE: f32 = 0.25;
const RISE: f32 = 0.18;

/// Рука на мыши: гасит тряску, пропускает спокойный поворот как есть.
#[derive(Clone, Copy)]
struct Hand {
    /// Средняя скорость с учётом знака и без него: у тряски первая мала, вторая велика.
    net: Vec2,
    gross: f32,
    /// Куда просят повернуть: x вокруг вертикали, y подъём камеры.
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
        // Взгляд вверх опускает камеру. Цель не убегает от камеры далеко, поэтому после рывка та быстро замирает.
        self.want.x = (self.want.x + v.x * dt).clamp(self.yaw.x - 0.7, self.yaw.x + 0.7).clamp(-YAW, YAW);
        self.want.y = (self.want.y - v.y * dt).clamp(self.tilt.x - 0.4, self.tilt.x + 0.4).clamp(TILT.0, TILT.1);
        self.idle = 0.0;
    }
    /// Поворот и подъём камеры. Возвращается за спину сама, на ходу быстрее.
    fn step(&mut self, speed: f32, dt: f32) -> (f32, f32) {
        self.idle += dt;
        let back = smooth((self.idle - 0.8) / 0.7) * lerp(0.7, 3.6, smooth(speed / 14.0));
        self.want *= 1.0 - ease(back, dt);
        for (s, want, top) in [(&mut self.yaw, self.want.x, SPIN.x), (&mut self.tilt, self.want.y, SPIN.y)] {
            // Та же критическая пружина, но с насыщением скорости и ускорения.
            const W: f32 = 50.0;
            let v = (want - s.x) * W * 0.5;
            let v = v / (1.0 + (v / top).powi(4)).powf(0.25);
            s.v += (2.0 * W * (v - s.v)).clamp(-SPIN_UP, SPIN_UP) * dt;
            s.x += s.v * dt;
        }
        (self.yaw.x, self.tilt.x)
    }
}

/// Взгляд, при котором точка в направлении `to` видна в тангенсах (x вправо, y вверх) от середины кадра.
fn gaze(to: Vec3, x: f32, y: f32) -> Vec3 {
    let to = norm_or(to, Vec3::Z);
    let s = to.y * (1.0 + x * x + y * y).sqrt() / (1.0 + y * y).sqrt();
    let pitch = s.clamp(-1.0, 1.0).asin() - y.atan();
    let turn = x.atan2(pitch.cos() - y * pitch.sin());
    let flat = Quat::from_rotation_y(turn) * Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z);
    flat * pitch.cos() + Vec3::Y * pitch.sin()
}
/// Обратное к `gaze`: где в кадре точка, если смотреть по `dir`.
fn seen(to: Vec3, dir: Vec3) -> (f32, f32) {
    let r = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let z = to.dot(dir).max(0.05);
    (to.dot(r) / z, to.dot(r.cross(dir)) / z)
}

/// Всё состояние камеры. Простая копия: перемотка снимает и возвращает её целиком.
#[derive(Clone, Copy)]
pub struct Chase {
    /// Горизонтальное направление от камеры к райдеру.
    dir: S3,
    /// Отставание точки внимания от райдера.
    focus: S3,
    dist: S1,
    /// Подъём над желаемой высотой, если мешает рельеф.
    lift: S1,
    dodge: S3,
    shove: S3,
    /// Доля дистанции, которую оставляют кроны и стволы при ручном обзоре.
    reach: S1,
    /// Ближе этого к райдеру не подъезжает: в полёте и в кувырке ему нужно больше места.
    room: S1,
    /// На сколько ниже середины кадра держать райдера (тангенс).
    drop: S1,
    fov: S1,
    roll: S1,
    height: S1,
    /// Сдвиг камеры наружу дуги: райдер уходит из центра кадра туда, куда поворачивает.
    drift: S1,
    /// Обход крон вокруг райдера, рад, и куда он стремится.
    round: S1,
    way: f32,
    /// Что впереди, и как камера ради этого стоит: в стороне и выше, рад. Сторона держится, пока цель не проехали.
    pub ahead: Ahead,
    aside: S1,
    rise: S1,
    /// Знак это сторона (+ слева от героя), половина ради полёта, целая ради перил.
    side: f32,
    hand: Hand,
    prev_v: Vec3,
    /// Где камера была и как быстро едет: стволы она огибает заранее.
    eye: Option<Vec3>,
    eye_v: Vec3,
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
            rise: S1::default(),
            side: 0.0,
            hand: Hand { net: Vec2::ZERO, gross: 0.0, want: Vec2::ZERO, idle: 10.0, yaw: S1::default(), tilt: S1::default() },
            prev_v: s.vel,
            eye: None,
            eye_v: s.vel,
        }
    }

    /// Приращение ручного обзора за кадр, рад.
    pub fn turn(&mut self, look: Vec2, dt: f32) {
        self.hand.push(look, dt);
    }

    /// Куда повернуть камеру вокруг райдера, чтобы хвоя его не закрывала сейчас и через полсекунды,
    /// и насколько закрыт даже лучший путь (0..1).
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
                    // Лучше меньший поворот и та сторона, куда уже идёт.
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
        // Чем дальше оглянулись, тем жёстче камера привязана к самому райдеру: ни упреждения, ни отставания.
        let free = 1.0 - smooth(Vec2::new(yaw, tilt * 1.4).length() / 0.55);

        // Герой закрывает собой то, что прямо за ним. Поэтому к перилам камера подходит чуть сбоку, а перед полётом
        // поднимается. Рука на мыши важнее: оглянулся, и камера своё движение отпускает.
        if self.ahead.aside > 0.05 && (self.side == 0.0 || self.ahead.rail && self.side.abs() < 1.0) {
            // Перила слева, камера тоже слева: тогда они уходят из-за спины героя ещё дальше.
            self.side = if self.ahead.lies > 0.0 { -1.0 } else { 1.0 } * if self.ahead.rail { 1.0 } else { 0.5 };
        } else if self.ahead.aside == 0.0 && self.aside.x.abs() < 0.03 {
            self.side = 0.0;
        }
        let gentle = if taste.still { 0.5 } else { 1.0 };
        let aside = self.aside.step(self.side.signum() * self.ahead.aside * (self.side != 0.0) as u32 as f32 * ASIDE * gentle * free, 2.1, 1.0, dt);
        let rise = self.rise.step(self.ahead.rise * RISE * free, 2.1, 1.0, dt);
        let (yaw, tilt) = (yaw + aside, tilt + rise);

        // Между линией склона и траекторией: дуги читаются, а горизонт не мечется.
        let ahead = Quat::from_rotation_y(-(s.path_rate * 0.55).clamp(-0.5, 0.5)) * s.travel;
        let along = lerp(0.0, 0.52, smooth(speed / 5.0));
        let want = norm_or(s.route * (1.0 - along) + ahead * along, s.route);
        self.dir.step(want, if s.airborne { 1.2 } else { 1.9 }, 1.0, dt);
        let dir = norm_or(Vec3::new(self.dir.x.x, 0.0, self.dir.x.z), s.route);

        // Точка внимания держит скорость райдера, но смягчает толчки; в прыжке отстаёт по высоте.
        // Вбок тоже: в дуге райдер чуть уходит из центра кадра внутрь поворота.
        let dv = (s.vel - self.prev_v).clamp_length_max(1.5);
        self.prev_v = s.vel;
        self.focus.v -= dv * Vec3::new(0.55, if s.airborne { 0.55 } else { 0.75 }, 0.35);
        self.focus.step(Vec3::ZERO, if s.airborne { 2.6 } else { 4.2 }, 1.0, dt);
        self.focus.x = self.focus.x.clamp_length_max(1.3);
        let high = self.focus.x.y;
        let lag = Vec3::new(self.focus.x.x * free, soft_cap(high.abs(), 0.12, 0.36).copysign(high) * lerp(0.4, 1.0, free), self.focus.x.z * free);
        let mut pivot = s.at + lag;
        // Упавшего держим в кадре так же, как стоящего: иначе камера уткнулась бы в снег.
        pivot.y = pivot.y.max(world.height(pivot.x, pivot.z) + 0.62);

        // На скорости кадр шире, а сама камера почти не отстаёт: земля летит быстрее, райдер не мельчает.
        let far = 4.05 * taste.distance + s.long + 0.085 * speed.min(26.0);
        let dist = self.dist.step(lerp(far, 5.0, calm) - 0.9 * (s.calm - 1.0).max(0.0) + if s.fallen { 1.1 } else if s.airborne { 0.8 } else { 0.0 }, 1.6, 1.0, dt);
        let height = self.height.step(lerp((0.86 + 0.006 * speed) * taste.distance, 0.72, calm), 1.6, 1.0, dt);
        let out = free * self.drift.step(-1.3 * (s.lean * 1.5).tanh() * smooth(speed / 8.0) * (1.0 - calm) * if taste.still { 0.4 } else { 1.0 }, 2.4, 1.0, dt);
        pivot += dir.cross(Vec3::Y) * out;
        // Плечо постоянной длины: обзор водит камеру по сфере вокруг груди.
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

        // Вбок от трассы лес гуще: при обзоре камера подъезжает ближе, чтобы ветви не закрыли райдера.
        let whole = place(yaw, tilt, arm);
        // Ближе 3.8 м райдер с доской уже не помещается в кадр.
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

        // Препятствия: плавно огибаем заранее, вплотную выталкиваем жёстко.
        let mut push = Vec3::ZERO;
        let p = eye + self.dodge.x;
        for o in sight.near(p) {
            if let Some((n, d)) = contact(o, p, 1.5) {
                push += Vec3::new(n.x, n.y.max(0.0) * 0.5, n.z) * d * (0.35 + 0.65 * free);
            }
        }
        // Крона между камерой и райдером: обходим её вбок, пока он снова не виден.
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
        // Ствол на пути самой камеры: сходим с его линии за треть секунды до встречи.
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

        // Рельеф: под камерой, между ней и райдером и там, куда её ведёт рука.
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
        // Склон позади героя выше, чем под ним: к посадке камера упёрлась бы в снег на всём ходу и резко клюнула вниз.
        // Поэтому она поднимается весь полёт, ровно настолько, чтобы коснуться вместе с героем, но не снега.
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
        // Обход и подъём меняют направление на камеру, а не расстояние до неё.
        let d = eye - pivot;
        let l = d.length().max(0.1);
        eye = pivot + d * (l.clamp(0.95 * arm, 1.06 * arm) / l);
        let d = eye - s.at;
        let l = d.length().max(0.1);
        // И не в зенит: как бы ни зажали стены и ветви, взгляд остаётся наклонным.
        let flat = Vec3::new(d.x, 0.0, d.z).normalize_or(back);
        let up = soft_cap((d.y / l).clamp(-1.0, 1.0).asin(), 0.90, 1.08);
        eye = s.at + (flat * up.cos() + Vec3::Y * up.sin()) * soft_cap(l, room, room - 0.4);
        // Последний рубеж: сначала мягко, вплотную к коре наверняка.
        let mut shove = Vec3::ZERO;
        for o in solid.near(eye) {
            if let Some((n, d)) = contact(o, eye, 0.60) {
                shove += n * d;
            }
        }
        eye += self.shove.step(shove, 16.0, 1.0, dt);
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

        // Горизонт с горами держится в верхней трети, а райдер не опускается ниже нижней:
        // на крутом склоне побеждает райдер, на пологом горизонт. При обзоре важен только райдер.
        let fov = self.fov.step(0.85 + taste.fov + if taste.still { 0.05 } else { 0.16 * smooth((speed - 6.0) / 22.0) }, 1.8, 1.0, dt);
        let half = (fov * 0.5).tan();
        let body = norm_or(pivot - eye, dir).y.clamp(-0.99, 0.99).asin();
        let sky = -(0.38 * half).atan();
        let low = body + (0.24 * half).atan();
        let k = 0.05;
        let aim = low - k * (1.0 + ((low - sky) / k).clamp(-20.0, 20.0).exp()).ln();
        let drop = lerp(-0.20 * half, (body - aim).clamp(-0.6, 0.6).tan(), free).clamp(-0.32 * half, -0.08 * half);
        let drop = self.drop.step(drop, 5.0, 1.0, dt);
        let lead = dir * ((0.6 + 0.05 * speed) * free);
        let to = Vec3::new(pivot.x + lead.x - eye.x, 0.0, pivot.z + lead.z - eye.z).normalize_or(dir) * body.cos() + Vec3::Y * body.sin();
        let look = gaze(to, 0.0, drop);

        // Последнее слово за рамкой: где бы ни оказались камера и райдер, он виден чуть ниже середины кадра.
        let c = s.at - eye;
        let (x, y) = seen(c, look);
        let full = 2.0 * half;
        let x = soft_cap(x.abs(), SIDE.0 * full, SIDE.1 * full).copysign(x);
        // Если камера смотрит круто вниз, доска торчит к ней: райдер стоит выше, чтобы её край не обрезался.
        let steep = 1.0 - 0.25 * smooth((-norm_or(c, dir).y - 0.34) / 0.16);
        let y = soft_cap(soft_cap(y, HIGH.0 * full, HIGH.1 * full), LOW.0 * steep * full, LOW.1 * steep * full);
        let look = gaze(c, x, y);
        // Крен едва заметен: сильнее уже укачивает.
        let roll = self.roll.step(if taste.still { 0.0 } else { (s.lean * 0.05 * free).clamp(-0.045, 0.045) }, 2.5, 1.0, dt);
        let up = Quat::from_axis_angle(look, roll) * Vec3::Y;
        View { eye, dir: look, up, fov }
    }
}
