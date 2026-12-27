//! Камера среди упавших сосен. Физика о них не знает, поэтому уже готовая камера приподнимается здесь.
use crate::math::*;
use core3d::actors::{FallingTree, List, MAX_FALLING};
use core3d::frame::Camera;
use core3d::glam::{Mat4, Quat, Vec3};

/// Радиус кроны на доле `f` высоты от комля; ниже первых ветвей голый ствол.
pub fn crown(height: f32, f: f32) -> f32 {
    if f < 0.10 { 0.025 * height } else { 0.225 * height * (1.0 - f).max(0.0).powf(0.76) + 0.10 }
}

/// На сколько метров точка `p` не достаёт до верха лежащей кроны; ноль, если она в стороне или ствол ещё высоко.
pub fn buried(tree: &Mat4, p: Vec3, spare: f32) -> f32 {
    let (root, axis) = (tree.w_axis.truncate(), tree.y_axis.truncate());
    let tall = axis.length();
    // Стоящие и только что тронувшиеся.
    if axis.y > 0.86 * tall {
        return 0.0;
    }
    let (a, d) = (xz(axis), xz(p - root));
    let f = (d.dot(a) / a.length_squared().max(1e-4)).clamp(0.0, 1.0);
    let q = root + axis * f;
    let r = crown(tall, f) + spare;
    let away = xz(p - q).length();
    // Ствол над головой ещё падает: под ним проезжают.
    if away >= r || q.y - r * 0.5 > p.y + 0.8 {
        return 0.0;
    }
    (q.y + (r * r - away * away).sqrt() - p.y).max(0.0)
}

#[derive(Clone, Default)]
pub struct Boom {
    up: Spring,
    eye: Option<Vec3>,
    fly: Vec3,
}
impl Boom {
    /// Поднять камеру над стволами, которые лежат на её пути. `rider` остаётся в той же точке кадра.
    pub fn lift(&mut self, c: Camera, rider: Vec3, trees: &List<FallingTree, MAX_FALLING>, dt: f32) -> Camera {
        if c.cut || !c.eye.is_finite() {
            *self = Self::default();
        }
        if dt > 0.0
            && let Some(e) = self.eye
        {
            self.fly += ((c.eye - e) / dt - self.fly) * ease(10.0, dt);
        }
        self.eye = Some(c.eye);
        let fly = self.fly.clamp_length_max(35.0);
        let mut need = 0.0f32;
        for t in trees.iter() {
            if (t.transform.w_axis.truncate() - c.eye).length_squared() > 1600.0 {
                continue;
            }
            for k in -1..=6 {
                need = need.max(buried(&t.transform, c.eye + fly * (0.09 * k as f32), 0.45));
            }
            // Ветки не должны закрывать и самого райдера.
            for f in [0.2f32, 0.4, 0.6] {
                need = need.max(buried(&t.transform, c.eye.lerp(rider, f), 0.1) / (1.0 - f));
            }
        }
        let up = self.up.step(need.min(4.0), if need > self.up.x { 11.0 } else { 3.2 }, 1.0, dt.min(0.1)).max(0.0);
        if up < 1e-3 {
            return c;
        }
        let eye = c.eye + Vec3::Y * up;
        let q = Quat::from_rotation_arc((rider - c.eye).normalize_or(c.dir), (rider - eye).normalize_or(c.dir));
        Camera { eye, dir: (q * c.dir).normalize(), up: (q * c.up).normalize(), ..c }
    }
}
