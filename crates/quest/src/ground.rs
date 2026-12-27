//! The route by arc length and the obstacles near a point.
use crate::math::*;
use core3d::glam::{Vec2, Vec3};
use core3d::level::{Level, RailKind};
use core3d::scene::{Collider, World};

/// The axis measured in metres, not in segment numbers.
pub struct Route {
    points: Vec<Vec3>,
    sum: Vec<f32>,
}
impl Route {
    pub fn new(world: &World) -> Self {
        let mut points = world.route.clone();
        // Test worlds may have an empty route: replace it with a straight line down the slope.
        if points.len() < 2 {
            points = vec![world.spawn, world.spawn + Vec3::Z * 100.0];
        }
        let mut sum = vec![0.0];
        for w in points.windows(2) {
            sum.push(sum[sum.len() - 1] + (xz(w[1]) - xz(w[0])).length().max(1e-3));
        }
        Self { points, sum }
    }
    pub fn length(&self) -> f32 {
        self.sum[self.sum.len() - 1]
    }
    /// A share of the route (as in `World::progress`) to metres.
    pub fn meters(&self, progress: f32) -> f32 {
        let at = progress.clamp(0.0, 1.0) * (self.points.len() - 1) as f32;
        let i = (at as usize).min(self.points.len() - 2);
        lerp(self.sum[i], self.sum[i + 1], at - i as f32)
    }
    pub fn progress(&self, s: f32) -> f32 {
        let i = self.piece(s);
        let t = ((s - self.sum[i]) / (self.sum[i + 1] - self.sum[i])).clamp(0.0, 1.0);
        (i as f32 + t) / (self.points.len() - 1) as f32
    }
    fn piece(&self, s: f32) -> usize {
        self.sum.partition_point(|v| *v <= s).clamp(1, self.points.len() - 1) - 1
    }
    /// The point at a distance `s` from the start; beyond the ends the line continues straight.
    pub fn at(&self, s: f32) -> Vec2 {
        let i = self.piece(s);
        let (a, b) = (xz(self.points[i]), xz(self.points[i + 1]));
        a + (b - a) * ((s - self.sum[i]) / (self.sum[i + 1] - self.sum[i]))
    }
    /// The direction smoothed over ±`r` metres.
    pub fn dir(&self, s: f32, r: f32) -> Vec2 {
        (self.at(s + r) - self.at(s - r)).normalize_or(Vec2::Y)
    }
    /// The nearest place of the route: (metres, distance sideways). `hint` limits the search to its
    /// surroundings.
    pub fn locate(&self, p: Vec2, hint: Option<f32>) -> (f32, f32) {
        let n = self.points.len() - 1;
        let range = match hint {
            Some(s) => {
                let i = self.piece(s);
                i.saturating_sub(5)..(i + 8).min(n)
            }
            None => 0..n,
        };
        let (mut best, mut at) = (f32::MAX, 0.0);
        for i in range {
            let (a, d) = (xz(self.points[i]), xz(self.points[i + 1]) - xz(self.points[i]));
            let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let e = (p - a - d * t).length_squared();
            if e < best {
                (best, at) = (e, lerp(self.sum[i], self.sum[i + 1], t));
            }
        }
        (at, best.sqrt())
    }
}

/// A lying trunk the bear leaps over: a segment and the height of its top above the snow.
#[derive(Clone, Copy, Debug)]
pub struct Hurdle {
    pub a: Vec2,
    pub b: Vec2,
    pub top: f32,
}

const CELL: f32 = 8.0;
const MARGIN: f32 = 2.5;

/// A grid of tall obstacles to go around, plus a list of low ones that are leapt over.
pub struct Field {
    items: Vec<Collider>,
    pub hurdles: Vec<Hurdle>,
    origin: Vec2,
    w: i32,
    h: i32,
    start: Vec<u32>,
    refs: Vec<u32>,
}

