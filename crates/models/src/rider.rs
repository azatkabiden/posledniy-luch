//! The rider in the bind pose: shapes and colours from `rider()` in the reference, plus detail for
//! close-ups. The board's frame: nose +Z, chest −X, top of the board at y = 0. Every part is a
//! closed solid of its own, so the borders of clothing are crisp, and bone weights are computed
//! from the shape rather than tuned by hand.
use crate::{
    geo::{Geo, bake_ao, finish_with, hash1, lerp},
    piece::*,
    sdf::*,
};
use core3d::{
    level::Character,
    mesh::{Dye, Material, MeshData, SkinWeights, SkinnedMesh, Vertex},
    noise::noise3,
    rig::{BIND, BOARD_LENGTH, BOARD_TIP_WIDTH, BOARD_WAIST, Bone, POLE_DOWN, SKIS},
};
use glam::{Affine3A, Quat, Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

type Built = (MeshData, Vec<SkinWeights>);
/// The centre of the head: the hat, the goggles and the face are measured from it.
const HD: Vec3 = v(0.0, 1.515, 0.0);

const fn cloth(r: f32, g: f32, b: f32, rough: f32, sheen: f32) -> Material {
    let mut m = Material::new(r, g, b, rough);
    m.sheen = sheen;
    m
}
const JACKET: Material = cloth(0.60, 0.145, 0.045, 0.75, 0.15);
const JACKET_DARK: Material = cloth(0.34, 0.075, 0.026, 0.8, 0.15);
const YOKE: Material = cloth(0.72, 0.42, 0.13, 0.75, 0.15);
const BAND: Material = cloth(0.75, 0.66, 0.50, 0.7, 0.12);
const PANTS: Material = cloth(0.072, 0.083, 0.115, 0.75, 0.12);
const LEATHER: Material = cloth(0.12, 0.075, 0.05, 0.62, 0.05);
const DARK: Material = cloth(0.05, 0.045, 0.045, 0.45, 0.02);
const KNIT_CREAM: Material = cloth(0.68, 0.55, 0.36, 0.95, 0.4);
const KNIT_RED: Material = cloth(0.50, 0.09, 0.05, 0.95, 0.4);
const SCARF: Material = cloth(0.62, 0.07, 0.045, 0.95, 0.5);
const SCARF_LIGHT: Material = cloth(0.80, 0.62, 0.40, 0.95, 0.5);
const PACK: Material = cloth(0.16, 0.19, 0.12, 0.8, 0.12);
const STRAP: Material = cloth(0.40, 0.24, 0.11, 0.6, 0.05);
const BRASS: Material = Material::new(0.42, 0.27, 0.10, 0.3);

/// Wear and creases of fabric: slightly darker in the valleys of the noise, lighter on its crests.
fn worn(mut m: Material, p: Vec3, amount: f32) -> Material {
    m.albedo *= 1.0 + amount * (0.65 * noise3(p * 23.0) + 0.35 * noise3(p * 90.0) - 0.5) * 2.0;
    m
}
/// Fabric folds from the reference.
fn fold(q: Vec3) -> f32 {
    0.007 * (q.y * 46.0 + 4.0 * noise3(q * 7.0)).sin() + 0.015 * (noise3(q * v(9.0, 14.0, 9.0)) - 0.5)
}
/// The dye of a region by its number.
fn dyed<const N: usize>(list: [Dye; N]) -> impl Fn(u32) -> Dye + Sync {
    move |r| list[r as usize]
}
/// Soft bunching around a joint: `s` is the distance along the limb from the joint.
fn crumple(s: f32, q: Vec3, width: f32, amp: f32) -> f32 {
    let x = (s * 88.0 + 6.0 * noise3(q * 11.0)).sin();
    amp * (1.0 - x.abs().powf(0.7)) * (-(s / width) * (s / width)).exp()
}
fn side(z: f32) -> f32 {
    if z < 0.0 { -1.0 } else { 1.0 }
}
/// Mirrors the back onto the front: the shapes of arms and legs are symmetric in Z.
fn flip(q: Vec3) -> Vec3 {
    v(q.x, q.y, q.z.abs())
}
fn joint(b: Bone) -> Vec3 {
    BIND[b as usize]
}

// ---------- weights ----------
fn torso_w(p: Vec3) -> W {
    use Bone::*;
    W::one(Pelvis).mix(W::one(Spine), smoothstep(0.90, 1.05, p.y)).mix(W::one(Chest), smoothstep(1.05, 1.22, p.y)).mix(W::one(Neck), smoothstep(1.37, 1.46, p.y))
}
/// Position along the chain: a smooth transition through the plane that bisects the joint.
fn bend(p: Vec3, j: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    smoothstep(-r, r, (p - j).dot((a.normalize() + b.normalize()).normalize()))
}
fn arm_w(p: Vec3, base: W) -> W {
    use Bone::*;
    let f = p.z >= 0.0;
    let b = |x: Bone, y: Bone| if f { x } else { y };
    let q = flip(p);
    let (s, e, h) = (joint(UpperArmF), joint(ForeArmF), joint(HandF));
    let fore = bend(q, e, e - s, h - e, 0.07);
    let hand = bend(q, h, h - e, h - e, 0.035);
    W::one(b(UpperArmF, UpperArmB)).mix(W::one(b(ForeArmF, ForeArmB)), fore).mix(W::one(b(HandF, HandB)), hand).mix(base, 0.0)
}
fn leg_w(p: Vec3) -> W {
    use Bone::*;
    let q = flip(p);
    let (h, k, f) = (joint(ThighF), joint(ShinF), joint(FootF));
    let share = smoothstep(-0.04, 0.04, p.z);
    let one = |t: Bone, s: Bone, ft: Bone| {
        let thigh = smoothstep(-0.05, 0.13, (q - h).dot((k - h).normalize() * 0.8 + v(0.0, -0.2, 0.0)));
        let shin = bend(q, k, k - h, f - k, 0.085);
        W::one(Pelvis).mix(W::one(t).mix(W::one(s), shin).mix(W::one(ft), 0.85 * smoothstep(0.26, 0.17, q.y)), thigh)
    };
    one(ThighB, ShinB, FootB).mix(one(ThighF, ShinF, FootF), share)
}

// ---------- body shapes ----------
fn body(q: Vec3) -> f32 {
    let p = v((q.x - 0.04) / 0.90, q.y, q.z);
    let t = cap(p, v(0.0, 0.79, 0.0), v(-0.005, 1.20, 0.0), 0.168, 0.158);
    // The hem is wider than the hips: the trousers must not peek out at the sides.
    let t = smin(t, cap(p, v(0.008, 0.800, -0.075), v(0.008, 0.800, 0.075), 0.158, 0.158), 0.10);
    smin(t, cap(p, v(0.0, 1.285, -0.15), v(0.0, 1.285, 0.15), 0.098, 0.098), 0.12) * 0.93
}
fn arm(q: Vec3) -> f32 {
    let (s, e, h) = (joint(Bone::UpperArmF), joint(Bone::ForeArmF), joint(Bone::HandF));
    let w = e + (h - e) * 0.76;
    smin(cap(q, s, e, 0.080, 0.068), cap(q, e, w, 0.068, 0.047), 0.03)
}
fn jacket_smooth(p: Vec3) -> f32 {
    let q = flip(p);
    smin(body(q), arm(q), 0.055)
}
/// Height of the yoke: a level line across the chest, perpendicular to the sleeve on the arms.
fn yoke(p: Vec3) -> f32 {
    let z = p.z.abs();
    p.y - 1.21 - (z - 0.17).max(0.0) * 0.62
}
/// Along the forearm, 0 at the elbow, 1 at the wrist.
fn fore_t(p: Vec3) -> f32 {
    let q = flip(p);
    let (e, h) = (joint(Bone::ForeArmF), joint(Bone::HandF));
    if q.z < 0.24 { -1.0 } else { (q - e).dot(h - e) / (h - e).length_squared() }
}
fn pocket_line(p: Vec3) -> f32 {
    if p.x > 0.03 { 1.0 } else { seg2(Vec2::new(p.z.abs(), p.y), Vec2::new(0.072, 0.985), Vec2::new(0.112, 0.880)) }
}
const PATCH: Vec2 = Vec2::new(0.082, 1.115);
fn hood(p: Vec3) -> f32 {
    // The hood lying down: a roll of fabric around the back of the neck and a bag with a hollow
    // between the shoulder blades.
    let q = p - v(0.035, 1.375, 0.0);
    let r = Vec2::new(q.x, q.z * 0.92).length();
    // In front the collar is low: the scarf takes its place.
    let back = smoothstep(-0.05, 0.08, q.x);
    let roll = Vec2::new(r - mix(0.088, 0.096, back), (q.y - mix(-0.055, 0.006, back)) * 0.86).length() - mix(0.026, 0.031, back);
    let bag = ellipsoid(p - v(0.108, 1.328, 0.0), v(0.046, 0.080, 0.082));
    let d = smin(roll, bag, 0.05);
    smax(d, -ellipsoid(p - v(0.085, 1.425, 0.0), v(0.085, 0.045, 0.07)), 0.03)
}
fn jacket(p: Vec3) -> f32 {
    let q = flip(p);
    let mut d = jacket_smooth(p);
    if d > 0.09 && p.y < 1.28 {
        return d * 0.95;
    }
    let (s, e, h) = (joint(Bone::UpperArmF), joint(Bone::ForeArmF), joint(Bone::HandF));
    let on_arm = smoothstep(0.20, 0.26, q.z);
    let t = fore_t(p);
    let front = smoothstep(0.03, -0.03, p.x);
    // Folds: large ones from the reference, bunching at the elbow, cross creases at the shoulder
    // and the hem.
    d += fold(p) * mix(0.9, 0.55, on_arm);
    if on_arm > 0.0 {
        d -= on_arm * crumple((q - e).dot((h - s).normalize()), p, 0.065, 0.009);
        d -= on_arm * crumple((q - h).dot((h - e).normalize()) + 0.055, p, 0.04, 0.006);
    }
    d -= (1.0 - on_arm) * crumple(p.y - 0.86, p, 0.055, 0.010);
    // The light stripe is slightly raised, with a seam above it.
    let g = yoke(p);
    d -= 0.0025 * smoothstep(0.021, 0.017, g.abs());
    d += 0.0025 * smoothstep(0.004, 0.0, (g.abs() - 0.0215).abs());
    // The zip placket and the pockets.
    d -= 0.0045 * front * (1.0 - on_arm) * smoothstep(0.020, 0.015, p.z.abs());
    d += 0.0030 * front * (1.0 - on_arm) * smoothstep(0.0045, 0.0015, p.z.abs());
    let pk = pocket_line(p);
    d -= 0.004 * smoothstep(0.018, 0.012, pk);
    d += 0.004 * smoothstep(0.0055, 0.002, pk);
    if p.x < 0.0 {
        let c = rrect(Vec2::new(p.z, p.y) - PATCH, Vec2::new(0.036, 0.034), 0.008);
        d -= 0.004 * smoothstep(0.002, -0.003, c);
        d += 0.0025 * smoothstep(0.003, 0.0, (p.y - PATCH.y - 0.014).abs()) * smoothstep(0.002, -0.002, c);
    }
    // The cuff: drawn in, with a tab.
    if t > 0.5 {
        d += 0.004 * smoothstep(0.012, 0.0, (t - 0.72).abs());
        d -= 0.003 * smoothstep(0.735, 0.76, t);
    }
    // The hem: elastic and a turn-up.
    let hem = hem_y(p);
    d += (1.0 - on_arm) * 0.0045 * smoothstep(0.014, 0.0, (p.y - hem - 0.045).abs());
    d = smax(d, hem - p.y, 0.012);
    let inner = jacket_smooth(p) + 0.016;
    if p.y < hem + 0.18 && on_arm < 0.5 {
        d = smax(d, -smax(inner, p.y - hem - 0.026, 0.01), 0.006);
    }
    smin(d, hood(p) + fold(p) * 0.35, 0.028)
}
/// The lower edge of the jacket: longer at the back, cut away in front to stay clear of the hips.
fn hem_y(p: Vec3) -> f32 {
    mix(0.738, 0.785, smoothstep(0.12, -0.10, p.x))
}
fn hood_w(p: Vec3) -> f32 {
    smoothstep(0.07, 0.13, p.x) * smoothstep(1.27, 1.36, p.y)
}
fn jacket_w(p: Vec3) -> W {
    use Bone::*;
    let q = flip(p);
    let mut w = torso_w(p);
    if p.y > 1.3 {
        w = W::one(Chest).mix(W::one(Neck), 0.45 * smoothstep(1.36, 1.44, p.y));
    }
    // The hem has bones of its own: the wind lifts it at the back, and in front the halves settle
    // on the thighs in a crouch.
    let front = smoothstep(0.10, -0.02, p.x);
    let lap = W::one(HemB).mix(W::one(HemF), smoothstep(-0.06, 0.06, p.z));
    w = w.mix(lap, smoothstep(0.965, 0.87, p.y) * front).mix(W::one(BackHem), 0.75 * smoothstep(0.96, 0.82, p.y) * (1.0 - front) * smoothstep(0.05, 0.12, p.x));
    w = w.mix(W::one(HoodTip), 0.6 * hood_w(p));
    // The shoulder: first the collarbone, then the arm itself where the surface is closer to the
    // sleeve than to the chest.
    let sh = 0.75 * smoothstep(0.05, 0.16, q.z) * smoothstep(1.12, 1.27, p.y) * (1.0 - hood_w(p));
    w = w.mix(W::one(if p.z >= 0.0 { ShoulderF } else { ShoulderB }), sh);
    let j = joint(UpperArmF);
    let along = (q - j).dot((v(0.0, 0.0, 1.0) + (joint(ForeArmF) - j).normalize()).normalize());
    let own = smoothstep(-0.05, 0.05, body(q) - arm(q));
    w.mix(arm_w(p, w), own * smoothstep(-0.07, 0.085, along))
}

/// The skier's trousers are wider at the bottom: they go over the shaft of a rigid boot.
fn over_boot(p: Vec3) -> f32 {
    let q = flip(p) - joint(Bone::SkiL);
    // The axis of the shaft in the same coordinates as the boot itself: forward is −X.
    let axis = Vec2::new(-mix(-0.050, 0.030, (q.y - 0.10) / 0.28), 0.0);
    let r = Vec2::new(q.x, q.z).distance(axis);
    smax(r - mix(0.101, 0.094, smoothstep(0.20, 0.42, q.y)), (q.y - 0.44).max(0.10 - q.y), 0.03)
}
fn pants_ski(p: Vec3) -> f32 {
    let mut d = smin(pants(p), over_boot(p) + fold(p) * 0.8, 0.03);
    d -= crumple(p.y - 0.225, p, 0.05, 0.008);
    d = smax(d, 0.158 - p.y, 0.010);
    // Empty inside: that is where the boot is.
    if p.y < 0.40 {
        d = smax(d, -smax(over_boot(p) + fold(p).max(0.0) * 0.8 + 0.0095, p.y - 0.345, 0.01), 0.004);
    }
    d
}

fn pants_smooth(p: Vec3) -> f32 {
    let q = flip(p);
    let (h, k, f) = (joint(Bone::ThighF), joint(Bone::ShinF), joint(Bone::FootF));
    let a = v(f.x - 0.012, 0.175, f.z - 0.004);
    let leg = smin(cap(q, h + v(0.0, 0.0, -0.012), k, 0.120, 0.090), cap(q, k, a, 0.090, 0.086), 0.05);
    // The trousers are narrower under the jacket: in a crouch the thigh must not poke through it.
    smin(leg, cap(p, v(0.05, 0.86, -0.06), v(0.05, 0.86, 0.06), 0.128, 0.128), 0.06) + 0.034 * smoothstep(0.69, 0.84, p.y)
}
const THIGH_POCKET: Vec3 = v(-0.005, 0.655, 0.262);
fn thigh_pocket(p: Vec3) -> f32 {
    // The patch pocket on the outside of the thigh: coordinates along the thigh and across it.
    let q = flip(p) - THIGH_POCKET;
    if q.z < -0.06 {
        return 1.0;
    }
    let u = (joint(Bone::ShinF) - joint(Bone::ThighF)).normalize();
    rrect(Vec2::new(q.x + q.y * 0.30, q.dot(u)), Vec2::new(0.052, 0.068), 0.012)
}
fn pants(p: Vec3) -> f32 {
    let mut d = pants_smooth(p);
    if d > 0.09 {
        return d;
    }
    let q = flip(p);
    let (h, k, f) = (joint(Bone::ThighF), joint(Bone::ShinF), joint(Bone::FootF));
    d += fold(p) * 1.05;
    let s = (q - k).dot((f - h).normalize());
    // The folds are deeper behind the knee, and the knee pad in front is smooth.
    let back = smoothstep(-0.10, 0.02, p.x);
    d -= crumple(s, p, 0.075, mix(0.004, 0.012, back));
    d -= crumple(p.y - 0.235, p, 0.05, 0.010);
    let knee = ellipsoid(q - k - v(-0.075, 0.0, 0.0), v(0.05, 0.085, 0.066));
    d -= 0.004 * smoothstep(0.012, -0.004, knee);
    let pk = thigh_pocket(p);
    d -= 0.008 * smoothstep(0.003, -0.004, pk);
    if pk < 0.0 {
        d += 0.004 * smoothstep(0.004, 0.0, ((q - THIGH_POCKET).dot((k - h).normalize()) + 0.034).abs());
    }
    // The side seam.
    d += 0.0025 * smoothstep(0.004, 0.0, (q.x - mix(0.05, -0.02, smoothstep(0.8, 0.45, q.y))).abs()) * smoothstep(0.12, 0.16, q.z);
    d = smax(d, 0.150 - p.y, 0.012);
    if p.y < 0.34 {
        d = smax(d, -smax(pants_smooth(p) + 0.015, p.y - 0.195, 0.01), 0.006);
    }
    d
}

// ---------- boots and bindings ----------
/// A local point near a boot: z from the centre of the binding.
fn foot(p: Vec3) -> Vec3 {
    v(p.x, p.y, p.z.abs() - 0.27)
}
fn boot_smooth(s: Vec3) -> f32 {
    let f = v(s.x, s.y, s.z * 1.08);
    let b = smin(cap(f, v(-0.098, 0.066, 0.0), v(0.058, 0.074, 0.0), 0.050, 0.055), cap(f, v(0.040, 0.10, 0.0), v(0.014, 0.275, 0.0), 0.066, 0.074), 0.05);
    smax(b, 0.022 - s.y, 0.012)
}
fn laces(s: Vec3) -> f32 {
    // Lacing over the instep: `u` runs along the shaft, crosses on both sides of the middle.
    let u = (s - v(-0.085, 0.10, 0.0)).dot(v(0.45, 0.89, 0.0));
    if s.x > 0.0 || !(0.005..0.185).contains(&u) {
        return 1.0;
    }
    let f = (u / 0.026).rem_euclid(1.0) - 0.5;
    let x = ((f * 0.026).abs() - s.z.abs() * 0.42 + 0.002).abs();
    x.max(s.z.abs() - 0.026)
}
fn boot(p: Vec3) -> f32 {
    let s = foot(p);
    let mut d = boot_smooth(s);
    if d > 0.05 {
        return d;
    }
    d -= 0.005 * smoothstep(0.046, 0.041, s.y); // the welt of the sole
    d += 0.004 * smoothstep(0.0035, 0.0, (s.y - 0.0475).abs());
    if s.y < 0.036 {
        d += 0.005 * smoothstep(0.55, 0.8, ((s.x * 230.0).sin() * 0.5 + 0.5) * smoothstep(0.02, 0.03, s.z.abs()));
    }
    d += 0.002 * smoothstep(0.003, 0.0, (s.x + 0.092 + 2.0 * s.z * s.z).abs()) * smoothstep(0.05, 0.06, s.y); // toe cap
    d += 0.002 * smoothstep(0.003, 0.0, (s.y - 0.215 - 0.4 * s.x).abs());
    d -= 0.004 * smoothstep(0.034, 0.028, s.z.abs()) * smoothstep(-0.0, -0.03, s.x) * smoothstep(0.10, 0.12, s.y); // tongue
    d - 0.0045 * smoothstep(0.0045, 0.001, laces(s))
}
/// The binding: a base with a heel cup, a highback, two ribbon straps over the boot, buckles.
fn bindings(l: bool) -> Vec<Built> {
    let base = |p: Vec3| {
        let s = foot(p);
        let d = rbox(s - v(-0.004, 0.011, 0.0), v(0.114, 0.011, 0.054), 0.005);
        let q = Vec2::new(s.x + 0.004, s.z);
        let cup = rrect(q, Vec2::new(0.121, 0.071), 0.035).max(-rrect(q, Vec2::new(0.110, 0.060), 0.026));
        d.min(smax(cup, (s.y - 0.032).abs() - 0.024 - 0.020 * smoothstep(-0.02, 0.09, s.x), 0.006))
    };
    let mut out = vec![
        Piece::sdf(base, v(-0.14, -0.020, -0.36), v(0.14, 0.085, 0.36), 0.0048, 1700, true, l)
            .mat(|_, p, _| worn(DARK, p, 0.15))
            .skin(|_| W::one(Bone::Board))
            .build(l),
    ];
    for s in [1.0f32, -1.0] {
        let c = v(0.0, 0.0, 0.27 * s);
        let boot = move |p: Vec3| boot_smooth(p - c);
        let (f, sh) = if s > 0.0 { (Bone::FootF, Bone::ShinF) } else { (Bone::FootB, Bone::ShinB) };
        let strap_w = move |p: Vec3| W::one(Bone::Board).mix(W::one(f), smoothstep(0.03, 0.08, p.y));
        // The highback: a shell behind the shin, its top corners rounded.
        let back = move |u: f32, t: f32| {
            let a = (u * 2.0 - 1.0) * (1.25 - 0.35 * t * t);
            let y = 0.040 + t * (0.262 - 0.075 * (u * 2.0 - 1.0).abs().powf(2.6));
            let d = v(a.cos(), 0.0, -a.sin());
            let axis = v(mix(0.030, 0.012, t), y, 0.0);
            let mut r = 0.16;
            for _ in 0..24 {
                r -= (boot_smooth(axis + d * r) - 0.0165 - 0.012 * t * t) * 0.9;
            }
            c + axis + d * r
        };
        let rib = |u: f32, t: f32| 0.0045 + 0.004 * smoothstep(0.06, 0.02, ((u * 2.0 - 1.0).abs() - 0.42).abs()) * smoothstep(0.02, 0.12, t);
        let (nu, nv) = if l { (4, 3) } else { (14, 10) };
        out.push(
            Piece::raw(sheet(nu, nv, move |u, t| rib(u, t) + 0.001, back), Normal::Crease(0.6))
                .cut(move |p| p.y - 0.225)
                .cut(move |p| p.y - 0.250)
                .region(|c| (c.y > 0.225 && c.y < 0.250) as u32)
                .mat(|r, p, _| worn([DARK, Material::new(0.55, 0.19, 0.055, 0.5)][r as usize], p, 0.1))
                .skin(move |p| W::one(Bone::Board).mix(W::one(f), smoothstep(0.02, 0.07, p.y)).mix(W::one(sh), 0.6 * smoothstep(0.17, 0.30, p.y)))
                .build(l),
        );
        // The straps go from the inner side of the base over the instep to the outer side.
        let mut g = Geo::default();
        for (top, low, w) in [(v(-0.066, 0.172, 0.0), v(0.050, 0.050, 0.075), 0.0205), (v(-0.140, 0.082, 0.0), v(-0.072, 0.036, 0.066), 0.0150)] {
            let mid = top.lerp(low, 0.45);
            let side = |k: f32| [v(low.x, low.y, k * low.z), v(mid.x, mid.y, k * low.z * 0.95), v(mix(top.x, mid.x, 0.35), mix(top.y, mid.y, 0.30), k * low.z * 0.62)];
            let (a, b) = (side(-1.0), side(1.0));
            let guide: Vec<Vec3> = [a[0], a[1], a[2], top, b[2], b[1], b[0]].map(|q| c + q).to_vec();
            let taper = move |t: f32| w * mix(1.0, 0.55, smoothstep(0.24, 0.42, (t - 0.5).abs()));
            let n = if l { 6 } else { 20 };
            out.push(Piece::raw(ribbon(&boot, &guide, n, 0.004, &taper, 0.008), Normal::Crease(0.45)).mat(|_, p, _| worn(DARK, p, 0.12)).skin(strap_w).build(l));
            if l {
                continue;
            }
            out.push(Piece::raw(ribbon(&boot, &guide[2..5], 10, 0.0115, &move |_| w * 0.62, 0.0035), Normal::Crease(0.45)).mat(|_, p, _| worn(Material::new(0.55, 0.18, 0.05, 0.6), p, 0.12)).skin(strap_w).build(l));
            // The ratchet buckle is on the outside, towards the nose and the tail.
            let mut p = c + mid + v(0.0, 0.0, low.z * s);
            for _ in 0..12 {
                p -= crate::mesher::gradient(&boot, p, 0.004) * (boot(p) - 0.014) * 0.8;
            }
            let nn = crate::mesher::gradient(&boot, p, 0.01);
            let t = (low - top).with_z(0.0).normalize();
            let t = (t - nn * nn.dot(t)).normalize();
            g.at(Affine3A::from_mat3_translation(glam::Mat3::from_cols(t, nn.cross(t), nn), p));
            let steel = Material::new(0.46, 0.46, 0.47, 0.32);
            g.block(Vec3::ZERO, v(0.017, 0.011, 0.004), 0.0015, steel);
            g.block(v(-0.006, 0.0, 0.0055), v(0.013, 0.008, 0.0028), 0.0012, Material::new(0.60, 0.20, 0.06, 0.4));
            g.block(v(0.018, 0.0, 0.002), v(0.006, 0.0085, 0.003), 0.0012, steel);
        }
        let w: Vec<SkinWeights> = g.m.vertices.iter().map(|q| strap_w(q.pos.into()).pack()).collect();
        out.push((g.m, w));
    }
    out
}
fn foot_w(p: Vec3) -> W {
    use Bone::*;
    let (f, s) = if p.z >= 0.0 { (FootF, ShinF) } else { (FootB, ShinB) };
    W::one(f).mix(W::one(s), 0.75 * smoothstep(0.17, 0.30, p.y))
}

// ---------- gloves ----------
struct Hand {
    o: Vec3,
    t: Vec3,
    thumb: Vec3,
    palm: Vec3,
    roots: Vec3,
}
fn hand_frame() -> Hand {
    let (o, roots) = (joint(Bone::HandF), joint(Bone::FingersF));
    let t = (roots - o).normalize();
    let thumb = (v(-1.0, 0.25, 0.1) - t * v(-1.0, 0.25, 0.1).dot(t)).normalize();
    let mut palm = t.cross(thumb);
    if palm.z > 0.0 {
        palm = -palm;
    }
    Hand { o, t, thumb, palm, roots }
}
fn glove(h: &Hand, p: Vec3) -> f32 {
    let q = flip(p);
    let c = q - h.o;
    let l = v(c.dot(h.t), c.dot(h.thumb), c.dot(h.palm));
    if l.length() > 0.32 {
        return l.length() - 0.2;
    }
    let root = (h.roots - h.o).length();
    let mut d = rbox(l - v(root * 0.48, 0.0, 0.0), v(0.050, 0.043, 0.023), 0.021);
    for i in 0..4 {
        let k = i as f32 - 1.5;
        let len = [0.86, 1.0, 1.06, 0.92][i];
        let a = v(root * 0.92, k * 0.0215, -0.001);
        let b = a + v(0.036 * len, k * 0.002, 0.009);
        let e = b + v(0.026 * len, 0.0, 0.021);
        let f = cap(l, a, b, 0.0158, 0.0152).min(cap(l, b, e, 0.0152, 0.0138));
        d = smin(d, f, 0.007);
        d += 0.0015 * smoothstep(0.004, 0.0, (l - b).dot(v(0.8, 0.0, 0.6)).abs()) * smoothstep(0.02, 0.0, f.abs());
    }
    let th = cap(l, v(0.020, 0.030, 0.006), v(0.052, 0.060, 0.016), 0.0195, 0.0168).min(cap(l, v(0.052, 0.060, 0.016), v(0.080, 0.066, 0.024), 0.0168, 0.0145));
    d = smin(d, th, 0.014);
    d += 0.0035 * (noise3(p * 55.0) - 0.5);
    smin(d, gauntlet(l), 0.012)
}

/// A glove closed in a fist around a pole grip. The grip runs along the thumb.
const GRIP: Vec2 = Vec2::new(0.066, 0.040);
fn fist(h: &Hand, p: Vec3) -> f32 {
    let q = flip(p);
    let c = q - h.o;
    let l = v(c.dot(h.t), c.dot(h.thumb), c.dot(h.palm));
    if l.length() > 0.32 {
        return l.length() - 0.2;
    }
    // Across the grip: the angle around it, 0 towards the knuckles.
    let at = |a: f32, r: f32, y: f32| v(GRIP.x + r * a.cos(), y, GRIP.y + r * a.sin());
    let mut d = rbox(l - v(0.036, 0.0, -0.002), v(0.046, 0.043, 0.0225), 0.020);
    for i in 0..4 {
        let y = (i as f32 - 1.5) * 0.0212;
        let r = 0.0325 - 0.0010 * (i as f32 - 1.6).abs();
        // Three phalanges: from the knuckles around the grip back to the palm.
        let k = [at(-0.95, r + 0.004, y), at(-0.05, r + 0.004, y), at(1.15, r + 0.001, y), at(2.45, r - 0.002, y)];
        let f = cap(l, k[0], k[1], 0.0150, 0.0142).min(cap(l, k[1], k[2], 0.0142, 0.0134)).min(cap(l, k[2], k[3], 0.0134, 0.0122));
        d = smin(d, f, 0.006);
        d += 0.0015 * smoothstep(0.005, 0.0, (l - k[1]).length() - 0.012) * smoothstep(0.02, 0.0, f.abs());
    }
    // The thumb covers the index finger from above.
    let th = cap(l, v(0.016, 0.034, 0.010), at(2.35, 0.030, 0.050), 0.0190, 0.0165).min(cap(l, at(2.35, 0.030, 0.050), at(0.95, 0.031, 0.046), 0.0165, 0.0140));
    d = smin(d, th, 0.010);
    d += 0.0035 * (noise3(p * 55.0) - 0.5);
    smin(d, gauntlet(l), 0.012)
}
/// A gauntlet over the sleeve, with a strap at the wrist.
fn gauntlet(l: Vec3) -> f32 {
    let w = -l.x;
    let cuff = Vec2::new(l.y, l.z).length() - mix(0.047, 0.068, smoothstep(0.0, 0.065, w));
    let cuff = smax(cuff - 0.0035 * smoothstep(0.012, 0.008, (w - 0.012).abs()) - 0.004 * smoothstep(0.066, 0.070, w), (w - 0.032).abs() - 0.046, 0.006);
    smax(cuff, -smax(Vec2::new(l.y, l.z).length() - mix(0.040, 0.061, smoothstep(0.0, 0.065, w)), 0.050 - w, 0.004), 0.004)
}

// ---------- head ----------
fn head(p: Vec3) -> f32 {
    let q = p - HD;
    let mut d = (q * v(1.0, 0.9, 1.04)).length() - 0.098;
    d = smin(d, ellipsoid(q - v(-0.040, -0.070, 0.0), v(0.050, 0.038, 0.046)), 0.04); // chin
    d = smin(d, ellipsoid(flip(q) - v(-0.070, -0.040, 0.040), v(0.030, 0.026, 0.028)), 0.025); // cheeks
    d = smin(d, cap(q, v(-0.090, 0.022, 0.0), v(-0.112, -0.020, 0.0), 0.008, 0.0135), 0.016); // nose
    let m = Vec2::new(q.z, q.y + 0.066 - 6.0 * q.z * q.z);
    if q.x < 0.0 {
        d += 0.005 * smoothstep(0.0045, 0.0, m.y.abs()) * smoothstep(0.026, 0.018, m.x.abs());
        d -= 0.003 * smoothstep(0.012, 0.004, (m.y + 0.009).abs()) * smoothstep(0.024, 0.008, m.x.abs());
    }
    smin(d, cap(p, v(0.03, 1.33, 0.0), v(0.015, 1.45, 0.0), 0.062, 0.058), 0.03)
}
fn hair(p: Vec3) -> f32 {
    let q = p - HD;
    let a = q.z.atan2(q.x);
    let d = (q * v(1.0, 0.86, 1.0)).length() - 0.113 - 0.006 * (a * 19.0 + 9.0 * q.y / 0.1).sin().abs();
    let low = -0.072 - 0.020 * noise3(v(a * 6.0, 0.0, 3.0)) + 0.03 * smoothstep(0.02, -0.05, q.x);
    let hole = (q * v(1.0, 0.9, 1.0)).length() - 0.092;
    smax(smax(smax(d, -hole, 0.004), (low - q.y).max(q.y - 0.04), 0.012), -0.018 - q.x + 0.4 * (q.y + 0.05).max(0.0) - 0.02, 0.012)
}

/// The hat in its own frame: the axis leans back slightly. (angle, s along the profile) -> point.
const RIBS: f32 = 26.0;
const ROWS: usize = 34;
fn hat_frame() -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.27), HD + v(0.0, 0.005, 0.0))
}
fn hat_point(u: f32, s: f32) -> Vec3 {
    // The profile: the inner edge, the turn-up, the fold, the dome up to the crown.
    const P: [(f32, f32, f32); 17] = [
        (0.000, 0.098, 0.030), (0.05, 0.106, 0.004), (0.09, 0.115, -0.004), (0.13, 0.1215, 0.003), (0.20, 0.1245, 0.020), (0.27, 0.1245, 0.040), (0.31, 0.121, 0.050), (0.34, 0.1145, 0.052),
        (0.37, 0.1165, 0.058), (0.45, 0.1185, 0.078), (0.55, 0.114, 0.101), (0.65, 0.103, 0.122), (0.74, 0.087, 0.139), (0.82, 0.067, 0.151), (0.90, 0.043, 0.159), (0.96, 0.020, 0.163), (1.0, 0.0, 0.164)];
    let k = (0..P.len() - 1).find(|&i| s <= P[i + 1].0).unwrap_or(P.len() - 2);
    let t = (s - P[k].0) / (P[k + 1].0 - P[k].0);
    let (r, y) = (mix(P[k].1, P[k + 1].1, t), mix(P[k].2, P[k + 1].2, t));
    let a = u * TAU;
    let rib = (a * RIBS).cos();
    let out = smoothstep(0.08, 0.16, s) * smoothstep(1.02, 0.80, s);
    let row = (s * ROWS as f32).round();
    // Stitches: neighbouring rows are offset, which makes a plait.
    let stitch = if s > 0.35 { 0.0020 * (row * PI + (a * RIBS * 0.5).sin() * 1.2).cos() } else { 0.0 };
    let amp = if s < 0.35 { 0.0046 } else { 0.0036 };
    let r = r + out * (amp * rib + stitch) * (r / 0.11).min(1.0);
    v(r * a.cos(), y + 0.0016 * out * (row * PI).cos() * (a * RIBS * 0.5).sin(), -r * a.sin())
}
fn goggle_shape(p: Vec3) -> (f32, f32, f32) {
    let q = p - HD - v(-0.001, -0.002, 0.0);
    let ang = q.z.atan2(-q.x);
    let rho = Vec2::new(q.x, q.z).length() + 0.06 * q.y * q.y / 0.036;
    let notch = 0.016 * (-(ang * 0.112 / 0.018).powi(2)).exp();
    let y = q.y + 0.002;
    (rho, rrect(Vec2::new(ang * 0.112, y - notch * smoothstep(0.01, -0.03, y)), Vec2::new(0.098, 0.038), 0.029), y)
}
fn strap_point(u: f32, w: f32, off: f32) -> Vec3 {
    let a = u * TAU;
    let (s, c) = a.sin_cos();
    // In front the strap goes inside the frame, at the back it runs over the turn-up of the hat.
    let back = smoothstep(-0.55, 0.15, c);
    let r = mix(0.108, 0.1315, back) + 0.002 * back;
    HD + v(c * (r + off) + 0.002, -0.004 + 0.012 * back + w, -s * (r + off))
}

