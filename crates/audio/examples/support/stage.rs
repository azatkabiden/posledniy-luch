//! A scene for checks: a small world and a rider who follows a scenario. Shared by the tests and the
//! example.
#![allow(dead_code)]
use core3d::actors::*;
use core3d::frame::{BoardContact, Camera, FrameState};
use core3d::glam::{Mat4, Quat, Vec2, Vec3};
use core3d::grid::Grid;
use core3d::level::*;
use core3d::rig::{Bone, RiderPose};
use core3d::scene::*;

pub fn slope(z: f32) -> f32 {
    -0.25 * z
}
pub fn world() -> World {
    let mut near = Grid::filled(Vec2::new(-200.0, -40.0), 8.0, 51, 470, 0.0f32);
    for j in 0..near.h {
        for i in 0..near.w {
            near.data[j * near.w + i] = slope(near.node(i, j).y);
        }
    }
    let mut seed = 7u32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    let at = |x: f32, z: f32| Vec3::new(x, slope(z), z);
    let mut trees = vec![];
    while trees.len() < 9000 {
        let (x, z) = (rnd() * 360.0 - 180.0, 1100.0 + rnd() * 1450.0);
        if x.abs() > 5.0 + 5.0 * (z * 0.01).sin() {
            trees.push(TreeInstance { pos: at(x, z), yaw: 0.0, height: 11.0, variant: 0, snow: 0.8, lamp_dir: Vec3::Y, lamp: 0.0 });
        }
    }
    let mut props = vec![];
    let mut put = |kind, x: f32, z: f32| props.push(PropInstance { kind, pos: at(x, z), yaw: 0.0, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 });
    for i in 0..22 {
        let z = 2620.0 + 42.0 * i as f32;
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        put(PropKind::CabinSmall, s * 24.0, z);
        put(PropKind::LampPost, -s * 9.0, z);
        if i % 2 == 0 {
            put(PropKind::LiftPylon, 40.0, z);
        }
    }
    put(PropKind::Chapel, -60.0, 3380.0);
    put(PropKind::FirePit, 3.0, 3560.0);
    put(PropKind::Bridge, 0.0, 1900.0);
    let colliders = trees.iter().map(|t| Collider::Cylinder { base: t.pos, radius: 0.3, height: 8.0 }).collect();
    let mut surface = Grid::filled(Vec2::new(-200.0, -40.0), 8.0, 51, 470, Surface { groomed: 0, powder: 160, rock: 0, sky: 255 });
    for j in 0..surface.h {
        for i in 0..surface.w {
            if surface.node(i, j).y > 2500.0 {
                surface.data[j * surface.w + i] = Surface { groomed: 240, powder: 10, rock: 0, sky: 255 };
            }
        }
    }
    let flat = || Grid::filled(Vec2::ZERO, 1.0, 2, 2, 0.0f32);
    World {
        near, surface, far: flat(), sun_horizon: flat(), far_sun_horizon: flat(), lamp_map: flat(), trees, props, lamps: vec![], garlands: vec![], cables: vec![],
        smoke: vec![], colliders, route: (0..460).map(|i| at(0.0, 8.0 * i as f32)).collect(), landmarks: vec![], spawn: Vec3::ZERO, spawn_yaw: 0.0, finish: at(0.0, 3560.0),
    }
}

/// Time of day by distance covered, as in `docs/DESIGN.md`.
pub fn tod(z: f32) -> f32 {
    let k = |a: f32, b: f32, x: f32, y: f32| x + (y - x) * ((z - a) / (b - a)).clamp(0.0, 1.0);
    if z < 1100.0 {
        k(0.0, 1100.0, 0.0, 0.25)
    } else if z < 2500.0 {
        k(1100.0, 2500.0, 0.25, 0.65)
    } else {
        k(2500.0, 3600.0, 0.65, 1.0)
    }
}

/// What the rider is doing at this instant.
#[derive(Clone, Copy)]
pub struct Moment {
    pub speed: f32,
    pub edge: f32,
    pub skid: f32,
    pub load: f32,
    pub depth: f32,
    pub groomed: f32,
    pub powder: f32,
    pub ice: f32,
    /// Height above the snow; above zero means in the air.
    pub air: f32,
    pub lift: f32,
    pub impact: f32,
    pub crash: f32,
    pub tumbling: bool,
}
impl Default for Moment {
    fn default() -> Self {
        Self { speed: 12.0, edge: 0.0, skid: 0.0, load: 1.0, depth: 0.12, groomed: 0.0, powder: 0.65, ice: 0.0, air: 0.0, lift: 0.0, impact: 0.0, crash: 0.0, tumbling: false }
    }
}

