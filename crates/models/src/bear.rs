//! The brown bear: body and head from distance fields in the `BEAR_BIND` pose, with long strands of fur
//! over them. Sizes in this file are for an animal 1.15 m at the withers; the finished mesh is stretched to
//! the real height, `BEAR_SCALE`. Strands are gathered into tufts: each tuft has a shared tip, a light
//! crown and dark gaps between neighbours.
use crate::{
    geo::{Geo, bake_ao, finish_with, hash1, lerp},
    kit::SNOW,
    mesher::gradient,
    piece::{Piece, W},
    sdf::*,
    tree::lock_uv,
};
use core3d::{
    actors::{BEAR_BIND, BEAR_SCALE, BearBone, BearBone::*},
    mesh::{FLAG_ALPHA_TEST, FLAG_TWO_SIDED, Material, MeshData, SkinWeights, SkinnedMesh, Vertex, unorm},
    noise::noise3,
    rig::BONES,
};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::sync::LazyLock;

const fn fur_mat(r: f32, g: f32, b: f32) -> Material {
    Material { albedo: v(r, g, b), roughness: 0.80, snow: 0.0, emissive: 0.0, sheen: 0.45, sss: 0.30 }
}
/// Undercoat, the middle of a hair and sun-bleached tips.
const ROOT: Material = fur_mat(0.040, 0.023, 0.014);
const MID: Material = fur_mat(0.143, 0.084, 0.047);
const TIP: Material = fur_mat(0.390, 0.256, 0.153);
/// The paws are darker and slightly redder than the back.
const LEG_MID: Material = fur_mat(0.088, 0.051, 0.030);
const LEG_TIP: Material = fur_mat(0.215, 0.132, 0.080);
const MUZZLE: Material = fur_mat(0.232, 0.170, 0.120);
const NOSE: Material = Material::new(0.017, 0.015, 0.016, 0.26);
const LIP: Material = Material::new(0.022, 0.016, 0.015, 0.45);
const GUM: Material = Material { sss: 0.4, ..Material::new(0.170, 0.036, 0.034, 0.42) };
const TONGUE: Material = Material { sss: 0.5, ..Material::new(0.420, 0.120, 0.105, 0.40) };
const TOOTH: Material = Material { sss: 0.3, ..Material::new(0.700, 0.610, 0.440, 0.34) };
const CLAW: Material = Material::new(0.090, 0.070, 0.055, 0.36);

const fn j(b: BearBone) -> Vec3 {
    let p = BEAR_BIND[b as usize];
    v(p.x / BEAR_SCALE, p.y / BEAR_SCALE, p.z / BEAR_SCALE)
}
fn one(b: BearBone) -> W {
    let mut w = W([0.0; BONES]);
    w.0[b as usize] = 1.0;
    w
}
fn flip(p: Vec3) -> Vec3 {
    v(p.x.abs(), p.y, p.z)
}

// ---------- shape ----------
fn torso(p: Vec3) -> f32 {
    let q = flip(p);
    // The heaviest part is in front: the barrel of the chest and the shoulder blades; towards the
    // rump the body is slightly narrower and lower.
    let chest = ellipsoid(p - v(0.0, 0.730, 0.190), v(0.322, 0.365, 0.350));
    let belly = ellipsoid(p - v(0.0, 0.695, -0.170), v(0.325, 0.350, 0.440));
    let rump = ellipsoid(p - v(0.0, 0.782, -0.455), v(0.305, 0.315, 0.290));
    let hump = ellipsoid(p - v(0.0, 0.925, 0.080), v(0.205, 0.195, 0.310));
    let blade = ellipsoid(q - v(0.195, 0.790, 0.230), v(0.150, 0.285, 0.200));
    let d = smin(smin(chest, belly, 0.18), rump, 0.18);
    let d = smin(smin(d, hump, 0.20), blade, 0.10);
    // A thick neck without a waist, with a mane under it down to the chest.
    let neck = cap(p, v(0.0, 0.880, 0.28), v(0.0, H.y - 0.085, H.z - 0.06), 0.285, 0.222);
    let ruff = ellipsoid(p - v(0.0, 0.790, 0.420), v(0.225, 0.270, 0.170));
    let tail = cap(p, v(0.0, 0.84, -0.70), v(0.0, 0.770, -0.765), 0.050, 0.034);
    smin(smin(smin(d, neck, 0.16), ruff, 0.14), tail, 0.05)
}
fn fore(q: Vec3) -> f32 {
    let (s, e, w) = (j(ShoulderL), j(ElbowL), j(WristL));
    // The leg is a column: the upper arm runs into the forearm without a waist.
    let upper = cap(q, s + v(-0.005, -0.12, -0.02), e, 0.170, 0.156);
    let elbow = ellipsoid(q - (e + v(0.0, 0.010, -0.050)), v(0.100, 0.130, 0.105));
    let arm = cap(q, e, w, 0.154, 0.119);
    let wrist = cap(q, w, v(0.225, 0.080, 0.310), 0.118, 0.102);
    smin(smin(smin(upper, elbow, 0.07), arm, 0.07), wrist, 0.04)
}
fn hind(q: Vec3) -> f32 {
    let (t, k, h, f) = (j(ThighL), j(KneeL), j(HockL), j(FootL));
    let thigh = smin(cap(q, t + v(0.0, -0.06, 0.02), k, 0.205, 0.152), ellipsoid(q - v(0.180, 0.61, -0.575), v(0.128, 0.235, 0.165)), 0.10);
    let shin = cap(q, k, h, 0.158, 0.110);
    let heel = cap(q, h, f + v(0.0, 0.020, 0.0), 0.108, 0.094);
    smin(smin(thigh, shin, 0.10), heel, 0.05)
}
/// A paw with toes: `c` is the middle of the palm on the snow, `len` is half the length.
fn paw(q: Vec3, c: Vec3, len: f32) -> f32 {
    let palm = ellipsoid(q - c, v(0.122, 0.072, len));
    let mut d = palm;
    for i in 0..5 {
        let t = toe(i);
        d = smin(d, ellipsoid(q - (c + v(t.x, -0.006, len * 0.72 + t.y)), v(0.0295, 0.044, 0.046)), 0.012);
    }
    smax(d, 0.006 - q.y, 0.012)
}
fn toe(i: usize) -> Vec2 {
    let x = (i as f32 - 2.0) * 0.0480;
    Vec2::new(x, 0.018 - 4.8 * x * x)
}
const FORE_PAW: Vec3 = v(0.225, 0.054, 0.335);
const HIND_PAW: Vec3 = v(0.20, 0.052, -0.495);
const LEN_FORE: f32 = 0.098;
const LEN_HIND: f32 = 0.128;

