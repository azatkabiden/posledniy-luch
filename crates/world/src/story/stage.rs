//! Содержание уровня: перила, предметы, события, контрольные точки, огоньки, цели.
//! Всё выводится из плана и готовой сетки высот, поэтому в кеше не хранится.
use super::plan::{CROSSINGS, Plan, RailSpec, Shape, number, start};
use super::relief::Slope;
use crate::curve::mix;
use crate::dims::*;
use crate::layout::{Layout, Trail};
use crate::scatter::{Woods, rotate};
use core3d::grid::Grid;
use core3d::level::*;
use core3d::noise::{Rng, hu};
use core3d::scene::{Collider, Lamp, World};
use glam::{Vec2, Vec3, vec2, vec3};

const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.12);
const LANTERN: Vec3 = Vec3::new(1.0, 0.50, 0.17);
/// Эти огни горят всегда: чуть меньше нуля, чтобы и в начале суток лампа была полной.
const ALWAYS: f32 = -0.1;

pub struct Built {
    pub data: LevelData,
    pub colliders: Vec<Collider>,
}

fn ground(near: &Grid<f32>, p: Vec2) -> Vec3 {
    vec3(p.x, near.bspline(p).0, p.y)
}

/// Перила вдоль трассы: верх идёт за сглаженным снегом на заданной высоте, поэтому не бывает ни ступенек, ни провалов.
fn rail(spec: &RailSpec, axis: &Trail, near: &Grid<f32>) -> (Rail, Vec<Collider>) {
    let n = (spec.len / 1.1).ceil() as usize;
    let step = spec.len / n as f32;
    let mut z = spec.z;
    let mut snow = vec![];
    for _ in 0..=n {
        let s = axis.x.slope(z);
        let l = (1.0 + s * s).sqrt();
        snow.push(ground(near, vec2(axis.x.at(z), z) + vec2(1.0, -s) * (spec.off / l)));
        z += step / l;
    }
    // Первые точки стоят над срезом заезда: их снег продолжаем от чистого места.
    let mut y: Vec<f32> = snow.iter().map(|p| p.y).collect();
    let fall = (y[7.min(n)] - y[3]) / (7.min(n) - 3) as f32;
    for i in (0..3).rev() {
        y[i] = y[i + 1] - fall;
    }
    let smooth: Vec<f32> = (0..=n).map(|i| {
        let r = 3.min(i).min(n - i);
        (i - r..=i + r).map(|j| y[j]).sum::<f32>() / (2 * r + 1) as f32
    }).collect();
    let points: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let top = if t < 0.4 { mix(spec.top[0], spec.top[1], t / 0.4) } else { mix(spec.top[1], spec.top[2], (t - 0.4) / 0.6) };
            vec3(snow[i].x, smooth[i] + top, snow[i].z)
        })
        .collect();
    // Стойки ниже верха: доска над ними проходит, а ехать сквозь перила нельзя.
    let posts = (spec.len / 4.5).ceil() as usize;
    let radius = if spec.kind == RailKind::Steel { 0.05 } else { 0.10 };
    let colliders = (0..=posts)
        .map(|i| {
            let k = (1.0 + (n as f32 - 2.0) * i as f32 / posts as f32).round() as usize;
            let base = ground(near, vec2(points[k].x, points[k].z));
            Collider::Cylinder { base, radius, height: (points[k].y - base.y - 0.14).max(0.12) }
        })
        .collect();
    (Rail { kind: spec.kind, points, width: spec.width }, colliders)
}

