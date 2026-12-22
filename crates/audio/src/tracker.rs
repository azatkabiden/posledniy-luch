//! Игровой поток: превращает `FrameState` и `World` в `Controls` и события.
use crate::dsp::{Rng, step};
use crate::link::*;
use core3d::frame::FrameState;
use core3d::rig::Bone;
use core3d::scene::{Collider, PropKind, World};
use glam::{Vec2, Vec3};

const CELL: f32 = 12.0;
const LIMBS: [Bone; 4] = [Bone::HandF, Bone::HandB, Bone::Chest, Bone::ShinF];

/// Плотность леса и ближайшие деревья по клеткам: в кадре смотрим только девять клеток.
struct Forest {
    origin: Vec2,
    w: usize,
    h: usize,
    start: Vec<u32>,
    pos: Vec<Vec2>,
    density: Vec<f32>,
}
impl Forest {
    fn new(world: &World) -> Self {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for t in &world.trees {
            let p = Vec2::new(t.pos.x, t.pos.z);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        if world.trees.is_empty() || !(hi - lo).is_finite() {
            return Self { origin: Vec2::ZERO, w: 0, h: 0, start: vec![0], pos: vec![], density: vec![] };
        }
        let (w, h) = (((hi.x - lo.x) / CELL) as usize + 1, ((hi.y - lo.y) / CELL) as usize + 1);
        let cell = |p: Vec2| ((p.y - lo.y) / CELL) as usize * w + ((p.x - lo.x) / CELL) as usize;
        let mut start = vec![0u32; w * h + 1];
        for t in &world.trees {
            start[cell(Vec2::new(t.pos.x, t.pos.z)) + 1] += 1;
        }
        // Полная плотность: дерево на 30 м²; дальше лес уже не становится глуше.
        let mut density: Vec<f32> = start[1..].iter().map(|n| *n as f32 * 30.0 / (CELL * CELL)).collect();
        for _ in 0..2 {
            let d = density.clone();
            for j in 0..h {
                for i in 0..w {
                    let (mut s, mut n) = (0.0, 0.0);
                    for y in j.saturating_sub(1)..(j + 2).min(h) {
                        for x in i.saturating_sub(1)..(i + 2).min(w) {
                            s += d[y * w + x];
                            n += 1.0;
                        }
                    }
                    density[j * w + i] = s / n;
                }
            }
        }
        for i in 0..w * h {
            start[i + 1] += start[i];
        }
        let mut at = start.clone();
        let mut pos = vec![Vec2::ZERO; world.trees.len()];
        for t in &world.trees {
            let p = Vec2::new(t.pos.x, t.pos.z);
            let c = cell(p);
            pos[at[c] as usize] = p;
            at[c] += 1;
        }
        Self { origin: lo, w, h, start, pos, density }
    }
    fn density(&self, p: Vec2) -> f32 {
        let q = (p - self.origin) / CELL - 0.5;
        let (i, j) = (q.x.floor(), q.y.floor());
        let at = |x: f32, y: f32| {
            if x < 0.0 || y < 0.0 || x >= self.w as f32 || y >= self.h as f32 { 0.0 } else { self.density[y as usize * self.w + x as usize] }
        };
        let (u, v) = (q.x - i, q.y - j);
        let a = at(i, j) * (1.0 - u) + at(i + 1.0, j) * u;
        let b = at(i, j + 1.0) * (1.0 - u) + at(i + 1.0, j + 1.0) * u;
        step(0.04, 0.8, a * (1.0 - v) + b * v)
    }
    fn around(&self, p: Vec2, mut f: impl FnMut(Vec2)) {
        let q = (p - self.origin) / CELL;
        if self.w == 0 || !q.is_finite() {
            return;
        }
        let (ci, cj) = (q.x.floor() as i64, q.y.floor() as i64);
        for j in (cj - 1).max(0)..(cj + 2).min(self.h as i64) {
            for i in (ci - 1).max(0)..(ci + 2).min(self.w as i64) {
                let c = j as usize * self.w + i as usize;
                for t in &self.pos[self.start[c] as usize..self.start[c + 1] as usize] {
                    f(*t);
                }
            }
        }
    }
}

struct Kind {
    /// Точки в мире, из которых слышен этот звук.
    points: Vec<Vec3>,
    /// На каком расстоянии громкость полная и где звук уже не слышен.
    near: f32,
    far: f32,
    slots: std::ops::Range<usize>,
}

pub struct Tracker {
    forest: Forest,
    kinds: Vec<Kind>,
    village: (Vec3, f32),
    chosen: [usize; SOURCES],
    prev_vel: Vec3,
    prev_limbs: [Vec3; 4],
    prev_lantern: (Vec3, Vec3),
    prev_tumble: bool,
    grounded: bool,
    airtime: f32,
    since_hit: f32,
    since_tinkle: f32,
    first: bool,
    rng: Rng,
    pub ctl: Controls,
}

/// Всё, что приходит из игры, проверяется здесь: в поток звука не попадает ни NaN, ни бесконечность.
fn ok(x: f32, lo: f32, hi: f32) -> f32 {
    if x.is_finite() { x.clamp(lo, hi) } else { lo.max(0.0).min(hi) }
}

impl Tracker {
    pub fn new(world: &World) -> Self {
        let props = |f: &dyn Fn(PropKind) -> bool, up: f32| -> Vec<Vec3> { world.props.iter().filter(|p| f(p.kind)).map(|p| p.pos + Vec3::Y * up).collect() };
        let cabins = props(&|k| matches!(k, PropKind::CabinSmall | PropKind::CabinLarge), 1.5);
        let centre = if cabins.is_empty() { world.finish } else { cabins.iter().sum::<Vec3>() / cabins.len() as f32 };
        let spread = cabins.iter().map(|c| c.distance(centre)).fold(60.0, f32::max);
        let mut chapel = props(&|k| k == PropKind::Chapel, 9.0);
        if chapel.is_empty() && !cabins.is_empty() {
            chapel.push(centre + Vec3::new(40.0, 10.0, 60.0));
        }
        // Собака живёт на окраине, за домами: ближе она бы отвлекала.
        let dog = if cabins.is_empty() { vec![] } else { vec![centre + Vec3::new(-(spread * 0.7 + 60.0), 0.0, spread * 0.4)] };
        let hum = if cabins.is_empty() { vec![] } else { vec![centre] };
        let k = |points, near, far, slots| Kind { points, near, far, slots };
        let kinds = vec![
            k(props(&|k| k == PropKind::FirePit, 0.4), 3.0, 90.0, FIRE..FIRE + 1),
            k(cabins, 7.0, 60.0, HEARTH..HEARTH + 1),
            k(chapel, 90.0, 1600.0, CHAPEL..CHAPEL + 1),
            k(props(&|k| k == PropKind::LampPost, 2.7), 4.0, 38.0, LAMP_A..LAMP_B + 1),
            k(props(&|k| k == PropKind::LiftPylon, 8.0), 9.0, 130.0, LIFT_A..LIFT_B + 1),
            k(hum, 40.0, 700.0, HUM..HUM + 1),
            k(dog, 60.0, 900.0, DOG..DOG + 1),
            k(props(&|k| k == PropKind::Bridge, 0.0), 6.0, 70.0, BROOK..BROOK + 1),
        ];
        Self {
            forest: Forest::new(world),
            kinds,
            village: (centre, spread),
            chosen: [usize::MAX; SOURCES],
            prev_vel: Vec3::ZERO,
            prev_limbs: [Vec3::ZERO; 4],
            prev_lantern: (Vec3::ZERO, Vec3::ZERO),
            prev_tumble: false,
            grounded: true,
            airtime: 0.0,
            since_hit: 9.0,
            since_tinkle: 9.0,
            first: true,
            rng: Rng::new(71),
            ctl: Controls::default(),
        }
    }