pub fn frame(m: &Moment, t: f32, dt: f32, x: f32, z: f32, tod: f32) -> FrameState {
    let pos = Vec3::new(x, slope(z) + m.air, z);
    let yaw = -m.edge * 0.5;
    let fwd = Vec3::new(yaw.sin(), -0.24, yaw.cos()).normalize();
    let velocity = fwd * m.speed + Vec3::Y * m.lift;
    let root = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(m.edge * 0.6), pos);
    let mut pose = RiderPose::bind(root);
    let shake = Vec3::new((t * 3.1).sin(), (t * 4.3).sin(), (t * 2.3).cos()) * if m.tumbling { 0.35 } else { 0.05 + 0.10 * m.edge.abs() };
    for b in [Bone::HandF, Bone::HandB, Bone::Lantern] {
        pose.bones[b as usize].w_axis += shake.extend(0.0);
    }
    let dir = Vec3::new(yaw.sin() * 0.6, -0.27, 1.0).normalize();
    let up = Quat::from_axis_angle(dir, m.edge * 0.22) * Vec3::Y;
    FrameState {
        time: t,
        dt,
        tod,
        camera: Camera { eye: pos - fwd * 4.6 + Vec3::Y * 2.0, dir, up, fov_y: 1.0, cut: false },
        pose,
        velocity,
        contact: BoardContact {
            grounded: m.air <= 0.0, tail: pos - fwd * 0.6, nose: pos + fwd * 0.6, edge: m.edge, skid: m.skid, speed: m.speed, depth: m.depth, load: m.load, impact: m.impact, crash: m.crash,
            groomed: m.groomed, powder: m.powder, ice: m.ice,
        },
        tumbling: m.tumbling,
        wind: Vec3::new(1.5, 0.0, -1.0),
        storm: 0.0,
    }
}

/// A 60 s run: run-up, arcs in powder, a jump, forest, a fall, corduroy.
pub fn descent(t: f32) -> Moment {
    let turn = (t * 1.05).sin();
    let mut m = Moment { speed: 12.0 * (t / 5.0).min(1.0) + 2.5 * (t * 0.19).sin(), ..Default::default() };
    m.edge = 0.75 * turn * (t / 4.0).min(1.0);
    m.load = 1.0 + 0.7 * turn * turn;
    m.skid = if (10.0..20.0).contains(&t) { 5.0 * turn.powi(3) } else { 0.6 * turn };
    m.depth = 0.10 + 0.08 * turn.abs();
    if t > 38.0 {
        (m.groomed, m.powder, m.depth) = (0.95, 0.05, 0.015);
    }
    if t > 47.0 {
        m.skid = 3.5 * turn;
    }
    if (24.0..25.4).contains(&t) {
        let k = t - 24.0;
        (m.air, m.lift, m.edge, m.skid, m.load) = ((5.0 * k - 3.57 * k * k).max(0.01), 5.0 - 7.1 * k, 0.1, 0.0, 0.0);
    }
    if (25.4..25.41).contains(&t) {
        m.impact = 6.0;
    }
    if (31.0..34.0).contains(&t) {
        m.tumbling = true;
        m.speed *= (1.0 - (t - 31.0) / 2.6).max(0.0);
        (m.edge, m.skid) = (0.0, 1.0);
    }
    if (34.0..38.0).contains(&t) {
        m.speed *= (t - 34.0) / 4.0;
    }
    m
}

/// Nobody on the scene.
pub fn nobody() -> Actors {
    Actors::default()
}
fn bump(a: f32, b: f32, t: f32) -> bool {
    (a..b).contains(&t)
}
/// A bear galloping `gap` metres behind; `roar` in this frame.
pub fn bear(t: f32, dt: f32, x: f32, z: f32, gap: f32, threat: f32, speed: f32, roar: bool) -> Bear {
    let pos = Vec3::new(x + 1.6 * (t * 0.7).sin(), slope(z - gap), z - gap);
    let turn = |s: f32| (s * (1.4 + 0.075 * speed)).rem_euclid(1.0);
    let mut steps = 0;
    for (paw, at) in [0.10, 0.22, 0.55, 0.66].into_iter().enumerate() {
        if turn(t - dt) < at && turn(t) >= at {
            steps |= 1 << paw;
        }
    }
    Bear { bones: [Mat4::IDENTITY; BEAR_BONES], pos, vel: Vec3::new(0.0, -0.25, 1.0) * speed, gap, threat, steps, roar }
}
/// A pine falls: it starts at `at` and comes down in `FALL` seconds.
pub const FALL: f32 = 2.6;
pub fn pine(index: u16, base: Vec3, dir: Vec3, height: f32, at: f32, t: f32, dt: f32) -> FallingTree {
    let k = ((t - at) / FALL).clamp(0.0, 1.0);
    // The tilt grows almost exponentially, as with a real inverted pendulum.
    let angle = |k: f32| 1.5 * ((4.0 * k).exp() - 1.0) / (4f32.exp() - 1.0);
    let spin = if bump(at, at + FALL, t) { (angle(k) - angle((k - dt / FALL).max(0.0))) / dt } else { 0.0 };
    let q = Quat::from_axis_angle(Vec3::Y.cross(dir).normalize(), angle(k));
    let landed = t - dt < at + FALL && t >= at + FALL;
    FallingTree {
        index, transform: Mat4::from_scale_rotation_translation(Vec3::splat(height), q, base), spin, impact: if landed { 13.0 } else { 0.0 }, at: base + dir * height * 0.7,
        crack: t - dt < at && t >= at,
    }
}
pub fn avalanche(z: f32, gap: f32, height: f32, speed: f32, threat: f32) -> Avalanche {
    Avalanche { front: Vec3::new(0.0, slope(z - gap), z - gap), dir: Vec3::new(0.0, -0.24, 0.97), half_width: 40.0, height, speed, gap, threat }
}
pub fn moving(prop: StageProp, p: Vec3, vel: Vec3) -> MovingProp {
    MovingProp { prop, transform: Mat4::from_translation(p), vel }
}
pub fn on(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, slope(z), z)
}
pub fn level(id: LevelId, stage: &[(StageProp, f32, f32)]) -> LevelData {
    LevelData { id, stage: stage.iter().map(|(kind, x, z)| StageInstance { kind: *kind, pos: on(*x, *z), yaw: 0.0, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 }).collect(), ..Default::default() }
}
