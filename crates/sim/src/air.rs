//! Полёт: баллистика центра масс и вращение с сохранением момента импульса.
//!
//! Сальто, бочка и всё между ними это один момент импульса с горизонтальной осью. Райдер управляет
//! группировкой: колени к груди уменьшают инерцию и ускоряют вращение, раскрытие его тормозит.
//! Раскрывается он с таким расчётом, чтобы ноги оказались под ним как раз к снегу.
use crate::Input;
use crate::math::*;
use crate::ride::{AIR_DENSITY, G, LEG_MAX, MASS, Outcome, Ride, surface};
use core3d::glam::{Quat, Vec3};
use core3d::scene::World;
use std::f32::consts::{PI, TAU};

/// Полёт короче этого не даёт докрутить оборот, поэтому тот и не начинается.
const ROUND: f32 = 0.84;
/// Лыжнику нужен полёт на целый оборот вокруг себя: пятками вперёд он не садится.
const FULL_TURN: f32 = 0.95;
/// Момент инерции поперёк тела, кг·м²: в плотной группировке и раскрывшись.
const TIGHT: f32 = 6.0;
const OPEN: f32 = 15.0;
/// Высота таза над доской в этих двух позах.
const TUCKED: f32 = 0.42;
const SPREAD: f32 = 0.79;
/// Самый большой момент импульса, на который хватает толчка и рук, кг·м²/с.
const MOMENTUM: f32 = 74.0;
/// На двойное райдер выкладывается целиком.
const UTMOST: f32 = 90.0;
/// Последняя часть оборота, которую проходят уже раскрывшись, рад.
const UNFOLD: f32 = 1.2;
/// Центр масс выше таза: сгруппированное тело крутится вокруг живота, а не вокруг доски.
const BELLY: f32 = 0.14;
/// Недокрут, который ещё можно вытянуть приседом, рад. Дальше падение.
const SAVE: f32 = 0.95;
const CLEAN: f32 = 0.62;

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub time: f32,
    /// Прогноз времени до касания и нормаль склона в точке приземления.
    pub left: f32,
    pub total: f32,
    pub normal: Vec3,
    /// Набранные углы, рад: вокруг оси тела, сальто (+ вперёд), бочка (+ вправо).
    pub spin: f32,
    pub flip: f32,
    pub roll: f32,
    /// Момент импульса сальто или бочки, мировые оси. Ноль, если тело не переворачивается.
    pub momentum: Vec3,
    /// Угловая скорость переворота, рад/с.
    pub whirl: Vec3,
    /// Пройдено в этом перевороте и осталось до положения ногами к снегу, рад.
    pub turned: f32,
    pub rem: f32,
    /// Сколько оборотов задумано.
    pub goal: f32,
    /// Насколько плотно сгруппирован, 0..1.
    pub tuck: f32,
    pub popped: bool,
    /// Где коснётся снега.
    pub spot: Vec3,
    /// Ход в момент отрыва: относительно него считаются «вперёд» и «вправо».
    travel: Vec3,
    /// Угол доски к ходу в момент отрыва.
    beta: f32,
    /// Знаки клавиш, которые нажаты уже для трюка (сальто, бочка).
    keys: [f32; 2],
    /// Клавиша была зажата ещё на снегу и трюком не считается, пока её не отпустят.
    stale: [bool; 2],
    predict_in: u32,
    /// Угол доски к ходу, с которым решено приземляться.
    face: Option<f32>,
}
impl Flight {
    pub fn flipping(&self) -> bool {
        self.momentum != Vec3::ZERO
    }
    /// Ось, которую просят клавиши.
    fn asked(&self) -> Vec3 {
        norm_or(Vec3::Y.cross(self.travel) * self.keys[0] + self.travel * self.keys[1], Vec3::ZERO)
    }
}