/// Перила свободного спуска: три бревна в лесу и две трубы у деревни. Рельеф не тронут, запрыгивают с ходу.
pub fn free(w: &World) -> Built {
    let l = Layout::new();
    let mut out = Built { data: LevelData { id: LevelId::Free, ..Default::default() }, colliders: vec![] };
    let log = |z: f32, off: f32, len: f32| RailSpec { kind: RailKind::Log, z, off, len, width: 0.5, top: [0.36, 0.50, 0.42] };
    let steel = |z: f32, off: f32, len: f32| RailSpec { kind: RailKind::Steel, z, off, len, width: 0.08, top: [0.36, 0.50, 0.42] };
    for s in [log(1318.0, -12.0, 11.0), log(1668.0, 9.5, 12.0), log(2266.0, -12.0, 11.0), steel(2690.0, 5.0, 14.0), steel(3085.0, -5.0, 16.0)] {
        let (r, c) = rail(&s, &l.route, &w.near);
        out.data.rails.push(r);
        out.colliders.extend(c);
    }
    out
}

struct Stage<'a> {
    s: &'a Slope,
    plan: &'a Plan,
    near: &'a Grid<f32>,
    route: &'a [Vec3],
    k: usize,
    out: Built,
}

pub fn build(s: &Slope, id: LevelId, near: &Grid<f32>, route: &[Vec3]) -> Built {
    let k = number(id).expect("уровень истории");
    let mut b = Stage { s, plan: &s.plan, near, route, k, out: Built { data: LevelData { id, ..Default::default() }, colliders: vec![] } };
    b.rails();
    b.items();
    b.bridge();
    b.trees();
    b.checkpoints();
    b.events();
    b.lights();
    b.goals();
    b.out
}

