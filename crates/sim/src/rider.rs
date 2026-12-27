//! Анимация райдера: физика езды -> поза. Цели складываются из стилей (дуга, присед, полёт,
//! грэб, посадка), а через пружины проходят все параметры, поэтому переходы не щёлкают.
use crate::Input;
use crate::math::*;
use crate::ride::{G, LEG_RIDE, Ride, surface};
use crate::skel::*;
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone};
use core3d::scene::World;

/// Корпус и руки относительно оси тела. Углы в радианах, руки от плеча в системе доски.
#[derive(Clone, Copy)]
struct Style {
    /// Сгиб вперёд, к носкам.
    flex: f32,
    /// Разворот таза и груди к носу доски.
    hips: f32,
    chest: f32,
    /// Наклон корпуса вдоль доски, + к носу.
    side: f32,
    /// Смещение таза к пяткам.
    back: f32,
    /// Ведущая и задняя рука.
    lead: Vec3,
    trail: Vec3,
}
impl Style {
    fn mix(self, o: Style, t: f32) -> Style {
        Style {
            flex: lerp(self.flex, o.flex, t),
            hips: lerp(self.hips, o.hips, t),
            chest: lerp(self.chest, o.chest, t),
            side: lerp(self.side, o.side, t),
            back: lerp(self.back, o.back, t),
            lead: self.lead.lerp(o.lead, t),
            trail: self.trail.lerp(o.trail, t),
        }
    }
}
const fn st(a: [f32; 5], l: [f32; 3], t: [f32; 3]) -> Style {
    Style { flex: a[0], hips: a[1], chest: a[2], side: a[3], back: a[4], lead: Vec3::from_array(l), trail: Vec3::from_array(t) }
}
//                          сгиб  таз   грудь бок   назад   ведущая рука          задняя рука
const RIDE: Style = st([0.26, 0.38, 0.78, 0.00, 0.0], [-0.29, -0.06, 0.37], [0.07, -0.08, -0.43]);
const TOE: Style = st([0.08, 0.22, 0.40, 0.05, 0.0], [-0.26, -0.06, 0.40], [0.03, 0.06, -0.47]);
const HEEL: Style = st([0.62, 0.58, 1.12, 0.03, 0.0], [-0.18, -0.02, 0.45], [-0.27, 0.02, -0.38]);
// Глубокая дуга на вельвете: внутренняя рука тянется к снегу, внешняя поднята.
const TOE_DEEP: Style = st([0.16, 0.18, 0.34, 0.10, 0.0], [-0.33, -0.28, 0.24], [0.08, 0.22, -0.43]);
const HEEL_DEEP: Style = st([0.72, 0.62, 1.20, 0.05, 0.0], [-0.12, 0.05, 0.46], [-0.24, 0.18, -0.38]);
const TUCK: Style = st([1.04, 0.42, 0.82, 0.07, 0.0], [-0.28, -0.24, 0.27], [0.15, -0.12, -0.38]);
const LOAD: Style = st([0.72, 0.36, 0.66, 0.00, 0.0], [-0.04, -0.40, 0.22], [0.16, -0.36, -0.24]);
const POP: Style = st([0.02, 0.36, 0.66, -0.05, 0.0], [-0.24, 0.16, 0.34], [-0.17, 0.12, -0.38]);
const AIR: Style = st([0.42, 0.34, 0.66, 0.03, 0.0], [-0.17, 0.02, 0.42], [-0.12, 0.08, -0.42]);
// Сальто и бочка: замах вверх, колени к груди и руки на голенях, раскрытие с руками в стороны.
const SWING: Style = st([0.10, 0.30, 0.50, 0.00, 0.0], [-0.20, 0.40, 0.24], [-0.14, 0.38, -0.26]);
const BALL: Style = st([1.42, 0.16, 0.22, 0.00, 0.0], [-0.36, -0.34, 0.16], [-0.34, -0.36, -0.14]);
const OPENED: Style = st([0.30, 0.30, 0.55, 0.00, 0.0], [-0.22, 0.10, 0.44], [-0.16, 0.12, -0.46]);
// Перила: корпус ниже, руки разведены и держат равновесие.
const BEAM: Style = st([0.50, 0.30, 0.56, 0.00, 0.0], [-0.24, 0.10, 0.45], [0.06, 0.13, -0.47]);
const LAND: Style = st([0.40, 0.34, 0.70, 0.00, 0.0], [-0.30, -0.10, 0.34], [-0.26, -0.06, -0.36]);
const IDLE: Style = st([0.07, 0.12, 0.20, 0.00, 0.0], [-0.09, -0.45, 0.11], [-0.08, -0.45, -0.12]);
const SIT: Style = st([0.30, 0.06, 0.10, 0.00, 0.0], [-0.36, -0.30, 0.27], [0.16, -0.40, -0.17]);

