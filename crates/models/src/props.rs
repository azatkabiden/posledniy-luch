//! Props on the slope and in the village. The origin is on the snow, the front towards −Z.
use crate::{
    geo::{Paint, hash1, lerp},
    house,
    kit::*,
    mesher::{polygonize, simplify},
    sdf::*,
};
use core3d::{mesh::*, noise::noise3, scene::*};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PROP_KINDS: [PropKind; 21] = {
    use PropKind::*;
    [
        CabinSmall, CabinLarge, Chapel, LampPost, LiftPylon, LiftChair, LiftStation, RockA, RockB, RockC, FallenLog, Stump, FencePost, TrailSign, Bench, WoodPile, FirePit,
        SkiRack, Snowman, Barrel, Bridge,
    ]
};

/// The model of a prop. `lod`: 0 up close, 1 from afar.
pub fn prop(kind: PropKind, lod: u8) -> MeshData {
    let lod = lod.min(1);
    match kind {
        PropKind::CabinSmall => house::cabin_small(lod),
        PropKind::CabinLarge => house::cabin_large(lod),
        PropKind::Chapel => house::chapel(lod),
        PropKind::LiftStation => house::station(lod),
        PropKind::LampPost => lamp_post(lod),
        PropKind::LiftPylon => pylon(lod),
        PropKind::LiftChair => chair(lod),
        PropKind::RockA => rock(0, lod),
        PropKind::RockB => rock(1, lod),
        PropKind::RockC => rock(2, lod),
        PropKind::FallenLog => fallen_log(lod),
        PropKind::Stump => stump(lod),
        PropKind::FencePost => fence(lod),
        PropKind::TrailSign => sign(lod),
        PropKind::Bench => bench(lod),
        PropKind::WoodPile => wood_pile(lod),
        PropKind::FirePit => fire_pit(lod),
        PropKind::SkiRack => ski_rack(lod),
        PropKind::Snowman => snowman(lod),
        PropKind::Barrel => barrel(lod),
        PropKind::Bridge => bridge(lod),
    }
}

/// A stroke font: a digit is polylines in a 0.6 × 1 cell.
fn glyph(c: char) -> Drawing {
    match c {
        '7' => &[&[(0.0, 1.0), (0.58, 1.0), (0.22, 0.0)]],
        '0' => &[&[(0.16, 0.0), (0.0, 0.18), (0.0, 0.82), (0.16, 1.0), (0.44, 1.0), (0.60, 0.82), (0.60, 0.18), (0.44, 0.0), (0.16, 0.0)]],
        _ => &[],
    }
}
/// A drawing instead of words: the same in any language. Strokes are in shares of the height from
/// the middle, like letters.
pub type Drawing = &'static [&'static [(f32, f32)]];
/// A house with a chimney and a door.
const HOME: Drawing = &[&[(-0.62, 0.02), (0.0, 0.52), (0.62, 0.02)], &[(-0.44, 0.12), (-0.44, -0.48), (0.44, -0.48), (0.44, 0.12)], &[(-0.10, -0.48), (-0.10, -0.12), (0.14, -0.12), (0.14, -0.48)], &[(0.34, 0.26), (0.34, 0.54)]];
/// A fir.
const FIR: Drawing = &[&[(-0.24, 0.12), (0.0, 0.54), (0.24, 0.12), (-0.24, 0.12)], &[(-0.40, -0.28), (0.0, 0.12), (0.40, -0.28), (-0.40, -0.28)], &[(0.0, -0.28), (0.0, -0.54)]];
/// Two tracks winding down.
const TRACKS: Drawing = &[
    &[(-0.95, 0.10), (-0.66, 0.32), (-0.34, 0.26), (-0.04, 0.0), (0.26, -0.22), (0.58, -0.16), (0.88, 0.12)],
    &[(-0.95, -0.22), (-0.66, 0.0), (-0.34, -0.06), (-0.04, -0.32), (0.26, -0.54), (0.58, -0.48), (0.88, -0.20)],
];
/// A gondola on a cable.
pub const GONDOLA: Drawing = &[
    &[(-1.9, 0.38), (1.9, 0.60)], &[(0.0, 0.49), (0.0, 0.22)], &[(-0.44, 0.22), (0.44, 0.22), (0.54, 0.08), (0.54, -0.42), (0.42, -0.54), (-0.42, -0.54), (-0.54, -0.42), (-0.54, 0.08), (-0.44, 0.22)],
    &[(-0.54, -0.18), (0.54, -0.18)], &[(0.0, 0.22), (0.0, -0.18)],
];
/// A saw blade with teeth and a hole.
pub const SAW: Drawing = &[
    &[
        (0.54, 0.0), (0.37, 0.10), (0.47, 0.27), (0.27, 0.27), (0.27, 0.47), (0.10, 0.37), (0.0, 0.54), (-0.10, 0.37), (-0.27, 0.47), (-0.27, 0.27), (-0.47, 0.27), (-0.37, 0.10), (-0.54, 0.0),
        (-0.37, -0.10), (-0.47, -0.27), (-0.27, -0.27), (-0.27, -0.47), (-0.10, -0.37), (0.0, -0.54), (0.10, -0.37), (0.27, -0.47), (0.27, -0.27), (0.47, -0.27), (0.37, -0.10), (0.54, 0.0),
    ],
    &[(0.10, 0.0), (0.0, 0.10), (-0.10, 0.0), (0.0, -0.10), (0.10, 0.0)],
];
/// A log with its end showing.
pub const TIMBER: Drawing = &[&[(-0.98, 0.26), (0.72, 0.26), (0.92, 0.14), (0.98, 0.0), (0.92, -0.14), (0.72, -0.26), (-0.98, -0.26)], &[(-0.98, 0.26), (-1.16, 0.10), (-1.16, -0.10), (-0.98, -0.26), (-0.82, -0.10), (-0.82, 0.10), (-0.98, 0.26)], &[(-0.52, 0.06), (0.42, 0.06)]];
/// Caution: an exclamation mark in a triangle.
pub const CARE: Drawing = &[&[(-0.62, -0.50), (0.0, 0.54), (0.62, -0.50), (-0.62, -0.50)], &[(0.0, 0.18), (0.0, -0.16)], &[(0.0, -0.30), (0.0, -0.33)]];
/// A snow leopard's track.
pub const PAW: Drawing = &[
    &[(-0.26, -0.44), (-0.32, -0.20), (0.0, 0.02), (0.32, -0.20), (0.26, -0.44), (0.0, -0.34), (-0.26, -0.44)],
    &[(-0.46, 0.0), (-0.40, 0.16)], &[(-0.18, 0.26), (-0.15, 0.44)], &[(0.18, 0.26), (0.15, 0.44)], &[(0.46, 0.0), (0.40, 0.16)],
];

/// A drawing of height `h` centred at `c`, visible from the −Z side.
pub fn drawing(k: &mut Kit, d: Drawing, c: Vec3, h: f32, m: Material) {
    strokes(k, d, Vec2::ZERO, c, h, m);
}
fn strokes(k: &mut Kit, lines: Drawing, at: Vec2, c: Vec3, h: f32, m: Material) {
    let w = 0.075 * h;
    for e in lines.iter().flat_map(|l| l.windows(2)) {
        let p = |q: (f32, f32)| at + Vec2::new(q.0, q.1) * h;
        let (a, b) = (p(e[0]), p(e[1]));
        let d = (b - a).normalize() * w;
        let (a, b, s) = (a - d * 0.4, b + d * 0.4, d.perp());
        k.g.both(|g| g.poly(&[a - s, b - s, b + s, a + s].map(|q| v(c.x - q.x, c.y + q.y, c.z)), m));
    }
}
/// Lettering centred at `c`, letter height `h`, read from the −Z side. Numbers only: the game writes no words on
/// the slope.
pub fn text(k: &mut Kit, s: &str, c: Vec3, h: f32, m: Material) {
    let adv = 0.84 * h;
    let n = s.chars().count() as f32;
    for (i, ch) in s.chars().enumerate() {
        let x0 = (i as f32 - n * 0.5) * adv + 0.12 * h;
        strokes(k, glyph(ch), Vec2::new(x0, -0.5 * h), c, h, m);
    }
}

