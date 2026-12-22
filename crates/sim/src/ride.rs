//! Физика езды и полёта: доска как кант на снегу, райдер как масса на ногах-подвеске.
//!
//! Сила снега всегда направлена вдоль наклона тела, поэтому наклон и дуга согласованы физически:
//! игрок управляет наклоном, наклон требует боковой силы, кант её даёт, и траектория искривляется.
use crate::Input;
use crate::math::*;
use crate::obstacles::{Obstacles, contact};
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BOARD_SIDECUT_RADIUS, BOARD_WAIST};
use core3d::scene::World;

pub const G: f32 = 9.81;
pub const MASS: f32 = 82.0;
/// Длина ног (таз над доской): предел, спокойная стойка, присед.
pub const LEG_MAX: f32 = 0.86;
pub const LEG_RIDE: f32 = 0.71;
pub const LEG_TUCK: f32 = 0.54;
pub const LEG_LOAD: f32 = 0.47;
pub const LEG_MIN: f32 = 0.38;
/// Половина рабочего канта.
pub const HALF_EDGE: f32 = 0.60;
/// Предельный наклон тела в дуге при полном отклонении руля, рад.
const LEAN_MAX: f32 = 0.86;
const AIR_DENSITY: f32 = 1.05;

/// Снег под доской, сглаженный по времени.
#[derive(Clone, Copy, Default, Debug)]
pub struct Snow {
    pub groomed: f32,
    /// Глубина рыхлого снега, м.
    pub powder: f32,
    pub rock: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub time: f32,
    /// Прогноз времени до касания, м/с и нормаль склона в точке приземления.
    pub left: f32,
    pub total: f32,
    pub normal: Vec3,
    /// Набранный угол вращения и сальто, рад.
    pub spin: f32,
    pub flip: f32,
    /// Направление сальто: +1 вперёд, -1 назад, 0 нет.
    pub flip_dir: f32,
    pub flip_rate: f32,
    predict_in: u32,
    pub popped: bool,
}

#[derive(Clone, Debug)]
pub struct Ride {
    /// Центр доски на поверхности снега.
    pub pos: Vec3,
    pub vel: Vec3,
    /// Точка массы: на снегу над доской по нормали, в воздухе вдоль оси тела.
    pub mass: Vec3,
    /// Нормаль основания доски без закантовки.
    pub base: Vec3,
    pub base_rate: Vec3,
    /// Ось тела от доски к тазу.
    pub up: Vec3,
    pub up_v: Vec3,
    /// Направление носа доски.
    pub fwd: Vec3,
    /// Угловая скорость рыскания, + вправо по ходу.
    pub yaw_rate: f32,
    pub leg: f32,
    pub leg_v: f32,
    pub edge: S1,
    /// +1 едет носом вперёд, -1 свитч.
    pub dir: f32,
    /// Единичное направление движения вдоль склона.
    pub heading: Vec3,
    pub snow: Snow,
    pub load: f32,
    pub depth: f32,
    /// Скорость соскальзывания в сторону носков.
    pub skid: f32,
    /// Ускорение, которое сейчас даёт снег (для анимации), м/с².
    pub push: Vec3,
    pub path_rate: f32,
    pub parked: bool,
    pub flight: Option<Flight>,
    /// Сколько времени на снегу после последнего полёта.
    pub ground_time: f32,
    steer: f32,
    crouch: bool,
    /// Был ли разгон в приседе до прыжка: тогда «вперёд» не означает сальто.
    was_tucked: bool,
    pub crouch_time: f32,
    pub popping: f32,
    pop_steer: f32,
    pop_flip: f32,
    brake_side: f32,
    pub brake: f32,
    pub tuck: f32,
    spin_momentum: f32,
    /// Приземление, м/с, копится до конца кадра.
    pub impact: f32,
    /// Задел препятствие: импульс, который видит анимация.
    pub bump: Vec3,
}

pub enum Outcome {
    Riding,
    /// Упал: нормаль и сила удара (м/с).
    Crash(Vec3),
}