#[derive(Clone, Copy, PartialEq)]
enum Grab {
    Indy,
    Melon,
    Nose,
    Tail,
}
impl Grab {
    /// Поза и точка хвата на доске. Рука выбирается анатомически: 0 передняя, 1 задняя.
    fn style(self) -> (Style, usize, Vec3) {
        match self {
            Grab::Indy => (st([1.48, 0.25, 0.16, 0.06, 0.00], [-0.10, 0.20, 0.40], [0.0; 3]), 1, Vec3::new(-0.128, 0.0, -0.03)),
            Grab::Melon => (st([1.52, 0.55, 0.62, 0.02, 0.10], [0.0; 3], [0.02, 0.30, -0.36]), 0, Vec3::new(0.145, 0.06, 0.16)),
            Grab::Nose => (st([1.36, 0.60, 0.72, 0.12, 0.04], [0.0; 3], [0.0, 0.26, -0.38]), 0, Vec3::new(-0.05, 0.07, 0.62)),
            Grab::Tail => (st([1.36, -0.32, -0.40, -0.32, 0.04], [-0.14, 0.26, 0.38], [0.0; 3]), 1, Vec3::new(-0.05, 0.07, -0.62)),
        }
    }
    /// Доска подтягивается к руке: наклон вдоль (нос вверх) и поперёк (пяточный кант вверх).
    fn tweak(self) -> (f32, f32) {
        match self {
            Grab::Indy => (0.0, -0.16),
            Grab::Melon => (0.0, 0.26),
            Grab::Nose => (0.30, 0.0),
            Grab::Tail => (-0.30, 0.0),
        }
    }
}

/// Пружина поворота с ограничением скорости.
#[derive(Clone, Copy)]
pub(crate) struct SQ {
    pub q: Quat,
    pub w: Vec3,
}
impl SQ {
    pub fn step(&mut self, target: Quat, omega: f32, max: f32, dt: f32) -> Quat {
        let e = shortest(target * self.q.inverse()).to_scaled_axis();
        let k = omega * omega * dt;
        self.w = ((self.w + e * k) / (1.0 + 2.0 * omega * dt + k * dt)).clamp_length_max(max);
        self.q = (Quat::from_scaled_axis(self.w * dt) * self.q).normalize();
        self.q
    }
}

/// Анимационные состояния.
#[derive(Clone)]
pub struct Rider {
    time: f32,
    flex: S1,
    hips: S1,
    chest: S1,
    side: S1,
    back: S1,
    roll: S1,
    hands: [S3; 2],
    /// Куда смотрит локоть, в системе груди: переносится во времени, чтобы рука не проворачивалась.
    elbow: [Vec3; 2],
    /// Итоговое положение кисти от плеча: сглаживает переход от баланса к хвату.
    wrist: [S3; 2],
    leg: S1,
    /// Насколько разведены колени, рад.
    knee: [S1; 2],
    look: S3,
    /// Где была голова: отсюда ищет место приземления.
    eyes: Vec3,
    head: SQ,
    switch: S1,
    air: S1,
    land: S1,
    load: S1,
    pop: S1,
    idle: S1,
    grab: S1,
    /// Группировка, раскрытие и перила: веса поз.
    tuck: S1,
    open: S1,
    rail: S1,
    /// Наклон на перилах вдоль и поперёк тела: от него машут руки.
    tilt: S1,
    grab_kind: Grab,
    grab_count: u32,
    pub sit: S1,
    stagger: S1,
    pitch: S1,
    lift: S1,
    bend: S1,
    idle_time: f32,
}

impl Rider {
    pub fn new(ride: &Ride) -> Self {
        let idle = if ride.parked { 1.0 } else { 0.0 };
        let s = RIDE.mix(IDLE, idle);
        Self {
            time: 0.0,
            flex: S1::at(s.flex),
            hips: S1::at(s.hips),
            chest: S1::at(s.chest),
            side: S1::at(0.0),
            back: S1::at(0.05),
            roll: S1::at(0.0),
            hands: [S3::at(s.lead), S3::at(s.trail)],
            elbow: [Vec3::new(0.8, -0.6, 0.0); 2],
            wrist: [S3::at(s.lead), S3::at(s.trail)],
            leg: S1::at(ride.leg),
            knee: [S1::default(); 2],
            look: S3::at(ride.heading),
            eyes: ride.pos + ride.up * 1.5,
            head: SQ { q: Quat::IDENTITY, w: Vec3::ZERO },
            switch: S1::at(ride.dir),
            air: S1::default(),
            land: S1::default(),
            load: S1::default(),
            pop: S1::default(),
            idle: S1::at(idle),
            grab: S1::default(),
            tuck: S1::default(),
            open: S1::default(),
            rail: S1::default(),
            tilt: S1::default(),
            grab_kind: Grab::Indy,
            grab_count: 0,
            sit: S1::default(),
            stagger: S1::default(),
            pitch: S1::default(),
            lift: S1::default(),
            bend: S1::default(),
            idle_time: 0.0,
        }
    }

    pub fn grab_weight(&self) -> f32 {
        self.grab.x
    }
    pub fn grab_kind(&self) -> crate::Grab {
        match self.grab_kind {
            Grab::Indy => crate::Grab::Indy,
            Grab::Melon => crate::Grab::Melon,
            Grab::Nose => crate::Grab::Nose,
            Grab::Tail => crate::Grab::Tail,
        }
    }

