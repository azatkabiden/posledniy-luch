//! Медведь: берлога, погоня по следу, забеги рядом с райдером, прыжки через стволы, бросок и уход.
//!
//! Камера смотрит вперёд, поэтому опасность должна быть впереди: он вылезает, пока райдер ещё подъезжает,
//! несколько раз за погоню обгоняет сбоку, а в конце первым добегает до кромки, за которую ему нельзя.
use crate::chase::{Hunger, MERCY, Prey};
use crate::gait::{Body, Gait, TAKEOFF, Will, cadence};
use crate::ground::{Field, Hurdle, Route, away};
use crate::lane::{Lair, Lanes, side};
use crate::math::*;
use core3d::actors::{self, BEAR_SCALE};
use core3d::glam::{Vec2, Vec3};
use core3d::scene::World;

/// Быстрее по ровному медведи не бегают.
pub const TOP_SPEED: f32 = 15.0;
/// Прибавка под уклон, пока он не дышит в спину: райдер едет 17-20 м/с, и без неё погоня терялась бы за минуту.
/// Вблизи её нет, поэтому догнать быстрого он не может.
const CATCH_UP: f32 = 5.0;
/// Ещё немного, когда он далеко и мелкий в кадре: быстрый райдер увозит берлогу за спину за две секунды.
const SPRINT: f32 = 2.5;
/// Дальше этого отстал окончательно: выбегает из леса ближе, пока на него не смотрят.
const LOST: f32 = 60.0;
/// Радиус туловища для объезда.
const GIRTH: f32 = 0.62 * BEAR_SCALE;
/// Дистанция до доски, с которой достаёт лапой.
const REACH: f32 = 2.3 * BEAR_SCALE;
/// Так близко к доске подходит грудью: дальше уже под брюхом.
const CHEST: f32 = 1.5 * BEAR_SCALE;
/// Столько длится бросок и в этой доле лапа доходит до цели.
const LUNGE: f32 = 0.80;
const STRIKE: f32 = 0.60;
/// Рывок, которым выходит вперёд, и насколько сбоку при этом бежит.
const DASH: f32 = 24.0;
const BESIDE: f32 = 5.4;
/// Ближе этого к райдеру сбоку не подходит: он пугает, а не толкает.
const APART: f32 = 3.2;
/// Столько бежит рядом до замаха.
const SHOULDER: f32 = 1.35;
/// Медленнее этого райдера догоняют всерьёз, а не для вида.
const BRISK: f32 = 9.6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    /// Вылезает, встаёт на дыбы, поворачивает голову, рычит и ждёт добычу.
    Den { to: [Vec2; 2], leg: usize },
    /// Бросается наперерез: добыча проскакивает у него перед носом.
    Charge,
    Chase,
    /// Бросок: курс и скорость уже выбраны, по ходу только подруливает.
    Lunge { side: f32 },
    /// Бежит рядом, сбоку-спереди. `last`: перед кромкой, где погоня кончается.
    Flank { side: f32, last: bool },
    /// Промахнулся: зарывается в сугроб (`crash`) или отваливает в сторону.
    Miss { side: f32, crash: bool },
    /// Тормозит у кромки, встаёт на дыбы и ревёт вслед.
    Edge { passed: f32 },
    /// Догнал: проносится мимо и рычит над добычей.
    Over { side: f32 },
    /// Погоня кончилась: тормозит, рычит вслед, садится.
    Quit,
    Leave,
}

/// След райдера: точки через метр.
const TRAIL: usize = 192;
#[derive(Clone)]
pub struct Trail {
    points: [Vec2; TRAIL],
    /// Сколько точек положено всего; последняя лежит в `(count - 1) % TRAIL`.
    count: usize,
}
impl Trail {
    pub fn new(p: Vec2) -> Self {
        Self { points: [p; TRAIL], count: 1 }
    }
    fn at(&self, i: usize) -> Vec2 {
        self.points[i % TRAIL]
    }
    fn push(&mut self, p: Vec2) {
        let d = p - self.at(self.count - 1);
        let l = d.length();
        // Длинный шаг кадра делим, чтобы индексы оставались метрами.
        let n = (l as usize).min(TRAIL / 2);
        for k in 1..=n {
            self.points[self.count % TRAIL] = p - d * (1.0 - k as f32 / l);
            self.count += 1;
        }
    }
    fn first(&self) -> usize {
        self.count.saturating_sub(TRAIL)
    }
    /// След вдоль маршрута: по нему медведь бежит после возврата.
    fn along(route: &Route, from: f32, to: f32) -> Self {
        let mut t = Self::new(route.at(from));
        for k in 1..=((to - from).max(0.0) as usize) {
            t.push(route.at(from + k as f32));
        }
        t
    }
}