pub fn surface(world: &World, x: f32, z: f32) -> (Vec3, Vec3) {
    let (h, g) = world.near.bspline(core3d::glam::Vec2::new(x, z));
    (Vec3::new(x, h, z), Vec3::new(-g.x, 1.0, -g.y).normalize())
}

impl Ride {
    pub fn new(world: &World, at: Vec3, travel: Vec3, speed: f32) -> Self {
        let (pos, n) = surface(world, at.x, at.z);
        let heading = ortho(travel, n);
        let parked = speed < 0.3;
        // На старте доска стоит поперёк склона, райдер лицом вниз по спуску, на заднем канте.
        let fwd = if parked { Quat::from_axis_angle(n, 1.25) * heading } else { heading };
        let up = if parked { Vec3::Y } else { n };
        let leg = LEG_RIDE;
        let mut out = Self {
            pos,
            vel: heading * speed,
            mass: pos + n * leg * up.dot(n),
            base: n,
            base_rate: Vec3::ZERO,
            up,
            up_v: Vec3::ZERO,
            fwd,
            yaw_rate: 0.0,
            leg,
            leg_v: 0.0,
            edge: S1::default(),
            dir: 1.0,
            heading,
            snow: Snow::default(),
            load: 1.0,
            depth: 0.0,
            skid: 0.0,
            push: Vec3::ZERO,
            path_rate: 0.0,
            parked,
            flight: None,
            ground_time: 10.0,
            steer: 0.0,
            crouch: false,
            was_tucked: false,
            crouch_time: 0.0,
            popping: 0.0,
            pop_steer: 0.0,
            pop_flip: 0.0,
            brake_side: 0.0,
            brake: 0.0,
            tuck: 0.0,
            spin_momentum: 0.0,
            impact: 0.0,
            bump: Vec3::ZERO,
        };
        out.snow = out.sample_snow(world);
        if parked {
            out.edge.x = out.lean_roll();
        }
        out
    }

    /// Носки доски в плоскости склона.
    pub fn toe(&self) -> Vec3 {
        self.fwd.cross(self.base)
    }
    /// Наклон тела относительно нормали вокруг оси доски, + к носкам.
    pub fn lean_roll(&self) -> f32 {
        self.up.dot(self.toe()).atan2(self.up.dot(self.base))
    }
    pub fn speed(&self) -> f32 {
        self.vel.length()
    }

    fn sample_snow(&self, world: &World) -> Snow {
        let s = world.surface_at(self.pos.x, self.pos.z);
        Snow { groomed: s.groomed as f32 / 255.0, powder: s.powder as f32 / 255.0, rock: s.rock as f32 / 255.0 }
    }

    /// Инерция вращения вокруг оси тела: сгруппировался, крутится быстрее.
    fn spin_inertia(&self) -> f32 {
        lerp(2.2, 4.2, smooth((self.leg - 0.42) / 0.42))
    }

    pub fn step(&mut self, world: &World, obstacles: &Obstacles, input: &Input, dt: f32) -> Outcome {
        self.steer += (input.steer.clamp(-1.0, 1.0) - self.steer) * ease(16.0, dt);
        let pitch = input.pitch.clamp(-1.0, 1.0);
        let grounded = self.flight.is_none();
        // Пока заряжается прыжок, «назад» значит сальто, а не тормоз.
        let brake = if self.crouch || self.popping > 0.0 { 0.0 } else { (-pitch).max(0.0) };
        self.brake += (brake - self.brake) * ease(7.0, dt);
        self.tuck += (pitch.max(0.0) - self.tuck) * ease(5.0, dt);
        self.jump_state(input, pitch, grounded, dt);
        self.bump *= 1.0 - ease(6.0, dt);

        let mut out = if grounded { self.step_ground(world, input, dt) } else { self.step_air(world, input, dt) };
        if let Outcome::Riding = out {
            out = self.collide(world, obstacles);
        }
        out
    }