    pub fn update(&mut self, fs: &FrameState, world: &World, mut emit: impl FnMut(Event)) {
        if !(fs.dt > 0.0) || !fs.dt.is_finite() {
            return; // время стоит: держим прошлое состояние
        }
        let dt = fs.dt.clamp(1e-3, 0.1);
        let cam = &fs.camera;
        let k = &fs.contact;
        let pelvis = fs.pose.pos(Bone::Pelvis);
        let eye = cam.eye;
        if !(eye.is_finite() && pelvis.is_finite() && fs.velocity.is_finite() && cam.dir.is_finite() && cam.up.is_finite() && fs.wind.is_finite()) {
            return;
        }
        let fresh = self.first || cam.cut;
        let right = cam.dir.cross(cam.up).normalize_or(-Vec3::X);
        let ahead = cam.dir.normalize_or(Vec3::Z);
        let c = &mut self.ctl;

        c.tod = ok(fs.tod, 0.0, 1.0);
        c.speed = ok(k.speed.abs(), 0.0, 45.0);
        c.edge = ok(k.edge.abs(), 0.0, 1.4);
        c.skid = ok(k.skid.abs(), 0.0, 20.0);
        c.depth = ok(k.depth, 0.0, 1.0);
        c.load = ok(k.load, 0.0, 4.0);
        c.groomed = ok(k.groomed, 0.0, 1.0);
        c.powder = ok(k.powder, 0.0, 1.0);
        c.ground = if k.grounded { 1.0 } else { 0.0 };
        c.tumble = if fs.tumbling { 1.0 } else { 0.0 };
        c.height = if k.grounded { 0.0 } else { ok(pelvis.y - 0.9 - world.height(pelvis.x, pelvis.z), 0.0, 60.0) };
        // Наклон камеры = наклон головы: на него поворачивается и кант, и ветер в ушах.
        let roll = ok(right.y, -1.0, 1.0);
        c.lean = ok(-roll * 2.5, -1.0, 1.0);
        let flow = fs.wind - fs.velocity;
        c.air = ok(flow.length(), 0.0, 60.0);
        let from = -flow.normalize_or(Vec3::ZERO);
        c.air_side = ok(from.dot(right) * 1.4 - roll * 1.2, -1.0, 1.0);

        // Лес: плотность и шелест проносящихся рядом крон.
        let here = Vec2::new(pelvis.x, pelvis.z);
        c.forest = self.forest.density(here);
        let (mut l, mut r) = (0.0f32, 0.0f32);
        let right2 = Vec2::new(right.x, right.z).normalize_or(Vec2::NEG_X);
        self.forest.around(here, |t| {
            let d = t - here;
            let g = 1.0 / (1.0 + (d.length() * 0.42).powi(3));
            let side = d.dot(right2) / d.length().max(0.5);
            l += g * (0.5 - 0.5 * side);
            r += g * (0.5 + 0.5 * side);
        });
        (c.near_l, c.near_r) = (l.min(1.0), r.min(1.0));

        let (vc, vr) = self.village;
        c.village = if self.kinds[1].points.is_empty() { step(0.62, 0.8, c.tod) } else { 1.0 - step(vr * 0.9, vr * 1.8 + 120.0, eye.distance(vc)) };

        // Источники: каждому слоту ближайшая точка; сосед перехватывает слот только с запасом, чтобы звук не метался.
        for kind in &self.kinds {
            let mut taken = usize::MAX;
            for slot in kind.slots.clone() {
                let mut best = (f32::MAX, usize::MAX);
                for (i, p) in kind.points.iter().enumerate() {
                    let d = p.distance_squared(eye) * if self.chosen[slot] == i { 0.7 } else { 1.0 };
                    if i != taken && d < best.0 {
                        best = (d, i);
                    }
                }
                taken = best.1;
                self.chosen[slot] = best.1;
                c.src[slot] = if let Some(p) = kind.points.get(best.1) {
                    let rel = *p - eye;
                    let d = rel.length().max(0.01);
                    let front = rel.dot(ahead) / d;
                    Source {
                        gain: ok(kind.near / d.max(kind.near) * (1.0 - step(kind.far * 0.6, kind.far, d)), 0.0, 1.0),
                        pan: ok(rel.dot(right) / d * step(0.0, kind.near, d).max(0.2), -1.0, 1.0),
                        dist: ok(d, 0.0, 5000.0),
                        rear: ok(-front, 0.0, 1.0),
                    }
                } else {
                    Source::default()
                };
            }
        }

        // Шорох куртки: насколько быстро руки и корпус движутся относительно таза.
        let mut limbs = 0.0;
        for (b, p) in LIMBS.iter().zip(&mut self.prev_limbs) {
            let q = fs.pose.pos(*b) - pelvis;
            limbs += (q - *p).length() / dt;
            *p = q;
        }
        let body = if fresh { 0.0 } else { ok(limbs / 9.0, 0.0, 1.0) };
        c.body += (body - c.body) * (dt / 0.05).min(1.0);

        // Фонарик звякает от рывков.
        self.since_tinkle += dt;
        let q = fs.pose.pos(Bone::Lantern) - pelvis;
        let v = (q - self.prev_lantern.0) / dt;
        let jerk = ok((v - self.prev_lantern.1).length(), 0.0, 20.0);
        self.prev_lantern = (q, v);
        if !fresh && jerk > 0.9 && self.since_tinkle > 0.28 && self.rng.chance(0.5) {
            self.since_tinkle = 0.0;
            emit(Event::Tinkle { s: (jerk / 5.0).min(1.0) });
        }

        self.since_hit += dt;
        let dv = ok((fs.velocity - self.prev_vel).length(), 0.0, 60.0);
        if !fresh {
            let impact = ok(k.impact, 0.0, 25.0);
            if impact > 0.5 && self.since_hit > 0.09 {
                emit(Event::Land { s: (impact / 9.0).min(1.0).powf(0.8), hard: c.groomed * (1.0 - 0.7 * c.powder) });
                self.since_hit = 0.0;
                self.since_tinkle = 0.1;
            }
            // Толчок слышен, только когда доска правда ушла вверх, а не на каждой кочке.
            let lift = fs.velocity.dot(world.normal(pelvis.x, pelvis.z));
            if self.grounded && !k.grounded && lift.is_finite() && lift > 1.0 && self.airtime == 0.0 {
                emit(Event::Jump { s: (lift / 6.0).min(1.0) });
            }
            // Столкновения игра отдельно не сообщает: узнаём по рывку скорости рядом с препятствием.
            if dv > 2.5 && self.since_hit > 0.35 && impact < 2.0 {
                if let Some((wood, side)) = touched(world, pelvis, right) {
                    self.since_hit = 0.0;
                    if wood {
                        emit(Event::Wood { s: (dv / 12.0).min(1.0), pan: side });
                    } else {
                        emit(Event::Land { s: (dv / 14.0).min(1.0), hard: 0.8 });
                    }
                }
            }
            if fs.tumbling && !self.prev_tumble {
                emit(Event::Fall { s: ((c.speed + dv) / 18.0).clamp(0.25, 1.0) });
            }
        }
        self.airtime = if k.grounded { 0.0 } else { self.airtime + dt };
        self.grounded = k.grounded;
        self.prev_vel = fs.velocity;
        self.prev_tumble = fs.tumbling;
        self.first = false;
    }
}

/// Есть ли рядом препятствие: (дерево ли, сторона).
fn touched(world: &World, p: Vec3, right: Vec3) -> Option<(bool, f32)> {
    let mut best: Option<(f32, bool, Vec3)> = None;
    for c in &world.colliders {
        let (centre, reach, wood) = match *c {
            Collider::Cylinder { base, radius, height } if p.y < base.y + height + 1.5 => (base, radius, true),
            Collider::Cylinder { .. } => continue,
            Collider::Box { center, half, .. } => (center, half.x.max(half.z), true),
            Collider::Sphere { center, radius } => (center, radius, false),
        };
        let d = Vec2::new(centre.x - p.x, centre.z - p.z).length() - reach;
        if d < 1.6 && best.is_none_or(|b| d < b.0) {
            best = Some((d, wood, centre - p));
        }
    }
    best.map(|(_, wood, rel)| (wood, (rel.normalize_or_zero().dot(right) * 0.6).clamp(-0.6, 0.6)))
}