fn lamp_post(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (px, gy) = (LAMP_POLE_OFFSET, LAMP_GLASS_HEIGHT);
    let near = k.near();
    // The post: a peeled log, slightly uneven.
    let segs = k.pick(9, 2);
    let path: Vec<Vec3> = (0..=segs).map(|i| { let y = -0.25 + (gy + 0.40 + 0.25) * i as f32 / segs as f32; v(px + 0.006 * (y * 2.7).sin(), y, 0.006 * (y * 2.1).cos()) }).collect();
    let wood = Paint::new(Material::new(0.105, 0.052, 0.027, 0.72), Material::new(0.215, 0.115, 0.060, 0.72), v(16.0, 3.0, 16.0));
    k.g.tube_with(&path, |i, a| 0.060 - 0.0012 * i as f32 + 0.004 * (hash1(i as f32 * 2.0 + (a * 10.0).round()) - 0.5), k.pick(10, 5), |_, p| wood.at(p), None);
    // An iron shoe and clamps.
    k.g.at(turn(v(px, 0.0, 0.0), 0.0));
    let n = k.pick(12, 5);
    k.g.both(|g| g.lathe(&[Vec2::new(0.092, 0.0), Vec2::new(0.086, 0.20), Vec2::new(0.070, 0.225), Vec2::new(0.056, 0.225)], n, IRON));
    for y in [gy + 0.14, gy + 0.385] {
        k.g.both(|g| g.lathe(&[Vec2::new(0.045, y - 0.022), Vec2::new(0.064, y - 0.020), Vec2::new(0.064, y + 0.020), Vec2::new(0.045, y + 0.022)], n, IRON));
    }
    k.g.home();
    // A bracket with a brace and a scroll.
    let arm = v(-0.05, gy + 0.375, 0.0);
    let root = v(px, gy + 0.315, 0.0);
    k.beam(root, arm, Vec2::new(0.020, 0.026), Vec3::Y, IRON);
    if near {
        let curl: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v(px - 0.055 - 0.26 * t, gy + 0.14 + 0.20 * t.powf(0.6), 0.0) }).collect();
        k.g.tube(&curl, &[0.012], 5, IRON);
        let swirl: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 * 0.62; let r = 0.050 * (1.0 - i as f32 * 0.075); v(px - 0.115 + a.cos() * r, gy + 0.262 + a.sin() * r, 0.0) }).collect();
        k.g.tube(&swirl, &[0.008], 4, IRON);
        k.ball(arm, 0.030, 8, IRON);
        // The hook for the fairy lights.
        let h = v(0.0, gy, 0.0) + GARLAND_ANCHOR;
        k.g.tube(&[h + v(0.0, 0.0, -0.075), h + v(0.0, 0.012, 0.0), h + v(0.0, 0.0, 0.075)], &[0.010], 5, IRON);
    }
    // The lantern: glass, uprights, lid, bottom, ring.
    k.g.at(turn(v(0.0, gy, 0.0), 0.0));
    let glass = |k: f32| glow(Material::new(0.335 * k.sqrt(), 0.170 * k, 0.056 * k * k, 0.35), 16.0);
    if near {
        // The glass is brighter near the flame: four faces with vertices down the centre.
        for f in 0..4 {
            k.g.at(turn(v(0.0, gy, 0.0), f as f32 * FRAC_PI_2));
            k.g.both(|g| g.grid(4, 3, |a, b| v((b * 2.0 - 1.0) * 0.092, (a * 2.0 - 1.0) * 0.145, -0.092), |_, _, p| glass(0.55 + 0.75 * (-(p.x * p.x * 90.0 + (p.y + 0.02).powi(2) * 60.0)).exp())));
        }
        k.g.at(turn(v(0.0, gy, 0.0), 0.0));
    } else {
        k.slat(Vec3::ZERO, v(0.092, 0.145, 0.092), glass(1.0));
    }
    let cap = |k: &mut Kit, y: f32, h: f32, r: f32| k.board(v(0.0, y, 0.0), v(r, h, r), BRASS);
    cap(&mut k, 0.160, 0.014, 0.138);
    cap(&mut k, -0.160, 0.014, 0.118);
    if near {
        cap(&mut k, -0.186, 0.012, 0.085);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            k.slat(v(x * 0.100, 0.0, z * 0.100), v(0.011, 0.150, 0.011), BRASS);
        }
        for f in 0..4 {
            k.g.at(turn(v(0.0, gy, 0.0), f as f32 * FRAC_PI_2));
            k.slat(v(0.0, 0.0, -0.098), v(0.005, 0.146, 0.004), BRASS);
            k.slat(v(0.0, 0.045, -0.098), v(0.092, 0.005, 0.004), BRASS);
        }
        k.g.at(turn(v(0.0, gy, 0.0), PI * 0.25));
        k.g.lathe(&[Vec2::new(0.178, 0.172), Vec2::new(0.060, 0.235), Vec2::new(0.040, 0.240), Vec2::new(0.040, 0.268), Vec2::new(0.0, 0.275)], 4, BRASS);
        k.g.at(turn(v(0.0, gy, 0.0), 0.0));
        let ring: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; v(0.034 * a.sin(), 0.300 + 0.034 * a.cos(), 0.0) }).collect();
        k.g.tube(&ring, &[0.007], 4, BRASS);
        k.g.tube(&[v(0.0, 0.33, 0.0), v(-0.03, 0.365, 0.0)], &[0.008], 4, IRON);
        k.ball(v(0.0, -0.212, 0.0), 0.020, 6, BRASS);
    }
    // Snow: on the lid, on the post and along the bracket.
    k.pillow(v(0.0, 0.172, 0.0), 0.142, 0.142, 0.085, 4, 4);
    if near {
        k.icicles(v(-0.135, 0.15, -0.137), v(0.135, 0.15, -0.137), 5, 0.10);
    }
    k.g.home();
    k.hat(v(px, gy + 0.395, 0.0), 0.092, 0.115);
    k.cornice(v(px - 0.06, gy + 0.345, 0.0), v(0.04, gy + 0.395, 0.0), 0.028, 0.035, 5);
    // A drift at the base.
    let m = k.pick(14, 6);
    let base: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; v(px + 0.085 * a.cos(), 0.0, 0.085 * a.sin()) }).collect();
    k.drift(&base, |_| 0.11, 0.42);
    k.done(0.5, true)
}

fn pylon(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    let green = Paint::new(Material::new(0.055, 0.090, 0.080, 0.48), Material::new(0.085, 0.130, 0.112, 0.48), v(3.0, 1.2, 3.0));
    let zinc = Material::new(0.20, 0.20, 0.205, 0.42);
    let (top, gauge) = (9.0, 2.0);
    k.board(v(0.0, 0.10, 0.0), v(0.62, 0.28, 0.62), STONE);
    k.pillow(v(0.0, 0.375, 0.0), 0.62, 0.62, 0.13, 5, 5);
    let n = k.pick(16, 7);
    k.g.lathe(&[Vec2::new(0.40, 0.36), Vec2::new(0.40, 0.42), Vec2::new(0.285, 0.42), Vec2::new(0.185, 8.55), Vec2::new(0.0, 8.56)], n, green);
    if near {
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            k.g.lathe_at(v(a.cos() * 0.345, 0.42, a.sin() * 0.345), &[Vec2::new(0.026, 0.0), Vec2::new(0.026, 0.045), Vec2::new(0.0, 0.05)], 6, IRON);
        }
        for y in [3.1, 5.9] {
            let r = 0.285 - 0.1 * (y - 0.42) / 8.13;
            k.g.lathe(&[Vec2::new(r, y - 0.05), Vec2::new(r + 0.045, y - 0.05), Vec2::new(r + 0.045, y + 0.05), Vec2::new(r - 0.004, y + 0.05)], n, green);
        }
        // The ladder.
        for s in [-1.0, 1.0] {
            k.rod(v(s * 0.19, 1.2, -0.47), v(s * 0.19, 8.9, -0.40), 0.018, 6, zinc);
        }
        for i in 0..25 {
            let y = 1.35 + i as f32 * 0.30;
            let z = -0.47 + 0.07 * (y - 1.2) / 7.7;
            k.rod(v(-0.19, y, z), v(0.19, y, z), 0.012, 5, zinc);
            if i % 6 == 2 {
                for s in [-1.0, 1.0] {
                    k.rod(v(s * 0.19, y, z), v(s * 0.10, y, -0.2), 0.012, 4, zinc);
                }
            }
        }
        // The pylon number and a yellow and black mark.
        k.slat(v(0.0, 2.35, -0.285), v(0.20, 0.15, 0.010), Material::new(0.62, 0.40, 0.045, 0.5));
        text(&mut k, "7", v(0.0, 2.35, -0.297), 0.17, DARK);
    }
    // The crossarm: a box beam with braces.
    k.board(v(0.0, top - 0.52, 0.0), v(gauge + 0.25, 0.115, 0.13), green.seed(2.0));
    for s in [-1.0f32, 1.0] {
        k.beam(v(s * 0.15, top - 1.45, 0.0), v(s * 1.35, top - 0.62, 0.0), Vec2::new(0.060, 0.060), Vec3::Z, green.seed(3.0));
        k.board(v(s * gauge, top - 0.36, 0.0), v(0.055, 0.09, 0.80), IRON);
        // A rocker with rollers: the cable lies on top of them.
        let r = 0.165;
        let m = k.pick(14, 7);
        for i in 0..4 {
            let z = -0.66 + 0.44 * i as f32;
            k.g.at(place(v(s * gauge, top - 0.022 - r, z), Quat::from_rotation_z(FRAC_PI_2)));
            if near {
                k.g.lathe(&[Vec2::new(0.0, -0.045), Vec2::new(0.05, -0.050), Vec2::new(r * 0.80, -0.032), Vec2::new(r + 0.018, -0.036), Vec2::new(r, -0.014), Vec2::new(r, 0.014), Vec2::new(r + 0.018, 0.036), Vec2::new(r * 0.80, 0.032), Vec2::new(0.05, 0.050), Vec2::new(0.0, 0.045)], m, IRON);
            } else {
                k.g.lathe(&[Vec2::new(0.0, -0.035), Vec2::new(r, -0.035), Vec2::new(r, 0.035), Vec2::new(0.0, 0.035)], m, IRON);
            }
            k.g.home();
            if near {
                for q in [-1.0, 1.0] {
                    k.beam(v(s * gauge + q * 0.062, top - 0.19, z), v(s * gauge + q * 0.062, top - 0.38, z + if i % 2 == 0 { 0.14 } else { -0.14 }), Vec2::new(0.010, 0.035), Vec3::X, zinc);
                }
            }
        }
        if near {
            // A service walkway with a handrail.
            k.slat(v(s * (gauge + 0.42), top - 0.66, 0.0), v(0.20, 0.015, 0.85), zinc);
            for z in [-0.82, 0.0, 0.82] {
                k.rod(v(s * (gauge + 0.60), top - 0.66, z), v(s * (gauge + 0.60), top + 0.22, z), 0.014, 5, zinc);
            }
            for y in [-0.22, 0.22] {
                k.rod(v(s * (gauge + 0.60), top + y, -0.82), v(s * (gauge + 0.60), top + y, 0.82), 0.014, 5, zinc);
            }
            k.beam(v(s * gauge, top - 0.60, 0.0), v(s * (gauge + 0.60), top - 0.67, 0.0), Vec2::new(0.03, 0.03), Vec3::Y, IRON);
            k.pillow(v(s * (gauge + 0.42), top - 0.645, 0.0), 0.19, 0.82, 0.09, 2, 5);
        }
        k.cornice(v(s * 0.26, top - 0.405, 0.0), v(s * (gauge - 0.12), top - 0.405, 0.0), 0.135, 0.13, 10);
    }
    // Horns above the crossarm for repairing the cable.
    k.board(v(0.0, top - 0.10, 0.0), v(0.055, 0.42, 0.055), green.seed(6.0));
    k.hat(v(0.0, top + 0.315, 0.0), 0.085, 0.09);
    let m = k.pick(20, 8);
    let base: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; let r = 0.62 / a.cos().abs().max(a.sin().abs()).max(0.78); v(r * a.cos(), 0.0, r * a.sin()) }).collect();
    k.drift(&base, |_| 0.27, 0.8);
    k.done(0.9, true)
}