    fn jump_state(&mut self, input: &Input, pitch: f32, grounded: bool, dt: f32) {
        if input.jump && grounded {
            if !self.crouch {
                self.was_tucked = self.tuck > 0.4;
            }
            self.crouch = true;
            self.parked = false;
        }
        if self.crouch {
            self.crouch_time += dt;
            // Короткое нажатие всё равно успевает присесть, иначе толкаться не из чего.
            if !grounded {
                self.crouch = false;
                self.crouch_time = 0.0;
            } else if !input.jump && self.crouch_time > 0.12 {
                self.crouch = false;
                self.crouch_time = 0.0;
                self.popping = 0.34;
                self.pop_steer = self.steer;
                self.pop_flip = if pitch < -0.6 { -1.0 } else { 0.0 };
            }
        }
        self.popping = (self.popping - dt).max(0.0);
    }

    fn leg_target(&self) -> f32 {
        if self.crouch {
            return LEG_LOAD;
        }
        let lean = self.up.dot(self.base).clamp(0.3, 1.0).acos();
        let ride = lerp(LEG_RIDE, LEG_TUCK, smooth(self.tuck));
        // В глубокой дуге ноги согнуты сильнее, на заднем канте райдер «садится на стул».
        let heel = smooth(-self.lean_roll() / 0.8);
        ride - 0.05 * smooth(lean / 0.8) - 0.05 * heel + if self.parked { 0.09 } else { 0.0 }
    }

