//! Перила: линия скольжения, мягкий захват, баланс и сход.
//!
//! На перилах доска едет по кривой: скорость вдоль неё одна, а поперёк остаётся только равновесие.
//! Захват не переставляет райдера: оставшийся сдвиг и поперечную скорость гасит пружина за десятую долю секунды.
use crate::Input;
use crate::math::*;
use crate::ride::{AIR_DENSITY, G, MASS, Outcome, Ride};
use core3d::glam::{Quat, Vec3};
use core3d::level::{LevelData, RailKind};
use core3d::scene::World;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Наклон, после которого райдер сходит вбок.
const TIP: f32 = 0.60;
/// Как быстро гаснет сдвиг при захвате, рад/с.
const SETTLE: f32 = 32.0;

/// Готовая линия: точки, пройденный путь, касательные.
pub struct Track {
    kind: RailKind,
    points: Vec<Vec3>,
    dist: Vec<f32>,
    tangents: Vec<Vec3>,
    half: f32,
    lo: Vec3,
    hi: Vec3,
}

/// Нрав перил: трение, неустойчивость, отзывчивость на руль, вес бокового стука.
struct Nature {
    rub: f32,
    tippy: f32,
    steer: f32,
    rough: f32,
}

impl Track {
    fn new(kind: RailKind, points: &[Vec3], width: f32) -> Option<Self> {
        if points.len() < 2 {
            return None;
        }
        let n = points.len();
        let mut dist = vec![0.0; n];
        for i in 1..n {
            dist[i] = dist[i - 1] + points[i].distance(points[i - 1]);
        }
        let tangents = (0..n).map(|i| norm_or(points[(i + 1).min(n - 1)] - points[i.saturating_sub(1)], Vec3::Z)).collect();
        let (lo, hi) = points.iter().fold((points[0], points[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        Some(Self { kind, points: points.to_vec(), dist, tangents, half: width * 0.5, lo, hi })
    }
    pub fn length(&self) -> f32 {
        *self.dist.last().unwrap()
    }
    /// Место на линии: точка и касательная. Кривая Эрмита по точкам, поэтому стыков не чувствуется.
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let n = self.points.len();
        let i = self.dist.partition_point(|d| *d <= s).clamp(1, n - 1) - 1;
        let l = (self.dist[i + 1] - self.dist[i]).max(1e-3);
        let t = (s - self.dist[i]) / l;
        let (p, q, a, b) = (self.points[i], self.points[i + 1], self.tangents[i], self.tangents[i + 1]);
        if !(0.0..=1.0).contains(&t) {
            // За концами линия продолжается прямо.
            return if t < 0.0 { (p + a * (t * l), a) } else { (q + b * ((t - 1.0) * l), b) };
        }
        let (t2, t3) = (t * t, t * t * t);
        let (ma, mb) = (a * l, b * l);
        let pos = p * (2.0 * t3 - 3.0 * t2 + 1.0) + ma * (t3 - 2.0 * t2 + t) + q * (3.0 * t2 - 2.0 * t3) + mb * (t3 - t2);
        let d = (p - q) * (6.0 * t2 - 6.0 * t) + ma * (3.0 * t2 - 4.0 * t + 1.0) + mb * (3.0 * t2 - 2.0 * t);
        (pos, norm_or(d, a))
    }
    /// Ближайшее по горизонтали место линии.
    fn locate(&self, p: Vec3) -> f32 {
        let mut best = (f32::MAX, 0.0);
        for i in 0..self.points.len() - 1 {
            let (a, b) = (xz(self.points[i]), xz(self.points[i + 1]));
            let (d, q) = (b - a, xz(p) - a);
            let mut t = d.dot(q) / d.length_squared().max(1e-6);
            // Крайние отрезки продолжаются за концы.
            t = t.clamp(if i == 0 { -1e3 } else { 0.0 }, if i + 2 == self.points.len() { 1e3 } else { 1.0 });
            let e = (q - d * t).length_squared();
            if e < best.0 {
                best = (e, self.dist[i] + t * (self.dist[i + 1] - self.dist[i]));
            }
        }
        best.1
    }
    fn near(&self, p: Vec3, r: f32) -> bool {
        (p - p.clamp(self.lo, self.hi)).length_squared() < r * r
    }
    fn nature(&self) -> Nature {
        let n = |rub, tippy, steer, rough| Nature { rub, tippy, steer, rough };
        match self.kind {
            RailKind::Steel => n(0.045, 2.4, 3.6, 0.5),
            RailKind::Box => n(0.065, 0.5, 2.6, 0.3),
            RailKind::Log => n(0.100, 1.5, 3.2, 1.6),
            // По широкому настилу просто едут, а конёк крыши узкий.
            RailKind::Edge if self.half > 0.4 => n(0.070, 0.0, 1.4, 1.0),
            RailKind::Edge => n(0.080, 1.9, 3.4, 0.9),
        }
    }
}

#[derive(Default)]
pub struct Rails(Vec<Track>);
impl Rails {
    pub fn new(data: &LevelData) -> Self {
        Self(data.rails.iter().filter_map(|r| Track::new(r.kind, &r.points, r.width)).collect())
    }
    /// Начала перил и их горизонтальные направления.
    pub fn starts(&self) -> impl Iterator<Item = (Vec3, Vec3)> {
        self.0.iter().map(|r| (r.points[0], Vec3::new(r.tangents[0].x, 0.0, r.tangents[0].z)))
    }
}

/// Уже расставленных ног: лыжам вдоль не уместиться.
fn narrow(t: &Track) -> bool {
    t.half < 0.17
}

/// Скольжение: место на линии и всё, что вокруг неё качается.
#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub id: usize,
    pub kind: RailKind,
    pub s: f32,
    pub length: f32,
    pub v: f32,
    /// Скорость ног-подвески поперёк линии вверх.
    vn: f32,
    /// Сдвиг доски от линии: вбок и вверх. После захвата гаснет.
    side: S1,
    high: S1,
    /// Наклон тела вправо, рад.
    pub tilt: S1,
    /// Угол доски от направления хода, + вправо.
    pub yaw: S1,
    yaw_to: f32,
    turned: bool,
    held: f32,
    pub time: f32,
    pub tangent: Vec3,
    pub normal: Vec3,
}
impl Slide {
    /// 0 доска вдоль, 1 поперёк.
    pub fn across(&self) -> f32 {
        self.yaw.x.sin().abs()
    }
}

impl Ride {
    /// Запрыгнуть самому: райдер едет точно на перила, а их начало выше снега. Возвращает, приседать ли сейчас.
    pub(crate) fn hop(&self, world: &World, rails: &Rails) -> bool {
        let flat = Vec3::new(self.vel.x, 0.0, self.vel.z);
        let speed = flat.length();
        if speed < 4.0 || self.slide.is_some() || self.flight.is_some() || self.brake > 0.5 {
            return false;
        }
        rails.0.iter().filter(|r| r.near(self.pos, 14.0)).any(|r| {
            let (p, t) = r.at(0.0);
            let (d, level) = (p - self.pos, norm_or(Vec3::new(t.x, 0.0, t.z), Vec3::Z));
            let right = level.cross(Vec3::Y);
            let time = (d.dot(level) + 0.3) / speed;
            // Высота начала над снегом перед ним.
            let q = p - level * 0.6;
            let step = p.y - t.y / Vec3::new(t.x, 0.0, t.z).length().max(0.1) * 0.6 - world.height(q.x, q.z);
            let aside = d.dot(right) - flat.dot(right) * time;
            (0.36..0.74).contains(&time) && (0.14..0.80).contains(&step) && aside.abs() < 0.9 && d.dot(right).abs() < 1.0 && flat.dot(level) > 0.9 * speed
        })
    }