/// `fluff` is added to the skin in place of fur: the far mesh has almost no strands, yet the
/// silhouette is the same.
fn body(p: Vec3, fluff: f32) -> f32 {
    let q = flip(p);
    let d = smin(smin(torso(p), fore(q), 0.10), hind(q), 0.11);
    // The head continues the neck with the same formula as in `head`: no step where the meshes
    // meet.
    let d = if p.z > 0.32 { smin(d, skull(p), NAPE) } else { d };
    let d = smin(d, smin(paw(q, FORE_PAW, LEN_FORE), paw(q, HIND_PAW, LEN_HIND), 0.01), 0.035);
    if d > 0.16 {
        return d * 0.7;
    }
    (d - fluff * length(p).max(0.09) - 0.016 * (noise3(p * 6.0) - 0.5)) * 0.78
}
/// Snow stuck to the withers: sparse soft patches.
fn snowy(p: Vec3) -> f32 {
    let top = smoothstep(1.05, 1.15, p.y) * smoothstep(0.42, 0.25, p.z) * smoothstep(-0.45, -0.20, p.z);
    top * smoothstep(0.56, 0.78, noise3(p * v(9.0, 6.0, 7.0) + 21.0))
}

const H: Vec3 = j(Head);
/// The nose, mouth and teeth are built around an origin of their own: the shift puts the whole
/// muzzle in place.
const SNOUT: Vec3 = v(0.0, H.y - 1.120, H.z - 0.846);
/// The line of the mouth in the muzzle's frame: almost straight in front, the corners run back and
/// down, under the cheeks.
fn lip(m: Vec3) -> f32 {
    1.026 - 0.14 * m.x.abs() - 0.014 * smoothstep(1.11, 0.99, m.z)
}
/// The bar of the muzzle: flat sides, a narrow bridge of the nose on top. `w` is a width
/// multiplier, `front` the leading edge.
fn bar(m: Vec3, top: f32, low: f32, w: f32, front: f32, r: f32) -> f32 {
    let t = ((m.z - 0.93) / 0.24).clamp(0.0, 1.0);
    let half = w * mix(0.086, 0.050, t) * (1.0 - 0.42 * smoothstep(1.055, 1.165, m.y));
    let q = Vec2::new(m.x.abs() - half + r, (m.y - 0.5 * (top + low)).abs() - 0.5 * (top - low) + r);
    let side = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r;
    smax(smax(side, m.z - front, 0.046), 0.86 - m.z, 0.02)
}
fn muzzle(m: Vec3) -> f32 {
    let t = ((m.z - 0.93) / 0.24).clamp(0.0, 1.0);
    // Below the nose the muzzle slants back to the lip.
    bar(m, mix(1.160, 1.129, t), 0.985, 1.0, 1.180 - 0.30 * (1.085 - m.y).max(0.0), 0.030)
}
/// The skull without the eye sockets.
fn cranium(p: Vec3) -> f32 {
    let (h, m) = (p - H, p - SNOUT);
    let q = flip(h);
    let d = ellipsoid(h - v(0.0, 0.035, -0.005), v(0.186, 0.146, 0.170));
    // The cheeks are wider than the skull: the face is almost round.
    let cheek = ellipsoid(q - v(0.112, -0.045, 0.005), v(0.100, 0.132, 0.122));
    let d = smin(d, cheek, 0.07);
    // A steep wide forehead, with a concave profile below it.
    let d = smin(d, ellipsoid(h - v(0.0, 0.074, 0.066), v(0.134, 0.066, 0.086)), 0.06);
    let d = smin(d, muzzle(m), 0.040);
    // The brow is a ridge, lower by the bridge of the nose: the eye under it is always in shade.
    let brow = cap(q, v(0.028, 0.052, 0.166), v(0.094, 0.080, 0.118), 0.019, 0.022);
    smin(d, brow, 0.024)
}
/// Radius of the blend from neck to head.
const NAPE: f32 = 0.07;
/// The eyes are small and close to the muzzle; their depth is taken from the surface of the skull.
static EYE: LazyLock<Vec3> = LazyLock::new(|| {
    let mut p = H + v(0.0610, 0.034, 0.30);
    for _ in 0..60 {
        p.z -= smin(torso(p), cranium(p), NAPE) * 0.7;
    }
    p - Vec3::Z * 0.0095
});
fn skull(p: Vec3) -> f32 {
    let q = flip(p);
    let e = q - *EYE;
    let d = smax(cranium(p), -((e - v(0.003, 0.0, 0.016)).length() - 0.0165), 0.014);
    let lid = (e.length() - 0.0150).max(-e.dot(v(0.30, -0.10, 0.90)) - 0.002).max(0.0058 - (e.y - 0.20 * e.x).abs());
    smin(d, lid, 0.006)
}
/// The middle of the ear conch.
const EAR: Vec3 = v(0.157, H.y + 0.148, H.z - 0.010);
fn ear(p: Vec3) -> f32 {
    // The conch is turned slightly outwards and round, like half a saucer.
    let q = flip(p) - EAR;
    let q = v(q.x * 0.94 - q.z * 0.34, q.y, q.x * 0.34 + q.z * 0.94);
    let o = ellipsoid(q, v(0.052, 0.055, 0.040));
    smax(o, -ellipsoid(q - v(0.0, 0.002, 0.030), v(0.034, 0.037, 0.021)), 0.012)
}
fn nose(p: Vec3) -> f32 {
    let q = flip(p - SNOUT) - v(0.0, 1.100, 1.176);
    let d = smin(ellipsoid(q, v(0.032, 0.022, 0.024)), ellipsoid(q - v(0.013, -0.012, 0.002), v(0.017, 0.017, 0.018)), 0.011);
    let nostril = ellipsoid(q - v(0.0165, -0.006, 0.026), v(0.0088, 0.0072, 0.014));
    // Below the nostrils the nose is split by a groove.
    smax(smax(d, -nostril, 0.004), (0.0014 - q.x).min(-0.006 - q.y), 0.003)
}
fn head(p: Vec3, fluff: f32) -> f32 {
    let m = p - SNOUT;
    let d = smin(smin(torso(p), fore(flip(p)), 0.10), skull(p), NAPE);
    if d.min(ear(p)) > 0.12 {
        return d.min(ear(p)) * 0.8;
    }
    let soft = d - fluff * length(p).max(0.09) - 0.016 * (noise3(p * 6.0) - 0.5) * smoothstep(0.12, 0.00, p.z - H.z);
    let d = smin(soft, ear(p) - fluff * 0.012, 0.030);
    // The mouth: the muzzle is cut along the lip from below, with the palate inside.
    let d = smax(d, -smax(m.y - lip(m), (1.004 - m.z).max(m.x.abs() - 0.050 - 0.7 * (m.z - 1.004).max(0.0)), 0.010), 0.005);
    smax(d, -ellipsoid(m - v(0.0, 1.020, 1.043), v(0.042, 0.036, 0.088)), 0.008) * 0.8
}
fn jaw(p: Vec3) -> f32 {
    let m = p - SNOUT;
    // The lower lip is flush with the sides of the muzzle, slightly shorter in front; the jaw is
    // flat underneath.
    let t = ((m.z - 0.93) / 0.24).clamp(0.0, 1.0);
    let narrow = mix(0.82, 0.96, smoothstep(0.97, 1.03, m.z)) - 7.0 * (1.010 - m.y).max(0.0);
    let d = bar(m, 1.060, mix(0.952, 1.003, t), narrow, 1.150 - 1.1 * (1.020 - m.y).max(0.0), 0.022);
    let d = smax(d, m.y - lip(m) - 0.0110, 0.004);
    smax(d, -ellipsoid(m - v(0.0, 1.024, 1.044), v(0.037, 0.026, 0.080)), 0.008) * 0.85
}