    fn step_ground(&mut self, world: &World, input: &Input, dt: f32) -> Outcome {
        self.ground_time += dt;
        let (_, n) = surface(world, self.pos.x, self.pos.z);
        let gn = G * n.y;
        let gt = n * gn - Vec3::Y * G;
        let slope = gt.length();
        let fall = if slope > 0.25 { gt / slope } else { self.heading };
        let vt = self.vel - n * self.vel.dot(n);
        let speed = vt.length();

        let s = self.sample_snow(world);
        let k = ease(9.0, dt);
        self.snow.groomed += (s.groomed - self.snow.groomed) * k;
        self.snow.powder += (s.powder - self.snow.powder) * k;
        self.snow.rock += (s.rock - self.snow.rock) * k;
        let snow = self.snow;

        // --- направление движения ---
        let moving = smooth((speed - 0.5) / 1.8);
        let slow_ref = if self.parked { self.heading } else { fall };
        let want = norm_or(vt * moving + slow_ref * (1.0 - moving) * 1.0, fall);
        let k = if speed > 2.5 { 1.0 } else { ease(4.0 + 20.0 * moving, dt) };
        self.heading = ortho(self.heading + (want - self.heading) * k, n);
        let e = self.heading;
        let right = e.cross(n);
        self.fwd = ortho(self.fwd, n);
        let along = self.fwd.dot(e);
        if along * self.dir < -0.2 {
            self.dir = -self.dir;
        }
        let f = self.fwd * self.dir;

        // --- намерение райдера: какое ускорение просить у снега ---
        let idle = self.steer.abs() < 0.12 && input.pitch < 0.15;
        if self.parked && !idle {
            self.parked = false;
        }
        if !self.parked && speed < 0.7 && self.brake > 0.3 {
            self.parked = true;
        }
        let edge = self.edge.x.abs();
        let grip = lerp(0.92, 1.05, snow.groomed) * lerp(1.0, 0.4, snow.rock);
        // Бесскользящая дуга: R = Rsc·cos(угла); перегруз прогибает доску чуть сильнее.
        let flex = 1.0 + 0.07 * (self.load - 1.0).clamp(-0.5, 2.0);
        let carve = flex / (BOARD_SIDECUT_RADIUS * edge.min(1.2).cos());
        // На малой скорости доску можно довернуть ногами со скольжением.
        let pivot = 1.0 + 1.6 * smooth((6.0 - speed) / 4.0);
        let limit = soft_min(gn * LEAN_MAX.tan() * lerp(1.0, 0.7, snow.rock), (speed * speed + 0.4) * carve * pivot);
        // В приседе перед прыжком руль в основном закручивает плечи, а не уводит с линии вылета.
        let shaped = self.steer * (0.6 + 0.4 * self.steer.abs()) * if self.crouch { 0.4 } else { 1.0 };
        let mut lat = shaped * limit;
        // Поворот от линии склона не уводит в гору: дуга сама переходит в траверс.
        let off = e.dot(fall.cross(n)).atan2(e.dot(fall));
        if lat * off > 0.0 {
            let w = smooth((off.abs() - 1.0) / 0.5) * smooth(slope / 1.5);
            let hold = (-gt.dot(right)).clamp(-limit, limit);
            lat = lerp(lat, hold, w);
        }
        let brake = 0.62 * gn * self.brake * smooth((speed - 0.2) / 1.6);
        let ask = if self.parked { -gt } else { right * lat - e * brake };
        self.lean_to(norm_or(n + ask / gn, n), 6.4, 0.92, dt);

        // --- что реально требует текущий наклон ---
        let lean = self.up / self.up.dot(n).max(0.3) - n;
        let lead = (self.up_v - n * self.up_v.dot(n)) * 0.07;
        let need = (lean + lead) * gn;
        let (lat, slow) = (need.dot(right), (-need.dot(e)).max(0.0) * smooth(self.brake * 5.0).max(if self.parked { 1.0 } else { 0.0 }));
        let toe = self.fwd.cross(n);

        // Закантовка: наклон плюс работа коленей и голеностопа, ведут кант раньше корпуса.
        let roll = ((lean + lead * 1.6).dot(toe)).atan();
        let extra = 0.13 * (roll / 0.3).tanh();
        self.edge.step((roll + extra).clamp(-1.15, 1.15), 17.0, 1.0, dt);
        let edge = self.edge.x;
        let mu = 0.07 + 0.10 * snow.powder + grip * edge.abs().min(1.15).tan();

        // --- курс доски ---
        let mut beta = f.dot(right).atan2(f.dot(e));
        beta = beta.clamp(-1.6, 1.6);
        if self.brake < 0.08 && !self.parked {
            self.brake_side = 0.0;
        } else if lat.abs() > 0.16 * gn && speed > 2.0 {
            // Рулит, не отпуская тормоз: доска перекладывается на нужный кант, как в связанных поворотах.
            self.brake_side = lat.signum();
        } else if self.brake_side == 0.0 {
            // Сторона торможения: куда уже повёрнута доска, а с прямой на задний кант, лицом вниз.
            self.brake_side = if lat.abs() > 0.12 * gn { lat.signum() } else if beta.abs() > 0.25 { beta.signum() } else { -self.dir };
        }
        // Угол увода, при котором кант держит полную силу: на вельвете почти чистый рез.
        let slip = lerp(0.105, 0.060, snow.groomed) + 0.05 * snow.rock;
        let ratio = (lat.abs() / (gn * mu)).min(0.94);
        let across = slow.atan2(lat.abs() + 0.08 * gn);
        let side = if self.brake_side != 0.0 { self.brake_side } else { lat.signum() };
        let mut aim = (slip * ratio.atanh() * lat.signum() + across * side).clamp(-1.5, 1.5);
        if self.parked {
            aim = beta;
        }
        let snow_push = self.push - n * self.push.dot(n);
        self.path_rate = if speed > 1.0 { (snow_push + gt).dot(right) / speed.max(2.0) } else { 0.0 };
        let max_rate = lerp(2.6, 5.5, smooth(speed / 5.0));
        let rate = (self.path_rate + 7.5 * (aim - beta)).clamp(-max_rate, max_rate);
        self.yaw_rate += (rate - self.yaw_rate) * ease(17.0, dt);
        if self.parked {
            self.yaw_rate *= 1.0 - ease(12.0, dt);
        }
        self.fwd = Quat::from_axis_angle(n, -self.yaw_rate * dt) * self.fwd;

        // --- опора: ноги как пружина с демпфером ---
        let cos = self.up.dot(n).max(0.35);
        let h = (self.mass - self.pos).dot(n);
        let vn = self.vel.dot(n);
        let (mut omega, mut zeta) = (9.5, 0.8);
        let target = self.leg_target();
        if self.ground_time < 0.7 {
            // После приземления тянемся вверх мягче, чтобы не подбрасывало.
            zeta = lerp(1.6, zeta, self.ground_time / 0.7);
            omega = lerp(7.5, omega, self.ground_time / 0.7);
        }
        let mut lift;
        if self.popping > 0.0 {
            let pop = lerp(15.5, 12.0, self.snow.powder * (1.0 - self.snow.groomed));
            lift = if vn < 3.3 { gn + pop * smooth((0.34 - self.popping) / 0.05) } else { gn };
        } else {
            lift = gn + omega * omega * (target * cos - h) - 2.0 * zeta * omega * vn;
        }
        lift = lift.clamp(0.0, 5.2 * G);
        let leg = h / cos;
        if leg < LEG_MIN + 0.05 {
            // Глубокий присед упирается, но не пружинит обратно: мышцы гасят удар, а не возвращают его.
            let stiff = if vn < 0.0 { 2200.0 } else { 150.0 };
            lift = (lift + (LEG_MIN + 0.05 - leg) * stiff * cos - vn.min(0.0) * 25.0).min(16.0 * G);
        }
        let load = lift / gn;

        // --- силы снега ---
        let vf = self.vel.dot(self.fwd);
        let slide = self.vel.dot(toe);
        // Кант держит, когда тело с внутренней стороны; обратный кант просто скользит, не ловится.
        let right_edge = smooth(0.5 - slide * edge * 4.0);
        let held = mu * lerp(0.3, 1.0, right_edge);
        let stiff = (slide / (slip * speed.max(3.0))).tanh();
        let mut push = toe * (-lift * held * stiff);

        // Всплытие: на малой скорости доска тонет, на большой глиссирует.
        let float = 1.0 / (1.0 + (speed / 7.5).powi(2));
        let sink = snow.powder * (0.06 + 0.30 * float) * load.min(2.5).sqrt() + 0.012 * edge.abs() * load.min(3.0);
        self.depth += (sink - self.depth) * ease(20.0, dt);
        let glide = 0.040 + 0.022 * snow.powder.min(0.6) + 0.35 * snow.rock + 0.018 * edge.abs();
        let plough = snow.powder * (0.16 * float + 0.045) * smooth(speed / 2.0);
        let rub = (lift * (glide + plough)).min(vf.abs() / dt);
        push -= self.fwd * (rub * vf.signum());

        // Воздух: присед уменьшает площадь; у предела скорости куртку раздувает.
        let area = lerp(0.62, 0.36, smooth(self.tuck)) - 0.05 * smooth(edge.abs());
        let over = (speed - 25.0).max(0.0);
        let air = 0.5 * AIR_DENSITY * area / MASS * speed * speed + 0.10 * over * over;
        let mut acc = gt + push - e * air;
        // С места райдер подталкивается корпусом: и старт бодрее, и на ровном не застрять.
        if !self.parked && self.brake < 0.1 && speed < 5.0 {
            acc += f * (1.9 * (1.0 - speed / 5.0) * smooth(f.dot(e)));
        }
        self.push = push + n * lift;
        // Полная реакция снега, а не только нормальная: в дуге райдера вжимает сильнее веса.
        self.load += (self.push.length() / G - self.load) * ease(60.0, dt);
        self.skid = slide;
        if self.parked {
            acc = Vec3::ZERO;
        }
        self.vel += (acc + n * (lift - gn)) * dt;
        if self.parked {
            // Стоит на канте: трение покоя.
            let hold = ease(14.0, dt);
            let vn = self.vel.dot(n);
            self.vel -= (self.vel - n * vn) * hold;
            self.push = -gt + n * lift;
            self.skid *= 0.5;
        }

        // --- перенос и контакт ---
        self.mass += self.vel * dt;
        let mut foot = self.mass - n * h;
        let (mut p, mut m) = surface(world, foot.x, foot.z);
        for _ in 0..2 {
            let d = self.mass - p;
            foot = p + (d - m * d.dot(m));
            (p, m) = surface(world, foot.x, foot.z);
        }
        let h = (self.mass - p).dot(m);
        self.pos = p;
        self.follow_base(m, 32.0, dt);
        let leg = h / self.up.dot(m).max(0.35);
        self.leg_v = (leg - self.leg) / dt;
        self.leg = leg;
        if leg < 0.16 {
            // Ноги сложились полностью: удар сильнее, чем можно отработать.
            self.mass += m * (0.16 - leg);
            let vn = self.vel.dot(m).min(0.0);
            self.vel -= m * vn;
            self.leg = 0.16;
            self.leg_v = 0.0;
        }
        if leg > LEG_MAX && self.vel.dot(m) > 0.0 {
            self.take_off(world, input);
        }
        Outcome::Riding
    }

