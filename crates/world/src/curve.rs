//! Curves given by keys along Z and unrolled into a table with a 1 m step.

#[inline]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Smooth maximum with a transition of width k.
#[inline]
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}
#[inline]
pub fn bell(x: f32) -> f32 {
    (-x * x).exp()
}

#[derive(Clone)]
pub struct Table {
    pub z0: f32,
    pub v: Vec<f32>,
}

impl Table {
    pub fn from_fn(z0: i32, z1: i32, f: impl Fn(f32) -> f32) -> Self {
        Self { z0: z0 as f32, v: (z0..=z1).map(|z| f(z as f32)).collect() }
    }
    /// A natural cubic spline: its curvature is continuous, so a turn reads as a single arc.
    /// Constant beyond the outermost keys.
    pub fn spline(keys: &[(f32, f32)]) -> Self {
        let n = keys.len();
        let mut m = vec![0.0f32; n];
        // The tridiagonal sweep for the second derivatives.
        let (mut c, mut d) = (vec![0.0f32; n], vec![0.0f32; n]);
        for i in 1..n - 1 {
            let (h0, h1) = (keys[i].0 - keys[i - 1].0, keys[i + 1].0 - keys[i].0);
            let r = 6.0 * ((keys[i + 1].1 - keys[i].1) / h1 - (keys[i].1 - keys[i - 1].1) / h0);
            let q = 2.0 * (h0 + h1) - h0 * c[i - 1];
            c[i] = h1 / q;
            d[i] = (r - h0 * d[i - 1]) / q;
        }
        for i in (1..n - 1).rev() {
            m[i] = d[i] - c[i] * m[i + 1];
        }
        Self::from_fn(keys[0].0 as i32, keys[n - 1].0 as i32, |z| {
            let i = keys.windows(2).position(|w| z <= w[1].0).unwrap_or(n - 2);
            let ((z0, a), (z1, b)) = (keys[i], keys[i + 1]);
            let h = z1 - z0;
            let (p, q) = ((z1 - z) / h, (z - z0) / h);
            p * a + q * b + ((p * p * p - p) * m[i] + (q * q * q - q) * m[i + 1]) * h * h / 6.0
        })
    }
    /// Keys with smooth transitions and no overshoot: for slopes and widths.
    pub fn ease(keys: &[(f32, f32)]) -> Self {
        Self::from_fn(keys[0].0 as i32, keys[keys.len() - 1].0 as i32, |z| {
            let i = keys.windows(2).position(|w| z <= w[1].0).unwrap_or(keys.len() - 2);
            mix(keys[i].1, keys[i + 1].1, smooth(keys[i].0, keys[i + 1].0, z))
        })
    }
    pub fn z1(&self) -> f32 {
        self.z0 + (self.v.len() - 1) as f32
    }
    pub fn at(&self, z: f32) -> f32 {
        let q = (z - self.z0).clamp(0.0, (self.v.len() - 1) as f32);
        let i = (q as usize).min(self.v.len().saturating_sub(2));
        let t = q - i as f32;
        let g = |k: isize| self.v[(i as isize + k).clamp(0, self.v.len() as isize - 1) as usize];
        let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }
    pub fn slope(&self, z: f32) -> f32 {
        0.5 * (self.at(z + 1.0) - self.at(z - 1.0))
    }
}
