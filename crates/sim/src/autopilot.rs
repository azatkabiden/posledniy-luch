//! Автопилот: едет по маршруту связанными дугами, объезжает препятствия, прыгает с трамплинов.
use crate::Input;
use crate::math::*;
use crate::obstacles::{Obstacles, bounds, contact};
use crate::route;
use core3d::actors::{Actors, MAX_DYNAMIC, MovingProp};
use core3d::frame::FrameState;
use core3d::glam::{Quat, Vec3};
use core3d::level::StageProp;
use core3d::rig::Bone;
use core3d::scene::{Collider, World};

/// Кандидатов руления при объезде.
const FAN: usize = 13;

/// Ход вверх, который даёт толчок, м/с.
const POP: f32 = 3.4;

/// Живое препятствие: форма, ход и можно ли его перепрыгнуть.
type Live = (Collider, Vec3, bool);

pub struct Autopilot {
    solid: Obstacles,
    /// Падающие и лежащие стволы, брёвна, техника: из `watch`.
    live: Vec<Live>,
    at: Option<f32>,
    phase: f32,
    last: f32,
    steer: f32,
    /// Насколько тесно вокруг, 0..1.
    dense: f32,
    /// Держаться оси трассы перед бревном, 0..1.
    line: f32,
    dir: Vec3,
    turn: f32,
    pull: Vec3,
    /// Доля размаха, которая помещается между деревьями.
    room: f32,
    air: f32,
    jump: f32,
    jumps: u32,
    cooldown: f32,
    /// Сколько осталось до бревна, через которое решено прыгать, м.
    hop: Option<f32>,
    /// Идёт прыжок с трамплина, а не через бревно: можно крутить трюк.
    show: bool,
    /// Держать примерно эту скорость, м/с.
    pub cruise: f32,
    /// Размах дуг вокруг оси маршрута, м.
    pub sweep: f32,
    /// Прыгать и крутить трюки на трамплинах.
    pub tricks: bool,
}

core3d::moment! {
    /// Настроение автопилота для перемотки: с ним он повторяет те же решения.
    Pilot of Autopilot {
        at: Option<f32>,
        phase: f32,
        last: f32,
        steer: f32,
        dense: f32,
        line: f32,
        dir: Vec3,
        turn: f32,
        pull: Vec3,
        room: f32,
        air: f32,
        jump: f32,
        jumps: u32,
        cooldown: f32,
        hop: Option<f32>,
        show: bool,
    } but { solid, live, cruise, sweep, tricks, }
}

impl Autopilot {
    pub fn moment(&self) -> Pilot {
        self.copy_of()
    }
    pub fn save(&self, m: &mut Pilot) {
        self.copy_to(m);
    }
    /// Перенять настрой у того, кто вёл по соседнему миру: дуги продолжаются, место на новом маршруте ищется заново.
    pub fn carry_on(&mut self, from: &Autopilot) {
        self.copy_from(&from.copy_of());
        (self.at, self.cruise, self.sweep, self.tricks) = (None, from.cruise, from.sweep, from.tricks);
    }
    pub fn load(&mut self, m: &Pilot) {
        self.copy_from(m);
    }

    pub fn new(world: &World) -> Self {
        Self {
            solid: Obstacles::new(world.colliders.clone()),
            live: Vec::with_capacity(MAX_DYNAMIC + 1),
            at: None,
            phase: 0.0,
            last: 0.0,
            steer: 0.0,
            dense: 0.0,
            line: 0.0,
            dir: Vec3::Z,
            turn: 0.0,
            pull: Vec3::ZERO,
            room: 1.0,
            air: 0.0,
            jump: 0.0,
            jumps: 0,
            cooldown: 2.0,
            hop: None,
            show: false,
            cruise: 15.5,
            sweep: 6.0,
            tricks: true,
        }
    }