    /// Поворот оси тела к цели: пружина на сфере, угловая скорость непрерывна.
    fn lean_to(&mut self, target: Vec3, omega: f32, zeta: f32, dt: f32) {
        let k = omega * omega * dt;
        self.up_v = (self.up_v + (target - self.up) * k) / (1.0 + 2.0 * zeta * omega * dt + k * dt);
        self.up_v = self.up_v.clamp_length_max(5.0);
        let up = (self.up + self.up_v * dt).normalize();
        self.up_v -= up * self.up_v.dot(up);
        self.up = up;
    }

    /// Основание доски догоняет нормаль склона быстро, но без скачка.
    fn follow_base(&mut self, n: Vec3, rate: f32, dt: f32) {
        let mut s = S3 { x: self.base, v: self.base_rate };
        s.step(n, rate, 1.0, dt);
        s.v = s.v.clamp_length_max(9.0);
        self.base = norm_or(self.base + s.v * dt, n);
        self.base_rate = s.v - self.base * s.v.dot(self.base);
        self.fwd = ortho(self.fwd, self.base);
    }

    fn take_off(&mut self, world: &World, input: &Input) {
        self.mass = self.pos + self.up * self.leg;
        let (left, normal, _) = self.predict(world);
        let popped = self.popping > 0.0 || self.pop_flip != 0.0;
        let mut fl = Flight {
            time: 0.0,
            left,
            total: left,
            normal,
            spin: 0.0,
            flip: 0.0,
            flip_dir: 0.0,
            flip_rate: 0.0,
            predict_in: 0,
            popped,
        };
        // Вращение закручено ещё на снегу: руль в момент толчка задаёт момент импульса.
        let wind = if popped { self.pop_steer } else { 0.0 };
        self.yaw_rate = self.yaw_rate.clamp(-2.0, 2.0);
        if left > 0.45 && wind.abs() > 0.3 {
            self.yaw_rate += 4.2 * wind;
        }
        if left > 1.05 {
            if popped && self.pop_flip < 0.0 {
                fl.flip_dir = -1.0;
            } else if popped && input.pitch > 0.6 && !self.was_tucked {
                // «Вперёд» нажали уже в приседе: это сальто, а не разгон.
                fl.flip_dir = 1.0;
            }
        }
        self.pop_flip = 0.0;
        self.spin_momentum = self.yaw_rate * self.spin_inertia();
        self.crouch = false;
        self.crouch_time = 0.0;
        self.parked = false;
        self.load = 0.0;
        self.push = Vec3::ZERO;
        self.flight = Some(fl);
    }