    /// Следующий грэб без наклона будет другим из пары indy / melon.
    pub fn next_grab(&mut self) {
        self.grab_count += 1;
    }

    /// Пора вставать.
    pub fn wake(&mut self) {
        self.idle_time = 0.0;
    }

    pub fn step(&mut self, world: &World, ride: &Ride, input: &Input, relax: bool, dt: f32) -> Rig {
        self.time += dt;
        let t = self.time;
        let fl = ride.flight.as_ref();
        let speed = ride.speed();
        let roll = ride.lean_roll();
        let dir = self.switch.step(ride.dir, 6.0, 1.0, dt);

        // --- веса стилей ---
        let rest = ride.parked || (speed < 0.8 && fl.is_none());
        self.idle_time = if rest { self.idle_time + dt } else { 0.0 };
        let idle = self.idle.step(if rest { 1.0 } else { 0.0 }, 4.5, 1.0, dt).clamp(0.0, 1.0);
        let faces_down = ride.toe().y < 0.02;
        // На площади садится сразу, на склоне только если надолго загляделся на вид.
        let sit_to = ride.parked && faces_down && self.idle_time > if relax { 1.4 } else { 40.0 };
        let sit = self.sit.step(if sit_to { 1.0 } else { 0.0 }, 3.4, 1.0, dt).clamp(0.0, 1.0);
        // Короткие подскоки не превращаются в «полёт» с маханием руками.
        let (air_to, land_to) = match fl {
            Some(f) => (smooth((f.total - 0.18) / 0.4), smooth((0.42 - f.left) / 0.3) * smooth((f.total - 0.3) / 0.4)),
            None => (0.0, smooth((0.30 - ride.ground_time) / 0.3) * self.land.x.min(1.0)),
        };
        let air = self.air.step(air_to, 9.0, 1.0, dt);
        let land = self.land.step(land_to, 10.0, 1.0, dt);
        let load = self.load.step(smooth(ride.crouch_time / 0.16), 10.0, 1.0, dt);
        let pop = self.pop.step(if ride.popping > 0.0 || fl.is_some_and(|f| f.popped && f.time < 0.14) { 1.0 } else { 0.0 }, 13.0, 1.0, dt);
        let grabbing = input.grab && fl.is_some_and(|f| f.left > 0.32 && f.total > 0.55 && f.time > 0.08);
        if grabbing && self.grab.x < 0.03 && self.grab.v <= 0.05 {
            self.grab_count += 1;
            self.grab_kind = if fl.is_some_and(|f| f.goal > 0.0) {
                // В сальто хватает то, что ближе к рукам.
                if self.grab_count % 2 == 1 { Grab::Indy } else { Grab::Melon }
            } else if input.pitch > 0.5 {
                Grab::Nose
            } else if input.pitch < -0.5 {
                Grab::Tail
            } else if self.grab_count % 2 == 1 {
                Grab::Indy
            } else {
                Grab::Melon
            };
        }
        let grab = self.grab.step(if grabbing { 1.0 } else { 0.0 }, if grabbing { 10.0 } else { 7.0 }, 1.0, dt).clamp(0.0, 1.0);

        let flip = fl.filter(|f| f.flipping());
        let ball = self.tuck.step(flip.map_or(0.0, |f| f.tuck), 14.0, 1.0, dt).clamp(0.0, 1.0);
        let open = self.open.step(flip.map_or(0.0, |f| smooth((1.9 - f.rem) / 1.2)), 10.0, 1.0, dt).clamp(0.0, 1.0);
        let rail = self.rail.step(if ride.slide.is_some() { 1.0 } else { 0.0 }, 9.0, 1.0, dt).clamp(0.0, 1.0);
        let tilt = self.tilt.step(ride.slide.map_or(0.0, |s| s.tilt.x + 0.12 * s.tilt.v), 14.0, 0.8, dt);
        let across = ride.slide.map_or(0.0, |s| s.across());

        // --- смесь стилей ---
        // Плечи идут впереди доски: поза отвечает и на наклон, и на сам руль.
        let right = ride.heading.cross(ride.base);
        let will = ride.steer * right.dot(ride.toe()) * if fl.is_some() { 0.0 } else { smooth(speed / 4.0) };
        let turn = lerp(roll / 0.75, will, 0.35).clamp(-1.0, 1.0) * (1.0 - 0.7 * ride.brake) * (1.0 - rail);
        let mut s = RIDE.mix(if turn > 0.0 { TOE } else { HEEL }, smooth(turn.abs() * 1.15));
        let deep = smooth((roll.abs() - 0.5) / 0.35) * ride.snow.groomed * (1.0 - ride.brake);
        s = s.mix(if roll > 0.0 { TOE_DEEP } else { HEEL_DEEP }, deep);
        s = s.mix(TUCK, 0.85 * smooth(ride.tuck) * (1.0 - 0.5 * smooth(turn.abs())));
        // Торможение поперёк: грудь остаётся смотреть вниз по склону, доска развёрнута.
        let brake = smooth(ride.brake * 1.2) * smooth(speed / 3.0);
        let mut stop = if roll > 0.0 { TOE } else { HEEL };
        stop.hips = 0.10;
        stop.chest = 0.25;
        s = s.mix(stop, brake * 0.8);
        s = s.mix(AIR, air.clamp(0.0, 1.0));
        if rail > 0.001 {
            let mut b = BEAM;
            // Поперёк перил корпус смотрит туда же, куда едет.
            b.hips *= 1.0 - across;
            b.chest *= 1.0 - across;
            // Наклон вбок ловят рука и бедро с другой стороны; у самого края руки машут.
            let sway = tilt.clamp(-0.6, 0.6) * lerp(right_of(ride), 1.0, across);
            let wave = smooth((tilt.abs() - 0.18) / 0.3) * (t * 15.0).sin() * 0.16;
            b.lead.y += (0.75 * sway + wave).clamp(-0.34, 0.42);
            b.trail.y += (-0.75 * sway - wave).clamp(-0.34, 0.42);
            b.lead.x -= 0.10 * tilt.abs();
            b.trail.x += 0.12 * tilt.abs();
            b.side = -0.9 * (ride.up.dot(ride.fwd) * dir).clamp(-0.5, 0.5);
            s = s.mix(b, rail);
        }
        s = s.mix(LOAD, load.clamp(0.0, 1.0));
        s = s.mix(POP, pop.clamp(0.0, 1.0));
        s = s.mix(LAND, land.clamp(0.0, 1.0));
        s = s.mix(IDLE, idle);
        if let Some(f) = flip {
            // Замах руками и корпусом в сторону переворота, потом комок, потом раскрытие.
            let local = frame(ride.up, ride.fwd).inverse() * f.whirl;
            let lead = (local / 7.0).clamp_length_max(1.0);
            let mut w = SWING;
            w.flex -= 0.40 * lead.z;
            w.side += 0.35 * lead.x;
            w.chest += 0.25 * lead.x;
            s = s.mix(w, smooth((0.9 - f.turned) / 0.7) * (1.0 - ball));
        }
        s = s.mix(BALL, ball);
        s = s.mix(OPENED, open * (1.0 - ball));
        let (gs, gh, gp) = self.grab_kind.style();
        {
            // Хватающую руку ведёт IK, свободная уходит вверх для баланса.
            let mut g = gs;
            if gh == 0 {
                g.lead = s.lead;
            } else {
                g.trail = s.trail;
            }
            s = s.mix(g, grab);
        }
        s = s.mix(SIT, sit);

        // Замах на вращение: плечи закручиваются против, при толчке раскручивают тело.
        let wind = input.steer * load * (1.0 - air);
        s.chest += 0.55 * wind * dir;
        let spin = if fl.is_some() { (ride.yaw_rate * 0.10).clamp(-0.5, 0.5) } else { 0.0 };
        // Сгруппировавшись, крутится одним комком: иначе грудь навернулась бы на колено.
        let loose = 1.0 - 0.9 * grab.max(ball);
        s.chest -= spin * loose;
        // Плечи опережают доску в повороте и гасят её рыскание.
        s.chest += (ride.yaw_rate - ride.path_rate).clamp(-2.5, 2.5) * 0.09 * (1.0 - idle) * loose;
        s.chest -= 0.22 * will * right.dot(ride.toe()) * (1.0 - idle);

        // Живость: дыхание, переминание, микробаланс на скорости.
        let breath = (t * 1.65).sin();
        s.flex += 0.014 * breath * (0.4 + idle);
        s.side += idle * (1.0 - sit) * 0.035 * wobble(t * 0.45, 2.0);
        let chatter = smooth(speed / 14.0) * if fl.is_some() { 0.0 } else { 1.0 };
        s.side += 0.030 * wobble(t * 2.1, 5.0) * chatter;
        s.flex += 0.022 * wobble(t * 1.7, 9.0) * chatter;
        // На 20 м/с и быстрее доска дрожит на насте, и колени с руками дрожат вместе с ней.
        let buzz = if fl.is_some() || ride.slide.is_some() { 0.0 } else { smooth((speed - 16.0) / 10.0) * lerp(0.6, 1.0, ride.snow.groomed) };
        let hum = (t * 71.0).sin() * (0.7 + 0.3 * wobble(t * 3.0, 2.0)) * buzz;
        s.lead.y += 0.012 * hum;
        s.trail.y -= 0.012 * hum;

        // Скользящий удар выбивает из равновесия: тело качается и ловит баланс руками.
        self.stagger.v += ride.bump.length().min(6.0) * 2.2 * dt * 6.0;
        let stagger = self.stagger.step(0.0, 7.0, 0.28, dt).clamp(-0.5, 0.5);
        s.side += stagger * 0.5;
        s.lead.y += stagger.abs() * 0.35;
        s.trail.y += stagger.abs() * 0.45;

        // --- корпус ---
        // Колени не разгибаются до щелчка и не складываются до упора; удар о снег входит за ~20 мс.
        let leg = self.leg.step(0.007 * hum + soft_cap(soft_cap(ride.leg, 0.74, 0.84), lerp(lerp(0.52, 0.47, smooth(ride.tuck)), 0.42, grab.max(ball)), lerp(lerp(0.42, 0.38, smooth(ride.tuck)), 0.34, grab.max(ball))), 48.0, 1.0, dt);
        let squat = (LEG_RIDE - 0.03 - leg).max(0.0) * (1.0 - sit);
        let flex = self.flex.step(s.flex + 1.5 * squat * (1.0 - 0.8 * grab), 10.0, 0.85, dt);
        let hips = self.hips.step(s.hips, 8.0, 0.9, dt);
        let chest = self.chest.step(s.chest, 10.0, 0.78, dt);
        let side = self.side.step(s.side, 8.0, 0.8, dt);
        // Ангуляция: ноги лежат в дуге, корпус ближе к вертикали.
        let counter = self.roll.step(-roll * lerp(0.40, 0.0, air.clamp(0.0, 1.0)), 9.0, 0.9, dt);
        let body = frame(ride.up, ride.fwd);
        // Таз уравновешивает корпус, чтобы вес оставался над доской; в приседе уходит назад.
        let tip = counter + flex * (chest * dir).cos().max(0.3);
        let back = self.back.step(0.20 * tip.sin() + 0.42 * squat + s.back, 11.0, 0.95, dt);
        let q_hips = body * Quat::from_rotation_z(counter * 0.3) * Quat::from_rotation_y(hips * dir) * Quat::from_rotation_z(flex * 0.42) * Quat::from_rotation_x(side * 0.35);
        let mut q_chest = body * Quat::from_rotation_z(counter) * Quat::from_rotation_y(chest * dir) * Quat::from_rotation_z(flex) * Quat::from_rotation_x(side);

        let (board_p, board_q) = self.board(world, ride, dt);
        let weave = body * Vec3::new(back, leg, 0.05 * dir * smooth(ride.tuck) + 0.02 * idle * (1.0 - sit) * wobble(t * 0.45, 2.0));
        // Таз отсчитывается от точки опоры, поэтому закантовка не раскачивает тело.
        let mut pelvis = board_p + weave - ride.up * 0.02;
        // Вдоль доски таз не уходит за крепления: голеностоп в ботинке не вывернуть.
        let mut hip = board_q.inverse() * (pelvis - board_p);
        hip.z = soft_cap(soft_cap(hip.z, 0.06, 0.15), -0.06, -0.15);
        // В приседе колени идут вперёд, значит таз обязан уйти назад.
        let squat = 0.36 * smooth((0.80 - hip.y) / 0.40) * (1.0 - 0.45 * grab);
        hip.x = soft_cap(hip.x, squat + 0.01, squat - 0.07);
        pelvis = board_p + board_q * hip;
        if sit > 0.0 {
            let seat = ride.pos - ride.toe() * 0.47;
            let (g, n) = surface(world, seat.x, seat.z);
            pelvis = pelvis.lerp(g + n * 0.085, smooth(sit)) + ride.up * (0.10 * (sit * std::f32::consts::PI).sin());
        }

        // --- колени: вперёд к носкам и чуть наружу, в дугу ---
        let q_knee = body * Quat::from_rotation_y(hips * dir * 0.25);
        let press = 0.10 * smooth(turn.abs());
        let mut rig = Rig {
            board_p,
            board_q,
            pelvis,
            local: [Quat::IDENTITY; BONES],
            knee: [1.0f32, -1.0].map(|k| q_knee * Vec3::new(-1.0, 0.1 + 1.4 * sit, (0.30 - press) * k)),
            skis: None,
        };
        rig.local[Bone::Pelvis as usize] = q_hips;
        rig.bend_spine(q_chest);
        // В группировке колени расходятся и обнимают грудь, а чего не хватило, добирает спина.
        let straight = rig.knee;
        let mut apart = [0.0; 2];
        // В комке и сидя колени расходятся широко, в стойке уступает корпус.
        let loose = grab.max(ball).max(sit);
        for _ in 0..6 {
            let up = rig.clear_knees(q_chest, &straight, &mut apart, loose, [1.0; 2]);
            q_chest = up * q_chest;
            rig.bend_spine(q_chest);
        }
        for (i, now) in self.knee.iter_mut().enumerate() {
            // Нога не перескакивает из одного положения в другое.
            rig.knee[i] = rig.splay(i, straight[i], now.step(apart[i], 45.0, 1.0, dt)).0;
        }

        // --- взгляд ---
        let lead = ride.path_rate.clamp(-1.2, 1.2) * 0.55;
        let lead = (lead + 0.38 * ride.steer * if fl.is_some() { 0.0 } else { smooth(speed / 4.0) }).clamp(-0.95, 0.95);
        let mut gaze = Quat::from_axis_angle(ride.base, -lead) * ride.heading;
        gaze += Vec3::Y * 0.06;
        if let Some(f) = fl {
            // В полёте ищет место приземления; во вращении голова ведёт за собой плечи.
            gaze = norm_or(ride.vel, gaze) - Vec3::Y * 0.1;
            let chest_front = q_chest * -Vec3::X;
            let ahead = Quat::from_axis_angle(ride.up, -(ride.yaw_rate * 0.16).clamp(-0.9, 0.9)) * chest_front;
            let w = smooth((ride.yaw_rate.abs() - 1.5) / 2.0);
            gaze = gaze.lerp(ahead, w);
            if f.flipping() {
                // Начинает переворот голова: взгляд через плечо туда, куда валится тело. Потом ищет снег.
                let over = norm_or(f.whirl.cross(ride.up), chest_front) * 0.9 + chest_front * 0.6 - ride.up * 0.25 * ball;
                let find = smooth((3.6 - f.rem) / 1.4);
                gaze = norm_or(over, chest_front).lerp(norm_or(f.spot - self.eyes, ride.heading), find);
            }
        }
        if idle > 0.01 {
            // Осматривается: взгляд задерживается на месте, потом плавно переходит дальше.
            let slow = |seed: f32| {
                let u = t * 0.21 + seed;
                let k = u.floor();
                let h = |k: f32| ((k * 12.9898 + seed * 78.2).sin() * 43758.547).fract();
                lerp(h(k), h(k + 1.0), smooth((u - k) * 3.5))
            };
            let front = ortho(ride.toe(), Vec3::Y);
            let look = Quat::from_rotation_y(slow(1.0) * 0.8) * front + Vec3::Y * (0.10 * slow(4.0) - 0.05);
            gaze = norm_or(gaze, look).lerp(look, idle);
        }
        self.eyes = rig.torso() + q_chest * Vec3::Y * 0.4;
        let gaze = self.look.step(norm_or(gaze, ride.heading), 11.0, 1.0, dt);
        let head_up = norm_or(Vec3::Y * if flip.is_some() { 0.15 } else { 0.75 } + q_chest * Vec3::Y * 0.45, ride.up);
        let face = norm_or(gaze, q_chest * -Vec3::X);
        // Почти вертикальный взгляд вырождает систему: подмешиваем верх груди.
        let want = Quat::from_mat3(&basis(-face, head_up)).normalize();
        let rel = soft_limit_angle(q_chest.inverse() * want, 1.35);
        let rel = self.head.step(rel, 13.0, 7.0, dt);
        let neck = Quat::IDENTITY.slerp(rel, 0.38);
        rig.local[Bone::Neck as usize] = neck;
        rig.local[Bone::Head as usize] = neck.inverse() * rel;

        // --- руки: масса на пружине, перегрузка и толчки тянут их сами ---
        let jolt = body.inverse() * (ride.push - ride.up * G);
        let jolt = if fl.is_some() { Vec3::Y * 2.0 } else { -jolt.clamp_length_max(30.0) };
        let w = (dir + 1.0) * 0.5;
        let flip = |v: Vec3| Vec3::new(v.x, v.y, -v.z);
        let offs = [flip(s.trail).lerp(s.lead, w), flip(s.lead).lerp(s.trail, w)];
        // Кисти задаются от плеча, а плечо зависит от корпуса: считаем цепочку до плеч.
        let base = rig.torso();
        let legs = rig.legs();
        for (i, arm) in ARMS.iter().enumerate() {
            let sway = Vec3::new(wobble(t * 1.3, 11.0 + i as f32), wobble(t * 1.9, 21.0 + i as f32), 0.0) * 0.025 * (0.4 + chatter);
            let hand = &mut self.hands[i];
            hand.v += jolt * (0.42 * dt);
            // Дрожь доски доходит до рук: чем быстрее и чем жёстче снег, тем заметнее.
            let k = t * (9.0 + 4.0 * i as f32);
            let rough = chatter * (0.35 + 0.65 * ride.snow.groomed + ride.snow.rock) * 5.5;
            hand.v += Vec3::new(0.4 * wobble(k, 31.0 + i as f32), wobble(k * 1.2, 41.0 + i as f32), 0.0) * (rough * dt);
            hand.v.x -= ride.yaw_rate.clamp(-4.0, 4.0) * 0.25 * dt * if i == 0 { -1.0 } else { 1.0 };
            let off = hand.step(offs[i] + sway, 9.0, 0.55, dt);
            let sh = if i == 0 { 1.0 } else { -1.0 };
            let shrug = Quat::from_rotation_x(-sh * (0.30 * off.y + 0.06).clamp(-0.06, 0.2));
            let q_sh = q_chest * shrug;
            let root = base + q_chest * (BIND[arm.shoulder as usize] - BIND[Bone::Chest as usize]) + q_sh * bind_vec(arm.shoulder, arm.upper);
            // Руки наполовину идут за грудью, наполовину держатся вдоль доски.
            let follow = body * Quat::from_rotation_y((chest * dir - RIDE.chest * dir) * 0.5);
            let mut target = root + follow * off;
            let mut pole = q_chest * Vec3::new(0.8, -0.35, 0.0) + body * Vec3::new(0.15, -0.45, 0.0);
            if i == gh && grab > 0.001 {
                let hold = board_p + board_q * gp;
                // По дороге к доске рука идёт над коленом, а не сквозь него.
                let over = (grab.min(1.0) * std::f32::consts::PI).sin();
                target = target.lerp(hold, smooth(grab / 0.85)) + q_chest * Vec3::new(-0.10, 0.20, 0.0) * over;
                pole = pole.lerp(q_chest * Vec3::new(0.3, 0.2, sh), grab);
            }
            let held = self.wrist[i].step(body.inverse() * (target - root), 28.0, 1.0, dt);
            self.wrist[i].v = self.wrist[i].v.clamp_length_max(3.4);
            let target = root + body * held;
            // В глубокой дуге рука скользит над снегом, а не уходит в него.
            let ground = world.height(target.x, target.z);
            let target = Vec3::new(target.x, ground + soft_cap(target.y - ground, 0.16, 0.05), target.z);
            // Локоть не выпрямляется до конца: у прямой руки он прыгает от малейшего сдвига кисти.
            let reach = bind_vec(arm.upper, arm.fore).length() + bind_vec(arm.fore, arm.hand).length();
            let axis = norm_or(target - root, -Vec3::Y);
            let far = (target - root).length();
            let target = root + axis * soft_cap(soft_cap(far, reach * 0.87, reach * 0.97), 0.32, 0.22);
            let now = ortho(q_chest * self.elbow[i], axis);
            let want = clear_arm(root, target, arm, ortho(pole, axis), &legs);
            // Поворот вокруг оси руки к желаемому направлению локтя, не быстрее 7 рад/с.
            let turn = axis.dot(now.cross(want)).atan2(now.dot(want));
            let pole = Quat::from_axis_angle(axis, (turn * ease(12.0, dt)).clamp(-7.0 * dt, 7.0 * dt)) * now;
            self.elbow[i] = q_chest.inverse() * pole;
            let (qu, qf) = arm_ik(arm, root, target, pole);
            rig.local[arm.shoulder as usize] = shrug;
            rig.local[arm.upper as usize] = q_sh.inverse() * qu;
            rig.local[arm.fore as usize] = qu.inverse() * qf;
            rig.local[arm.hand as usize] = Quat::from_rotation_z(-0.06 + 0.45 * if i == gh { grab } else { 0.0 });
            rig.local[arm.fingers as usize] = Quat::from_rotation_z(-0.42 + 1.1 * if i == gh { grab } else { 0.0 });
        }

        rig
    }