const POM: Vec3 = v(0.036, HD.y + 0.182, 0.0);
/// The pompom: tufts of yarn along a Fibonacci spiral, each of its own length.
fn pom(p: Vec3) -> f32 {
    let q = p - POM;
    let (r, d) = (q.length(), q.normalize_or(Vec3::Y));
    if r > 0.10 {
        return r - 0.06;
    }
    const N: usize = 72;
    let (mut best, mut second, mut id) = (-1.0f32, -1.0f32, 0);
    for i in 0..N {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / N as f32;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let k = d.dot(v((1.0 - y * y).sqrt() * c, y, (1.0 - y * y).sqrt() * s));
        if k > best { (second, best, id) = (best, k, i) } else if k > second { second = k }
    }
    let gap = smoothstep(0.0, 0.07, best - second);
    r - 0.043 - 0.010 * gap - 0.003 * hash1(id as f32 + 0.5) * gap - 0.005 * (noise3(p * 170.0) - 0.5)
}

// ---------- scarf ----------
fn scarf_ring(p: Vec3) -> f32 {
    let q = p - v(0.018, 1.408, 0.0);
    let r = Vec2::new(q.x, q.z);
    let a = r.y.atan2(r.x);
    let wrap = |y0: f32, rr: f32, t: f32, ph: f32| {
        let y = q.y - y0 - 0.010 * (a + ph).sin();
        let c = Vec2::new(r.length() - rr, y * 0.78);
        let psi = c.y.atan2(c.x);
        // Knitted ribbing along the scarf and crumpled folds.
        c.length() - t - 0.0022 * (psi * 10.0 + 1.5 * (a * 3.0).sin()).sin() - 0.008 * (noise3(v(a * 2.2, psi * 1.1, ph)) - 0.5)
    };
    let d = smin(wrap(-0.020, 0.097, 0.037, 0.4), wrap(0.030, 0.087, 0.031, 2.6), 0.010);
    let k = p - KNOT;
    smin(d, ellipsoid(k, v(0.036, 0.040, 0.034)) - 0.002 * (k.y * 420.0 + k.x * 160.0).sin(), 0.014)
}
/// The knot at the side of the neck, above the rear shoulder: from there the backpack is not in the
/// way of the tails.
const KNOT: Vec3 = v(-0.036, 1.398, -0.100);
/// A hanging end of the scarf: a ribbon along a chain of bones.
#[derive(Clone, Copy)]
struct Tail {
    first: usize,
    bones: usize,
    /// Length of the ribbon in links, without the fringe.
    len: f32,
    /// The width axis in the bind pose and the half width at the knot and at the end.
    wide: Vec3,
    half: (f32, f32),
}
const TAILS: [Tail; 2] = [
    Tail { first: Bone::Scarf0 as usize, bones: 9, len: 8.4, wide: Vec3::X, half: (0.042, 0.064) },
    Tail { first: Bone::ScarfB0 as usize, bones: 5, len: 4.4, wide: v(0.0, 0.0, 1.0), half: (0.036, 0.054) },
];
impl Tail {
    fn joint(&self, i: usize) -> Vec3 {
        BIND[self.first + i]
    }
    fn step(&self) -> Vec3 {
        self.joint(1) - self.joint(0)
    }
    fn out(&self) -> Vec3 {
        self.wide.cross(self.step()).normalize()
    }
    /// A point of the ribbon: a flat section with rounded edges and knitted ribbing.
    fn point(&self, u: f32, t: f32) -> Vec3 {
        let s = t * self.len;
        let half = mix(self.half.0, self.half.1, smoothstep(0.0, 0.7, t)) * smoothstep(-0.25, 0.10, t);
        let (sn, cs) = (u * TAU).sin_cos();
        let w = cs.signum() * cs.abs().powf(0.55);
        let th = 0.0062 * sn.signum() * sn.abs().powf(0.5) * (1.0 + 0.30 * (w * 22.0).cos());
        let sway = 0.0025 * (w * 2.6 + s * 1.1).sin();
        self.joint(0) + self.step() * s + self.wide * (w * half - 0.003 * (s * 2.1).cos()) + self.out() * (th + sway)
    }
    /// Distance from the knot in links.
    fn s(&self, p: Vec3) -> f32 {
        let d = self.step();
        ((p - self.joint(0)).dot(d) / d.length_squared()).clamp(0.0, self.bones as f32 + 0.5)
    }
    fn w(&self, p: Vec3) -> W {
        let t = (self.s(p) - 0.5).clamp(0.0, self.bones as f32 - 1.0);
        let k = (t.floor() as usize).min(self.bones - 2);
        let b = |i: usize| W::one(Bone::ALL[self.first + i]);
        b(k).mix(b(k + 1), smoothstep(0.0, 1.0, t - k as f32)).mix(W::one(Bone::Neck), 0.6 * smoothstep(0.5, 0.0, self.s(p)))
    }
    fn stripe(&self, p: Vec3) -> f32 {
        let s = self.s(p);
        if s < 0.7 { 0.4 } else { (s * 0.62 + 0.5).rem_euclid(1.0) - 0.5 }
    }
    /// The fringe at the end.
    fn fringe(&self, g: &mut Geo) {
        let n = if self.bones > 6 { 13 } else { 11 };
        let d = self.step().normalize();
        for i in 0..n {
            let k = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
            let a = self.joint(0) + self.step() * (self.len * 0.992) + self.wide * (k * self.half.1 * 0.93);
            let e = d + (self.wide * (hash1(i as f32) - 0.5 + k * 0.25) + self.out() * (hash1(i as f32 + 7.0) - 0.5) * 0.4) * 0.30;
            let q = |t: f32| a + e * t;
            let (m, dye) = if i % 3 == 1 { (SCARF_LIGHT, Dye::ScarfStripe) } else { (SCARF, Dye::Scarf) };
            let from = g.m.vertices.len();
            g.tube(&[q(-0.004), q(0.008), q(0.024), q(0.044)], &[0.0046, 0.0034, 0.0044, 0.0020], 5, m);
            g.m.vertices[from..].iter_mut().for_each(|q| q.wind[1] = dye as u8);
        }
    }
}