    /// Баллистический прогноз: время до касания, нормаль и скорость в точке приземления.
    pub fn predict(&self, world: &World) -> (f32, Vec3, Vec3) {
        let feet = self.mass - self.base * 0.74;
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
        let p = feet + self.vel * t;
        (t.max(0.02), world.normal(p.x, p.z), self.vel - Vec3::Y * (G * t))
    }

    fn step_air(&mut self, world: &World, input: &Input, dt: f32) -> Outcome {
        let mut fl = self.flight.unwrap();
        fl.time += dt;
        fl.left -= dt;
        if fl.predict_in == 0 {
            let (left, normal, _) = self.predict(world);
            fl.left = left;
            fl.normal = normal;
            fl.total = fl.time + left;
            fl.predict_in = 6;
        }
        fl.predict_in -= 1;

        // Баллистика точная, воздух тормозит слегка.
        let speed = self.vel.length();
        let acc = -Vec3::Y * G - self.vel * (0.5 * AIR_DENSITY * 0.5 / MASS * speed);
        self.mass += self.vel * dt + acc * (0.5 * dt * dt);
        self.vel += acc * dt;
        let e = norm_or(Vec3::new(self.vel.x, 0.0, self.vel.z), self.heading);
        self.heading = ortho(e, self.base);

        // --- сальто ---
        let n_land = norm_or(fl.normal * 0.85 + Vec3::Y * 0.15, Vec3::Y);
        let mut flipping = false;
        if fl.flip_dir == 0.0 && fl.time < 0.3 && fl.left > 1.05 && input.pitch.abs() > 0.75 && !self.was_tucked && fl.popped {
            fl.flip_dir = input.pitch.signum();
        }
        if fl.flip_dir != 0.0 && fl.flip < std::f32::consts::TAU {
            flipping = true;
            let rem = std::f32::consts::TAU - fl.flip;
            let want = (rem / (fl.left - 0.16).max(0.10)).clamp(0.8, 8.5).min(0.6 + rem * 7.0);
            fl.flip_rate += (want - fl.flip_rate) * ease(9.0, dt);
            let da = (fl.flip_rate * dt).min(rem);
            fl.flip += da;
            let axis = Vec3::Y.cross(e) * fl.flip_dir;
            let q = Quat::from_axis_angle(axis, da);
            self.up = q * self.up;
            self.base = q * self.base;
            self.fwd = q * self.fwd;
            self.up_v = q * self.up_v;
            self.base_rate = q * self.base_rate;
        }

        // --- вращение вокруг оси тела ---
        let inertia = self.spin_inertia();
        self.yaw_rate = self.spin_momentum / inertia;
        let flat = ortho(e, self.base);
        let f = self.fwd;
        let beta = f.dot(flat.cross(self.base)).atan2(f.dot(flat));
        let pi = std::f32::consts::PI;
        let settle = fl.left - 0.10;
        let steer = if fl.total > 0.5 { self.steer } else { 0.0 };
        // Куда довернётся доска к касанию, если ничего не менять, и ближайшее ровное положение.
        let end = beta + self.yaw_rate * settle.max(0.0);
        let mut goal = (end / pi).round() * pi;
        if steer.abs() > 0.3 && (goal - end) * steer < -0.7 && fl.left > 0.35 {
            goal += pi * steer.signum();
        }
        let guided = ((goal - beta) / settle.max(0.08)).clamp(-9.0, 9.0);
        let free = if steer.abs() > 0.2 { steer * 6.6 } else { self.yaw_rate };
        let spinning = self.yaw_rate.abs() > 1.5 || steer.abs() > 0.2;
        let help = if spinning { smooth((0.75 - fl.left) / 0.45) } else { 1.0 };
        let want = lerp(free, guided, help);
        // Доворот корпусом и руками: конечный момент, не мгновенная скорость.
        let torque = lerp(11.0, 34.0, help);
        self.yaw_rate += (want - self.yaw_rate).clamp(-torque * dt, torque * dt);
        self.spin_momentum = self.yaw_rate * inertia;
        fl.spin += self.yaw_rate * dt;
        // Тело и доска крутятся как целое вокруг оси тела.
        let q = Quat::from_axis_angle(self.up, -self.yaw_rate * dt);
        self.fwd = q * self.fwd;
        self.base = q * self.base;
        self.base_rate = q * self.base_rate;

        // --- положение тела к приземлению ---
        if !flipping {
            let near = smooth((0.7 - fl.left) / 0.6);
            let omega = lerp(2.6, 9.0, near);
            self.lean_to(norm_or(n_land + Vec3::Y * 0.25 * (1.0 - near), Vec3::Y), omega, 1.0, dt);
            // Доска в полёте смотрит вдоль траектории, к касанию ложится на склон.
            let path = ortho(Vec3::Y, norm_or(self.vel, e));
            let n = norm_or(path * 0.6 * (1.0 - near) + n_land * (0.4 + near), n_land);
            self.follow_base(n, lerp(5.0, 15.0, near), dt);
        }
        self.fwd = ortho(self.fwd, self.base);
        self.edge.step(self.lean_roll() * 0.6, 8.0, 1.0, dt);

        // --- ноги ---
        let reach = smooth((0.42 - fl.left) / 0.30);
        let tucked = if input.grab && fl.left > 0.32 { 0.37 } else if flipping { 0.46 } else { lerp(0.66, 0.54, smooth(fl.total / 0.9)) };
        let mut leg = S1 { x: self.leg, v: self.leg_v };
        leg.step(lerp(tucked, 0.79, reach), 9.0, 1.0, dt);
        self.leg = leg.x.clamp(0.34, LEG_MAX);
        self.leg_v = leg.v;
        self.pos = self.mass - self.up * self.leg;
        self.depth *= 1.0 - ease(20.0, dt);
        self.skid = self.vel.dot(self.toe());
        self.path_rate *= 1.0 - ease(4.0, dt);
        self.flight = Some(fl);

        // --- касание ---
        let (s, n) = surface(world, self.pos.x, self.pos.z);
        let gap = (self.pos - s).dot(n);
        if gap <= 0.0 && self.vel.dot(n) < 0.0 { self.touch_down(world, fl, s, n) } else { Outcome::Riding }
    }

