//! Level events for the test range: avalanche, pine, bear, rails, skis, logs, lights, salvos.
use crate::ride::Ride;
use core3d::{
    actors::*,
    frame::{BoardContact, Camera, FrameState},
    glam::{Mat4, Quat, Vec3, Vec4},
    level::{LevelData, RailKind, StageInstance, StageProp},
    scene::World,
};
use fx::{Fx, Grind};

pub const ALL: [&str; 15] = ["avalanche", "chase", "wall", "buried", "pine", "bear", "rail", "lograil", "skis", "skiturn", "logs", "lights", "salvo", "rush", "rushair"];

fn look(eye: Vec3, at: Vec3, fov: f32) -> Camera {
    Camera { eye, dir: (at - eye).normalize(), up: Vec3::Y, fov_y: fov, cut: false }
}

pub fn level(w: &World) -> LevelData {
    let at = |x: f32, z: f32| Vec3::new(x, w.height(x, z), z);
    let put = |kind, pos| StageInstance { kind, pos, yaw: 2.4, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 };
    LevelData { stage: vec![put(StageProp::Beacon, at(-2.4, 471.0)), put(StageProp::Snowgun, at(5.0, 476.0))], ..Default::default() }
}

/// Adjusts the frame, hands the events out to the effects and returns capsules that stand in for the models.
pub fn direct(name: &str, t: f32, dt: f32, w: &World, s: &mut FrameState, fx: &mut Fx) -> Vec<[Vec4; 3]> {
    let mut a = Actors::default();
    let mut caps = vec![];
    let p = s.pose.pos(core3d::rig::Bone::Board);
    let ground = |x: f32, z: f32| Vec3::new(x, w.height(x, z), z);
    let (mut grind, mut right) = (None, None);
    let eye = |x: f32, up: f32, z: f32| ground(x, z) + Vec3::Y * up;
    let brown = Vec4::new(0.10, 0.05, 0.025, 0.0);
    match name {
        "avalanche" | "chase" | "wall" | "buried" => {
            let gap = match name {
                "avalanche" => 62.0 - 11.0 * t,
                "chase" => 15.0 + 2.0 * (t * 1.7).sin(),
                "wall" => 50.0,
                _ => (15.5 - 4.6 * t).max(0.2),
            };
            let live = name != "wall" || t < 2.4;
            let front = ground(0.0, if name == "wall" { 150.0 + 20.0 * t } else { p.z - gap });
            if live {
                a.avalanche = Some(Avalanche { front, dir: Vec3::Z, half_width: 42.0, height: 17.0, speed: 20.0, gap, threat: 0.5 });
            }
            match name {
                // The camera ahead of the rider looks back at the avalanche.
                "avalanche" | "chase" => s.camera = look(eye(p.x + 2.4, 2.4, p.z + 6.5), p + Vec3::Y * 2.0, 1.05),
                "wall" => s.camera = look(eye(62.0, 11.0, 228.0), eye(-4.0, 4.0, 196.0), 0.9),
                _ => {}
            }
        }
        "pine" => {
            let base = ground(-3.4, 72.0);
            let fall = (t - 0.8).max(0.0);
            let k = |x: f32| (0.10 * (x * 2.3).exp() - 0.10).min(1.52);
            let (ang, was) = (k(fall), k((fall - dt).max(0.0)));
            let rot = Quat::from_axis_angle(Vec3::new(0.35, 0.0, -1.0).normalize(), ang);
            let tall = 13.0;
            let m = Mat4::from_scale_rotation_translation(Vec3::splat(tall), rot, base);
            let hit = ang >= 1.52 && was < 1.52;
            let tip = m.transform_point3(Vec3::Y);
            a.trees.push(FallingTree { index: 0, transform: m, spin: (ang - was) / dt, impact: if hit { 13.0 } else { 0.0 }, at: tip, crack: fall > 0.0 && fall <= dt });
            caps.push([base.extend(0.22), tip.extend(0.05), brown]);
            for i in 0..6 {
                let f = 0.22 + 0.13 * i as f32;
                let r = tall * 0.14 * (1.05 - f);
                caps.push([m.transform_point3(Vec3::Y * f).extend(r), m.transform_point3(Vec3::Y * (f + 0.1)).extend(r * 0.5), Vec4::new(0.03, 0.05, 0.03, 0.0)]);
            }
            s.camera = look(eye(7.5, 2.6, 62.0), eye(1.0, 2.6, 73.0), 1.0);
        }
        "bear" => {
            let z = 48.0 + 10.5 * t;
            let pos = ground(-1.5, z);
            let vel = (ground(-1.5, z + 0.1) - pos) * 105.0;
            let phase = t * 2.3;
            let mut b = Bear { bones: [Mat4::IDENTITY; BEAR_BONES], pos, vel, gap: 9.0, threat: 0.8, steps: 0, roar: (2.6..2.6 + dt).contains(&t) };
            for (i, m) in b.bones.iter_mut().enumerate() {
                *m = Mat4::from_translation(pos + BEAR_BIND[i]);
            }
            for (i, o) in [0.0f32, 0.12, 0.5, 0.62].into_iter().enumerate() {
                if (phase + o).fract() < ((t - dt) * 2.3 + o).fract() {
                    b.steps |= 1 << i;
                }
                let paw = [BearBone::PawL, BearBone::PawR, BearBone::FootL, BearBone::FootR][i];
                let c = (phase + o).fract();
                b.bones[paw as usize].w_axis += Vec4::new(0.0, 0.30 * (c * std::f32::consts::PI).sin(), 0.5 - c, 0.0);
            }
            let bone = |i: BearBone| b.bones[i as usize].w_axis.truncate();
            for (q, r, k) in [(BearBone::Hips, BearBone::Chest, 0.34), (BearBone::Neck, BearBone::Head, 0.20), (BearBone::ShoulderL, BearBone::PawL, 0.10), (BearBone::ShoulderR, BearBone::PawR, 0.10), (BearBone::ThighL, BearBone::FootL, 0.11), (BearBone::ThighR, BearBone::FootR, 0.11), (BearBone::Head, BearBone::Jaw, 0.13)] {
                caps.push([bone(q).extend(k), bone(r).extend(k), brown]);
            }
            a.bear = Some(b);
            s.camera = look(eye(2.6, 1.3, z + 5.2), pos + Vec3::Y * 0.7, 0.9);
        }
        "rail" | "lograil" => {
            let up = 0.75;
            let on = t > 1.0;
            if on {
                s.contact.grounded = false;
            }
            s.pose.bones.iter_mut().for_each(|b| b.w_axis.y += up);
            let from = ground(p.x, p.z - 14.0) + Vec3::Y * (up - 0.05);
            let to = ground(p.x, p.z + 12.0) + Vec3::Y * (up - 0.05);
            let log = name == "lograil";
            let r = if log { 0.16 } else { 0.04 };
            for i in 0..12 {
                let f = |i: i32| { let z = from.z + (to.z - from.z) * i as f32 / 12.0; ground(p.x, z) + Vec3::Y * (up - 0.03 - r) };
                caps.push([f(i).extend(r), f(i + 1).extend(r), if log { brown } else { Vec4::new(0.25, 0.26, 0.28, 0.0) }]);
            }
            if on {
                grind = Some(Grind { kind: if log { RailKind::Log } else { RailKind::Steel }, pos: ground(p.x, p.z) + Vec3::Y * (up - 0.02), tangent: s.velocity.normalize_or(Vec3::Z), speed: s.velocity.length() });
            }
            s.camera = look(eye(p.x + 2.4, 1.5, p.z - 3.6), p + Vec3::Y * 0.2 + s.velocity * 0.1, 0.95);
        }
        "skis" | "skiturn" => {
            let side = (s.contact.nose - s.contact.tail).normalize().cross(Vec3::Y).normalize() * 0.16;
            let base = s.contact;
            let shift = |k: f32| BoardContact { tail: base.tail + side * k, nose: base.nose + side * k, load: base.load * 0.5, ..base };
            s.contact = shift(-1.0);
            right = Some(shift(1.0));
        }
        "logs" => {
            for i in 0..3 {
                let z = 60.0 + i as f32 * 5.0 + (7.0 + i as f32) * t;
                let c = ground(-1.0 + i as f32 * 1.6, z) + Vec3::Y * 0.28;
                let v = (ground(0.0, z + 0.1) - ground(0.0, z)) * 10.0 * (7.0 + i as f32);
                let m = Mat4::from_rotation_translation(Quat::from_rotation_y(0.12 * i as f32) * Quat::from_rotation_x(z / 0.28), c);
                a.moving.push(MovingProp { prop: StageProp::RollingLog, transform: m, vel: v });
                let x = m.x_axis.truncate() * 2.4;
                caps.push([(c - x).extend(0.28), (c + x).extend(0.28), brown]);
            }
            let z = 66.0 + 6.0 * t;
            let c = ground(9.0, z);
            a.moving.push(MovingProp { prop: StageProp::Groomer, transform: Mat4::from_translation(c), vel: (ground(9.0, z + 0.1) - c) * 60.0 });
            caps.push([(c + Vec3::new(0.0, 1.2, -2.0)).extend(1.2), (c + Vec3::new(0.0, 1.2, 2.0)).extend(1.2), Vec4::new(0.4, 0.05, 0.03, 0.0)]);
            s.camera = look(eye(6.0, 2.6, 56.0 + 7.0 * t), eye(2.6, 0.6, 69.0 + 7.2 * t), 1.0);
        }
        "lights" => {
            s.camera = look(eye(0.6, 1.7, 463.5), eye(1.6, 1.5, 474.0), 1.0);
            a.light_picked = (2.0..2.0 + dt).contains(&t).then(|| ground(0.6, 471.0) + Vec3::Y * 1.2);
        }
        "salvo" => {
            a.fireworks = Some((ground(-6.0, 660.0), t));
            s.camera = look(eye(0.0, 2.6, 575.0), eye(-3.0, 23.0, 660.0), 1.0);
        }
        "rushair" => {
            s.contact.grounded = false;
            s.pose.bones.iter_mut().for_each(|b| b.w_axis.y += 3.0);
            s.camera.eye.y += 3.0;
        }
        _ => {}
    }
    fx.grind(grind);
    fx.ski(right);
    gpu::SceneEffects::actors(&mut fx.over(w), &a);
    caps
}