// ---------- fur ----------
/// Length of the fur, m, without cut-outs for eyes and lips: `bare` decides where there is none at
/// all.
fn length(p: Vec3) -> f32 {
    let (q, h, m) = (flip(p), p - H, p - SNOUT);
    // Shorter on the back, longer on the sides, mane, belly and "trousers".
    let hang = smoothstep(0.95, 0.70, p.y);
    let mane = smoothstep(0.10, 0.34, p.z) * smoothstep(1.02, 0.86, p.y);
    let pants = smoothstep(-0.42, -0.62, p.z);
    let belly = smoothstep(0.55, 0.42, p.y) * smoothstep(0.26, 0.12, q.x);
    let l = 0.100 + 0.022 * hang + 0.026 * mane.max(pants).max(belly);
    // The forearm has long feathering at the back, and is short in front and below the wrist.
    let leg = mix(0.066, 0.100, smoothstep(0.03, -0.09, p.z - mix(j(WristL).z, j(ElbowL).z, smoothstep(0.2, 0.55, p.y))) * (p.z > -0.1) as i32 as f32);
    let l = mix(l, leg, smoothstep(0.50, 0.26, q.y) * smoothstep(0.08, 0.14, q.x));
    let l = mix(l, 0.044, smoothstep(0.20, 0.08, q.y));
    let l = mix(l, 0.045, smoothstep(0.08, 0.03, (p - v(0.0, 0.79, -0.75)).length()));
    // The head: long whiskers, shorter forehead and crown, an almost bare muzzle.
    let cheeks = smoothstep(0.06, -0.06, h.y) * smoothstep(0.13, 0.05, h.z);
    let face = mix(0.050, 0.080, cheeks);
    let face = mix(face, 0.040, smoothstep(0.08, 0.15, h.z));
    let face = mix(face, 0.022, smoothstep(0.98, 1.06, m.z)) * mix(1.0, 0.45, smoothstep(0.022, 0.004, (m.y - lip(m)).abs()) * smoothstep(1.02, 1.07, m.z));
    let l = mix(l, face, smoothstep(0.46, 0.62, p.z + 0.30 * (p.y - 1.10)));
    mix(l, 0.040, smoothstep(0.085, 0.060, (q - EAR).length()))
}
/// The dark almond-shaped skin of the eyelids: the inner corner is lower and runs along the muzzle.
/// Below 0.018 it is fully dark.
fn lids(p: Vec3) -> f32 {
    let e = flip(p) - *EYE;
    v((e.x - 0.40 * e.y) * 1.25, (e.y + 0.009) * 0.70, e.z * 0.6).length()
}
/// Zero where there is no fur: nose, lips, eyelids, the ear conch, soles.
fn bare(p: Vec3, n: Vec3) -> bool {
    let (q, m) = (flip(p), p - SNOUT);
    if m.z > 1.03 && ((m.y - lip(m)).abs() < 0.005 || (m - v(0.0, 1.098, 1.172)).length() < 0.036) || (q - *EYE).length() < 0.029 || lids(p) < 0.028 || (m.z > 0.96 && muzzle(m) < -0.007 && (m.y > lip(m) - 0.004 || n.y > 0.3 || m.z < 1.03 || muzzle(m) < -0.016)) || (m.z > 1.12 && m.x.abs() < 0.005 && (1.02..1.09).contains(&m.y)) {
        return true;
    }
    let toes = p.y < 0.085 && if p.z > -0.2 { p.z > FORE_PAW.z + 0.092 } else { p.z > HIND_PAW.z + 0.118 };
    let up = m.y - lip(m);
    p.y < 0.030 || toes || (m.z > 0.94 && m.x.abs() < 0.050 && ((n.y < -0.35 && (0.0..0.07).contains(&up)) || (n.y > 0.45 && (-0.06..0.012).contains(&up))))
}
/// The inside of the ear: dark, with sparse fur.
fn in_ear(p: Vec3, n: Vec3) -> f32 {
    let q = flip(p) - EAR;
    smoothstep(0.046, 0.034, Vec2::new(q.x * 0.94 - q.z * 0.34, q.y).length()) * smoothstep(0.0, 0.4, n.z) * (q.y > -0.045) as i32 as f32
}
/// Which way the fur lies: back from the muzzle, back and down on the sides, down on the chest and
/// legs.
fn flow(p: Vec3, n: Vec3) -> Vec3 {
    let side = 1.0 - n.y.max(0.0);
    let body = v(0.25 * n.x, -1.35 * side * smoothstep(1.10, 0.72, p.y) - 0.10, -1.0);
    let chest = smoothstep(0.20, 0.75, n.z) * smoothstep(1.02, 0.86, p.y);
    let down = smoothstep(0.62, 0.42, p.y).max(chest);
    let body = body.lerp(v(0.12 * n.x, -1.0, -0.22), down).lerp(v(0.0, -0.45, 1.0), smoothstep(0.15, 0.08, p.y));
    // On the head it fans out from the bridge of the nose, and the whiskers bend down.
    let h = flip(p) - (H + v(0.0, -0.015, 0.235));
    let ray = h.normalize_or(Vec3::NEG_Z) + v(0.0, -0.55 * smoothstep(0.05, -0.10, p.y - H.y), -0.35);
    let ray = v(ray.x * if p.x < 0.0 { -1.0 } else { 1.0 }, ray.y, ray.z);
    let out = if (flip(p) - EAR).length() < 0.075 { v(p.x.signum() * 0.4, 0.55, -0.35) } else { ray.normalize() };
    body.normalize().lerp(out, smoothstep(0.44, 0.60, p.z + 0.35 * (p.y - 1.10))).normalize_or(Vec3::NEG_Y)
}
/// The tuft a point belongs to: its middle and how far it is to the edge (0 is the edge, 1 the
/// middle).
fn tuft(p: Vec3) -> (Vec3, f32) {
    const CELL: f32 = 0.115;
    let g = (p / CELL).floor();
    let (mut a, mut b, mut c) = (f32::MAX, f32::MAX, p);
    for k in 0..27 {
        let i = g + v((k % 3) as f32 - 1.0, (k / 3 % 3) as f32 - 1.0, (k / 9) as f32 - 1.0);
        let h = |s: f32| hash1(i.x * 12.71 + i.y * 71.37 + i.z * 31.93 + s);
        let q = (i + v(h(0.1), h(0.4), h(0.8))) * CELL;
        let d = q.distance(p);
        if d < a {
            (a, b, c) = (d, a, q);
        } else if d < b {
            b = d;
        }
    }
    (c, smoothstep(0.0, 0.55, (b - a) / CELL))
}