    /// Матрица доски: закантовка вокруг рабочего канта, наклон по рельефу, щелчок в олли, прогиб.
    fn board(&mut self, world: &World, ride: &Ride, dt: f32) -> (Vec3, Quat) {
        let (mut pitch, mut lift) = (0.0, 0.0);
        if ride.slide.is_some() {
            // Перила прямые: доска лежит на них всей длиной.
        } else if ride.flight.is_none() {
            let (a, _) = surface(world, ride.pos.x + ride.fwd.x * 0.6, ride.pos.z + ride.fwd.z * 0.6);
            let (b, _) = surface(world, ride.pos.x - ride.fwd.x * 0.6, ride.pos.z - ride.fwd.z * 0.6);
            pitch = ((a - b).dot(ride.base) / 1.2).clamp(-0.5, 0.5);
            lift = ((a + b) * 0.5 - ride.pos).dot(ride.base).clamp(0.0, 0.12);
        } else if ride.flight.as_ref().is_some_and(|f| f.popped && f.time < 0.22) {
            // Олли: сначала отрывается ведущий конец доски.
            pitch = 0.30 * ride.dir;
        }
        let pitch = self.pitch.step(pitch, 22.0, 1.0, dt);
        let lift = self.lift.step(lift, 30.0, 1.0, dt);
        let snap = if ride.flight.is_some() { 0.35 * pitch.abs() } else { 0.0 };
        let bend = 0.055 * (ride.load - 0.4).clamp(-0.4, 3.0) * smooth(ride.edge.x.abs() / 0.7) + if ride.popping > 0.0 { 0.05 } else { 0.0 };
        self.bend.step(bend, 25.0, 0.35, dt);
        let (along, across) = self.grab_kind.tweak();
        let held = smooth(self.grab.x);
        let q = frame(ride.base, ride.fwd) * Quat::from_rotation_x(-pitch - along * held) * Quat::from_rotation_z(ride.edge.x + across * held);
        // В целине доска видна поверх следа: полная глубина уходит в контакт, а не в картинку.
        let sink = (ride.depth * 0.4).min(0.05);
        let p = ride.pos + ride.base * (0.128 * ride.edge.x.abs().sin() + 0.016 + lift + snap - sink);
        (p, q)
    }
    pub fn board_bend(&self) -> f32 {
        self.bend.x.clamp(-0.05, 0.16)
    }
}

