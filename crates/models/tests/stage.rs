//! The bear, level props, rails and the skier's gear: budgets, sizes, reference points.
use core3d::{
    actors::BEAR_BONES,
    level::{Rail, RailKind, STAGE_PROPS, StageProp::*},
    mesh::{MeshData, SkinnedMesh},
};
use glam::{Affine3A, Vec3};
use models::*;

fn volume(m: &MeshData) -> f32 {
    let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
    m.indices.chunks(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum::<f32>() / 6.0
}

#[test]
fn bear_fits_budget_and_skeleton() {
    for (s, max) in [(bear(), 40_000), (bear_lod1(), 6_000)] {
        assert!((max * 3 / 5..=max).contains(&s.mesh.triangles()), "{}", s.mesh.triangles());
        assert_eq!(s.skin.len(), s.mesh.vertices.len());
        for w in &s.skin {
            assert_eq!(w.weights.iter().map(|&x| x as u32).sum::<u32>(), 255);
            assert!(w.joints.iter().all(|&j| (j as usize) < BEAR_BONES));
        }
        let (a, b) = s.mesh.bounds();
        // A large male: over a metre and a half with its ears.
        assert!(a.y > -0.036 && a.y < 0.024 && b.y > 1.45 && b.y < 1.72, "{a} {b}");
        // The body is short and tall: with the head it is about 1.35 times as long as it is high.
        assert!(b.z - a.z > 2.0 && b.z - a.z < 2.45 && b.x - a.x > 0.90 && b.x - a.x < 1.26, "{a} {b}");
    }
}

#[test]
fn stage_props_fit_budget_and_place() {
    for k in STAGE_PROPS {
        let (near, far) = (stage_prop(k, 0), stage_prop(k, 1));
        // The machines appear one at a time and are seen up close, so their budget is higher.
        let (hi, lo) = match k {
            Groomer => (45_000, 6_000),
            SawmillHall => (33_000, 2_000),
            Sleigh => (30_000, 2_000),
            Snowgun => (14_000, 2_000),
            _ => (12_000, 2_000),
        };
        assert!((500..=hi).contains(&near.triangles()), "{k:?} LOD0: {}", near.triangles());
        assert!((40..=lo).contains(&far.triangles()), "{k:?} LOD1: {}", far.triangles());
        let ((a, b), (c, d)) = (near.bounds(), far.bounds());
        assert!((a - c).abs().max((b - d).abs()).max_element() < 0.75, "{k:?}: levels differ in size {a} {b} / {c} {d}");
        for m in [&near, &far] {
            let glows = m.vertices.iter().any(|v| v.params[1] > 0);
            assert_eq!(glows, matches!(k, Gate | Groomer | Sleigh | SawmillHall | SawmillShed | Beacon | IceHole), "{k:?}");
        }
        let top = match k {
            Gate => 5.2..5.6,
            Flag => 1.5..1.7,
            KickerLip => 0.5..0.75,
            Groomer => 2.7..3.1,
            SawmillHall => 7.99..8.001,
            SawmillShed => 4.19..4.45,
            RollingLog => 0.2..0.45,
            Den => 2.6..3.8,
            RopeBridge => 1.4..1.7,
            Serac => 4.9..5.8,
            IceArch => 8.0..11.0,
            _ => 1.1..2.8,
        };
        assert!(top.contains(&b.y), "{k:?}: top {}", b.y);
    }
}

/// You ride through the hall and the gate: there must not be a single vertex in the opening.
#[test]
fn passages_are_clear() {
    for (k, half, top) in [(SawmillHall, 2.4, 4.0), (Gate, 4.0, 3.2), (IceArch, 5.0, 3.0)] {
        for lod in 0..2 {
            let m = stage_prop(k, lod);
            let hit = m.vertices.iter().find(|v| v.pos[0].abs() < half && v.pos[1] > 0.12 && v.pos[1] < top && !(k == Gate && v.pos[0].abs() > 3.0));
            assert!(hit.is_none(), "{k:?} LOD{lod}: {:?} sticks out in the passage", hit.unwrap().pos);
        }
    }
}

#[test]
fn rail_top_follows_line() {
    let points: Vec<Vec3> = (0..8).map(|i| { let t = i as f32 * 1.2; Vec3::new(0.3 * (t * 0.4).sin(), 1.4 - 0.12 * t, t) }).collect();
    for (kind, width) in [(RailKind::Steel, 0.08), (RailKind::Box, 0.4), (RailKind::Log, 0.3)] {
        let r = Rail { kind, points: points.clone(), width };
        let m = rail(&r);
        assert!(m.triangles() > 300 && volume(&m) > 0.0, "{kind:?}");
        for &mid in &points[1..7] {
            // The top at every point of the line: it neither sinks nor sticks out above thin snow.
            let near = m.vertices.iter().map(|v| Vec3::from(v.pos)).filter(|p| (p.z - mid.z).abs() < 0.15 && (p.x - mid.x).abs() < 0.12);
            let high = near.map(|p| p.y - (mid.y - 0.10 * (p.z - mid.z))).fold(f32::MIN, f32::max);
            assert!((-0.02..0.10).contains(&high), "{kind:?}: top is {high} from the line");
        }
        let (a, _) = m.bounds();
        assert!(a.y < points[7].y - 1.2, "{kind:?}: posts are too short");
    }
    assert_eq!(rail(&Rail { kind: RailKind::Edge, points, width: 0.3 }).indices.len(), 0);
}

#[test]
fn ski_gear_sizes_and_mount() {
    for lod1 in [false, true] {
        let g = ski_gear(lod1);
        let size = |p: SkiPart| { let (a, b) = g.part(p).bounds(); b - a };
        assert!((size(SkiPart::SkiL).z - SKI_LENGTH).abs() < 0.01);
        assert!((size(SkiPart::PoleR).y - POLE_LENGTH).abs() < 0.01);
        assert!((0.24..0.34).contains(&size(SkiPart::Helmet).x), "{}", size(SkiPart::Helmet));
        assert!(g.part(SkiPart::SkiL).bounds().0.y > -0.017);
        let total: usize = g.0.iter().map(MeshData::triangles).sum();
        assert!(total < if lod1 { 7_000 } else { 32_000 }, "{total}");
        let mut body = SkinnedMesh::default();
        for (i, &p) in SKI_PARTS.iter().enumerate() {
            let m = g.part(p);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()), "{p:?}");
            assert!(volume(m) > 0.0, "{p:?}: inside out");
            if matches!(p, SkiPart::SkiL | SkiPart::SkiR) { g.mount(&mut body, p, Affine3A::IDENTITY, ski_flex(1, 2, 3)) } else { g.mount(&mut body, p, Affine3A::from_translation(Vec3::Y), rigid(i as u8)) }
        }
        SkiGear::seal(&mut body);
        assert_eq!((body.skin.len(), body.mesh.triangles()), (body.mesh.vertices.len(), total));
        assert!(body.skin.iter().all(|w| w.weights.iter().map(|&x| x as u32).sum::<u32>() == 255));
    }
}
