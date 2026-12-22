//! Физика доски и райдера, процедурная анимация, камера и автопилот.
//!
//! Внутри фиксированный шаг 240 Гц, наружу кадр интерполируется между двумя последними шагами,
//! поэтому движение одинаковое при любой частоте кадров. В `update` нет выделений памяти.
mod autopilot;
mod camera;
mod cloth;
mod math;
mod obstacles;
mod ragdoll;
mod ride;
mod rider;
mod route;
mod skel;

pub use autopilot::Autopilot;

use camera::{Chase, Subject, View};
use cloth::Cloth;
use core3d::frame::{BoardContact, FrameState};
use core3d::glam::{Quat, Vec2, Vec3};
use core3d::rig::Bone;
use core3d::scene::World;
use math::*;
use obstacles::Obstacles;
use ragdoll::Ragdoll;
use ride::{Outcome, Ride};
use rider::Rider;
use skel::{Rig, Skel};

/// Шаг физики.
pub const STEP: f32 = 1.0 / 240.0;
/// Дольше этого кадр не навёрстывается: игра замедлится, а не сорвётся в спираль.
const MAX_FRAME: f32 = 0.1;
const TUMBLE_MIN: f32 = 1.0;
const TUMBLE_MAX: f32 = 1.75;
const RISE: f32 = 1.05;

/// Намерение игрока на этот кадр. Сглаживать не нужно: этим занимается физика.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// -1..1, + вправо по экрану. В воздухе доворачивает корпус.
    pub steer: f32,
    /// -1 тормоз .. +1 присесть и разогнаться. При зажатом прыжке: сальто назад / вперёд.
    pub pitch: f32,
    /// Удержание приседает, отпускание толкает.
    pub jump: bool,
    /// Схватить доску в полёте.
    pub grab: bool,
    /// Поворот обзора за этот кадр, рад: x вправо, y вверх. Сам возвращается через ~1.5 с.
    pub look: Vec2,
}

#[derive(Clone)]
enum Mode {
    Ride,
    Tumble(Box<Ragdoll>),
    /// Встаёт: поза кувырка перетекает в стойку.
    Rise { from: Box<Rig>, origin: Vec3, t: f32 },
}

#[derive(Clone, Copy)]
struct Snapshot {
    skel: Skel,
    view: View,
    vel: Vec3,
    edge: (Vec3, Vec3),
}

pub struct Sim {
    solid: Obstacles,
    sight: Obstacles,
    ride: Ride,
    rider: Rider,
    cloth: Cloth,
    chase: Chase,
    mode: Mode,
    /// Память под кувырок, чтобы не выделять её посреди спуска.
    spare: (Option<Box<Ragdoll>>, Option<Box<Rig>>),
    prev: Snapshot,
    now: Snapshot,
    rest: f32,
    steps: u64,
    time: f32,
    tod: f32,
    at: f32,
    route_dir: Vec3,
    stuck: f32,
    cut: bool,
    finishing: bool,
    finish_left: bool,
    /// Отпускал ли игрок управление после остановки на площади.
    rested: bool,
}

impl Sim {
    pub fn new(world: &World) -> Self {
        let dir = Quat::from_rotation_y(world.spawn_yaw) * Vec3::Z;
        let ride = Ride::new(world, world.spawn, dir, 0.0);
        let mut rider = Rider::new(&ride);
        let mut rig = rider.step(world, &ride, &Input::default(), false, STEP);
        // Пружины доходят до покоя заранее, чтобы первый кадр не «усаживался».
        for _ in 0..240 {
            rig = rider.step(world, &ride, &Input::default(), false, STEP);
        }
        let skel = rig.assemble();
        let place = route::locate(&world.route, ride.pos, None);
        let chase = Chase::new(&subject(&ride, &skel, dir, 1.0));
        let view = View { eye: ride.pos, dir, up: Vec3::Y, fov: 0.9 };
        let snap = Snapshot { skel, view, vel: Vec3::ZERO, edge: ride.edge_line() };
        let mut out = Self {
            solid: Obstacles::new(world.colliders.clone()),
            sight: Obstacles::for_camera(world),
            cloth: Cloth::new(&skel),
            mode: Mode::Ride,
            spare: (Some(Box::new(Ragdoll::new(&skel, &skel, STEP, Vec3::ZERO, Vec3::ZERO))), Some(Box::new(rig))),
            prev: snap,
            now: snap,
            rest: 0.0,
            steps: 0,
            time: 0.0,
            tod: route::tod(world, place.at),
            at: place.at,
            route_dir: place.dir,
            stuck: 0.0,
            cut: true,
            finishing: false,
            finish_left: false,
            rested: false,
            ride,
            rider,
            chase,
        };
        out.settle(world);
        out
    }

