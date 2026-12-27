//! Checks of the finished models: budgets, sizes, weights, winding order, closedness.
use core3d::{
    mesh::{FLAG_ALPHA_TEST, FLAG_GLASS, MeshData},
    rig::BONES,
    scene::{PropKind::*, TREE_VARIANTS},
};
use glam::Vec3;
use models::*;
use std::{collections::HashMap, sync::OnceLock, time::Instant};

fn all() -> &'static Models {
    static M: OnceLock<Models> = OnceLock::new();
    M.get_or_init(generate)
}
fn meshes() -> Vec<(String, &'static MeshData)> {
    let m = all();
    let mut v = vec![("rider".into(), &m.rider.mesh), ("rider LOD1".into(), &m.rider_shadow.mesh), ("bulb".into(), &m.bulb)];
    for (i, t) in m.trees.iter().enumerate() {
        v.extend(t.iter().enumerate().map(|(l, x)| (format!("fir {i} LOD{l}"), x)));
    }
    for (k, p) in &m.props {
        v.extend(p.iter().enumerate().map(|(l, x)| (format!("{k:?} LOD{l}"), x)));
    }
    for (k, p) in &m.stage {
        v.extend(p.iter().enumerate().map(|(l, x)| (format!("{k:?} LOD{l}"), x)));
    }
    v.extend([("bear".into(), &m.bear.mesh), ("bear LOD1".into(), &m.bear_shadow.mesh), ("light".into(), &m.light_orb)]);
    v
}
fn pos(m: &MeshData, i: u32) -> Vec3 {
    m.vertices[i as usize].pos.into()
}

#[test]
fn indices_and_vertices_are_valid() {
    for (name, m) in meshes() {
        assert!(!m.indices.is_empty() && m.indices.len() % 3 == 0, "{name}");
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()), "{name}: index out of range");
        assert!(m.vertices.iter().all(|v| Vec3::from(v.pos).is_finite()), "{name}: not a number in a vertex");
        let bad = m.vertices.iter().filter(|v| (Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).length() / 127.0 - 1.0).abs() > 0.03).count();
        assert_eq!(bad, 0, "{name}: normals are not unit length");
        // Opaque triangles come before alpha-tested cards, and glass is last and always whole.
        let class = |i: u32| { let f = m.vertices[i as usize].wind[3]; if f & FLAG_GLASS != 0 { 2 } else { f & FLAG_ALPHA_TEST } };
        let order: Vec<u8> = m.indices.chunks(3).map(|t| { assert!(t.iter().all(|&i| class(i) == class(t[0])), "{name}: triangle spans two parts"); class(t[0]) }).collect();
        assert!(order.is_sorted(), "{name}: parts are mixed up");
    }
}

/// Vertex normals point the same way as the front of the triangle.
#[test]
fn triangles_face_outward() {
    for (name, m) in meshes() {
        // On the far fir the underside of the tiers is lit like the top on purpose: the silhouette
        // does not go black.
        if name.contains("LOD2") {
            continue;
        }
        let (mut all, mut bad) = (0.0f32, 0.0f32);
        for t in m.indices.chunks(3) {
            if m.vertices[t[0] as usize].wind[3] != 0 {
                continue;
            }
            let [a, b, c] = [0, 1, 2].map(|i| pos(m, t[i]));
            let face = (b - a).cross(c - a);
            let n: Vec3 = t.iter().map(|&i| m.vertices[i as usize].normal).map(|n| Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32)).sum();
            all += face.length();
            if face.dot(n) < 0.0 {
                bad += face.length();
            }
        }
        // The coarsening of LOD1 departs further from the smooth normals of the field.
        assert!(bad <= all * if name.contains("LOD1") { 0.04 } else { 0.01 }, "{name}: {:.2}% of the area is inside out", 100.0 * bad / all.max(1e-9));
    }
}

#[test]
fn rider_is_closed_and_skinned() {
    for (name, s) in [("LOD0", &all().rider), ("LOD1", &all().rider_shadow)] {
        let m = &s.mesh;
        assert_eq!(s.skin.len(), m.vertices.len());
        for w in &s.skin {
            assert_eq!(w.weights.iter().map(|&x| x as u32).sum::<u32>(), 255, "{name}: sum of weights");
            assert!(w.joints.iter().all(|&j| (j as usize) < BONES), "{name}: no such bone");
        }
        // On a closed surface every edge is walked equally often in both directions.
        let mut ids = HashMap::new();
        let id: Vec<usize> = m.vertices.iter().map(|v| { let n = ids.len(); *ids.entry(v.pos.map(f32::to_bits)).or_insert(n) }).collect();
        let mut edges: HashMap<(usize, usize), i32> = HashMap::new();
        for t in m.indices.chunks(3) {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (id[t[a] as usize], id[t[b] as usize]);
                *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
        }
        let open = edges.values().filter(|&&n| n != 0).count();
        assert_eq!(open, 0, "{name}: {open} open edges out of {}", edges.len());
        let volume: f32 = m.indices.chunks(3).map(|t| pos(m, t[0]).dot(pos(m, t[1]).cross(pos(m, t[2])))).sum::<f32>() / 6.0;
        assert!(volume > 0.05 && volume < 0.4, "{name}: volume {volume} m³");
    }
}

