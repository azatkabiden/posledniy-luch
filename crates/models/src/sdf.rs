//! Building blocks of distance fields. The same formulas as in references/src/scene.glsl.
use core3d::noise::noise3;
use glam::{Vec2, Vec3};

pub const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// A soft union with radius `k`.
#[inline]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
#[inline]
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}
/// A capsule with a varying radius.
#[inline]
pub fn cap(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.length_squared()).clamp(0.0, 1.0);
    (pa - ba * h).length() - mix(ra, rb, h)
}
/// A rounded box.
#[inline]
pub fn rbox(p: Vec3, b: Vec3, r: f32) -> f32 {
    let q = p.abs() - b + r;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r
}
#[inline]
pub fn rrect(p: Vec2, b: Vec2, r: f32) -> f32 {
    let q = p.abs() - b + r;
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - r
}
#[inline]
pub fn ellipsoid(p: Vec3, r: Vec3) -> f32 {
    let (k0, k1) = ((p / r).length(), (p / (r * r)).length());
    if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
}
/// Distance to a segment in the plane.
#[inline]
pub fn seg2(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (pa, ba) = (p - a, b - a);
    (pa - ba * (pa.dot(ba) / ba.length_squared()).clamp(0.0, 1.0)).length()
}
pub fn fbm3(p: Vec3) -> f32 {
    0.55 * noise3(p) + 0.27 * noise3(p * 2.1 + 5.0) + 0.13 * noise3(p * 4.3 + 9.0) + 0.06 * noise3(p * 8.7)
}