    /// Живые препятствия этого кадра. У падающей сосны важно не где ствол сейчас, а куда он ляжет.
    pub fn watch(&mut self, world: &World, a: &Actors) {
        self.live.clear();
        // Техника и брёвна к приезду райдера успеют сдвинуться: вместе с формой запоминается ход.
        self.live.extend(a.colliders.iter().map(|&c| {
            let (p, r) = bounds(&c);
            let own = |m: &&MovingProp| xz(m.transform.w_axis.truncate()).distance(p) < if m.prop == StageProp::Groomer { 4.6 } else { r.max(1.5) };
            let m = a.moving.iter().find(own);
            (c, m.map_or(Vec3::ZERO, |m| m.vel), m.is_none_or(|m| m.prop != StageProp::Groomer))
        }));
        if let Some(b) = &a.bear {
            self.live.push((Collider::Sphere { center: b.pos + Vec3::Y * 0.75, radius: 0.7 }, b.vel, false));
        }
        for t in a.trees.iter().filter(|t| t.spin.abs() > 0.02) {
            let (up, root) = (t.transform.y_axis.truncate(), t.transform.w_axis.truncate());
            let along = norm_or(Vec3::new(up.x, 0.0, up.z), Vec3::X);
            let mut s = 1.0;
            while s < up.length() * 0.9 && self.live.len() < MAX_DYNAMIC {
                let p = root + along * s;
                self.live.push((Collider::Sphere { center: Vec3::new(p.x, world.height(p.x, p.z) + 0.3, p.z), radius: 0.4 }, Vec3::ZERO, true));
                s += 0.9;
            }
        }
    }

    pub fn input(&mut self, world: &World, f: &FrameState) -> Input {
        let dt = f.dt.clamp(0.0, 0.1);
        if f.camera.cut {
            self.at = None;
            self.air = 0.0;
            self.jump = 0.0;
        }
        let pos = f.pose.pos(Bone::Board);
        let hint = self.at.filter(|&h| (route::point(&world.route, h) - pos).length() < 120.0);
        let place = route::locate(&world.route, pos, hint);
        self.at = Some(place.at);
        let v = Vec3::new(f.velocity.x, 0.0, f.velocity.z);
        let speed = v.length();
        let dir = if speed > 1.0 { v / speed } else { place.dir };

        // Как путь поворачивает сейчас и куда тянет склон: с этого начинается прогноз.
        if dt > 0.0 && speed > 3.0 {
            let turn = -self.dir.cross(dir).y / dt;
            self.turn += (turn.clamp(-2.0, 2.0) - self.turn) * ease(12.0, dt);
        }
        self.dir = dir;
        let n = world.normal(pos.x, pos.z);
        self.pull = Vec3::new(n.x, 0.0, n.z) * (9.81 * n.y);

        // Впереди поперёк трассы что-то лежит или падает: заранее выровняться вдоль оси, чтобы прыгать прямо.
        let across = |(c, _, hop): &Live| {
            let to = bounds(c).0 - xz(pos);
            let far = to.dot(xz(place.dir));
            *hop && far > -2.0 && far < speed * 3.0 && (to - xz(place.dir) * far).length() < 9.0
        };
        let wait = self.live.iter().any(across);
        self.line += (wait as u32 as f32 - self.line) * ease(if wait { 5.0 } else { 1.5 }, dt);

        // Дуги: синусоида вокруг оси маршрута с шагом, зависящим от скорости.
        self.phase += speed * dt / (4.9 * speed.max(7.0) + 9.0) * std::f32::consts::TAU;
        let cell = segment(world, place.at);
        let ahead = 7.0 + 0.85 * speed;
        let at = place.at + ahead / cell;
        let p = route::point(&world.route, at);
        let along = route::locate(&world.route, p, Some(at)).dir;
        let right = along.cross(Vec3::Y);
        let left_to_finish = (xz(world.finish) - xz(pos)).length();
        let sweep = self.sweep * smooth(left_to_finish / 90.0) * smooth(speed / 8.0) * (1.0 - 0.85 * self.dense) * (1.0 - self.line);
        // В узком коридоре размах меньше: цель дуги не должна оказаться среди стволов.
        let side = sweep * (self.phase + 0.9).sin();
        let free = |k: f32| {
            let q = p + right * (side * k);
            let q = Vec3::new(q.x, world.height(q.x, q.z) + 0.75, q.z);
            !self.solid.near(q).any(|c| contact(c, q, 2.4).is_some())
        };
        let k = [1.0, 0.75, 0.5, 0.25].into_iter().find(|&k| free(k) && free(k * 0.6)).unwrap_or(0.0);
        self.room += (k - self.room) * ease(2.5, dt);
        let goal = p + right * (side * self.room);
        let to = Vec3::new(goal.x - pos.x, 0.0, goal.z - pos.z);
        let want = steer_to(dir, to, speed);

        let mut out = Input::default();
        if left_to_finish < 12.0 || (left_to_finish < 60.0 && speed < 0.3) {
            // На площади райдер тормозит и садится сам.
            return out;
        }
        let safe = self.avoid(world, pos, dir, speed, want);
        self.steer += (safe.0 - self.steer) * ease(9.0, dt);
        out.steer = self.steer;

        // Скорость: присед на пологом, лёгкое торможение на крутом и перед теснинами.
        // В чаще ход спокойнее, чем на открытом склоне.
        self.dense += ((safe.2 * 4.0).min(1.0) - self.dense) * ease(2.0, dt);
        let target = lerp(self.cruise, self.cruise.min(11.5), self.dense).min(5.0 + safe.1 * 0.45);
        out.pitch = if speed < target - 1.5 {
            ((target - speed) / 4.0).clamp(0.2, 1.0)
        } else if speed > target + 2.5 - 1.5 * self.dense {
            -((speed - target - 2.5 + 1.5 * self.dense) / lerp(5.0, 3.0, self.dense)).clamp(0.0, 0.8)
        } else {
            0.0
        };
        // Впереди тупик: тормозить всерьёз, пока есть место.
        if safe.1 < speed * 1.5 && speed > 6.0 {
            out.pitch = -1.0;
        }
        // Бугор впереди выбросит так, что посадка выйдет жёсткой: сбросить ход, если это поможет.
        if f.contact.grounded && speed > 9.0 && too_fast(world, pos, dir, speed) {
            out.pitch = -1.0;
        }

        self.tricks(world, f, pos, dir, speed, safe.1, dt, &mut out);
        // Лежащий поперёк ствол, который не объехать: присесть заранее и перепрыгнуть.
        if f.contact.grounded && speed > 5.0 {
            let hit = |d: f32, up: f32| {
                let p = pos + dir * d;
                let p = Vec3::new(p.x, world.height(p.x, p.z) + up, p.z);
                self.solid.near(p).any(|c| contact(c, p, 0.3).is_some()) || self.live.iter().any(|(c, v, hop)| *hop && contact(c, p - *v * (d / speed), 0.3).is_some())
            };
            let near = (0..24).map(|i| speed * 0.055 * i as f32).find(|&d| hit(d, 0.4));
            // Ствол ещё качается, и на миг его можно потерять: расстояние до прыжка помнится.
            self.hop = match near {
                Some(d) if hit(d, 1.1) => None,
                Some(d) if d < speed * 0.85 => Some(d),
                _ => self.hop.map(|d| d - speed * dt).filter(|&d| d > 0.0),
            };
            if let Some(d) = self.hop {
                // Толчок с таким упреждением, чтобы бревно оказалось под серединой полёта.
                out.jump = d > speed * 0.50;
                out.pitch = out.pitch.max(0.0);
                self.jump = 0.0;
                self.cooldown = self.cooldown.max(1.0);
            }
        } else {
            self.hop = None;
        }
        self.last = speed;
        out
    }