    /// Подвести к перилам и встать на них, если доска уже там.
    pub(crate) fn meet_rails(&mut self, rails: &Rails, input: &Input, dt: f32) {
        self.off_rail += dt;
        let flat = Vec3::new(self.vel.x, 0.0, self.vel.z);
        let speed = flat.length();
        if speed < 2.0 || self.flight.is_some_and(|f| f.flipping() && f.rem > 0.5) {
            return;
        }
        let dir = flat / speed;
        for (id, r) in rails.0.iter().enumerate() {
            if !r.near(self.pos, 16.0) {
                continue;
            }
            let (s, len) = (r.locate(self.pos), r.length());
            let (p, t) = r.at(s);
            let level = norm_or(Vec3::new(t.x, 0.0, t.z), dir);
            let right = level.cross(Vec3::Y);
            let (aside, along) = ((self.pos - p).dot(right), dir.dot(level));
            let wide = (r.half - 0.13).max(0.0);
            let miss = aside.abs() - wide;
            if s > len - 0.8 || along < 0.76 || miss > 1.6 {
                continue;
            }
            let high = self.pos.y - p.y;
            let from_above = high > -0.30;

            // --- подвести: заезд с горки, прыжок сверху ---
            let to_start = -s;
            let aims = to_start > 0.0 && to_start < 13.0 && high < 1.2 || s >= 0.0 && self.flight.is_some() && from_above;
            // Руль в другую сторону значит «мимо».
            let agree = 1.0 - smooth((input.steer * aside.signum() - 0.25) / 0.4) * smooth((aside.abs() - 0.25) / 0.3);
            let reach = if to_start > 0.0 { 1.25 - 0.02 * to_start } else { 0.75 };
            if aims && miss < reach && agree > 0.0 && (id, true) != (self.last_rail.0, self.off_rail < 0.5) {
                let drift = self.vel.dot(right);
                // Время до места, где сдвига уже не должно быть.
                let left = if to_start > 0.0 { (to_start / speed).max(0.12) } else { 0.16 };
                let goal = if wide > 0.0 { aside.clamp(-wide, wide) - aside } else { -aside };
                let want = (6.0 * goal / (left * left) - 4.0 * drift / left).clamp(-7.0, 7.0);
                self.vel += right * (want * agree * dt);
            }

            // --- встать ---
            let up = self.vel.dot(Vec3::Y) - speed * t.y / Vec3::new(t.x, 0.0, t.z).length().max(0.1);
            let grounded = self.flight.is_none();
            let catch = if grounded { s > -1.4 && s < 1.6 && high > -0.32 && high < 0.30 } else { s > -0.10 && high < 0.03 && high > -0.32 && up < 1.0 };
            let again = self.last_rail.0 == id && self.off_rail < 0.25;
            if !catch || miss > if grounded { 0.35 } else { 0.42 } || again || self.popping > 0.0 && self.flight.is_none() {
                continue;
            }
            self.mount(id, r, s, right * aside + Vec3::Y * high);
            return;
        }
    }