    fn touch_down(&mut self, world: &World, fl: Flight, at: Vec3, n: Vec3) -> Outcome {
        let hit = -self.vel.dot(n);
        let tilt = self.up.dot(n);
        let flat = self.base.dot(n);
        let unfinished = fl.flip_dir != 0.0 && fl.flip < 5.4;
        self.flight = None;
        self.ground_time = 0.0;
        self.impact = self.impact.max(hit);
        self.pos = at;
        self.mass = at + n * (self.leg * tilt.max(0.35));
        self.snow = self.sample_snow(world);
        let v = self.vel + n * hit;
        self.heading = ortho(norm_or(v, self.heading), n);
        let fwd = ortho(self.fwd, n);
        let along = fwd.dot(self.heading);
        self.dir = if along < 0.0 { -1.0 } else { 1.0 };
        self.popping = 0.0;
        self.brake_side = 0.0;
        // Рыхлый снег прощает больше.
        let limit = 10.5 + 3.0 * self.snow.powder;
        if hit > limit || tilt < 0.5 || flat < 0.4 || unfinished || (along.abs() < 0.42 && v.length() > 8.0) {
            return Outcome::Crash(n * hit.min(4.0));
        }
        // Доска поперёк скорости скребёт, пока не выправится.
        self.vel -= v * (0.22 * (1.0 - along * along));
        self.yaw_rate = self.yaw_rate.clamp(-3.0, 3.0);
        Outcome::Riding
    }