    /// Лучший руль рядом с желаемым, расстояние до препятствия на этом пути и доля закрытых путей.
    fn avoid(&self, world: &World, pos: Vec3, dir: Vec3, speed: f32, want: f32) -> (f32, f32, f32) {
        let mut shut = 0.0;
        let reach = (speed * 2.6).clamp(14.0, 42.0);
        let mut best = (f32::MAX, want, reach);
        for k in 0..=FAN {
            let s = if k == FAN { want } else { -1.0 + 2.0 * k as f32 / (FAN - 1) as f32 };
            // После первой дуги можно выправиться или уйти в обратную: берётся лучшее продолжение.
            let mut clear = (0.0, 1.0);
            for (then, turn) in [(s * 0.25, 1.0), (-0.8, 0.8), (0.8, 0.8), (-0.8, 0.4), (0.8, 0.4)] {
                let c = self.clear(world, pos, dir, speed, [s, then, turn], reach);
                if c.0 > clear.0 + 0.5 || (c.0 > clear.0 - 0.5 && c.1 < clear.1) {
                    clear = c;
                }
                if clear == (reach, 0.0) {
                    break;
                }
            }
            let block = 1.0 - clear.0 / reach;
            shut += block / (FAN + 1) as f32;
            let cost = (s - want).powi(2) * 0.55 + (s - self.steer).powi(2) * 0.10 + block * block * 26.0 + clear.1 * 2.2;
            if cost < best.0 {
                best = (cost, s, clear.0);
            }
        }
        (best.1, best.2, shut)
    }

