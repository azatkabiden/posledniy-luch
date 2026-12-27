//! Ice of the Glacier level: serac towers, a grotto section and a fishing hole with a lantern.
use crate::{
    geo::{hash1, lerp},
    kit::*,
    mesher::{polygonize, simplify},
    props::Crag,
    sdf::*,
    stage::lantern,
};
use core3d::{mesh::*, noise::noise3};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// Ice in the mass: the greater `deep`, the bluer it is, with whitish veins.
fn blue(p: Vec3, deep: f32, scale: f32) -> Material {
    let mut c = v(0.30, 0.60, 0.80).lerp(v(0.030, 0.200, 0.390), deep.clamp(0.0, 1.0));
    let crack = 1.0 - ((noise3(p * v(2.6, 1.5, 2.6) * scale + 17.0) - 0.5).abs() * 22.0).min(1.0);
    c = c.lerp(v(0.62, 0.82, 0.92), 0.50 * crack);
    Material { albedo: c, roughness: 0.15, snow: 0.0, emissive: 0.0, sheen: 0.0, sss: 0.95 }
}

/// A serac: a column broken off the glacier. Its layers are tilted, with a cap of snow on top.
pub fn serac(mut k: Kit) -> MeshData {
    let near = k.near();
    let lay = v(0.22, 1.0, 0.10).normalize();
    // The column stands on smaller fragments and leans slightly.
    let crags = [
        Crag::new(v(0.10, 0.0, 0.05), 1.02, 5.3, lay, 6.0), Crag::new(v(-0.62, 0.0, 0.34), 0.74, 3.7, lay, 21.0), Crag::new(v(0.62, 0.0, -0.48), 0.70, 2.7, lay, 37.0),
        Crag::new(v(0.40, 0.0, 0.85), 0.58, 1.6, lay, 52.0), Crag::new(v(-0.70, 0.0, -0.75), 0.60, 1.2, lay, 71.0),
    ];
    let lean = |p: Vec3| p - v(0.055, 0.0, -0.035) * p.y.max(0.0);
    let body = |p: Vec3, round: f32| { let q = lean(p); crags.iter().fold(9.0, |d: f32, c| smin(d, c.dist(q, round), 0.03 + round * 0.6)) };
    let shape = |p: Vec3| {
        // Annual layers: fine grooves across the column, with conchoidal chips and sharp edges
        // between them.
        let layer = (lean(p).dot(lay) * 7.5 + 2.6 * noise3(p * 0.8)).sin();
        let dent = 1.0 - (2.0 * noise3(p * v(1.25, 0.6, 1.25) + 2.0) - 1.0).abs();
        (body(p, 0.0) + 0.30 * (dent - 0.7) + 0.030 * layer.max(0.0).powi(3) - 0.09 * (noise3(p * 0.9) - 0.5)) * 0.62
    };
    let (lo, hi) = (v(-1.9, -0.9, -1.9), v(2.0, 6.0, 1.9));
    let (cell, a, b) = k.pick((0.075, 4800, 1500), (0.20, 420, 160));
    let raw = simplify(&polygonize(&shape, lo, hi, cell, true), a);
    k.g.facets(&raw, 0.86, |p, n| lerp(&blue(p, 0.80 - 0.13 * p.y - 0.25 * n.y + 0.5 * (noise3(p * 0.9 + 8.0) - 0.5), 0.6), &SNOW, smoothstep(0.80, 0.98, n.y) * 0.7));
    let snow = |p: Vec3| {
        let up = 0.26 + 0.22 * noise3(p * v(1.2, 0.3, 1.2) + 40.0);
        let cap = body(p - Vec3::Y * up, 0.16) + 0.17 + 0.08 * (noise3(p * v(1.8, 0.6, 1.8)) - 0.5);
        let d = body(v(p.x, p.y.max(0.04), p.z), 0.16).max(0.0);
        let mound = p.y - (0.42 * (0.5 + 0.9 * noise3(v(p.x * 1.1, 1.0, p.z * 1.1))) * (-3.2 * d).exp() - 0.05);
        smin(cap, mound.max(d - 0.80), 0.10).max(-p.y - 0.30) * 0.70
    };
    k.g.solid(&snow, v(-2.7, -0.6, -2.7), v(2.8, 6.2, 2.7), cell * 1.25, b, false, |_, _| SNOW);
    if near {
        for i in 0..8 {
            let h = hash1(i as f32 * 2.1 + 0.7);
            let a = i as f32 / 8.0 * TAU + h;
            k.g.at(place(v(a.cos(), 0.0, a.sin()) * (1.75 + 0.55 * h) + Vec3::Y * 0.07, Quat::from_euler(glam::EulerRot::XYZ, h * 5.0, a, h * 3.0)));
            let s = 0.09 + 0.17 * hash1(h * 7.0);
            k.g.block(Vec3::ZERO, v(s, s * 0.7, s * 1.2), s * 0.25, Material { albedo: v(0.16, 0.42, 0.62), roughness: 0.15, ..ICE });
        }
        k.g.home();
    }
    k.done(1.4, true)
}

