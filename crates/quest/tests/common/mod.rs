//! Synthetic levels: the terrain is a formula, without the world generator.
#![allow(dead_code)]
use core3d::frame::{BoardContact, Camera, FrameState};
use core3d::glam::{Mat4, Vec2, Vec3};
use core3d::grid::Grid;
use core3d::level::*;
use core3d::rig::RiderPose;
use core3d::scene::*;

pub fn world(len: f32, line: impl Fn(f32) -> f32, h: impl Fn(f32, f32) -> f32) -> World {
    let (w, d) = (301usize, len as usize + 121);
    let origin = Vec2::new(-150.0, -60.0);
    let mut near = Grid::filled(origin, 1.0, w, d, 0.0f32);
    for j in 0..d {
        for i in 0..w {
            let p = near.node(i, j);
            near.data[j * w + i] = h(p.x, p.y);
        }
    }
    let one = Grid::filled(origin, 100.0, 2, 2, 0.0f32);
    let route = (0..=(len / 8.0) as usize).map(|i| i as f32 * 8.0).map(|z| Vec3::new(line(z), near.bspline(Vec2::new(line(z), z)).0, z)).collect::<Vec<_>>();
    World {
        surface: Grid::filled(origin, 1.0, w, d, Surface { groomed: 60, powder: 60, rock: 0, sky: 255 }),
        far: one.clone(),
        sun_horizon: one.clone(),
        far_sun_horizon: one.clone(),
        lamp_map: one,
        trees: vec![],
        props: vec![],
        lamps: vec![],
        garlands: vec![],
        cables: vec![],
        smoke: vec![],
        colliders: vec![],
        landmarks: vec![],
        spawn: route[0],
        spawn_yaw: 0.0,
        finish: *route.last().unwrap(),
        route,
        near,
    }
}
pub fn bumps(x: f32, z: f32) -> f32 {
    -z * 0.27 + 0.5 * (z * 0.19 + (x * 0.05).sin()).sin() + 0.7 * (x * 0.10).sin() * (z * 0.045).cos()
}
pub fn winding(z: f32) -> f32 {
    16.0 * (z / 55.0).sin() + 9.0 * (z / 23.0).sin()
}
pub fn on(w: &World, x: f32, z: f32) -> Vec3 {
    Vec3::new(x, w.height(x, z), z)
}
pub fn trunk(w: &mut World, x: f32, z: f32) {
    let base = on(w, x, z);
    w.colliders.push(Collider::Cylinder { base, radius: 0.3, height: 8.0 });
}
pub fn log(w: &mut World, x: f32, z: f32, yaw: f32) {
    let c = on(w, x, z) + Vec3::Y * 0.24;
    w.colliders.push(Collider::Box { center: c, half: Vec3::new(2.5, 0.24, 0.24), yaw });
}
pub fn pine(w: &World, x: f32, z: f32, height: f32) -> TreeInstance {
    TreeInstance { pos: on(w, x, z), yaw: x * 1.3, height, variant: 0, snow: 0.7, lamp_dir: Vec3::Y, lamp: 0.0 }
}
/// A forest level of 900 m: a winding course, trees on both sides, a bear, pines, logs, a snowcat, lights.
pub fn forest() -> Level {
    let len = 900.0;
    let mut w = world(len, winding, bumps);
    let mut rng = core3d::noise::Rng(7);
    for i in 0..900 {
        let z = i as f32 + 10.0;
        for side in [-1.0, 1.0] {
            let x = winding(z) + side * rng.range(9.0, 60.0);
            trunk(&mut w, x, z);
        }
    }
    let at = |z: f32| z / len;
    let mut data = LevelData { id: LevelId::BearForest, ..Default::default() };
    for (k, z) in [330.0f32, 420.0, 510.0, 600.0].into_iter().enumerate() {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        data.loose_trees.push(pine(&w, winding(z) + side * 9.0, z, 13.0 + k as f32));
        data.events.push(Event { at: at(z - 75.0), kind: EventKind::TreeFall { tree: k as u16, dir: Vec2::new(-side, 0.1) } });
    }
    for z in [250.0, 460.0, 560.0] {
        log(&mut w, winding(z), z, 0.1);
    }
    let den = on(&w, winding(120.0) + 9.0, 120.0);
    data.events.push(Event { at: at(20.0), kind: EventKind::Hint(core3d::lang::same("Keep moving").into()) });
    data.events.push(Event { at: at(95.0), kind: EventKind::BearStart { from: den, gap: 14.0 } });
    data.events.push(Event { at: at(740.0), kind: EventKind::BearStop });
    data.events.push(Event { at: at(760.0), kind: EventKind::LogRoll { from: on(&w, winding(800.0) - 14.0, 790.0), dir: Vec2::new(0.6, 1.0), count: 9 } });
    let (a, b) = (on(&w, winding(860.0) - 20.0, 860.0), on(&w, winding(860.0) + 20.0, 862.0));
    data.events.push(Event { at: at(790.0), kind: EventKind::Crossing { prop: StageProp::Groomer, from: a, to: b, speed: 3.0 } });
    data.events.sort_by(|a, b| a.at.total_cmp(&b.at));
    for z in [60.0f32, 300.0, 650.0] {
        data.checkpoints.push(Checkpoint { pos: on(&w, winding(z), z), yaw: 0.0, progress: at(z) });
    }
    data.lights = (0..20).map(|i| on(&w, winding(40.0 * i as f32 + 30.0), 40.0 * i as f32 + 30.0) + Vec3::Y).collect();
    data.goals = vec![Goal::Lights(12), Goal::Clean, Goal::Flips(2), Goal::Lead(4.0), Goal::Time(90.0)];
    Level { world: w, data }
}
/// A wide couloir with an avalanche.
pub fn gully() -> Level {
    let len = 900.0;
    let w = world(len, winding, |x, z| bumps(x, z) + (x - winding(z)).powi(2) * 0.006);
    let mut data = LevelData { id: LevelId::Avalanche, ..Default::default() };
    data.events = vec![
        Event { at: 0.08, kind: EventKind::AvalancheStart { gap: 70.0 } },
        Event { at: 0.85, kind: EventKind::AvalancheStop },
    ];
    data.checkpoints = [0.05f32, 0.4].map(|p| Checkpoint { pos: on(&w, winding(p * len), p * len), yaw: 0.0, progress: p }).to_vec();
    data.goals = vec![Goal::Lead(12.0), Goal::Air(2.0), Goal::Grind(20.0)];
    Level { world: w, data }
}

