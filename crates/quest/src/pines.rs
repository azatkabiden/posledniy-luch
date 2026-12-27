//! Падающие сосны: жёсткий стержень на шарнире у корня.
//!
//! Момент тяжести против сопротивления кроны; ветви при ударе работают как пружина с трением, поэтому
//! дерево вздрагивает и затихает. Когда начинать, решает расчёт встречи с райдером: ствол либо
//! ложится перед ним с запасом на прыжок или объезд, либо рушится сразу за спиной.
use crate::ground::{Hurdle, Route};
use crate::math::*;
use crate::view::crown;
use core3d::actors::{FallingTree, List, MAX_DYNAMIC, MAX_FALLING};
use core3d::glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use core3d::level::{EventKind, Level};
use core3d::scene::Collider;
use std::f32::consts::FRAC_PI_2;

/// g·c/(k²) для сужающегося ствола: центр масс на 0.35 высоты, момент инерции 0.17·m·H².
const TORQUE: f32 = G * 0.35 / 0.17;
/// Сопротивление кроны, 1/рад.
const DRAG: f32 = 0.35;
/// Упругость и трение ветвей при контакте со снегом.
const STIFF: f32 = 230.0;
const DAMP: f32 = 9.0;
/// Наклон и угловая скорость, с которыми начинает падать после треска.
const LEAN: f32 = 0.045;
/// Чем меньше времени до райдера, тем сильнее надломлен ствол и тем быстрее он идёт к земле.
const KICKS: [f32; 5] = [0.12, 0.22, 0.34, 0.48, 0.62];
/// Ствол ложится за столько секунд до райдера.
const LEAD: f32 = 1.30;
/// Меньший запас уже нечестен: тогда дерево ждёт и падает за спиной.
const LEAD_MIN: f32 = 0.75;
/// Под такой высотой ствола проходят и райдер стоя, и камера за ним; к ней добавляются ветви.
const CLEAR: f32 = 2.6;
/// Камера проезжает то же место на столько метров позже райдера.
const TAIL: f32 = 8.0;
/// Высота пня, на котором держится корень.
const STUMP: f32 = 0.30;

pub fn trunk_radius(height: f32, r: f32) -> f32 {
    0.0165 * height * (1.0 - r / height).max(0.05).powf(0.8)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Stand,
    /// Событие сработало, ждём нужного момента.
    Armed,
    Fall,
    Rest,
}

#[derive(Clone, Copy, Debug)]
struct Pine {
    root: Vec3,
    yaw: f32,
    height: f32,
    dir: Vec2,
    /// Где трасса пересекает линию падения: метры маршрута и расстояние от корня.
    cross: (f32, f32),
    /// Доля маршрута события; у дерева без события больше 1.
    at: f32,
    state: State,
    /// Угол от вертикали и скорость, прошлый угол для кадра.
    th: f32,
    w: f32,
    old: f32,
    /// Скат по снегу и доворот вокруг своей оси после удара.
    slide: Vec2,
    twist: f32,
    /// Время падения до снега и до безопасной высоты над трассой, для каждого толчка.
    time: [(f32, f32); KICKS.len()],
    kick: usize,
    behind: bool,
    hit: bool,
    calm: f32,
    crack: bool,
    impact: f32,
    spot: Vec3,
}

pub struct Pines {
    items: Vec<Pine>,
    pub fallen: Vec<Hurdle>,
}
/// Копия сразу с местом под любой уровень: снимки перемотки переживают его смену и не выделяют память на ходу.
impl Clone for Pines {
    fn clone(&self) -> Self {
        let mut out = Self { items: Vec::with_capacity(MAX_FALLING), fallen: Vec::with_capacity(MAX_FALLING) };
        out.clone_from(self);
        out
    }
    fn clone_from(&mut self, o: &Self) {
        self.items.clone_from(&o.items);
        self.fallen.clone_from(&o.fallen);
    }
}