fn chair(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    let steel = Material::new(0.085, 0.080, 0.080, 0.40);
    let red = Material::new(0.40, 0.070, 0.030, 0.45);
    let hang = 2.6;
    let w = 0.88;
    let s = k.pick(8, 4);
    // The hanger: an arc from the clamp back and down to the frame. The chair moves towards +Z, its
    // back is behind.
    let stem: Vec<Vec3> = k.pick(vec![(hang - 0.03, 0.0), (hang - 0.35, -0.02), (2.0, -0.16), (1.6, -0.34), (1.15, -0.40)], vec![(hang - 0.03, 0.0), (2.0, -0.16), (1.15, -0.40)]).into_iter().map(|(y, z)| v(0.0, y, z)).collect();
    k.g.tube(&stem, &[0.034], s, steel);
    // The clamp on the cable.
    k.board(v(0.0, hang, 0.0), v(0.050, 0.055, 0.115), IRON);
    if near {
        for z in [-0.075, 0.075] {
            k.g.at(place(v(0.0, hang + 0.03, z), Quat::from_rotation_z(FRAC_PI_2)));
            k.g.lathe(&[Vec2::new(0.0, -0.07), Vec2::new(0.034, -0.07), Vec2::new(0.034, 0.07), Vec2::new(0.0, 0.07)], 8, IRON);
        }
        k.g.home();
        k.ball(v(0.0, hang - 0.12, 0.0), 0.052, 8, IRON);
    }
    // The frame: crosspiece, sides, armrests.
    k.rod(v(-w, 1.15, -0.40), v(w, 1.15, -0.40), 0.030, s, steel);
    for q in [-1.0f32, 1.0] {
        let side: Vec<Vec3> = k
            .pick(vec![(1.15, -0.40), (0.60, -0.36), (0.14, -0.26), (0.03, -0.14), (0.035, 0.26)], vec![(1.15, -0.40), (0.14, -0.26), (0.035, 0.26)])
            .into_iter()
            .map(|(y, z)| v(q * w, y, z))
            .collect();
        k.g.tube(&side, &[0.027], s, steel);
        if near {
            k.g.tube(&[v(q * w, 0.42, -0.33), v(q * w, 0.44, 0.06), v(q * w, 0.36, 0.20), v(q * w, 0.04, 0.22)], &[0.021], 6, steel);
            k.board(v(q * w, 0.462, -0.10), v(0.036, 0.018, 0.17), PLANK.seed(q));
        }
    }
    // The slats of the seat and the back.
    let m = k.pick(5, 1);
    for i in 0..m {
        let t = (i as f32 + 0.5) / m as f32;
        let h = 0.22 / m as f32;
        k.board(v(0.0, 0.060 + 0.012 * t, -0.18 + 0.44 * t), v(w - 0.02, 0.018, h * 0.90), PLANK.seed(i as f32 * 1.9));
        let y = 0.17 + 0.46 * t;
        let c = v(0.0, y, -0.265 - 0.10 * t);
        k.beam(c - Vec3::X * (w - 0.02), c + Vec3::X * (w - 0.02), Vec2::new(0.23 / m as f32 * 0.88, 0.016), v(0.0, 0.2, 1.0).normalize(), PLANK.seed(i as f32 * 2.3 + 9.0));
    }
    if near {
        // The raised safety bar with a footrest.
        for q in [-1.0f32, 1.0] {
            k.g.tube(&[v(q * (w - 0.015), 0.86, -0.385), v(q * (w - 0.03), 1.10, -0.10), v(q * (w - 0.10), 1.42, 0.22)], &[0.019], 6, red);
            k.g.tube(&[v(q * 0.38, 1.42, 0.22), v(q * 0.38, 1.63, 0.62)], &[0.016], 5, red);
            k.rod(v(q * 0.38 - 0.27, 1.63, 0.62), v(q * 0.38 + 0.27, 1.63, 0.62), 0.018, 6, red);
        }
        k.rod(v(-w + 0.10, 1.42, 0.22), v(w - 0.10, 1.42, 0.22), 0.022, 7, red);
        k.cornice(v(-w, 1.175, -0.40), v(w, 1.175, -0.40), 0.036, 0.050, 9);
        k.slat(v(0.0, 0.72, -0.395), v(0.16, 0.09, 0.008), Material::new(0.62, 0.55, 0.42, 0.5));
        text(&mut k, "07", v(0.0, 0.72, -0.405), 0.11, DARK);
    }
    k.pillow(v(0.0, 0.085, 0.03), w - 0.05, 0.24, 0.12, 8, 3);
    k.done(0.5, false)
}

/// A block of rock: almost vertical sides, a slanted top and chipped corners.
pub(crate) struct Crag {
    c: Vec3,
    planes: [(Vec3, f32); 11],
}
impl Crag {
    /// `r` is the radius in plan, `h` the height of the top, `lay` the normal of the layers.
    pub fn new(c: Vec3, r: f32, h: f32, lay: Vec3, seed: f32) -> Self {
        let k = |i: usize, q: f32| hash1(seed + i as f32 * 1.37 + q);
        let planes = std::array::from_fn(|i| match i {
            0 => ((lay + v(k(0, 0.2) - 0.5, 0.0, k(0, 0.6) - 0.5) * 0.30).normalize(), h),
            1..=6 => {
                let a = (i as f32 + 0.55 * k(i, 0.1)) / 6.0 * TAU + seed;
                (v(a.cos(), 0.03 + 0.17 * k(i, 0.4), a.sin()).normalize(), r * (0.80 + 0.25 * k(i, 0.8)))
            }
            // Chips at the corners of the top.
            _ => {
                let a = (i as f32 * 1.7 + k(i, 0.3)) * 1.9 + seed;
                let n = v(a.cos(), 0.75 + 0.5 * k(i, 0.5), a.sin()).normalize();
                (n, (n.y * h + Vec2::new(n.x, n.z).length() * r) * (0.74 + 0.12 * k(i, 0.9)))
            }
        });
        Self { c, planes }
    }
    pub fn dist(&self, p: Vec3, round: f32) -> f32 {
        let q = p - self.c;
        self.planes.iter().fold(-9.0, |d, &(n, h)| if round > 0.0 { smax(d, q.dot(n) - h, round) } else { d.max(q.dot(n) - h) })
    }
}
/// A rock of several blocks with layers. The snow is the same rock raised by the thickness of the
/// cover: it settles on ledges by itself and does not hold on sheer faces. Radius 1, half buried in
/// snow.
fn rock(kind: u8, lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let seed = 11.0 + kind as f32 * 23.0;
    // A boulder, a sharp fang, a pile of slabs: (place, radius, height) of the blocks.
    let (list, tilt, bands): (&[(f32, f32, f32, f32)], f32, f32) = [
        (&[(-0.10, 0.05, 0.62, 0.82), (0.44, -0.22, 0.42, 0.54), (-0.42, -0.42, 0.40, 0.40), (0.30, 0.48, 0.36, 0.28)][..], 0.16, 6.0),
        (&[(0.05, 0.05, 0.38, 1.28), (-0.30, 0.22, 0.36, 0.86), (0.36, -0.22, 0.38, 0.62), (-0.30, -0.36, 0.40, 0.36), (0.40, 0.40, 0.30, 0.24)][..], 0.26, 5.0),
        (&[(0.02, 0.00, 0.84, 0.30), (-0.12, 0.10, 0.66, 0.52), (-0.24, 0.16, 0.44, 0.74), (0.52, -0.34, 0.36, 0.44)][..], 0.10, 9.0),
    ][kind as usize];
    let lay = v(tilt, 1.0, tilt * 0.6).normalize();
    let crags: Vec<Crag> = list.iter().enumerate().map(|(i, &(x, z, r, h))| Crag::new(v(x, 0.0, z), r, h, lay, seed + i as f32 * 5.3)).collect();
    let body = |p: Vec3, round: f32, join: f32| crags.iter().fold(9.0, |d: f32, c| smin(d, c.dist(p, round), join));
    let layer = |p: Vec3| p.dot(lay) * bands + 0.45 * noise3(p * 1.6 + seed);
    let shape = |p: Vec3| {
        // Layers: strata jut out to different depths, and cracks cut across them.
        let s = layer(p);
        let f = s - s.floor();
        let step = |i: f32| hash1(i * 3.7 + seed) - 0.5;
        let ledge = mix(step(s.floor()), step(s.floor() + 1.0), smoothstep(0.80, 1.0, f));
        let w = v(p.x * 2.3 + p.y * 0.4, p.y * 0.7, p.z * 2.3);
        let crack = (1.0 - ((noise3(w + seed) - 0.5).abs() * 10.0).min(1.0)).powi(2);
        let rough = fbm3(p * 4.0 + seed) - 0.5;
        (body(p, 0.0, 0.03) + 0.075 * ledge + 0.045 * crack - 0.060 * rough) * 0.62
    };
    let snow = |p: Vec3| {
        let up = 0.075 + 0.10 * noise3(p * v(2.4, 0.5, 2.4) + seed + 40.0);
        let cap = body(p - Vec3::Y * up, 0.09, 0.08) + 0.050 + 0.07 * (noise3(p * v(3.4, 1.0, 3.4) + seed) - 0.5);
        // A drift at the foot.
        let d = body(v(p.x, p.y.max(0.04), p.z), 0.12, 0.15).max(0.0);
        let mound = p.y - (0.15 * (0.5 + 0.9 * noise3(v(p.x * 1.9, seed, p.z * 1.9))) * (-7.5 * d).exp() - 0.035);
        smin(cap, mound.max(d - 0.42), 0.07).max(-p.y - 0.08) * 0.70
    };
    let hi = v(1.35, 1.65, 1.35);
    let lo = v(-1.35, -0.32, -1.35);
    let grit = [
        Paint::new(Material::new(0.085, 0.078, 0.082, 0.9), Material::new(0.225, 0.205, 0.200, 0.9), v(4.0, 9.0, 4.0)),
        Paint::new(Material::new(0.078, 0.074, 0.082, 0.9), Material::new(0.205, 0.190, 0.192, 0.9), v(4.0, 9.0, 4.0)),
        Paint::new(Material::new(0.095, 0.084, 0.080, 0.9), Material::new(0.250, 0.215, 0.195, 0.9), v(4.0, 9.0, 4.0)),
    ][kind as usize];
    let (cell, a, b) = k.pick((0.040, 2060, 1000), (0.080, 310, 180));
    let raw = simplify(&polygonize(&shape, lo, hi, cell, true), a);
    k.g.facets(&raw, 0.80, |p, n| {
        let mut m = grit.seed(seed).at(p);
        // Bands of the layers and rusty streaks, frost on the ledges.
        m.albedo *= 0.72 + 0.50 * hash1(layer(p).floor() * 5.1 + seed);
        m.albedo = m.albedo.lerp(v(0.20, 0.120, 0.075), 0.40 * smoothstep(0.62, 0.80, noise3(p * v(3.0, 0.8, 3.0) + seed * 2.0)));
        lerp(&m, &SNOW, smoothstep(0.62, 0.95, n.y + 0.4 * (noise3(p * 7.0) - 0.5)) * 0.85)
    });
    k.g.solid(&snow, lo, hi, k.pick(0.045, 0.085), b, false, |_, _| SNOW);
    k.done(0.7, true)
}

