//! The camera among fallen pines. The physics does not know about them, so the finished camera is raised
//! here.
use crate::math::*;
use core3d::actors::{FallingTree, List, MAX_FALLING};
use core3d::frame::Camera;
use core3d::glam::{Mat4, Quat, Vec3};

/// Radius of the crown at the share `f` of the height from the butt; below the first branches the trunk is
/// bare.
pub fn crown(height: f32, f: f32) -> f32 {
    if f < 0.10 { 0.025 * height } else { 0.225 * height * (1.0 - f).max(0.0).powf(0.76) + 0.10 }
}

/// How many metres the point `p` falls short of the top of a lying crown; zero if it is off to the side or
/// the trunk is still high.
pub fn buried(tree: &Mat4, p: Vec3, spare: f32) -> f32 {
    let (root, axis) = (tree.w_axis.truncate(), tree.y_axis.truncate());
    let tall = axis.length();
    // Standing ones and those that have only just started moving.
    if axis.y > 0.86 * tall {
        return 0.0;
    }
    let (a, d) = (xz(axis), xz(p - root));
    let f = (d.dot(a) / a.length_squared().max(1e-4)).clamp(0.0, 1.0);
    let q = root + axis * f;
    let r = crown(tall, f) + spare;
    let away = xz(p - q).length();
    // The trunk overhead is still falling: there is a way under it.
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
    /// Raises the camera over the trunks lying in its way. `rider` stays at the same point of the frame.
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
            // The branches must not hide the rider either.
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