impl Pine {
    fn axis(&self, th: f32) -> Vec3 {
        let (s, c) = th.sin_cos();
        Vec3::new(self.dir.x * s, c, self.dir.y * s)
    }
    fn point(&self, th: f32, r: f32) -> Vec3 {
        self.root + self.axis(th) * r
    }
    /// Угол от вертикали, при котором ствол ложится на рельеф, и расстояние до точки опоры.
    fn rest(&self, level: &Level) -> (f32, f32) {
        // Ближе четверти длины опоры нет: комель стоит на пне.
        let mut best = (-FRAC_PI_2 * 0.9, self.height);
        for k in 3..=12 {
            let r = self.height * k as f32 / 12.0;
            let p = xz(self.root) + self.dir * r;
            // Чем гуще крона, тем выше она держит ствол; под весом ветви сминаются.
            let bed = (0.08 + 0.014 * (self.height - r) + trunk_radius(self.height, r) * 0.6) * (2.0 * r / self.height).min(1.0);
            let a = ((level.world.height(p.x, p.y) + bed - self.root.y) / r).atan();
            if a > best.0 {
                best = (a, r);
            }
        }
        (FRAC_PI_2 - best.0, best.1)
    }
    fn spin_up(&self, th: f32, w: f32) -> f32 {
        TORQUE / self.height * th.sin() - DRAG * w * w.abs()
    }
    /// Проиграть падение заранее: через сколько ляжет и как долго под ним можно проехать.
    fn forecast(&mut self, level: &Level) {
        let (end, _) = self.rest(level);
        // Райдер может ехать и ближе к корню, где ствол ниже.
        let near = (self.cross.1 - 3.0).max(3.0);
        let clear = CLEAR + crown(self.height, near / self.height);
        for (k, kick) in KICKS.into_iter().enumerate() {
            let (mut th, mut w, mut t, dt) = (LEAN, kick, 0.0, 1.0 / 60.0);
            let mut safe = 0.0;
            while th < end && t < 12.0 {
                w += self.spin_up(th, w) * dt;
                th += w * dt;
                t += dt;
                if near * (end - th).clamp(0.0, FRAC_PI_2).sin() > clear {
                    safe = t;
                }
            }
            self.time[k] = (t, safe);
        }
    }
    fn step(&mut self, level: &Level, s: f32, pace: f32, dt: f32) {
        self.crack = false;
        self.impact = 0.0;
        self.old = self.th;
        match self.state {
            State::Stand | State::Rest => {}
            State::Armed => {
                let left = self.cross.0 - s;
                let eta = left / pace.max(4.0);
                let go = if self.behind { left < -TAIL || (left + TAIL) / pace.max(4.0) <= self.time[self.kick].1 - 0.1 } else { eta <= self.time[self.kick].0 + LEAD };
                if go {
                    self.state = State::Fall;
                    (self.th, self.w) = (LEAN, KICKS[self.kick]);
                    self.old = 0.0;
                    self.crack = true;
                }
            }
            State::Fall => {
                let (end, r) = self.rest(level);
                let mut a = self.spin_up(self.th, self.w);
                let deep = self.th - end;
                if deep > 0.0 {
                    if !self.hit {
                        self.hit = true;
                        self.impact = self.w * self.height * 0.7;
                        self.spot = self.point(self.th, r);
                        // Комель соскакивает с пня и немного едет вниз по склону.
                        let m = xz(self.point(self.th, self.height * 0.4));
                        let n = level.world.normal(m.x, m.y);
                        self.slide = (xz(n) * 2.2 + self.dir * 0.25).clamp_length_max(1.1);
                    }
                    a -= STIFF * deep;
                    self.w = (self.w + a * dt) / (1.0 + DAMP * dt);
                } else {
                    // Райдер разогнался и успевает к самому удару: ствол доламывается быстрее, проезд остаётся честным.
                    let eta = (self.cross.0 - s) / pace.max(4.0);
                    if !self.behind && eta > 0.0 && eta < LEAD_MIN + (end - self.th) / self.w.max(0.3) {
                        a += TORQUE / self.height * 1.1;
                    }
                    self.w += a * dt;
                }
                self.th += self.w * dt;
                if self.hit {
                    let k = ease(2.4, dt);
                    let d = self.slide * dt;
                    self.root.x += d.x;
                    self.root.z += d.y;
                    let low = level.world.height(self.root.x, self.root.z) + STUMP * 0.6;
                    self.root.y += (low - self.root.y) * ease(3.0, dt);
                    // Катится вокруг оси настолько, насколько съехал поперёк неё.
                    self.twist += self.dir.perp_dot(d) * 0.5;
                    self.slide -= self.slide * k;
                    let still = self.w.abs() < 0.004 && self.slide.length() < 0.02;
                    self.calm = if still { self.calm + dt } else { 0.0 };
                    if self.calm > 0.35 {
                        self.state = State::Rest;
                        self.w = 0.0;
                        self.old = self.th;
                    }
                }
            }
        }
    }
    fn transform(&self, t: f32) -> Mat4 {
        let th = lerp(self.old, self.th, t);
        let tilt = Quat::from_axis_angle(Vec3::new(self.dir.y, 0.0, -self.dir.x), th);
        let q = Quat::from_axis_angle(self.axis(th), self.twist) * tilt * Quat::from_rotation_y(self.yaw);
        Mat4::from_translation(self.root) * Mat4::from_mat3(Mat3::from_quat(q) * self.height)
    }
    fn down(&self) -> bool {
        matches!(self.state, State::Fall | State::Rest)
    }
}