/// Момент инерции при такой высоте таза и обратно.
fn inertia(leg: f32) -> f32 {
    lerp(TIGHT, OPEN, ((leg - TUCKED) / (SPREAD - TUCKED)).clamp(0.0, 1.0))
}

/// Угол вокруг `axis`, на который надо повернуть `a`, чтобы он смотрел как `b`, -π..π.
fn around(axis: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (a, b) = (a - axis * a.dot(axis), b - axis * b.dot(axis));
    axis.dot(a.cross(b)).atan2(a.dot(b))
}

impl Ride {
    /// Момент инерции вокруг оси тела: сгруппировался, крутится быстрее.
    fn spin_inertia(&self) -> f32 {
        lerp(2.2, 4.2, smooth((self.leg - 0.42) / 0.42))
    }

    pub(crate) fn take_off(&mut self, world: &World, input: &Input) {
        self.mass = self.pos + self.up * self.leg;
        let (left, normal, spot) = self.predict(world, self.base);
        let popped = self.popping > 0.0;
        let travel = norm_or(Vec3::new(self.vel.x, 0.0, self.vel.z), self.heading);
        let held = [input.pitch, input.roll].map(|v| if v.abs() > 0.6 { v.signum() } else { 0.0 });
        // Клавиша, нажатая во время заряда прыжка, это трюк; разгон или тормоз, с которым въехал на трамплин, нет.
        let stale = [held[0] != 0.0 && !(popped && (held[0] < 0.0 || !self.was_tucked)), false];
        let mut fl = Flight {
            time: 0.0,
            left,
            total: left,
            normal,
            spin: 0.0,
            flip: 0.0,
            roll: 0.0,
            momentum: Vec3::ZERO,
            whirl: Vec3::ZERO,
            turned: 0.0,
            rem: 0.0,
            goal: 0.0,
            tuck: 0.0,
            popped,
            spot,
            travel,
            beta: 0.0,
            keys: [if stale[0] { 0.0 } else { held[0] }, held[1]],
            stale,
            predict_in: 0,
            face: None,
        };
        // Клавишу могли отпустить вместе с прыжком: замах сделан, трюк состоится.
        for (k, v) in fl.keys.iter_mut().zip(self.pop_trick) {
            if *k == 0.0 && popped {
                *k = v;
            }
        }
        self.pop_trick = [0.0; 2];
        // Вращение закручено ещё на снегу: руль в момент толчка задаёт момент импульса.
        let wind = if popped { self.pop_steer } else { 0.0 };
        self.yaw_rate = self.yaw_rate.clamp(-2.0, 2.0);
        if left > if self.ski { FULL_TURN } else { 0.45 } && wind.abs() > 0.3 {
            self.yaw_rate += 4.2 * wind * smooth((left - 0.35) / 0.4);
        }
        let axis = fl.asked();
        if popped && left > ROUND && axis != Vec3::ZERO {
            // Толчок ровно такой, чтобы хватило на оборот в средней группировке.
            fl.start(axis, (1.25 * TIGHT * (TAU - UNFOLD) + OPEN * UNFOLD) / (left - 0.1));
        }
        self.spin_momentum = self.yaw_rate * self.spin_inertia();
        self.crouch = false;
        self.crouch_time = 0.0;
        self.parked = false;
        self.load = 0.0;
        self.push = Vec3::ZERO;
        let e = ortho(travel, self.base);
        fl.beta = self.fwd.dot(e.cross(self.base)).atan2(self.fwd.dot(e));
        self.flight = Some(fl);
    }

    /// Баллистический прогноз: время до касания, нормаль и точка приземления. `up` где будут ноги.
    fn predict(&self, world: &World, up: Vec3) -> (f32, Vec3, Vec3) {
        let feet = self.mass - up * 0.74;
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
        let p = feet + self.vel * t - Vec3::Y * (0.5 * G * t * t);
        (t.max(0.02), world.normal(p.x, p.z), p)
    }

