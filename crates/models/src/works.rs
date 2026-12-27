//! The inside of the sawmill: the saw with its drive and extraction, a workbench with tools, a
//! hoist, a stove. The floor of the platforms is at height `FLOOR`, and the passage along Z in the
//! middle is empty.
use crate::{
    geo::{Paint, hash1},
    groomer::{hose, nut, place_vertex, ring, spot},
    kit::*,
    props::{CARE, bark_paint, drawing},
    sdf::*,
};
use core3d::{mesh::*, noise::noise3};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const FLOOR: f32 = 0.16;
const STEEL: Material = Material::new(0.46, 0.47, 0.50, 0.17);
const WORN: Material = Material::new(0.240, 0.235, 0.235, 0.38);
const ZINC: Paint = Paint::new(Material::new(0.250, 0.262, 0.275, 0.42), Material::new(0.340, 0.350, 0.360, 0.36), v(3.0, 9.0, 3.0));
/// Green machine enamel.
const ENAMEL: Paint = Paint::new(Material::new(0.045, 0.115, 0.085, 0.42), Material::new(0.070, 0.160, 0.115, 0.42), v(4.0, 4.0, 4.0));
const RUBBER: Material = Material::new(0.018, 0.017, 0.017, 0.75);
const ORANGE: Material = Material::new(0.56, 0.175, 0.040, 0.42);
const AMBER: Material = Material::new(0.62, 0.36, 0.035, 0.5);
const CREAM: Material = Material::new(0.72, 0.62, 0.46, 0.5);
const SAWDUST: Paint = Paint::new(Material::new(0.44, 0.28, 0.13, 0.95), Material::new(0.62, 0.43, 0.23, 0.95), v(9.0, 9.0, 9.0));

/// A part is assembled in its own coordinates and put in place as a whole.
fn mount(k: &mut Kit, x: Affine3A, f: impl FnOnce(&mut Kit)) {
    let mut q = Kit::new(k.lod);
    f(&mut q);
    q.g.m.vertices.iter_mut().for_each(|e| place_vertex(e, &x));
    k.g.m.append(&q.g.m);
}
/// A sheet with outline `p` (convex or star-shaped from the middle), visible from both sides.
fn plate(k: &mut Kit, c: Vec3, p: &[Vec3], m: impl Into<Paint>) {
    let m = m.into();
    k.g.both(|g| {
        let n = (p[0] - c).cross(p[1] - c).normalize_or(Vec3::Y);
        let mid = g.vert(c, n, &m.at(c));
        let ids: Vec<u32> = p.iter().map(|&q| g.vert(q, n, &m.at(q))).collect();
        for i in 0..ids.len() {
            g.m.indices.extend([mid, ids[i], ids[(i + 1) % ids.len()]]);
        }
    });
}
/// A heap of sawdust: `h` is its height.
fn dust(k: &mut Kit, c: Vec3, r: Vec2, h: f32) {
    k.g.grid(7, 16, |t, a| {
        let a = if a >= 1.0 { 0.0 } else { a } * TAU;
        let q = 1.0 - t;
        let e = 0.80 + 0.35 * noise3(c + v(a.cos() * 1.6, 5.0, a.sin() * 1.6));
        c + v(a.cos() * q * r.x * e, h * (1.0 - q).powf(0.85) * (0.75 + 0.5 * noise3(c * 3.0 + v(a.cos() * 2.0 * q, q, a.sin() * 2.0 * q))) - 0.012 * q, a.sin() * q * r.y * e)
    }, |_, _, p| SAWDUST.at(p));
}

