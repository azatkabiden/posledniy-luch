//! Deterministic noise. The same hash as in references/src/scene.glsl.
use glam::{Vec2, Vec3};

#[inline]
pub fn hu(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}
#[inline]
pub fn hash2i(i: i32, j: i32, seed: u32) -> f32 {
    let b = hu((j as u32).wrapping_mul(3_812_015_801).wrapping_add(77).wrapping_add(seed));
    hu((i as u32).wrapping_mul(1_597_334_673) ^ b) as f32 / 4_294_967_296.0
}
#[inline]
pub fn hash3i(i: i32, j: i32, k: i32) -> f32 {
    let c = hu((k as u32).wrapping_mul(2_798_796_415));
    let b = hu((j as u32).wrapping_mul(3_812_015_801) ^ c);
    hu((i as u32).wrapping_mul(1_597_334_673) ^ b) as f32 / 4_294_967_296.0
}
pub fn noise2(p: Vec2, seed: u32) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let a = hash2i(x, y, seed) * (1.0 - u.x) + hash2i(x + 1, y, seed) * u.x;
    let b = hash2i(x, y + 1, seed) * (1.0 - u.x) + hash2i(x + 1, y + 1, seed) * u.x;
    a * (1.0 - u.y) + b * u.y
}
/// The value and the analytic gradient.
pub fn noised2(p: Vec2, seed: u32) -> (f32, Vec2) {
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let (x, y) = (i.x as i32, i.y as i32);
    let (a, b, c, d) = (hash2i(x, y, seed), hash2i(x + 1, y, seed), hash2i(x, y + 1, seed), hash2i(x + 1, y + 1, seed));
    let k = a - b - c + d;
    (a + (b - a) * u.x + (c - a) * u.y + k * u.x * u.y, du * Vec2::new(b - a + k * u.y, c - a + k * u.x))
}
pub fn noise3(p: Vec3) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let e = |y: i32, z: i32| l(hash3i(x, y, z), hash3i(x + 1, y, z), u.x);
    l(l(e(y, z), e(y + 1, z), u.y), l(e(y, z + 1), e(y + 1, z + 1), u.y), u.z)
}
pub fn fbm2(mut p: Vec2, octaves: u32, seed: u32) -> f32 {
    let (mut s, mut a) = (0.0, 0.5);
    for _ in 0..octaves {
        s += a * noise2(p, seed);
        p = Vec2::new(1.6 * p.x - 1.2 * p.y, 1.2 * p.x + 1.6 * p.y) + 3.1;
        a *= 0.5;
    }
    s
}
/// A simple random number generator for placement and particles.
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        hu(self.0)
    }
    pub fn f(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}