#[test]
fn budgets() {
    let m = all();
    let within = |name: &str, n: usize, lo: usize, hi: usize| assert!((lo..=hi).contains(&n), "{name}: {n} triangles, expected {lo}..{hi}");
    within("rider", m.rider.mesh.triangles(), 45_000, 70_000);
    within("rider LOD1", m.rider_shadow.mesh.triangles(), 8_000, 12_500);
    assert_eq!(m.trees.len(), TREE_VARIANTS);
    for (i, t) in m.trees.iter().enumerate() {
        for (l, (lo, hi)) in [(5_000, 8_000), (1_200, 1_850), (250, 410)].into_iter().enumerate() {
            within(&format!("fir {i} LOD{l}"), t[l].triangles(), lo, hi);
        }
    }
    for (k, p) in &m.props {
        let (hi0, hi1) = match k {
            CabinSmall | CabinLarge | Chapel | LiftStation => (12_000, 2_000),
            Bridge => (12_500, 2_000),
            _ => (6_000, 1_500),
        };
        within(&format!("{k:?} LOD0"), p[0].triangles(), 500, hi0);
        within(&format!("{k:?} LOD1"), p[1].triangles(), 60, hi1);
        assert!(p[1].triangles() * 2 <= p[0].triangles(), "{k:?}: LOD1 is hardly lighter than LOD0");
    }
}

#[test]
fn sizes() {
    let m = all();
    for (i, t) in m.trees.iter().enumerate() {
        for x in t {
            let (a, b) = x.bounds();
            assert!((b.y - 1.0).abs() < 0.06 && a.y > -0.17 && a.y <= 0.02, "fir {i}: {a} {b}");
            assert!(a.x.min(a.z) > -0.36 && b.x.max(b.z) < 0.36, "fir {i}: {a} {b}");
        }
    }
    let (a, b) = m.rider.mesh.bounds();
    assert!(b.y > 1.4 && b.y < 2.1 && a.y > -0.1 && a.z < -0.7 && b.z > 0.7, "rider {a} {b}");
    for (k, p) in &m.props {
        let (a, b) = p[0].bounds();
        let (c, d) = p[1].bounds();
        assert!((a - c).abs().max((b - d).abs()).max_element() < 0.75, "{k:?}: levels differ in size {a} {b} / {c} {d}");
        let top = match k {
            CabinSmall => 4.9..6.6,
            CabinLarge => 6.8..8.8,
            Chapel => 11.5..12.6,
            LiftStation => 5.0..7.2,
            LiftPylon => 9.0..9.8,
            LampPost => 3.0..3.6,
            _ => 0.3..3.0,
        };
        assert!(top.contains(&b.y), "{k:?}: top {}", b.y);
    }
}

/// Only windows, lamps and embers glow.
#[test]
fn only_lights_glow() {
    for (k, p) in &all().props {
        let glows = p[0].vertices.iter().any(|v| v.params[1] > 0);
        assert_eq!(glows, matches!(k, CabinSmall | CabinLarge | Chapel | LiftStation | LampPost | FirePit), "{k:?}");
    }
}

#[test]
fn atlas_keeps_coverage() {
    let a = &all().needles;
    let cover: Vec<f32> = a.levels().map(|l| l.chunks(4).filter(|p| p[3] >= 128).count() as f32 / (l.len() / 4) as f32).collect();
    assert_eq!(cover.len(), a.mips as usize);
    assert_eq!(a.levels().map(<[u8]>::len).sum::<usize>(), a.rgba.len());
    for (i, c) in cover.iter().enumerate().take(6) {
        assert!((c / cover[0] - 1.0).abs() < 0.12, "level {i}: coverage {c}, the full one has {}", cover[0]);
    }
}

#[test]
fn load_uses_cache() {
    let dir = std::env::temp_dir().join(format!("models-test-{}", std::process::id()));
    let t = Instant::now();
    let a = load(&dir);
    let cold = t.elapsed();
    let t = Instant::now();
    let b = load(&dir);
    let warm = t.elapsed();
    println!("building {cold:.2?}, reading the cache {warm:.2?}, {} KB", std::fs::metadata(dir.join("models.bin")).unwrap().len() / 1024);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(a.rider.mesh.vertices == b.rider.mesh.vertices && a.props[3].1[0].indices == b.props[3].1[0].indices);
    assert!(warm < cold);
}