// ---------- backpack ----------
const PK: Vec3 = v(0.236, 1.150, 0.0);
fn sag(p: Vec3) -> f32 {
    0.009 * (noise3(p * v(9.0, 17.0, 9.0)) - 0.5) + 0.0020 * (p.y * 70.0 + 6.0 * noise3(p * 9.0)).sin()
}
/// A raised leather strap over the fabric.
fn belt(p: Vec3) -> f32 {
    0.0045 * smoothstep(0.0015, -0.0015, strap_v(p))
}
fn pack(p: Vec3) -> f32 {
    let q = p - PK;
    let d = rbox(v(q.x, q.y, q.z * (1.0 + 0.10 * q.y)), v(0.082, 0.195, 0.140), 0.055) + sag(p);
    // The flask presses the side in slightly.
    let d = if p.z > 0.0 { smax(d, 0.031 - flask_axis(p, -0.030), 0.008) } else { d };
    // Piping along the sides, webbing for hanging gear at the back.
    d - 0.003 * smoothstep(0.004, 0.0, (q.x - 0.030 + 0.1 * q.y).abs()) * smoothstep(0.115, 0.13, q.z.abs())
}
fn pack_lid(p: Vec3) -> f32 {
    let q = p - PK - v(0.013, 0.143, 0.0);
    let d = rbox(q, v(0.092, 0.054, 0.152), 0.040) + sag(p) * 0.8;
    let edge = -0.040 - 0.020 * (q.x / 0.09) - q.y;
    // The edge of the flap with its trim and its overhang above the front wall.
    let d = d - 0.003 * smoothstep(0.012, 0.009, -edge) - 0.004 * smoothstep(-0.01, -0.04, q.y) - belt(p);
    smax(d, edge, 0.008)
}
fn pack_pocket(p: Vec3) -> f32 {
    let q = p - PK - v(0.092, -0.060, 0.0);
    let zip = (q.y - 0.055 + 0.25 * (q.x - 0.04)).abs();
    rbox(q, v(0.044, 0.094, 0.102), 0.030) + sag(p) * 0.8 + 0.004 * smoothstep(0.004, 0.0, zip) - if q.y > 0.02 { belt(p) } else { 0.0 }
}
/// The bottom of the flask in the side pocket.
const FLASK: Vec3 = v(PK.x + 0.012, PK.y - 0.158, 0.151);
const FLASK_R: f32 = 0.0275;
/// Distance to the axis of the flask: from its bottom up to `top` above the middle of the backpack.
fn flask_axis(p: Vec3, top: f32) -> f32 {
    let q = p - FLASK;
    v(q.x, q.y - q.y.clamp(0.0, PK.y + top - FLASK.y), q.z).length()
}
/// The open pocket for the flask: its wall wraps all the way round, with elastic on top.
fn flask_cup(p: Vec3) -> f32 {
    let q = p - v(FLASK.x, PK.y - 0.110, 0.141);
    let top = q.y - 0.046;
    let d = rbox(q, v(0.045, 0.072, 0.048), 0.036) + sag(p) * 0.5 - 0.003 * smoothstep(-0.016, -0.012, top) * smoothstep(0.0, -0.003, top);
    let hole = if p.y < FLASK.y - 0.002 { -1.0 } else { FLASK_R + 0.002 - Vec2::new(p.x - FLASK.x, p.z - FLASK.z).length() };
    smax(smax(d, top, 0.006), hole, 0.004)
}
/// A closed pocket on the other side.
fn pack_side(p: Vec3) -> f32 {
    let q = v(p.x, p.y, -p.z) - PK - v(0.004, -0.112, 0.128);
    let d = rbox(q, v(0.054, 0.066, 0.032), 0.022) + sag(p) * 0.8;
    // Elastic along the top of the pocket.
    d - 0.003 * smoothstep(0.010, 0.007, (q.y - 0.052).abs())
}
fn strap_v(p: Vec3) -> f32 {
    (p.z.abs() - 0.062).abs() - 0.0125
}
/// Shoulder straps, webbing and the chest strap: ribbons pressed to the jacket, with buckles.
fn straps(l: bool) -> Vec<Built> {
    // The shoulder straps lie over the jacket and the hood.
    let base = |p: Vec3| smin(jacket_smooth(p), hood(p), 0.028) + fold(p) * 0.35;
    let skin = |p: Vec3| jacket_w(p).mix(W::one(Bone::Pack), 0.6 * smoothstep(0.08, 0.17, p.x));
    let mut out = Vec::new();
    let tint = |k: f32| move |_: u32, p: Vec3, _: Vec3| { let mut m = PACK; m.albedo *= k; worn(m, p, 0.12) };
    for s in [1.0f32, -1.0] {
        let g = |l: &[[f32; 3]]| { let mut g: Vec<Vec3> = l.iter().map(|q| v(q[0], q[1], q[2] * s)).collect(); if s < 0.0 { g.reverse() } g };
        let shoulder = g(&[[0.165, 1.25, 0.096], [0.115, 1.355, 0.112], [0.03, 1.392, 0.126], [-0.06, 1.345, 0.120], [-0.12, 1.25, 0.110], [-0.14, 1.15, 0.114], [-0.13, 1.055, 0.138]]);
        let web = g(&[[-0.13, 1.075, 0.134], [-0.115, 1.030, 0.155], [-0.03, 1.005, 0.19], [0.06, 1.000, 0.20], [0.14, 0.990, 0.16], [0.19, 0.985, 0.10]]);
        let rev = move |t: f32| if s < 0.0 { 1.0 - t } else { t };
        let pad = move |t: f32| 0.0265 - 0.0085 * smoothstep(0.65, 1.0, rev(t));
        let n = if l { 7 } else { 24 };
        out.push(Piece::raw(ribbon(&base, &shoulder, n, 0.003, &pad, 0.013), Normal::Crease(0.45)).mat(tint(0.62)).dye(|_| Dye::Pack).skin(skin).build(l));
        out.push(Piece::raw(ribbon(&base, &web, n * 2 / 3, 0.001, &|_| 0.0115, 0.005), Normal::Crease(0.45)).mat(tint(0.45)).dye(|_| Dye::Pack).skin(skin).build(l));
        if !l {
            out.push(Piece::raw(ribbon(&base, &shoulder, n, 0.015, &move |t| pad(t) * 0.42, 0.0042), Normal::Crease(0.45)).mat(tint(1.35)).dye(|_| Dye::Pack).skin(skin).build(l));
        }
    }
    if l {
        return out;
    }
    let chest = [[-0.13, 1.168, -0.112], [-0.16, 1.165, -0.05], [-0.16, 1.165, 0.05], [-0.13, 1.168, 0.112]].map(|q| v(q[0], q[1], q[2]));
    out.push(Piece::raw(ribbon(&base, &chest, 10, 0.004, &|_| 0.0095, 0.005), Normal::Crease(0.45)).mat(tint(0.45)).dye(|_| Dye::Pack).skin(skin).build(l));
    let mut g = Geo::default();
    let mut buckle = |p: Vec3, half: Vec3, off: f32, m: Material| {
        let mut p = p;
        for _ in 0..12 {
            p -= crate::mesher::gradient(&base, p, 0.004) * (base(p) - off) * 0.8;
        }
        let n = crate::mesher::gradient(&base, p, 0.01);
        let up = (Vec3::Y - n * n.y).normalize();
        g.at(Affine3A::from_mat3_translation(glam::Mat3::from_cols(up.cross(n), up, n), p)).block(Vec3::ZERO, half, 0.002, m);
    };
    let hard = Material::new(0.035, 0.032, 0.034, 0.4);
    buckle(v(-0.16, 1.165, 0.0), v(0.019, 0.013, 0.005), 0.009, hard);
    buckle(v(-0.16, 1.165, 0.0), v(0.007, 0.0145, 0.005), 0.0105, Material::new(0.60, 0.20, 0.06, 0.4));
    for s in [-1.0, 1.0] {
        buckle(v(-0.14, 1.080, 0.133 * s), v(0.022, 0.010, 0.005), 0.014, hard);
        buckle(v(-0.14, 1.195, 0.106 * s), v(0.029, 0.007, 0.003), 0.019, hard);
    }
    let w: Vec<SkinWeights> = g.m.vertices.iter().map(|q| skin(q.pos.into()).pack()).collect();
    out.push((g.m, w));
    // Loose ends of the webbing below the adjusters.
    for (bone, s) in [(Bone::StropF, 1.0f32), (Bone::StropB, -1.0)] {
        let n = strop_out(s);
        let wide = n.cross(Vec3::Y).normalize();
        let end = |u: f32, t: f32| {
            let (sn, cs) = (u * TAU).sin_cos();
            joint(bone) + v(0.0, 0.006 - 0.098 * t, 0.0) + wide * (0.0095 * cs.signum() * cs.abs().powf(0.4)) + n * (0.0012 * sn.signum() * sn.abs().powf(0.4) + 0.004 * smoothstep(0.9, 1.0, t))
        };
        out.push(Piece::raw(sleeve(8, 8, |u, t| end(1.0 - u, t)), Normal::Crease(0.4)).mat(tint(0.55)).dye(|_| Dye::Pack).skin(move |_| W::one(bone)).build(l));
    }
    out
}
/// Which way the chest faces where the webbing hangs.
fn strop_out(s: f32) -> Vec3 {
    v(-0.72, 0.0, 0.69 * s)
}
const ROLL: Vec3 = v(0.266, 1.394, 0.0);
/// The bedroll: a tube with lashings, its ends rolled in a spiral.
fn roll_point(u: f32, t: f32) -> Vec3 {
    let a = u * TAU;
    let k = (t * 2.0 - 1.0).clamp(-1.0, 1.0);
    // The outermost 12% of the parameter go from the rim to the centre of the end.
    let e = ((k.abs() - 0.80) / 0.20).max(0.0);
    let z = k.signum() * (k.abs() / 0.80).min(1.0) * 0.170;
    let tie = smoothstep(0.034, 0.010, (z.abs() - 0.092).abs());
    let r = 0.058 - 0.006 * tie + 0.005 * (noise3(v(a.cos() * 1.5 + 3.0, a.sin() * 1.5, z * 22.0)) - 0.5) + 0.0020 * (a * 4.0 + 30.0 * z).sin() * (1.0 - tie) - 0.006 * smoothstep(0.155, 0.170, z.abs());
    let turn = 0.004 * (1.0 - (a / TAU));
    let r = if e > 0.0 { (r * (1.0 - e) + turn * (e * 9.0).min(1.0)).max(0.0) } else { r };
    let bulge = if e > 0.0 { 0.005 * ((e * 4.5 + a / TAU).rem_euclid(1.0) * PI).sin().max(0.0) * (1.0 - e * e) + 0.004 * e } else { 0.0 };
    ROLL + v(r * a.cos(), r * a.sin(), z + k.signum() * bulge)
}

