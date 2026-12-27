//! Springs and rotations. The springs are implicit: stable at any stiffness and step.
use core3d::glam::{Mat3, Quat, Vec2, Vec3};

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// The share of the way to the target per step for exponential smoothing.
pub fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
/// A smooth minimum of two positive values.
pub fn soft_min(a: f32, b: f32) -> f32 {
    let (a, b) = (a.max(1e-4), b.max(1e-4));
    let r = a.min(b) / a.max(b);
    a.min(b) / (1.0 + r * r * r * r).powf(0.25)
}
pub fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
pub fn norm_or(v: Vec3, or: Vec3) -> Vec3 {
    let l = v.length();
    if l > 1e-5 { v / l } else { or }
}
/// The part of `v` perpendicular to the unit `n`, normalised.
pub fn ortho(v: Vec3, n: Vec3) -> Vec3 {
    norm_or(v - n * v.dot(n), n.any_orthonormal_vector())
}
/// An orthonormal frame: Y = up, Z closest to `fwd`.
pub fn frame(up: Vec3, fwd: Vec3) -> Quat {
    let z = ortho(fwd, up);
    Quat::from_mat3(&Mat3::from_cols(up.cross(z), up, z)).normalize()
}
/// A frame from the direction `d` and the hint `a` (for bones).
pub fn basis(d: Vec3, a: Vec3) -> Mat3 {
    let a = ortho(a, d);
    Mat3::from_cols(d, a, d.cross(a))
}
pub fn shortest(q: Quat) -> Quat {
    if q.w < 0.0 { -q } else { q }
}
/// Limits a rotation to the angle `max`.
pub fn limit_angle(q: Quat, max: f32) -> Quat {
    let v = shortest(q).to_scaled_axis();
    let l = v.length();
    if l > max { Quat::from_scaled_axis(v * (max / l)) } else { shortest(q) }
}

/// A soft limit: linear up to 60%, then smoothly pressed towards `max` without ever reaching it.
pub fn soft_limit_angle(q: Quat, max: f32) -> Quat {
    let v = shortest(q).to_scaled_axis();
    let l = v.length();
    let k = 0.6 * max;
    if l <= k {
        return shortest(q);
    }
    let r = max - k;
    Quat::from_scaled_axis(v * ((k + r * (1.0 - (-(l - k) / r).exp())) / l))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct S1 {
    pub x: f32,
    pub v: f32,
}
impl S1 {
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
#[derive(Clone, Copy, Debug, Default)]
pub struct S3 {
    pub x: Vec3,
    pub v: Vec3,
}
impl S3 {
    pub fn at(x: Vec3) -> Self {
        Self { x, v: Vec3::ZERO }
    }
    pub fn step(&mut self, target: Vec3, omega: f32, zeta: f32, dt: f32) -> Vec3 {
        let k = omega * omega * dt;
        self.v = (self.v + (target - self.x) * k) / (1.0 + 2.0 * zeta * omega * dt + k * dt);
        self.x += self.v * dt;
        self.x
    }
}

/// Deterministic smooth noise -1..1 (a sum of incommensurate sines).
pub fn wobble(t: f32, seed: f32) -> f32 {
    ((t * 1.0 + seed * 1.7).sin() + (t * 1.63 + seed * 3.1).sin() * 0.7 + (t * 2.71 + seed * 5.3).sin() * 0.4) / 2.1
}

/// Smoothly presses against a limit: unchanged up to `from`, then an asymptote to `to` (in either
/// direction).
pub fn soft_cap(x: f32, from: f32, to: f32) -> f32 {
    let r = to - from;
    if (x - from) * r <= 0.0 { x } else { from + r * (1.0 - (-(x - from) / r).exp()) }
}

/// The nearest points of two segments.
pub fn nearest(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> (Vec3, Vec3) {
    let (u, v, w) = (b - a, d - c, a - c);
    let (uu, uv, vv) = (u.length_squared().max(1e-9), u.dot(v), v.length_squared().max(1e-9));
    let (uw, vw) = (u.dot(w), v.dot(w));
    let det = uu * vv - uv * uv;
    let s = if det > 1e-7 { ((uv * vw - vv * uw) / det).clamp(0.0, 1.0) } else { 0.5 };
    let t = ((uv * s + vw) / vv).clamp(0.0, 1.0);
    let s = ((uv * t - uw) / uu).clamp(0.0, 1.0);
    (a + u * s, c + v * t)
}