pub(crate) fn bark_paint(seed: f32) -> Paint {
    Paint::new(Material::new(0.065, 0.040, 0.028, 0.9), Material::new(0.205, 0.135, 0.095, 0.9), v(9.0, 24.0, 24.0)).seed(seed)
}
fn fallen_log(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (half, r) = (2.5, 0.24);
    let axis = |x: f32| v(x, r - 0.02 + 0.03 * (x * 1.1).sin(), 0.05 * (x * 0.8 + 1.0).sin());
    let rad = |x: f32| r * (1.03 - 0.10 * (x + half) / (2.0 * half)) * (1.0 + 0.35 * (-(x + half) * 4.5).exp());
    let n = k.pick(22, 5);
    let sides = k.pick(16, 6);
    let bark = bark_paint(1.0);
    let near = k.near();
    // Bark with grooves along the trunk.
    let skin = |x: f32, a: f32| {
        let a = if a >= 1.0 { 0.0 } else { a } * TAU;
        let (c, s) = (a.cos(), a.sin());
        let r = rad(x) * (1.0 + 0.10 * (noise3(v(x * 2.3, c * 5.0, s * 5.0)) - 0.5) + 0.03 * (a * 8.0 + x * 0.7).sin());
        axis(x) + v(0.0, c, s) * r
    };
    k.g.grid(sides, n, |a, t| skin(-half + 2.0 * half * t, a), |_, _, p| bark.at(p));
    // The ends: a saw cut on one side, a ragged break on the other.
    for e in [-1.0f32, 1.0] {
        let c = axis(e * half);
        k.g.grid(
            sides,
            if e < 0.0 { k.pick(6, 2) } else { 3 },
            |a, t| {
                let q = c.lerp(skin(e * half, if e > 0.0 { a } else { 1.0 - a }), 1.0 - t);
                // The break: fibres stick out and sink to different depths.
                q + if e < 0.0 && near && t > 0.0 { Vec3::X * 0.55 * (noise3(q * v(0.0, 17.0, 17.0)) - 0.62) } else { Vec3::ZERO }
            },
            |_, t, p| { let mut m = CUT.seed(e).at(p * 2.0); m.albedo *= if t <= 0.0 { 0.35 } else { 0.62 + 0.35 * hash1(t * 5.0) }; m },
        );
    }
    // Broken branches.
    for (i, (x, a, len)) in [(-1.5f32, 0.9f32, 0.55f32), (-0.6, 2.3, 0.75), (0.3, 0.3, 0.95), (1.0, 2.7, 0.60), (1.6, 1.2, 1.05), (2.1, -0.2, 0.55), (-1.0, -0.3, 0.35)].into_iter().enumerate().take(if near { 7 } else { 4 }) {
        let c = axis(x);
        let d = v(0.45, a.sin(), a.cos()).normalize();
        let s = c + d * rad(x) * 0.8;
        let bend = v(0.10, 0.12, 0.0) * len;
        k.g.tube(&[s, s + d * len * 0.5 + bend * 0.3, s + d * len + bend], &[0.045, 0.032, 0.016], k.pick(6, 3), bark_paint(i as f32));
        if near {
            let q = s + d * len * 0.55 + bend * 0.35;
            k.g.tube(&[q, q + (d + v(0.8, 0.3, -0.4)) * len * 0.35], &[0.018, 0.004], 4, bark_paint(i as f32 + 9.0));
            // Snow on the gently sloping branches.
            if d.y < 0.75 && d.y > -0.1 {
                k.cornice(s + Vec3::Y * 0.030 + d * 0.06, s + d * len * 0.92 + bend * 0.9 + Vec3::Y * 0.014, 0.025, 0.045, 5);
            }
        }
    }
    // Bracket fungi and moss.
    if near {
        for (i, x) in [-0.25, 0.02, 0.62].into_iter().enumerate() {
            let c = axis(x) + v(0.0, 0.02 + 0.05 * i as f32, -rad(x) * 0.94);
            k.blob(c, v(0.085, 0.022, 0.075), 10, Paint::new(Material::new(0.30, 0.16, 0.07, 0.7), Material::new(0.52, 0.36, 0.20, 0.7), v(20.0, 60.0, 20.0)));
        }
    }
    // A blanket of snow: the raised trunk minus the walls.
    let f = |p: Vec3| {
        let x = p.x.clamp(-half - 0.2, half + 0.2);
        let c = axis(x);
        let lump = noise3(v(p.x * 1.5, 0.0, p.z * 3.0) + 3.0);
        let gap = smoothstep(0.30, 0.40, noise3(v(p.x * 0.9 + 4.0, 0.0, 0.0)));
        let q = p - c - Vec3::Y * (0.02 + 0.13 * lump);
        let d = v((p.x - x) * 0.9, q.y, q.z * 1.12).length() - rad(x) * (0.93 + 0.07 * gap) - 0.012 * gap;
        let d = smax(d, p.x.abs() - half - 0.03 + 0.08 * lump, 0.10);
        smax(d, 0.05 + c.y - p.y + 0.16 * (noise3(p * 2.7) - 0.5), 0.06) * 0.75
    };
    let (cell, t) = k.pick((0.045, 1300), (0.09, 140));
    k.g.solid(&f, v(-half - 0.3, 0.05, -0.55), v(half + 0.3, 0.85, 0.55), cell, t, false, |_, _| SNOW);
    for (s, z) in [(1.0, -0.20), (-1.0, 0.20)] {
        let m = k.pick(16, 5);
        let path: Vec<Vec3> = (0..=m).map(|i| v(s * (-half + 0.1 + (2.0 * half - 0.2) * i as f32 / m as f32), 0.0, z)).collect();
        k.drift(&path, |u| 0.13 * smoothstep(0.0, 0.1, u) * smoothstep(1.0, 0.9, u), 0.45);
    }
    k.done(0.6, true)
}

fn stump(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (r, h) = (0.225, 0.42);
    let flare = |a: f32| 0.5 + 0.5 * (a * 5.0 + 1.3 * (a * 2.0).sin()).cos();
    let radius = |a: f32, y: f32| {
        let t = (1.0 - y / h).clamp(0.0, 1.2);
        r * (1.0 + 0.05 * (a * 3.0).sin()) + 0.17 * flare(a) * t.powi(4) + 0.03 * t * t + 0.010 * (a * 17.0 + 2.0 * y * 6.0).sin()
    };
    let (n, m) = k.pick((40, 8), (10, 3));
    let bark = Paint::new(Material::new(0.060, 0.038, 0.027, 0.9), Material::new(0.200, 0.130, 0.092, 0.9), v(26.0, 8.0, 26.0));
    let top = |x: f32, z: f32| h + 0.020 * (x * 9.0 + 1.0).sin() + 0.10 * z * 0.4;
    k.g.grid(
        m,
        n,
        |t, a| {
            let a = if a >= 1.0 { 0.0 } else { a } * TAU;
            let y = mix(-0.10, h, t);
            let q = radius(a, y);
            let (x, z) = (a.cos() * q, a.sin() * q);
            v(x, if t >= 1.0 { top(x, z) } else { y }, z)
        },
        |_, _, p| bark.at(p),
    );
    // A cut with rings and a crack.
    let rings = k.pick(9, 2);
    k.g.grid(
        n,
        rings,
        |a, t| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let q = radius(a, h) * (1.0 - t);
            let (x, z) = (a.cos() * q, a.sin() * q);
            v(x, top(x, z), z)
        },
        |a, t, p| {
            let mut m = CUT.at(p);
            m.albedo *= 0.66 * if t < 0.02 { 0.45 } else { 0.72 + 0.50 * hash1((t * rings as f32).round() * 1.7) };
            if (a - 0.31).abs() < 0.02 && t < 0.8 {
                m.albedo *= 0.25;
            }
            m
        },
    );
    // A cap of snow, shifted to one side.
    let f = |p: Vec3| {
        let q = p - v(0.045, h - 0.01, 0.075);
        let ang = q.z.atan2(q.x);
        let rr = Vec2::new(q.x, q.z).length();
        let edge = r * (0.66 + 0.07 * (ang * 3.0 + 1.0).sin());
        let th = 0.16 + 0.05 * (noise3(p * 7.0) - 0.5) - 0.9 * rr * rr;
        (v((rr - edge).max(0.0), ((q.y - th * 0.5).abs() - th * 0.5 + 0.05).max(0.0), 0.0).length() - 0.055) * 0.8
    };
    let (cell, t) = k.pick((0.026, 520), (0.06, 70));
    k.g.solid(&f, v(-0.42, h - 0.12, -0.42), v(0.42, h + 0.35, 0.42), cell, t, false, |_, _| SNOW);
    // Snow between the roots.
    let m = k.pick(26, 8);
    let ring: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; let q = 0.235; v(q * a.cos(), 0.0, q * a.sin()) }).collect();
    k.drift(&ring, |_| 0.12, 0.48);
    k.done(0.45, true)
}

/// A post with rails half a step both ways: neighbouring sections 2.2 m apart join into a fence.
fn fence(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    k.g.tube_with(&[v(0.0, -0.25, 0.0), v(0.004, 0.4, 0.0), v(-0.004, 0.85, 0.004), v(0.0, 1.16, 0.0)], |i, a| 0.070 - 0.003 * i as f32 + 0.008 * (hash1(i as f32 + (a * 9.0).round() * 1.7) - 0.5), k.pick(9, 5), |_, p| GREY.at(p), None);
    k.rings(v(0.0, 1.16, 0.0), Vec3::Y, 0.062, k.pick(9, 5), 2.0);
    k.hat(v(0.0, 1.150, 0.0), 0.088, 0.115);
    for (i, y) in [0.44, 0.86].into_iter().enumerate() {
        let z = -0.070;
        let path: Vec<Vec3> = (0..=k.pick(8, 2)).map(|j| { let u = j as f32 / k.pick(8.0, 2.0) * 2.0 - 1.0; v(u * 1.12, y + 0.012 * (u * u * 3.0 + i as f32).sin() * (1.0 - u * u), z) }).collect();
        // The ends of the rails match in height, so the sections join up.
        k.g.tube_with(&path, |j, a| 0.037 + 0.009 * (hash1(j as f32 * 1.3 + (a * 7.0).round() + i as f32 * 5.0) - 0.5), k.pick(7, 4), |_, p| GREY.seed(i as f32 + 1.0).at(p * v(0.4, 1.0, 1.0)), Some(&|p| CUT.at(p)));
        k.cornice(path[0] + v(0.02, 0.030, 0.0), path[path.len() - 1] + v(-0.02, 0.030, 0.0), 0.036, 0.055, 14);
        if near {
            // Rope lashing.
            let q = v(0.0, y, z * 0.5);
            for s in [-1.0f32, 0.0, 1.0] {
                let ring: Vec<Vec3> = (0..=10).map(|j| { let a = j as f32 / 10.0 * TAU; q + v(s * 0.014 + 0.060 * a.cos() * 0.15, 0.052 * a.sin(), 0.095 * a.cos()) }).collect();
                k.g.tube(&ring, &[0.007], 4, Material::new(0.30, 0.215, 0.13, 0.9));
            }
        }
    }
    let m = k.pick(12, 5);
    let ring: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; v(0.065 * a.cos(), 0.0, 0.065 * a.sin()) }).collect();
    k.drift(&ring, |_| 0.12, 0.34);
    k.done(0.4, true)
}