#[derive(Clone)]
pub struct Bear {
    pub gait: Gait,
    prev: Body,
    act: Act,
    /// Время в текущем действии.
    t: f32,
    /// Желаемая стартовая дистанция из события.
    gap: f32,
    speed: f32,
    course: f32,
    rate: f32,
    /// Метры маршрута под медведем.
    s: f32,
    trail: Trail,
    /// До какой точки следа добежал.
    at: usize,
    hunger: Hunger,
    /// Выбранное направление объезда, обновляется 30 раз в секунду.
    dodge: f32,
    /// Насколько тесно впереди: в теснине сбавляет ход.
    narrow: f32,
    tick: u32,
    roared: bool,
    /// Время во второй половине действия: на дыбах у берлоги, рядом с райдером, на кромке.
    beat: f32,
    /// Замах в этом забеге: сколько идёт.
    swing: Option<f32>,
    /// Сколько уже зажат между райдером и деревьями.
    tight: f32,
    /// Следующий забег, сколько их было и с какой стороны бежать.
    next: usize,
    runs: u32,
    turn: f32,
    pub vel: Vec3,
    pub threat: f32,
    /// События шага: рык и попадание.
    pub roar: bool,
    pub caught: bool,
    /// Самая близкая дистанция погони (для цели `Lead`).
    pub closest: f32,
}

impl Bear {
    pub fn from_den(world: &World, route: &Route, lanes: &Lanes, lair: &Lair, prey: &Prey) -> Self {
        let (s, _) = route.locate(lair.from, None);
        let mut b = Self::new(world, lair.from, yaw_of(lair.path[0] - lair.from), s, lair.gap, Trail::new(xz(prey.pos)), Act::Den { to: lair.path, leg: 0 }, 1.5);
        b.next = lanes.spots.partition_point(|v| *v < s + 60.0);
        b
    }
    /// После возврата: бежит по трассе далеко позади, райдер успевает тронуться.
    pub fn behind(world: &World, route: &Route, lanes: &Lanes, gap: f32, prey: &Prey) -> Self {
        let s = prey.s - gap.max(12.0) - 16.0;
        let at = route.at(s);
        let mut b = Self::new(world, at, yaw_of(route.dir(s, 3.0)), s, gap, Trail::along(route, s, prey.s), Act::Chase, 9.0);
        b.hunger = Hunger(MERCY);
        // Сразу после возврата вперёд не лезет: дать разогнаться.
        b.next = lanes.spots.partition_point(|v| *v < prey.s + 70.0);
        b
    }
    #[allow(clippy::too_many_arguments)]
    fn new(world: &World, at: Vec2, yaw: f32, s: f32, gap: f32, trail: Trail, act: Act, speed: f32) -> Self {
        let gait = Gait::new(world, at, yaw);
        Self {
            prev: gait.body, gait, act, t: 0.0, gap, speed, course: yaw, rate: 0.0, s, trail, at: 0, hunger: Hunger(0.0), dodge: yaw, narrow: 0.0, tick: 0, roared: false, beat: 0.0, swing: None, tight: 0.0, next: 0, runs: 0, turn: 1.0,
            vel: Vec3::ZERO, threat: 0.0, roar: false, caught: false, closest: f32::MAX,
        }
    }

    pub fn quit(&mut self) {
        // Кромка сама кончает погоню, и красивее.
        if !matches!(self.act, Act::Quit | Act::Leave | Act::Edge { .. } | Act::Flank { last: true, .. }) {
            self.go(Act::Quit);
        }
    }
    fn go(&mut self, act: Act) {
        self.act = act;
        self.t = 0.0;
        self.roared = false;
        (self.beat, self.swing, self.tight) = (0.0, None, 0.0);
    }
    /// Гонится ли сейчас (музыка, цель `Lead`).
    pub fn hunting(&self) -> bool {
        matches!(self.act, Act::Chase | Act::Lunge { .. } | Act::Charge | Act::Flank { .. } | Act::Miss { .. })
    }
    /// Ушёл и больше не нужен.
    pub fn gone(&self, prey: &Prey) -> bool {
        self.act == Act::Leave && (self.t > 14.0 || (self.gait.body.pos - prey.pos).length() > 90.0)
    }
    pub fn mood(&self) -> String {
        format!("{:?}", self.act)
    }
    pub fn gap(&self, prey: &Prey) -> f32 {
        prey.s - self.s
    }

    /// Боковое ускорение, которое держат когти: в забеге он выкладывается.
    fn grip(&self) -> f32 {
        if matches!(self.act, Act::Flank { .. } | Act::Miss { .. }) { 17.0 } else { 12.0 }
    }