    /// Проехать дугу мысленно: (путь до удара, теснота по дороге).
    fn clear(&self, world: &World, pos: Vec3, dir: Vec3, speed: f32, steer: [f32; 3], reach: f32) -> (f32, f32) {
        let step = 1.2;
        let (mut p, mut d, mut s, mut tight) = (pos, dir, 0.0, 0.0f32);
        let (mut now, mut fly) = (self.turn, 0.0);
        while s < reach {
            // Дуга набирается не мгновенно, потом сменяется второй.
            let t = s / speed.max(5.0);
            let rate = turn_rate(steer[(t > steer[2]) as usize], speed);
            // Склон сам доворачивает вниз, а в прыжке через бревно руля нет.
            let rate = if s < fly { 0.0 } else { rate + self.pull.dot(d.cross(Vec3::Y)) / speed.max(6.0) };
            now += (rate - now) * (step / speed.max(5.0) * 5.0).min(1.0);
            d = Quat::from_rotation_y(-now * step / speed.max(5.0)) * d;
            p += d * step;
            s += step;
            let body = Vec3::new(p.x, world.height(p.x, p.z) + 0.75, p.z);
            let when = s / speed.max(3.0);
            let near = |(c, v, _): &'_ Live| {
                let (q, r) = bounds(c);
                (q + xz(*v) * when).distance_squared(xz(body)) < (r + 2.0).powi(2)
            };
            let live = self.live.iter().filter(|c| near(c)).map(|(c, v, hop)| (c, *v * when, *hop));
            for (c, gone, hop) in self.solid.near(body).map(|c| (c, Vec3::ZERO, true)).chain(live) {
                let body = body - gone;
                if contact(c, body, 0.75).is_some() {
                    if hop && low(c, body - Vec3::Y * 0.75) {
                        // Лежащее бревно не стена: через него прыгают, но лучше его объехать.
                        tight = tight.max(0.3 * (1.0 - s / reach));
                        fly = s + speed * 0.45;
                        continue;
                    }
                    return (s, tight);
                }
                if let Some((_, depth)) = contact(c, body, 1.9) {
                    tight = tight.max(depth / 1.2 * (1.0 - s / reach));
                }
            }
        }
        (reach, tight)
    }

    #[allow(clippy::too_many_arguments)]
    fn tricks(&mut self, world: &World, f: &FrameState, pos: Vec3, dir: Vec3, speed: f32, clear: f32, dt: f32, out: &mut Input) {
        self.cooldown -= dt;
        if !f.contact.grounded && !f.tumbling {
            self.air += dt;
            self.jump = 0.0;
            // Грэб, когда прыжок вышел высоким.
            let gap = pos.y - world.height(pos.x, pos.z);
            if self.show && self.air > 0.16 && (gap > 0.55 || self.air > 0.4) {
                out.grab = true;
            }
            out.pitch = 0.0;
            out.steer = if self.jumps % 3 == 2 && self.show { 0.9 } else { 0.0 };
            self.steer = 0.0;
            return;
        }
        if self.air > 0.0 {
            self.show = false;
        }
        self.air = 0.0;
        if self.jump > 0.0 {
            self.jump += dt;
            out.steer *= 0.4;
            // Толчок у самой кромки.
            if lip(world, pos, dir, 1.0 + speed * 0.13) || self.jump > 1.3 {
                self.jump = 0.0;
                self.cooldown = 3.0;
                self.jumps += 1;
                self.show = true;
                if self.jumps % 3 == 2 {
                    out.steer = 0.8;
                }
            } else {
                out.jump = true;
            }
            return;
        }
        let go = self.tricks && self.cooldown < 0.0 && speed > 8.0 && clear > speed * 1.6 && !f.tumbling;
        // В полёте не свернуть: прямо по курсу должно быть просторно до самого приземления.
        let open = || self.clear(world, pos, dir, speed, [0.0; 3], speed * 2.4) == (speed * 2.4, 0.0);
        // И приземлиться надо у оси трассы, а не под стеной леса.
        let near_axis = || {
            let p = pos + dir * (speed * 1.6);
            xz(route::point(&world.route, route::locate(&world.route, p, self.at).at) - p).length() < 7.0
        };
        if go && (0..6).any(|i| lip(world, pos, dir, speed * (0.35 + 0.08 * i as f32))) && open() && near_axis() && lips(world, pos, dir, speed).all(|d| landing(world, pos, dir, d, speed, POP) < 11.0) {
            self.jump = 1e-3;
            out.jump = true;
        }
    }
}

