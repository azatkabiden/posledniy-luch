//! Свет и цвет по времени суток. Ключевые кадры взяты из утверждённых референсов (references/src/scene.glsl).
use glam::Vec3;

/// Азимут солнца фиксирован: солнце впереди-справа по спуску. Меняется только высота.
/// Горизонтальное направление на солнце (единичное, y = 0).
pub fn sun_azimuth() -> Vec3 {
    Vec3::new(-0.55, 0.0, 1.0).normalize()
}

#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    /// Тангенс угла места солнца (может быть < 0 после заката).
    pub sun_tan: f32,
    pub sun_color: Vec3,
    pub zenith: Vec3,
    pub mid: Vec3,
    pub horizon: Vec3,
    /// Сияние вокруг солнца.
    pub glow: Vec3,
    pub cloud_lit: Vec3,
    pub cloud_dark: Vec3,
    pub fog: Vec3,
    pub fog_sun: Vec3,
    /// Рассеянный свет сверху и снизу (отскок от снега).
    pub amb_up: Vec3,
    pub amb_down: Vec3,
    /// Плотность дымки, 1/м у дна долины.
    pub fog_density: f32,
    /// Плотность приземного тумана для солнечных лучей.
    pub shafts: f32,
    pub stars: f32,
    pub exposure: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[rustfmt::skip]
const KEYS: [(f32, Atmosphere); 5] = [
    // Закат на хребте (A1)
    (0.0, Atmosphere { sun_tan: 0.135, sun_color: v(8.0, 4.0, 1.76), zenith: v(0.10, 0.19, 0.50), mid: v(0.72, 0.34, 0.42), horizon: v(1.55, 0.70, 0.28),
        glow: v(1.4, 0.55, 0.16), cloud_lit: v(2.1, 0.92, 0.42), cloud_dark: v(0.74, 0.36, 0.44), fog: v(0.45, 0.32, 0.42), fog_sun: v(1.10, 0.50, 0.26),
        amb_up: v(0.25, 0.28, 0.50), amb_down: v(0.36, 0.28, 0.38), fog_density: 0.000075, shafts: 0.0004, stars: 0.0, exposure: 0.80 }),
    // Золотой лес с лучами (композиция A2 в закатном свете)
    (0.36, Atmosphere { sun_tan: 0.085, sun_color: v(7.4, 3.3, 1.25), zenith: v(0.11, 0.17, 0.44), mid: v(0.74, 0.36, 0.42), horizon: v(1.60, 0.70, 0.30),
        glow: v(1.35, 0.52, 0.17), cloud_lit: v(2.1, 0.80, 0.38), cloud_dark: v(0.66, 0.31, 0.42), fog: v(0.47, 0.33, 0.43), fog_sun: v(1.12, 0.52, 0.28),
        amb_up: v(0.24, 0.26, 0.47), amb_down: v(0.34, 0.26, 0.36), fog_density: 0.00009, shafts: 0.0065, stars: 0.0, exposure: 0.82 }),
    // Солнце у самого края: свет алый, тени синеют, воздух уже без золотой пыли
    (0.51, Atmosphere { sun_tan: 0.026, sun_color: v(6.3, 2.35, 1.02), zenith: v(0.085, 0.125, 0.36), mid: v(0.58, 0.27, 0.40), horizon: v(1.42, 0.54, 0.30),
        glow: v(1.10, 0.40, 0.17), cloud_lit: v(1.70, 0.58, 0.36), cloud_dark: v(0.48, 0.23, 0.36), fog: v(0.32, 0.22, 0.36), fog_sun: v(0.92, 0.41, 0.31),
        amb_up: v(0.18, 0.19, 0.37), amb_down: v(0.25, 0.185, 0.28), fog_density: 0.0001, shafts: 0.0011, stars: 0.05, exposure: 0.95 }),
    // Солнце село, розовое послесвечение
    (0.64, Atmosphere { sun_tan: -0.03, sun_color: v(0.0, 0.0, 0.0), zenith: v(0.055, 0.085, 0.25), mid: v(0.34, 0.19, 0.31), horizon: v(1.05, 0.42, 0.25),
        glow: v(0.80, 0.27, 0.10), cloud_lit: v(1.05, 0.38, 0.28), cloud_dark: v(0.27, 0.16, 0.26), fog: v(0.19, 0.15, 0.25), fog_sun: v(0.62, 0.29, 0.24),
        amb_up: v(0.115, 0.125, 0.25), amb_down: v(0.15, 0.115, 0.18), fog_density: 0.00011, shafts: 0.0, stars: 0.25, exposure: 1.15 }),
    // Вечер с фонариками (A3)
    (1.0, Atmosphere { sun_tan: -0.12, sun_color: v(0.0, 0.0, 0.0), zenith: v(0.012, 0.022, 0.068), mid: v(0.055, 0.075, 0.19), horizon: v(0.55, 0.24, 0.17),
        glow: v(0.50, 0.17, 0.06), cloud_lit: v(0.50, 0.20, 0.16), cloud_dark: v(0.07, 0.07, 0.14), fog: v(0.050, 0.062, 0.150), fog_sun: v(0.26, 0.13, 0.16),
        amb_up: v(0.030, 0.038, 0.085), amb_down: v(0.050, 0.045, 0.070), fog_density: 0.000085, shafts: 0.0, stars: 1.0, exposure: 1.6 }),
];