    pub(crate) fn step_air(&mut self, world: &World, input: &Input, dt: f32) -> Outcome {
        let mut fl = self.flight.unwrap();
        fl.time += dt;
        fl.left -= dt;
        if fl.predict_in == 0 {
            (fl.left, fl.normal, fl.spot) = self.predict(world, if fl.flipping() { fl.normal } else { self.base });
            fl.total = fl.time + fl.left;
            fl.predict_in = 6;
        }
        fl.predict_in -= 1;
        for (i, v) in [input.pitch, input.roll].into_iter().enumerate() {
            fl.stale[i] &= v.abs() > 0.4;
            let hold = v.abs() > 0.6 && !fl.stale[i] && !(i == 0 && input.grab && !fl.flipping());
            fl.keys[i] = if hold { v.signum() } else { 0.0 };
        }

        // Баллистика точная, воздух тормозит слегка.
        let speed = self.vel.length();
        let acc = -Vec3::Y * G - self.vel * (0.5 * AIR_DENSITY * 0.5 / MASS * speed);
        self.mass += self.vel * dt + acc * (0.5 * dt * dt);
        self.vel += acc * dt;
        let e = norm_or(Vec3::new(self.vel.x, 0.0, self.vel.z), self.heading);
        self.heading = ortho(e, if fl.flipping() { Vec3::Y } else { self.base });

        // --- переворот ---
        let n_land = norm_or(fl.normal * 0.85 + Vec3::Y * 0.15, Vec3::Y);
        let axis = fl.asked();
        if !fl.flipping() && axis != Vec3::ZERO && fl.left > ROUND + 0.10 {
            fl.start(axis, 8.0);
        }
        let turning = fl.flipping();
        if turning {
            self.tumble(&mut fl, axis, n_land, dt);
        }

        // --- вращение вокруг оси тела ---
        let spin_i = self.spin_inertia();
        self.yaw_rate = self.spin_momentum / spin_i;
        // Вверх ногами курс доски не измерить: там он считается от угла на отрыве.
        let beta = if fl.flipping() {
            fl.beta + fl.spin
        } else {
            let flat = ortho(e, self.base);
            self.fwd.dot(flat.cross(self.base)).atan2(self.fwd.dot(flat))
        };
        let settle = fl.left - 0.10;
        let steer = if fl.total > 0.5 { self.steer } else { 0.0 };
        // Куда довернётся доска к касанию, если ничего не менять, и ближайшее ровное положение.
        let end = beta + self.yaw_rate * settle.max(0.0);
        let near = |g: f32| g + ((beta - g) / TAU).round() * TAU;
        let goal = match fl.face.map(near) {
            // Решено, какой стороной садиться: на полпути между двумя не мечется.
            Some(g) if steer.abs() < 0.3 && (g - beta).abs() < if self.ski { 4.6 } else { 2.4 } => g,
            _ if self.ski => self.ski_goal(&fl, beta, settle, steer),
            _ => {
                let g = (end / PI).round() * PI;
                if steer.abs() > 0.3 && (g - end) * steer < -0.7 && fl.left > 0.35 { g + PI * steer.signum() } else { g }
            }
        };
        fl.face = (fl.left < 0.6).then_some(goal);
        let guided = ((goal - beta) / settle.max(0.08)).clamp(-9.0, 9.0);
        let free = if steer.abs() > 0.2 { steer * 6.6 } else { self.yaw_rate };
        let spinning = self.yaw_rate.abs() > 1.5 || steer.abs() > 0.2;
        let mut help = if spinning { smooth((0.75 - fl.left) / 0.45) } else { 1.0 };
        let mut want = lerp(free, guided, help);
        if self.ski && !fl.flipping() && fl.total < FULL_TURN && (goal - beta).abs() < 2.0 {
            // На оборот высоты нет: лыжи поперёк и обратно.
            let shifty = 0.75 * steer * smooth((fl.left - 0.22) / 0.25);
            want = ((goal + shifty - beta) * 8.5).clamp(-6.0, 6.0);
            help = 1.0;
        }
        // Доворот корпусом и руками: конечный момент, не мгновенная скорость.
        let torque = lerp(11.0, 34.0, help);
        self.yaw_rate += (want - self.yaw_rate).clamp(-torque * dt, torque * dt);
        self.spin_momentum = self.yaw_rate * spin_i;
        fl.spin += self.yaw_rate * dt;
        // Тело и доска крутятся как целое вокруг оси тела.
        let q = Quat::from_axis_angle(self.up, -self.yaw_rate * dt);
        self.fwd = q * self.fwd;
        self.base = q * self.base;
        self.base_rate = q * self.base_rate;

        // --- положение тела к приземлению ---
        if !turning {
            let near = smooth((0.7 - fl.left) / 0.6);
            let omega = lerp(2.6, 9.0, near) + 5.0 * (fl.goal.min(1.0)) * near;
            // В коротком полёте клавиши только чуть наклоняют тело: стиль, а не трюк.
            let style = (Vec3::Y.cross(fl.travel) * fl.keys[0] + fl.travel * fl.keys[1]).cross(Vec3::Y) * (0.22 * (1.0 - near));
            self.lean_to(norm_or(n_land + style + Vec3::Y * 0.25 * (1.0 - near), Vec3::Y), omega, 1.0, 9.0, dt);
            // Доска в полёте смотрит вдоль траектории, к касанию ложится на склон.
            let path = ortho(Vec3::Y, norm_or(self.vel, e));
            let n = norm_or(path * 0.6 * (1.0 - near) + n_land * (0.4 + near) + style * 0.7, n_land);
            self.follow_base(n, lerp(5.0, 15.0, near), dt);
        }
        self.fwd = ortho(self.fwd, self.base);
        self.edge.step(self.lean_roll() * 0.6, 8.0, 1.0, dt);

        // --- ноги ---
        let reach = smooth((0.42 - fl.left) / 0.30);
        let tucked = if fl.flipping() {
            lerp(SPREAD, TUCKED, fl.tuck)
        } else if input.grab && fl.left > 0.32 {
            0.37
        } else {
            lerp(0.66, 0.54, smooth(fl.total / 0.9))
        };
        let mut leg = S1 { x: self.leg, v: self.leg_v };
        leg.step(lerp(tucked, SPREAD, if fl.flipping() { 0.0 } else { reach }), if fl.flipping() { 13.0 } else { 9.0 }, 1.0, dt);
        // Ноги складываются к животу, а не живот к ногам: центр масс остаётся на своей дуге.
        let share = if fl.flipping() { 0.35 } else { 0.0 };
        let x = leg.x.clamp(0.34, LEG_MAX);
        self.mass += self.up * ((x - self.leg) * share);
        self.leg = x;
        self.leg_v = leg.v;
        self.pos = self.mass - self.up * self.leg;
        self.depth *= 1.0 - ease(20.0, dt);
        self.skid = self.vel.dot(self.toe());
        self.path_rate *= 1.0 - ease(4.0, dt);
        self.flight = Some(fl);

        // --- касание ---
        let (s, n) = surface(world, self.pos.x, self.pos.z);
        let gap = (self.pos - s).dot(n);
        if gap <= 0.0 && self.vel.dot(n) < 0.0 {
            return self.touch_down(world, fl, s, n);
        }
        // Вверх ногами снега первой касается голова.
        let (b, n) = surface(world, self.mass.x, self.mass.z);
        if fl.flipping() && (self.mass - b).dot(n) < 0.42 && self.up.dot(n) < 0.3 {
            self.flight = None;
            return Outcome::Crash(n * (-self.vel.dot(n)).clamp(0.5, 4.0));
        }
        Outcome::Riding
    }