fn sign(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    k.g.tube_with(&[v(0.0, -0.3, 0.0), v(0.0, 0.7, 0.0), v(0.006, 1.5, 0.0), v(0.0, 2.24, 0.0)], |i, a| 0.066 - 0.003 * i as f32 + 0.007 * (hash1(i as f32 + (a * 9.0).round() * 1.7) - 0.5), k.pick(9, 5), |_, p| BEAM.at(p), None);
    k.rings(v(0.0, 2.24, 0.0), Vec3::Y, 0.058, k.pick(9, 5), 2.0);
    let cream = Material::new(0.74, 0.66, 0.52, 0.6);
    // Arrow boards: an outline with a point and a notch, thickness, a bevel as a dark edge.
    let arrow = |k: &mut Kit, y: f32, dir: f32, len: f32, tilt: f32, paint: Paint, what: Drawing| {
        k.g.at(place(v(0.0, y, -0.085), Quat::from_rotation_z(tilt)));
        let h = 0.125;
        let tail = -0.30;
        let out: Vec<Vec2> = [(tail, -h), (len, -h), (len + 0.17, 0.0), (len, h), (tail, h), (tail + 0.07, 0.0)].map(|(x, y)| Vec2::new(-dir * x, y)).to_vec();
        let front: Vec<Vec3> = out.iter().map(|p| v(p.x, p.y, -0.022)).collect();
        let back: Vec<Vec3> = out.iter().map(|p| v(p.x, p.y, 0.022)).collect();
        // The non-convex tail is drawn as two halves.
        for (f, flip) in [(&front, dir < 0.0), (&back, dir > 0.0)] {
            for q in [[0, 1, 2, 5], [5, 2, 3, 4]] {
                let mut q = q.map(|i: usize| f[i]);
                if flip {
                    q.reverse();
                }
                k.g.poly(&q, paint);
            }
        }
        for i in 0..6 {
            let j = (i + 1) % 6;
            let mut q = [front[i], back[i], back[j], front[j]];
            if dir < 0.0 {
                q.reverse();
            }
            k.g.poly(&q, paint.seed(i as f32));
        }
        if near {
            drawing(k, what, v(-dir * (len * 0.5 - 0.02), 0.0, -0.0245), 0.170, cream);
            for y in [-h + 0.018, h - 0.018] {
                k.slat(v(-dir * (len * 0.5 - 0.12), y, -0.023), v(len * 0.5 + 0.06, 0.004, 0.0015), cream);
            }
            for y in [-0.06, 0.06] {
                k.ball(v(0.0, y, -0.026), 0.011, 6, IRON);
            }
            k.pillow(v(-dir * (len * 0.5 - 0.15), h - 0.006, 0.0), len * 0.5 + 0.14, 0.032, 0.060, 8, 1);
        }
        k.g.home();
    };
    arrow(&mut k, 1.88, 1.0, 0.92, 0.035, RED, HOME);
    arrow(&mut k, 1.54, -1.0, 0.66, 0.03, TEAL, TRACKS);
    arrow(&mut k, 1.21, 1.0, 0.50, -0.04, GREY, FIR);
    // The blue circle of the piste.
    let n = k.pick(20, 8);
    k.g.at(place(v(0.0, 0.86, -0.075), Quat::from_rotation_x(FRAC_PI_2)));
    k.g.lathe(&[Vec2::new(0.0, -0.012), Vec2::new(0.13, -0.012), Vec2::new(0.13, 0.012), Vec2::new(0.0, 0.012)], n, Material::new(0.030, 0.105, 0.36, 0.45));
    k.g.home();
    if near {
        let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; v(0.110 * a.cos(), 0.86 + 0.110 * a.sin(), -0.088) }).collect();
        k.g.tube(&ring, &[0.006], 4, cream);
        // A snowflake.
        for i in 0..3 {
            let a = i as f32 * PI / 3.0 + FRAC_PI_2;
            let d = v(a.cos(), a.sin(), 0.0);
            let c = v(0.0, 0.86, -0.0885);
            k.beam(c - d * 0.080, c + d * 0.080, Vec2::new(0.0055, 0.002), Vec3::Z, cream);
            for s in [-1.0f32, 1.0] {
                for t in [-1.0f32, 1.0] {
                    let q = c + d * s * 0.050;
                    let e = v((a + t * 0.8).cos(), (a + t * 0.8).sin(), 0.0) * s;
                    k.beam(q, q + e * 0.030, Vec2::new(0.0045, 0.002), Vec3::Z, cream);
                }
            }
        }
    }
    k.hat(v(0.0, 2.230, 0.0), 0.090, 0.12);
    let m = k.pick(12, 5);
    let ring: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; v(0.060 * a.cos(), 0.0, 0.060 * a.sin()) }).collect();
    k.drift(&ring, |_| 0.13, 0.40);
    k.done(0.4, true)
}

fn bench(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    // Legs of short logs, a seat of split logs, a back of two boards.
    for s in [-1.0f32, 1.0] {
        let x = s * 0.58;
        k.g.log(v(x, 0.22, -0.20), v(x, 0.22, 0.20), 0.135, k.pick(12, 6), 1, LOG.seed(s), CUT.seed(s + 5.0), k.near());
        k.beam(v(x, 0.10, 0.13), v(x, 0.90, 0.27), Vec2::new(0.045, 0.035), Vec3::Z, BEAM.seed(s));
    }
    for (i, z) in [-0.165, 0.0, 0.165].into_iter().enumerate() {
        let z = z - 0.02;
        k.board(v(0.0, 0.385, z), v(0.82, 0.030, 0.076), PLANK.seed(i as f32 * 1.7));
    }
    for (i, y) in [0.62, 0.80].into_iter().enumerate() {
        let z = 0.27 * (y - 0.10) / 0.80 + 0.13 * (0.90 - y) / 0.80 - 0.06;
        k.beam(v(-0.82, y, z), v(0.82, y, z), Vec2::new(0.020, 0.070), v(0.0, 1.0, 0.17).normalize(), PLANK.seed(i as f32 * 2.9 + 7.0));
    }
    if k.near() {
        for s in [-1.0, 1.0] {
            for (y, z) in [(0.62, 0.125), (0.80, 0.157)] {
                k.ball(v(s * 0.58, y, z), 0.013, 6, IRON);
            }
        }
        k.icicles(v(-0.75, 0.36, -0.255), v(0.75, 0.36, -0.255), 10, 0.10);
    }
    k.pillow(v(0.04, 0.412, 0.0), 0.72, 0.215, 0.13, 8, 4);
    k.cornice(v(-0.80, 0.862, 0.185), v(0.80, 0.862, 0.185), 0.036, 0.075, 12);
    k.mound(v(0.0, -0.01, 0.02), 1.10, 0.52, 0.12);
    k.done(0.5, true)
}

fn wood_pile(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let (hx, hz) = (0.92, 0.36);
    // The frame: bearers, posts, a lean-to roof.
    for z in [-0.24, 0.24] {
        k.rod(v(-1.0, 0.05, z), v(1.0, 0.05, z), 0.055, 6, BEAM.seed(z));
    }
    for s in [-1.0f32, 1.0] {
        for z in [-0.30, 0.30] {
            k.rod(v(s * 0.97, -0.1, z), v(s * 0.97, if z < 0.0 { 1.22 } else { 1.06 }, z), 0.038, 7, BEAM.seed(s + z));
        }
    }
    if k.near() {
        let mut y = 0.10;
        for j in 0..7 {
            let mut x = -hx + 0.01;
            let r = 0.066;
            let mut i = 0;
            while x < hx - 0.06 {
                let h = hash1((i * 11 + j * 29) as f32 * 0.37 + 2.0);
                let q = r * (0.80 + 0.40 * h);
                let c = v(x + q, y + r + 0.012 * (h - 0.5), -hz - 0.03 + 0.07 * hash1(h * 71.0));
                let seed = h * 50.0;
                let paint = bark_paint(seed);
                if h < 0.45 {
                    // A split log: a wedge.
                    let a = seed;
                    let tri: Vec<Vec3> = (0..3).map(|e| { let a = a + e as f32 / 3.0 * TAU; c + v(a.cos(), a.sin(), 0.0) * q * 1.18 }).collect();
                    let mut face = tri.clone();
                    face.reverse();
                    k.g.poly(&face, CUT.seed(seed));
                    for e in 0..3 {
                        let (p0, p1) = (tri[e], tri[(e + 1) % 3]);
                        let d = Vec3::Z * 0.25;
                        k.g.both(|g| g.poly(&[p0, p1, p1 + d, p0 + d], if e == 0 { paint } else { CUT.seed(seed + 1.0) }));
                    }
                } else {
                    k.drum(c + Vec3::Z * 0.25, c, q, 8, paint);
                    k.rings(c, Vec3::NEG_Z, q, 8, seed);
                }
                x += q * 2.02;
                i += 1;
            }
            y += r * 1.86;
        }
        k.slat(v(0.0, 0.52, 0.03), v(hx - 0.03, 0.42, 0.25), DARK);
        // The sides of the woodpile: clad in slabs.
        for s in [-1.0f32, 1.0] {
            for i in 0..5 {
                k.board(v(s * (hx - 0.012), 0.19 + 0.165 * i as f32, 0.02), v(0.016, 0.072, 0.33), GREY.seed(i as f32 + s * 9.0));
            }
        }
        for i in 0..7 {
            k.rod(v(-hx, 0.16 + 0.123 * i as f32, hz - 0.05), v(hx, 0.16 + 0.123 * i as f32, hz - 0.05), 0.065, 6, bark_paint(i as f32));
        }
        // A log leaning against the frame.
        k.g.log(v(-0.62, 0.02, -0.62), v(-0.52, 0.40, -0.40), 0.07, 9, 1, bark_paint(4.0), CUT.seed(9.0), true);
    } else {
        k.slat(v(0.0, 0.52, 0.0), v(hx, 0.44, hz), CUT.seed(1.0));
    }
    let up = v(0.0, 1.0, 0.198).normalize();
    let n = k.pick(5, 1);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = v(0.0, mix(1.26, 1.07, t), mix(-0.50, 0.46, t));
        k.beam(c - Vec3::X * 1.14, c + Vec3::X * 1.14, Vec2::new(0.47 / n as f32, 0.016), up, PLANK.seed(i as f32 * 3.1));
    }
    let f = |p: Vec3| {
        let y = p.y - (1.18 - 0.198 * p.z) + 0.05 * smoothstep(-0.35, -0.55, p.z);
        let th = 0.20 + 0.09 * (noise3(v(p.x * 2.2, 0.0, p.z * 2.2) + 8.0) - 0.5);
        let ex = 1.06 + 0.07 * (noise3(v(p.z * 4.0, p.x.signum(), 0.0)) - 0.5);
        let ez = 0.44 + 0.07 * (noise3(v(p.x * 2.6, p.z.signum(), 5.0)) - 0.5);
        (v((p.x.abs() - ex).max(0.0), ((y - th * 0.5).abs() - th * 0.5 + 0.075).max(0.0), (p.z.abs() - ez).max(0.0)).length() - 0.09) * 0.85
    };
    let (cell, t) = k.pick((0.055, 620), (0.10, 90));
    k.g.solid(&f, v(-1.35, 0.85, -0.75), v(1.35, 1.75, 0.75), cell, t, false, |_, _| SNOW);
    k.icicles(v(-1.05, 1.24, -0.51), v(1.05, 1.24, -0.51), 13, 0.20);
    k.mound(v(0.0, -0.01, 0.0), 1.42, 0.86, 0.16);
    k.done(0.5, true)
}