/// A rip saw. The origin is on the floor under the blade, +X towards the passage, the log is fed
/// along Z.
fn saw(k: &mut Kit) {
    // The bed: channel beams on posts with braces.
    for x in [-0.42f32, 0.42] {
        k.board(v(x, 0.80, 0.0), v(0.030, 0.075, 3.05), ENAMEL.seed(x));
        for y in [0.735, 0.865] {
            k.slat(v(x * 1.05, y, 0.0), v(0.045, 0.010, 3.05), ENAMEL.seed(x + y));
        }
        for z in [-2.75f32, -0.95, 0.95, 2.75] {
            k.slat(v(x, 0.36, z), v(0.040, 0.37, 0.040), ENAMEL.seed(z));
            k.slat(v(x, 0.010, z), v(0.085, 0.012, 0.085), WORN);
            for (dx, dz) in [(-0.06, -0.06), (0.06, 0.06)] {
                nut(k, v(x + dx, 0.030, z + dz), 0.014);
            }
            for y in [0.77, 0.83] {
                spot(k, place(v(x + 0.032 * x.signum(), y, z), Quat::from_rotation_z(-x.signum() * FRAC_PI_2)), |k| nut(k, Vec3::ZERO, 0.013));
            }
        }
        for (a, b) in [(-2.75, -0.95), (2.75, 0.95)] {
            k.stick(v(x, 0.10, a), v(x, 0.70, b), Vec2::new(0.012, 0.024), Vec3::X, ENAMEL.seed(a));
            k.stick(v(x * 0.95, 0.70, a), v(x * 0.95, 0.10, b), Vec2::new(0.012, 0.024), Vec3::X, ENAMEL.seed(b));
        }
    }
    for z in [-2.75, -0.95, 0.95, 2.75] {
        k.slat(v(0.0, 0.20, z), v(0.40, 0.030, 0.022), ENAMEL.seed(z));
    }
    // The roller table: rollers on axles on both sides of the blade.
    for i in 0..18 {
        let z = if i < 9 { -2.92 + 0.235 * i as f32 } else { 0.98 + 0.235 * (i - 9) as f32 };
        k.rod(v(-0.36, 0.865, z), v(0.36, 0.865, z), 0.050, 10, Material { roughness: 0.22 + 0.2 * hash1(z), ..WORN });
        k.rod(v(-0.47, 0.865, z), v(0.47, 0.865, z), 0.016, 5, STEEL);
    }
    // A table with a slot.
    for (x, w) in [(-0.18, 0.24), (0.27, 0.15)] {
        k.board(v(x, 0.905, 0.0), v(w, 0.013, 0.80), Material::new(0.330, 0.335, 0.345, 0.28));
    }
    // The blade: raked teeth, slots, sharpening marks.
    let (cx, cy, r) = (0.091, 0.90, 0.54);
    let n = 44;
    for s in [-1.0f32, 1.0] {
        let at = |i: f32, q: f32| { let a = i / n as f32 * TAU; v(cx + s * 0.0035, cy + q * a.cos(), q * a.sin()) };
        let shade = |m: &Material, i: usize| Material { albedo: m.albedo * (0.82 + 0.30 * hash1(i as f32 * 0.73)), ..*m };
        for i in 0..n {
            let (a, b) = (i as f32, i as f32 + 1.0);
            let tri = |k: &mut Kit, p: [Vec3; 3], m: Material| { let p = if s < 0.0 { p } else { [p[0], p[2], p[1]] }; k.g.both(|g| g.poly(&p, m)) };
            let body = shade(&Material::new(0.42, 0.43, 0.45, 0.24), i / 3);
            tri(k, [at(0.0, 0.0), at(b, r * 0.30), at(a, r * 0.30)], WORN);
            tri(k, [at(a, r * 0.30), at(b, r * 0.88), at(a, r * 0.88)], body);
            tri(k, [at(a, r * 0.30), at(b, r * 0.30), at(b, r * 0.88)], body);
            tri(k, [at(a, r * 0.88), at(b, r * 0.88), at(a + 0.12, r)], STEEL);
        }
        k.rod(v(cx, cy, 0.0), v(cx + s * 0.040, cy, 0.0), 0.095, 12, IRON);
        spot(k, place(v(cx + s * 0.042, cy, 0.0), Quat::from_rotation_z(-s * FRAC_PI_2)), |k| nut(k, Vec3::ZERO, 0.042));
    }
    // The blade guard: a rim with cheeks on a bracket.
    let arc = |t: f32, x: f32, q: f32| { let a = 0.28 + t * 2.55; v(cx + x, cy + q * a.sin(), -q * a.cos()) };
    k.g.both(|g| {
        g.grid(14, 1, |t, x| arc(t, 0.085 * (2.0 * x - 1.0), 0.63), |_, _, _| ORANGE);
        for s in [-1.0f32, 1.0] {
            g.grid(14, 1, |t, q| arc(t, 0.085 * s, mix(0.40, 0.63, q)), |t, _, _| if ((t * 14.0) as i32 / 2) % 2 == 0 && s > 0.0 { ORANGE } else { Material { albedo: ORANGE.albedo * 0.9, ..ORANGE } });
        }
    });
    for s in [-1.0f32, 1.0] {
        let e: Vec<Vec3> = (0..=14).map(|i| arc(i as f32 / 14.0, 0.085 * s, 0.63)).collect();
        k.g.tube(&e, &[0.009], 5, ORANGE);
    }
    k.beam(v(-0.42, 0.88, 0.62), v(-0.42, 1.72, 0.62), Vec2::new(0.030, 0.030), Vec3::X, ENAMEL.seed(3.0));
    k.g.tube(&[v(-0.42, 1.70, 0.62), v(-0.42, 1.74, 0.30), v(cx, 1.66, 0.10), v(cx, 1.52, 0.04)], &[0.018], 7, ENAMEL.seed(4.0));
    // The drive: a shaft, pulleys, a belt, a ribbed motor.
    k.rod(v(-0.66, cy, 0.0), v(cx, cy, 0.0), 0.030, 10, STEEL);
    k.board(v(-0.46, cy, 0.0), v(0.055, 0.075, 0.085), IRON);
    let (mz, my) = (-0.55f32, 0.30f32);
    let (r1, r2) = (0.15f32, 0.105f32);
    for (y, z, r) in [(cy, 0.0, r1), (my, mz, r2)] {
        k.g.at(place(v(-0.62, y, z), Quat::from_rotation_z(FRAC_PI_2)));
        k.g.lathe(&[Vec2::new(0.0, -0.045), Vec2::new(r + 0.014, -0.045), Vec2::new(r, -0.032), Vec2::new(r, 0.032), Vec2::new(r + 0.014, 0.045), Vec2::new(r * 0.5, 0.045), Vec2::new(r * 0.45, 0.060), Vec2::new(0.0, 0.060)], 16, WORN);
        k.g.home();
    }
    let d = Vec2::new(my - cy, mz);
    let (len, u) = (d.length(), d.normalize());
    let side = Vec2::new(-u.y, u.x);
    let belt = |t: f32| {
        // Two straight stretches and two arcs around the pulleys, `t` goes around.
        let q = t * 4.0;
        let round = |c: Vec2, r: f32, a: f32| c + (side * a.cos() + u * a.sin()) * r;
        match q as i32 {
            0 => round(Vec2::ZERO, r1, PI + (q % 1.0) * PI),
            1 => (side * r1).lerp(d + side * r2, q % 1.0),
            2 => round(d, r2, (q % 1.0) * PI),
            _ => (d - side * r2).lerp(-side * r1, q % 1.0),
        }
    };
    debug_assert!(len > r1 + r2);
    k.g.both(|g| g.grid(28, 1, |t, x| { let p = belt(if t >= 1.0 { 0.0 } else { t }); v(-0.62 + 0.056 * (x - 0.5), cy + p.x * 1.02, p.y * 1.02) }, |_, _, _| RUBBER));
    k.g.at(place(v(-0.20, my, mz), Quat::from_rotation_z(FRAC_PI_2)));
    let mut prof = vec![Vec2::new(0.0, -0.21), Vec2::new(0.13, -0.21), Vec2::new(0.165, -0.17)];
    for i in 0..7 {
        let y = -0.15 + 0.042 * i as f32;
        prof.extend([Vec2::new(0.165, y), Vec2::new(0.190, y + 0.004), Vec2::new(0.190, y + 0.014), Vec2::new(0.165, y + 0.018)]);
    }
    prof.extend([Vec2::new(0.165, 0.18), Vec2::new(0.12, 0.215), Vec2::new(0.034, 0.22), Vec2::new(0.034, 0.36)]);
    k.g.lathe(&prof, 14, ENAMEL.seed(9.0));
    k.g.home();
    k.board(v(-0.20, my + 0.20, mz), v(0.075, 0.035, 0.055), IRON);
    k.board(v(-0.20, 0.065, mz), v(0.22, 0.055, 0.17), IRON);
    // The control panel by the passage: a mushroom button, buttons, a pressure gauge.
    k.slat(v(0.66, 0.50, -1.55), v(0.030, 0.50, 0.030), ENAMEL.seed(1.0));
    k.board(v(0.66, 1.16, -1.55), v(0.085, 0.20, 0.145), ENAMEL.seed(2.0));
    let face = |y: f32, z: f32| place(v(0.746, y, z), Quat::from_rotation_z(-FRAC_PI_2));
    for (y, z, r, h, m) in [(1.23, -1.62, 0.034, 0.045, RED.a), (1.23, -1.54, 0.018, 0.018, glow(Material::new(0.05, 0.50, 0.12, 0.4), 6.0)), (1.23, -1.48, 0.018, 0.018, glow(Material::new(0.70, 0.30, 0.03, 0.4), 6.0)), (1.09, -1.55, 0.062, 0.022, CREAM)] {
        k.g.at(face(y, z));
        k.g.lathe(&[Vec2::new(r * 1.25, -0.002), Vec2::new(r * 1.2, 0.008), Vec2::new(r, 0.010), Vec2::new(r, h), Vec2::new(0.0, h + 0.004)], 12, m);
        k.g.home();
    }
    k.stick(v(0.771, 1.075, -1.57), v(0.771, 1.125, -1.53), Vec2::new(0.003, 0.004), Vec3::X, IRON);
    hose(k, v(0.66, 0.97, -1.60), v(-0.05, my + 0.20, mz), v(0.0, -0.55, 0.10), 0.013, RUBBER);
    // The carriage: a frame, shoes with hooks, a flywheel, a half-sawn log.
    let log = v(-0.12, 1.215, 0.0);
    k.board(v(-0.12, 0.945, 1.75), v(0.36, 0.024, 1.30), WORN);
    for z in [0.75f32, 2.75] {
        k.board(v(-0.43, 1.20, z), v(0.035, 0.27, 0.075), ENAMEL.seed(z));
        k.stick(v(-0.42, 1.46, z), v(-0.16, 1.49, z), Vec2::new(0.024, 0.016), Vec3::Y, WORN);
        k.g.tube(&[v(-0.17, 1.49, z), v(-0.15, 1.445, z)], &[0.018, 0.004], 5, STEEL);
        k.board(v(-0.20, 0.985, z), v(0.24, 0.018, 0.07), WORN);
    }
    let w: Vec<Vec3> = (0..14).map(|i| { let a = i as f32 / 14.0 * TAU; v(-0.52, 1.10 + 0.15 * a.sin(), 1.75 + 0.15 * a.cos()) }).collect();
    ring(&mut k.g, &w, 0.013, 6, RED.a);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.4;
        k.rod(v(-0.52, 1.10, 1.75), v(-0.52, 1.10 + 0.15 * a.sin(), 1.75 + 0.15 * a.cos()), 0.009, 5, WORN);
    }
    k.rod(v(-0.52, 1.10, 1.75), v(-0.36, 1.10, 1.75), 0.020, 7, WORN);
    k.g.log(log + Vec3::Z * 0.30, log + Vec3::Z * 3.25, 0.235, 16, 4, bark_paint(8.0), CUT, true);
    // The kerf and sawn boards on the rollers.
    k.slat(v(cx, 1.215, 0.60), v(0.004, 0.108, 0.310), DARK);
    for (x, y, z, t) in [(-0.10f32, 0.945f32, -1.75f32, 0.0f32), (0.12, 0.945, -1.86, 0.03), (0.0, 1.000, -1.80, -0.05)] {
        k.g.at(turn(v(x, y, z), t));
        k.slat(Vec3::ZERO, v(0.095, 0.025, 1.10), CUT.seed(x + y));
        for s in [-1.0f32, 1.0] {
            k.slat(v(s * 0.098, 0.0, 0.0), v(0.004, 0.024, 1.09), bark_paint(x));
        }
        k.g.home();
    }
    // The extraction: a duct from the blade to the wall and up, clamps at the joints.
    let duct = [v(0.05, 0.62, -0.16), v(-0.18, 0.62, -0.62), v(-0.55, 0.66, -1.16), v(-0.80, 0.95, -1.40), v(-0.84, 1.40, -1.44), v(-0.84, 4.25, -1.44), v(-0.70, 4.52, -1.44), v(-0.20, 4.85, -1.44)];
    k.g.tube(&duct, &[0.15, 0.13, 0.12], 12, ZINC);
    for (c, d) in [(v(-0.84, 1.55, -1.44), Vec3::Y), (v(-0.84, 2.45, -1.44), Vec3::Y), (v(-0.84, 3.35, -1.44), Vec3::Y), (v(-0.84, 4.18, -1.44), Vec3::Y)] {
        k.g.tube(&[c - d * 0.022, c + d * 0.022], &[0.129], 12, WORN);
        k.slat(c + v(-0.09, 0.0, 0.0), v(0.10, 0.016, 0.018), WORN);
    }
    dust(k, v(0.62, -0.02, -0.55), Vec2::new(0.52, 0.95), 0.42);
    dust(k, v(0.10, -0.02, 0.15), Vec2::new(0.42, 0.75), 0.30);
}
/// A workbench with a vice and a tool board. The front towards −Z, the wall behind it at z = 0.55,
/// the length along X.
fn workbench(k: &mut Kit) {
    let w = 1.45;
    for i in 0..4 {
        k.board(v(0.0, 0.90, -0.27 + 0.20 * i as f32), v(w, 0.032, 0.097), PLANK.seed(i as f32 * 2.3 + 1.0));
    }
    for x in [-w + 0.10, 0.10, w - 0.10] {
        for z in [-0.28, 0.42] {
            k.slat(v(x, 0.43, z), v(0.050, 0.44, 0.050), BEAM.seed(x + z));
        }
        k.slat(v(x, 0.80, 0.07), v(0.035, 0.060, 0.33), BEAM.seed(x));
    }
    k.slat(v(0.0, 0.22, 0.07), v(w - 0.10, 0.018, 0.36), PLANK.seed(4.0));
    // Drawers with handles.
    for (i, x) in [-0.92f32, -0.35].into_iter().enumerate() {
        k.board(v(x, 0.76, -0.31), v(0.255, 0.085, 0.020), PLANK.seed(8.0 + i as f32));
        k.g.tube(&[v(x - 0.06, 0.76, -0.33), v(x - 0.05, 0.76, -0.365), v(x + 0.05, 0.76, -0.365), v(x + 0.06, 0.76, -0.33)], &[0.008], 5, IRON);
    }
    // The vice.
    k.g.lathe_at(v(0.95, 0.93, -0.20), &[Vec2::new(0.085, 0.0), Vec2::new(0.085, 0.030), Vec2::new(0.050, 0.045), Vec2::new(0.050, 0.075), Vec2::new(0.0, 0.075)], 12, ENAMEL);
    k.board(v(0.95, 1.055, -0.14), v(0.080, 0.055, 0.065), ENAMEL.seed(1.0));
    k.board(v(0.95, 1.055, -0.335), v(0.080, 0.055, 0.030), ENAMEL.seed(2.0));
    k.slat(v(0.95, 1.098, -0.212), v(0.082, 0.020, 0.008), STEEL);
    k.slat(v(0.95, 1.098, -0.300), v(0.082, 0.020, 0.008), STEEL);
    k.rod(v(0.95, 1.040, -0.10), v(0.95, 1.040, -0.46), 0.017, 8, STEEL);
    k.rod(v(0.85, 1.075, -0.445), v(1.05, 1.005, -0.445), 0.008, 5, STEEL);
    // On the bench: a plane, tins, an oil can, offcuts, shavings.
    k.board(v(0.20, 0.965, -0.05), v(0.150, 0.032, 0.035), CUT.seed(3.0));
    k.stick(v(0.22, 0.985, -0.05), v(0.27, 1.045, -0.05), Vec2::new(0.022, 0.006), Vec3::Z, STEEL);
    k.g.tube(&[v(0.09, 0.99, -0.05), v(0.09, 1.035, -0.05)], &[0.012, 0.018], 7, RED.a);
    for (x, z, r, h, m) in [(-0.62f32, 0.20f32, 0.060f32, 0.15f32, RED.a), (-0.46, 0.25, 0.048, 0.11, ORANGE), (-0.78, 0.26, 0.052, 0.18, TEAL.b), (-0.32, 0.18, 0.042, 0.09, CREAM)] {
        k.g.lathe_at(v(x, 0.932, z), &[Vec2::new(r, 0.0), Vec2::new(r, h), Vec2::new(r * 0.92, h + 0.004), Vec2::new(r * 0.90, h - 0.012), Vec2::new(0.0, h - 0.012)], 12, m);
    }
    k.g.lathe_at(v(-0.05, 0.932, 0.22), &[Vec2::new(0.050, 0.0), Vec2::new(0.050, 0.055), Vec2::new(0.010, 0.105), Vec2::new(0.008, 0.20), Vec2::new(0.0, 0.20)], 12, BRASS);
    k.slat(v(-0.95, 0.950, -0.08), v(0.22, 0.018, 0.060), CUT.seed(5.0));
    dust(k, v(0.30, 0.925, -0.16), Vec2::new(0.20, 0.10), 0.05);
    // Under the bench a crate, a can and a chopping block.
    k.board(v(-0.70, 0.36, 0.05), v(0.28, 0.115, 0.20), PLANK.seed(12.0));
    k.g.lathe_at(v(0.05, 0.24, 0.05), &[Vec2::new(0.115, 0.0), Vec2::new(0.115, 0.25), Vec2::new(0.055, 0.33), Vec2::new(0.055, 0.37), Vec2::new(0.0, 0.37)], 14, ZINC);
    k.g.log(v(0.62, 0.24, 0.08), v(0.62, 0.52, 0.08), 0.13, 11, 1, bark_paint(3.0), CUT, true);
    // The tool board.
    for i in 0..5 {
        k.slat(v(0.0, 1.42 + 0.215 * i as f32, 0.515), v(w, 0.103, 0.014), PLANK.seed(20.0 + i as f32 * 1.7));
    }
    let z = 0.480;
    let hook = |k: &mut Kit, x: f32, y: f32| k.g.tube(&[v(x, y, 0.505), v(x, y, 0.455), v(x, y + 0.018, 0.450)], &[0.005], 4, IRON);
    // Hand saws.
    for (x, y, t) in [(-1.02f32, 2.10f32, -0.06f32), (-1.00, 1.82, 0.03)] {
        mount(k, place(v(x, y, z), Quat::from_rotation_z(t)), |k| {
            let mut p = vec![v(0.30, 0.050, 0.0), v(0.30, 0.012, 0.0)];
            p.extend((0..=36).map(|i| v(0.30 - 0.60 * i as f32 / 36.0, if i % 2 == 0 { -0.058 } else { -0.046 }, 0.0)));
            p.push(v(-0.30, 0.060, 0.0));
            plate(k, v(0.0, 0.0, 0.0), &p, STEEL);
            k.board(v(-0.355, 0.0, 0.0), v(0.026, 0.078, 0.014), CUT.seed(x));
            k.board(v(-0.42, -0.005, 0.0), v(0.020, 0.062, 0.014), CUT.seed(x + 1.0));
            for y in [-0.066, 0.066] {
                k.board(v(-0.39, y, 0.0), v(0.050, 0.015, 0.013), CUT.seed(y));
            }
        });
        hook(k, x - 0.25, y + 0.03);
        hook(k, x + 0.20, y + 0.03);
    }
    // An axe, a hammer, spanners by size.
    k.g.tube(&[v(-0.38, 2.30, z), v(-0.375, 2.00, z), v(-0.395, 1.70, z), v(-0.385, 1.62, z)], &[0.015, 0.014, 0.016, 0.019], 7, CUT.seed(4.0));
    plate(k, v(-0.31, 2.235, z), &[v(-0.42, 2.275, z), v(-0.42, 2.20, z), v(-0.32, 2.195, z), v(-0.225, 2.135, z), v(-0.215, 2.235, z), v(-0.235, 2.330, z), v(-0.32, 2.275, z)], WORN);
    k.board(v(-0.385, 2.237, z), v(0.036, 0.038, 0.020), WORN);
    k.g.tube(&[v(-0.10, 2.28, z), v(-0.10, 1.95, z)], &[0.012, 0.015], 7, CUT.seed(7.0));
    k.board(v(-0.10, 2.26, z), v(0.070, 0.022, 0.020), IRON);
    for i in 0..5 {
        let (x, l) = (0.10 + 0.085 * i as f32, 0.13 + 0.028 * i as f32);
        k.slat(v(x, 2.30 - l, z), v(0.009, l, 0.006), STEEL);
        for y in [2.30, 2.30 - 2.0 * l] {
            spot(k, place(v(x, y, z), Quat::from_rotation_x(-FRAC_PI_2)), |k| k.g.both(|g| g.lathe(&[Vec2::new(0.022, -0.007), Vec2::new(0.022, 0.007), Vec2::new(0.010, 0.007)], 8, STEEL)));
        }
        hook(k, x, 2.32);
    }
    // A coil of rope and a bow saw.
    for i in 0..4 {
        let r = 0.135 - 0.010 * (i % 2) as f32;
        let p: Vec<Vec3> = (0..16).map(|j| { let a = j as f32 / 16.0 * TAU; v(0.86 + a.sin() * r, 2.09 + a.cos() * r * 1.15, z - 0.012 * i as f32) }).collect();
        ring(&mut k.g, &p, 0.012, 5, Paint::new(Material::new(0.34, 0.23, 0.12, 0.9), Material::new(0.46, 0.33, 0.19, 0.9), v(40.0, 40.0, 40.0)));
    }
    hook(k, 0.86, 2.235);
    k.g.tube(&[v(1.10, 1.66, z), v(1.11, 1.98, z), v(1.17, 2.10, z), v(1.30, 2.10, z), v(1.36, 1.98, z), v(1.37, 1.66, z)], &[0.013], 7, ORANGE);
    k.slat(v(1.235, 1.665, z), v(0.135, 0.012, 0.003), STEEL);
}
/// A two-man saw on the wall: a curved blade with large teeth, handles.
fn long_saw(k: &mut Kit) {
    let n = 60;
    let mut p: Vec<Vec3> = (0..=n).map(|i| { let t = 2.0 * i as f32 / n as f32 - 1.0; v(0.92 * t, -0.115 * (1.0 - t * t) - 0.045 + if i % 2 == 0 { -0.022 } else { 0.004 }, 0.0) }).collect();
    p.extend((0..=10).rev().map(|i| { let t = 2.0 * i as f32 / 10.0 - 1.0; v(0.92 * t, 0.055 + 0.015 * (1.0 - t * t), 0.0) }));
    plate(k, Vec3::ZERO, &p, Paint::new(WORN, STEEL, v(6.0, 6.0, 6.0)));
    for s in [-1.0f32, 1.0] {
        k.g.tube(&[v(s * 0.93, -0.03, 0.0), v(s * 0.94, 0.12, 0.0), v(s * 0.94, 0.24, 0.0)], &[0.017, 0.022, 0.018], 8, CUT.seed(s));
    }
}
/// A cast-iron stove with a pipe: heat glows through the slots of its door. The pipe goes up to
/// `top`.
fn stove(k: &mut Kit, top: f32) {
    let iron = Paint::new(Material::new(0.030, 0.028, 0.028, 0.50), Material::new(0.060, 0.050, 0.046, 0.55), v(7.0, 7.0, 7.0));
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2 + PI / 4.0;
        k.g.tube(&[v(a.cos() * 0.20, 0.17, a.sin() * 0.20), v(a.cos() * 0.29, 0.09, a.sin() * 0.29), v(a.cos() * 0.27, 0.0, a.sin() * 0.27)], &[0.030, 0.020, 0.026], 6, iron);
    }
    let p = [(0.0, 0.14), (0.25, 0.16), (0.27, 0.22), (0.235, 0.26), (0.27, 0.36), (0.305, 0.48), (0.315, 0.58), (0.295, 0.70), (0.250, 0.80), (0.285, 0.82), (0.290, 0.855), (0.20, 0.87), (0.0, 0.875)];
    k.g.lathe(&p.map(|(r, y)| Vec2::new(r, y)), 20, iron);
    k.slat(v(0.0, 0.17, -0.34), v(0.16, 0.010, 0.09), iron);
    // The door: hinges, a latch, slots with embers behind them.
    mount(k, place(v(0.0, 0.50, -0.300), Quat::from_rotation_x(0.10)), |k| {
        k.board(v(0.0, 0.0, -0.012), v(0.135, 0.120, 0.022), iron.seed(3.0));
        for i in 0..4 {
            k.slat(v(0.0, -0.066 + 0.044 * i as f32, -0.0345), v(0.090, 0.009, 0.0012), glow(Material::new(0.80, 0.20, 0.030, 0.6), 13.0));
        }
        for y in [-0.07, 0.07] {
            k.rod(v(-0.145, y - 0.022, -0.02), v(-0.145, y + 0.022, -0.02), 0.013, 6, iron);
        }
        k.g.tube(&[v(0.125, 0.0, -0.034), v(0.150, 0.0, -0.065), v(0.150, -0.050, -0.070)], &[0.009], 6, BRASS);
    });
    // A pipe with an elbow, a damper and clamps.
    k.g.tube(&[v(0.0, 0.86, 0.10), v(0.0, 1.55, 0.10), v(0.0, 1.70, 0.13), v(0.0, 1.85, 0.16), v(0.0, top, 0.16)], &[0.070], 12, iron);
    for y in [0.90, 1.50, 2.30, 3.30] {
        let z = if y < 1.6 { 0.10 } else { 0.16 };
        k.g.tube(&[v(0.0, y - 0.018, z), v(0.0, y + 0.018, z)], &[0.077], 12, WORN);
    }
    // A kettle.
    k.g.lathe_at(v(-0.05, 0.875, -0.12), &[Vec2::new(0.085, 0.0), Vec2::new(0.098, 0.030), Vec2::new(0.090, 0.085), Vec2::new(0.050, 0.120), Vec2::new(0.014, 0.125), Vec2::new(0.016, 0.145), Vec2::new(0.0, 0.150)], 14, ENAMEL.b);
    k.g.tube(&[v(-0.130, 0.925, -0.15), v(-0.175, 0.950, -0.165), v(-0.195, 0.990, -0.172)], &[0.020, 0.013, 0.010], 6, ENAMEL.b);
    k.g.tube(&[v(0.03, 0.970, -0.10), v(0.02, 1.055, -0.105), v(-0.05, 1.080, -0.12), v(-0.12, 1.055, -0.135), v(-0.13, 0.970, -0.14)], &[0.007], 5, IRON);
}
/// A woodpile in a box and a stool by the stove.
fn firewood(k: &mut Kit) {
    for x in [-0.42f32, 0.42] {
        k.slat(v(x, 0.30, 0.0), v(0.022, 0.30, 0.20), PLANK.seed(x));
    }
    k.slat(v(0.0, 0.03, 0.0), v(0.42, 0.025, 0.20), PLANK);
    for j in 0..5 {
        for i in 0..6 - (j % 2) {
            let h = hash1((i * 5 + j * 13) as f32);
            let r = 0.062 + 0.012 * h;
            let c = v(-0.335 + 0.134 * i as f32 + 0.067 * (j % 2) as f32, 0.115 + 0.112 * j as f32, 0.02 * h);
            // A split log: a wedge with bark on the outside.
            let a0 = h * TAU;
            let q: Vec<Vec3> = (0..5).map(|e| { let a = a0 + e as f32 / 5.0 * PI * 1.1; v(c.x + a.cos() * r, c.y + a.sin() * r, 0.0) }).collect();
            let (f, b) = (v(0.0, 0.0, -0.19 - 0.03 * h), v(0.0, 0.0, 0.19));
            for e in 0..5 {
                let n = (e + 1) % 5;
                let m = if e < 4 { bark_paint(h) } else { CUT.seed(h) };
                k.g.poly(&[q[n] + f, q[n] + b, q[e] + b, q[e] + f], m);
            }
            k.g.poly(&[q[4] + f, q[3] + f, q[2] + f, q[1] + f, q[0] + f], CUT.seed(h * 7.0));
        }
    }
}
/// The hoist on its beam: an I-beam along Z under the trusses, a trolley, a chain, tongs above the
/// logs.
fn hoist(k: &mut Kit, y: f32, half: f32, at: f32, low: f32) {
    k.slat(v(0.0, y, 0.0), v(0.010, 0.085, half), ORANGE);
    for s in [-1.0f32, 1.0] {
        k.slat(v(0.0, y + s * 0.085, 0.0), v(0.062, 0.010, half), ORANGE);
    }
    for s in [-1.0f32, 1.0] {
        k.board(v(s * 0.085, y - 0.07, at), v(0.012, 0.12, 0.13), IRON);
        for z in [-0.07, 0.07] {
            k.rod(v(s * 0.095, y - 0.045, at + z), v(s * 0.020, y - 0.045, at + z), 0.032, 10, WORN);
        }
    }
    k.rod(v(-0.095, y - 0.17, at), v(0.095, y - 0.17, at), 0.018, 7, STEEL);
    k.g.at(place(v(-0.09, y - 0.30, at), Quat::from_rotation_z(-FRAC_PI_2)));
    k.g.lathe(&[Vec2::new(0.0, 0.0), Vec2::new(0.10, 0.0), Vec2::new(0.115, 0.02), Vec2::new(0.115, 0.15), Vec2::new(0.09, 0.18), Vec2::new(0.0, 0.18)], 14, AMBER);
    k.g.home();
    // A chain of links, every other one turned.
    let chain = |k: &mut Kit, x: f32, a: f32, b: f32| {
        let n = ((a - b) / 0.075).round() as usize;
        for i in 0..n {
            let c = v(x, a - 0.075 * (i as f32 + 0.5), at);
            let e = if i % 2 == 0 { Vec3::X } else { Vec3::Z };
            let p: Vec<Vec3> = (0..6).map(|j| { let q = j as f32 / 6.0 * TAU; c + e * (q.sin() * 0.022) + Vec3::Y * (q.cos() * 0.048) }).collect();
            ring(&mut k.g, &p, 0.0075, 4, WORN);
        }
    };
    chain(k, 0.0, y - 0.40, low + 0.30);
    chain(k, 0.105, y - 0.36, low + 0.75);
    k.g.tube(&[v(0.0, low + 0.31, at), v(0.0, low + 0.24, at), v(0.045, low + 0.20, at), v(0.055, low + 0.15, at), v(0.0, low + 0.11, at), v(-0.045, low + 0.14, at)], &[0.020, 0.018, 0.018, 0.017, 0.016, 0.008], 7, AMBER);
    for s in [-1.0f32, 1.0] {
        k.g.tube(&[v(-s * 0.10, low + 0.16, at), v(0.0, low + 0.03, at + s * 0.012), v(s * 0.25, low - 0.14, at), v(s * 0.29, low - 0.34, at), v(s * 0.19, low - 0.50, at)], &[0.014, 0.022, 0.022, 0.020, 0.007], 7, IRON);
    }
}
/// A window from inside: frame, glazing bars, glass with dusk behind it. Faces −Z.
fn inner_window(k: &mut Kit, seed: f32) {
    let (w, h) = (0.52, 0.56);
    k.g.poly(&[v(w, -h, -0.012), v(-w, -h, -0.012), v(-w, h, -0.012), v(w, h, -0.012)], Paint::new(Material::new(0.20, 0.13, 0.15, 0.10), Material::new(0.30, 0.19, 0.17, 0.22), v(3.0, 2.0, 3.0)).seed(seed));
    for x in [-w, 0.0, w] {
        k.slat(v(x, 0.0, -0.030), v(if x == 0.0 { 0.018 } else { 0.050 }, h + 0.05, 0.028), TRIM.seed(x + seed));
    }
    for y in [-h, 0.08, h] {
        k.slat(v(0.0, y, -0.030), v(w + 0.05, if y == 0.08 { 0.018 } else { 0.050 }, 0.030), TRIM.seed(y + seed));
    }
    k.board(v(0.0, -h - 0.065, -0.085), v(w + 0.11, 0.020, 0.085), TRIM.seed(seed + 3.0));
}