    /// Шаг сальто или бочки: сколько крутить, как плотно группироваться, когда раскрываться.
    fn tumble(&mut self, fl: &mut Flight, asked: Vec3, n_land: Vec3, dt: f32) {
        let mut axis = fl.momentum.normalize();
        let held = asked.dot(axis) > 0.6;
        // Пока тело ещё почти прямо, ось можно сменить на другую или наклонить: из сальто в корк.
        if asked != Vec3::ZERO && !held && fl.turned < 0.9 {
            axis = norm_or(axis + (asked - axis) * ease(14.0, dt), asked);
            axis = norm_or(Vec3::new(axis.x, 0.0, axis.z), asked);
        }
        let mut l = fl.momentum.length();
        let ready = fl.left - 0.08;
        // До положения ногами к снегу; полных оборотов столько, сколько задумано.
        let gap = around(axis, self.up, n_land);
        let rem = |goal: f32| {
            let plan = goal * TAU - fl.turned;
            gap + ((plan - gap) / TAU).round() * TAU
        };
        if held && fl.turned > 1.6 {
            // Клавишу так и не отпустили: крутим, пока хватает высоты.
            let more = rem(fl.goal + 1.0);
            if (UNFOLD * OPEN + (more - UNFOLD) * TIGHT) / UTMOST < ready - 0.06 {
                fl.goal += 1.0;
            }
        } else if fl.goal > 1.0 {
            // Отпустил: достаточно ближайшего оборота, если в него ещё можно вписаться.
            let less = rem(fl.goal - 1.0);
            if less > 0.16 * fl.whirl.length() && less > 0.4 {
                fl.goal -= 1.0;
            }
        }
        let most = if fl.goal > 1.0 { UTMOST } else { MOMENTUM };
        let quick = most / TIGHT;
        let rem = rem(fl.goal);
        fl.rem = rem.max(0.0);

        // Время на оставшийся путь известно, момент известен: отсюда нужная инерция, то есть группировка.
        let t = (ready * 0.94).max(0.04);
        let rest = (rem - UNFOLD).max(0.0);
        let last = rem.clamp(0.0, UNFOLD) * OPEN;
        let need = if rest > 0.02 { (l * t - last) / rest } else { OPEN };
        // Рук и корпуса хватает немного подправить и сам момент.
        let aim = if need < TIGHT * 1.08 {
            (TIGHT * 1.08 * rest + last) / t
        } else if need > 1.7 * TIGHT && rest > 0.02 {
            (1.7 * TIGHT * rest + last) / t
        } else if rest <= 0.02 {
            (last / t).min(l)
        } else {
            l
        };
        let force = if held || fl.turned < 0.6 { 190.0 } else { 80.0 };
        l = (l + (aim - l).clamp(-0.5 * force * dt, force * dt)).min(most.max(l));
        let tight = 1.0 - (need.clamp(TIGHT, OPEN) - TIGHT) / (OPEN - TIGHT);
        // Сначала вытянулся и замахнулся, потом колени к груди.
        fl.tuck = tight * smooth((fl.turned + 0.15) / 0.5);

        let rate = (l / inertia(self.leg)).min(quick);
        let da = rate * dt;
        fl.momentum = axis * l;
        fl.whirl = axis * rate;
        fl.turned += da;
        let side = Vec3::Y.cross(fl.travel);
        // Косая ось это оба трюка сразу, поэтому доли считаются по большей.
        let (f, r) = (axis.dot(side), axis.dot(fl.travel));
        let top = f.abs().max(r.abs());
        fl.flip += da * f / top;
        fl.roll += da * r / top;
        let q = Quat::from_axis_angle(axis, da);
        let up = q * self.up;
        self.mass += (self.up - up) * BELLY;
        self.up = up;
        self.base = q * self.base;
        self.fwd = q * self.fwd;
        self.up_v = fl.whirl.cross(self.up);
        self.base_rate = fl.whirl.cross(self.base);

        // Ноги почти под телом: остаток вращения гасят корпус и посадка. Помощь у самого снега щедрее.
        if fl.turned > 2.0 && rem < if fl.left < 0.30 { 0.72 } else { 0.30 } {
            // Недостающие градусы доберёт посадка: оборот засчитан целиком.
            let rest = (fl.goal * TAU - fl.turned).max(0.0);
            fl.flip += rest * f / top;
            fl.roll += rest * r / top;
            fl.end();
        }
    }