// ---------- weights ----------
/// The share of the next bone: a smooth transition through the plane that bisects the joint.
fn past(p: Vec3, a: Vec3, at: Vec3, b: Vec3, r: f32) -> f32 {
    smoothstep(-r, r, (p - at).dot(((at - a).normalize() + (b - at).normalize()).normalize()))
}
fn spine_w(p: Vec3) -> W {
    // The neck goes up, so it is measured along its own axis rather than along Z: the chest stays with
    // the chest bone. The throat holds on to the neck longer than the nape does: otherwise it turns
    // inside out in the stance with the head lowered.
    let a = (H - j(Neck)).normalize();
    let t = along(p) - 0.085 * smoothstep(0.06, 0.24, (j(Neck) - p).dot(v(0.0, a.z, -a.y)));
    one(Hips).mix(one(Spine), smoothstep(-0.40, -0.08, p.z)).mix(one(Chest), smoothstep(-0.05, 0.22, p.z)).mix(one(Neck), smoothstep(-0.10, 0.12, t)).mix(one(Head), smoothstep(0.11, 0.27, t))
}
fn body_w(p: Vec3) -> W {
    let q = flip(p);
    let left = p.x >= 0.0;
    let side = |l: BearBone, r: BearBone| one(if left { l } else { r });
    let t = torso(p);
    // A limb leads the skin where its own shape is closer than the torso.
    let own = |d: f32| smoothstep(-0.12, 0.10, t - d);
    let (s, e, r, f) = (j(ShoulderL), j(ElbowL), j(WristL), j(PawL));
    let front = side(ShoulderL, ShoulderR)
        .mix(side(ElbowL, ElbowR), past(q, s, e, r, 0.085))
        .mix(side(WristL, WristR), past(q, e, r, f, 0.050))
        .mix(side(PawL, PawR), smoothstep(FORE_PAW.z + 0.01, FORE_PAW.z + 0.06, q.z) * smoothstep(0.16, 0.12, q.y));
    let w = spine_w(p).mix(front, own(fore(q).min(paw(q, FORE_PAW, LEN_FORE))) * smoothstep(-0.18, 0.0, p.z));
    let (s, e, r, f) = (j(ThighL), j(KneeL), j(HockL), j(FootL));
    let back = side(ThighL, ThighR)
        .mix(side(KneeL, KneeR), past(q, s, e, r, 0.090))
        .mix(side(HockL, HockR), past(q, e, r, f, 0.045))
        .mix(side(FootL, FootR), smoothstep(HIND_PAW.z - 0.035, HIND_PAW.z + 0.025, q.z) * smoothstep(0.16, 0.12, q.y));
    w.mix(back, own(hind(q).min(paw(q, HIND_PAW, LEN_HIND))) * smoothstep(-0.10, -0.30, p.z))
}
fn head_w(p: Vec3) -> W {
    let (q, m) = (flip(p), p - SNOUT);
    let ear = smoothstep(0.080, 0.050, (q - EAR).length()) * smoothstep(EAR.y - 0.070, EAR.y - 0.030, p.y);
    // The corners of the mouth follow the jaw.
    let corner = 0.40 * smoothstep(0.055, 0.015, (flip(m) - v(0.060, 1.010, 0.985)).length());
    // The muzzle is rigid on the head even where the projection onto the neck axis is small.
    body_w(p).mix(one(Head), smoothstep(0.90, 0.96, m.z) * smoothstep(0.19, 0.25, along(p))).mix(one(Jaw), corner).mix(one(if p.x > 0.0 { EarL } else { EarR }), ear)
}