/// Отвести локоть, если рука проходит сквозь колено, бедро или голень: он уходит вокруг оси плечо-кисть.
pub(crate) fn clear_arm(root: Vec3, hand: Vec3, arm: &Arm, pole: Vec3, legs: &[[Vec3; 3]; 2]) -> Vec3 {
    let (up, fore) = (bind_vec(arm.upper, arm.fore).length(), bind_vec(arm.fore, arm.hand).length());
    let axis = norm_or(hand - root, -Vec3::Y);
    let mut out = pole;
    for _ in 0..4 {
        let (elbow, _) = two_bone(root, hand, up, fore, out);
        let mut push = Vec3::ZERO;
        for leg in legs {
            for (a, b) in [(root, elbow), (elbow, elbow.lerp(hand, 0.8))] {
                for (c, d, room) in [(leg[0], leg[1], 0.18), (leg[1], leg[2], 0.15)] {
                    let (p, q) = nearest(a, b, c, d);
                    let deep = room - p.distance(q);
                    let deep = 0.5 * (deep + (deep * deep + 0.0004).sqrt());
                    push += norm_or(p - q, pole) * deep;
                }
            }
        }
        out = ortho(out + push * 12.0, axis);
    }
    out
}

/// С какой стороны от доски правая рука по ходу: +1, если носки смотрят вправо.
fn right_of(ride: &Ride) -> f32 {
    ride.heading.cross(ride.base).dot(ride.toe())
}

