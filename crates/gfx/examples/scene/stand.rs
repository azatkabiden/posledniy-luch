//! The game's models in the form the renderer expects, and a hand-bent pose.
use core3d::{actors::*, level::*, rig::*, scene::*};
use gfx::{Assets, RendererAssets, StoryAssets};
use rayon::prelude::*;
use glam::{EulerRot, Mat4, Quat, Vec3, vec3};

/// Stance from the reference: knees bent, body leaning, the rear arm stretched out.
pub fn pose(root: Mat4) -> RiderPose {
    let e = |x: f32, y: f32, z: f32| Quat::from_euler(EulerRot::YXZ, y, x, z);
    let turn = |b: Bone| match b {
        Bone::Board => e(0.0, 0.0, 0.16),
        Bone::Pelvis => e(0.0, 0.15, 0.10),
        Bone::Spine => e(0.0, 0.10, 0.22),
        Bone::Chest => e(0.0, 0.18, 0.18),
        Bone::Head => e(0.0, -0.75, -0.25),
        Bone::UpperArmF => e(-0.75, 0.0, -0.10),
        Bone::UpperArmB => e(0.80, 0.0, -0.10),
        Bone::ForeArmF => e(-0.35, 0.0, -0.4),
        Bone::ForeArmB => e(0.35, 0.0, -0.3),
        _ => Quat::IDENTITY,
    };
    let mut m = [Mat4::IDENTITY; BONES];
    for (i, b) in Bone::ALL.iter().enumerate() {
        let p = PARENT[i] as usize;
        let local = Mat4::from_quat(turn(*b));
        m[i] = if p == i {
            let drop = if *b == Bone::Pelvis { vec3(0.10, -0.20, 0.0) } else { Vec3::ZERO };
            root * Mat4::from_translation(BIND[i] + drop) * local
        } else {
            m[p] * Mat4::from_translation(BIND[i] - BIND[p]) * local
        };
    }
    // Legs: two bones down to the foot, knee forward (towards the toes).
    for (thigh, shin, foot) in [(Bone::ThighF, Bone::ShinF, Bone::FootF), (Bone::ThighB, Bone::ShinB, Bone::FootB)] {
        let (a, c) = (m[thigh as usize].w_axis.truncate(), m[foot as usize].transform_point3(vec3(0.0, 0.05, 0.0)));
        let (l1, l2) = (BIND[thigh as usize].distance(BIND[shin as usize]), BIND[shin as usize].distance(BIND[foot as usize] + Vec3::Y * 0.05));
        let d = (c - a).length().min((l1 + l2) * 0.999);
        let dir = (c - a).normalize();
        let x = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
        let pole = root.transform_vector3(vec3(-1.0, 0.0, 0.0));
        let side = (pole - dir * pole.dot(dir)).normalize();
        let knee = a + dir * x + side * (l1 * l1 - x * x).max(0.0).sqrt();
        let q = root.to_scale_rotation_translation().1;
        let aim = |i: Bone, j: Vec3, from: Vec3, to: Vec3| Mat4::from_rotation_translation(Quat::from_rotation_arc(q * (j - BIND[i as usize]).normalize(), (to - from).normalize()) * q, from);
        m[thigh as usize] = aim(thigh, BIND[shin as usize], a, knee);
        m[shin as usize] = aim(shin, BIND[foot as usize] + Vec3::Y * 0.05, knee, c);
    }
    RiderPose { bones: m }
}

/// With glass=1 test panes stand next to the flag: clear, tinted and frosted. There is a post behind them to
/// show how the colour changes.
fn glazed(k: StageProp, lod: u8) -> core3d::mesh::MeshData {
    use core3d::mesh::*;
    let mut m = models::stage_prop(k, lod);
    if k != StageProp::Flag || !std::env::args().any(|a| a == "glass=1") {
        return m;
    }
    for (i, (tint, rough)) in [(vec3(0.94, 0.97, 0.96), 0.04), (vec3(0.45, 0.62, 0.66), 0.06), (vec3(0.90, 0.95, 0.97), 0.55)].into_iter().enumerate() {
        let (x, base) = (-1.0 - i as f32 * 1.05, m.vertices.len() as u32);
        let g = Material::new(tint.x, tint.y, tint.z, rough);
        for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let mut q = Vertex::new(vec3(x - u, 0.35 + v * 1.4, 0.0), vec3(0.0, 0.1, -1.0).normalize(), &g, 1.0).with_uv(glam::vec2(u, v));
            q.wind[3] = FLAG_GLASS;
            m.vertices.push(q);
        }
        m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + base));
    }
    m
}

pub fn assets() -> Assets {
    let atlas = models::needle_atlas();
    RendererAssets {
        rider: models::rider(),
        rider_shadow: models::rider_lod1(),
        trees: (0..TREE_VARIANTS as u8).into_par_iter().map(|v| (0..3).map(|l| models::tree(v, l)).collect()).collect(),
        needles: gfx::Image { w: atlas.w as usize, h: atlas.h as usize, mips: atlas.mips as usize, rgba: atlas.rgba },
        props: models::PROP_KINDS.par_iter().map(|&k| (k, vec![models::prop(k, 0), models::prop(k, 1)])).collect(),
        bulb: models::bulb(),
    }
    .with(StoryAssets {
        bear: models::bear(),
        bear_shadow: models::bear_lod1(),
        stage: STAGE_PROPS.par_iter().map(|&k| (k, vec![glazed(k, 0), glazed(k, 1)])).collect(),
        light_orb: models::light_orb(),
        rail: Some(models::rail),
        ..Default::default()
    })
}