    /// Начать спуск заново.
    pub fn respawn(&mut self, world: &World) {
        let dir = Quat::from_rotation_y(world.spawn_yaw) * Vec3::Z;
        self.place(world, world.spawn, dir, 0.0);
        self.at = route::locate(&world.route, world.spawn, None).at;
        self.tod = route::tod(world, self.at);
        self.finish_left = false;
    }

    /// Перенести райдера на долю маршрута `progress` (для снимков, замеров и отладки).
    pub fn teleport(&mut self, world: &World, progress: f32, speed: f32) {
        let at = progress.clamp(0.0, 1.0) * world.route.len().saturating_sub(1) as f32;
        let p = route::point(&world.route, at);
        let dir = route::locate(&world.route, p, Some(at)).dir;
        self.place(world, p, dir, speed);
        self.at = at;
        self.tod = route::tod(world, at);
        self.finish_left = false;
    }

    fn place(&mut self, world: &World, p: Vec3, dir: Vec3, speed: f32) {
        self.ride = Ride::new(world, p, dir, speed);
        self.rider = Rider::new(&self.ride);
        if let Mode::Tumble(b) = std::mem::replace(&mut self.mode, Mode::Ride) {
            self.spare.0 = Some(b);
        }
        self.route_dir = dir;
        self.stuck = 0.0;
        self.rest = 0.0;
        self.finishing = false;
        self.cut = true;
        let rig = self.rider.step(world, &self.ride, &Input::default(), false, STEP);
        let skel = rig.assemble();
        self.cloth = Cloth::new(&skel);
        self.chase = Chase::new(&subject(&self.ride, &skel, dir, if speed < 1.0 { 1.0 } else { 0.0 }));
        self.settle(world);
    }

    /// Прогреть камеру и ткань на месте.
    fn settle(&mut self, world: &World) {
        let still = self.ride.parked;
        for _ in 0..if still { 720 } else { 1 } {
            self.advance(world, &Input::default());
        }
        if !still {
            // На ходу прогреваем только камеру: райдер не должен уехать.
            let s = subject(&self.ride, &self.now.skel, self.route_dir, 0.0);
            let still = Subject { vel: s.vel * Vec3::new(1.0, 0.0, 1.0), ..s };
            for _ in 0..720 {
                self.now.view = self.chase.step(world, &self.sight, &still, STEP);
            }
        }
        self.prev = self.now;
    }

    pub fn update(&mut self, world: &World, input: &Input, dt: f32) -> FrameState {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.chase.turn(input.look);
        self.rest += dt.min(MAX_FRAME);
        let start = self.time;
        while self.rest >= STEP {
            self.rest -= STEP;
            self.advance(world, input);
        }
        self.frame(self.time - start, dt)
    }