// ---------- board ----------
fn rocker(z: f32) -> f32 {
    0.51 * (z.abs() - 0.56).max(0.0).powf(1.6)
}
fn half_width(z: f32) -> f32 {
    let z = z.abs();
    let w = BOARD_WAIST * 0.5 + (BOARD_TIP_WIDTH - BOARD_WAIST) * 0.5 * (z / 0.60).min(1.0).powi(2);
    let tip = ((z - 0.60) / (BOARD_LENGTH * 0.5 - 0.60)).clamp(0.0, 1.0);
    w * (1.0 - tip.powf(2.3)).max(0.0).powf(0.52)
}
const THICK: f32 = 0.016;
fn board_point(u: f32, t: f32) -> Vec3 {
    let k = t * 2.0 - 1.0;
    let z = -BOARD_LENGTH * 0.5 * (0.28 * k + 0.72 * (k * PI * 0.5).sin());
    let hw = half_width(z);
    // The section: topsheet, rounded sidewall, steel edge, base.
    let q: [(f32, f32, f32); 13] = [(1.0, -0.0025, -0.001), (0.96, 0.0, 0.0), (0.5, 0.0, 0.0006), (0.0, 0.0, 0.001), (-0.5, 0.0, 0.0006), (-0.96, 0.0, 0.0), (-1.0, -0.0025, -0.001),
        (-1.0, -0.0118, 0.0), (-1.0, -THICK, 0.0), (-0.5, -THICK, 0.0), (0.5, -THICK, 0.0), (1.0, -THICK, 0.0), (1.0, -0.0118, 0.0)];
    let (x, y, o) = q[((u * 13.0).round() as usize) % 13];
    let inset = if y == 0.0 && x.abs() > 0.9 { 0.0035 } else { 0.0 };
    let x = if y == 0.0 && x.abs() > 0.9 { x.signum() * (hw - inset).max(0.0) } else { x * hw };
    v(x, y + o + rocker(z), z)
}
/// A mountain from a polyline: on the board "up" is towards the nose.
fn ridge(x: f32, k: f32, ph: f32) -> f32 {
    let t = |f: f32| ((x * f + ph).rem_euclid(1.0) - 0.5).abs() * 2.0;
    0.74 * t(k) + 0.26 * t(k * 2.7)
}
const SUN: Vec2 = Vec2::new(0.020, 0.545);
fn sun(p: Vec3) -> f32 {
    Vec2::new(p.x, p.z).distance(SUN)
}
/// Borders of the topsheet design: a sun behind a ridge, snowy peaks, waves from the reference, a
/// stripe at the tail.
fn top_art() -> [fn(Vec3) -> f32; 9] {
    [
        |p| sun(p) - 0.055,
        |p| sun(p) - 0.071,
        |p| sun(p) - 0.079,
        |p| p.z - 0.375 - 0.125 * ridge(p.x, 3.4, 0.36),
        |p| p.z - 0.330 - 0.070 * ridge(p.x, 4.6, 0.80),
        |p| p.z - 0.432 - 0.030 * ridge(p.x, 13.0, 0.1),
        |p| (p.z * 9.0 + p.x * 8.0).sin() - 0.35,
        |p| p.z + 0.605 + 0.35 * p.x - 0.010,
        |p| p.z + 0.605 + 0.35 * p.x + 0.010,
    ]
}
/// The letters «ЛУЧ» on the base: read from below, from tail to nose.
fn letters(p: Vec3) -> f32 {
    let (x, y) = (p.z, -p.x);
    let g = |ox: f32, s: &[[f32; 4]]| s.iter().map(|l| seg2(Vec2::new(x - ox, y), Vec2::new(l[0], l[1]), Vec2::new(l[2], l[3]))).fold(1e9f32, f32::min);
    let (h, w) = (0.066, 0.052);
    let l = g(-0.25, &[[-w, -h, -0.008, h], [-0.008, h, 0.020, h], [0.020, h, w, -h]]);
    let u = g(0.0, &[[-w, h, 0.004, -0.008], [w, h, -0.022, -h], [-0.022, -h, -0.044, -h]]);
    let c = g(0.25, &[[-w, h, -w, 0.018], [-w, 0.018, -0.030, -0.004], [-0.030, -0.004, w, -0.004], [w, h, w, -h]]);
    l.min(u).min(c) - 0.0135
}
fn base_rays(p: Vec3) -> f32 {
    let q = Vec2::new(p.x, p.z + 0.62);
    if q.length() < 0.10 { 0.10 - q.length() } else { (q.x.atan2(q.y) * 11.0).cos() * 0.05 - 0.004 }
}