impl Atmosphere {
    pub fn at(tod: f32) -> Self {
        let t = tod.clamp(0.0, 1.0);
        let i = KEYS.windows(2).position(|w| t <= w[1].0).unwrap_or(KEYS.len() - 2);
        let ((t0, a), (t1, b)) = (KEYS[i], KEYS[i + 1]);
        let k = (t - t0) / (t1 - t0);
        let f = |a: f32, b: f32| a + (b - a) * k;
        // Солнце гаснет ровно к моменту касания горизонта, а не линейно до следующего ключа.
        let sun_tan = f(a.sun_tan, b.sun_tan);
        let sun_color = if b.sun_color == Vec3::ZERO && a.sun_color != Vec3::ZERO {
            a.sun_color * v(1.0, 0.86, 0.72).lerp(Vec3::ONE, (sun_tan / a.sun_tan).clamp(0.0, 1.0)) * smooth((sun_tan + 0.004) / 0.03)
        } else {
            a.sun_color.lerp(b.sun_color, k)
        };
        Self {
            sun_tan,
            sun_color,
            zenith: a.zenith.lerp(b.zenith, k),
            mid: a.mid.lerp(b.mid, k),
            horizon: a.horizon.lerp(b.horizon, k),
            glow: a.glow.lerp(b.glow, k),
            cloud_lit: a.cloud_lit.lerp(b.cloud_lit, k),
            cloud_dark: a.cloud_dark.lerp(b.cloud_dark, k),
            fog: a.fog.lerp(b.fog, k),
            fog_sun: a.fog_sun.lerp(b.fog_sun, k),
            amb_up: a.amb_up.lerp(b.amb_up, k),
            amb_down: a.amb_down.lerp(b.amb_down, k),
            fog_density: f(a.fog_density, b.fog_density),
            shafts: f(a.shafts, b.shafts),
            stars: f(a.stars, b.stars),
            exposure: f(a.exposure, b.exposure),
        }
    }
    pub fn sun_dir(&self) -> Vec3 {
        (sun_azimuth() + Vec3::Y * self.sun_tan).normalize()
    }
}

/// Плавное включение лампы, загорающейся при `on_at`.
pub fn lamp_level(tod: f32, on_at: f32) -> f32 {
    smooth((tod - on_at) / 0.02)
}
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sun_is_continuous_and_dark_after_sunset() {
        let mut prev = Atmosphere::at(0.0).sun_color;
        for i in 1..=1000 {
            let a = Atmosphere::at(i as f32 / 1000.0);
            assert!((a.sun_color - prev).length() < 0.6, "скачок света на {i}");
            prev = a.sun_color;
        }
        assert_eq!(Atmosphere::at(0.7).sun_color, Vec3::ZERO);
        assert_eq!(Atmosphere::at(0.0).sun_color, KEYS[0].1.sun_color);
    }
}