pub(crate) fn pebble(k: &mut Kit, c: Vec3, r: Vec3, seed: f32, paint: Paint) {
    let n = k.pick(10, 5);
    let m = k.pick(7, 4);
    k.g.grid(
        n,
        m,
        |a, b| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let s = if b <= 0.0 || b >= 1.0 { 0.0 } else { (b * PI).sin() };
            let d = v(a.cos() * s, -(b * PI).cos(), a.sin() * s);
            // Facets: the sphere is cut by coarse noise.
            c + r * d * (0.78 + 0.42 * noise3(d * 1.7 + seed))
        },
        |_, _, p| paint.seed(seed).at(p),
    );
}
fn fire_pit(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    // Thawed ground with ash.
    let n = k.pick(24, 9);
    let ash = Paint::new(Material::new(0.030, 0.024, 0.021, 0.95), Material::new(0.120, 0.105, 0.098, 0.95), v(9.0, 9.0, 9.0));
    k.g.grid(
        n,
        3,
        |a, t| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let r = 0.62 * (1.0 - t);
            v(r * a.cos(), 0.045 + 0.03 * (1.0 - t * t) * noise3(v(a.cos() * 3.0, 0.0, a.sin() * 3.0)), r * a.sin())
        },
        |_, _, p| ash.at(p),
    );
    let m = k.pick(13, 9);
    for i in 0..m {
        let a = i as f32 / m as f32 * TAU;
        let h = hash1(i as f32 + 0.17);
        let r = v(0.155 + 0.03 * h, 0.13 + 0.05 * hash1(h * 9.0), 0.125);
        k.g.at(turn(v(a.sin() * 0.60, 0.07, a.cos() * 0.60), a));
        pebble(&mut k, Vec3::ZERO, r, i as f32 * 3.3, STONE);
        // Snow on the outside; the soot on the inside shows as a dark row.
        if near {
            k.hat(v(0.0, r.y * 0.72, 0.035), 0.088, 0.060);
        }
    }
    k.g.home();
    // Logs stacked in a cone and embers lying around.
    let char = Paint::new(Material::new(0.012, 0.010, 0.010, 0.85), Material::new(0.060, 0.045, 0.038, 0.85), v(12.0, 12.0, 12.0));
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        let (c, s) = (a.cos(), a.sin());
        let foot = v(c * 0.36, 0.07, s * 0.36);
        let tip = v(-c * 0.045 + 0.02 * s, 0.52 + 0.08 * hash1(a), -s * 0.045);
        let e = foot.lerp(tip, 0.45);
        // A log is charred towards the middle: two segments in different tones.
        k.drum(e, foot, 0.050, k.pick(8, 4), bark_paint(i as f32));
        k.g.tube(&[e, tip], &[0.050, 0.036], k.pick(8, 4), char.seed(i as f32));
        if near {
            k.rings(foot, (foot - tip).normalize(), 0.050, 8, i as f32);
        }
    }
    let ember = |e: f32| glow(Material::new(0.42, 0.10, 0.018, 0.9), e);
    for i in 0..k.pick(16, 5) {
        let a = i as f32 * 2.4;
        let q = 0.055 * (i as f32).sqrt() * k.pick(1.0, 1.7);
        pebble_small(&mut k, v(a.cos() * q, 0.085 + 0.02 * hash1(a), a.sin() * q), 0.045 + 0.02 * hash1(a + 1.0), if hash1(a + 2.0) < 0.62 { ember(6.0 + 9.0 * hash1(a + 3.0)) } else { char.at(Vec3::splat(a)) });
    }
    // A trodden ring of snow around it.
    let m = k.pick(26, 10);
    let ring: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; v(0.70 * a.cos(), 0.0, 0.70 * a.sin()) }).collect();
    k.drift(&ring, |_| 0.12, 0.42);
    k.done(0.45, true)
}
fn pebble_small(k: &mut Kit, c: Vec3, r: f32, m: Material) {
    k.g.at(turn(c, r * 900.0));
    k.g.block(Vec3::ZERO, v(r, r * 0.6, r * 0.8), if k.near() { r * 0.25 } else { 0.0 }, m);
    k.g.home();
}

/// A ski: a profile with a curved tip, standing tip up.
fn ski(k: &mut Kit, foot: Vec3, lean: Quat, len: f32, w: f32, top: Paint, stripe: Material) {
    k.g.at(place(foot, lean));
    let n = k.pick(15, 5);
    let at = |t: f32| {
        // Nodes are denser towards the tip, where it bends and rounds off.
        let t = 1.0 - (1.0 - t).powf(2.1);
        let up = smoothstep(0.88, 1.0, t);
        let waist = 1.0 - 0.22 * (1.0 - (2.0 * t - 1.0).powi(2));
        let tip = (1.0 - ((t - 0.93) / 0.07).max(0.0).powi(2)).max(0.0).sqrt() * (0.80 + 0.20 * smoothstep(0.0, 0.05, t));
        (v(0.0, t * len, -0.10 * up * up), w * waist * tip.max(0.02))
    };
    let th = 0.009;
    // The base at the back, the topsheet in front (−Z), edges at the sides.
    let base = Material::new(0.035, 0.035, 0.042, 0.35);
    // The tip and tail close to a thin gap, so the sheets are two-sided.
    k.both(|k| {
        k.g.grid(n, 3, |t, s| { let (c, w) = at(t); c + v((s * 2.0 - 1.0) * w, 0.0, -th) }, |t, s, p| if (s - 0.5).abs() < 0.2 && t > 0.05 && t < 0.72 { stripe } else { top.at(p) });
        k.g.grid(n, 1, |t, s| { let (c, w) = at(t); c + v((1.0 - s * 2.0) * w, 0.0, th) }, |_, _, _| base);
        for e in [-1.0f32, 1.0] {
            k.g.grid(n, 1, |t, s| { let (c, w) = at(t); c + v(e * w, 0.0, (s * 2.0 - 1.0) * th * e) }, |_, _, _| Material::new(0.22, 0.22, 0.23, 0.35));
        }
    });
    if k.near() {
        // The binding.
        k.slat(v(0.0, len * 0.40, -0.028), v(w * 0.62, 0.050, 0.022), IRON);
        k.slat(v(0.0, len * 0.545, -0.030), v(w * 0.62, 0.035, 0.024), IRON);
        k.slat(v(0.0, len * 0.47, -0.018), v(w * 0.45, 0.10, 0.008), Material::new(0.16, 0.15, 0.15, 0.4));
    }
    k.g.home();
}
fn ski_rack(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    // A trestle and two crossbars with slots.
    for s in [-1.0f32, 1.0] {
        k.beam(v(s * 0.86, -0.1, -0.26), v(s * 0.86, 1.10, 0.03), Vec2::new(0.040, 0.030), Vec3::X, BEAM.seed(s));
        k.beam(v(s * 0.86, -0.1, 0.32), v(s * 0.86, 1.10, -0.03), Vec2::new(0.040, 0.030), Vec3::X, BEAM.seed(s + 3.0));
        k.beam(v(s * 0.86, 0.36, -0.16), v(s * 0.86, 0.36, 0.20), Vec2::new(0.028, 0.030), Vec3::Y, BEAM.seed(s + 5.0));
    }
    k.board(v(0.0, 1.10, 0.0), v(0.96, 0.050, 0.045), BEAM.seed(1.0));
    k.board(v(0.0, 0.30, -0.19), v(0.92, 0.035, 0.035), BEAM.seed(2.0));
    if near {
        for i in 0..9 {
            k.rod(v(-0.80 + 0.20 * i as f32, 1.11, -0.03), v(-0.80 + 0.20 * i as f32, 1.15, -0.17), 0.012, 6, PLANK.seed(i as f32));
        }
    }
    let pair = |k: &mut Kit, x: f32, len: f32, top: Paint, stripe: Material, tilt: f32| {
        for (d, q) in [(-0.046, 0.010), (0.046, -0.006)] {
            ski(k, v(x + d, 0.02, -0.31 + q), Quat::from_rotation_z(tilt + q) * Quat::from_rotation_x(0.215), len, 0.042, top, stripe);
        }
    };
    let c = |r, g, b| Material::new(r, g, b, 0.32);
    pair(&mut k, -0.70, 1.72, c(0.62, 0.16, 0.030).into(), c(0.72, 0.62, 0.46), 0.010);
    pair(&mut k, -0.30, 1.62, c(0.035, 0.19, 0.24).into(), c(0.70, 0.36, 0.06), -0.012);
    pair(&mut k, 0.70, 1.78, c(0.42, 0.035, 0.030).into(), c(0.70, 0.66, 0.58), 0.008);
    // A snowboard between the skis.
    k.g.at(place(v(0.22, 0.02, -0.30), Quat::from_rotation_z(-0.03) * Quat::from_rotation_x(0.20)));
    let len = 1.50;
    let at = |t: f32| {
        let t = 0.5 - 0.5 * (t * PI).cos();
        let e = (2.0 * t - 1.0).abs();
        let w = 0.142 * (0.90 + 0.10 * e * e) * (1.0 - ((e - 0.82) / 0.18).max(0.0).powi(2)).max(0.0).sqrt().max(0.02);
        (v(0.0, t * len, -0.055 * smoothstep(0.84, 1.0, e)), w)
    };
    let n = k.pick(30, 8);
    let art = |t: f32, x: f32| {
        let night = v(0.035, 0.045, 0.13);
        let hill = 0.42 + 0.10 * (x * 9.0).sin() + 0.05 * (x * 21.0 + 1.0).sin();
        let far = 0.55 + 0.08 * (x * 7.0 + 2.0).cos();
        let moon = Vec2::new(x * 0.142 - 0.03, (t - 0.76) * len).length();
        let a = if moon < 0.055 { v(0.72, 0.50, 0.22) } else if t < hill { v(0.52, 0.17, 0.045) } else if t < far { v(0.24, 0.085, 0.10) } else { night.lerp(v(0.16, 0.07, 0.20), 1.6 * (0.95 - t).max(0.0)) };
        Material { albedo: a, ..c(0.0, 0.0, 0.0) }
    };
    // The board: a thin sheet, its back shows at the ends too.
    k.both(|k| {
        k.g.grid(n, k.pick(8, 2), |t, s| { let (c, w) = at(t); c + v((s * 2.0 - 1.0) * w, 0.0, -0.009) }, |t, s, _| art(0.5 - 0.5 * (t * PI).cos(), s * 2.0 - 1.0));
        k.g.grid(n, 1, |t, s| { let (c, w) = at(t); c + v((1.0 - s * 2.0) * w, 0.0, 0.009) }, |_, _, _| c(0.42, 0.12, 0.03));
        for e in [-1.0f32, 1.0] {
            k.g.grid(n, 1, |t, s| { let (c, w) = at(t); c + v(e * w, 0.0, (s * 2.0 - 1.0) * 0.009 * e) }, |_, _, _| c(0.10, 0.10, 0.10));
        }
    });
    if near {
        for t in [0.34, 0.66] {
            let y = t * len;
            k.board(v(0.0, y, -0.020), v(0.105, 0.052, 0.010), IRON);
            k.g.both(|g| g.grid(8, 1, |a, b| { let a = a * PI; v(0.095 * a.cos(), y - 0.020 + 0.045 * b, -0.030 - 0.085 * a.sin()) }, |_, _, _| Material::new(0.10, 0.055, 0.035, 0.6)));
        }
        k.g.home();
        // The poles.
        for (i, x) in [-0.50f32, -0.46, 0.50].into_iter().enumerate() {
            let (a, b) = (v(x, 0.0, -0.36), v(x + 0.03, 1.22, -0.075));
            k.rod(a, b, 0.0095, 6, c(0.30, 0.29, 0.30));
            let d = (b - a).normalize();
            k.rod(b - d * 0.13, b, 0.018, 7, IRON);
            k.g.at(place(a + d * 0.07, Quat::from_rotation_arc(Vec3::Y, d)));
            k.g.lathe(&[Vec2::new(0.0, -0.004), Vec2::new(0.050, -0.004), Vec2::new(0.050, 0.004), Vec2::new(0.0, 0.004)], 10, IRON);
            k.g.home();
            let loop_: Vec<Vec3> = (0..=7).map(|j| { let a = j as f32 / 7.0 * TAU; b + v(0.03 * a.sin() * (0.6 + i as f32 * 0.2), -0.075 * (1.0 - a.cos()), -0.03 * (1.0 - a.cos())) }).collect();
            k.g.tube(&loop_, &[0.004], 3, IRON);
        }
    }
    k.g.home();
    k.cornice(v(-0.94, 1.147, 0.012), v(0.94, 1.147, 0.012), 0.040, 0.070, 14);
    k.mound(v(0.0, -0.01, -0.28), 1.12, 0.42, 0.11);
    k.done(0.45, true)
}

