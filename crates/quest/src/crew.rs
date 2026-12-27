//! Факельщики: цепочка спутников спускается змейкой, а у костра расходится по своим местам и ждёт.
//!
//! Едут по линии трассы один за другим, поэтому огни вытягиваются в живую нить. Столкнуться с ними нельзя: кто
//! оказался рядом с игроком, мягко уступает снег. Темп держится игрока: отстал, и цепочка не торопится, уехал
//! вперёд, и она прибавляет. Совсем не останавливается: посидеть и посмотреть ей вслед тоже хорошо.
use crate::chase::Prey;
use crate::ground::Route;
use crate::math::*;
use core3d::actors::List;
use core3d::crew::{IDLE, MAX_MATES, Mate, SWING, WAVE};
use core3d::glam::{Vec2, Vec3};
use core3d::level::Character;
use core3d::outfits::OUTFITS;
use core3d::scene::{PropKind, World};
use std::f32::consts::{PI, TAU};

/// Спокойный ход, м/с, и расстояние между соседями, м.
const PACE: f32 = 11.0;
const APART: f32 = 13.0;
const TOP: f32 = 16.5;
/// Сколько из них стартует позади игрока.
const BEHIND: usize = 3;
/// За столько метров до финиша сворачивают с трассы к своим местам.
const TURN_OFF: f32 = 46.0;
/// Места вокруг костра: радиус и просвет в круге, через который подъезжает игрок, рад.
const RING: f32 = 5.4;
const GAP: f32 = 1.5;
/// Ближе этого к игроку не подъезжают, м.
const ROOM: f32 = 2.8;
/// На столько секунд вперёд видят, что игрок их догоняет.
const SOON: f32 = 1.3;
/// Торможение у места, м/с².
const BRAKE: f32 = 1.7;
const PIECES: usize = 24;

/// Дорога от трассы до места у костра: кривая и её длина по долям.
#[derive(Clone, Copy)]
struct Way {
    p: [Vec2; 4],
    sum: [f32; PIECES + 1],
}
impl Way {
    fn new(p: [Vec2; 4]) -> Self {
        let mut out = Self { p, sum: [0.0; PIECES + 1] };
        for i in 1..=PIECES {
            let at = |k: usize| out.curve(k as f32 / PIECES as f32);
            out.sum[i] = out.sum[i - 1] + at(i).distance(at(i - 1));
        }
        out
    }
    fn curve(&self, t: f32) -> Vec2 {
        let (u, [a, b, c, d]) = (1.0 - t, self.p);
        a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t)
    }
    fn length(&self) -> f32 {
        self.sum[PIECES]
    }
    fn at(&self, s: f32) -> Vec2 {
        let i = self.sum.partition_point(|v| *v <= s).clamp(1, PIECES);
        let (a, b) = (self.sum[i - 1], self.sum[i]);
        self.curve((i as f32 - 1.0 + ((s - a) / (b - a).max(1e-4)).clamp(0.0, 1.0)) / PIECES as f32)
    }
}

/// Кто этот спутник, откуда стартует и куда приедет.
#[derive(Clone, Copy)]
struct Role {
    who: Character,
    outfit: u8,
    start: f32,
    lane: f32,
    way: Way,
}

#[derive(Clone, Copy, Debug, Default)]
struct One {
    /// Метры по трассе, за поворотом к костру по своей дороге.
    s: f32,
    v: f32,
    /// Уступил игроку: сдвиг и его скорость.
    push: Vec2,
    slide: Vec2,
    yaw: f32,
    rest: f32,
    at: Vec2,
    old: (Vec2, f32, f32, f32),
}

/// То, что меняется в пути; целиком ложится в снимок перемотки.
#[derive(Clone, Copy, Default)]
pub struct Pack {
    ones: [One; MAX_MATES],
    /// Сколько секунд назад тронулись; пока игрок стоит на старте, ждут и они.
    going: f32,
    time: f32,
}

pub struct Crew {
    roles: Vec<Role>,
    fire: Vec2,
    turn: f32,
}