impl Pines {
    pub const HEAP: usize = MAX_FALLING * (size_of::<Pine>() + size_of::<Hurdle>());
    pub fn new(level: &Level, route: &Route) -> Self {
        let mut items: Vec<Pine> = level
            .data
            .loose_trees
            .iter()
            .take(MAX_FALLING)
            .map(|t| Pine {
                root: t.pos, yaw: t.yaw, height: t.height.max(2.0), dir: Vec2::X, cross: (0.0, 0.0), at: 2.0, state: State::Stand, th: 0.0, w: 0.0, old: 0.0, slide: Vec2::ZERO,
                twist: 0.0, time: [(0.0, 0.0); KICKS.len()], kick: 0, behind: false, hit: false, calm: 0.0, crack: false, impact: 0.0, spot: t.pos,
            })
            .collect();
        for e in &level.data.events {
            if let EventKind::TreeFall { tree, dir } = e.kind
                && let Some(p) = items.get_mut(tree as usize)
            {
                p.dir = dir.normalize_or(Vec2::X);
                p.at = e.at;
                p.cross = meeting(route, xz(p.root), p.dir, p.height);
                p.forecast(level);
            }
        }
        let n = items.len();
        Self { items, fallen: Vec::with_capacity(n) }
    }
    /// Метры трассы, поперёк которых упадут сосны.
    pub fn crossings(&self) -> Vec<f32> {
        self.items.iter().filter(|p| p.at <= 1.0).map(|p| p.cross.0).collect()
    }
    /// Вернуть стоять деревья, чьи события ещё впереди.
    pub fn rewind(&mut self, level: &Level, progress: f32) {
        for (p, t) in self.items.iter_mut().zip(&level.data.loose_trees) {
            if p.at > progress {
                (p.root, p.th, p.w, p.old, p.slide, p.twist) = (t.pos, 0.0, 0.0, 0.0, Vec2::ZERO, 0.0);
                (p.hit, p.calm, p.state) = (false, 0.0, State::Stand);
            }
        }
    }
    pub fn arm(&mut self, tree: u16, s: f32, pace: f32) {
        if let Some(p) = self.items.get_mut(tree as usize).filter(|p| p.state == State::Stand) {
            // Тот, кто сейчас едет медленно, скорее всего разгонится.
            let eta = (p.cross.0 - s) / pace.max(4.0).max(0.5 * pace + 7.0);
            let last = KICKS.len() - 1;
            p.kick = (0..last).find(|&k| eta >= p.time[k].0 + LEAD).unwrap_or(last);
            let behind = eta < p.time[p.kick].0 + LEAD_MIN;
            if behind {
                p.kick = 0;
            }
            (p.state, p.behind) = (State::Armed, behind);
        }
    }
    pub fn step(&mut self, level: &Level, s: f32, pace: f32, dt: f32) {
        self.fallen.clear();
        for p in &mut self.items {
            p.step(level, s, pace, dt);
            // Когда ствол уже низко, медведь считает его препятствием.
            if p.down() && p.th > 1.0 {
                let (end, m) = (p.point(p.th, p.height * 0.92), p.point(p.th, p.height * 0.5));
                let top = (m.y - level.world.height(m.x, m.z) + trunk_radius(p.height, p.height * 0.5)).clamp(0.2, 1.3);
                self.fallen.push(Hurdle { a: xz(p.root), b: xz(end), top });
            }
        }
    }
    /// Удары и треск этого шага: (скорость, точка).
    pub fn impacts(&self) -> impl Iterator<Item = (f32, Vec3)> {
        self.items.iter().filter(|p| p.impact > 0.0).map(|p| (p.impact, p.spot))
    }
    /// События шага, которые кадр обязан передать наружу: (номер, треск, удар, место).
    pub fn events(&self) -> impl Iterator<Item = (usize, bool, f32, Vec3)> {
        self.items.iter().enumerate().filter(|(_, p)| p.crack || p.impact > 0.0).map(|(i, p)| (i, p.crack, p.impact, p.spot))
    }
    pub fn view(&self, t: f32, flash: &[(bool, f32, Vec3); MAX_FALLING], out: &mut List<FallingTree, MAX_FALLING>) {
        out.clear();
        for (i, p) in self.items.iter().enumerate() {
            let (crack, impact, at) = flash[i];
            out.push(FallingTree { index: i as u16, transform: p.transform(t), spin: if p.state == State::Fall { p.w } else { 0.0 }, impact, at: if impact > 0.0 { at } else { p.spot }, crack });
        }
    }
    /// Препятствия рядом с райдером. Стоячее дерево это цилиндр, лежачее ряд коробок, падающее ряд шаров.
    pub fn colliders(&self, near: Vec3, out: &mut List<Collider, MAX_DYNAMIC>) {
        for p in &self.items {
            let r = trunk_radius(p.height, 0.1 * p.height).max(0.16);
            if p.th < 0.12 {
                if xz(p.root - near).length() < 30.0 {
                    out.push(Collider::Cylinder { base: p.root, radius: r + 0.1, height: p.height * 0.9 });
                }
                continue;
            }
            let u = p.axis(p.th);
            let c = (near - p.root).dot(u).clamp(0.0, p.height);
            if (p.root + u * c - near).length() > 25.0 {
                continue;
            }
            let lying = p.th > 1.05;
            let step = if lying { 1.0 } else { 0.42 };
            let n = (4.5 / step) as i32;
            for k in -n..=n {
                let l = c + k as f32 * step;
                // Тонкая макушка не держит.
                if !(0.0..=p.height * 0.93).contains(&l) {
                    continue;
                }
                let q = p.root + u * l;
                let r = trunk_radius(p.height, l).max(0.09);
                out.push(if lying {
                    Collider::Box { center: q, half: Vec3::new(r, r, step * 0.55), yaw: yaw_of(p.dir) }
                } else {
                    Collider::Sphere { center: q, radius: r + 0.05 }
                });
            }
        }
    }
    /// Райдер придавлен лежащим или падающим стволом.
    pub fn pins(&self, p: Vec3) -> bool {
        self.items.iter().filter(|t| t.th > 0.9).any(|t| {
            let u = t.axis(t.th);
            let l = (p - t.root).dot(u);
            (0.0..t.height * 0.93).contains(&l) && (t.root + u * l - p).length() < trunk_radius(t.height, l) + 0.15
        })
    }
}

/// Где трасса пересекает линию падения. Не пересекает: берём ближайшее место маршрута к середине ствола.
fn meeting(route: &Route, root: Vec2, dir: Vec2, height: f32) -> (f32, f32) {
    let (mid, _) = route.locate(root + dir * height * 0.5, None);
    let mut best: Option<(f32, f32)> = None;
    let mut s = mid - 30.0;
    while s < mid + 30.0 {
        let (a, b) = (route.at(s), route.at(s + 2.0));
        let d = (b - a).normalize_or(Vec2::Y);
        if let Some((l, u)) = cross_segment(a, d, root, root + dir * height)
            && l <= 2.0
        {
            best = Some((s + l, u * height));
            break;
        }
        s += 2.0;
    }
    best.unwrap_or((mid, height * 0.5))
}