fn snowman(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    let (a, b, c) = (v(0.0, 0.36, 0.0), v(0.015, 0.94, 0.0), v(0.0, 1.38, -0.015));
    let f = |p: Vec3| {
        let lump = 0.030 * (noise3(p * 4.5 + 3.0) - 0.5) + 0.010 * (noise3(p * 13.0) - 0.5);
        let d = smin(ellipsoid(p - a, v(0.475, 0.44, 0.465)), ellipsoid(p - b, v(0.335, 0.31, 0.33)), 0.07);
        let d = smin(d, ellipsoid(p - c, v(0.232, 0.225, 0.230)), 0.045);
        // A roll of packed snow near the ground.
        let d = smin(d, ellipsoid(p - v(0.03, -0.02, 0.0), v(0.66, 0.13, 0.64)), 0.12);
        (d - lump) * 0.85
    };
    let (cell, t) = k.pick((0.040, 2600), (0.085, 420));
    k.g.solid(&f, v(-0.8, -0.06, -0.8), v(0.8, 1.72, 0.8), cell, t, false, |_, _| SNOW);
    let coal = Paint::new(Material::new(0.012, 0.011, 0.012, 0.5), Material::new(0.040, 0.036, 0.038, 0.5), v(40.0, 40.0, 40.0));
    for s in [-1.0, 1.0] {
        pebble(&mut k, c + v(s * 0.078, 0.052, -0.210), Vec3::splat(0.027), 3.0 + s, coal);
    }
    if near {
        for i in 0..6 {
            let x = -0.095 + 0.038 * i as f32;
            pebble(&mut k, c + v(x, -0.070 - 0.028 * (1.0 - (x / 0.095).powi(2)), -0.208 + 0.35 * x * x), Vec3::splat(0.014), i as f32, coal);
        }
    }
    for (y, z) in [(1.04, -0.310), (0.90, -0.335), (0.76, -0.300)] {
        pebble(&mut k, v(0.012, y, z), Vec3::splat(0.027), y * 9.0, coal);
    }
    // A carrot with notches.
    let nose = c + v(0.0, -0.005, -0.205);
    let carrot = Paint::new(Material::new(0.62, 0.150, 0.020, 0.55), Material::new(0.78, 0.250, 0.040, 0.55), v(5.0, 5.0, 60.0));
    let path: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; nose + v(0.02 * t * t, -0.035 * t * t, -0.23 * t) }).collect();
    let r: Vec<f32> = (0..=6).map(|i| { let t = i as f32 / 6.0; 0.036 * (1.0 - t).powf(0.8) + if i % 2 == 1 { 0.0015 } else { 0.0 } }).collect();
    k.g.tube(&path, &r, k.pick(9, 5), carrot);
    // Arms of branches.
    for s in [-1.0f32, 1.0] {
        let p0 = b + v(s * 0.27, 0.06, 0.0);
        let lift = if s > 0.0 { 0.40 } else { 0.12 };
        let (p1, p2) = (p0 + v(s * 0.25, 0.10 * lift / 0.2, -0.04), p0 + v(s * 0.50, lift, -0.06));
        k.g.tube(&[p0, p1, p2], &[0.019, 0.015, 0.009], k.pick(6, 3), bark_paint(s));
        if near {
            let d = (p2 - p1).normalize();
            for (q, w) in [(p2, v(0.0, 1.0, 0.1)), (p2, v(0.0, -0.7, -0.4)), (p2, v(0.0, 0.1, -1.0)), (p1.lerp(p2, 0.5), v(0.0, 1.0, -0.5))] {
                k.g.tube(&[q, q + (d + w * 0.7).normalize() * 0.12], &[0.008, 0.002], 4, bark_paint(s + w.y));
            }
        }
    }
    // A bucket for a hat, tilted, with snow on its bottom.
    let tin = Paint::new(Material::new(0.090, 0.120, 0.130, 0.38), Material::new(0.190, 0.225, 0.230, 0.38), v(5.0, 8.0, 5.0));
    k.g.at(place(c + v(0.015, 0.155, 0.01), Quat::from_rotation_z(-0.16) * Quat::from_rotation_x(0.08)));
    let n = k.pick(20, 8);
    k.g.lathe(&[Vec2::new(0.0, 0.02), Vec2::new(0.170, 0.0), Vec2::new(0.186, -0.004), Vec2::new(0.188, 0.012), Vec2::new(0.176, 0.016), Vec2::new(0.155, 0.14), Vec2::new(0.159, 0.145), Vec2::new(0.150, 0.165), Vec2::new(0.130, 0.250), Vec2::new(0.0, 0.250)], n, tin);
    if near {
        let bail: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * PI; v(0.176 * a.cos(), 0.03 - 0.05 * a.sin(), 0.19 * a.sin()) }).collect();
        k.g.tube(&bail, &[0.006], 4, IRON);
    }
    k.g.at(place(c + v(0.055, 0.40, 0.015), Quat::from_rotation_z(-0.16) * Quat::from_rotation_x(0.08)));
    k.hat(v(-0.008, 0.0, 0.0), 0.120, 0.060);
    k.g.home();
    // The scarf: a ring and two fringed ends.
    let neck = v(0.008, 1.185, -0.005);
    let wool = |t: f32| { let mut m = if (t * 9.0).fract() < 0.5 { Material::new(0.46, 0.040, 0.030, 0.95) } else { Material::new(0.66, 0.52, 0.34, 0.95) }; m.sheen = 0.5; m };
    let n = k.pick(28, 10);
    let ring: Vec<Vec3> = (0..=n + 2).map(|i| { let a = -(i as f32) / n as f32 * TAU; neck + v(0.215 * a.cos(), 0.018 * (a * 2.0).sin() - 0.012 * a.sin(), 0.210 * a.sin()) }).collect();
    k.g.tube_with(&ring, |_, a| 0.050 + 0.012 * (a * TAU).cos().abs(), k.pick(9, 5), |i, _| wool(i as f32 / n as f32 * 1.0), None);
    let tail = |k: &mut Kit, x: f32, len: f32, sway: f32, lift: f32| {
        let m = k.pick(9, 3);
        let at = |t: f32, s: f32| {
            let (px, y) = (x + sway * t + s * 0.058, neck.y - 0.005 - len * t);
            // It comes out from under the ring at the top, and its end lies on the middle ball.
            let q = (y - b.y) / 0.31;
            let body = 0.335 * (1.0 - q * q - (px / 0.335).powi(2)).max(0.10).sqrt() + 0.028;
            let ring = (0.225f32.powi(2) - px * px).max(0.004).sqrt();
            v(px, y, -body.max(ring) - lift)
        };
        const EDGE: [(f32, f32); 7] = [(1.0, 0.0), (0.33, 0.0), (-0.33, 0.0), (-1.0, 0.0), (-1.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
        k.g.grid(
            m,
            6,
            |t, a| {
                let (s, back) = EDGE[(a * 6.0).round() as usize];
                at(t, s) + Vec3::Z * if t < 1.0 { 0.016 * back } else { 0.0 }
            },
            |t, _, _| wool(t * 0.55),
        );
        if k.near() {
            for i in 0..6 {
                let q = at(1.0, i as f32 / 2.5 - 1.0);
                k.g.tube(&[q + Vec3::Z * 0.006, q + v(0.004, -0.050, 0.004)], &[0.007, 0.004], 4, wool(0.1));
            }
        }
    };
    tail(&mut k, 0.085, 0.30, 0.05, 0.018);
    tail(&mut k, 0.155, 0.21, 0.07, 0.0);
    k.done(0.5, true)
}

fn barrel(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let h = 0.88;
    let rad = |y: f32| 0.255 + 0.062 * (1.0 - (2.0 * y / h - 1.0).powi(2));
    let staves = k.pick(16, 9);
    let rows = k.pick(6, 3);
    // Staves: each in its own tone, with a groove between them.
    for i in 0..staves {
        let paint = PLANK.seed(i as f32 * 2.7);
        let (a0, a1) = (i as f32 / staves as f32 * TAU, (i + 1) as f32 / staves as f32 * TAU);
        k.g.grid(
            rows,
            k.pick(3, 1),
            |t, s| {
                let y = t * h - 0.03 * (1.0 - t);
                let e = if s <= 0.0 || s >= 1.0 { 0.007 } else { 0.0 };
                let a = mix(a0, a1, s);
                let r = rad(y) - e * if rows > 3 { 1.0 } else { 0.0 };
                v(r * a.cos(), y, r * a.sin())
            },
            |_, s, p| { let mut m = paint.at(p); if (s <= 0.0 || s >= 1.0) && rows > 3 { m.albedo *= 0.45 } m },
        );
    }
    let n = k.pick(48, 9);
    for y in [0.10, 0.27, 0.62, 0.79] {
        let w = 0.022;
        k.g.lathe(&[Vec2::new(rad(y - w) - 0.004, y - w), Vec2::new(rad(y - w) + 0.006, y - w), Vec2::new(rad(y + w) + 0.006, y + w), Vec2::new(rad(y + w) - 0.004, y + w)], n, IRON);
    }
    // The rim, ice inside and snow on top.
    k.g.both(|g| g.lathe(&[Vec2::new(rad(h), h), Vec2::new(rad(h) - 0.024, h), Vec2::new(rad(h) - 0.028, h - 0.10)], n, PLANK.seed(5.0)));
    k.g.lathe(&[Vec2::new(rad(h) - 0.027, h - 0.055), Vec2::new(0.0, h - 0.055)], n, ICE);
    k.hat(v(0.022, h - 0.060, 0.022), 0.205, 0.15);
    if k.near() {
        // A ladle on the edge and a tap at the bottom.
        k.g.at(place(v(-0.17, h + 0.015, -0.17), Quat::from_rotation_y(0.8) * Quat::from_rotation_z(0.25)));
        k.g.lathe(&[Vec2::new(0.0, -0.05), Vec2::new(0.045, -0.05), Vec2::new(0.060, 0.03), Vec2::new(0.057, 0.03), Vec2::new(0.042, -0.045), Vec2::new(0.0, -0.045)], 12, BRASS);
        k.rod(v(-0.055, 0.025, 0.0), v(-0.27, 0.07, 0.0), 0.009, 5, BRASS);
        k.g.home();
        k.rod(v(0.0, 0.18, -0.27), v(0.0, 0.18, -0.36), 0.016, 7, BRASS);
        k.rod(v(0.0, 0.15, -0.345), v(0.0, 0.225, -0.345), 0.011, 6, BRASS);
        k.g.icicle(v(0.0, 0.152, -0.352), 0.09, 0.010, 5, ICE);
    }
    let m = k.pick(18, 7);
    let ring: Vec<Vec3> = (0..=m).map(|i| { let a = i as f32 / m as f32 * TAU; v(0.252 * a.cos(), 0.0, 0.252 * a.sin()) }).collect();
    k.drift(&ring, |_| 0.13, 0.38);
    k.done(0.45, true)
}

/// The bridge over the stream gully: the span runs along X, with a passage under it.
fn bridge(lod: u8) -> MeshData {
    let mut k = Kit::new(lod);
    let near = k.near();
    let (half, w) = (7.0, 1.2);
    let deck = 0.24;
    // The deck is slightly arched, boards across.
    let arch = |x: f32| 0.16 * (1.0 - (x / half).powi(2));
    let n = k.pick(58, 6);
    for i in 0..n {
        let x = -half + (i as f32 + 0.5) * 2.0 * half / n as f32;
        let h = hash1(i as f32 * 1.7);
        let slope = -0.32 * x / (half * half);
        k.g.at(place(v(x, deck + arch(x) - 0.03 - 0.006 * h, 0.02 * (h - 0.5)), Quat::from_rotation_z(slope)));
        k.slat(Vec3::ZERO, v(half / n as f32 * 0.93, 0.030, w), PLANK.seed(i as f32 * 2.3));
    }
    k.g.home();
    // The girders: two arched logs.
    let m = k.pick(12, 4);
    for z in [-0.82, 0.82] {
        let path: Vec<Vec3> = (0..=m).map(|i| { let x = -half - 0.15 + (2.0 * half + 0.3) * i as f32 / m as f32; v(x, deck + arch(x.clamp(-half, half)) - 0.235, z) }).collect();
        k.g.tube(&path, &[0.17], k.pick(9, 5), LOG.seed(z));
    }
    // Struts from the banks to the middle of the span.
    for s in [-1.0f32, 1.0] {
        for z in [-0.82, 0.82] {
            k.rod(v(s * 6.3, -1.75, z), v(s * 3.1, deck + arch(3.1) - 0.34, z), 0.105, 8, LOG.seed(s + z));
        }
        k.rod(v(s * 3.1, deck + arch(3.1) - 0.38, -1.15), v(s * 3.1, deck + arch(3.1) - 0.38, 1.15), 0.09, 8, LOG.seed(s * 3.0));
        // Stone abutments.
        if near {
            for j in 0..4 {
                for i in 0..4 {
                    let h = hash1((j * 7 + i) as f32 * 0.9 + s);
                    let c = v(s * (half - 0.22 - 0.10 * j as f32 + 0.10 * h), -0.12 - 0.46 * j as f32, -1.05 + 0.68 * i as f32 + if j % 2 == 0 { 0.0 } else { 0.24 });
                    pebble(&mut k, c, v(0.34, 0.29, 0.42), h * 40.0 + s, STONE);
                }
            }
        } else {
            k.slat(v(s * (half - 0.25), -0.80, 0.0), v(0.35, 0.80, 1.3), STONE);
        }
    }
    // The railing: posts with braces, a handrail, cross-braces.
    let bays = 6;
    for z in [-1.0f32, 1.0] {
        let zz = z * (w - 0.04);
        let at = |i: i32| { let x = -half + 0.35 + (2.0 * half - 0.7) * i as f32 / bays as f32; v(x, deck + arch(x), zz) };
        for i in 0..=bays {
            let q = at(i);
            k.rod(q - Vec3::Y * 0.40, q + Vec3::Y * 1.02, 0.062, 8, LOG.seed(i as f32 + z));
            k.hat(q + Vec3::Y * 1.012, 0.080, 0.095);
            if near && i % 2 == 0 {
                k.beam(q + v(0.0, 0.55, z * 0.02), q + v(0.0, -0.20, z * 0.42), Vec2::new(0.03, 0.035), Vec3::X, BEAM.seed(i as f32));
                k.beam(q + v(0.0, -0.22, -z * 0.5), q + v(0.0, -0.22, z * 0.46), Vec2::new(0.045, 0.045), Vec3::Y, BEAM.seed(i as f32 + 3.0));
            }
        }
        for i in 0..bays {
            let (a, b) = (at(i), at(i + 1));
            k.rod(a + Vec3::Y * 0.90, b + Vec3::Y * 0.90, 0.052, 8, LOG.seed(i as f32 * 3.0 + z));
            k.rod(a + Vec3::Y * 0.17, b + Vec3::Y * 0.17, 0.036, 6, LOG.seed(i as f32 * 5.0 + z));
            k.rod(a + Vec3::Y * 0.20, b + Vec3::Y * 0.86, 0.030, 6, LOG.seed(i as f32 * 7.0 + z));
            if near {
                k.rod(a + Vec3::Y * 0.86, b + Vec3::Y * 0.20, 0.030, 6, LOG.seed(i as f32 * 11.0 + z));
            }
            k.cornice(a + v(0.09, 0.940, 0.0), b + v(-0.09, 0.940, 0.0), 0.054, 0.10, 12);
        }
        // Snow on the deck by the railing, with a path trodden down the middle.
        let m = k.pick(30, 8);
        let path: Vec<Vec3> = (0..=m).map(|i| { let x = z * (half - 0.05) * (-1.0 + 2.0 * i as f32 / m as f32); v(x, deck + arch(x) + 0.01, z * (w + 0.02)) }).collect();
        k.both(|k| k.g.grid(
            m,
            k.pick(6, 3),
            |u, t| {
                let p = path[(u * m as f32).round() as usize];
                // The section of the drift: a sheer outer edge, a hump, a gentle tongue inwards.
                const S: [(f32, f32); 7] = [(0.0, -0.12), (-0.02, 0.45), (0.05, 0.92), (0.14, 1.0), (0.26, 0.66), (0.36, 0.25), (0.46, -0.12)];
                let (out, y) = S[(t * 6.0).round() as usize];
                let h = 0.19 * (0.5 + noise3(p * 1.3 + 5.0)) * smoothstep(-0.02, 0.05, u) * smoothstep(1.02, 0.95, u);
                p + v(0.0, y * h, -z * out * (0.6 + 0.8 * noise3(p * 0.9 + 11.0)))
            },
            |_, _, _| SNOW,
        ));
        k.icicles(v(-half + 0.8, deck + 0.02, z * (w - 0.01)), v(half - 0.8, deck + 0.02, z * (w - 0.01)), 34, 0.34);
    }
    // Ramps: the snow rises to the deck from the banks.
    for s in [-1.0f32, 1.0] {
        k.both(|k| k.g.grid(
            k.pick(6, 2),
            k.pick(10, 4),
            |a, b| {
                let u = if s > 0.0 { a } else { 1.0 - a };
                let zz = 1.0 - b * 2.0;
                let e = 1.0 - zz.abs().powi(4);
                let h = mix(deck + 0.035, -0.05, u * u * (3.0 - 2.0 * u)) * e - 0.10 * (1.0 - e);
                v(s * (half - 0.35 + 1.75 * u), h + 0.03 * (noise3(v(u * 4.0, s, zz * 4.0)) - 0.5) * (1.0 - u), zz * 1.75)
            },
            |_, _, _| SNOW,
        ));
    }
    k.done(0.9, false)
}

/// A bulb of the fairy lights: the origin is at the centre of the glass, the base points up to the
/// wire.
pub fn bulb() -> MeshData {
    let mut k = Kit::new(0);
    let glass = |t: f32| glow(Material::new(0.62 * (0.80 + 0.35 * t), 0.31 * (0.70 + 0.45 * t), 0.115 * (0.6 + 0.6 * t), 0.25), 9.0);
    // A pear: a ball at the bottom, narrowing towards the base.
    let r = 0.042;
    k.g.grid(
        8,
        6,
        |a, b| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let y = -(b * PI).cos();
            let s = if b <= 0.0 { 0.0 } else { (b * PI).sin().max(0.0) };
            let s = if b >= 1.0 { 0.42 } else { s.max(0.42 * smoothstep(0.6, 1.0, b)) };
            v(a.cos() * s * r, y * r * 1.18, a.sin() * s * r)
        },
        |_, b, _| glass(1.0 - (b - 0.4).abs()),
    );
    k.g.lathe(&[Vec2::new(0.0185, 0.044), Vec2::new(0.0205, 0.050), Vec2::new(0.0205, 0.072), Vec2::new(0.008, 0.082), Vec2::new(0.0, 0.083)], 7, DARK);
    let mut m = k.g.m;
    crate::geo::finish(&mut m);
    m
}