impl Crew {
    pub fn new(world: &World, route: &Route, n: usize) -> (Self, Pack) {
        let n = n.min(MAX_MATES);
        let finish = xz(world.finish);
        let fire = world.props.iter().filter(|p| p.kind == PropKind::FirePit).map(|p| xz(p.pos)).min_by(|a, b| a.distance(finish).total_cmp(&b.distance(finish))).unwrap_or(finish);
        let turn = (route.length() - TURN_OFF).max(1.0);
        let mut crew = Self { roles: vec![], fire, turn };
        let (from, ahead) = (crew.line(route, turn), route.dir(turn, 8.0));
        // Просвет смотрит на финиш: игрок останавливается там, и круг перед ним открыт.
        let open = yaw_of(finish - fire);
        for i in 0..n {
            // Первые уходят на дальние места, последним остаются ближние, поэтому дороги не пересекаются у огня.
            let k = i as f32 / (n - 1).max(1) as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let a = open + side * (PI - (PI - 0.5 * GAP) * k - if i % 2 == 0 { 0.0 } else { 0.5 * (PI - 0.5 * GAP) / n as f32 });
            let (out, along) = (heading(a), heading(a - side * 0.5 * PI));
            let seat = fire + out * RING;
            // Подъезжают по касательной, с той стороны, откуда приехали, и огибают костёр снаружи.
            let way = Way::new([from, from + ahead * 20.0, seat + out * 8.0 + along * 16.0 * smooth(1.2 - k), seat]);
            let start = if i + BEHIND < n { 9.0 + 5.0 * (n - BEHIND - 1 - i) as f32 } else { -7.0 - 5.0 * (i + BEHIND - n) as f32 };
            crew.roles.push(Role {
                who: Character::ALL[(i * 2 / 3 + i) % 2],
                outfit: ((i * 5 + 1) % OUTFITS.len()) as u8,
                start,
                lane: 0.35 * wobble(i as f32 * 2.7, 3.0),
                way,
            });
        }
        let mut pack = Pack::default();
        for (one, role) in pack.ones.iter_mut().zip(&crew.roles) {
            (one.s, one.rest, one.yaw) = (role.start, 1.0, yaw_of(route.dir(role.start, 6.0)));
        }
        for i in 0..n {
            let one = &mut pack.ones[i];
            one.at = crew.place(route, i, one.s);
            one.old = (one.at, one.s, one.yaw, one.rest);
        }
        (crew, pack)
    }
    pub fn is_empty(&self) -> bool {
        self.roles.is_empty()
    }
    /// Точка трассы без изломов на стыках её отрезков.
    fn line(&self, route: &Route, s: f32) -> Vec2 {
        route.at(s) * 0.5 + (route.at(s - 5.0) + route.at(s + 5.0)) * 0.25
    }
    fn place(&self, route: &Route, i: usize, s: f32) -> Vec2 {
        let role = &self.roles[i];
        // На старте стоят двумя рядами по краям, змейка набирает размах с разгоном и стихает перед поворотом к костру.
        let row = (if i % 2 == 0 { 2.4 } else { -2.4 }) * (1.0 - smooth((s - role.start) / 40.0));
        let k = smooth((s - role.start) / 60.0) * (1.0 - smooth((s - self.turn + 50.0) / 50.0));
        let off = row + k * (role.lane + SWING * (s / WAVE * TAU).sin());
        let at = s.min(self.turn);
        let d = route.dir(at, 8.0);
        let p = self.line(route, at) + Vec2::new(d.y, -d.x) * off;
        if s > self.turn { role.way.at(s - self.turn) } else { p }
    }
    fn end(&self, i: usize) -> f32 {
        self.turn + self.roles[i].way.length()
    }