    /// Рыкнуть один раз за действие.
    fn growl(&mut self) {
        if !self.roared {
            self.roared = true;
            self.roar = true;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, world: &World, route: &Route, lanes: &Lanes, field: &Field, fallen: &[Hurdle], prey: &Prey, seen: bool, dt: f32) {
        self.prev = self.gait.body;
        self.roar = false;
        self.caught = false;
        self.t += dt;
        self.tick = self.tick.wrapping_add(1);
        let here = self.gait.body.pos;
        let to = prey.pos - here;
        let flat = xz(to);
        let dist = to.length();
        // Где он относительно хода райдера: вперёд и вбок.
        let fwd = prey.axis;
        let left = side(fwd);
        let (ahead, off) = (-flat.dot(fwd), -flat.dot(left));
        if self.hunting() || matches!(self.act, Act::Den { .. }) {
            self.trail.push(xz(prey.pos));
        }
        self.at = self.at.max(self.trail.first());

        let mut will = Will { gaze: Some(prey.pos + Vec3::Y * 0.9), ears: 0.15, ..Default::default() };
        let mut target = self.course;
        // Куда объезжать хуже: в забеге прочь от райдера.
        let mut out = Vec2::ZERO;
        let (mut want, mut push, mut brake) = (0.0f32, 7.0f32, 9.0f32);
        let t = self.t;
        match self.act {
            Act::Den { to, leg } => {
                // Выходит из-за скалы рысью и встаёт там, где его видно. Срывается так, чтобы оказаться у трассы
                // сразу после добычи; если та уже проехала, ждёт, пока отъедет.
                push = 4.0;
                let way = to[leg] - xz(here);
                let near = way.length();
                if self.beat <= 0.0 {
                    target = yaw_of(way);
                    want = if leg == 0 { 3.6 } else { (1.6 * near).clamp(1.2, 4.2) };
                    if near < 1.5 && leg == 0 {
                        self.act = Act::Den { to, leg: 1 };
                    } else if near < 0.8 || t > 5.0 {
                        self.beat = dt;
                    }
                    // Сначала нюхает воздух перед собой, потом замечает.
                    if t < 0.8 {
                        will.gaze = None;
                    }
                } else {
                    self.beat += dt;
                    target = yaw_of(flat);
                    let up = self.beat;
                    will.rear = 1.0;
                    if (0.45..1.5).contains(&up) {
                        will.jaw = 1.0;
                        self.growl();
                    }
                }
                if ahead < 1.0 {
                    let gap = self.gap(prey);
                    if self.beat > 0.8 && gap > (self.gap - 10.0).max(2.0) || t > 7.0 {
                        self.at = self.trail.first();
                        self.nearest();
                        self.go(Act::Chase);
                    }
                } else if self.beat > 0.6 && (ahead / prey.pace.max(3.0) < 1.25 || self.beat > 4.5) {
                    self.go(Act::Charge);
                }
            }
            Act::Charge => {
                // Наперерез, но с расчётом на полкорпуса позади: добыча проскакивает.
                let eta = ahead / prey.pace.max(4.0);
                let k = off.signum();
                let across = ((off.abs() - APART) / eta.max(0.35)).clamp(0.0, 11.0);
                let v = -left * (k * across) + fwd * lerp(2.0, 8.0, smooth(1.0 - eta));
                (want, target) = (v.length(), yaw_of(v));
                (push, brake) = (15.0, 15.0);
                will.jaw = 0.9;
                will.ears = 1.0;
                if eta < 0.5 && self.swing.is_none() && off.abs() < 6.0 {
                    self.swing = Some(0.0);
                }
                if let Some(at) = &mut self.swing {
                    *at += dt;
                    will.swipe = Some((-k, (*at / LUNGE).min(1.0)));
                }
                if ahead < -1.5 || t > 3.5 {
                    self.at = self.trail.first();
                    self.nearest();
                    self.go(Act::Chase);
                }
            }
            Act::Flank { side: k, last } => {
                self.hunger.step(prey, dt);
                will.ears = 1.0;
                will.jaw = 0.35 + 0.2 * wobble(t * 5.0, 1.0).max(0.0);
                let l = off * k;
                out = left * k;
                if ahead > 0.6 {
                    self.beat += dt;
                }
                // Сколько места между райдером и деревьями с этой стороны.
                let drift = xz(prey.vel).dot(side(route.dir(prey.s, 4.0))) * k;
                let room = lanes.room(self.s, 16.0, k) - 0.8 - prey.off * k - (0.45 * drift).max(0.0);
                let squeezed = room < APART + 0.2;
                self.tight = if squeezed { self.tight + dt } else { 0.0 };
                let (mut front, mut beside): (f32, f32) = if last { (lerp(20.0, 5.5, smooth((lanes.edge.map_or(0.0, |e| e - self.s) - 26.0) / 48.0)), BESIDE) } else { (2.2 + 1.4 * smooth(self.beat / 1.4), BESIDE) };
                beside = beside.min(room).max(APART);
                if let Some(at) = &mut self.swing {
                    *at += dt;
                    let h = *at / LUNGE;
                    will.swipe = Some((-k, h.min(1.0)));
                    will.jaw = 1.0;
                    (front, beside) = (2.6, beside.min(APART + 0.3));
                    // Через раз не просто бьёт, а прыгает.
                    if self.runs % 2 == 1 && (0.10..0.10 + dt / LUNGE).contains(&h) {
                        will.leap = Some(2.5);
                    }
                    if h >= 1.0 {
                        let crash = self.runs % 2 == 1;
                        self.runs += 1;
                        self.go(Act::Miss { side: k, crash });
                    }
                } else if !last && self.beat > 0.0 && (self.beat > SHOULDER || self.tight > 0.25 && self.beat > 0.5) {
                    self.swing = Some(0.0);
                    self.growl();
                }
                // За спиной райдера сначала отходит вбок, потом обгоняет: камеру и его самого не задевает.
                let clear = smooth((l - 2.4) / 1.6);
                let mut run: f32 = ((front - ahead) * 1.15).clamp(-6.0, 8.0);
                if (-9.5..0.0).contains(&ahead) && run > 0.0 {
                    run *= clear;
                }
                if l < 2.4 && (-1.5..5.0).contains(&ahead) {
                    run = if ahead > 0.8 { run.max(2.0) } else { -5.0 };
                }
                // Поворот трассы предчувствует: на скорости вслед за райдером уже не довернуть.
                let bend = route.dir(prey.s + 0.75 * prey.pace, 5.0) - route.dir(prey.s, 5.0);
                let v = xz(prey.vel) + bend * prey.pace + fwd * run + left * (k * ((beside - l) * 1.6).clamp(-5.5, 5.5));
                // Далеко впереди держится уже самой трассы, иначе на повороте уйдёт из кадра.
                let v = if last && ahead > 3.0 {
                    let d = route.dir(self.s + 0.45 * self.speed, 5.0);
                    let mine = (xz(here) - route.at(self.s)).dot(side(route.dir(self.s, 4.0)));
                    let drift = ((0.6 * prey.off + k * BESIDE - mine) * 1.4).clamp(-7.0, 7.0);
                    v.lerp(d * (prey.pace + run) + side(d) * drift, smooth((ahead - 3.0) / 6.0))
                } else {
                    v
                };
                (want, target) = (v.length().min(if last { DASH + 1.5 } else { DASH }), yaw_of(v));
                (push, brake) = (12.0, 13.0);
                if last {
                    let to = lanes.edge.unwrap_or(f32::MAX) - 1.5 - self.s;
                    if to < self.speed * self.speed / 31.0 {
                        self.go(Act::Edge { passed: 0.0 });
                    }
                }
                if prey.pace < BRISK - 1.2 || prey.down || self.act == (Act::Flank { side: k, last }) && (t > 12.0 || self.tight > 0.7) {
                    self.go(Act::Chase);
                    self.nearest();
                }
            }
            Act::Miss { side: k, crash } => {
                will.ears = 0.6;
                // Райдер сам вильнул под него: сначала в сторону, тормозит потом.
                let near = off.abs() < 3.0 && (-2.0..6.5).contains(&ahead);
                let k = if near { off.signum() } else { k };
                let v = if near {
                    brake = 9.0;
                    xz(prey.vel) + left * (k * 5.0) + fwd * if ahead > 1.0 { 1.0 } else { -4.0 }
                } else if crash {
                    // Зарылся грудью: сел на зад, снег веером.
                    will.sit = if t < 0.55 { 0.45 } else { 0.0 };
                    brake = 14.0;
                    fwd * 5.0 + left * (k * 0.8)
                } else {
                    brake = 7.0;
                    fwd * (prey.pace - 6.5).max(4.0) + left * (k * if off * k < BESIDE { 3.0 } else { 0.5 })
                };
                (want, target) = (v.length(), yaw_of(v));
                if ahead < -7.0 || t > 2.6 {
                    self.nearest();
                    self.go(Act::Chase);
                }
            }
            Act::Edge { passed } => {
                brake = 16.0;
                push = 0.0;
                if self.speed > 2.0 {
                    // Скользя, уступает дорогу: добыча должна пролететь мимо, а не насквозь.
                    let l = off.abs();
                    target = yaw_of(fwd + left * (off.signum() * ((4.6 - l) * 0.35).clamp(-0.1, 0.9)));
                }
                will.sit = if self.speed > 2.5 { 0.5 } else { 0.0 };
                if self.speed < 1.2 {
                    self.beat += dt;
                    target = yaw_of(flat);
                    will.rear = 1.0;
                    // Замах, когда добыча проносится мимо, и рёв ей вслед.
                    if ahead < 7.0 && self.swing.is_none() {
                        self.swing = Some(0.0);
                    }
                    will.jaw = if self.beat < 1.9 || (2.6..3.9).contains(&self.beat) { 1.0 } else { 0.1 };
                    self.growl();
                    if (2.6..2.6 + dt).contains(&self.beat) {
                        self.roar = true;
                    }
                }
                if let Some(at) = &mut self.swing {
                    *at += dt;
                    if *at < LUNGE {
                        will.swipe = Some((-off.signum(), *at / LUNGE));
                    }
                }
                if ahead < 0.0 || passed > 0.0 {
                    self.act = Act::Edge { passed: passed + dt };
                }
                if passed > 5.0 || t > 14.0 {
                    self.go(Act::Quit);
                    self.t = 5.1;
                }
            }
            Act::Chase => {
                self.hunger.step(prey, dt);
                // На скорости он срезает мелкие дуги райдера, а не повторяет каждую.
                let look = 5.5 + 0.22 * self.speed + 0.55 * (self.speed - 13.0).max(0.0);
                // Обогнал добычу или срезал угол: след догоняет его по ближайшей точке, иначе он вернулся бы к старой.
                let (mut best, from) = (xz(here).distance_squared(self.trail.at(self.at)), self.at);
                for i in from + 1..(from + 40).min(self.trail.count) {
                    let d = xz(here).distance_squared(self.trail.at(i));
                    if d < best {
                        (best, self.at) = (d, i);
                    }
                }
                while self.at + 1 < self.trail.count && (self.trail.at(self.at) - xz(here)).length() < look {
                    self.at += 1;
                }
                let left = (self.trail.count - 1 - self.at) as f32;
                let near = xz(here).distance(self.trail.at(self.at));
                // Сколько бежать до добычи по её следу; вблизи просто расстояние.
                let path = if left < 1.0 { flat.length() } else { left + near };
                // В конце следа ведёт с упреждением.
                let aim = if left < 1.0 { xz(prey.pos + prey.vel * (0.30 + 0.02 * path).min(0.6)) } else { self.trail.at(self.at) };
                target = yaw_of(aim - xz(here));

                let urge = self.hunger.urge();
                // Чем быстрее едут, тем больше отрыв: скорость должна вознаграждаться.
                let breath = 1.2 * wobble(t * 0.7, 3.0);
                let keep = (7.5 + (prey.pace - 9.0) * 0.95).clamp(7.0, 14.0) + breath;
                want = prey.pace + 0.75 * (path - lerp(keep, 0.0, urge));
                want = want.max(lerp(5.0, 12.5, urge)).min(TOP_SPEED + CATCH_UP * smooth((path - 10.0) / 9.0) + SPRINT * smooth((path - 20.0) / 10.0));
                // Тормозной путь считает заранее. Пока хватать рано, встаёт у самых пяток, а не проскакивает мимо.
                let (room, extra) = if self.hunger.ready() { (CHEST, 5.0) } else { (CHEST + 1.9, 0.0) };
                let stop = prey.vel.length() + extra + (16.0 * (path - room).max(0.0)).sqrt();
                if want > stop || self.speed > stop {
                    want = want.min(stop);
                    brake = 17.0;
                }
                if self.gap(prey) < -1.0 && prey.vel.length() > 3.0 {
                    // Проскочил вперёд: не кружит по трассе, а притормаживает и пропускает добычу мимо себя.
                    target = yaw_of(route.dir(self.s, 5.0));
                    want = (prey.pace - 5.0).max(2.0);
                    brake = 14.0;
                }
                // Разгон у медведя взрывной, но не мгновенный.
                push = 7.5;
                will.ears = 1.0;
                will.jaw = 0.28 + 0.16 * wobble(t * 5.0, 1.0).max(0.0) + if t % 5.5 < 0.7 && t > 2.0 { 0.55 } else { 0.0 };
                let bark = t > 2.0 && t % 5.5 < dt;
                self.roar = bark;
                self.closest = self.closest.min(if t > 2.5 { path } else { f32::MAX });
                // Перед самой кромкой отставать нельзя: срезал лесом и выбегает сбоку, пока на него не смотрят.
                let left = lanes.edge.map_or(f32::MAX, |e| e - prey.s);
                if !seen && (95.0..145.0).contains(&left) && !(-17.0..2.0).contains(&ahead) && prey.pace >= BRISK - 1.0 && !prey.down {
                    self.cut_in(world, route, lanes, prey);
                    return;
                }
                if path > LOST && !seen {
                    self.reappear(world, route, lanes, prey);
                    return;
                }
                if self.outrun(route, lanes, prey, ahead, path) {
                    self.growl();
                }
                if self.hunger.ready() && dist < 6.0 && self.gait.on_snow() {
                    let side = if heading(self.course).perp_dot(flat) > 0.0 { -1.0 } else { 1.0 };
                    self.go(Act::Lunge { side });
                    self.growl();
                    will.leap = Some(2.3);
                }
            }
            Act::Lunge { side } => {
                let k = (t / LUNGE).min(1.0);
                will.swipe = Some((side, k));
                // Грудь вскидывается вместе с замахом и падает вместе с ударом.
                will.rear = if k < 0.45 { 0.30 } else { 0.0 };
                will.jaw = 1.0;
                will.ears = 1.0;
                target = yaw_of(flat + xz(prey.vel) * 0.15);
                // Скорость такая, чтобы оказаться у цели к удару, но не проскочить сквозь неё.
                let rest = ((STRIKE - k) * LUNGE).max(0.12);
                want = (prey.vel.length() + (flat.length() - CHEST) / rest).clamp(3.0, TOP_SPEED + 1.0);
                push = 22.0;
                brake = 22.0;
                let hit = k >= STRIKE && flat.length() < REACH || k > 0.3 && flat.length() < CHEST;
                if hit && to.y.abs() < 2.5 {
                    self.caught = true;
                    self.go(Act::Over { side });
                } else if k >= 1.0 {
                    // Увернулся: погоня продолжается с передышкой.
                    self.hunger = Hunger(0.35);
                    self.go(Act::Chase);
                }
            }
            Act::Over { side } => {
                brake = 13.0;
                if flat.length() > 1.6 {
                    target = yaw_of(flat);
                }
                if self.speed < 0.6 {
                    will.rear = 1.0;
                    will.jaw = 1.0;
                    self.growl();
                }
                // Замах доводится до конца уже после удара.
                let k = STRIKE + t / LUNGE;
                if k < 1.0 {
                    will.jaw = 1.0;
                    will.swipe = Some((side, k));
                }
            }
            Act::Quit => {
                brake = 6.5;
                push = 0.0;
                if self.speed < 0.4 {
                    target = yaw_of(flat);
                }
                let after = t - 2.6;
                if after > 0.0 && after < 2.4 {
                    will.rear = 1.0;
                    if after > 0.55 && after < 1.7 {
                        will.jaw = 1.0;
                        self.growl();
                    }
                } else if after >= 2.4 {
                    will.sit = 1.0;
                }
                if after > 6.0 {
                    self.go(Act::Leave);
                }
            }
            Act::Leave => {
                // Уходит в лес, прочь от трассы.
                let d = route.dir(self.s, 6.0);
                let away = xz(here) - route.at(self.s);
                let out = Vec2::new(d.y, -d.x) * if away.perp_dot(d) < 0.0 { -1.0 } else { 1.0 };
                target = yaw_of(out - d * 0.7);
                want = if t < 0.8 { 0.0 } else { 2.0 + smooth((t - 3.0) / 2.0) };
                push = 1.8;
                will.gaze = None;
            }
        }

        // Цель сбоку или сзади: сначала разворот, потом разгон.
        if self.act == Act::Chase {
            want *= lerp(1.0, 0.3, smooth((turn(target - self.course).abs() - 0.8) / 1.2));
        }
        if self.narrow > 0.55 && self.speed > 7.0 && !matches!(self.act, Act::Edge { .. } | Act::Lunge { .. }) {
            want = want.min(self.speed * (1.25 - 0.6 * self.narrow));
            brake = brake.max(14.0);
        }
        // --- скорость ---
        let gain = (want - self.speed).clamp(-brake * dt, push * dt);
        // В воздухе не оттолкнуться.
        self.speed = (self.speed + gain * if self.gait.on_snow() { 1.0 } else { 0.15 }).max(0.0);

        // --- курс ---
        if self.tick.is_multiple_of(4) || self.t <= dt {
            self.dodge = if matches!(self.act, Act::Edge { .. }) { target } else {
                let (yaw, tight) = self.steer(field, target, out);
                self.narrow = tight;
                yaw
            };
        }
        let err = turn(self.dodge - self.course);
        // На скорости поворот держит сцепление, на месте переступает.
        let limit = (self.grip() / self.speed.max(0.1)).min(if self.speed < 1.0 { 1.7 } else { 3.0 });
        let aim = (err * 4.5).clamp(-limit, limit) * if self.gait.on_snow() { 1.0 } else { 0.25 };
        self.rate += (aim - self.rate) * ease(9.0, dt);
        self.course = turn(self.course + self.rate * dt);
        let mut p = xz(self.gait.body.pos);
        if field.push_out(&mut p, 0.42 * BEAR_SCALE).is_some() {
            (self.gait.body.pos.x, self.gait.body.pos.z) = (p.x, p.y);
        }

        // --- прыжок через ствол ---
        if matches!(self.act, Act::Chase | Act::Flank { .. } | Act::Miss { .. }) && will.leap.is_none() && self.gait.on_snow() && self.speed > 5.0 {
            (will.tempo, will.leap) = self.jump(world, field, fallen);
        }
        will.speed = self.speed;
        will.course = self.course;
        will.rate = self.rate;
        self.gait.step(world, &will, dt);
        let b = self.gait.body.pos;
        if !b.is_finite() {
            *self = Self::behind(world, route, lanes, self.gap, prey);
            return;
        }
        self.vel = (b - self.prev.pos) / dt;
        self.s = route.locate(xz(b), Some(self.s)).0;
        let near = 1.0 - smooth((dist - 3.0) / 15.0);
        let aim = if self.hunting() { (0.25 + 0.75 * near).max(0.9 * self.hunger.urge() * near.sqrt()) } else if matches!(self.act, Act::Den { .. } | Act::Edge { .. }) { 0.35 } else { 0.0 };
        self.threat += (aim - self.threat) * ease(2.5, dt);
    }

    /// Пора ли обойти добычу сбоку. Только быструю: медленную он просто догоняет.
    fn outrun(&mut self, route: &Route, lanes: &Lanes, prey: &Prey, ahead: f32, path: f32) -> bool {
        let brisk = prey.pace >= BRISK && self.hunger.0 <= 0.2;
        if prey.pace < BRISK - 1.0 || prey.down || self.hunger.0 > 0.6 || !(-30.0..0.0).contains(&ahead) || path > 40.0 {
            return false;
        }
        // Сколько секунд уйдёт, чтобы поравняться.
        let lead = prey.pace * (-ahead / 6.0 + 0.6);
        let last = lanes.edge.is_some_and(|e| {
            let left = e - prey.s - lead;
            (18.0..(prey.pace * 6.8).max(70.0)).contains(&left)
        });
        while lanes.spots.get(self.next).is_some_and(|s| *s < prey.s + lead - 45.0) {
            self.next += 1;
        }
        if !last && (!brisk || path > 32.0 || lanes.spots.get(self.next).is_none_or(|s| *s > prey.s + lead)) {
            return false;
        }
        // Там, где сейчас просторнее; при равных по очереди.
        let s = prey.s + lead;
        // Внутри поворота путь короче: там он не отстанет.
        let bend = side(route.dir(prey.s, 6.0)).dot(route.dir(s + 30.0, 6.0));
        let room = |k: f32| lanes.room(s, 40.0, k).min(9.0) - 0.8 * prey.off * k + 6.0 * bend * k + if k == self.turn { 1.2 } else { 0.0 };
        let k = if room(1.0) >= room(-1.0) { 1.0 } else { -1.0 };
        if !last {
            self.next += 1;
        }
        self.turn = -k;
        self.go(Act::Flank { side: k, last });
        true
    }

    /// Ближайшая точка следа: с неё начинает погоню.
    fn nearest(&mut self) {
        let p = xz(self.gait.body.pos);
        let mut best = f32::MAX;
        for i in self.trail.first()..self.trail.count {
            let d = (self.trail.at(i) - p).length_squared();
            if d < best {
                (best, self.at) = (d, i);
            }
        }
    }
    /// Отстал и скрылся из виду: срезал лесом.
    fn reappear(&mut self, world: &World, route: &Route, lanes: &Lanes, prey: &Prey) {
        let (roared, closest, next, runs, turn) = (self.roared, self.closest, self.next, self.runs, self.turn);
        let mut b = Self::behind(world, route, lanes, self.gap, prey);
        (b.next, b.runs, b.turn) = (next, runs, turn);
        b.speed = prey.pace.clamp(6.0, TOP_SPEED);
        (b.hunger, b.roared, b.closest) = (Hunger(0.0), roared, closest);
        *self = b;
    }

    /// Последний забег начинает с чистого места за спиной райдера.
    fn cut_in(&mut self, world: &World, route: &Route, lanes: &Lanes, prey: &Prey) {
        self.reappear(world, route, lanes, prey);
        let s = prey.s - 13.0;
        let d = route.dir(s, 4.0);
        let bend = side(d).dot(route.dir(s + 60.0, 6.0));
        let room = |k: f32| lanes.room(s, 80.0, k).min(9.0) + 6.0 * bend * k;
        let k = if room(1.0) >= room(-1.0) { 1.0 } else { -1.0 };
        let at = route.at(s) + side(d) * (k * lanes.room(s, 6.0, k).min(BESIDE + 0.8));
        (self.gait, self.s, self.course, self.dodge) = (Gait::new(world, at, yaw_of(d)), s, yaw_of(d), yaw_of(d));
        self.prev = self.gait.body;
        self.speed = prey.pace + 2.0;
        self.go(Act::Flank { side: k, last: true });
        self.growl();
    }

    /// Веер направлений вокруг желаемого: каждое проезжает мысленно с настоящим радиусом поворота и берёт
    /// самое прямое из свободных. Второе число: насколько тесно и на лучшем пути, 0..1.
    fn steer(&self, field: &Field, target: f32, out: Vec2) -> (f32, f32) {
        let start = xz(self.gait.body.pos);
        let v = self.speed.max(3.0);
        let limit = self.grip() / v;
        let far = 4.0 + v * 1.05;
        let step = 1.15;
        let dt = step / v;
        let mut best = (f32::MAX, target, 0.0);
        for k in [0.0f32, 0.12, -0.12, 0.26, -0.26, 0.45, -0.45, 0.70, -0.70, 1.1, -1.1] {
            let yaw = target + k;
            let (mut p, mut course, mut rate, mut l, mut block) = (start, self.course, self.rate, step, 0.0f32);
            while l < far {
                let aim = (turn(yaw - course) * 4.5).clamp(-limit, limit);
                rate += (aim - rate) * (9.0 * dt).min(1.0);
                course += rate * dt;
                p += heading(course) * step;
                let near = field.near(p).map(|c| away(c, p).0).fold(f32::MAX, f32::min);
                let squeeze = 1.0 - ((near - GIRTH) / (GIRTH * 0.9)).clamp(0.0, 1.0);
                block = block.max(squeeze * (1.10 - 0.6 * l / far));
                l += step;
            }
            let cost = k.abs() * 0.8 + turn(yaw - self.course).abs() * 0.10 + turn(yaw - self.dodge).abs() * 0.15 + block * 5.0 + 0.09 * (p - start - heading(target) * (l - step)).dot(out).max(0.0);
            if cost < best.0 {
                best = (cost, yaw, block);
            }
        }
        (best.1, best.2.min(1.0))
    }

    /// Ствол впереди: подгоняет шаг, чтобы оттолкнуться задними на нужном расстоянии, и прыгает.
    fn jump(&self, world: &World, field: &Field, fallen: &[Hurdle]) -> (f32, Option<f32>) {
        let p = xz(self.gait.body.pos);
        let d = heading(self.course);
        let v = self.speed;
        let mut near: Option<(f32, f32)> = None;
        for h in field.hurdles.iter().chain(fallen) {
            // Большинство стволов далеко: дешёвый отсев до точного пересечения.
            let m = (h.a + h.b) * 0.5;
            if (m - p).length_squared() > 900.0 {
                continue;
            }
            if let Some((l, _)) = cross_segment(p, d, h.a, h.b)
                && l < 22.0
                && near.is_none_or(|n| l < n.0)
            {
                near = Some((l, h.top));
            }
        }
        let Some((l, top)) = near else { return (1.0, None) };
        let up = (2.0 * crate::math::G * (top * 0.62 + 0.10).clamp(0.30, 0.80)).sqrt();
        // Взлёт за половину полёта до ствола, с поправкой на уклон.
        let slope = (world.height(p.x + d.x * l, p.y + d.y * l) - world.height(p.x, p.y)) / l.max(1.0);
        let flight = 2.0 * up / crate::math::G * v * (1.0 - 0.2 * slope);
        let run = l - flight * 0.48;
        if run <= v * 0.012 && l > 0.6 {
            return (1.0, Some(up));
        }
        // Сколько шагов до взлёта при естественном ритме и как его поправить, чтобы попасть в фазу толчка.
        let natural = run / v * cadence(v);
        let need = (TAKEOFF - self.gait.phase).rem_euclid(1.0);
        let whole = (natural - need).round().max(0.0);
        ((((need + whole) / natural.max(0.05)).clamp(0.72, 1.4)), None)
    }

    pub fn view(&self, t: f32, prey: &Prey, steps: u8, roar: bool) -> actors::Bear {
        let body = self.prev.mix(&self.gait.body, t);
        actors::Bear { bones: body.solve(), pos: body.pos, vel: self.vel, gap: self.gap(prey), threat: self.threat, steps, roar }
    }
}