/// The whole inside of the hall: `hx`, `hz` are half sizes of the log walls, `roof` the height of
/// the slope above X.
pub fn mill(k: &mut Kit, hx: f32, hz: f32, roof: impl Fn(f32) -> f32) {
    let wall = hx - 0.16;
    // On the left (−X) the saw and the workbench, on the right the hoist above the logs, boards,
    // the stove.
    mount(k, turn(v(-3.72, FLOOR, 0.9), 0.0), saw);
    mount(k, turn(v(-wall + 0.56, FLOOR, -5.1), -FRAC_PI_2), workbench);
    mount(k, turn(v(-wall + 0.05, 3.10, -5.1), -FRAC_PI_2), long_saw);
    mount(k, turn(v(-wall + 0.05, 3.18, 1.7), -FRAC_PI_2), |k| {
        k.board(v(0.0, 0.0, 0.0), v(0.80, 0.19, 0.018), AMBER);
        for s in [-1.0f32, 1.0] {
            k.slat(v(0.0, s * 0.165, -0.020), v(0.78, 0.008, 0.008), IRON);
        }
        for x in [-0.42, 0.0, 0.42] {
            drawing(k, CARE, v(x, 0.0, -0.034), 0.26, IRON);
        }
    });
    mount(k, turn(v(4.12, FLOOR, -7.55), FRAC_PI_2), |k| stove(k, roof(4.2) - FLOOR + 0.45));
    mount(k, turn(v(4.52, FLOOR, -6.55), FRAC_PI_2), firewood);
    // Boards on spacers.
    for (x, z, rows, long) in [(3.80f32, -3.9f32, 7, 1.75f32), (3.86, -0.35, 4, 1.45)] {
        for e in [-0.72f32, 0.0, 0.72] {
            k.slat(v(x, FLOOR + 0.045, z + e * long), v(0.60, 0.045, 0.05), BEAM.seed(e + z));
        }
        for j in 0..rows {
            for i in 0..4 {
                let h = hash1((i + j * 4) as f32 * 1.3 + z);
                if j + 1 == rows && h > 0.55 {
                    continue;
                }
                k.slat(v(x + 0.29 * (i as f32 - 1.5), FLOOR + 0.122 + 0.088 * j as f32, z + 0.18 * (h - 0.5)), v(0.138, 0.029, long * (0.95 + 0.05 * h)), CUT.seed(h * 9.0));
            }
            if j + 1 < rows {
                for e in [-0.6f32, 0.6] {
                    k.slat(v(x, FLOOR + 0.166 + 0.088 * j as f32, z + e * long), v(0.58, 0.014, 0.022), PLANK.seed(j as f32));
                }
            }
        }
    }
    // Logs in steel stands.
    for (i, (x, y)) in [(3.30f32, 0.30f32), (3.88, 0.30), (4.46, 0.30), (3.59, 0.80), (4.17, 0.80)].into_iter().enumerate() {
        let h = hash1(i as f32 * 3.1);
        k.g.log(v(x, FLOOR + y, 2.3 + 0.25 * h), v(x, FLOOR + y, 6.5 + 0.3 * h), 0.265 + 0.02 * h, 14, 4, bark_paint(x + y), CUT.seed(x), true);
    }
    for z in [3.0, 5.8] {
        k.board(v(3.88, FLOOR + 0.02, z), v(0.94, 0.022, 0.05), IRON);
        for x in [2.96, 4.76] {
            k.board(v(x, FLOOR + 0.52, z), v(0.026, 0.52, 0.045), ORANGE);
        }
    }
    mount(k, turn(v(3.88, 0.0, 0.0), 0.0), |k| hoist(k, 4.46, 7.9, 4.4, 1.95));
    // Frame posts, purlins under the slopes, windows from inside.
    for s in [-1.0f32, 1.0] {
        for z in [-6.8, -3.4, 0.0, 3.4, 6.8] {
            k.board(v(s * (wall - 0.055), 2.35, z), v(0.055, 2.25, 0.075), BEAM.seed(z + s));
        }
        for x in [1.3, 2.7, 4.1] {
            k.slat(v(s * x, roof(x) - 0.20, 0.0), v(0.055, 0.075, hz - 0.1), BEAM.seed(x * s));
        }
        for z in [-6.0, -2.0, 2.0, 6.0] {
            // No window shows behind the tool board and the stovepipe.
            if s > 0.0 || z > -3.0 {
                mount(k, turn(v(s * (wall - 0.024), 2.10, z), s * FRAC_PI_2), |k| inner_window(k, z + s));
            }
        }
    }
    // Pike poles and a shovel by the gate, a fire extinguisher, a bucket of sawdust.
    for (z, t) in [(7.55f32, 0.10f32), (7.75, 0.14)] {
        k.g.tube(&[v(-wall + 0.32, FLOOR, z), v(-wall + 0.03, FLOOR + 2.05, z + t)], &[0.017], 7, CUT.seed(z));
        k.g.tube(&[v(-wall + 0.33, FLOOR + 0.02, z), v(-wall + 0.40, FLOOR + 0.30, z), v(-wall + 0.45, FLOOR + 0.16, z)], &[0.012, 0.010, 0.003], 6, IRON);
    }
    k.g.lathe_at(v(-wall + 0.16, FLOOR + 0.92, 8.35), &[Vec2::new(0.0, 0.0), Vec2::new(0.075, 0.0), Vec2::new(0.075, 0.40), Vec2::new(0.030, 0.47), Vec2::new(0.030, 0.52), Vec2::new(0.0, 0.52)], 14, Material::new(0.42, 0.030, 0.020, 0.32));
    k.g.tube(&[v(-wall + 0.16, FLOOR + 1.43, 8.35), v(-wall + 0.24, FLOOR + 1.45, 8.33), v(-wall + 0.27, FLOOR + 1.20, 8.33)], &[0.010], 5, RUBBER);
    k.g.both(|g| g.lathe_at(v(-3.05, FLOOR, 5.10), &[Vec2::new(0.11, 0.0), Vec2::new(0.15, 0.27), Vec2::new(0.158, 0.275), Vec2::new(0.150, 0.262), Vec2::new(0.146, 0.24)], 14, ZINC));
    dust(k, v(-3.05, FLOOR + 0.20, 5.10), Vec2::new(0.125, 0.125), 0.10);
}