    /// `going`: игрок тронулся. `over`: он уже у костра, и остальные подтягиваются.
    pub fn step(&self, route: &Route, pack: &mut Pack, prey: &Prey, going: bool, over: bool, dt: f32) {
        let n = self.roles.len();
        if n == 0 {
            return;
        }
        pack.time += dt;
        pack.going += if going || pack.going > 0.0 { dt } else { 0.0 };
        let middle = pack.ones[..n].iter().map(|o| o.s).sum::<f32>() / n as f32;
        let lead = prey.s - middle;
        // Большая часть огней остаётся впереди игрока: вести цепочку никто не мешает, но видна она лучше сзади.
        let tempo = if over { 1.2 } else { 1.0 + 0.42 * smooth((lead + 34.0) / 60.0) - 0.45 * smooth((-lead - 50.0) / 80.0) };
        let mut front = None::<f32>;
        for (i, role) in self.roles.iter().enumerate() {
            let end = self.end(i);
            let o = &mut pack.ones[i];
            o.old = (o.at, o.s, o.yaw, o.rest);
            let mut want = PACE * tempo + 0.35 * wobble(pack.time * 0.4, i as f32);
            // За передним держатся на своём расстоянии, пока тот не свернул к костру.
            if let Some(f) = front.filter(|f| *f < self.turn) {
                want += 0.45 * (f - APART - o.s);
            }
            // Трогаются по одному, спереди назад.
            let started = pack.going > 0.45 * i as f32;
            let left = (end - o.s).max(0.0);
            want = if started { want.clamp(2.5, TOP).min((2.0 * BRAKE * left).sqrt()) } else { 0.0 };
            o.v += (want - o.v).clamp(-3.2 * dt, 2.4 * dt);
            // Тормозят по кривой остановки, поэтому на место приезжают ровно и без отката.
            o.v = o.v.min((2.0 * BRAKE * left).sqrt() + 0.02);
            o.s = (o.s + o.v * dt).min(end);
            front = Some(o.s);

            let p = self.place(route, i, o.s);
            // Где игрок окажется ближе всего за ближайшую секунду с лишним: уступают заранее, а не в последний миг.
            let fwd = heading(o.yaw);
            let side = Vec2::new(fwd.y, -fwd.x);
            let (gap, rel) = (p - xz(prey.pos), fwd * o.v - xz(prey.vel));
            let soon = (-gap.dot(rel) / rel.length_squared().max(0.5)).clamp(0.0, SOON);
            let meet = gap + rel * soon;
            let (lat, long) = (side.dot(meet), fwd.dot(meet));
            let near = 1.0 - smooth((long.abs() - 2.0) / 3.0);
            // Уступают вбок, в ту сторону, где уже едут: ход цепочки от этого не ломается.
            let now = lat + side.dot(o.push);
            let way = if now.abs() > 0.05 { now.signum() } else if role.lane >= 0.0 { 1.0 } else { -1.0 };
            let to = side * (way * (ROOM - lat * way).max(0.0) * near);
            let rate = if near > 0.0 { 4.0 } else { 1.4 };
            o.slide += ((to - o.push) * rate * rate - o.slide * 2.0 * rate) * dt;
            o.push += o.slide * dt;
            o.at = p + o.push;

            let moved = (o.at - o.old.0) / dt;
            let seat = yaw_of(self.fire - o.at);
            // Последние метры разворачиваются лицом к огню.
            let here = smooth((3.0 - left) / 2.5);
            let ahead = if moved.length() > 0.5 { yaw_of(moved) } else { o.yaw };
            o.yaw += turn(ahead - o.yaw) * ease(9.0, dt) * smooth(o.v / 1.5) * (1.0 - here) + turn(seat - o.yaw) * ease(3.0, dt) * here;
            let still = 1.0 - smooth((o.v - 0.6) / 3.4);
            o.rest += (still - o.rest) * ease(5.0, dt);
        }
    }

