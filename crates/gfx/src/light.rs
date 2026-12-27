//! Sun shadow cascades. Cascade 0 is drawn every frame, 1 and 2 are cached until the camera leaves the
//! margin.
use glam::{Mat4, Vec3, Vec4};

#[derive(Clone, Copy)]
pub struct Cascade {
    /// World -> [0,1]² and depth.
    pub m: Mat4,
    /// Side of the square and depth of the volume, m.
    pub size: f32,
    pub depth: f32,
    center: Vec3,
    sun: Vec3,
    pub age: u32,
    pub valid: bool,
}

/// Size, forward shift of the centre, depth, margin before a redraw, update period in frames (the sun
/// creeps).
struct Plan {
    size: f32,
    ahead: f32,
    depth: f32,
    slack: f32,
    period: u32,
}
const PLAN: [Plan; 3] = [
    Plan { size: 22.0, ahead: 6.5, depth: 70.0, slack: 0.0, period: 1 },
    Plan { size: 96.0, ahead: 32.0, depth: 260.0, slack: 9.0, period: 12 },
    Plan { size: 380.0, ahead: 140.0, depth: 700.0, slack: 34.0, period: 40 },
];

pub struct Cascades {
    pub c: [Cascade; 3],
}
impl Cascades {
    pub fn new() -> Self {
        let z = Cascade { m: Mat4::IDENTITY, size: 1.0, depth: 1.0, center: Vec3::ZERO, sun: Vec3::Y, age: 0, valid: false };
        Self { c: [z; 3] }
    }
    pub fn invalidate(&mut self) {
        self.c.iter_mut().for_each(|c| c.valid = false);
    }
    /// Ask for cascade `i` to be redrawn if it is at least `age` frames old: something in it moved.
    pub fn touch(&mut self, i: usize, age: u32) {
        if self.c[i].age >= age {
            self.c[i].valid = false;
        }
    }
    /// Update the matrices. Returns which cascades have to be redrawn.
    pub fn update(&mut self, eye: Vec3, dir: Vec3, rider: Vec3, sun: Vec3, texels: usize) -> [bool; 3] {
        let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::Z);
        let mut out = [false; 3];
        for (i, (c, p)) in self.c.iter_mut().zip(&PLAN).enumerate() {
            c.age += 1;
            let mut want = eye + flat * p.ahead;
            want.y = rider.y;
            if i == 0 {
                want = eye.lerp(rider, 0.8) + flat * 1.5;
                want.y = rider.y;
            } else {
                // The slope goes down: the centre of the volume follows it.
                want.y -= 0.22 * p.ahead * flat.z;
            }
            let moved = (want - c.center).length() > p.slack;
            // A cached cascade also updates by itself: otherwise the shadows would lag behind the sun.
            let stale = c.age >= p.period && c.sun.distance(sun) > 1e-6;
            if c.valid && !moved && !stale {
                continue;
            }
            // At most one cached cascade per frame unless it is broken: no spikes in frame time.
            if i == 2 && c.valid && out[1] && (want - c.center).length() < p.slack * 1.5 {
                continue;
            }
            // Light basis with an axis along the azimuth: texels line up with the direction of the shadows.
            let z = -sun;
            let x = z.cross(Vec3::Y).normalize();
            let y = x.cross(z);
            let texel = p.size / texels as f32;
            let snap = |v: f32| (v / texel).round() * texel;
            let (cx, cy, cz) = (snap(want.dot(x)), snap(want.dot(y)), want.dot(z));
            // Receivers take the second half of the depth; blockers in front of the volume are clamped to the
            // near plane.
            let z0 = cz - p.depth * 0.5;
            let rows = |a: Vec3, k: f32, b: f32| Vec4::new(a.x * k, a.y * k, a.z * k, b);
            let (kx, kz) = (1.0 / p.size, 1.0 / p.depth);
            c.m = Mat4::from_cols(rows(x, kx, 0.5 - cx * kx), rows(y, -kx, 0.5 + cy * kx), rows(z, kz, -z0 * kz), Vec4::W).transpose();
            (c.size, c.depth, c.center, c.sun, c.age, c.valid) = (p.size, p.depth, want, sun, 0, true);
            out[i] = true;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn center_maps_to_middle_and_light_is_depth() {
        let mut c = Cascades::new();
        let sun = Vec3::new(-0.4, 0.13, 0.9).normalize();
        assert_eq!(c.update(Vec3::new(5.0, 100.0, 9.0), Vec3::Z, Vec3::new(5.0, 99.0, 15.0), sun, 2048), [true; 3]);
        for k in &c.c {
            let a = k.m.transform_point3(k.center);
            assert!((a - Vec3::splat(0.5)).length() < 0.01, "{a}");
            let b = k.m.transform_point3(k.center + sun * 10.0);
            assert!((b.x - a.x).abs() < 1e-4 && b.z < a.z);
        }
        assert_eq!(c.update(Vec3::new(5.0, 100.0, 9.5), Vec3::Z, Vec3::new(5.0, 99.0, 15.5), sun, 2048), [true, false, false]);
    }
}