/// A point of a sagging wire: the same parabola the renderer places the bulbs along.
pub fn hang(a: Vec3, b: Vec3, sag: f32, u: f32) -> Vec3 {
    a.lerp(b, u) - Vec3::Y * 4.0 * sag * u * (1.0 - u)
}
/// A tube of a cable or wire in world coordinates.
pub fn cable(c: &Cable) -> MeshData {
    let mut k = Kit::new(0);
    wire(&mut k, c.a, c.b, c.sag, c.radius, 6);
    let mut m = k.g.m;
    crate::geo::finish(&mut m);
    m
}
fn wire(k: &mut Kit, a: Vec3, b: Vec3, sag: f32, r: f32, sides: usize) {
    let n = ((a.distance(b) / 0.9) as usize + (sag * 6.0) as usize).clamp(4, 96);
    let path: Vec<Vec3> = (0..=n).map(|i| hang(a, b, sag, i as f32 / n as f32)).collect();
    k.g.tube(&path, &[r], sides, Material::new(0.020, 0.018, 0.018, 0.55));
}
/// A whole string of fairy lights: the wire along its sag and the bulbs at equal shares.
pub fn garland(g: &Garland) -> MeshData {
    let mut k = Kit::new(0);
    wire(&mut k, g.a, g.b, g.sag, 0.009, 5);
    let one = bulb();
    for i in 0..g.bulbs {
        let p = hang(g.a, g.b, g.sag, (i as f32 + 0.5) / g.bulbs as f32) - Vec3::Y * 0.075;
        let mut b = one.clone();
        b.vertices.iter_mut().for_each(|q| q.pos = (Vec3::from(q.pos) + p).to_array());
        k.g.m.append(&b);
    }
    let mut m = k.g.m;
    crate::geo::finish(&mut m);
    m
}