impl Rig {
    /// Развернуть грудь, поделив сгиб между двумя суставами позвоночника.
    pub(crate) fn bend_spine(&mut self, chest: Quat) {
        let half = Quat::IDENTITY.slerp(shortest(self.local[Bone::Pelvis as usize].inverse() * chest), 0.5);
        self.local[Bone::Spine as usize] = half;
        self.local[Bone::Chest as usize] = half;
    }
    /// Направление колена ноги `i`, отведённого наружу на угол `turn`, и само колено.
    pub(crate) fn splay(&self, i: usize, pole: Vec3, turn: f32) -> (Vec3, Vec3) {
        let (thigh, shin, foot) = LEGS[i];
        let hip = self.fitted() + self.local[Bone::Pelvis as usize] * bind_vec(Bone::Pelvis, thigh);
        let end = self.ankle(i);
        let axis = norm_or(end - hip, -Vec3::Y);
        let front = ortho(pole, axis);
        let side = axis.cross(front);
        let side = side * (side.dot(self.aside()) * if i == 0 { 1.0 } else { -1.0 }).signum();
        let pole = front * turn.cos() + side * turn.sin();
        (pole, two_bone(hip, end, bind_vec(thigh, shin).length(), bind_vec(shin, foot).length(), pole).0)
    }
    /// Развести колени, упёршиеся в грудь; `part` какую долю предела можно каждому. Возвращает поворот груди, который уберёт остаток.
    pub(crate) fn clear_knees(&self, chest: Quat, straight: &[Vec3; 2], apart: &mut [f32; 2], loose: f32, part: [f32; 2]) -> Quat {
        // Дальше колено не пускает таз.
        let wide = part.map(|k| k * lerp(0.60, 1.08, loose));
        let hips = self.fitted();
        let at = self.torso();
        let on = |y: f32, z: f32| at + chest * (Vec3::new(0.040, y, z) - BIND[Bone::Chest as usize]);
        let mut out = Vec3::ZERO;
        for i in 0..2 {
            let knee = self.splay(i, straight[i], apart[i]).1;
            let side = chest * Vec3::Z * if i == 0 { 1.0 } else { -1.0 };
            // Живот с грудью и плечи: колено прижимается к ним, но не проходит.
            for (a, b, room) in [(on(1.02, 0.0), on(1.26, 0.0), 0.30), (on(1.30, 0.17), on(1.30, -0.17), 0.215)] {
                let (_, q) = nearest(knee, knee, a, b);
                let (e, arm) = (knee - q, q - hips);
                let deep = room - e.length();
                // Мягкое начало, чтобы касание не щёлкало.
                let deep = 0.5 * (deep + (deep * deep + 0.0004).sqrt());
                apart[i] += deep * 5.0;
                // Спина гнётся от таза, значит и плечо силы считается от него.
                let rest = lerp(0.5, 0.2, loose) * smooth(apart[i] / wide[i]);
                out += arm.cross(norm_or(e, side) * -deep) / arm.length_squared().max(0.03) * rest;
            }
            apart[i] = soft_cap(apart[i], 0.8 * wide[i], wide[i]);
        }
        Quat::from_scaled_axis(out)
    }
    /// Бедро, колено и голеностоп каждой ноги.
    pub(crate) fn legs(&self) -> [[Vec3; 3]; 2] {
        let hips = self.fitted();
        std::array::from_fn(|i| {
            let (thigh, shin, foot) = LEGS[i];
            let hip = hips + self.local[Bone::Pelvis as usize] * bind_vec(Bone::Pelvis, thigh);
            let (knee, end) = two_bone(hip, self.ankle(i), bind_vec(thigh, shin).length(), bind_vec(shin, foot).length(), self.knee[i]);
            [hip, knee, end]
        })
    }
    /// Положение сустава груди: таз с учётом IK плюс позвоночник.
    pub(crate) fn torso(&self) -> Vec3 {
        let q0 = self.local[Bone::Pelvis as usize];
        let q1 = q0 * self.local[Bone::Spine as usize];
        self.fitted() + q0 * bind_vec(Bone::Pelvis, Bone::Spine) + q1 * bind_vec(Bone::Spine, Bone::Chest)
    }
}