    fn touch_down(&mut self, world: &World, fl: Flight, at: Vec3, n: Vec3) -> Outcome {
        let hit = -self.vel.dot(n);
        let tilt = self.up.dot(n).clamp(-1.0, 1.0).acos();
        let flat = self.base.dot(n).clamp(-1.0, 1.0).acos();
        self.flight = None;
        self.ground_time = 0.0;
        self.impact = self.impact.max(hit);
        self.pos = at;
        self.mass = at + n * (self.leg * tilt.cos().max(0.35));
        self.snow = self.sample_snow(world);
        let v = self.vel + n * hit;
        self.heading = ortho(norm_or(v, self.heading), n);
        let fwd = ortho(self.fwd, n);
        let along = fwd.dot(self.heading);
        self.dir = if along < 0.0 && !self.ski { -1.0 } else { 1.0 };
        self.popping = 0.0;
        self.brake_side = 0.0;
        // Рыхлый снег прощает больше.
        let limit = 10.5 + 3.0 * self.snow.powder;
        let off = tilt.max(flat - 0.1);
        if hit > limit || off > if fl.goal > 0.0 { SAVE } else { 1.05 } || (along.abs() < 0.42 && v.length() > 8.0) {
            return Outcome::Crash(n * hit.min(4.0));
        }
        // Доска поперёк скорости скребёт, пока не выправится.
        self.vel -= v * (0.22 * (1.0 - along * along));
        if fl.goal > 0.0 && off > CLEAN {
            // Недокрутил: вытягивает приседом, теряя ход.
            let bad = smooth((off - CLEAN) / (SAVE - CLEAN));
            self.vel -= v * (0.18 * bad);
            self.bump += (self.up - n * self.up.dot(n)) * (5.0 * bad);
        }
        self.up_v = self.up_v.clamp_length_max(4.0);
        self.yaw_rate = self.yaw_rate.clamp(-3.0, 3.0);
        Outcome::Riding
    }
}