pub fn shots(name: &str) -> Option<Vec<f32>> {
    Some(match name {
        "avalanche" => vec![0.9, 2.2, 3.6],
        "chase" => vec![1.5, 2.6, 4.2],
        "wall" => vec![1.2, 2.3, 4.3],
        "buried" => vec![1.6, 2.5, 3.0, 3.35, 3.7],
        "pine" => vec![1.0, 1.7, 2.02, 2.12, 2.4, 3.2],
        "bear" => vec![1.6, 2.0, 2.9],
        "salvo" => vec![1.6, 2.4, 3.3, 4.1],
        "lights" => vec![1.9, 2.06, 2.25, 2.5],
        "rush" | "rushair" => vec![1.0, 3.0],
        "rail" | "lograil" => vec![1.5, 2.5],
        "skis" | "skiturn" | "logs" => vec![2.0, 3.2],
        _ => return None,
    })
}
pub fn speed(name: &str) -> Option<f32> {
    Some(match name {
        "rush" | "rushair" => 23.0,
        "avalanche" | "chase" | "buried" => 18.0,
        "pine" | "logs" => 6.0,
        "bear" | "rail" | "lograil" => 11.0,
        _ => return None,
    })
}
pub fn all(world: &World) -> impl Iterator<Item = (&'static str, Ride)> {
    crate::ride::ALL.into_iter().chain(ALL).map(|n| (n, Ride::new(n, world)))
}