    fn mount(&mut self, id: usize, r: &Track, s: f32, off: Vec3) {
        let (_, t) = r.at(s);
        let n = ortho(Vec3::Y, t);
        let right = t.cross(n);
        let v = self.vel.dot(t);
        let vn = self.vel.dot(n);
        if let Some(f) = self.flight.take() {
            self.impact = self.impact.max(0.7 * -vn);
            self.mass = self.pos + n * (self.leg * self.up.dot(n).max(0.35));
            self.landed = f.goal > 0.0;
        }
        let fwd = ortho(self.fwd, n);
        let yaw = fwd.dot(right).atan2(fwd.dot(t));
        // Доска остаётся вдоль или поперёк, смотря к чему ближе.
        let mut turns = (yaw / FRAC_PI_2).round();
        if self.ski {
            turns = 0.0;
            if narrow(r) {
                // На трубу двумя лыжами встают только поперёк, в ту сторону, куда уже развёрнуты.
                turns = if yaw.abs() > 0.08 { yaw.signum() } else if self.yaw_rate.abs() > 0.4 { self.yaw_rate.signum() } else { [1.0, -1.0][id % 2] };
            }
        }
        let slip = self.vel.dot(right);
        self.slide = Some(Slide {
            id,
            kind: r.kind,
            s,
            length: r.length(),
            v,
            vn,
            side: S1 { x: off.dot(right), v: slip },
            high: S1 { x: off.dot(n), v: 0.0 },
            // Криво заехал: балансировать придётся с первой секунды.
            tilt: S1 { x: (self.up.dot(right).atan2(self.up.dot(n))).clamp(-0.3, 0.3), v: (-slip * 0.12).clamp(-0.4, 0.4) },
            yaw: S1 { x: yaw, v: self.yaw_rate.clamp(-6.0, 6.0) },
            yaw_to: turns * FRAC_PI_2,
            turned: false,
            held: 0.0,
            time: 0.0,
            tangent: t,
            normal: n,
        });
        self.parked = false;
        self.ground_time = 0.0;
        self.brake_side = 0.0;
        self.sway_off();
    }