    fn collide(&mut self, world: &World, obstacles: &Obstacles) -> Outcome {
        let body = self.pos + self.up * (self.leg + 0.12);
        let shin = self.pos + self.up * 0.30;
        for (p, r) in [(body, 0.36), (shin, 0.24)] {
            for c in obstacles.near(p) {
                let Some((n, depth)) = contact(c, p, r) else { continue };
                let vn = -self.vel.dot(n);
                self.mass += n * depth;
                self.pos += n * depth;
                if vn <= 0.0 {
                    continue;
                }
                let speed = self.vel.length();
                if n.y < 0.6 && vn > 4.5 && vn > 0.5 * speed {
                    return Outcome::Crash(n * vn);
                }
                // Скользящий удар: гасим встречную составляющую, чуть отталкиваемся, теряем немного хода.
                self.vel += n * (vn * 1.25);
                self.vel *= 1.0 - (0.025 * vn).min(0.25);
                self.bump += n * vn;
            }
        }
        if self.flight.is_none() {
            // Отвод вбок уводит доску с поверхности: возвращаем её на снег.
            let (p, n) = surface(world, self.pos.x, self.pos.z);
            self.mass = p + n * (self.mass - self.pos).dot(n);
            self.pos = p;
        }
        Outcome::Riding
    }

    /// Рабочий кант в мире: (хвост, нос).
    pub fn edge_line(&self) -> (Vec3, Vec3) {
        let side = if self.edge.x >= 0.0 { 1.0 } else { -1.0 };
        let across = self.toe() * (side * BOARD_WAIST * 0.53);
        (self.pos + across - self.fwd * HALF_EDGE, self.pos + across + self.fwd * HALF_EDGE)
    }
}
