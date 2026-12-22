use glam::{Vec2, Vec3};

/// Регулярная сетка значений. Узел (i, j) лежит в `origin + (i, j) * cell` (x, z).
#[derive(Clone, Default)]
pub struct Grid<T> {
    pub origin: Vec2,
    pub cell: f32,
    pub w: usize,
    pub h: usize,
    pub data: Vec<T>,
}

impl<T: Copy> Grid<T> {
    pub fn filled(origin: Vec2, cell: f32, w: usize, h: usize, v: T) -> Self {
        Self { origin, cell, w, h, data: vec![v; w * h] }
    }
    #[inline]
    pub fn at(&self, i: i32, j: i32) -> T {
        let i = i.clamp(0, self.w as i32 - 1) as usize;
        let j = j.clamp(0, self.h as i32 - 1) as usize;
        self.data[j * self.w + i]
    }
    #[inline]
    pub fn node(&self, i: usize, j: usize) -> Vec2 {
        self.origin + Vec2::new(i as f32, j as f32) * self.cell
    }
    pub fn size(&self) -> Vec2 {
        Vec2::new((self.w - 1) as f32, (self.h - 1) as f32) * self.cell
    }
    pub fn contains(&self, p: Vec2) -> bool {
        let q = p - self.origin;
        let s = self.size();
        q.x >= 0.0 && q.y >= 0.0 && q.x <= s.x && q.y <= s.y
    }
    #[inline]
    fn locate(&self, p: Vec2) -> (i32, i32, f32, f32) {
        let q = (p - self.origin) / self.cell;
        let (fx, fy) = (q.x.floor(), q.y.floor());
        (fx as i32, fy as i32, q.x - fx, q.y - fy)
    }
}

impl Grid<f32> {
    pub fn bilinear(&self, p: Vec2) -> f32 {
        let (i, j, u, v) = self.locate(p);
        let a = self.at(i, j) * (1.0 - u) + self.at(i + 1, j) * u;
        let b = self.at(i, j + 1) * (1.0 - u) + self.at(i + 1, j + 1) * u;
        a * (1.0 - v) + b * v
    }

    /// Кубический B-сплайн: высота и градиент (dh/dx, dh/dz). C2-гладко.
    /// Физика и рендер обязаны использовать именно эту поверхность, иначе доска утонет или повиснет.
    pub fn bspline(&self, p: Vec2) -> (f32, Vec2) {
        let (i, j, u, v) = self.locate(p);
        let w = |t: f32| {
            let s = 1.0 - t;
            [s * s * s / 6.0, (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0, (3.0 * s * s * s - 6.0 * s * s + 4.0) / 6.0, t * t * t / 6.0]
        };
        let d = |t: f32| {
            let s = 1.0 - t;
            [-0.5 * s * s, 1.5 * t * t - 2.0 * t, -1.5 * s * s + 2.0 * s, 0.5 * t * t]
        };
        let (wx, wy, dx, dy) = (w(u), w(v), d(u), d(v));
        let (mut h, mut gx, mut gy) = (0.0, 0.0, 0.0);
        for b in 0..4 {
            let (mut r, mut rd) = (0.0, 0.0);
            for a in 0..4 {
                let s = self.at(i - 1 + a as i32, j - 1 + b as i32);
                r += wx[a] * s;
                rd += dx[a] * s;
            }
            h += wy[b] * r;
            gx += wy[b] * rd;
            gy += dy[b] * r;
        }
        (h, Vec2::new(gx, gy) / self.cell)
    }

    pub fn normal(&self, p: Vec2) -> Vec3 {
        let (_, g) = self.bspline(p);
        Vec3::new(-g.x, 1.0, -g.y).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bspline_reproduces_plane_and_gradient() {
        let mut g = Grid::filled(Vec2::new(-5.0, -5.0), 0.5, 40, 40, 0.0f32);
        for j in 0..g.h {
            for i in 0..g.w {
                let p = g.node(i, j);
                g.data[j * g.w + i] = 0.3 * p.x - 0.7 * p.y + 2.0;
            }
        }
        let (h, d) = g.bspline(Vec2::new(1.23, 2.34));
        assert!((h - (0.3 * 1.23 - 0.7 * 2.34 + 2.0)).abs() < 1e-3);
        assert!((d - Vec2::new(0.3, -0.7)).length() < 1e-3);
    }
}
