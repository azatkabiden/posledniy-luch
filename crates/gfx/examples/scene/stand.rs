//! Модели игры в виде, который ждёт рендер, и согнутая вручную поза.
use core3d::{rig::*, scene::*};
use gfx::RendererAssets;
use rayon::prelude::*;
use glam::{EulerRot, Mat4, Quat, Vec3, vec3};

/// Стойка из референса: колени согнуты, корпус наклонён, задняя рука вытянута.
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
    // Ноги: две кости до стопы, колено вперёд (к носкам).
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

pub fn assets() -> RendererAssets {
    let atlas = models::needle_atlas();
    RendererAssets {
        rider: models::rider(),
        rider_shadow: models::rider_lod1(),
        trees: (0..TREE_VARIANTS as u8).into_par_iter().map(|v| (0..3).map(|l| models::tree(v, l)).collect()).collect(),
        needles: gfx::Image { w: atlas.w as usize, h: atlas.h as usize, mips: atlas.mips as usize, rgba: atlas.rgba },
        props: models::PROP_KINDS.par_iter().map(|&k| (k, vec![models::prop(k, 0), models::prop(k, 1)])).collect(),
        bulb: models::bulb(),
    }
}