// ---------- colour ----------
/// `k` is the place along a hair: 0 is the root, 1 the tip.
fn coat(p: Vec3, n: Vec3, k: f32) -> Material {
    let (q, m) = (flip(p), p - SNOUT);
    let tri = |a: &Material, b: &Material, c: &Material, k: f32| if k < 0.5 { lerp(a, b, k * 2.0) } else { lerp(b, c, k * 2.0 - 1.0) };
    let low = smoothstep(0.66, 0.30, q.y);
    let tone = 0.86 + 0.28 * noise3(p * 3.5 + 2.0);
    let k = (k * tone).clamp(0.0, 1.0);
    let mut c = tri(&ROOT, &lerp(&MID, &LEG_MID, low), &lerp(&TIP, &LEG_TIP, low), k);
    // The rump and lower sides are darker; the withers, neck and head are more golden.
    let gold = smoothstep(0.92, 1.12, p.y).max(smoothstep(0.42, 0.62, p.z)) * (1.0 - low);
    c.albedo *= mix(0.82, 1.16, gold) * mix(1.0, 0.70, smoothstep(0.55, 0.44, p.y) * (1.0 - low));
    if p.z > 0.40 {
        // Only the muzzle itself is light: the forehead and cheeks are the same brown. Towards the
        // nose and along the bridge it is greyer and darker.
        let mut pale = MUZZLE;
        pale.albedo *= (0.55 + 0.55 * k) * mix(1.0, 0.62, smoothstep(1.095, 1.135, m.y).max(smoothstep(0.060, 0.030, (m - v(0.0, 1.098, 1.172)).length())));
        c = lerp(&c, &pale, smoothstep(1.000, 1.065, m.z) * smoothstep(0.024, 0.006, muzzle(m)) * smoothstep(-0.015, -0.002, m.y - lip(m)) * 0.92);
        // The chin is in the shade of the lip, dark brown, and blends into the fur of the throat.
        c = lerp(&c, &ROOT, 0.35 * smoothstep(-0.012, -0.040, m.y - lip(m)) * smoothstep(0.93, 1.03, m.z));
        c = lerp(&c, &ROOT, 0.96 * smoothstep(0.031, 0.018, lids(p)));
        // The chin and the edge of the lip are darker.
        c = lerp(&c, &ROOT, 0.50 * smoothstep(0.012, 0.003, (m.y - lip(m)).abs()) * smoothstep(1.03, 1.06, m.z));
        c = lerp(&c, &ROOT, 0.40 * in_ear(p, n));
    }
    // Pads and the undersides of the paws.
    if q.y < 0.035 && n.y < -0.5 {
        c = LIP;
    }
    let snow = snowy(p) * smoothstep(0.25, 0.65, n.y) * smoothstep(0.35, 0.95, k);
    let dust = 0.22 * smoothstep(-0.4, 0.0, n.y) * smoothstep(0.13, 0.03, q.y) * smoothstep(0.35, 0.60, noise3(p * 24.0 + 7.0));
    lerp(&c, &SNOW, (snow * 0.8).max(dust))
}