    fn advance(&mut self, world: &World, input: &Input) {
        self.steps += 1;
        self.time = (self.steps as f64 * STEP as f64) as f32;
        self.prev = self.now;
        let mut input = Input {
            steer: if input.steer.is_finite() { input.steer.clamp(-1.0, 1.0) } else { 0.0 },
            pitch: if input.pitch.is_finite() { input.pitch.clamp(-1.0, 1.0) } else { 0.0 },
            ..*input
        };
        self.finish(world, &mut input);
        // Сидя не поехать: сначала встаёт.
        if self.rider.sit.x > 0.25 && self.ride.parked {
            let wants = input.steer.abs() > 0.12 || input.pitch > 0.15 || input.jump;
            if wants {
                self.finishing = false;
                self.rider.wake();
            }
            input = Input { look: input.look, ..Input::default() };
        }

        let mut rig;
        match &mut self.mode {
            Mode::Tumble(doll) => {
                doll.step(world, &self.solid, STEP);
                self.ride.impact = self.ride.impact.max(doll.impact);
                doll.impact = 0.0;
                rig = doll.rig(&[Quat::IDENTITY; 2]);
                let v = doll.velocity();
                self.ride.pos = rig.board_p;
                self.ride.vel = v;
                let calm = v.length() < 2.0 && doll.time > TUMBLE_MIN;
                let low = rig.pelvis.y - world.height(rig.pelvis.x, rig.pelvis.z) < 0.9;
                if low && (calm || doll.time > TUMBLE_MAX) || doll.time > 5.0 {
                    self.stand_up(world, rig, v);
                }
            }
            Mode::Ride | Mode::Rise { .. } => {
                let mut risen = 1.0;
                if let Mode::Rise { t, .. } = &mut self.mode {
                    *t += STEP;
                    risen = *t / RISE;
                    // Пока встаёт, управление возвращается постепенно.
                    let k = smooth((risen - 0.45) / 0.5);
                    input = Input { steer: input.steer * k, pitch: input.pitch.max(0.0) * k, jump: input.jump && risen > 0.9, grab: false, ..input };
                }
                let out = self.ride.step(world, &self.solid, &input, STEP);
                rig = self.rider.step(world, &self.ride, &input, self.finishing, STEP);
                if let Mode::Rise { from, origin, .. } = &self.mode {
                    let mut a = **from;
                    let shift = self.ride.pos - *origin;
                    a.board_p += shift;
                    a.pelvis += shift;
                    rig = a.blend(&rig, smooth(risen));
                }
                if risen >= 1.0
                    && let Mode::Rise { from, .. } = std::mem::replace(&mut self.mode, Mode::Ride)
                {
                    self.spare.1 = Some(from);
                }
                if let Outcome::Crash(hit) = out {
                    let doll = Ragdoll::new(&self.prev.skel, &self.now.skel, STEP, self.ride.vel, hit);
                    if let Mode::Rise { from, .. } = std::mem::replace(&mut self.mode, Mode::Ride) {
                        self.spare.1 = Some(from);
                    }
                    let mut spare = self.spare.0.take().unwrap_or_else(|| Box::new(doll.clone()));
                    *spare = doll;
                    rig = spare.rig(&[Quat::IDENTITY; 2]);
                    self.mode = Mode::Tumble(spare);
                }
            }
        }

        let mut skel = rig.assemble();
        let tumbling = matches!(self.mode, Mode::Tumble(_));
        let vel = self.ride.vel;
        self.cloth.step(world, &mut skel, self.rider.board_bend(), vel, self.wind(), STEP);

        // --- маршрут, время суток, застревание ---
        let place = route::locate(&world.route, self.ride.pos, Some(self.at));
        self.at = place.at;
        self.route_dir = norm_or(self.route_dir + (place.dir - self.route_dir) * ease(1.5, STEP), place.dir);
        let ahead = (route::tod(world, self.at) - self.tod).max(0.0);
        self.tod = (self.tod + (ahead * ease(1.2, STEP)).min(0.03 * STEP)).min(1.0);

        let calm = if self.ride.parked && !tumbling { 1.0 } else { 0.0 };
        let subj = subject(&self.ride, &skel, self.route_dir, calm);
        let view = self.chase.step(world, &self.sight, &subj, STEP);
        self.now = Snapshot { skel, view, vel, edge: self.ride.edge_line() };
        self.recover(world, &input);
    }