fn bounds(c: &Collider) -> (Vec2, f32) {
    match *c {
        Collider::Cylinder { base, radius, .. } => (xz(base), radius),
        Collider::Box { center, half, .. } => (xz(center), xz(half).length()),
        Collider::Sphere { center, radius } => (xz(center), radius),
    }
}
/// The distance in plan from a point to an obstacle (negative inside) and the direction outwards.
pub fn away(c: &Collider, p: Vec2) -> (f32, Vec2) {
    let round = |q: Vec2, r: f32| {
        let d = p - q;
        let l = d.length();
        (l - r, if l > 1e-4 { d / l } else { Vec2::X })
    };
    match *c {
        Collider::Cylinder { base, radius, .. } => round(xz(base), radius),
        Collider::Sphere { center, radius } => round(xz(center), radius),
        Collider::Box { center, half, yaw } => {
            let (s, k) = yaw.sin_cos();
            let d = p - xz(center);
            let q = Vec2::new(k * d.x - s * d.y, s * d.x + k * d.y);
            let h = xz(half);
            let e = q - q.clamp(-h, h);
            let (l, n) = if e.length_squared() > 1e-8 {
                (e.length(), e.normalize())
            } else {
                let g = h - q.abs();
                if g.x < g.y { (-g.x, Vec2::X * q.x.signum()) } else { (-g.y, Vec2::Y * q.y.signum()) }
            };
            (l, Vec2::new(k * n.x + s * n.y, -s * n.x + k * n.y))
        }
    }
}

impl Field {
    pub fn new(level: &Level) -> Self {
        let world = &level.world;
        let (mut items, mut hurdles) = (Vec::new(), Vec::new());
        for c in &world.colliders {
            let (p, _) = bounds(c);
            let top = match *c {
                Collider::Cylinder { base, height, .. } => base.y + height,
                Collider::Box { center, half, .. } => center.y + half.y,
                Collider::Sphere { center, radius } => center.y + radius,
            } - world.height(p.x, p.y);
            match *c {
                Collider::Box { half, yaw, .. } if top < 1.1 && half.x.min(half.z) < 0.6 => {
                    let along = if half.x > half.z { Vec2::new(yaw.cos(), -yaw.sin()) * half.x } else { heading(yaw) * half.z };
                    if top > 0.15 {
                        hurdles.push(Hurdle { a: p - along, b: p + along, top });
                    }
                }
                // Bumps and sunken rocks the bear simply runs over.
                _ if top < 0.45 => {}
                _ => items.push(*c),
            }
        }
        for t in &level.data.loose_trees {
            items.push(Collider::Cylinder { base: t.pos, radius: 0.02 * t.height, height: t.height });
        }
        for r in level.data.rails.iter().filter(|r| r.kind == RailKind::Log) {
            for w in r.points.windows(2) {
                let m = (w[0] + w[1]) * 0.5;
                let top = m.y - world.height(m.x, m.z);
                if (0.15..1.2).contains(&top) {
                    hurdles.push(Hurdle { a: xz(w[0]), b: xz(w[1]), top });
                }
            }
        }
        let (mut lo, mut hi) = (Vec2::ZERO, Vec2::ONE);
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
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for (i, c) in items.iter().enumerate() {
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
        let mut start = vec![0u32; (w * h) as usize + 1];
        for (c, _) in &pairs {
            start[*c as usize + 1] += 1;
        }
        for i in 1..start.len() {
            start[i] += start[i - 1];
        }
        Self { items, hurdles, origin: lo, w, h, start, refs: pairs.into_iter().map(|p| p.1).collect() }
    }
    pub fn near(&self, p: Vec2) -> impl Iterator<Item = &Collider> {
        let q = ((p - self.origin) / CELL).floor();
        let inside = q.x >= 0.0 && q.y >= 0.0 && (q.x as i32) < self.w && (q.y as i32) < self.h;
        let r = if inside {
            let c = (q.y as i32 * self.w + q.x as i32) as usize;
            self.start[c] as usize..self.start[c + 1] as usize
        } else {
            0..0
        };
        self.refs[r].iter().map(|&i| &self.items[i as usize])
    }
    /// Pushes a circle of radius `r` out of the obstacles. Returns the last normal if it touched any.
    pub fn push_out(&self, p: &mut Vec2, r: f32) -> Option<Vec2> {
        let mut hit = None;
        for c in self.near(*p) {
            let (d, n) = away(c, *p);
            if d < r {
                *p += n * (r - d);
                hit = Some(n);
            }
        }
        hit
    }
}
