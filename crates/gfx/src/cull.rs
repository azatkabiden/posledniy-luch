//! View frustum and culling.
use glam::{Mat4, Vec3, Vec4, Vec4Swizzles};

#[derive(Clone, Copy)]
pub struct Frustum {
    planes: [Vec4; 5],
}
impl Frustum {
    pub fn new(vp: Mat4) -> Self {
        let r = [vp.row(0), vp.row(1), vp.row(2), vp.row(3)];
        let n = |p: Vec4| p / p.xyz().length().max(1e-9);
        // There is no far plane: the perspective is infinite, with reversed z.
        Self { planes: [n(r[3] + r[0]), n(r[3] - r[0]), n(r[3] + r[1]), n(r[3] - r[1]), n(r[3])] }
    }
    #[inline]
    pub fn sphere(&self, c: Vec3, r: f32) -> bool {
        self.planes.iter().all(|p| p.xyz().dot(c) + p.w > -r)
    }
    #[inline]
    pub fn aabb(&self, lo: Vec3, hi: Vec3) -> bool {
        self.planes.iter().all(|p| {
            let v = Vec3::select(p.xyz().cmpgt(Vec3::ZERO), hi, lo);
            p.xyz().dot(v) + p.w > 0.0
        })
    }
}
