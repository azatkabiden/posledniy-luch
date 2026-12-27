//! Fast search for obstacles near a point: a uniform grid over the list of colliders.
use crate::math::*;
use core3d::glam::{Vec2, Vec3};
use core3d::scene::{Collider, World};

const CELL: f32 = 6.0;
/// A margin around an obstacle so that querying one cell is enough.
const MARGIN: f32 = 2.6;

pub struct Obstacles {
    items: Vec<Collider>,
    origin: Vec2,
    w: i32,
    h: i32,
    start: Vec<u32>,
    refs: Vec<u32>,
}

pub fn bounds(c: &Collider) -> (Vec2, f32) {
    match *c {
        Collider::Cylinder { base, radius, .. } => (xz(base), radius),
        Collider::Box { center, half, .. } => (xz(center), xz(half).length()),
        Collider::Sphere { center, radius } => (xz(center), radius),
    }
}

impl Obstacles {
    pub fn new(items: Vec<Collider>) -> Self {
        let (mut lo, mut hi) = (Vec2::splat(0.0), Vec2::splat(1.0));
        for (i, c) in items.iter().enumerate() {
            let (p, r) = bounds(c);
            let r = Vec2::splat(r + MARGIN);
            if i == 0 {
                (lo, hi) = (p - r, p + r);
            }
            lo = lo.min(p - r);
            hi = hi.max(p + r);
        }
        let (w, h) = (((hi.x - lo.x) / CELL) as i32 + 1, ((hi.y - lo.y) / CELL) as i32 + 1);
        let mut out = Self { items, origin: lo, w, h, start: vec![0; (w * h) as usize + 1], refs: Vec::new() };
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for (i, c) in out.items.iter().enumerate() {
            let (p, r) = bounds(c);
            let a = ((p - lo - (r + MARGIN)) / CELL).floor().max(Vec2::ZERO);
            let b = ((p - lo + (r + MARGIN)) / CELL).floor();
            for j in a.y as i32..=(b.y as i32).min(h - 1) {
                for k in a.x as i32..=(b.x as i32).min(w - 1) {
                    pairs.push(((j * w + k) as u32, i as u32));
                }
            }
        }
        pairs.sort_unstable();
        for (c, i) in pairs {
            out.start[c as usize + 1] += 1;
            out.refs.push(i);
        }
        for i in 1..out.start.len() {
            out.start[i] += out.start[i - 1];
        }
        out
    }

    /// What gets in the camera's way: the colliders of the world and the crowns of trees.
    pub fn for_camera(world: &World) -> Self {
        let mut v = world.colliders.clone();
        v.extend(world.trees.iter().map(|t| Collider::Cylinder {
            base: t.pos,
            radius: (t.height * 0.17).clamp(0.4, 2.4),
            height: t.height * CROWN,
        }));
        Self::new(v)
    }

    pub fn near(&self, p: Vec3) -> impl Iterator<Item = &Collider> {
        let q = ((xz(p) - self.origin) / CELL).floor();
        let inside = q.x >= 0.0 && q.y >= 0.0 && (q.x as i32) < self.w && (q.y as i32) < self.h;
        let r = if inside {
            let c = (q.y as i32 * self.w + q.x as i32) as usize;
            self.start[c] as usize..self.start[c + 1] as usize
        } else {
            0..0
        };
        self.refs[r].iter().map(|&i| &self.items[i as usize])
    }
}

/// The share of a fir's height that the crown cylinder is raised by in `for_camera`.
const CROWN: f32 = 0.85;

/// How far a point is inside thick needles, m: a real crown narrows upwards, and the cylinder is only
/// good for searching.
pub fn foliage(c: &Collider, p: Vec3) -> f32 {
    match *c {
        Collider::Cylinder { base, radius, height } if radius >= 0.4 => {
            let h = height / CROWN;
            let f = ((p.y - base.y) / h).clamp(0.0, 1.0);
            0.155 * (1.0 - f).powf(0.8) * h - (xz(p) - xz(base)).length()
        }
        _ => -9.0,
    }
}

/// Fixed obstacles together with the live ones: falling pines, logs, machines, the bear.
pub struct Hazards<'a> {
    pub fixed: &'a Obstacles,
    pub live: &'a [(Collider, Vec3)],
}
impl Hazards<'_> {
    pub fn near(&self, p: Vec3) -> impl Iterator<Item = &Collider> {
        self.around(p).map(|c| c.0)
    }
    /// An obstacle and its velocity.
    pub fn around(&self, p: Vec3) -> impl Iterator<Item = (&Collider, Vec3)> {
        let close = move |c: &Collider| {
            let (q, r) = bounds(c);
            (q - xz(p)).length_squared() < (r + MARGIN).powi(2)
        };
        self.fixed.near(p).map(|c| (c, Vec3::ZERO)).chain(self.live.iter().filter(move |c| close(&c.0)).map(|c| (&c.0, c.1)))
    }
}

/// The outward normal and the penetration depth of the sphere (p, r) in an obstacle.
pub fn contact(c: &Collider, p: Vec3, r: f32) -> Option<(Vec3, f32)> {
    match *c {
        Collider::Sphere { center, radius } => {
            let d = p - center;
            let l = d.length();
            (l < radius + r).then(|| (norm_or(d, Vec3::Y), radius + r - l))
        }
        Collider::Cylinder { base, radius, height } => {
            let d = Vec3::new(p.x - base.x, 0.0, p.z - base.z);
            let l = d.length();
            let above = p.y - (base.y + height);
            if l >= radius + r || above >= r || p.y < base.y - 2.0 {
                return None;
            }
            let out = norm_or(d, Vec3::X);
            if above <= 0.0 {
                return Some((out, radius + r - l));
            }
            // The upper cap: the edge is rounded so that the normal changes smoothly.
            let e = out * (l - radius).max(0.0) + Vec3::Y * above;
            let q = e.length();
            (q < r).then(|| (norm_or(e, Vec3::Y), r - q))
        }
        Collider::Box { center, half, yaw } => {
            let (s, c) = yaw.sin_cos();
            let d = p - center;
            let q = Vec3::new(c * d.x - s * d.z, d.y, s * d.x + c * d.z);
            let e = q - q.clamp(-half, half);
            let l = e.length();
            let (n, depth) = if l > 1e-5 {
                if l >= r {
                    return None;
                }
                (e / l, r - l)
            } else {
                // Inside a box: push out through the nearest side or top face.
                let g = half - q.abs();
                if g.x < g.z && g.x < g.y {
                    (Vec3::X * q.x.signum(), g.x + r)
                } else if g.z < g.y || q.y < 0.0 {
                    (Vec3::Z * q.z.signum(), g.z + r)
                } else {
                    (Vec3::Y, g.y + r)
                }
            };
            Some((Vec3::new(c * n.x + s * n.z, n.y, -s * n.x + c * n.z), depth))
        }
    }
}