impl Ride {
    /// Лыжи садятся только носками вперёд: выбирается целый оборот, до которого меньше менять вращение.
    fn ski_goal(&self, fl: &Flight, beta: f32, settle: f32, steer: f32) -> f32 {
        let t = settle.max(0.08);
        let base = (beta / TAU).round() * TAU;
        let mut best = (f32::MAX, base);
        for g in [base - TAU, base, base + TAU] {
            let rate = (g - beta) / t;
            let mut cost = (rate - self.yaw_rate).abs();
            if fl.total >= FULL_TURN && steer.abs() > 0.3 && (g - beta) * steer < 0.0 {
                // Руль зажат: крутит дальше, пока успевает.
                cost += 9.0;
            }
            cost += 6.0 * (rate.abs() - 8.0).max(0.0);
            if cost < best.0 {
                best = (cost, g);
            }
        }
        best.1
    }
}

impl Flight {
    fn start(&mut self, axis: Vec3, momentum: f32) {
        self.momentum = axis * momentum.min(MOMENTUM);
        self.turned = 0.0;
        self.goal = 1.0;
        self.rem = TAU;
    }
    fn end(&mut self) {
        self.momentum = Vec3::ZERO;
        self.whirl = Vec3::ZERO;
        self.rem = 0.0;
        self.tuck = 0.0;
        // Следующий переворот только с новым нажатием.
        self.stale = [true; 2];
    }
}