/// A frame of a rider who follows the route exactly at `s` metres along Z.
pub fn frame(w: &World, p: Vec3, v: Vec3, dt: f32, cut: bool) -> FrameState {
    let root = Mat4::from_translation(p);
    FrameState {
        time: 0.0,
        dt,
        tod: 0.3,
        camera: Camera { eye: p - Vec3::Z * 5.0 + Vec3::Y * 2.0, dir: Vec3::Z, up: Vec3::Y, fov_y: 0.9, cut },
        pose: RiderPose::bind(root),
        velocity: v,
        contact: BoardContact { grounded: p.y - w.height(p.x, p.z) < 0.2, speed: v.length(), ..Default::default() },
        tumbling: false,
        wind: Vec3::ZERO,
        storm: 0.0,
    }
}

/// A dummy rider: follows the route at `speed(t)` and weaves slightly.
pub struct Doll {
    pub s: f32,
    pub t: f32,
    pub pos: Vec3,
    pub vel: Vec3,
    cut: bool,
}
impl Doll {
    pub fn new(l: &Level, s: f32) -> Self {
        let mut d = Self { s, t: 0.0, pos: Vec3::ZERO, vel: Vec3::ZERO, cut: true };
        d.pos = d.at(l);
        d
    }
    fn at(&self, l: &Level) -> Vec3 {
        on(&l.world, winding(self.s) + 1.5 * (self.s * 0.11).sin(), self.s)
    }
    pub fn progress(&self, l: &Level) -> f32 {
        self.s / l.world.finish.z
    }
    /// Rides one frame. `speed` is the speed along Z, so the real one is slightly higher.
    pub fn ride(&mut self, l: &Level, speed: f32, dt: f32) {
        self.t += dt;
        self.s = (self.s + speed * dt).min(l.world.finish.z);
        let p = self.at(l);
        self.vel = if dt > 0.0 { (p - self.pos) / dt } else { Vec3::ZERO };
        self.pos = p;
    }
    pub fn jump_to(&mut self, l: &Level, progress: f32) {
        self.s = progress * l.world.finish.z;
        self.pos = self.at(l);
        self.vel = Vec3::ZERO;
        self.cut = true;
    }
    pub fn frame(&mut self, l: &Level, dt: f32) -> FrameState {
        frame(&l.world, self.pos, self.vel, dt, std::mem::take(&mut self.cut))
    }
}
