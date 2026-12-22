//! Мелкая математика крейта.
use core3d::glam::{Mat3, Vec2, Vec3};

pub const G: f32 = 9.81;

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Доля пути к цели за шаг для экспоненциального сглаживания.
pub fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
pub fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
/// Разница углов в (-π, π].
pub fn turn(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    a - (a / t).round() * t
}
/// Горизонтальное направление по рысканью (0 = +Z).
pub fn heading(yaw: f32) -> Vec2 {
    Vec2::new(yaw.sin(), yaw.cos())
}
pub fn yaw_of(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}
/// Детерминированный плавный шум -1..1.
pub fn wobble(t: f32, seed: f32) -> f32 {
    ((t + seed * 1.7).sin() + (t * 1.63 + seed * 3.1).sin() * 0.7 + (t * 2.71 + seed * 5.3).sin() * 0.4) / 2.1
}
/// Тройка осей: X вдоль `d`, Y ближе всего к `side`.
pub fn basis(d: Vec3, side: Vec3) -> Mat3 {
    let s = (side - d * side.dot(d)).normalize_or(d.any_orthonormal_vector());
    Mat3::from_cols(d, s, d.cross(s))
}

/// Неявная пружина: устойчива при любой жёсткости и шаге.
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

/// Пересечение луча `p + d * t` (d единичный) с отрезком: путь до него и доля вдоль отрезка.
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