    /// На площади райдер сам тормозит и отдыхает; любое движение отпускает его дальше.
    fn finish(&mut self, world: &World, input: &mut Input) {
        let d = xz(world.finish) - xz(self.ride.pos);
        let v = xz(self.ride.vel);
        let dist = d.length();
        if dist > 60.0 {
            self.finish_left = false;
        }
        let stop = v.length_squared() / (2.0 * 5.2) + 3.0;
        let reached = dist < 14.0 || (dist < stop.min(40.0) && v.dot(d) > 0.8 * v.length() * dist);
        if !self.finishing && !self.finish_left && reached && world.route.len() > 1 {
            self.finishing = true;
        }
        if self.finishing {
            let wants = input.steer.abs() > 0.3 || input.pitch > 0.3 || input.jump;
            // Зажатая с ходу клавиша не считается желанием ехать дальше: нужно новое нажатие.
            self.rested = self.ride.parked && (self.rested || !wants);
            if self.ride.parked && !self.rested {
                *input = Input { look: input.look, ..Input::default() };
            } else if wants && self.ride.parked && self.rider.sit.x < 0.25 {
                self.finishing = false;
                self.finish_left = true;
            } else if !self.ride.parked {
                *input = Input { steer: input.steer * 0.3, pitch: -1.0, look: input.look, ..Input::default() };
            }
        }
        if !self.finishing {
            self.rested = false;
            if self.rider.sit.x > 0.25 && dist < 60.0 {
                self.finish_left = true;
            }
        }
    }

    fn stand_up(&mut self, world: &World, rig: Rig, v: Vec3) {
        let (p, n) = ride::surface(world, rig.board_p.x, rig.board_p.z);
        let nose = ortho(rig.board_q * Vec3::Z, n);
        let slide = (v - n * v.dot(n)).clamp_length_max(5.0);
        let travel = norm_or(slide, self.route_dir);
        let mut ride = Ride::new(world, p, travel, slide.length().max(0.5));
        ride.fwd = nose;
        ride.dir = if nose.dot(ride.heading) < 0.0 { -1.0 } else { 1.0 };
        ride.leg = 0.44;
        ride.mass = p + n * ride.leg;
        ride.impact = self.ride.impact;
        self.ride = ride;
        self.rider = Rider::new(&self.ride);
        self.rider.sit = S1::at(0.85);
        let mut from = self.spare.1.take().unwrap_or_else(|| Box::new(rig));
        *from = rig;
        if let Mode::Tumble(b) = std::mem::replace(&mut self.mode, Mode::Rise { from, origin: p, t: 0.0 }) {
            self.spare.0 = Some(b);
        }
    }

    /// Застрял или уехал за край карты: вернуть на маршрут с ходом.
    fn recover(&mut self, world: &World, input: &Input) {
        let p = xz(self.ride.pos) - world.near.origin;
        let s = world.near.size();
        let edge = p.x.min(p.y).min(s.x - p.x).min(s.y - p.y);
        let still = matches!(self.mode, Mode::Ride) && !self.ride.parked && self.ride.speed() < 0.7;
        let blocked = still && (input.steer != 0.0 || input.pitch > 0.0 || self.stuck > 2.0);
        self.stuck = if blocked || still { self.stuck + STEP } else { 0.0 };
        if edge < 6.0 || self.stuck > 4.0 || !self.ride.pos.is_finite() {
            let last = world.route.len().saturating_sub(1) as f32;
            let mut at = (self.at + 1.0).min(last);
            // Ищем рядом место без препятствий.
            for k in 0..8 {
                let p = route::point(&world.route, at);
                let p = Vec3::new(p.x, world.height(p.x, p.z), p.z) + Vec3::Y * 0.7;
                if !self.solid.near(p).any(|c| obstacles::contact(c, p, 1.4).is_some()) {
                    break;
                }
                at = (self.at + 1.0 + k as f32 * 0.5).min(last);
            }
            let p = route::point(&world.route, at);
            let dir = route::locate(&world.route, p, Some(at)).dir;
            self.place(world, p, dir, if at >= last { 0.0 } else { 5.0 });
            self.at = at;
        }
    }

