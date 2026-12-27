//! The skier's gear: skis with bindings, boots, poles, a helmet with goggles.
//!
//! Every part is in its own coordinates: metres, Y up, +Z forward, +X to the skier's left.
//! - Ski: the origin is on the top plane under the middle of the boot, the base is at y = −0.015.
//! - Boot: in the same frame as the ski (the binding has already raised the sole), so one matrix places both.
//! - Pole: the origin is in the middle of the grip, the tip is at (0, −1.10, 0).
//! - Helmet: the origin is at the centre of the head (`rig`: Head + (−0.02, 0.045, 0)), the face towards +Z. For bones
//!   where the face looks towards −X, add a rotation of −90° around Y.
use crate::{
    geo::{bake_ao, finish, finish_with},
    kit::{Kit, place},
    mesher::gradient,
    piece::{Normal, Piece, ribbon, sleeve},
    sdf::*,
};
use core3d::{
    mesh::{Dye, Material, MeshData, SkinWeights, SkinnedMesh},
    noise::noise3,
};
use glam::{Affine3A, Quat, Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const SKI_LENGTH: f32 = 1.72;
pub const SKI_WAIST: f32 = 0.084;
/// Full length of a pole from the top of the grip to the tip.
pub const POLE_LENGTH: f32 = 1.18;
/// The tip and tail of a ski along Z from the middle of the boot.
pub const SKI_TIP: f32 = 0.93;
pub const SKI_TAIL: f32 = SKI_TIP - SKI_LENGTH;
/// The ankle axis inside the boot: a convenient place for the foot joint.
pub const BOOT_ANKLE: Vec3 = v(0.0, 0.135, -0.045);
/// The middle of the upper edge of the shaft.
pub const BOOT_TOP: Vec3 = v(0.0, 0.360, 0.018);
/// Half the spread between the skis at which the sun on their tips adds up to a full circle.
pub const SKI_PAIR: f32 = 0.066;

const CREAM: Material = Material::new(0.80, 0.66, 0.45, 0.30);
const TEAL: Material = Material::new(0.032, 0.085, 0.115, 0.30);
const ORANGE: Material = Material::new(0.62, 0.17, 0.045, 0.36);
const GOLD: Material = Material::new(0.86, 0.46, 0.11, 0.30);
const RUBBER: Material = Material::new(0.040, 0.037, 0.038, 0.55);
const STEEL: Material = Material::new(0.38, 0.39, 0.41, 0.28);
const BRASS: Material = Material::new(0.42, 0.27, 0.10, 0.30);
const FLEECE: Material = Material { albedo: v(0.74, 0.62, 0.45), roughness: 0.95, snow: 0.0, emissive: 0.0, sheen: 0.5, sss: 0.25 };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkiPart {
    SkiL,
    SkiR,
    BootL,
    BootR,
    PoleL,
    PoleR,
    Helmet,
}
pub const SKI_PARTS: [SkiPart; 7] = [SkiPart::SkiL, SkiPart::SkiR, SkiPart::BootL, SkiPart::BootR, SkiPart::PoleL, SkiPart::PoleR, SkiPart::Helmet];

/// The whole set, in the order of `SKI_PARTS`.
pub struct SkiGear(pub Vec<MeshData>);
impl SkiGear {
    pub fn part(&self, p: SkiPart) -> &MeshData {
        &self.0[p as usize]
    }
    /// Attaches a part to the body: `at` places it in the bind pose, `skin` gives weights for a point in
    /// the part's coordinates (`rigid`, `ski_flex` or a function of your own).
    pub fn mount(&self, body: &mut SkinnedMesh, p: SkiPart, at: Affine3A, skin: impl Fn(Vec3) -> SkinWeights) {
        let mut m = self.part(p).clone();
        body.skin.extend(m.vertices.iter().map(|q| skin(q.pos.into())));
        for q in &mut m.vertices {
            q.pos = at.transform_point3(q.pos.into()).to_array();
            let n = at.transform_vector3(Vec3::new(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32)).normalize_or(Vec3::Y) * 127.0;
            q.normal[..3].copy_from_slice(&n.round().to_array().map(|x| x as i8));
        }
        body.mesh.append(&m);
    }
    /// Vertex order for the graphics card's cache. Call once, when everything is assembled.
    pub fn seal(body: &mut SkinnedMesh) {
        finish_with(&mut body.mesh, &mut body.skin);
    }
}
/// The whole part on one bone.
pub fn rigid(joint: u8) -> impl Fn(Vec3) -> SkinWeights {
    move |_| SkinWeights { joints: [joint, 0, 0, 0], weights: [255, 0, 0, 0] }
}
/// A ski with flexible ends: the middle on `mid`, the tip on `tip`, the tail on `tail`. Put the
/// joints of the ends at (0, 0, 0.36) and (0, 0, −0.32).
pub fn ski_flex(mid: u8, tip: u8, tail: u8) -> impl Fn(Vec3) -> SkinWeights {
    move |p| {
        let w = (smoothstep(0.26, 0.58, if p.z > 0.0 { p.z } else { -p.z + 0.04 }) * 255.0).round() as u8;
        SkinWeights { joints: [mid, if p.z > 0.0 { tip } else { tail }, 0, 0], weights: [255 - w, w, 0, 0] }
    }
}

/// All the gear at once; `lod1` is for shadows and distant views.
pub fn ski_gear(lod1: bool) -> SkiGear {
    SkiGear(SKI_PARTS.par_iter().with_max_len(1).map(|&p| ski_part(p, lod1)).collect())
}
pub fn ski_part(p: SkiPart, lod1: bool) -> MeshData {
    use SkiPart::*;
    match p {
        SkiL => ski(1.0, lod1),
        SkiR => ski(-1.0, lod1),
        BootL => boot(lod1),
        BootR => mirror(boot(lod1)),
        PoleL => pole(lod1),
        PoleR => mirror(pole(lod1)),
        Helmet => helmet(lod1),
    }
}

/// The right item from the left one.
fn mirror(mut m: MeshData) -> MeshData {
    for q in &mut m.vertices {
        q.pos[0] = -q.pos[0];
        q.normal[0] = -q.normal[0];
    }
    m.indices.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
    m
}
fn seal(mut m: MeshData, lod1: bool) -> MeshData {
    bake_ao(&mut m, 0.07, false, if lod1 { 12 } else { 32 }, 0.35);
    finish(&mut m);
    m
}
/// Slight wear and dust: clean plastic looks like a toy.
fn worn(mut m: Material, p: Vec3, k: f32) -> Material {
    m.albedo *= 1.0 - k + 2.0 * k * fbm3(p * 38.0);
    m
}

// ---------- ski ----------
fn half_width(z: f32) -> f32 {
    let w = SKI_WAIST * 0.5;
    let w = if z > 0.0 { mix(w, 0.0645, (z / 0.74).min(1.0).powi(2)) } else { mix(w, 0.057, (-z / 0.68).min(1.0).powi(2)) };
    let tip = ((z - 0.72) / (SKI_TIP - 0.72)).clamp(0.0, 1.0);
    let tail = ((-z - 0.70) / (-SKI_TAIL - 0.70)).clamp(0.0, 1.0);
    w * (1.0 - tip.powf(1.9)).max(0.0).powf(0.62) * (1.0 - tail.powf(3.0)).max(0.0).powf(0.5)
}
/// Height of the top plane: the tip curves up steeply, the tail only slightly.
fn rocker(z: f32) -> f32 {
    1.55 * (z - 0.66).max(0.0).powf(1.85) + 0.42 * (-z - 0.62).max(0.0).powf(1.7)
}
/// Thickness: stiffer under the boot, thinner towards the ends.
fn thick(z: f32) -> f32 {
    mix(0.015, 0.0085, smoothstep(0.30, 0.86, z.abs()))
}
fn top(z: f32) -> f32 {
    rocker(z) - (0.015 - thick(z))
}
fn ridge(x: f32, k: f32, ph: f32) -> f32 {
    let t = |f: f32| ((x * f + ph).rem_euclid(1.0) - 0.5).abs() * 2.0;
    0.74 * t(k) + 0.26 * t(k * 2.7)
}
/// The board design spread over the pair: the sun, ridges and waves continue from one ski to the other. `x` is
/// already in the pair's frame.
const ART: [fn(f32, f32) -> f32; 10] = [
    |x, z| Vec2::new(x, z - 0.665).length() - 0.066,
    |x, z| Vec2::new(x, z - 0.665).length() - 0.082,
    |x, z| Vec2::new(x, z - 0.665).length() - 0.090,
    |x, z| z - 0.465 - 0.150 * ridge(x, 3.4, 0.11),
    |x, z| z - 0.405 - 0.085 * ridge(x, 4.6, 0.80),
    |x, z| z - 0.518 - 0.035 * ridge(x, 13.0, 0.1),
    |x, z| (z * 9.0 + x * 8.0).sin() - 0.35,
    |x, z| z + 0.560 + 0.35 * x - 0.009,
    |x, z| z + 0.560 + 0.35 * x + 0.009,
    |x, z| z + 0.590 + 0.35 * x,
];
/// The base: two light grooves along the ski.
fn base_lines(p: Vec3) -> f32 {
    (p.x.abs() - 0.0135).abs() - 0.0038
}
fn ski(s: f32, lod1: bool) -> MeshData {
    let nv = if lod1 { 18 } else { 48 };
    let shape = |u: f32, t: f32| {
        let k = t * 2.0 - 1.0;
        let z = mix(SKI_TAIL, SKI_TIP, 0.5 - 0.5 * (0.40 * k + 0.60 * (k * FRAC_PI_2).sin()));
        let (hw, th) = (half_width(z), thick(z));
        // A topsheet with gentle bevels towards the edge, sidewall, edge, base.
        let q: [(f32, f32); 11] = [(1.0, 0.38), (0.90, 0.10), (0.62, 0.0), (0.0, -0.05), (-0.62, 0.0), (-0.90, 0.10), (-1.0, 0.38), (-1.0, 0.80), (-1.0, 1.0), (1.0, 1.0), (1.0, 0.80)];
        let (x, y) = q[(u * 11.0).round() as usize % 11];
        v(x * hw, top(z) - y * th, z)
    };
    let art = move |p: Vec3| -> [bool; 10] { std::array::from_fn(|k| ART[k](p.x + s * SKI_PAIR, p.z) < 0.0) };
    let mut b = Piece::raw(sleeve(11, nv, |u, t| shape(1.0 - u, t)), Normal::Crease(0.80)).target(if lod1 { 0 } else { 2100 });
    if !lod1 {
        b = b.fine(|p| if p.z > 0.40 && p.z < 0.76 { 0.030 } else { 0.09 });
        for f in ART {
            b = b.cut(move |p| f(p.x + s * SKI_PAIR, p.z));
        }
        // Straight lines one at a time: a face as wide as the ski would miss a single complex line.
        for x in [-0.0173f32, -0.0097, 0.0097, 0.0173] {
            b = b.cut(move |p| p.x - x);
        }
    }
    let b = b
        .region(move |c| {
            let y = (top(c.z) - c.y) / thick(c.z);
            if y > 0.97 {
                return if half_width(c.z) - c.x.abs() < 0.0035 { 21 } else if base_lines(c) < 0.0 { 23 } else { 24 };
            }
            if y > 0.82 {
                return 21;
            }
            if y > 0.40 {
                return 20;
            }
            let i = art(c);
            if i[4] {
                if i[9] { 9 } else if i[7] || i[8] { 6 } else if !i[6] { 5 } else { 4 }
            } else if i[3] {
                if i[5] { 2 } else { 3 }
            } else if i[0] {
                0
            } else if !i[1] && i[2] {
                1
            } else {
                8
            }
        })
        .mat(|r, p, _| {
            let mut m = match r {
                0 => Material::new(0.86, 0.46, 0.11, 0.25),
                1 | 6 => Material::new(0.80, 0.66, 0.45, 0.25),
                2 => Material::new(0.085, 0.215, 0.255, 0.25),
                3 => Material::new(0.72, 0.72, 0.68, 0.25),
                5 => Material::new(0.78, 0.40, 0.10, 0.25),
                8 => Material::new(0.032, 0.085, 0.115, 0.25),
                9 => Material::new(0.62, 0.20, 0.055, 0.25),
                20 => Material::new(0.62, 0.25, 0.07, 0.4),
                21 => Material::new(0.38, 0.39, 0.41, 0.3),
                23 => Material::new(0.80, 0.62, 0.38, 0.3),
                24 => Material::new(0.60, 0.22, 0.06, 0.3),
                _ => Material::new(0.045, 0.13, 0.16, 0.25),
            };
            m.albedo *= 0.92 + 0.16 * noise3(p * v(90.0, 1.0, 9.0));
            m
        })
        .dye(crate::rider::art_dye);
    let mut k = Kit::new(lod1 as u8);
    k.g.m = b.build(lod1).0;
    binding(&mut k);
    seal(k.g.m, lod1)
}
/// The binding: plate, toe and heel pieces, lever, ski brake.
fn binding(k: &mut Kit) {
    let near = k.near();
    let y0 = -0.001;
    k.board(v(0.0, y0 + 0.004, -0.02), v(0.031, 0.005, 0.275), RUBBER);
    // The toe piece: a housing with cheeks and two "wings" that hold the welt.
    let toe = |p: Vec3| {
        let q = v(p.x.abs(), p.y, p.z - 0.215);
        let mut d = smax(rbox(q - v(0.0, 0.026, 0.0), v(0.031, 0.026, 0.050), 0.010), (q - v(0.0, 0.004, -0.004)).length() - 0.056, 0.012);
        d = smax(d, (q.y - 0.040) * 0.9 + q.z * 0.44, 0.008); // sloping in front
        d = smin(d, cap(q, v(0.012, 0.045, -0.030), v(0.037, 0.045, -0.062), 0.0095, 0.0080), 0.010);
        d + 0.002 * smoothstep(0.002, 0.0, (q.y - 0.022).abs())
    };
    // The heel piece: an upright, a rod, a lever back and up.
    let heel = |p: Vec3| {
        let q = v(p.x.abs(), p.y, p.z + 0.215);
        let mut d = rbox(q - v(0.0, 0.030, 0.0), v(0.027, 0.030, 0.034), 0.010);
        d = smin(d, rbox(q - v(0.0, 0.051, 0.032), v(0.026, 0.009, 0.026), 0.007), 0.010);
        d = smin(d, rbox(q - v(0.0, 0.013, -0.042), v(0.020, 0.013, 0.030), 0.006), 0.008);
        d
    };
    let lever = |p: Vec3| {
        let q = v(p.x.abs(), p.y - 0.060, p.z + 0.232);
        let r = v(q.x, 0.92 * q.y + 0.38 * q.z, 0.92 * q.z - 0.38 * q.y);
        smax(rbox(r - v(0.0, 0.004, -0.032), v(0.021, 0.007, 0.044), 0.006), -(r - v(0.0, 0.016, -0.055)).length() + 0.019, 0.004)
    };
    let (cell, n) = if near { (0.0040, [560, 380, 240]) } else { (0.0075, [70, 60, 24]) };
    k.g.solid(&toe, v(-0.055, -0.004, 0.13), v(0.055, 0.065, 0.28), cell, n[0], true, |p, n| worn(if p.y < 0.022 { RUBBER } else if p.z < 0.176 { STEEL } else if p.y > 0.036 && n.y > 0.6 && p.x.abs() < 0.014 { CREAM } else { ORANGE }, p, 0.05));
    k.g.solid(&heel, v(-0.045, -0.004, -0.30), v(0.045, 0.075, -0.14), cell, n[1], true, |p, _| worn(if p.y < 0.020 { RUBBER } else if p.z > -0.182 { STEEL } else { ORANGE }, p, 0.05));
    k.g.solid(&lever, v(-0.035, 0.035, -0.34), v(0.035, 0.115, -0.19), cell, n[2], true, |p, _| worn(CREAM, p, 0.05));
    if !near {
        return;
    }
    // Supports under the sole and the ski brake: an arc under the heel, rods along the ski with
    // pads.
    k.board(v(0.0, 0.021, 0.112), v(0.028, 0.0125, 0.026), STEEL);
    k.board(v(0.0, 0.021, -0.112), v(0.028, 0.0125, 0.032), RUBBER);
    for e in [-1.0f32, 1.0] {
        let a = |x: f32, y: f32, z: f32| v(e * x, y, z);
        k.g.tube(&[a(0.015, 0.016, -0.135), a(0.044, 0.018, -0.140), a(0.0505, 0.020, -0.155), a(0.0515, 0.026, -0.225)], &[0.0024], 6, STEEL);
        k.g.tube(&[a(0.0515, 0.025, -0.215), a(0.0520, 0.029, -0.262), a(0.0520, 0.032, -0.285)], &[0.0042, 0.0055, 0.0035], 6, RUBBER);
    }
    // The adjustment window and bolts.
    k.slat(v(0.0, 0.0335, 0.258), v(0.010, 0.004, 0.006), CREAM);
    for (x, z) in [(0.022, 0.07), (-0.022, 0.07), (0.022, -0.06), (-0.022, -0.06)] {
        k.g.lathe_at(v(x, y0 + 0.008, z), &[Vec2::new(0.0045, 0.0), Vec2::new(0.0040, 0.0025), Vec2::new(0.0, 0.0025)], 6, STEEL);
    }
}

// ---------- boot ----------
const SOLE: f32 = 0.034;
/// The axis of the shaft, leaning forward.
fn shaft(y: f32) -> f32 {
    mix(-0.050, 0.030, (y - 0.10) / 0.28)
}
fn shaft_d(p: Vec3, r: f32) -> f32 {
    let q = Vec2::new(p.x, (p.z - shaft(p.y)) * 0.93);
    let g = r + 0.012 * smoothstep(0.16, 0.36, p.y);
    (q.length() - g) * 0.94
}
/// The lower edge of the cuff: in an arc from the ankle to the instep and up to the back.
fn cuff_low(p: Vec3) -> f32 {
    let z = p.z - shaft(p.y);
    0.176 + 0.30 * z + 0.9 * (z.max(0.0)).powi(2) - 0.035 * smoothstep(0.03, 0.062, p.x.abs())
}
fn cuff_high(p: Vec3) -> f32 {
    0.338 + 0.22 * (p.z - shaft(p.y))
}
fn boot_shell(p: Vec3) -> f32 {
    let toe = 1.0 - 0.10 * smoothstep(0.0, 0.13, p.z);
    let f = v(p.x / toe, p.y, p.z);
    let foot = cap(f * v(0.95, 1.0, 1.0), v(0.0, 0.084, -0.086), v(0.0, 0.074, 0.098), 0.0445, 0.046);
    let mut d = smin(foot, smax(shaft_d(p, 0.055), p.y - 0.30, 0.01), 0.038);
    // Flat sides at the toe: a plastic shell, not a sock.
    d = smin(d, rbox(p - v(0.0, 0.070, 0.045), v(0.045 * toe, 0.024, 0.098), 0.016), 0.020);
    d = smax(d, SOLE + 0.012 - p.y, 0.004);
    // Stiffening ribs and the overlap joint along the instep.
    d += 0.0030 * smoothstep(0.0035, 0.0, (p.x - 0.012 - 0.25 * (p.z - 0.02)).abs()) * smoothstep(0.095, 0.105, p.y) * smoothstep(-0.02, 0.02, p.z);
    d += 0.0026 * smoothstep(0.003, 0.0, (p.y - 0.064 - 0.010 * smoothstep(0.05, 0.12, p.z)).abs());
    let sole = rbox(p - v(0.0, SOLE + 0.009, 0.0), v(0.034 - 0.006 * smoothstep(0.10, 0.155, p.z.abs()), 0.009, 0.157), 0.005) + 0.004 * smoothstep(0.55, 0.8, (p.z * 300.0).sin()) * smoothstep(SOLE + 0.004, SOLE, p.y);
    d.min(sole)
}
fn cuff(p: Vec3) -> f32 {
    let d = shaft_d(p, 0.0645) - 0.004 * smoothstep(0.020, 0.012, p.x.abs()) * smoothstep(-0.02, -0.05, p.z - shaft(p.y)); // the spine of the back
    let d = smax(d, (cuff_low(p) - p.y).max(p.y - cuff_high(p)) * 0.95, 0.004);
    // Hollow inside: that is where the shin goes.
    let d = smax(d, -shaft_d(p, 0.0535).max(0.295 - p.y), 0.002);
    d + 0.0028 * smoothstep(0.003, 0.0, (p.x - 0.014).abs()) * smoothstep(0.0, 0.03, p.z - shaft(p.y))
}
fn liner(p: Vec3) -> f32 {
    let bump = 0.0035 * (noise3(p * 105.0) - 0.5) + 0.003 * (noise3(p * 48.0) - 0.5);
    let d = (shaft_d(p, 0.0495).abs() - 0.0075).max(-1.0);
    let y = p.y - cuff_high(p);
    smax(smax(d, y - 0.024, 0.011), -0.040 - y, 0.004) + bump
}
fn boot(lod1: bool) -> MeshData {
    let l = lod1;
    let mut m = Piece::sdf(boot_shell, v(-0.07, 0.030, -0.17), v(0.07, 0.31, 0.17), 0.0052, 1300, false, l)
        .cut(|p| p.y - SOLE - 0.0165)
        .region(|c| (c.y > SOLE + 0.0165) as u32)
        .mat(|r, p, _| {
            // The toe and the sole are dark, the shell is cream.
            worn(if r == 0 { RUBBER } else { Material::new(0.74, 0.61, 0.42, 0.36) }, p, if r == 0 { 0.1 } else { 0.05 })
        })
        .build(l)
        .0;
    let stripe = |p: Vec3| p.y - cuff_high(p) + 0.018;
    m.append(
        &Piece::sdf(cuff, v(-0.09, 0.11, -0.14), v(0.09, 0.38, 0.13), 0.0050, 1100, false, l)
            .band(stripe, 0.0055)
            .region(move |c| (stripe(c).abs() < 0.0055 && shaft_d(c, 0.058) > 0.0) as u32)
            .mat(|r, p, _| worn([Material::new(0.040, 0.112, 0.135, 0.34), GOLD][r as usize], p, 0.05))
            .dye(|r| [Dye::Sky, Dye::Sun][r as usize])
            .build(l)
            .0,
    );
    m.append(&Piece::sdf(liner, v(-0.09, 0.27, -0.12), v(0.09, 0.42, 0.14), 0.0052, 640, false, l).mat(|_, p, _| { let mut m = FLEECE; m.albedo *= mix(0.55, 1.12, smoothstep(0.25, 0.75, noise3(p * 105.0))); m }).build(l).0);
    // Buckled straps: the outer side (+X) carries the lever, the inner one the toothed ladder.
    let mut k = Kit::new(l as u8);
    let all = |p: Vec3| boot_shell(p).min(cuff(p));
    let c = |a: f32, y: f32, z: f32, r: f32| v(a.sin() * r, y, z + a.cos() * r);
    let foot = |z: f32, y: f32, w: f32| -> Vec<Vec3> { [-1.45f32, -0.85, -0.3, 0.3, 0.85, 1.45].iter().map(|a| v(a.sin() * 0.055, y + a.cos() * 0.050, z - 0.012 * a.cos() * w)).collect() };
    let leg = |y: f32| -> Vec<Vec3> { [-1.5f32, -0.95, -0.35, 0.25, 0.85, 1.5].iter().map(|&a| c(a, y + 0.012 * a.cos(), shaft(y), 0.088)).collect() };
    for (g, w) in [(foot(0.090, 0.078, 1.0), 0.0085), (foot(0.036, 0.092, 2.0), 0.0085), (leg(0.226), 0.0095), (leg(0.284), 0.0095)] {
        let r = ribbon(&all, &g, k.pick(16, 5), 0.0008, &|t| w * (1.0 - 0.25 * smoothstep(0.86, 1.0, t)), 0.0032);
        let strap = Piece::raw(r, Normal::Crease(0.6)).mat(|_, p, _| worn(RUBBER, p, 0.08)).build(l).0;
        k.g.home();
        k.g.m.append(&strap);
        // The lever lies on the outer third of the strap.
        let (mut p, d) = (g[4].lerp(g[3], 0.45), (g[4] - g[3]).normalize());
        for _ in 0..10 {
            p -= gradient(&all, p, 0.004) * (all(p) - 0.0045) * 0.8;
        }
        let n = gradient(&all, p, 0.008);
        let side = n.cross(d).normalize();
        k.g.at(Affine3A::from_mat3_translation(glam::Mat3::from_cols(side, n, side.cross(n)), p));
        k.board(v(0.0, 0.0010, 0.0), v(w * 1.10, 0.0030, 0.0155), BRASS);
        if !l {
            k.board(v(0.0, 0.0050, 0.0035), v(w * 0.70, 0.0022, 0.0165), ORANGE);
            k.rod(v(-w * 1.25, 0.0032, -0.0125), v(w * 1.25, 0.0032, -0.0125), 0.0024, 6, STEEL);
        }
    }
    k.g.home();
    // The hinge of the cuff on both sides.
    for e in [-1.0f32, 1.0] {
        let mut p = v(e * 0.075, 0.158, shaft(0.158));
        for _ in 0..10 {
            p -= gradient(&all, p, 0.004) * all(p) * 0.8;
        }
        k.g.at(place(p, Quat::from_rotation_z(-e * FRAC_PI_2)));
        k.g.lathe(&[Vec2::new(0.0125, -0.004), Vec2::new(0.0125, 0.0022), Vec2::new(0.0100, 0.0040), Vec2::new(0.0045, 0.0040), Vec2::new(0.0035, 0.0028), Vec2::new(0.0, 0.0028)], k.pick(14, 6), BRASS);
    }
    m.append(&k.g.m);
    seal(m, l)
}

// ---------- pole ----------
fn pole(lod1: bool) -> MeshData {
    let mut k = Kit::new(lod1 as u8);
    let g = &mut k.g;
    let lo = 0.080 - POLE_LENGTH;
    let s = if lod1 { 6 } else { 14 };
    let p = Vec2::new;
    // A grip with finger rests: a wave in front, the section slightly oval.
    let rubber = |q: Vec3| worn(if (q.y + 0.066).abs() < 0.0045 { GOLD } else { RUBBER }, q, 0.12);
    // The lower edge narrows to the shaft, so that no gap shows from inside.
    let grip = |a: f32, y: f32| {
        let body = mix(0.0140, 0.0162, smoothstep(-0.07, 0.05, y)) + 0.0062 * smoothstep(0.052, 0.070, y) + 0.0045 * smoothstep(-0.062, -0.074, y);
        let fingers = 0.0022 * (y * TAU / 0.024 + 1.0).cos() * smoothstep(-0.060, -0.050, y) * smoothstep(0.052, 0.042, y);
        let r = body + fingers * (0.5 + 0.5 * a.cos());
        let end = (1.0 - ((y - 0.070) / 0.0101).clamp(0.0, 1.0).powi(2)).max(0.0).sqrt();
        v(a.sin() * r * 0.90, y, a.cos() * r * 1.10 + 0.0025 * smoothstep(0.03, 0.07, y)) * v(end, 1.0, end) * if y < -0.0815 { v(0.45, 1.0, 0.45) } else { Vec3::ONE }
    };
    let (nu, nv) = if lod1 { (6, 5) } else { (14, 26) };
    g.grid(nu, nv, |u, t| grip(if u >= 1.0 { 0.0 } else { u * TAU }, mix(-0.082, 0.0801, t)), |_, _, q| rubber(q));
    // The shaft tapers towards the tip; the colour bands are the same as on the skis.
    let ys: &[(f32, f32, Material)] = &[(-0.080, 0.0088, TEAL), (-0.200, 0.0086, TEAL), (-0.200, 0.0086, CREAM), (-0.212, 0.0086, CREAM), (-0.212, 0.0086, ORANGE), (-0.300, 0.0084, ORANGE), (-0.300, 0.0084, CREAM), (-0.312, 0.0084, CREAM), (-0.312, 0.0084, TEAL), (-0.800, 0.0070, TEAL), (-0.800, 0.0070, GOLD), (-0.830, 0.0068, GOLD), (-0.830, 0.0068, STEEL), (-1.020, 0.0060, STEEL)];
    for w in ys.windows(2).filter(|w| w[0].0 != w[1].0) {
        let from = g.m.vertices.len();
        g.lathe(&[p(w[1].1, w[1].0), p(w[0].1, w[0].0)], if lod1 { 5 } else { 10 }, w[0].2);
        // The shaft matches the topsheet of the skis, and its bands are gold and light for
        // everyone.
        if w[0].2 == TEAL {
            g.m.vertices[from..].iter_mut().for_each(|q| q.wind[1] = Dye::Sky as u8);
        }
    }
    g.both(|g| g.lathe(&[p(0.0, lo), p(0.0022, lo + 0.002), p(0.0040, lo + 0.022), p(0.0078, lo + 0.026), p(0.0085, lo + 0.050), p(0.0072, lo + 0.082)], s, STEEL));
    // The basket: a sun disc with rays for spokes.
    let y = lo + 0.052;
    let n = if lod1 { 8 } else { 24 };
    let ring = |r0: f32, r1: f32, h: f32| move |u: f32, t: f32| {
        let a = if u >= 1.0 { 0.0 } else { -u * TAU };
        let c = t * TAU;
        let r = (r0 + r1) * 0.5 + (r1 - r0) * 0.5 * c.cos();
        v(a.cos() * r, y + 0.010 * smoothstep(0.0, 0.05, r) + h * c.sin(), a.sin() * r)
    };
    g.grid(n, if lod1 { 3 } else { 6 }, |u, t| ring(0.0385, 0.0470, 0.0032)(u, if t >= 1.0 { 0.0 } else { t }), |_, _, q| worn(ORANGE, q, 0.06));
    g.lathe(&[p(0.0075, y - 0.008), p(0.0140, y - 0.006), p(0.0140, y + 0.004), p(0.0085, y + 0.014), p(0.0065, y + 0.016)], s, RUBBER);
    let spokes = if lod1 { 4 } else { 8 };
    for i in 0..spokes {
        let a = i as f32 / spokes as f32 * TAU;
        let d = v(a.cos(), 0.0, a.sin());
        g.tube(&[d * 0.010 + Vec3::Y * y, d * 0.026 + Vec3::Y * (y + 0.004), d * 0.041 + Vec3::Y * (y + 0.0088)], &[0.0040, 0.0024, 0.0030], if lod1 { 3 } else { 5 }, GOLD);
    }
    // The wrist strap: a loop around the wrist, at the back and outside.
    let path = |t: f32| {
        let a = t * TAU;
        v(0.010 * a.sin() + 0.022 * (1.0 - a.cos()) * 0.5, 0.058 - 0.066 * (1.0 - a.cos()) * 0.5 - 0.012 * a.sin(), -0.014 - 0.040 * (1.0 - a.cos()) * 0.5 - 0.034 * a.sin())
    };
    let nt = if lod1 { 8 } else { 26 };
    for e in [1.0f32, -1.0] {
        g.both(|g| g.grid(
            nt,
            if lod1 { 1 } else { 4 },
            |t, x| {
                let t = if t >= 1.0 { 0.0 } else { t };
                let d = (path((t + 0.01).rem_euclid(1.0)) - path((t - 0.01).rem_euclid(1.0))).normalize();
                let side = (Vec3::X - d * d.x).normalize();
                let n = d.cross(side);
                let x = x * 2.0 - 1.0;
                path(t) + side * x * 0.0085 * e + n * ((0.0003 + 0.0009 * (1.0 - x.abs().powi(6))) * e)
            },
            |_, x, q| worn(if (x - 0.5).abs() < 0.2 { CREAM } else { Material { sheen: 0.2, roughness: 0.8, ..ORANGE } }, q, 0.12),
        ));
    }
    seal(k.g.m, lod1)
}

// ---------- helmet ----------
/// Azimuth from the face: 0 is forward, ±π is back.
fn around(p: Vec3) -> f32 {
    p.x.atan2(p.z)
}
/// The lower edge of the shell: high above the goggles, down behind the temples.
fn rim(p: Vec3) -> f32 {
    let a = around(p).abs();
    mix(mix(0.050, -0.030, smoothstep(0.92, 1.55, a)), -0.050, smoothstep(1.7, 2.6, a))
}
/// A length correction where the edge runs steeply: without it the field is off by a factor of two.
fn rim_k(p: Vec3) -> f32 {
    let t = ((around(p).abs() - 0.92) / 0.63).clamp(0.0, 1.0);
    1.0 / (1.0 + (6.0 * t * (1.0 - t) * 0.94).powi(2)).sqrt()
}
fn outer(p: Vec3) -> f32 {
    ellipsoid(p - v(0.0, 0.004, -0.006), v(0.1345, 0.1450, 0.1460))
}
fn vents(p: Vec3) -> f32 {
    let x = p.x.abs();
    [(0.030, 0.045, -0.015), (0.030, -0.055, -0.105), (0.066, 0.030, -0.040)].iter().fold(1.0f32, |d, &(c, a, b)| {
        let q = Vec2::new(x - c - 0.10 * (p.z - a).abs().min(0.1), p.z);
        d.min(seg2(q, Vec2::new(0.0, a), Vec2::new(0.0, b)) - 0.0075)
    })
}
fn shell(p: Vec3) -> f32 {
    let o = outer(p);
    let r = rim(p);
    let mut d = o;
    // A visor and a raised crest with two embossed panels at the sides.
    let a = around(p).abs();
    d -= 0.008 * smoothstep(0.020, 0.0, (p.y - r - 0.006).abs()) * smoothstep(1.05, 0.75, a);
    if p.y > 0.0 {
        d -= 0.0035 * smoothstep(0.052, 0.046, p.x.abs() + 0.10 * p.z.max(0.0)) * smoothstep(0.03, 0.06, p.y);
        d += 0.0060 * smoothstep(0.0030, -0.0040, vents(p)) * smoothstep(0.075, 0.09, p.y);
    }
    d += 0.0022 * smoothstep(0.0028, 0.0, (p.y - r - 0.020).abs()) * smoothstep(0.85, 1.15, a);
    d = smax(d, (r - p.y) * rim_k(p), 0.007);
    smax(d, -(o + 0.0135), 0.003)
}
/// Sheepskin: a fluffy edge under the shell, and earflaps.
fn fleece(p: Vec3) -> f32 {
    let a = around(p).abs();
    let r = rim(p);
    let q = Vec2::new(outer(p) + 0.0115, (p.y - r) * rim_k(p) + 0.004);
    let edge = q.length() - mix(0.0075, 0.0135, smoothstep(0.8, 1.2, a));
    let ear = ellipsoid(v(p.x.abs(), p.y, p.z) - v(0.1065, -0.040, 0.004), v(0.0265, 0.052, 0.040));
    let d = smin(edge, ear, 0.02);
    if d > 0.02 {
        return d;
    }
    let tuft = noise3(p * 95.0);
    // The fur is pressed down under the strap and by the cheeks.
    d - 0.0075 * (tuft - 0.45) - 0.004 * (noise3(p * 45.0) - 0.5)
}
fn goggles(p: Vec3) -> (f32, f32, f32) {
    let q = p - v(0.0, -0.002, -0.001);
    let ang = around(q);
    let rho = Vec2::new(q.x, q.z).length() + 1.67 * q.y * q.y;
    let notch = 0.016 * (-(ang * 0.112 / 0.018).powi(2)).exp();
    let y = q.y + 0.002;
    (rho, rrect(Vec2::new(ang * 0.112, y - notch * smoothstep(0.01, -0.03, y)), Vec2::new(0.099, 0.039), 0.029), y)
}
/// The goggle strap: in front it hides in the frame, then runs over the shell.
fn strap(u: f32, w: f32, off: f32) -> Vec3 {
    let a = u * TAU;
    let (s, c) = a.sin_cos();
    let back = smoothstep(0.62, 0.05, c);
    let y = 0.004 - 0.004 * back + w * mix(1.0, 1.12, back);
    let ring = v(s, 0.0, c);
    // A ray from the axis to the shell.
    let mut r = 0.150;
    for _ in 0..14 {
        r -= outer(ring * r + Vec3::Y * y) * 0.9;
    }
    ring * (mix(0.110, r + 0.0035, back) + off) + Vec3::Y * y
}
fn helmet(lod1: bool) -> MeshData {
    let l = lod1;
    // Stripes along the crest and a sun on the front: the same emblem as on the skis.
    let mid = |p: Vec3| p.x.abs() + 0.10 * p.z.max(0.0);
    let sun = |p: Vec3| Vec2::new(p.x, (p.y - 0.083) * 1.15).length();
    let rays = move |p: Vec3| {
        let q = Vec2::new(p.x, (p.y - 0.083) * 1.15);
        (sun(p) - 0.0215).abs() - 0.0045 + 0.02 * smoothstep(0.35, 0.60, 0.5 - 0.5 * (q.x.atan2(q.y) * 10.0).cos())
    };
    let front = |p: Vec3| p.z > 0.05 && p.y > 0.055;
    let mut m = Piece::sdf(shell, v(-0.16, -0.07, -0.17), v(0.16, 0.17, 0.17), 0.0054, 3000, false, l)
        .fine(move |p| if !l && front(p) && sun(p) < 0.035 { 0.010 } else if !l && p.y > 0.07 && vents(p).abs() < 0.008 { 0.008 } else { 1.0 })
        .band(move |p| mid(p) - 0.0275, 0.0040)
        .cut(|p| if p.y > 0.07 { vents(p) } else { 1.0 })
        .cut(move |p| if front(p) { sun(p) - 0.0125 } else { 1.0 })
        .cut(move |p| if front(p) { rays(p) } else { 1.0 })
        .region(move |c| {
            if outer(c) < -0.0105 {
                return 4;
            }
            if c.y > 0.07 && vents(c) < 0.0 {
                return 3;
            }
            if front(c) && (sun(c) < 0.0125 || rays(c) < 0.0) {
                return 2;
            }
            if c.y > 0.03 && (mid(c) - 0.0275).abs() < 0.0040 && !(front(c) && sun(c) < 0.032) { 1 } else { 0 }
        })
        .mat(|r, p, _| worn([ORANGE, CREAM, GOLD, RUBBER, Material::new(0.10, 0.07, 0.05, 0.9)][r as usize], p, 0.05))
        .dye(|r| [Dye::Hat, Dye::HatTrim, Dye::Pom, Dye::None, Dye::None][r as usize])
        .build(l)
        .0;
    m.append(
        &Piece::sdf(fleece, v(-0.15, -0.11, -0.16), v(0.15, 0.08, 0.16), 0.0056, 2000, false, l)
            .mat(|_, p, _| {
                let mut m = FLEECE;
                m.albedo *= mix(0.50, 1.15, smoothstep(0.25, 0.72, noise3(p * 95.0)));
                m
            })
            .build(l)
            .0,
    );
    // The frame and mirrored lens are like the snowboarder's, but the frame is turquoise.
    let frame = |p: Vec3| {
        let (rho, r, _) = goggles(p);
        let ring = smax((rho - 0.1135).abs() - 0.0155, (r + 0.0035).abs() - 0.0065, 0.005);
        ring.min(rbox(v(p.x.abs(), p.y, p.z) - v(0.1125, 0.002, 0.040), v(0.010, 0.013, 0.013), 0.004))
    };
    let lens = |p: Vec3| {
        let (rho, r, _) = goggles(p);
        smax((rho - 0.1240).abs() - 0.0045, r + 0.0075, 0.003)
    };
    let (lo, hi) = (v(-0.14, -0.06, -0.02), v(0.14, 0.06, 0.16));
    m.append(&Piece::sdf(frame, lo, hi, 0.0038, 1500, true, l).mat(|_, p, _| worn(Material::new(0.055, 0.135, 0.150, 0.42), p, 0.06)).dye(|_| Dye::Sky).build(l).0);
    m.append(
        &Piece::sdf(lens, lo, hi, 0.0045, 440, false, l)
            .mat(|_, p, _| {
                // Raspberry below, gold above: a reflection of the sunset.
                let mut m = Material::new(0.0, 0.0, 0.0, 0.10);
                m.albedo = v(0.34, 0.055, 0.075).lerp(v(0.55, 0.23, 0.05), smoothstep(-0.032, 0.036, p.y + 0.12 * p.x));
                m
            })
            .build(l)
            .0,
    );
    let ring = sleeve(if l { 4 } else { 10 }, if l { 20 } else { 60 }, |u, t| {
        let (s, c) = (u * TAU).sin_cos();
        strap(t * 0.9999, 0.0150 * c.signum() * c.abs().powf(0.4), 0.0021 * s)
    });
    // A zigzag along the strap: a knitted motif in place of the hat.
    let zig = |p: Vec3| {
        let a = (around(p) * 16.0 / PI).rem_euclid(1.0);
        p.y + 0.004 * smoothstep(0.62, 0.05, around(p).cos()) - 0.004 - ((a - 0.5).abs() * 4.0 - 1.0) * 0.0058
    };
    m.append(
        &Piece::raw(ring, Normal::Crease(0.5))
            .target(if l { 0 } else { 1100 })
            .fine(move |_| if l { 1.0 } else { 0.012 })
            .band(zig, 0.0026)
            .region(move |c| (zig(c).abs() < 0.0026) as u32)
            .mat(|r, p, _| worn([Material { sheen: 0.15, roughness: 0.8, ..TEAL }, Material { sheen: 0.15, roughness: 0.8, ..CREAM }][r as usize], p, 0.1))
            .dye(|r| [Dye::Sky, Dye::None][r as usize])
            .build(l)
            .0,
    );
    // The strap holder at the back of the head and the chin strap with its buckle.
    let mut k = Kit::new(l as u8);
    let b = strap(0.5, 0.0, 0.0);
    k.board(b + v(0.0, 0.001, -0.003), v(0.013, 0.024, 0.0035), RUBBER);
    k.board(b + v(0.0, -0.004, -0.0065), v(0.006, 0.010, 0.0030), BRASS);
    let face = |p: Vec3| smin((p * v(1.04, 0.9, 1.0)).length() - 0.099, ellipsoid(p - v(0.0, -0.070, 0.040), v(0.047, 0.039, 0.051)), 0.04).min(fleece(p));
    let guide: Vec<Vec3> = [(-0.118, -0.070, 0.006), (-0.092, -0.096, 0.020), (-0.045, -0.118, 0.040), (0.0, -0.125, 0.048), (0.045, -0.118, 0.040), (0.092, -0.096, 0.020), (0.118, -0.070, 0.006)].iter().map(|p| v(p.0, p.1, p.2)).collect();
    let chin = Piece::raw(ribbon(&face, &guide, if l { 6 } else { 22 }, 0.0015, &|_| 0.0080, 0.0022), Normal::Crease(0.6)).mat(|_, p, _| worn(Material { sheen: 0.1, roughness: 0.75, ..RUBBER }, p, 0.12)).build(l).0;
    k.g.m.append(&chin);
    if !l {
        let mut c = v(0.050, -0.116, 0.038);
        for _ in 0..10 {
            c -= gradient(&face, c, 0.004) * (face(c) - 0.0050) * 0.8;
        }
        let n = gradient(&face, c, 0.01);
        let d = (v(0.045, 0.022, -0.020) - n * v(0.045, 0.022, -0.020).dot(n)).normalize();
        k.g.at(Affine3A::from_mat3_translation(glam::Mat3::from_cols(n.cross(d), n, d), c));
        k.board(Vec3::ZERO, v(0.0100, 0.0030, 0.0130), ORANGE);
    }
    m.append(&k.g.m);
    seal(m, l)
}