    pub fn view(&self, world: &World, pack: &Pack, t: f32, out: &mut List<Mate, MAX_MATES>) {
        out.clear();
        for (i, (o, role)) in pack.ones.iter().zip(&self.roles).enumerate() {
            let (at, s, yaw, rest) = o.old;
            let p = at.lerp(o.at, t);
            // Нормаль на длину лыж, а не на одну ячейку снега: иначе они дрожали бы на вельвете.
            let h = |d: Vec2| world.height(p.x + d.x, p.y + d.y);
            let e = 0.8;
            let up = Vec3::new(h(-Vec2::X * e) - h(Vec2::X * e), 2.0 * e, h(-Vec2::Y * e) - h(Vec2::Y * e)).normalize();
            out.push(Mate {
                who: role.who,
                outfit: role.outfit,
                pos: Vec3::new(p.x, h(Vec2::ZERO), p.y),
                up,
                yaw: yaw + turn(o.yaw - yaw) * t,
                beat: lerp(s, o.s, t) / WAVE,
                rest: lerp(rest, o.rest, t),
                idle: pack.time / IDLE + i as f32 * 0.37,
            });
        }
    }
    /// Все ли уже стоят у костра.
    #[cfg(test)]
    fn home(&self, pack: &Pack) -> bool {
        (0..self.roles.len()).all(|i| pack.ones[i].s > self.end(i) - 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core3d::grid::Grid;
    use core3d::scene::PropInstance;

    const DT: f32 = crate::STEP;

    fn hill(len: f32) -> World {
        let g = || Grid::filled(Vec2::new(-200.0, -60.0), 8.0, 52, (len / 8.0) as usize + 24, 0.0f32);
        let mut near = g();
        for k in 0..near.data.len() {
            near.data[k] = -0.1 * near.node(k % near.w, k / near.w).y;
        }
        let route: Vec<Vec3> = (0..=(len / 8.0) as usize).map(|i| Vec3::new(30.0 * (i as f32 * 0.05).sin(), -0.8 * i as f32, 8.0 * i as f32)).collect();
        let finish = route[route.len() - 1];
        World {
            surface: Grid::filled(Vec2::ZERO, 100.0, 2, 2, Default::default()),
            far: g(), sun_horizon: g(), far_sun_horizon: g(), lamp_map: g(),
            trees: vec![], lamps: vec![], garlands: vec![], cables: vec![], smoke: vec![], colliders: vec![], landmarks: vec![],
            props: vec![PropInstance { kind: PropKind::FirePit, pos: finish + Vec3::new(-8.0, 0.0, 10.0), yaw: 0.0, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 }],
            spawn: route[0], spawn_yaw: 0.0, finish, near, route,
        }
    }
    fn prey(route: &Route, s: f32, off: f32, v: f32) -> Prey {
        let (p, d) = (route.at(s), route.dir(s, 6.0));
        let q = p + Vec2::new(d.y, -d.x) * off;
        Prey { pos: Vec3::new(q.x, 0.0, q.y), vel: Vec3::new(d.x, 0.0, d.y) * v, s, ..Prey::default() }
    }
    /// Спуск, где игрок едет с ходом `v(t)` и смещением `off(t)`.
    fn run(v: impl Fn(f32) -> f32, off: impl Fn(f32) -> f32, mut look: impl FnMut(f32, &Crew, &Pack, &Prey)) -> (Crew, Pack) {
        let w = hill(1500.0);
        let route = Route::new(&w);
        let (crew, mut pack) = Crew::new(&w, &route, 10);
        let (mut t, mut s) = (0.0f32, 0.0f32);
        while t < 260.0 {
            s = (s + v(t) * DT).min(route.length());
            let p = prey(&route, s, off(t), if s < route.length() { v(t) } else { 0.0 });
            crew.step(&route, &mut pack, &p, true, s >= route.length(), DT);
            look(t, &crew, &pack, &p);
            t += DT;
        }
        (crew, pack)
    }

    #[test]
    fn line_stays_together_and_waits_by_the_fire() {
        for v in [6.0, 11.0, 18.0] {
            let mut most = 0.0f32;
            let (crew, pack) = run(
                |_| v,
                |_| 7.0,
                |t, crew, pack, _| {
                    let o = &pack.ones[..10];
                    for (i, a) in o.iter().enumerate() {
                        let step = a.at.distance(a.old.0) / DT;
                        most = most.max(step);
                        assert!(step < 25.0 && turn(a.yaw - a.old.2).abs() < 6.0 * DT, "ход {v}, {t:.1} с: {i} дёрнулся, {step:.1} м/с");
                        assert!(o[..i].iter().all(|b| b.at.distance(a.at) > 1.5), "ход {v}, {t:.1} с: {i} наехал на соседа");
                        assert!(a.at.distance(crew.fire) > 3.9, "ход {v}, {t:.1} с: {i} в костре, {:.1}", a.at.distance(crew.fire));
                    }
                },
            );
            println!("ход {v}: быстрее всего {most:.1} м/с");
            assert!(crew.home(&pack), "ход {v}: у костра не все");
            for (i, o) in pack.ones[..10].iter().enumerate() {
                assert!(o.rest > 0.98 && heading(o.yaw).dot((crew.fire - o.at).normalize()) > 0.95, "{i} не смотрит на огонь");
            }
        }
    }

    /// Игрок едет по самой середине линии сквозь всю цепочку: каждый расступается, никого не задевает.
    #[test]
    fn everyone_makes_room() {
        let mut near = f32::MAX;
        run(|t| if t < 20.0 { 5.0 } else { 19.0 }, |_| 0.0, |t, _, pack, p| {
            if t > 6.0 {
                near = pack.ones[..10].iter().map(|o| o.at.distance(xz(p.pos))).fold(near, f32::min);
            }
        });
        println!("ближе всего {near:.2} м");
        assert!(near > 1.1, "{near}");
    }
}