/// A level on the finished mountain around the point `at`: everything that Free Ride lacks, close to the
/// camera.
pub fn level(w: &World, at: Vec3) -> LevelData {
    let on = |x: f32, z: f32, up: f32| {
        let (x, z) = (at.x + x, at.z + z);
        vec3(x, w.height(x, z) + up, z)
    };
    let tree = |x: f32, z: f32, k: u8| TreeInstance { pos: on(x, z, -0.1), yaw: k as f32, height: 11.0 + k as f32, variant: k, snow: 0.7, lamp_dir: Vec3::Y, lamp: 0.0 };
    LevelData {
        id: LevelId::Free,
        rails: vec![Rail { kind: RailKind::Steel, points: (0..12).map(|i| on(3.4, 1.0 + i as f32 * 1.2, 0.75)).collect(), width: 0.08 }],
        loose_trees: vec![tree(-7.0, 13.0, 0), tree(9.0, 17.0, 1), tree(-9.0, 26.0, 2)],
        stage: [(StageProp::IceBlock, -4.6, 6.0), (StageProp::Gate, 0.0, 34.0), (StageProp::Den, 14.0, 26.0), (StageProp::LogStack, -13.0, 20.0), (StageProp::Flag, 2.2, 6.0)]
            .map(|(kind, x, z)| StageInstance { kind, pos: on(x, z, -0.05), yaw: 0.4, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 })
            .to_vec(),
        lights: (0..10).map(|i| on(1.2 + (i as f32 * 0.5).sin() * 1.6, 5.0 + i as f32 * 3.0, 1.1)).collect(),
        ..Default::default()
    }
}

/// A frame with the bear, a falling pine, a log and the avalanche at the given moment.
pub fn actors(w: &World, trees: &[TreeInstance], at: Vec3, time: f32, bear: bool, slide: Option<f32>) -> Actors {
    let mut a = Actors::default();
    for (i, t) in trees.iter().enumerate() {
        let fall = [1.0, 0.0, (time * 0.9).fract() * 1.4][i % 3];
        let rest = Mat4::from_scale_rotation_translation(Vec3::splat(t.height), Quat::from_rotation_y(t.yaw), Vec3::ZERO);
        a.trees.push(FallingTree { index: i as u16, transform: Mat4::from_translation(t.pos) * Mat4::from_rotation_z(-fall) * rest, spin: if i == 2 { 1.0 } else { 0.0 }, impact: 0.0, at: t.pos, crack: false });
    }
    if std::env::args().any(|a| a == "glass=1") {
        let x = 4.5 - time * 3.0 % 6.0;
        let p = at + vec3(x, 0.0, 9.0);
        a.moving.push(MovingProp { prop: StageProp::Flag, transform: Mat4::from_translation(vec3(p.x, w.height(p.x, p.z), p.z)), vel: vec3(-3.0, 0.0, 0.0) });
    }
    if !trees.is_empty() {
    let roll = at + vec3(-1.5, 0.0, 9.0 - time * 5.0 % 6.0);
    let roll = vec3(roll.x, w.height(roll.x, roll.z), roll.z);
    a.moving.push(MovingProp { prop: StageProp::RollingLog, transform: Mat4::from_translation(roll + Vec3::Y * 0.28) * Mat4::from_rotation_x(-time * 8.0) * Mat4::from_translation(Vec3::Y * -0.28), vel: vec3(0.0, -1.0, -5.0) });
    }
    if bear {
        let p = at + vec3(1.9, 0.0, 2.6);
        let p = vec3(p.x, w.height(p.x, p.z), p.z);
        let root = Mat4::from_translation(p) * Mat4::from_rotation_y(2.5);
        let bend = |b: BearBone| {
            use BearBone::*;
            let s = (time * 9.0).sin();
            Mat4::from_rotation_x(match b {
                ShoulderL => 0.5 * s,
                ShoulderR => -0.5 * s,
                ThighL => -0.45 * s,
                ThighR => 0.45 * s,
                Jaw => 0.35,
                Neck => 0.12,
                _ => 0.0,
            })
        };
        let mut m = [Mat4::IDENTITY; BEAR_BONES];
        for (i, b) in BearBone::ALL.iter().enumerate() {
            let p = BEAR_PARENT[i] as usize;
            m[i] = if p == i { root * Mat4::from_translation(BEAR_BIND[i]) } else { m[p] * Mat4::from_translation(BEAR_BIND[i] - BEAR_BIND[p]) * bend(*b) };
        }
        a.bear = Some(Bear { bones: m, pos: p, vel: Vec3::ZERO, gap: 4.0, threat: 0.6, steps: 0, roar: false });
    }
    if let Some(gap) = slide {
        let front = at - vec3(0.0, 0.0, gap);
        a.avalanche = Some(Avalanche { front: vec3(front.x, w.height(front.x, front.z), front.z), dir: vec3(0.0, -0.25, 1.0).normalize(), half_width: 60.0, height: 26.0, speed: 15.0, gap, threat: 0.7 });
    }
    a
}
