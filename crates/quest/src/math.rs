//! Small maths of the crate.
use core3d::glam::{Mat3, Vec2, Vec3};

pub const G: f32 = 9.81;

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Share of the way to the target per step, for exponential smoothing.
pub fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
pub fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
/// Difference of angles in (-π, π].
pub fn turn(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    a - (a / t).round() * t
}
/// Horizontal direction from the yaw (0 = +Z).
pub fn heading(yaw: f32) -> Vec2 {
    Vec2::new(yaw.sin(), yaw.cos())
}
pub fn yaw_of(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}
/// Deterministic smooth noise -1..1.
pub fn wobble(t: f32, seed: f32) -> f32 {
    ((t + seed * 1.7).sin() + (t * 1.63 + seed * 3.1).sin() * 0.7 + (t * 2.71 + seed * 5.3).sin() * 0.4) / 2.1
}
/// Three axes: X along `d`, Y as close as possible to `side`.
pub fn basis(d: Vec3, side: Vec3) -> Mat3 {
    let s = (side - d * side.dot(d)).normalize_or(d.any_orthonormal_vector());
    Mat3::from_cols(d, s, d.cross(s))
}

/// An implicit spring: stable at any stiffness and step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}
impl Spring {
    pub fn at(x: f32) -> Self {
        Self { x, v: 0.0 }
    }
    pub fn step(&mut self, target: f32, omega: f32, zeta: f32, dt: f32) -> f32 {
        let k = omega * omega * dt;
        self.v = (self.v + k * (target - self.x)) / (1.0 + 2.0 * zeta * omega * dt + k * dt);
        self.x += self.v * dt;
        self.x
    }
}

/// Intersection of the ray `p + d * t` (d is unit length) with a segment: the distance to it and the share
/// along the segment.
pub fn cross_segment(p: Vec2, d: Vec2, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
    let e = b - a;
    let den = d.perp_dot(e);
    if den.abs() < 1e-5 {
        return None;
    }
    let q = a - p;
    let (t, u) = (q.perp_dot(e) / den, q.perp_dot(d) / den);
    (t >= 0.0 && (0.0..=1.0).contains(&u)).then_some((t, u))
}