/// The dyes of the design: region numbers are the same for the board and the skis.
pub(crate) fn art_dye(region: u32) -> Dye {
    match region {
        0 => Dye::Sun,
        1 => Dye::Ring,
        2 => Dye::Rock,
        3 => Dye::Snow,
        4 => Dye::WaveDark,
        5 => Dye::Wave,
        6 => Dye::Stripe,
        7 | 9 => Dye::Tail,
        8 => Dye::Sky,
        20 => Dye::Side,
        22 => Dye::Letters,
        23 => Dye::Rays,
        24 => Dye::Base,
        _ => Dye::None,
    }
}
fn board(lod1: bool) -> Built {
    let (nv, l) = (if lod1 { 22 } else { 52 }, lod1);
    let base = |p: Vec3| p.y < rocker(p.z) - THICK + 0.0008;
    let mut b = Piece::raw(sleeve(13, nv, |u, t| board_point(1.0 - u, t)), Normal::Crease(0.86))
        .target(if lod1 { 0 } else { 4900 })
        .fine(move |p| {
            if l { return 1.0 }
            if letters(p) < 0.02 { 0.030 } else if sun(p) < 0.10 && p.z > 0.46 { 0.022 } else if p.z > 0.32 && p.z < 0.51 { 0.026 } else { 0.08 }
        })
        .skin(|p| W::one(Bone::Board).mix(W::one(if p.z > 0.0 { Bone::BoardNose } else { Bone::BoardTail }), smoothstep(0.30, 0.56, p.z.abs())))
        .region(move |c| {
            let y = c.y - rocker(c.z);
            let art = top_art();
            if base(c) {
                let e = half_width(c.z) - c.x.abs();
                return if e < 0.004 { 21 } else if letters(c) < 0.0 { 22 } else if base_rays(c) < 0.0 { 23 } else { 24 };
            }
            if y < -0.0122 {
                return 21;
            }
            if y < -0.0032 {
                return 20;
            }
            let i: [bool; 9] = std::array::from_fn(|k| art[k](c) < 0.0);
            if i[4] {
                if i[8] { 7 } else if i[7] { 6 } else if !i[6] { 5 } else { 4 }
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
                7 => Material::new(0.70, 0.30, 0.09, 0.25),
                8 => Material::new(0.032, 0.085, 0.115, 0.25),
                20 => Material::new(0.62, 0.25, 0.07, 0.4),
                21 => Material::new(0.38, 0.39, 0.41, 0.3),
                22 => Material::new(0.82, 0.70, 0.50, 0.3),
                23 => Material::new(0.78, 0.40, 0.12, 0.3),
                24 => Material::new(0.60, 0.22, 0.06, 0.3),
                _ => Material::new(0.045, 0.13, 0.16, 0.25),
            };
            m.albedo *= 0.92 + 0.16 * noise3(p * v(60.0, 1.0, 6.0));
            m
        })
        .dye(art_dye);
    // The cuts go through both sides; the extra seams disappear in simplification.
    for f in top_art() {
        b = b.cut(f);
    }
    b = b.cut(letters).cut(base_rays).cut(|p| half_width(p.z) - p.x.abs() - 0.004);
    b.build(lod1)
}