    pub(crate) fn step_rail(&mut self, world: &World, rails: &Rails, input: &Input, dt: f32) -> Outcome {
        let mut sl = self.slide.unwrap();
        let r = &rails.0[sl.id];
        let k = r.nature();
        self.ground_time += dt;
        sl.time += dt;
        let (_, t0) = r.at(sl.s);
        let n0 = ortho(Vec3::Y, t0);
        let gn = G * n0.y;

        // --- ноги: та же пружина, что и на снегу ---
        let cos = self.up.dot(n0).max(0.35);
        let h = (self.mass - self.pos).dot(n0);
        let lift = self.legs(h, cos, sl.vn, gn);
        self.load += (lift / G - self.load) * ease(60.0, dt);
        // Перегиб линии вниз разгружает, вверх вжимает.
        let (_, t1) = r.at(sl.s + sl.v * dt);
        let bend = (t1 - t0).dot(n0) / dt * sl.v;
        sl.vn += (lift - gn - bend) * dt;

        // --- ход ---
        let speed = sl.v.abs();
        let area = lerp(0.62, 0.36, smooth(self.tuck));
        let rub = k.rub * (1.0 + 0.7 * sl.across()) * (lift + 2.0 * self.brake);
        let drag = 0.5 * AIR_DENSITY * area / MASS * speed * speed;
        sl.v += (-G * t0.y - (rub + drag).min(speed / dt) * sl.v.signum()) * dt;
        // Совсем встать на перилах нельзя: подталкивается корпусом.
        if sl.v < 2.5 {
            sl.v += 2.2 * dt;
        }
        sl.s += sl.v * dt;
        let left = (sl.length - sl.s) / sl.v.max(1.0);

        // --- доска вдоль или поперёк ---
        let quarter = FRAC_PI_2;
        let nudge = if input.roll.abs() > 0.5 { input.roll.signum() } else { 0.0 };
        if nudge != 0.0 && !sl.turned {
            // На узком лыжник меняет сторону сразу на пол-оборота.
            sl.yaw_to = ((sl.yaw_to / quarter).round() + nudge * if self.ski && narrow(r) { 2.0 } else { 1.0 }) * quarter;
        }
        sl.turned = nudge != 0.0;
        let odd = (sl.yaw_to / quarter).round() as i32 % 2 != 0;
        if self.ski && left < 0.55 {
            // Сходит только носками вперёд.
            sl.yaw_to = (sl.yaw_to / TAU).round() * TAU;
        } else if self.ski && narrow(r) && odd {
        } else if self.brake > 0.5 && !odd && !self.crouch {
            // «Назад» ставит доску поперёк так, чтобы райдер смотрел вперёд.
            sl.yaw_to -= quarter * (sl.yaw_to.cos()).signum();
        } else if odd && self.tuck > 0.6 || left < 0.42 && odd {
            // К съезду доска выравнивается сама: иначе приземляться поперёк.
            let way = if self.steer.abs() > 0.3 { self.steer.signum() } else if (sl.yaw_to + quarter).cos() > 0.0 { 1.0 } else { -1.0 };
            sl.yaw_to = ((sl.yaw_to + way * quarter) / PI).round() * PI;
        }
        sl.yaw.step(sl.yaw_to, if left < 0.42 || self.ski { 11.0 } else { 9.0 }, 1.0, dt);
        sl.yaw.v = sl.yaw.v.clamp(-7.0, 7.0);

        // --- равновесие ---
        // Поперёк перил наклон вдоль доски держать легче: ноги шире опоры.
        let tippy = k.tippy * lerp(1.0, 0.7, sl.across());
        let shake = k.rough * smooth(speed / 10.0) * wobble(sl.s * 0.9 + sl.id as f32 * 5.0, 3.0) * 0.35;
        let same = self.steer * sl.tilt.x.signum();
        // Руль против наклона ловит сразу, в сторону наклона валит не сразу: сойти нужно захотеть.
        let will = self.steer * if same > 0.0 { lerp(1.0, 0.45, smooth(sl.tilt.x.abs() / 0.35)) } else { 1.6 };
        let calm = if self.steer.abs() < 0.12 { 1.1 } else { 0.4 };
        let acc = tippy * sl.tilt.x + k.steer * will + shake - (0.9 + calm) * sl.tilt.v - if sl.time < 0.35 { 6.0 * sl.tilt.x } else { 0.0 };
        sl.tilt.v += acc * dt;
        sl.tilt.x += sl.tilt.v * dt;
        if r.half > 0.4 {
            sl.tilt.x = sl.tilt.x.clamp(-0.30, 0.30);
        }
        sl.held = if same > 0.5 { sl.held + dt } else { 0.0 };

        // --- положение ---
        let wide = (r.half - 0.13).max(0.0);
        let rest = if wide > 0.0 { sl.side.x.clamp(-wide, wide) + if r.half > 0.4 { self.steer * 0.05 } else { 0.0 } } else { 0.0 };
        sl.side.step(if wide > 0.0 { rest * 0.98 } else { 0.0 }, if wide > 0.0 { 14.0 } else { SETTLE }, 1.0, dt);
        sl.high.step(0.0, SETTLE, 1.0, dt);
        let (p, t) = r.at(sl.s);
        let n = ortho(Vec3::Y, t);
        let right = t.cross(n);
        (sl.tangent, sl.normal) = (t, n);
        self.pos = p + right * sl.side.x + n * sl.high.x;
        let h = (h + sl.vn * dt).max(0.17);
        self.mass = self.pos + n * h;
        self.vel = t * sl.v + n * sl.vn + right * sl.side.v;
        self.heading = t;
        self.path_rate *= 1.0 - ease(6.0, dt);
        let lean = n * sl.tilt.x.cos() + right * sl.tilt.x.sin();
        self.lean_to(lean, 15.0, 1.0, 9.0, dt);
        // На круглой трубе доска чуть перекатывается вслед за телом, на плоском лежит.
        let rock = if matches!(sl.kind, RailKind::Steel) { 0.10 } else { 0.0 } * (1.0 - sl.across());
        self.follow_base(norm_or(n + right * (sl.tilt.x * rock), n), 26.0, dt);
        let along = ortho(t, self.base);
        self.fwd = Quat::from_axis_angle(self.base, -sl.yaw.x) * along;
        self.yaw_rate = sl.yaw.v;
        if sl.yaw.x.cos().abs() > 0.3 && !self.ski {
            self.dir = sl.yaw.x.cos().signum();
        }
        self.edge.step(0.0, 20.0, 1.0, dt);
        self.leg_v = (h / cos - self.leg) / dt;
        self.leg = h / cos;
        self.depth *= 1.0 - ease(20.0, dt);
        self.skid = 0.0;
        self.push = n * lift;

        // --- сход ---
        let tip = sl.tilt.x.abs() > TIP;
        let pop = self.leg > crate::ride::LEG_MAX && self.popping > 0.0;
        if tip || pop || sl.s > sl.length - 0.02 || sl.s < -1.8 {
            self.last_rail = (sl.id, 0.0);
            self.off_rail = 0.0;
            self.slide = None;
            self.vel -= n * (sl.vn.min(0.0));
            if tip {
                // Сходит вбок, а не падает: успевает оттолкнуться от перил.
                self.vel += right * (sl.tilt.x.signum() * 1.7) + n * 0.5;
                self.bump += right * (sl.tilt.x.signum() * 2.0);
            }
            self.up_v = self.up_v.clamp_length_max(1.5);
            self.take_off(world, input);
            return Outcome::Riding;
        }
        self.slide = Some(sl);
        Outcome::Riding
    }