/// Length of a section along Z and the slope it is sheared to: the course has the same numbers
/// (`world::dims`).
const LEN: f32 = 12.0;
const TILT: f32 = 0.24;
/// Noise that is the same at both ends of a section: neighbours meet without a seam.
fn ring_noise(p: Vec3, f: Vec3, seed: f32) -> f32 {
    let t = smoothstep(-0.5 * LEN, 0.5 * LEN, p.z);
    mix(noise3(p * f + seed), noise3((p - Vec3::Z * LEN) * f + seed), t)
}

/// A section of the ice grotto. The floor is open: the course itself runs along it. On the right as you ride there
/// are windows in the vault, and the sun falls through them.
pub fn arch(mut k: Kit) -> MeshData {
    let near = k.near();
    let level = |p: Vec3| v(p.x, p.y + TILT * p.z, p.z);
    let oval = |x: f32, y: f32, a: f32, b: f32, e: f32| ((x / a).abs().powf(e) + (y.max(0.0) / b).abs().powf(e)).powf(1.0 / e) - 1.0;
    let shape = |p: Vec3| {
        let q = level(p);
        let big = ring_noise(q, v(0.34, 0.34, 0.30), 3.0) - 0.5;
        // Meltwater has hollowed the ice out in cups: soft hollows with sharp edges between them.
        let cup = 1.0 - (2.0 * ring_noise(q, v(0.62, 0.62, 0.62), 11.0) - 1.0).abs();
        let hole = oval(q.x, q.y, 6.45, 6.75, 2.5) * 6.5 - 0.55 * big + 0.55 * (cup - 0.75);
        let out = oval(q.x, q.y, 8.9, 8.3, 2.3) * 8.4 + 1.5 * big + 0.5 * (ring_noise(q, v(0.9, 0.9, 0.9), 23.0) - 0.5);
        // The ends of a section are rounded and reach into the neighbours: the joint reads as a rib
        // of the vault.
        let ends = q.z.abs() - (0.5 * LEN + 0.45) + 0.9 * (noise3(v(q.x * 0.8, q.y * 0.8, q.z.signum() * 4.0)) - 0.5);
        let mut d = smax(smax(out, -hole, 0.30), ends, 0.55).max(-q.y - 2.6);
        // The windows: two slanted holes washed out on the sunny side (−X).
        for (z, r, tilt) in [(-2.6f32, 1.05f32, 0.55f32), (2.9, 0.80, 0.80)] {
            let ax = v(-tilt.cos(), tilt.sin(), 0.30).normalize();
            let c = q - v(0.0, 2.6, z);
            let along = c.dot(ax);
            let across = (c - ax * along) * v(1.0, 1.0, 0.72);
            let tube = across.length() - r - 0.5 * big;
            d = smax(d, -tube.max(3.0 - along), 0.25);
        }
        d * 0.62
    };
    let (lo, hi) = (v(-10.4, -4.6, -6.9), v(10.4, 11.4, 6.9));
    let (cell, a, b) = k.pick((0.19, 8200, 1700), (0.46, 1300, 260));
    let raw = simplify(&polygonize(&shape, lo, hi, cell, true), a);
    k.g.facets(&raw, 0.35, |p, n| {
        let q = level(p);
        // The vault is thinner, so its ice is lighter. Lower down the mass darkens.
        let m = blue(q, 0.92 - 0.10 * q.y + 0.6 * (ring_noise(q, v(0.5, 0.5, 0.5), 8.0) - 0.5), 0.35);
        lerp(&m, &SNOW, smoothstep(0.70, 0.95, n.y) * smoothstep(4.5, 6.5, q.y) * 0.8)
    });
    // Snow on top: a blanket with a cornice above the windows.
    let snow = |p: Vec3| {
        let q = level(p);
        let lift = 0.30 + 0.35 * ring_noise(q, v(0.5, 0.3, 0.5), 40.0);
        (shape(p - Vec3::Y * lift) / 0.62 + 0.16).max(6.3 + 0.12 * q.x.abs() - q.y).max(q.z.abs() - 0.5 * LEN - 0.40) * 0.6
    };
    k.g.solid(&snow, v(-9.5, 3.0, -6.9), v(9.5, 11.8, 6.9), cell * 1.15, b, false, |_, _| SNOW);
    if near {
        // Icicles under the vault by the walls: there are none above the riding line.
        for i in 0..9 {
            let h = hash1(i as f32 * 3.3 + 0.4);
            let (z, side) = (-5.4 + 10.8 * (i as f32 + h) / 9.0, if i % 2 == 0 { 1.0 } else { -1.0 });
            let x = side * mix(3.4, 5.2, hash1(h * 9.0));
            let top = 6.75 * (1.0 - (x / 6.45f32).abs().powf(2.5)).max(0.0).powf(0.4) + 0.25;
            let len = 0.5 + 0.9 * hash1(h * 5.0);
            k.g.icicle(v(x, top - TILT * z, z), len, 0.05 + 0.05 * h, 5, Material { albedo: v(0.30, 0.58, 0.74), roughness: 0.12, ..ICE });
        }
    }
    k.done(3.0, false)
}