    /// Ветер с порывами: на хребте сильнее, в деревне почти тихо.
    fn wind(&self) -> Vec3 {
        let t = self.time;
        let base = lerp(3.4, 0.9, smooth(self.tod / 0.8));
        let gust = 1.0 + 0.45 * wobble(t * 0.35, 1.0) + 0.2 * wobble(t * 1.1, 4.0);
        // Дует из долины, навстречу и чуть справа.
        let a = 3.9 + 0.35 * wobble(t * 0.08, 8.0);
        Vec3::new(a.sin(), 0.05 * wobble(t * 0.5, 6.0), a.cos()) * (base * gust)
    }

    fn frame(&mut self, stepped: f32, dt: f32) -> FrameState {
        let t = (self.rest / STEP).clamp(0.0, 1.0);
        let (a, b) = (&self.prev, &self.now);
        let tumbling = matches!(self.mode, Mode::Tumble(_));
        let impact = if stepped > 0.0 { std::mem::take(&mut self.ride.impact) } else { 0.0 };
        let r = &self.ride;
        let contact = BoardContact {
            grounded: r.flight.is_none() && !tumbling,
            tail: a.edge.0.lerp(b.edge.0, t),
            nose: a.edge.1.lerp(b.edge.1, t),
            edge: r.edge.x,
            skid: r.skid,
            speed: a.vel.lerp(b.vel, t).length(),
            depth: r.depth,
            load: if r.flight.is_none() { r.load } else { 0.0 },
            impact: if impact > 0.8 { impact } else { 0.0 },
            groomed: r.snow.groomed,
            powder: r.snow.powder,
        };
        FrameState {
            time: self.time + self.rest - STEP,
            dt,
            tod: self.tod,
            camera: a.view.blend(&b.view, t, std::mem::take(&mut self.cut)),
            pose: a.skel.pose(&b.skel, t),
            velocity: a.vel.lerp(b.vel, t),
            contact,
            tumbling,
            wind: self.wind(),
        }
    }

    /// Доля маршрута 0..1.
    pub fn progress(&self, world: &World) -> f32 {
        self.at / (world.route.len().max(2) - 1) as f32
    }
    /// Доехал до площади и остановился.
    pub fn finished(&self) -> bool {
        self.finishing && self.ride.parked
    }
    /// Стоит на канте и ждёт.
    pub fn parked(&self) -> bool {
        self.ride.parked
    }
    /// Время в полёте, с (0 на снегу).
    pub fn air_time(&self) -> f32 {
        self.ride.flight.map_or(0.0, |f| f.time)
    }
    /// Едет хвостом вперёд.
    pub fn switch(&self) -> bool {
        self.ride.dir < 0.0
    }
    /// Набранное вращение и сальто текущего полёта, рад.
    pub fn trick(&self) -> (f32, f32) {
        self.ride.flight.map_or((0.0, 0.0), |f| (f.spin, f.flip * f.flip_dir))
    }
    /// Держит ли рука доску, 0..1.
    pub fn grab(&self) -> f32 {
        self.rider.grab_weight()
    }
}

fn subject(ride: &Ride, skel: &Skel, route: Vec3, calm: f32) -> Subject {
    let at = skel.p(Bone::Pelvis).lerp(skel.p(Bone::Chest), 0.4);
    let flat = Vec3::new(route.x, 0.0, route.z).normalize_or(Vec3::Z);
    let v = Vec3::new(ride.vel.x, 0.0, ride.vel.z);
    Subject {
        at,
        vel: ride.vel,
        route: flat,
        travel: if v.length() > 0.8 { v.normalize() } else { flat },
        path_rate: ride.path_rate,
        lean: ride.up.dot(norm_or(ride.heading.cross(Vec3::Y), Vec3::X)),
        airborne: ride.flight.is_some(),
        calm,
    }
}