/// Препятствие ниже прыжка; `p` точка снега под серединой пути.
fn low(c: &Collider, p: Vec3) -> bool {
    !matches!(c, Collider::Cylinder { .. }) && contact(c, p + Vec3::Y * 1.1, 0.3).is_none()
}

/// Перегиб на расстоянии `d`: дальше склон заметно круче, чем до него.
fn lip(world: &World, pos: Vec3, dir: Vec3, d: f32) -> bool {
    let h = |s: f32| {
        let p = pos + dir * s;
        world.height(p.x, p.z)
    };
    let (a, b, c) = (h(d - 2.5), h(d), h(d + 5.0));
    (b - a) / 2.5 - (c - b) / 5.0 > 0.24
}

/// Кромки прямо по курсу на ближайшие две секунды пути, м.
fn lips(world: &World, pos: Vec3, dir: Vec3, speed: f32) -> impl Iterator<Item = f32> {
    (0..(speed * 2.0 / 1.5) as i32).map(|i| 2.0 + 1.5 * i as f32).filter(move |&d| lip(world, pos, dir, d))
}

/// Удар о склон после полёта с кромки в `d` метрах, м/с поперёк снега. `pop` прибавка хода вверх от толчка.
fn landing(world: &World, pos: Vec3, dir: Vec3, d: f32, speed: f32, pop: f32) -> f32 {
    let h = |s: f32| {
        let p = pos + dir * s;
        world.height(p.x, p.z)
    };
    // Ход по касательной к снегу перед кромкой, дальше баллистика.
    let rise = (h(d) - h(d - 2.0)) / 2.0;
    let run = speed / (1.0 + rise * rise).sqrt();
    let up = rise * run + pop;
    let mut t = 0.1;
    while t < 2.0 && h(d) + up * t - 4.905 * t * t > h(d + run * t) {
        t += 0.05;
    }
    let at = d + run * t;
    let n = Vec3::new(0.0, 2.0, h(at - 1.0) - h(at + 1.0)).normalize();
    -Vec3::new(0.0, up - 9.81 * t, run).dot(n)
}

/// На этом ходу посадка с бугра выйдет жёсткой, а до более мягкой ещё можно успеть затормозить.
/// Медленнее не всегда мягче: на полном ходу перелетают полку, на среднем падают прямо на неё.
fn too_fast(world: &World, pos: Vec3, dir: Vec3, speed: f32) -> bool {
    lips(world, pos, dir, speed).any(|d| {
        let now = landing(world, pos, dir, d, speed, 0.0);
        // Торможение снимает около 3.5 м/с за секунду.
        let least = (speed * speed - 7.0 * d).max(49.0).sqrt();
        now > 10.5 && (1..=8).map(|i| speed - i as f32).take_while(|&v| v >= least).any(|v| landing(world, pos, dir, d, v, 0.0) < 9.5)
    })
}

fn segment(world: &World, at: f32) -> f32 {
    let i = (at as usize).min(world.route.len().saturating_sub(2));
    if world.route.len() < 2 { 8.0 } else { (world.route[i + 1] - world.route[i]).length().max(0.5) }
}

fn turn_rate(steer: f32, speed: f32) -> f32 {
    steer * (0.6 + 0.4 * steer.abs()) * 11.0 / speed.max(6.0)
}

/// Преследование точки: руль, при котором дуга проходит через цель.
fn steer_to(dir: Vec3, to: Vec3, speed: f32) -> f32 {
    let d = to.length().max(1.0);
    let sin = dir.cross(to / d).y;
    let turn = -2.0 * sin / d * speed;
    let s = turn / turn_rate(1.0, speed);
    // Обратная к форме отклика руля.
    let a = s.abs().min(1.0);
    (a / (0.6 + 0.4 * a.sqrt())).min(1.0) * s.signum()
}
