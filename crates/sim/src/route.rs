//! The route: progress, direction and time of day along the centre line.
use crate::math::*;
use core3d::glam::{Vec2, Vec3};
use core3d::scene::World;

/// The shares of the run's length where the zones change, and tod at their borders
/// (docs/DESIGN.md).
const ZONES: [(f32, f32); 4] = [(0.0, 0.0), (1100.0 / 3600.0, 0.25), (2500.0 / 3600.0, 0.65), (1.0, 1.0)];

#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// The segment number with a fractional part.
    pub at: f32,
    /// The tangent (horizontal).
    pub dir: Vec3,
}

/// The nearest point of the route. `hint` limits the search to neighbouring segments.
pub fn locate(route: &[Vec3], p: Vec3, hint: Option<f32>) -> Place {
    let n = route.len().saturating_sub(1);
    if n == 0 {
        return Place { at: 0.0, dir: Vec3::Z };
    }
    let range = match hint {
        Some(h) => (h as usize).saturating_sub(6)..((h as usize) + 12).min(n),
        None => 0..n,
    };
    let (mut best, mut out) = (f32::MAX, Place { at: 0.0, dir: Vec3::Z });
    for i in range {
        let (a, d) = (xz(route[i]), xz(route[i + 1]) - xz(route[i]));
        let q = xz(p) - a;
        let t = (q.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let e = q - d * t;
        if e.length_squared() < best {
            best = e.length_squared();
            let d = d.normalize_or(Vec2::Y);
            out = Place { at: i as f32 + t, dir: Vec3::new(d.x, 0.0, d.y) };
        }
    }
    out
}

/// A point of the route by its fractional segment number.
pub fn point(route: &[Vec3], at: f32) -> Vec3 {
    match route.len() {
        0 => Vec3::ZERO,
        1 => route[0],
        n => {
            let at = at.clamp(0.0, (n - 1) as f32);
            let i = (at as usize).min(n - 2);
            route[i].lerp(route[i + 1], at - i as f32)
        }
    }
}

/// The direction of the route `far` metres ahead.
pub fn ahead(route: &[Vec3], at: f32, far: f32) -> Vec3 {
    let n = route.len();
    if n < 3 {
        return Vec3::Z;
    }
    let i = (at as usize).min(n - 2);
    let cell = xz(route[i + 1] - route[i]).length().max(0.5);
    let at = at + far / cell;
    let d = point(route, at + 1.0) - point(route, (at - 1.0).min((n - 3) as f32));
    norm_or(Vec3::new(d.x, 0.0, d.z), Vec3::Z)
}

/// The time of day at a point of the route: by the share of the run covered along Z.
pub fn tod(world: &World, at: f32) -> f32 {
    let (Some(a), Some(b)) = (world.route.first(), world.route.last()) else { return 0.0 };
    let span = b.z - a.z;
    let t = if span.abs() > 1.0 { (point(&world.route, at).z - a.z) / span } else { at / world.route.len() as f32 };
    let i = ZONES.windows(2).position(|w| t < w[1].0).unwrap_or(ZONES.len() - 2);
    let ((x0, y0), (x1, y1)) = (ZONES[i], ZONES[i + 1]);
    lerp(y0, y1, ((t - x0) / (x1 - x0)).clamp(0.0, 1.0))
}