/// Rigid small things from simple solids: lantern, pompom, fringe, flask, zip pulls.
fn trinkets(lod1: bool) -> Vec<Built> {
    let rigid = |g: Geo, b: Bone| {
        let n = g.m.vertices.len();
        (g.m, vec![W::one(b).pack(); n])
    };
    let mut out = Vec::new();
    // The lantern below the backpack, as in the reference: brass and warm glass.
    let l = joint(Bone::Lantern) - v(0.0, 0.115, 0.0);
    let mut g = Geo::default();
    g.at(Affine3A::from_translation(l));
    let mut glow = Material::new(1.0, 0.50, 0.16, 0.25);
    glow.emissive = 9.0;
    let mut core = Material::new(1.0, 0.62, 0.26, 0.25);
    core.emissive = 14.0;
    g.tube_with(&[-0.050, -0.026, 0.0, 0.026, 0.050].map(|y| v(0.0, y, 0.0)), |_, _| 0.036, if lod1 { 6 } else { 12 }, |i, _| lerp(&glow, &core, [0.0, 0.6, 1.0, 0.6, 0.0][i]), Some(&|_| glow));
    let brass = crate::geo::Paint::new(BRASS, Material::new(0.20, 0.12, 0.05, 0.45), Vec3::splat(60.0));
    let s = if lod1 { 6 } else { 14 };
    let p = |r: f32, y: f32| Vec2::new(r, y);
    g.lathe(&[p(0.0, -0.066), p(0.040, -0.066), p(0.045, -0.060), p(0.045, -0.052), p(0.037, -0.048), p(0.0, -0.048)], s, brass);
    g.lathe(&[p(0.0, 0.047), p(0.040, 0.047), p(0.047, 0.052), p(0.046, 0.058), p(0.030, 0.068), p(0.018, 0.072), p(0.017, 0.080), p(0.010, 0.084), p(0.0, 0.085)], s, brass);
    if !lod1 {
        for i in 0..4 {
            let a = i as f32 * TAU / 4.0 + 0.4;
            let d = v(a.cos(), 0.0, a.sin()) * 0.039;
            g.tube(&[d - Vec3::Y * 0.052, d + Vec3::Y * 0.052], &[0.0028], 6, brass);
        }
        for y in [-0.018, 0.018] {
            let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v(a.cos() * 0.039, y, a.sin() * 0.039) }).collect();
            g.tube(&ring, &[0.0020], 5, brass);
        }
        let arc: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * PI; v(0.0, 0.066 + a.sin() * 0.034, a.cos() * 0.030) }).collect();
        g.tube(&arc, &[0.0026], 6, brass);
        g.tube(&[v(0.0, 0.094, 0.0), v(0.0, 0.112, 0.0), v(-0.006, 0.128, 0.002)], &[0.0045], 6, STRAP);
    }
    out.push(rigid(g, Bone::Lantern));
    if lod1 {
        return out;
    }
    // The fringe of the scarf.
    let (mut mesh, mut w) = (MeshData::default(), vec![]);
    for t in TAILS {
        let mut g = Geo::default();
        t.fringe(&mut g);
        w.extend(g.m.vertices.iter().map(|q| t.w(q.pos.into()).pack()));
        mesh.append(&g.m);
    }
    out.push((mesh, w));
    // The flask in the side pocket and a carabiner.
    let mut g = Geo::default();
    g.at(Affine3A::from_translation(FLASK));
    let steel = Material::new(0.70, 0.62, 0.48, 0.35);
    g.lathe(&[p(0.0, 0.0), p(0.0245, 0.0), p(FLASK_R, 0.006), p(FLASK_R, 0.118), p(0.0262, 0.128), p(0.0228, 0.139), p(0.018, 0.148), p(0.018, 0.152), p(0.0, 0.152)], 18, steel);
    g.lathe(&[p(0.0, 0.150), p(0.019, 0.150), p(0.0205, 0.152), p(0.0205, 0.172), p(0.018, 0.177), p(0.0, 0.178)], 18, Material::new(0.60, 0.145, 0.045, 0.5));
    g.home();
    let c = PK + v(0.060, 0.02, -0.147);
    let ring: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; c + v(a.cos() * 0.013, a.sin() * 0.026, 0.0) }).collect();
    g.tube(&ring, &[0.0035], 6, Material::new(0.55, 0.36, 0.12, 0.3));
    out.push(rigid(g, Bone::Pack));
    // Zip pulls: on the chest and on the pockets.
    let mut g = Geo::default();
    let hit = |y: f32, z: f32| { let mut x = -0.35; for _ in 0..40 { x += jacket(v(x, y, z)) * 0.8 } v(x - 0.004, y, z) };
    for (y, z) in [(1.325, 0.0), (0.978, 0.0745), (0.978, -0.0745)] {
        let a = hit(y, z);
        g.block(a, v(0.003, 0.005, 0.0045), 0.0012, BRASS);
        g.tube(&[a + v(-0.002, -0.002, 0.0), a + v(-0.004, -0.014, 0.0), a + v(-0.003, -0.028, 0.0)], &[0.0022, 0.0030, 0.0036], 6, BAND);
    }
    let w: Vec<SkinWeights> = g.m.vertices.iter().map(|q| jacket_w(q.pos.into()).pack()).collect();
    out.push((g.m, w));
    out
}

/// The skier's jacket is teal, to match the boots and skis: the riders can be told apart from afar.
fn dye(m: Material, ski: bool) -> Material {
    let c = m.albedo;
    // Only the orange fabric: the yoke, the stripe and the zips stay as they were.
    if ski && c.y < 0.32 * c.x && c.x > 0.2 { Material { albedo: v(0.075, 0.235, 0.275) * (c.x / 0.60), ..m } } else { m }
}
/// The skier's gear placed in the bind pose: each item on its own bones.
fn gear(l: bool) -> Vec<(Layer, Built)> {
    use crate::ski::{SkiPart::*, ski_flex, ski_gear};
    let turn = Quat::from_rotation_y(-PI * 0.5);
    let set = ski_gear(l);
    let hf = hand_frame();
    let one = |layer, p, at: Affine3A, skin: &dyn Fn(Vec3) -> SkinWeights| {
        let mut b = SkinnedMesh::default();
        set.mount(&mut b, p, at, skin);
        (layer, (b.mesh, b.skin))
    };
    let mut out = vec![];
    for (i, (mid, tip, tail)) in SKIS.into_iter().enumerate() {
        let at = Affine3A::from_rotation_translation(turn, joint(mid));
        out.push(one(Layer::Board, [SkiL, SkiR][i], at, &ski_flex(mid as u8, tip as u8, tail as u8)));
        // The boot cuff pivots about the ankle together with the shin, while the shell stands on
        // the ski.
        let shin = [Bone::ShinF, Bone::ShinB][i];
        out.push(one(Layer::Boots, [BootL, BootR][i], at, &move |p| W::one(mid).mix(W::one(shin), cuff_share(p.y)).pack()));
        let s = [1.0f32, -1.0][i];
        let m = |a: Vec3| a * v(1.0, 1.0, s);
        // The grip runs along the thumb, and its finger notches face out of the palm.
        let (y, z) = (m(-POLE_DOWN).normalize(), m(hf.palm));
        let z = (z - y * z.dot(y)).normalize();
        let pole = [Bone::PoleL, Bone::PoleR][i];
        let at = Affine3A::from_mat3_translation(glam::Mat3::from_cols(y.cross(z), y, z), joint(pole));
        out.push(one(Layer::Pole, [PoleL, PoleR][i], at, &move |_| W::one(pole).pack()));
    }
    let at = Affine3A::from_rotation_translation(turn, joint(Bone::Head) + v(-0.02, 0.045, 0.0));
    out.push(one(Layer::Head, Helmet, at, &|_| W::one(Bone::Head).pack()));
    out
}
/// The shin's share of the weight by height above the ski: the same for the boot and the trouser leg, so
/// they do not come apart.
fn cuff_share(y: f32) -> f32 {
    smoothstep(0.10, 0.215, y)
}
fn leg_ski_w(p: Vec3) -> W {
    use Bone::*;
    let y = p.y - joint(SkiL).y;
    let (f, s) = if p.z >= 0.0 { (SkiL, ShinF) } else { (SkiR, ShinB) };
    // Below the top of the shaft there is only the boot, above it an ordinary leg without the
    // foot's share.
    let own = W::one(f).mix(W::one(s), cuff_share(y));
    own.mix(leg_w(p), smoothstep(0.34, 0.44, y))
}