/// Where body and head meet: the meshes overlap and share one surface, with the end of the body diving
/// under the head. The seam plane runs across the neck: on the chest the legs would pull it open.
const SEAM: f32 = 0.145;
fn along(p: Vec3) -> f32 {
    (p - j(Neck)).dot((H - j(Neck)).normalize())
}
type Built = (MeshData, Vec<SkinWeights>);
/// A small rigid part on a single bone.
fn rigid(g: Geo, b: BearBone) -> Built {
    let w = one(b).pack();
    let n = g.m.vertices.len();
    (g.m, vec![w; n])
}
fn blob(g: &mut Geo, c: Vec3, r: Vec3, n: usize, m: Material) {
    use std::f32::consts::{PI, TAU};
    g.grid(
        n,
        (n / 2).max(3),
        |a, b| {
            let a = -(if a >= 1.0 { 0.0 } else { a }) * TAU;
            let s = if b <= 0.0 || b >= 1.0 { 0.0 } else { (b * PI).sin() };
            c + r * v(a.cos() * s, -(b * PI).cos(), a.sin() * s)
        },
        |_, _, _| m,
    );
}
fn details(l: bool) -> Vec<Built> {
    let mut out = Vec::new();
    // The eyes: small, dark, with a lively glint.
    let mut g = Geo::default();
    for s in [-1.0f32, 1.0] {
        let c = v(EYE.x * s, EYE.y, EYE.z);
        blob(&mut g, c, Vec3::splat(0.0128), if l { 5 } else { 12 }, Material::new(0.030, 0.014, 0.007, 0.20));
    }
    // The groove from nose to lip.
    let line: Vec<Vec3> = (0..9).map(|i| {
        let mut p = v(0.0, mix(1.080, 1.028, i as f32 / 8.0), 1.19) + SNOUT;
        for _ in 0..20 {
            p.z -= skull(p) * 0.8;
        }
        p + Vec3::Z * 0.0006
    }).collect();
    g.tube(&line, &[0.0024, 0.0017, 0.0014, 0.0013, 0.0013, 0.0013, 0.0014, 0.0017, 0.0022], 4, LIP);
    out.push(rigid(g, Head));
    // The claws: curved, blunt at the ends.
    let claws = [(FORE_PAW, LEN_FORE, PawL, PawR, 0.052), (HIND_PAW, LEN_HIND, FootL, FootR, 0.036)];
    for (c, len, left, right, long) in claws {
        for (s, b) in [(1.0f32, left), (-1.0, right)] {
            let mut g = Geo::default();
            for i in 0..5 {
                let t = toe(i);
                let at = v(s * (c.x + t.x), c.y + 0.004, c.z + len * 0.72 + t.y + 0.028);
                let d = v(s * t.x * 1.2, 0.0, 1.0).normalize();
                let tip = at + d * long - Vec3::Y * 0.034;
                g.tube(&[at, at + d * long * 0.62 - Vec3::Y * 0.004, tip], &[0.0090, 0.0068, 0.0014], if l { 3 } else { 6 }, CLAW);
            }
            out.push(rigid(g, b));
        }
    }
    if l {
        return out;
    }
    // The teeth and tongue are only visible during a roar.
    let mut up = Geo::default();
    let mut low = Geo::default();
    let to = glam::Affine3A::from_translation(SNOUT);
    up.at(to);
    low.at(to);
    let fang = |g: &mut Geo, a: Vec3, d: Vec3, r: f32| g.tube(&[a, a + d * 0.55, a + d], &[r, r * 0.80, r * 0.12], if r > 0.0063 && d.y.abs() > 0.02 { 7 } else { 4 }, TOOTH);
    for s in [-1.0f32, 1.0] {
        fang(&mut up, v(s * 0.0240, 1.038, 1.082), v(-s * 0.002, -0.036, 0.003), 0.0072);
        fang(&mut low, v(s * 0.0210, 1.013, 1.073), v(s * 0.001, 0.028, 0.003), 0.0064);
        for i in 0..5 {
            let t = i as f32 / 4.0;
            fang(&mut up, v(s * mix(0.034, 0.043, t), 1.040, mix(1.076, 0.995, t)), v(0.0, -0.013 - 0.004 * t, 0.0), 0.0062 + 0.002 * t);
            fang(&mut low, v(s * mix(0.029, 0.039, t), 1.017, mix(1.066, 0.990, t)), v(0.0, 0.016 + 0.003 * t, 0.0), 0.0058 + 0.002 * t);
        }
    }
    for i in 0..6 {
        let x = (i as f32 - 2.5) * 0.0088;
        fang(&mut up, v(x * 0.92, 1.045, 1.098 - 9.0 * x * x), v(0.0, -0.013, 0.000), 0.0046);
        fang(&mut low, v(x * 0.80, 1.014, 1.090 - 9.0 * x * x), v(0.0, 0.013, 0.001), 0.0040);
    }
    low.grid(
        10,
        8,
        |a, b| {
            use std::f32::consts::{PI, TAU};
            let a = if a >= 1.0 { 0.0 } else { a } * TAU;
            let s = if b <= 0.0 || b >= 1.0 { 0.0 } else { (b * PI).sin().powf(0.75) };
            let z = mix(0.945, 1.078, 0.5 - 0.5 * (b * PI).cos());
            let groove = if a.sin() > 0.5 { -0.0035 } else { 0.0 };
            v(a.cos() * s * 0.028, 1.012 + 0.010 * ((z - 0.945) * 14.0).sin() + a.sin() * s * 0.011 + groove * s, z)
        },
        |_, _, p| { let mut m = TONGUE; m.albedo *= 0.75 + 0.4 * smoothstep(0.95, 1.10, p.z); m },
    );
    out.push(rigid(up, Head));
    out.push(rigid(low, Jaw));
    out
}

