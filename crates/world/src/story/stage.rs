//! The contents of a level: rails, props, events, checkpoints, lights, goals. Everything is derived
//! from the plan and the finished height grid, so it is not kept in the cache.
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

pub(crate) const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.12);
pub(crate) const LANTERN: Vec3 = Vec3::new(1.0, 0.50, 0.17);
/// These lamps are always on: slightly below zero, so that a lamp is at full strength even at the
/// start of the day.
pub(crate) const ALWAYS: f32 = -0.1;

pub struct Built {
    pub data: LevelData,
    pub colliders: Vec<Collider>,
}

pub(crate) fn ground(near: &Grid<f32>, p: Vec2) -> Vec3 {
    vec3(p.x, near.bspline(p).0, p.y)
}

/// A rail along the course: its top follows the smoothed snow at a given height, so there are never steps or dips.
pub(crate) fn rail(spec: &RailSpec, axis: &Trail, near: &Grid<f32>) -> (Rail, Vec<Collider>) {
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
    // The first points are above the cut of the ramp: their snow is extrapolated from the clean
    // stretch.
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
    // The posts are lower than the top: the board passes over them, but riding through a rail is
    // not allowed.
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

/// The rails of Free Ride: three logs in the forest and two pipes by the village. The terrain is untouched,
/// you hop on at speed.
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
    let k = number(id).expect("a story level");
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
    fn id(&self) -> LevelId {
        self.out.data.id
    }
    fn z(&self, d: f32) -> f32 {
        start(self.k) + d
    }
    fn at(&self, d: f32, off: f32) -> Vec3 {
        ground(self.near, self.plan.point(self.z(d), off))
    }
    /// The level's window with a margin: the neighbour's props are visible beyond the gate.
    fn seen(&self, p: Vec2, r: f32) -> bool {
        (p - self.near.origin).min(self.near.origin + self.near.size() - p).min_element() > r + 4.0
    }
    fn mine(&self, z: f32) -> bool {
        z >= start(self.k) && z < start(self.k + 1)
    }
    /// The share of the route for metres from the start, the same as `World::progress`.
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
    /// A shed; its collider reaches only to the eaves, so that the ridge can be ridden.
    fn shed(&mut self, p: Vec2, yaw: f32, sunk: f32) -> Vec3 {
        let base = ground(self.near, p) - Vec3::Y * sunk;
        self.put(StageProp::SawmillShed, base, yaw, 1.0);
        self.out.colliders.push(Collider::Box { center: base + Vec3::Y * SHED_EAVE * 0.5, half: vec3(SHED.x + 0.15, SHED_EAVE * 0.5, SHED.z - 0.45), yaw });
        self.lamp(base + Vec3::Y * SHED_LAMP, LANTERN, 9.0, ALWAYS);
        base
    }
    /// A hall to ride through: two walls with platforms and everything above the passage.
    fn hall(&mut self, p: Vec2, yaw: f32) {
        let base = ground(self.near, p);
        self.put(StageProp::SawmillHall, base, yaw, 1.0);
        let side = (HALL.x - HALL_PASS) * 0.5;
        for s in [1.0f32, -1.0] {
            let center = base + rotate(yaw, vec3(s * (HALL_PASS + side), HALL_LINTEL * 0.5, 0.0));
            self.out.colliders.push(Collider::Box { center, half: vec3(side, HALL_LINTEL * 0.5 + 1.0, HALL.z), yaw });
        }
        // Gables above the gates at both ends.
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
        let list: &[(f32, f32)] = match self.id() {
            LevelId::Summit => &[(430.0, 0.0), (770.0, 0.0), (1200.0, 0.0), (1530.0, 0.0)],
            LevelId::BearForest => &[(215.0, 0.0), (530.0, 0.0), (860.0, 0.0), (1175.0, 0.0), (1530.0, 0.0)],
            LevelId::Avalanche => &[(240.0, 0.0), (570.0, 0.0), (1080.0, 0.0), (1505.0, 0.0)],
            LevelId::Sawmill => &[(250.0, 0.0), (640.0, 0.0), (1110.0, 0.0), (1500.0, 0.0)],
            LevelId::Village => &[(120.0, 0.0), (420.0, 0.0), (800.0, 0.0), (1240.0, 0.0), (1522.0, 0.0)],
            _ => &[],
        };
        for &(d, off) in list {
            let pos = self.at(d, off);
            let yaw = self.plan.yaw(self.z(d));
            self.out.data.checkpoints.push(Checkpoint { pos, yaw, progress: self.progress(d) });
            // The fire is at the side, right by the edge of the clearing.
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
        match self.id() {
            LevelId::BearForest => {
                let den = self.plan.items.iter().find(|i| i.kind == StageProp::Den).map(|i| (self.plan.point(i.z, i.off), self.plan.yaw(i.z) + i.turn));
                let (p, yaw) = den.expect("a den in the plan");
                let mouth = rotate(yaw, vec3(0.0, 0.0, DEN_BACK - DEN.z - 1.6));
                let from = ground(self.near, p + vec2(mouth.x, mouth.z));
                v.extend([
                    (315.0, BearStart { from, gap: 24.0 }),
                    (1700.0, BearStop),
                ]);
                for (i, f) in self.plan.fallers.iter().enumerate() {
                    let across = self.plan.point(f.z, 0.0) - self.plan.point(f.z, f.off * f.side);
                    let down = vec2(-across.y, across.x) * -f.side;
                    let dir = (across.normalize() + down.normalize() * f.lead).normalize();
                    // A tree comes down in about two and a half seconds.
                    v.push((f.z - start(1) - 48.0, TreeFall { tree: i as u16, dir }));
                }
            }
            LevelId::Avalanche => v.extend([
                (240.0, AvalancheStart { gap: 95.0 }),
                (1790.0, AvalancheStop),
            ]),
            LevelId::Sawmill => {
                let roll = |d: f32, off: f32, count: u8| {
                    let from = self.at(d, off);
                    let aim = self.at(d + 14.0, -0.6 * off);
                    LogRoll { from, dir: vec2(aim.x - from.x, aim.z - from.z).normalize(), count }
                };
                let (a, b) = (roll(1110.0, 15.5, 6), roll(1470.0, 14.0, 9));
                v.extend([
                    (1045.0, a),
                    (1402.0, b),
                ]);
            }
            LevelId::Village => {
                let mut cross = |i: usize, prop: StageProp, a: (f32, f32), b: (f32, f32), lead: f32| {
                    let (d, speed) = CROSSINGS[i];
                    v.push((d - lead, Crossing { prop, from: self.at(d + a.0, a.1), to: self.at(d + b.0, b.1), speed }));
                };
                cross(0, StageProp::Groomer, (0.0, 27.0), (4.0, -34.0), 105.0);
                cross(1, StageProp::Sleigh, (0.0, -30.0), (6.0, 34.0), 90.0);
                // This snowcat drives along the street: you overtake it.
                cross(2, StageProp::Groomer, (0.0, -4.5), (62.0, -5.5), 70.0);
                v.extend([
                    (1900.0, Fireworks { at: self.at(2052.0, 4.0) }),
                ]);
            }
            _ => {}
        }
        v.extend(super::words::hints(self.id()).iter().map(|(d, text)| (*d, Hint(*text))));
        let mut events: Vec<Event> = v.into_iter().map(|(d, kind)| Event { at: self.progress(d), kind }).collect();
        events.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.out.data.events = events;
    }

    fn lights(&mut self) {
        let mut v: Vec<Vec3> = vec![];
        // Above jumps the lights lie on the flight arc at 16 m/s, at chest height.
        for b in self.plan.bumps.iter().filter(|b| b.half > 3.0 && self.mine(b.z)) {
            let (delta, far) = match b.shape {
                Shape::Kick { run, .. } if b.h > 0.9 => (1.75 * b.h / run, 5.0 + 2.6 * b.h),
                Shape::Drop { .. } if self.id() != LevelId::Avalanche => (0.0, 9.0),
                _ => continue,
            };
            let lip = ground(self.near, self.plan.point(b.z, b.off));
            let fall = self.plan.fall(b.z - 6.0) - delta;
            let count = if self.id() == LevelId::Summit { 2 } else { 1 };
            for i in 0..count {
                let t = far * (0.8 + 1.0 * i as f32);
                let p = self.plan.point(b.z + t, b.off);
                let y = lip.y - fall * t - 9.81 * t * t / (2.0 * 16.0 * 16.0) + 1.25;
                v.push(vec3(p.x, y.max(ground(self.near, p).y + 1.2), p.y));
            }
        }
        let on_rails: usize = match self.id() {
            LevelId::Sawmill | LevelId::Village => 1,
            _ => 9,
        };
        for (i, r) in self.out.data.rails.iter().enumerate() {
            let mid = r.points[r.points.len() / 2];
            let roof = r.kind == RailKind::Edge;
            if self.mine(mid.z) && (matches!(self.id(), LevelId::Summit | LevelId::BearForest) || roof || i % 2 == on_rails) {
                v.push(mid + Vec3::Y * 0.95);
            }
        }
        // Daring lines: side loops, narrows, the steep side of the rocks.
        let extra: &[(f32, f32)] = match self.id() {
            LevelId::BearForest => &[(298.0, 8.0), (1000.0, -6.0)],
            LevelId::Avalanche => &[(335.0, 5.5), (605.0, 27.0), (640.0, 27.5), (850.0, -5.5), (1105.0, -28.0), (1145.0, -28.5), (1345.0, 5.5), (740.0, 6.0), (1226.0, -6.0), (1567.0, 6.0), (445.0, 8.0), (945.0, -8.0), (1447.0, 8.0)],
            LevelId::Sawmill => &[(868.0, 12.6), (1500.0, -21.0)],
            LevelId::Village => &[(560.0, -8.0), (1960.0, 0.0)],
            _ => &[],
        };
        for &(d, off) in extra {
            v.push(self.at(d, off) + Vec3::Y * 1.1);
        }
        if self.id() == LevelId::BearForest {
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
        self.out.data.goals = self.id().info().goals.to_vec();
    }
}