fn parts(lod1: bool, who: Character) -> Vec<(Layer, Built)> {
    let ski = who == Character::Skier;
    let hf = hand_frame();
    let hat_inv = hat_frame().inverse();
    let l = lod1;
    let pack_w = |_| W::one(Bone::Pack);
    let jobs: Vec<(Layer, Box<dyn Fn() -> Vec<Built> + Sync + Send + '_>)> = vec![
        (Layer::Board, Box::new(move || if ski { vec![] } else { vec![board(l)] })),
        (Layer::Trinket, Box::new(move || trinkets(l))),
        (Layer::Straps, Box::new(move || straps(l))),
        (Layer::Board, Box::new(move || if ski { vec![] } else { bindings(l) })),
        (Layer::Jacket, Box::new(move || {
            vec![
                Piece::sdf(jacket, v(-0.22, 0.72, -0.56), v(0.27, 1.48, 0.56), 0.0062, 9800, false, l)
                    .band(yoke, 0.018)
                    .cut(|p| if p.x < 0.0 && p.y < 1.40 { p.z - 0.0042 } else { 1.0 })
                    .cut(|p| if p.x < 0.0 && p.y < 1.40 { p.z + 0.0042 } else { 1.0 })
                    .cut(|p| pocket_line(p) - 0.0045)
                    .cut(|p| fore_t(p) - 0.725)
                    .cut(|p| p.y - hem_y(p) - 0.044)
                    .cut(|p| if p.x < 0.0 { Vec2::new(p.z, p.y).distance(PATCH + Vec2::new(0.0, -0.008)) - 0.0125 } else { 1.0 })
                    .region(|c| {
                        let g = yoke(c);
                        if g.abs() < 0.018 { 2 } else if (c.x < 0.0 && c.z.abs() < 0.0042 && c.y < 1.40) || pocket_line(c) < 0.0045 { 4 } else if fore_t(c) > 0.725 || c.y < hem_y(c) + 0.044 { 3 } else if g > 0.0 { 1 } else if c.x < 0.0 && Vec2::new(c.z, c.y).distance(PATCH + Vec2::new(0.0, -0.008)) < 0.0125 { 2 } else { 0 }
                    })
                    .mat(move |r, p, n| {
                        let mut m = worn(dye([JACKET, YOKE, BAND, JACKET_DARK, Material::new(0.09, 0.05, 0.04, 0.4)][r as usize], ski), p, if r == 2 { 0.05 } else { 0.10 });
                        // The inside of the hood is darker: no light gets there.
                        if p.y > 1.37 && p.x > 0.03 && n.y > 0.2 {
                            m.albedo = m.albedo.lerp(dye(JACKET_DARK, ski).albedo, smoothstep(0.02, -0.015, ellipsoid(p - v(0.085, 1.425, 0.0), v(0.085, 0.045, 0.07))));
                        }
                        m
                    })
                    .dye(dyed([Dye::Jacket, Dye::Yoke, Dye::Band, Dye::JacketTrim, Dye::None]))
                    .skin(jacket_w)
                    .build(l),
            ]
        })),
        (Layer::Pants, Box::new(move || {
            vec![
                Piece::sdf(move |p| if ski { pants_ski(p) } else { pants(p) }, v(-0.20, 0.13, -0.42), v(0.22, 1.00, 0.42), 0.0068, 7200, false, l)
                    .cut(thigh_pocket)
                    .cut(|p| if thigh_pocket(p) < 0.0 { (flip(p) - THIGH_POCKET - v(-0.012, 0.045, 0.0)).length() - 0.010 } else { 1.0 })
                    .region(|c| if thigh_pocket(c) < 0.0 { if (flip(c) - THIGH_POCKET - v(-0.012, 0.045, 0.0)).length() < 0.010 { 2 } else { 1 } } else { 0 })
                    .mat(|r, p, _| {
                        let q = flip(p) - joint(Bone::ShinF);
                        let mut m = if r == 2 { STRAP } else { PANTS };
                        if r == 1 {
                            m.albedo *= 1.18;
                        }
                        // The knee pad and the bottoms of the legs are of thicker fabric.
                        m.albedo *= 1.0 + 0.35 * smoothstep(0.010, -0.004, ellipsoid(q - v(-0.075, 0.0, 0.0), v(0.05, 0.085, 0.066))) - 0.25 * smoothstep(0.23, 0.19, p.y);
                        worn(m, p, 0.12)
                    })
                    .dye(dyed([Dye::Pants, Dye::Pants, Dye::None]))
                    .skin(move |p| if ski { leg_ski_w(p) } else { leg_w(p) })
                    .build(l),
            ]
        })),
        (Layer::Boots, Box::new(move || {
            if ski {
                return vec![];
            }
            vec![
                Piece::sdf(boot, v(-0.17, 0.0, -0.36), v(0.13, 0.37, 0.36), 0.0045, 3200, false, l)
                    .cut(|p| p.y - 0.0475)
                    .cut(|p| laces(foot(p)) - 0.003)
                    .region(|c| if c.y < 0.0475 { 1 } else if laces(foot(c)) < 0.003 { 2 } else { 0 })
                    .mat(|r, p, _| {
                        let mut m = worn([LEATHER, DARK, SCARF_LIGHT][r as usize], p, 0.15);
                        if r == 0 {
                            m.albedo *= 1.55 - 0.4 * smoothstep(0.10, 0.2, p.y);
                        }
                        m
                    })
                    .skin(foot_w)
                    .build(l),
            ]
        })),
        (Layer::Hands, Box::new(move || {
            let h = hand_frame();
            let along = move |p: Vec3| (flip(p) - h.o).dot(h.t);
            let mut out = Vec::new();
            for s in [-1.0f32, 1.0] {
                let (a, b) = (v(-0.27, 0.72, 0.31), v(0.05, 1.05, 0.58));
                let (lo, hi) = if s > 0.0 { (a, b) } else { (v(a.x, a.y, -b.z), v(b.x, b.y, -a.z)) };
                let hf = &hf;
                out.push(
                    Piece::sdf(move |p| if ski { fist(hf, p) } else { glove(hf, p) }, lo, hi, 0.0038, 2500, false, l)
                        .band(move |p| along(p) + 0.012, 0.0095)
                        .cut(move |p| along(p) + 0.066)
                        .region(move |c| if (along(c) + 0.012).abs() < 0.0095 { 1 } else if along(c) < -0.066 { 2 } else { 0 })
                        .mat(move |r, p, n| {
                            let n = flip(n * v(1.0, 1.0, side(p.z)));
                            let mut m = [LEATHER, STRAP, DARK][r as usize];
                            if r == 0 {
                                m.albedo *= mix(1.35, 0.85, smoothstep(-0.2, 0.5, n.dot(hf.palm)));
                            }
                            worn(m, p, 0.14)
                        })
                        .skin(move |p| {
                            use Bone::*;
                            let (fa, ha, fi) = if p.z >= 0.0 { (ForeArmF, HandF, FingersF) } else { (ForeArmB, HandB, FingersB) };
                            let x = along(p);
                            if ski {
                                return W::one(fa).mix(W::one(ha), smoothstep(-0.075, 0.0, x));
                            }
                            let thumb = smoothstep(0.036, 0.052, (flip(p) - hf.o).dot(hf.thumb));
                            W::one(fa).mix(W::one(ha), smoothstep(-0.075, 0.0, x)).mix(W::one(fi), smoothstep(0.060, 0.098, x) * (1.0 - 0.75 * thumb))
                        })
                        .build(l),
                );
            }
            out
        })),
        (Layer::Head, Box::new(move || {
            let skin_w = |p: Vec3| W::one(Bone::Chest).mix(W::one(Bone::Neck), smoothstep(1.32, 1.38, p.y)).mix(W::one(Bone::Head), smoothstep(1.41, 1.46, p.y));
            let head_w = |_| W::one(Bone::Head);
            let lens = |p: Vec3| {
                let (rho, r, y) = goggle_shape(p);
                smax((rho - 0.1235 + 0.9 * y * y * 0.0).abs() - 0.0045, r + 0.0075, 0.003)
            };
            let frame = |p: Vec3| {
                let (rho, r, _) = goggle_shape(p);
                let q = flip(p - HD);
                let ring = smax((rho - 0.113).abs() - 0.0155, (r + 0.0035).abs() - 0.0065, 0.005);
                ring.min(rbox(q - v(-0.040, 0.004, 0.110), v(0.012, 0.013, 0.012), 0.004))
            };
            let mut out = vec![
                Piece::sdf(head, HD + v(-0.14, -0.24, -0.12), HD + v(0.12, 0.13, 0.12), 0.0048, 1500, false, l)
                    .mat(|_, p, _| {
                        let q = p - HD;
                        let mut m = Material::new(0.62, 0.36, 0.25, 0.55);
                        m.sss = 0.25;
                        // A blush on the nose and cheeks, the lips slightly darker.
                        let red = smoothstep(0.045, 0.0, (q - v(-0.118, -0.018, 0.0)).length()) * 0.7 + smoothstep(0.045, 0.01, (flip(q) - v(-0.085, -0.036, 0.048)).length()) * 0.55;
                        m.albedo = m.albedo.lerp(v(0.62, 0.20, 0.14), red.min(0.8));
                        let lip = smoothstep(0.010, 0.004, (q.y + 0.068 - 6.0 * q.z * q.z).abs()) * smoothstep(0.026, 0.016, q.z.abs()) * smoothstep(-0.05, -0.07, q.x);
                        m.albedo = m.albedo.lerp(v(0.42, 0.13, 0.10), lip * 0.8);
                        m
                    })
                    .skin(skin_w)
                    .build(l),
                Piece::sdf(hair, HD + v(-0.13, -0.12, -0.14), HD + v(0.14, 0.06, 0.14), 0.0048, 1000, false, l)
                    .mat(|_, p, _| {
                        let q = p - HD;
                        let mut m = Material::new(0.115, 0.055, 0.026, 0.5);
                        m.sheen = 0.25;
                        m.albedo *= 0.6 + 0.9 * (q.z.atan2(q.x) * 38.0 + 18.0 * q.y / 0.1).sin().abs();
                        m
                    })
                    .skin(head_w)
                    .build(l),
                Piece::sdf(frame, HD + v(-0.16, -0.06, -0.14), HD + v(0.02, 0.06, 0.14), 0.0038, 1500, true, l).mat(|_, p, _| worn(Material::new(0.075, 0.062, 0.058, 0.42), p, 0.05)).skin(head_w).build(l),
                Piece::sdf(lens, HD + v(-0.16, -0.06, -0.14), HD + v(0.02, 0.06, 0.14), 0.0045, 420, false, l)
                    .mat(|_, p, _| {
                        // A mirror gradient: raspberry at the bottom, gold at the top.
                        let t = smoothstep(-0.032, 0.036, p.y - HD.y + 0.12 * p.z);
                        let mut m = Material::new(0.0, 0.0, 0.0, 0.10);
                        m.albedo = v(0.34, 0.055, 0.075).lerp(v(0.50, 0.20, 0.045), t);
                        m
                    })
                    .skin(head_w)
                    .build(l),
            ];
            if ski {
                // The goggles, hat and pompom stay at home: a helmet takes their place.
                out.truncate(2);
                return out;
            }
            out.push(
                Piece::sdf(pom, POM - 0.07, POM + 0.07, 0.0040, 1700, false, l)
                    .mat(|_, p, _| {
                        let mut m = SCARF;
                        m.albedo *= mix(0.30, 1.35, smoothstep(0.042, 0.054, p.distance(POM)));
                        m
                    })
                    .dye(|_| Dye::Pom)
                    .skin(|_| W::one(Bone::Pom))
                    .build(l),
            );
            let (nu, nw) = if l { (18, 3) } else { (56, 10) };
            let ring = sleeve(nw.max(4), nu, |u, t| {
                let (s, c) = (u * TAU).sin_cos();
                strap_point(t * 0.9999, 0.0145 * c.signum() * c.abs().powf(0.4), 0.0022 * s)
            });
            out.push(
                Piece::raw(ring, Normal::Crease(0.5))
                    .target(if l { 0 } else { 700 })
                    .band(|p| p.y - HD.y + 0.004 - 0.012 * smoothstep(-0.55, 0.15, (p.x - 0.002) / (p - HD).length()), 0.0048)
                    .region(|c| (((c.y - HD.y + 0.004 - 0.012 * smoothstep(-0.55, 0.15, (c.x - 0.002) / (c - HD).length())).abs()) < 0.0048) as u32)
                    .mat(|r, p, _| worn([DARK, Material::new(0.72, 0.30, 0.09, 0.6)][r as usize], p, 0.1))
                    .skin(head_w)
                    .build(l),
            );
            let (a, b) = if l { (26, 9) } else { (104, ROWS) };
            let mut hat = sleeve(a, b, hat_point);
            hat.p.iter_mut().for_each(|p| *p = hat_frame().transform_point3(*p));
            let band = |y0: f32, w: f32| move |p: Vec3| (hat_inv.transform_point3(p).y - y0).abs() - w;
            out.push(
                Piece::raw(hat, Normal::Crease(-1.0))
                    .target(if l { 0 } else { 7000 })
                    .band(move |p| hat_inv.transform_point3(p).y - 0.096, 0.0125)
                    .band(move |p| hat_inv.transform_point3(p).y - 0.073, 0.0035)
                    .region(move |c| if band(0.096, 0.0125)(c) < 0.0 || band(0.073, 0.0035)(c) < 0.0 { 1 } else { 0 })
                    .mat(move |r, p, _| {
                        let q = hat_inv.transform_point3(p);
                        let mut m = [KNIT_CREAM, KNIT_RED][r as usize];
                        let rib = (q.z.atan2(q.x) * RIBS).cos();
                        m.albedo *= mix(0.66, 1.08, rib * 0.5 + 0.5) * (0.94 + 0.12 * noise3(p * 60.0));
                        m
                    })
                    .dye(dyed([Dye::Hat, Dye::HatTrim]))
                    .skin(head_w)
                    .build(l),
            );
            out
        })),
        (Layer::Scarf, Box::new(move || {
let ring_w = |p: Vec3| W::one(Bone::Chest).mix(W::one(Bone::Neck), smoothstep(1.35, 1.40, p.y).max(smoothstep(0.06, 0.03, p.distance(KNOT)))).mix(W::one(Bone::Head), 0.35 * smoothstep(1.42, 1.47, p.y));
            let knit = |r: u32, p: Vec3| worn([SCARF, SCARF_LIGHT][r as usize], p, 0.14);
            // A stripe where |t| < 0.11; t runs over [-0.5, 0.5) along the scarf.
            let stripe = |p: Vec3| {
                let q = p - v(0.018, 0.0, 0.0);
                if p.distance(KNOT) < 0.045 { 0.4 } else { (q.z.atan2(q.x) * 1.4324 + (p.y - 1.41) * 2.0).rem_euclid(1.0) - 0.5 }
            };
            let mut out = vec![
                Piece::sdf(scarf_ring, v(-0.14, 1.31, -0.16), v(0.18, 1.50, 0.16), 0.0044, 3000, false, l).band(stripe, 0.11).region(move |c| (stripe(c).abs() < 0.11) as u32).mat(move |r, p, _| knit(r, p)).dye(dyed([Dye::Scarf, Dye::ScarfStripe])).skin(ring_w).build(l),
            ];
            for t in TAILS {
                let n = t.bones as f32 / 9.0;
                let (nu, nw) = if l { (8, (16.0 * n) as usize) } else { (24, (46.0 * n) as usize) };
                // The section is wound so that the front faces outwards.
                let ribbon = Piece::raw(sleeve(nu, nw, move |u, x| t.point(1.0 - u, x)), Normal::Crease(-1.0)).target(if l { 0 } else { (2300.0 * n) as usize });
                out.push(ribbon.skin(move |p| t.w(p)).mat(move |r, p, _| knit(r, p)).dye(dyed([Dye::Scarf, Dye::ScarfStripe])).band(move |p| t.stripe(p), 0.14).region(move |c| (t.stripe(c).abs() < 0.14) as u32).build(l));
            }
            out
        })),
        (Layer::Pack, Box::new(move || {
            vec![
                Piece::sdf(pack, PK + v(-0.11, -0.22, -0.17), PK + v(0.11, 0.22, 0.17), 0.0062, 1500, false, l)
                    .band(|p| if p.x > PK.x { p.z.abs() - 0.125 } else { 1.0 }, 0.006)
                    .region(|c| (c.x > PK.x && (c.z.abs() - 0.125).abs() < 0.006) as u32)
                    .mat(|r, p, _| {
                        let mut m = PACK;
                        m.albedo *= if r == 1 { 0.55 } else { mix(0.45, 0.92, smoothstep(-0.07, -0.05, p.x - PK.x)) };
                        worn(m, p, 0.14)
                    })
                    .dye(|_| Dye::Pack)
                    .skin(pack_w)
                    .build(l),
                Piece::sdf(pack_lid, PK + v(-0.10, 0.06, -0.17), PK + v(0.13, 0.22, 0.17), 0.0056, 1500, false, l)
                    .cut(strap_v)
                    .region(|c| (strap_v(c) < 0.0) as u32)
                    .mat(|r, p, _| { let mut m = [PACK, STRAP][r as usize]; if r == 0 { m.albedo *= 0.82 } worn(m, p, 0.14) })
                    .dye(dyed([Dye::Pack, Dye::None]))
                    .skin(|p| W::one(Bone::Pack).mix(W::one(Bone::PackLid), smoothstep(0.27, 0.335, p.x)))
                    .build(l),
                Piece::sdf(pack_pocket, PK + v(0.03, -0.17, -0.12), PK + v(0.15, 0.05, 0.12), 0.0056, 1300, false, l)
                    .cut(|p| if p.y > PK.y - 0.042 { strap_v(p) } else { 1.0 })
                    .cut(|p| p.y - PK.y + 0.040)
                    .band(|p| p.y - PK.y + 0.005 + 0.25 * (p.x - PK.x - 0.132), 0.0022)
                    .region(|c| if c.y > PK.y - 0.040 && strap_v(c) < 0.0 { 1 } else if (c.y - PK.y + 0.005 + 0.25 * (c.x - PK.x - 0.132)).abs() < 0.0022 { 2 } else { 0 })
                    .mat(|r, p, _| { let mut m = [PACK, STRAP, DARK][r as usize]; if r == 0 { m.albedo *= 1.18 } worn(m, p, 0.14) })
                    .dye(dyed([Dye::Pack, Dye::None, Dye::None]))
                    .skin(pack_w)
                    .build(l),
                Piece::sdf(pack_side, PK + v(-0.07, -0.19, -0.19), PK + v(0.07, -0.03, -0.07), 0.0060, 360, false, l)
                    .mat(|_, p, _| { let mut m = PACK; m.albedo *= mix(1.1, 0.6, smoothstep(0.040, 0.046, p.y - PK.y + 0.112)); worn(m, p, 0.14) })
                    .dye(|_| Dye::Pack)
                    .skin(pack_w)
                    .build(l),
                Piece::sdf(flask_cup, PK + v(-0.06, -0.20, 0.09), PK + v(0.07, -0.05, 0.225), 0.0044, 560, false, l)
                    .mat(|_, p, _| {
                        let mut m = PACK;
                        let inside = Vec2::new(p.x - FLASK.x, p.z - FLASK.z).length() < FLASK_R + 0.004;
                        m.albedo *= if inside { 0.35 } else { mix(1.1, 0.6, smoothstep(-0.082, -0.078, p.y - PK.y)) };
                        worn(m, p, 0.14)
                    })
                    .dye(|_| Dye::Pack)
                    .skin(pack_w)
                    .build(l),
                Piece::raw(if l { sleeve(8, 8, roll_point) } else { sleeve(20, 46, roll_point) }, Normal::Crease(0.5))
                    .target(if l { 0 } else { 1500 })
                    .band(|p| p.z.abs() - 0.092, 0.0115)
                    .region(|c| ((c.z.abs() - 0.092).abs() < 0.0115) as u32)
                    .mat(|r, p, n| {
                        let q = p - ROLL;
                        let mut m = [cloth(0.52, 0.40, 0.24, 0.9, 0.2), Material::new(0.25, 0.12, 0.05, 0.6)][r as usize];
                        let e = 1.0 - Vec2::new(q.x, q.y).length() / 0.060;
                        if p.z.abs() > 0.1685 && n.z.abs() > 0.4 {
                            m.albedo *= mix(0.38, 1.05, ((e * 4.5 + q.y.atan2(q.x).rem_euclid(TAU) / TAU).rem_euclid(1.0) * PI).sin());
                        }
                        worn(m, p, 0.10)
                    })
                    .skin(pack_w)
                    .build(l),
            ]
        })),
    ];
    let done: Vec<Vec<Built>> = jobs.par_iter().map(|j| j.1()).collect();
    // Small things: the lantern, the scarf's fringe, the flask on the backpack, zip pulls.
    let small = [Layer::Lantern, Layer::Scarf, Layer::Pack, Layer::Jacket];
    let mut out: Vec<_> = jobs.iter().zip(done).flat_map(|(j, l)| l.into_iter().enumerate().map(|(i, b)| (if j.0 == Layer::Trinket { small[i] } else { j.0 }, b))).collect();
    if ski {
        out.extend(gear(l));
    }
    out
}
/// A layer of clothing: used to check that items do not pass through each other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Board,
    Boots,
    Pants,
    Jacket,
    Straps,
    Pack,
    Scarf,
    Head,
    Hands,
    Lantern,
    Trinket,
    Pole,
}
/// The rider as separate closed parts.
pub fn rider_parts() -> Vec<(Layer, SkinnedMesh)> {
    split(Character::Snowboarder)
}
/// The same for the skier; the skis are in the `Board` layer, the helmet in `Head`.
pub fn skier_parts() -> Vec<(Layer, SkinnedMesh)> {
    split(Character::Skier)
}
fn split(who: Character) -> Vec<(Layer, SkinnedMesh)> {
    parts(false, who).into_iter().map(|(l, (mesh, skin))| (l, SkinnedMesh { mesh, skin })).collect()
}
/// The freedom of fabric for the renderer: r is the amplitude of the flutter along the normal (255
/// is 2.5 cm), b the phase. The dye in g stays. The amplitude is less than the gap to the next
/// layer; for rigid things and under the straps it is zero.
fn loose(layer: Layer, q: &Vertex, w: &SkinWeights) -> [u8; 4] {
    let (p, n) = (Vec3::from(q.pos), v(q.normal[0] as f32, q.normal[1] as f32, q.normal[2] as f32) / 127.0);
    // The front and back of thin fabric have to move together: their normals are opposite, so the phase is
    // opposite too.
    let (mm, back) = match layer {
        Layer::Jacket => {
            let f = flip(p);
            let sleeve = smoothstep(0.23, 0.29, f.z) * smoothstep(0.74, 0.60, fore_t(p));
            let out = v(p.x - 0.045, 0.0, p.z - p.z.clamp(-0.075, 0.075));
            let hem = smoothstep(0.93, 0.79, p.y) * smoothstep(0.25, 0.22, f.z);
            (3.0 * sleeve + 3.6 * hem * (1.0 - smoothstep(0.23, 0.29, f.z)), hem > 0.0 && n.dot(out) < 0.0)
        }
        Layer::Pants => {
            let leg = smoothstep(0.23, 0.34, p.y) * smoothstep(0.76, 0.66, p.y);
            let calf = mix(0.02, -0.03, smoothstep(0.7, 0.3, p.y));
            (leg * mix(0.8, 3.6, smoothstep(-0.06, 0.05, p.x - calf)), false)
        }
        Layer::Scarf => match TAILS.iter().find(|t| (t.first..t.first + t.bones).contains(&(w.joints[0] as usize))) {
            Some(t) => (mix(0.4, 4.0, smoothstep(1.5, t.bones as f32, t.s(p))) * n.dot(t.out()).abs(), n.dot(t.out()) < 0.0),
            None => (0.0, false),
        },
        _ => (0.0, false),
    };
    [(mm / 25.0 * 255.0) as u8, q.wind[1], if back { 128 } else { 0 }, 0]
}
fn build(lod1: bool, who: Character) -> SkinnedMesh {
    let mut out = SkinnedMesh::default();
    for (layer, (mut m, s)) in parts(lod1, who) {
        m.vertices.iter_mut().zip(&s).for_each(|(q, w)| q.wind = loose(layer, q, w));
        out.mesh.append(&m);
        out.skin.extend_from_slice(&s);
    }
    bake_ao(&mut out.mesh, 0.11, false, if lod1 { 16 } else { 40 }, 0.30);
    finish_with(&mut out.mesh, &mut out.skin);
    out
}
/// The full rider with board and gear.
pub fn rider() -> SkinnedMesh {
    build(false, Character::Snowboarder)
}
/// A simplified rider for shadow maps and distant views.
pub fn rider_lod1() -> SkinnedMesh {
    build(true, Character::Snowboarder)
}
/// A skier with two skis, poles and a helmet on the same skeleton.
pub fn skier() -> SkinnedMesh {
    build(false, Character::Skier)
}
/// A simplified skier for shadow maps.
pub fn skier_lod1() -> SkinnedMesh {
    build(true, Character::Skier)
}