/// Overlapping strands along the lie of the hair. Each one bends: it leaves the skin at an angle and
/// settles under its own weight.
fn fur(m: &MeshData, bones: &[SkinWeights], budget: usize) -> Built {
    let (mut o, mut skin) = (MeshData::default(), Vec::new());
    let tri = |t: &[u32; 3]| t.map(|k| Vec3::from(m.vertices[k as usize].pos));
    let nrm = |k: u32| { let q = m.vertices[k as usize].normal; Vec3::new(q[0] as f32, q[1] as f32, q[2] as f32) };
    // Density is the inverse of a strand's area: the same number of layers everywhere.
    let weight = |t: &[u32; 3]| {
        let [a, b, c] = tri(t);
        let mid = (a + b + c) / 3.0;
        // The wall inside the seam of the meshes is hidden, and fur would stick out of it like
        // needles.
        let wall = (b - a).cross(c - a).normalize_or(Vec3::Y).dot((H - j(Neck)).normalize()).abs() > 0.9 && (SEAM - 0.006..SEAM + 0.056).contains(&along(mid));
        if wall || bare(mid, t.iter().map(|&k| nrm(k)).sum::<Vec3>().normalize_or(Vec3::Y)) {
            return 0.0;
        }
        let l = length(mid);
        // The muzzle is seen up close, so it gets more layers than the sides; the undersides of the paws are
        // rarely seen, and the groin stretches when the bear rears up.
        let care = mix(1.0, 0.75, smoothstep(0.06, 0.02, l)) + 0.5 * smoothstep(0.02, 0.12, mid.z - H.z) + 1.2 * smoothstep(0.080, 0.060, (flip(mid) - EAR).length()) - 0.35 * smoothstep(0.30, 0.15, mid.y) + 0.9 * smoothstep(0.72, 0.55, mid.y) * smoothstep(0.35, 0.45, mid.y) * smoothstep(-0.55, -0.42, mid.z) * smoothstep(0.05, -0.05, mid.z);
        // At the shoulder the fur of the chest and the side parts: it is denser there.
        let part = smoothstep(0.24, 0.10, (flip(mid) - v(0.26, 0.92, 0.27)).length());
        (care + 1.3 * part) / (l + 0.008).powf(1.75) * (b - a).cross(c - a).length()
    };
    let tris = m.indices.as_chunks::<3>().0;
    // Some of the guard hairs have a kink: those take twice as many triangles.
    let bends = |l: f32| l > 0.055;
    let cost = |t: &[u32; 3]| { let [a, b, c] = tri(t); if bends(length((a + b + c) / 3.0)) { 2.3 } else { 2.0 } };
    let count = budget as f32 / tris.iter().map(|t| weight(t) * cost(t)).sum::<f32>();
    let mut left = 0.0f32;
    for (i, t) in tris.iter().enumerate() {
        let [a, b, c] = tri(t);
        left += weight(t) * count;
        while left >= 1.0 {
            left -= 1.0;
            let h = |s: f32| hash1(i as f32 * 1.37 + left * 91.0 + s);
            let (mut u, mut w) = (h(0.1), h(0.7));
            if u + w > 1.0 {
                (u, w) = (1.0 - u, 1.0 - w);
            }
            let p = a + (b - a) * u + (c - a) * w;
            let n = (nrm(t[0]) * (1.0 - u - w) + nrm(t[1]) * u + nrm(t[2]) * w).normalize_or(Vec3::Y);
            if bare(p, n) {
                continue;
            }
            let open = m.vertices[t[0] as usize].params[3] as f32 / 255.0;
            let base = length(p);
            // Fur shorter than 4 cm lies smooth, long fur clumps into tufts.
            let loose = smoothstep(0.035, 0.085, base).max(0.75 * smoothstep(0.080, 0.060, (flip(p) - EAR).length()));
            let f = flow(p, n);
            let along = (f - n * f.dot(n)).normalize_or(n.any_orthonormal_vector());
            let (mid, core) = tuft(p);
            let guard = h(9.0) < mix(0.10, 0.24, loose);
            // The tips of a tuft converge on its middle, carried down along the lie of the hair.
            let pull = mid + along * base * 0.9 - (p + along * base * 0.9);
            let pull = (pull - n * pull.dot(n)) / base.max(0.03);
            let sway = mix(0.22, 0.45, loose) * (noise3(p * 5.0 + 31.0) - 0.5) + mix(0.16, 0.36, loose) * (h(1.3) - 0.5);
            let along = (along + pull * 0.55 * loose + n.cross(along) * sway).normalize();
            let len = base * mix(mix(0.80, 0.62, loose), mix(1.15, 1.28, loose), h(3.0)) * if guard { 1.18 } else { 1.0 };
            // The lift above the skin: higher in the middle of a tuft and for guard hairs.
            let lift = mix(0.17, 0.40, loose) + 0.20 * core * loose + mix(0.10, 0.25, loose) * (h(2.1) - 0.5) + if guard { mix(0.08, 0.26, loose) } else { 0.0 };
            let d0 = (along + n * lift).normalize();
            let sag = v(0.0, -0.22 * loose, 0.0);
            let d1 = (along + n * (lift * 0.30 - 0.06) + sag - n * sag.dot(n).min(0.0)).normalize();
            // A strand is turned around its own axis: from the side the silhouette is fluffy
            // instead of showing card edges.
            let roll = (h(6.0) - 0.5) * if guard { 2.6 } else { 1.0 };
            let side = (n.cross(d0).normalize() * roll.cos() + n * roll.sin()).normalize();
            let half = len * if guard { 0.13 } else { mix(0.150, 0.195, loose) } + 0.002;
            let tone = mix(mix(0.87, 0.95, loose), mix(1.12, 1.05, loose), h(8.0)) * mix(0.90, 1.10, noise3(p * 9.0 + 40.0)) * mix(1.0, mix(0.78, 1.08, core), loose);
            let shade = |t: f32| {
                let mut c = coat(p, n, t);
                if c.snow < 0.5 {
                    c.albedo *= tone * 1.12;
                }
                c
            };
            let mut uv = lock_uv((h(5.0) * 4.0) as usize, guard);
            if !guard {
                // Part of the pattern is enough for a narrow strand: the hair stays thin.
                let w = (uv[2] - uv[0]) * mix(0.62, 0.74, loose);
                uv[0] += (uv[2] - uv[0] - w) * h(5.5);
                uv[2] = uv[0] + w;
            }
            let turn = h(7.0) < 0.5;
            // The bones come from the nearest skin vertex: the strand travels with it.
            let ws = bones[if u > 0.5 { t[1] } else if w > 0.5 { t[2] } else { t[0] } as usize];
            let root = p - n * 0.06 * len;
            let bent = bends(base) && guard && h(11.0) < 0.7;
            let knee = root + d0 * len * 0.52;
            let rows: &[(Vec3, f32, f32, f32)] = &if bent { vec![(root, 0.85, 0.0, 0.46), (knee, 1.0, 0.52, 0.56), (knee + d1 * len * 0.52, 0.85, 1.0, 0.74)] } else { vec![(root, 0.9, 0.0, mix(0.52, 0.48, loose)), (root + (d0 + d1) * len * 0.5, 0.85, 1.0, mix(0.63, 0.74, loose))] };
            let first = o.vertices.len() as u32;
            for &(at, wide, t, k) in rows {
                let mat = shade(k);
                for e in [-1.0f32, 1.0] {
                    // The skin normal, turned slightly towards the edges: light on a strand is soft
                    // and round.
                    let nn = (n + side * e * 0.10 + side * (h(4.0) - 0.5) * 0.08).normalize();
                    let x = if turn { -e } else { e } * 0.5 + 0.5;
                    let mut q = Vertex::new(at + side * e * half * wide, nn, &mat, 1.0).with_uv(Vec2::new(mix(uv[0], uv[2], x), mix(uv[1], uv[3], t)));
                    q.wind = [0, 0, 0, FLAG_ALPHA_TEST | FLAG_TWO_SIDED];
                    q.params[3] = unorm(mix(open * 0.88, mix(open, 1.0, 0.30), t));
                    o.vertices.push(q);
                    skin.push(ws);
                }
            }
            for r in 0..rows.len() as u32 - 1 {
                let k = first + r * 2;
                o.indices.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
            }
        }
    }
    (o, skin)
}