    /// Препятствие-перила для того, кто едет рядом по снегу: сквозь трубу не пройти.
    pub(crate) fn rail_wall(&self, rails: &Rails, p: Vec3, r: f32) -> Option<(Vec3, f32)> {
        for t in &rails.0 {
            if !t.near(p, r + 0.6) || t.half > 0.4 {
                continue;
            }
            let s = t.locate(p);
            if s < 0.4 || s > t.length() {
                continue;
            }
            let (q, tan) = t.at(s);
            let right = norm_or(tan.cross(Vec3::Y), Vec3::X);
            let d = p - q;
            let side = d.dot(right);
            let gap = side.abs() - t.half.min(0.3);
            if d.y > r || d.y < -0.9 || gap > r {
                continue;
            }
            return Some((right * if side < 0.0 { -1.0 } else { 1.0 }, r - gap));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Кривая по точкам не отходит от самих перил: иначе доска висела бы над трубой.
    #[test]
    fn curve_stays_on_the_rail() {
        let points: Vec<Vec3> = (0..12).map(|i| Vec3::new(0.0, -0.25 * i as f32 + if i < 5 { 0.036 * i as f32 } else { 0.18 - 0.012 * (i - 5) as f32 }, 1.05 * i as f32)).collect();
        let t = Track::new(RailKind::Steel, &points, 0.08).unwrap();
        let mut far = 0.0f32;
        for i in 0..1000 {
            let (p, d) = t.at(t.length() * i as f32 / 1000.0);
            let k = ((p.z / 1.05) as usize).min(10);
            let (a, b) = (points[k], points[k + 1]);
            let off = (p - a) - (b - a) * ((p - a).dot(b - a) / (b - a).length_squared());
            far = far.max(off.length());
            assert!((d.length() - 1.0).abs() < 1e-4);
        }
        println!("отход кривой от ломаной {:.1} мм", far * 1e3);
        assert!(far < 0.008);
    }
}