/// A fishing hole: black water, ice crumbs, a short rod, a crate for a seat and a lantern on a forked
/// pole.
pub fn hole(mut k: Kit) -> MeshData {
    let n = k.pick(26, 10);
    // A rim of crumbs, with a smooth cut of ice inside and water level with it.
    let ring = |t: f32, a: f32| {
        let a = if a >= 1.0 { 0.0 } else { -a } * TAU;
        let (c, s) = (a.cos(), a.sin());
        let lump = 0.75 + 0.6 * noise3(v(c * 2.2, 3.0, s * 2.2)) * if t < 0.2 { 0.0 } else { 1.0 };
        let r = mix(0.27, 0.72, t) + 0.10 * (noise3(v(c * 1.6, 7.0, s * 1.6)) - 0.5) * t;
        v(c * r, 0.02 + 0.17 * (std::f32::consts::PI * (0.08 + 0.92 * t)).sin().max(0.0) * lump - 0.05 * t, s * r)
    };
    let rings = k.pick(7, 3);
    k.g.grid(rings, n, ring, |_, _, _| SNOW);
    let ice = Material { albedo: v(0.10, 0.34, 0.50), roughness: 0.14, ..ICE };
    k.both(|k| k.g.lathe(&[Vec2::new(0.29, 0.075), Vec2::new(0.25, 0.05), Vec2::new(0.245, 0.012)], n, ice));
    k.g.lathe(&[Vec2::new(0.25, 0.022), Vec2::new(0.0, 0.022)], n, Material::new(0.010, 0.022, 0.030, 0.06));

    // The rod on a forked stick points into the hole.
    let (heel, tip) = (v(-0.70, 0.12, -0.10), v(-0.10, 0.62, 0.0));
    k.rod(heel, tip, 0.012, k.pick(7, 4), LOG);
    k.rod(v(-0.45, -0.1, -0.06), heel.lerp(tip, 0.42), 0.014, k.pick(6, 3), LOG.seed(2.0));
    if k.near() {
        k.rod(tip, v(-0.02, 0.03, 0.0), 0.0025, 4, IRON);
        k.rod(heel.lerp(tip, 0.10) + v(0.0, 0.035, -0.02), heel.lerp(tip, 0.10) + v(0.0, 0.035, 0.03), 0.045, 10, RED);
    }
    // The crate, sat on not long ago: snow only along the edge.
    k.g.at(turn(v(0.10, 0.0, -0.98), 0.35));
    for y in k.pick(vec![0.07, 0.19, 0.31], vec![0.19]) {
        let h = k.pick(0.052, 0.17);
        for s in [-1.0f32, 1.0] {
            k.board(v(0.0, y, s * 0.19), v(0.30, h, 0.012), PLANK.seed(y * 9.0 + s));
            k.board(v(s * 0.29, y, 0.0), v(0.012, h, 0.18), PLANK.seed(y * 7.0 + s));
        }
    }
    k.board(v(0.0, 0.375, 0.0), v(0.32, 0.014, 0.21), CUT.seed(3.0));
    k.pillow(v(-0.17, 0.388, 0.0), 0.13, 0.19, 0.06, 4, 4);
    k.g.home();
    // A bucket with the catch.
    k.g.at(turn(v(-0.52, 0.0, -0.62), 0.0));
    k.g.lathe(&[Vec2::new(0.0, 0.0), Vec2::new(0.115, 0.0), Vec2::new(0.145, 0.27), Vec2::new(0.130, 0.27), Vec2::new(0.110, 0.06), Vec2::new(0.0, 0.06)], k.pick(16, 7), IRON);
    k.g.home();

    // The lantern hangs on a hook above the path: it shows the hole from right across the lake.
    let (foot, top) = (v(1.12, -0.35, 0.36), v(1.10, 1.62, 0.34));
    k.rod(foot, top, 0.030, k.pick(8, 4), LOG.seed(4.0));
    k.rod(top - Vec3::Y * 0.05, v(0.93, 1.60, 0.295), 0.018, k.pick(7, 4), LOG.seed(5.0));
    k.rod(v(0.95, 1.60, 0.30), v(0.95, 1.50, 0.30), 0.006, 4, IRON);
    lantern(&mut k, v(0.95, 1.15, 0.30), 1.0);
    k.hat(top, 0.050, 0.060);
    k.mound(v(1.12, 0.0, 0.36), 0.26, 0.24, 0.13);
    k.done(0.5, true)
}