fn build(l: bool) -> SkinnedMesh {
    // The shadow mesh is slightly narrower than the pelt: strands above it are lit whole instead of
    // in patches.
    let fluff = if l { -0.13 } else { 0.0 };
    // Only the undercoat is visible under the strands; without them the skin takes the average
    // colour straight away.
    let k = if l { 0.62 } else { 0.38 };
    let jobs: [Box<dyn Fn() -> Vec<Built> + Send + Sync>; 4] = [
        Box::new(move || {
            let f = |p: Vec3| smax(body(p, fluff) + 0.022 * smoothstep(SEAM + 0.004, SEAM + 0.05, along(p)), along(p) - SEAM - 0.05, 0.004);
            vec![Piece::sdf(f, v(-0.50, -0.02, -0.92), v(0.50, 1.38, 0.74), 0.0135, if l { 23_000 } else { 2_600 }, false, l).target(3_100).skin(body_w).mat(move |_, p, n| coat(p, n, k)).build(l)]
        }),
        Box::new(move || {
            let f = |p: Vec3| smax(head(p, fluff), SEAM - along(p), 0.004);
            let mouth = |c: Vec3| { let m = c - SNOUT; m.z > 0.94 && m.y < lip(m) + 0.045 && (((m - v(0.0, 1.020, 1.043)) / v(0.046, 0.040, 0.094)).length() < 1.0 || m.z > 0.985 && m.y < lip(m) && muzzle(m) < -0.0085) };
            let up = |c: Vec3| { let m = c - SNOUT; (m.z > 1.010 && m.x.abs() < 0.050 + 0.7 * (m.z - 1.012).max(0.0) && m.y < lip(m) + 0.0008 && m.y > lip(m) - 0.012) || (flip(c) - *EYE).length() < 0.0165 };
            vec![
                Piece::sdf(f, v(-0.38, 0.70, 0.40), v(0.38, 1.42, 1.04), 0.0076, if l { 9_000 } else { 2_400 }, false, l)
                    .target(3_500)
                    .cut(|p| { let m = p - SNOUT; if m.z > 0.94 { m.y - lip(m) - 0.0008 } else { 1.0 } })
                    .cut(|p| (flip(p) - *EYE).length() - 0.0165)
                    .region(move |c| if mouth(c) { 1 } else if up(c) { 2 } else { 0 })
                    .mat(move |r, p, n| match r { 1 => GUM, 2 => LIP, _ => coat(p, n, mix(mix(k, 0.50, smoothstep(0.02, 0.08, p.z - H.z)), 0.60, smoothstep(0.92, 1.03, (p - SNOUT).z))) })
                    .skin(head_w)
                    .build(l),
                Piece::sdf(nose, v(-0.07, 1.03, 1.12) + SNOUT, v(0.07, 1.15, 1.24) + SNOUT, 0.0040, 460, false, l).mat(|_, _, _| NOSE).skin(|_| one(Head)).build(l),
            ]
        }),
        Box::new(move || {
            let mouth = |c: Vec3| { let m = c - SNOUT; ((m - v(0.0, 1.024, 1.044)) / v(0.041, 0.030, 0.085)).length() < 1.0 || m.y > lip(m) + 0.004 && muzzle(m) < -0.0105 };
            vec![
                Piece::sdf(jaw, v(-0.11, 0.90, 0.78) + SNOUT, v(0.11, 1.07, 1.19) + SNOUT, 0.0058, 1_000, false, l)
                    .cut(|p| { let m = p - SNOUT; m.y - lip(m) + 0.0015 })
                    .region(move |c| { let m = c - SNOUT; if mouth(c) { 1 } else if m.y > lip(m) - 0.0015 { 2 } else { 0 } })
                    .mat(move |r, p, n| match r { 1 => GUM, 2 => LIP, _ => { coat(p, n, 0.58) } })
                    .skin(|p| one(Head).mix(one(Jaw), smoothstep(0.86, 0.93, p.z - SNOUT.z)))
                    .build(l),
            ]
        }),
        Box::new(move || details(l)),
    ];
    let parts: Vec<Vec<Built>> = jobs.par_iter().map(|j| j()).collect();
    let mut out = SkinnedMesh::default();
    let mut add = |(m, s): &Built| {
        out.mesh.append(m);
        out.skin.extend_from_slice(s);
    };
    parts.iter().flatten().for_each(&mut add);
    bake_ao(&mut out.mesh, 0.30, false, if l { 16 } else { 40 }, 0.34);
    // By the seam of the meshes the cut and the overlap give foreign normals and shading: take them
    // from the shared surface.
    for q in &mut out.mesh.vertices {
        let p = Vec3::from(q.pos);
        if (SEAM - 0.012..SEAM + 0.055).contains(&along(p)) && body(p, fluff).abs() < 0.03 && p.z < 0.75 {
            let n = gradient(&|p| body(p, fluff), p, 0.009) * 127.0;
            q.normal[..3].copy_from_slice(&[n.x as i8, n.y as i8, n.z as i8]);
            q.params[3] = q.params[3].max(unorm(0.86));
        }
    }
    if !l {
        // Fur takes its shading from the skin beneath it. The far mesh has no strands: it casts the shadow, and its own
        // strands would lie as patches on the fur.
        let left = 39_850 - out.mesh.triangles();
        let (m, s) = fur(&out.mesh, &out.skin, left);
        out.mesh.append(&m);
        out.skin.extend(s);
    }
    out.mesh.vertices.iter_mut().for_each(|q| q.pos = q.pos.map(|x| x * BEAR_SCALE));
    finish_with(&mut out.mesh, &mut out.skin);
    out
}
/// The bear up close.
pub fn bear() -> SkinnedMesh {
    build(false)
}
/// A simplified bear for shadows and the distance.
pub fn bear_lod1() -> SkinnedMesh {
    build(true)
}