impl Stage<'_> {
    fn z(&self, d: f32) -> f32 {
        start(self.k) + d
    }
    fn at(&self, d: f32, off: f32) -> Vec3 {
        ground(self.near, self.plan.point(self.z(d), off))
    }
    /// Окно уровня с запасом: предметы соседа видны за воротами.
    fn seen(&self, p: Vec2, r: f32) -> bool {
        (p - self.near.origin).min(self.near.origin + self.near.size() - p).min_element() > r + 4.0
    }
    fn mine(&self, z: f32) -> bool {
        z >= start(self.k) && z < start(self.k + 1)
    }
    /// Доля маршрута в метрах от старта, та же, что `World::progress`.
    fn progress(&self, d: f32) -> f32 {
        let z = self.z(d);
        let i = self.route.partition_point(|p| p.z <= z).clamp(1, self.route.len() - 1);
        let (a, b) = (self.route[i - 1].z, self.route[i].z);
        ((i - 1) as f32 + ((z - a) / (b - a)).clamp(0.0, 1.0)) / (self.route.len() - 1) as f32
    }
    fn lamp(&mut self, pos: Vec3, color: Vec3, intensity: f32, on_at: f32) {
        self.out.data.stage_lamps.push(Lamp { pos, color, intensity, on_at });
    }

    fn rails(&mut self) {
        for spec in &self.plan.rails {
            if self.seen(self.plan.point(spec.z, spec.off), spec.len + 10.0) {
                let (r, c) = rail(spec, &self.plan.l.route, self.near);
                self.out.data.rails.push(r);
                self.out.colliders.extend(c);
            }
        }
        for r in &self.plan.roofs {
            let p = self.plan.point(r.z, r.off);
            if !self.seen(p, SHED.z + 10.0) {
                continue;
            }
            let yaw = self.plan.yaw(r.z);
            let base = self.shed(p, yaw, SHED_SUNK);
            let n = (2.0 * SHED.z).ceil() as usize;
            let points = (0..=n).map(|i| base + rotate(yaw, vec3(0.0, SHED.y, SHED.z * (2.0 * i as f32 / n as f32 - 1.0)))).collect();
            self.out.data.rails.push(Rail { kind: RailKind::Edge, points, width: 0.30 });
        }
    }

    fn put(&mut self, kind: StageProp, pos: Vec3, yaw: f32, scale: f32) {
        self.out.data.stage.push(StageInstance { kind, pos, yaw, scale, lamp_dir: Vec3::Y, lamp: 0.0 });
    }
    /// Навес; коллайдер только до карниза, чтобы по коньку можно было ехать.
    fn shed(&mut self, p: Vec2, yaw: f32, sunk: f32) -> Vec3 {
        let base = ground(self.near, p) - Vec3::Y * sunk;
        self.put(StageProp::SawmillShed, base, yaw, 1.0);
        self.out.colliders.push(Collider::Box { center: base + Vec3::Y * SHED_EAVE * 0.5, half: vec3(SHED.x + 0.15, SHED_EAVE * 0.5, SHED.z - 0.45), yaw });
        self.lamp(base + Vec3::Y * SHED_LAMP, LANTERN, 9.0, ALWAYS);
        base
    }
    /// Проездной цех: две стены с помостами и всё, что над проездом.
    fn hall(&mut self, p: Vec2, yaw: f32) {
        let base = ground(self.near, p);
        self.put(StageProp::SawmillHall, base, yaw, 1.0);
        let side = (HALL.x - HALL_PASS) * 0.5;
        for s in [1.0f32, -1.0] {
            let center = base + rotate(yaw, vec3(s * (HALL_PASS + side), HALL_LINTEL * 0.5, 0.0));
            self.out.colliders.push(Collider::Box { center, half: vec3(side, HALL_LINTEL * 0.5 + 1.0, HALL.z), yaw });
        }
        // Щипцы над воротами с обеих сторон.
        for e in [1.0f32, -1.0] {
            let center = base + rotate(yaw, vec3(0.0, HALL_LINTEL + 1.0, e * (HALL.z - 0.2)));
            self.out.colliders.push(Collider::Box { center, half: vec3(HALL_PASS, 1.0, 0.2), yaw });
        }
        for (s, z) in [(1.0, -1.0), (-1.0, 0.0), (1.0, 1.0)] {
            self.lamp(base + rotate(yaw, HALL_LAMP * vec3(s, 1.0, z)), LANTERN, 11.0, ALWAYS);
        }
    }

    fn items(&mut self) {
        use StageProp::*;
        for i in &self.plan.items {
            let p = self.plan.point(i.z, i.off);
            if !self.seen(p, 10.0) {
                continue;
            }
            let yaw = self.plan.yaw(i.z) + i.turn;
            match i.kind {
                SawmillHall => self.hall(p, yaw),
                SawmillShed => _ = self.shed(p, yaw, 0.3),
                _ => {}
            }
            if matches!(i.kind, SawmillHall | SawmillShed) {
                continue;
            }
            let pos = ground(self.near, p);
            self.put(i.kind, pos, yaw, i.scale);
            let boxed = |half: Vec3, up: f32| Collider::Box { center: pos + Vec3::Y * up, half, yaw };
            match i.kind {
                Gate => {
                    for side in [1.0f32, -1.0] {
                        let q = pos + rotate(yaw, vec3(side * GATE_HALF, 0.0, 0.0));
                        let base = ground(self.near, vec2(q.x, q.z));
                        self.out.colliders.push(Collider::Cylinder { base, radius: GATE_POST, height: 5.0 });
                        self.lamp(pos + rotate(yaw, GATE_LAMP * vec3(side, 1.0, 1.0)), LANTERN, 12.0, ALWAYS);
                    }
                }
                Beacon => {
                    self.out.colliders.push(Collider::Cylinder { base: pos, radius: BEACON_RADIUS, height: BEACON_FIRE });
                    self.lamp(pos + Vec3::Y * BEACON_FIRE, FIRE, 26.0, ALWAYS);
                }
                Den => self.out.colliders.push(Collider::Box { center: pos + rotate(yaw, vec3(0.0, DEN.y, DEN_BACK)), half: DEN, yaw }),
                IceBlock => self.out.colliders.push(boxed(ICE * i.scale, ICE.y * i.scale)),
                LogStack => self.out.colliders.push(boxed(STACK, STACK.y)),
                Snowgun => self.out.colliders.push(Collider::Cylinder { base: pos, radius: SNOWGUN_RADIUS, height: 2.0 }),
                Groomer => self.out.colliders.push(boxed(GROOMER, GROOMER.y)),
                Sleigh => self.out.colliders.push(boxed(SLEIGH, SLEIGH.y)),
                _ => {}
            }
        }
    }

    fn bridge(&mut self) {
        let (z, off) = self.plan.bridge;
        let p = self.plan.point(z, off);
        if !self.seen(p, 40.0) {
            return;
        }
        let yaw = self.plan.yaw(z);
        let mut mid = ground(self.near, p) + Vec3::Y * 0.05;
        (mid.x, mid.z) = { let q = rotate(yaw, vec3(0.0, 0.0, ROPE_HALF)); (mid.x + q.x, mid.z + q.z) };
        self.put(StageProp::RopeBridge, mid, yaw, 1.0);
        let n = 16;
        let points = (0..=n)
            .map(|i| {
                let t = 2.0 * i as f32 / n as f32 - 1.0;
                mid + rotate(yaw, vec3(0.0, -ROPE_SAG * (1.0 - t * t), ROPE_HALF * t))
            })
            .collect();
        self.out.data.rails.push(Rail { kind: RailKind::Edge, points, width: ROPE_WIDTH });
        for end in [1.0f32, -1.0] {
            for side in [1.0f32, -1.0] {
                let q = mid + rotate(yaw, ROPE_POST * vec3(side, 0.0, end));
                self.out.colliders.push(Collider::Cylinder { base: ground(self.near, vec2(q.x, q.z)), radius: 0.14, height: ROPE_POST.y });
            }
        }
    }

    fn trees(&mut self) {
        for (i, f) in self.plan.fallers.iter().enumerate() {
            if !self.mine(f.z) {
                continue;
            }
            let p = self.plan.point(f.z, f.off * f.side);
            let mut r = Rng(hu(0x7ee5 + i as u32));
            let t = self.s.tree(ground(self.near, p), f.tall, &mut r);
            self.out.data.loose_trees.push(t);
        }
    }

    fn checkpoints(&mut self) {
        let list: &[(f32, f32)] = match self.k {
            0 => &[(430.0, 0.0), (770.0, 0.0), (1200.0, 0.0), (1530.0, 0.0)],
            1 => &[(215.0, 0.0), (530.0, 0.0), (860.0, 0.0), (1175.0, 0.0), (1530.0, 0.0)],
            2 => &[(240.0, 0.0), (570.0, 0.0), (1080.0, 0.0), (1505.0, 0.0)],
            3 => &[(250.0, 0.0), (640.0, 0.0), (1110.0, 0.0), (1500.0, 0.0)],
            _ => &[(120.0, 0.0), (420.0, 0.0), (800.0, 0.0), (1240.0, 0.0), (1522.0, 0.0)],
        };
        for &(d, off) in list {
            let pos = self.at(d, off);
            let yaw = self.plan.yaw(self.z(d));
            self.out.data.checkpoints.push(Checkpoint { pos, yaw, progress: self.progress(d) });
            // Костёр сбоку, у самого края просеки.
            let side = if d as i32 % 2 == 0 { 1.0 } else { -1.0 };
            let q = self.plan.half(self.z(d), side).min(11.0) - 0.8;
            let fire = self.at(d + 2.0, side * q);
            self.put(StageProp::Beacon, fire, yaw, 1.0);
            self.out.colliders.push(Collider::Cylinder { base: fire, radius: BEACON_RADIUS, height: BEACON_FIRE });
            self.lamp(fire + Vec3::Y * BEACON_FIRE, FIRE, 26.0, ALWAYS);
        }
    }

    fn events(&mut self) {
        use EventKind::*;
        let mut v: Vec<(f32, EventKind)> = vec![];
        match self.k {
            0 => v.extend([
                (25.0, Hint("Наклоняйся влево и вправо, доска сама пойдёт в дугу")),
                (235.0, Hint("Зажми прыжок перед кромкой и отпусти на самом краю")),
                (560.0, Hint("В воздухе держи грэб: чем дольше, тем красивее")),
                (1130.0, Hint("Впереди карниз. Держись прямо, внизу мягко")),
                (1530.0, Hint("Главный трамплин. Отпусти прыжок и сразу жми назад: это сальто")),
            ]),
            1 => {
                let den = self.plan.items.iter().find(|i| i.kind == StageProp::Den).map(|i| (self.plan.point(i.z, i.off), self.plan.yaw(i.z) + i.turn));
                let (p, yaw) = den.expect("берлога в плане");
                let mouth = rotate(yaw, vec3(0.0, 0.0, DEN_BACK - DEN.z - 1.6));
                let from = ground(self.near, p + vec2(mouth.x, mouth.z));
                v.extend([
                    (40.0, Hint("Просека узкая. Чем раньше начнёшь дугу, тем легче")),
                    (315.0, BearStart { from, gap: 24.0 }),
                    (330.0, Hint("Медведь! Не тормози, он не любит быстрых")),
                    (365.0, Hint("Сосны падают. Уходи туда, где просвет")),
                    (800.0, Hint("По бревну можно проскользить: заезжай с сугроба")),
                    (1700.0, BearStop),
                    (1760.0, Hint("Отстал. Можно выдохнуть")),
                ]);
                for (i, f) in self.plan.fallers.iter().enumerate() {
                    let across = self.plan.point(f.z, 0.0) - self.plan.point(f.z, f.off * f.side);
                    let down = vec2(-across.y, across.x) * -f.side;
                    let dir = (across.normalize() + down.normalize() * f.lead).normalize();
                    // Дерево ложится примерно за две с половиной секунды.
                    v.push((f.z - start(1) - 48.0, TreeFall { tree: i as u16, dir }));
                }
            }
            2 => v.extend([
                (60.0, Hint("Тихо. Слишком тихо")),
                (240.0, AvalancheStart { gap: 95.0 }),
                (250.0, Hint("Лавина! Вниз, и не оглядывайся")),
                (375.0, Hint("Трещина впереди: прыгай с края")),
                (520.0, Hint("Левее скалы круче и быстрее")),
                (1790.0, AvalancheStop),
                (1830.0, Hint("Гребень. Здесь она не достанет")),
            ]),
            3 => {
                let roll = |d: f32, off: f32, count: u8| {
                    let from = self.at(d, off);
                    let aim = self.at(d + 14.0, -0.6 * off);
                    LogRoll { from, dir: vec2(aim.x - from.x, aim.z - from.z).normalize(), count }
                };
                let (a, b) = (roll(1110.0, 15.5, 6), roll(1470.0, 14.0, 9));
                v.extend([
                    (45.0, Hint("Лесопилка. Заезжай на перила с сугроба и держи баланс")),
                    (260.0, Hint("С перил на перила: прыгай у самого конца")),
                    (735.0, Hint("Сугроб слева ведёт прямо на конёк крыши")),
                    (822.0, Hint("Ворота цеха открыты, внутри бокс")),
                    (1045.0, a),
                    (1280.0, Hint("Слева верёвочный мост. Справа спокойнее")),
                    (1402.0, b),
                    (1410.0, Hint("Брёвна! Держись правее")),
                ]);
            }
            _ => {
                let mut cross = |i: usize, prop: StageProp, a: (f32, f32), b: (f32, f32), lead: f32| {
                    let (d, speed) = CROSSINGS[i];
                    v.push((d - lead, Crossing { prop, from: self.at(d + a.0, a.1), to: self.at(d + b.0, b.1), speed }));
                };
                cross(0, StageProp::Groomer, (0.0, 27.0), (4.0, -34.0), 105.0);
                cross(1, StageProp::Sleigh, (0.0, -30.0), (6.0, 34.0), 90.0);
                // Этот ратрак едет вдоль улицы: его обгоняют.
                cross(2, StageProp::Groomer, (0.0, -4.5), (62.0, -5.5), 70.0);
                v.extend([
                    (30.0, Hint("Огни деревни. Последний спуск на сегодня")),
                    (285.0, Hint("Перила вдоль улицы ждут")),
                    (1900.0, Fireworks { at: self.at(2052.0, 4.0) }),
                ]);
            }
        }
        let mut events: Vec<Event> = v.into_iter().map(|(d, kind)| Event { at: self.progress(d), kind }).collect();
        events.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.out.data.events = events;
    }

    fn lights(&mut self) {
        let mut v: Vec<Vec3> = vec![];
        // Над трамплинами огоньки лежат на дуге полёта при 16 м/с, на высоте груди.
        for b in self.plan.bumps.iter().filter(|b| b.half > 3.0 && self.mine(b.z)) {
            let (delta, far) = match b.shape {
                Shape::Kick { run, .. } if b.h > 0.9 => (1.75 * b.h / run, 5.0 + 2.6 * b.h),
                Shape::Drop { .. } if self.k != 2 => (0.0, 9.0),
                _ => continue,
            };
            let lip = ground(self.near, self.plan.point(b.z, b.off));
            let fall = self.plan.fall(b.z - 6.0) - delta;
            let count = if self.k == 0 { 2 } else { 1 };
            for i in 0..count {
                let t = far * (0.8 + 1.0 * i as f32);
                let p = self.plan.point(b.z + t, b.off);
                let y = lip.y - fall * t - 9.81 * t * t / (2.0 * 16.0 * 16.0) + 1.25;
                v.push(vec3(p.x, y.max(ground(self.near, p).y + 1.2), p.y));
            }
        }
        let on_rails: usize = match self.k {
            3 | 4 => 1,
            _ => 9,
        };
        for (i, r) in self.out.data.rails.iter().enumerate() {
            let mid = r.points[r.points.len() / 2];
            let roof = r.kind == RailKind::Edge;
            if self.mine(mid.z) && (self.k == 0 || self.k == 1 || roof || i % 2 == on_rails) {
                v.push(mid + Vec3::Y * 0.95);
            }
        }
        // Смелые линии: боковые петли, теснины, крутая сторона скал.
        let extra: &[(f32, f32)] = match self.k {
            1 => &[(298.0, 8.0), (1000.0, -6.0)],
            2 => &[(335.0, 5.5), (605.0, 27.0), (640.0, 27.5), (850.0, -5.5), (1105.0, -28.0), (1145.0, -28.5), (1345.0, 5.5), (740.0, 6.0), (1226.0, -6.0), (1567.0, 6.0), (445.0, 8.0), (945.0, -8.0), (1447.0, 8.0)],
            3 => &[(868.0, 12.6), (1500.0, -21.0)],
            4 => &[(560.0, -8.0), (1960.0, 0.0)],
            _ => &[],
        };
        for &(d, off) in extra {
            v.push(self.at(d, off) + Vec3::Y * 1.1);
        }
        if self.k == 1 {
            for t in &self.plan.l.trails {
                for f in [0.32, 0.5, 0.68] {
                    let z = mix(t.x.z0, t.x.z1(), f);
                    v.push(ground(self.near, vec2(t.x.at(z), z)) + Vec3::Y * 1.1);
                }
            }
        }
        v.sort_by(|a, b| a.z.total_cmp(&b.z));
        self.out.data.lights = v;
    }

    fn goals(&mut self) {
        use Goal::*;
        self.out.data.goals = match self.k {
            0 => vec![Lights(12), Flips(1), Air(9.0)],
            1 => vec![Lights(10), Clean, Lead(9.0)],
            2 => vec![Lights(9), Air(9.0), Lead(30.0)],
            3 => vec![Lights(10), Grind(120.0), Clean],
            _ => vec![Lights(10), Grind(90.0), Time(150.0)],
        };
    }
}
