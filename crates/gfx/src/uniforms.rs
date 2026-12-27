//! Данные рендера, общие для его шейдеров. Раскладка повторяет `struct Scene` в scene.metal.
use bytemuck::{Pod, Zeroable};
use core3d::atmosphere::Atmosphere;
use glam::{Mat4, Vec2, Vec3, Vec4};

/// Под сколькими ближайшими перилами темнеет снег.
pub const SHADED_RAILS: usize = 3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Scene {
    pub sh: [Vec4; 9],
    pub near_grid: Vec4,
    pub near_size: Vec4,
    pub far_grid: Vec4,
    pub far_size: Vec4,
    pub sunh_grid: Vec4,
    pub sunh_size: Vec4,
    pub tree_grid: Vec4,
    pub tree_size: Vec4,
    pub lamp_grid: Vec4,
    pub lamp_size: Vec4,
    pub fsun_grid: Vec4,
    pub fsun_size: Vec4,
    pub lamp_color: Vec4,
    pub alpen: Vec4,
    pub valley: Vec4,
    pub focus: Vec4,
    pub lod: Vec4,
    pub shadow_p: [Vec4; 3],
    pub volume: Vec4,
    pub groom: Vec4,
    pub vol_size: Vec4,
    pub extra: Vec4,
    pub near_half: Vec4,
    pub far_half: Vec4,
    pub far_range: Vec4,
    /// Море облаков: высота верха, сила, размах волн, толщина края.
    pub clouds: Vec4,
    /// Медведь: место на снегу, w = есть ли он.
    pub bear: Vec4,
    /// Лавина: фронт и полуширина; направление и высота; сила.
    pub slide: [Vec4; 3],
    /// Ближайшие перила для затенения снега под ними: концы в плане; прогиб дуги вбок, полуширина, сила.
    pub rails: [Vec4; 2 * SHADED_RAILS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PostU {
    pub exposure: f32,
    pub bloom: f32,
    pub vignette: f32,
    pub grain: f32,
    pub size: Vec2,
    pub uv_scale: Vec2,
    /// Цвет лучей сквозь деревья, уже с силой; w номер кадра.
    pub rays: Vec4,
    /// Размытие скорости: xy точка схода, z сила, w отношение сторон.
    pub blur: Vec4,
    /// Райдер на экране: xy середина, zw обратные полуоси. Он всегда резкий.
    pub hero: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct TaaU {
    pub in_size: Vec2,
    pub out_size: Vec2,
    pub jitter: Vec2,
    pub uv_scale: Vec2,
    pub reset: f32,
    pub frame: f32,
    pub pad: [f32; 2],
    pub back: Mat4,
}

fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `sky_base` из common.metal вместе со средним вкладом облаков.
fn sky(a: &Atmosphere, tod: f32, rd: Vec3) -> Vec3 {
    let e = rd.y.max(0.0);
    let sun = a.sun_dir();
    let sh = Vec3::new(sun.x, sun.y.max(0.0), sun.z).normalize();
    let s = rd.dot(sh).max(0.0);
    let dusk = sstep(0.45, 0.9, tod);
    let l = |x: f32, y: f32, t: f32| x + (y - x) * t;
    let az = l(0.35 + 0.65 * s * s, s.powf(2.5), dusk);
    let anti = a.mid.lerp(a.mid * Vec3::new(1.6, 1.25, 1.1), dusk);
    let mut c = anti.lerp(a.horizon, az).lerp(a.mid, sstep(0.0, l(0.17, 0.20, dusk), e));
    c = c.lerp(a.zenith, sstep(0.06, 0.62, e));
    c += a.glow * s.powf(l(14.0, 10.0, dusk)) * l(0.45, (-e * 9.0).exp(), dusk);
    c.lerp(a.cloud_dark.lerp(a.cloud_lit, s * s * s), 0.22 * sstep(0.015, 0.12, e))
}

/// Свет неба и снега снизу в сферических гармониках (полосы 0..2), уже свёрнутый с косинусом и делённый на пи.
/// Умножать прямо на альбедо. Нижняя полусфера это снег, освещённый солнцем и небом.
pub fn sky_sh(a: &Atmosphere, tod: f32) -> [Vec4; 9] {
    const N: usize = 96;
    let sun = a.sun_dir();
    let ground_n = Vec3::new(0.0, 0.97, 0.243);
    let amb = a.amb_down.lerp(a.amb_up, 0.9);
    let lit = a.sun_color * (ground_n.dot(sun).max(0.0) * 0.45 / std::f32::consts::PI);
    let ground = (amb * 0.80 + lit) * Vec3::new(0.9, 0.925, 0.96) * 0.75;
    let mut r = [Vec3::ZERO; 9];
    for i in 0..N {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / N as f32;
        let (s, p) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963_2);
        let d = Vec3::new(s * p.cos(), y, s * p.sin());
        let c = if y > -0.02 { sky(a, tod, d) } else { ground };
        for (k, b) in basis(d).into_iter().enumerate() {
            r[k] += c * b;
        }
    }
    // Нормировка базиса, 4*pi/N и косинусная свёртка / pi: 1, 2/3, 1/4.
    let w = 4.0 * std::f32::consts::PI / N as f32;
    const K: [f32; 9] = [0.079_577_5, 0.238_732_4, 0.238_732_4, 0.238_732_4, 1.193_662, 1.193_662, 0.099_471_8, 1.193_662, 0.298_415_5];
    std::array::from_fn(|k| {
        let band = if k == 0 { 1.0 } else if k < 4 { 2.0 / 3.0 } else { 0.25 };
        (r[k] * (K[k] * w * band)).extend(0.0)
    })
}
fn basis(n: Vec3) -> [f32; 9] {
    [1.0, n.y, n.z, n.x, n.x * n.y, n.y * n.z, 3.0 * n.z * n.z - 1.0, n.x * n.z, n.x * n.x - n.y * n.y]
}

/// Дальний свет с одной стороны (луна, сияние) в тех же гармониках: теней нет, зато и видеокарте он ничего не стоит.
/// `c`: сколько света отдаёт белая поверхность, повёрнутая прямо к нему.
pub fn add_light(sh: &mut [Vec4; 9], d: Vec3, c: Vec3) {
    const K: [f32; 9] = [0.25, 0.5, 0.5, 0.5, 0.9375, 0.9375, 0.078_125, 0.9375, 0.234_375];
    for ((s, b), k) in sh.iter_mut().zip(basis(d)).zip(K) {
        *s += (c * (b * k)).extend(0.0);
    }
}

/// Послесвечение на вершинах: тёплый свет, который гаснет заметно позже, чем в долине.
pub fn alpenglow(tod: f32) -> Vec3 {
    let k = sstep(0.42, 0.60, tod) * (1.0 - sstep(0.70, 0.90, tod));
    Vec3::new(1.35, 0.46, 0.30) * k * 0.55
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sh_of_constant_sky_is_constant() {
        // Для постоянного окружения облучённость/pi равна самому окружению.
        let w = 4.0 * std::f32::consts::PI * 0.079_577_5;
        assert!((w - 1.0).abs() < 1e-3);
        let sh = sky_sh(&Atmosphere::at(0.0), 0.0);
        let up: f32 = basis(Vec3::Y).iter().zip(&sh).map(|(b, c)| b * c.z).sum();
        assert!(up > 0.2 && up < 1.2, "синий свет сверху {up}");
    }
    #[test]
    fn far_light_is_a_cosine() {
        let d = Vec3::new(-0.4, 0.5, 0.7).normalize();
        let mut sh = [Vec4::ZERO; 9];
        add_light(&mut sh, d, Vec3::ONE);
        let at = |n: Vec3| basis(n).iter().zip(&sh).map(|(b, c)| b * c.x).sum::<f32>();
        assert!((at(d) - 1.0).abs() < 0.08 && at(-d).abs() < 0.08, "{} {}", at(d), at(-d));
    }
}

/// Поток воздуха вокруг райдера для трепета одежды (Cloth в mesh.metal).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ClothU {
    /// Куда дует относительно райдера, w сила 0..1.
    pub flow: Vec4,
    /// Таз, w фаза волны в периодах основной частоты.
    pub root: Vec4,
}
impl ClothU {
    /// Фаза копится по кадрам: частота зависит от скорости, и умножение на время давало бы скачки при каждом её изменении.
    pub fn next(prev: Option<&Self>, air: Vec3, pelvis: Vec3, dt: f32) -> Self {
        let v = air.length();
        let force = ((v - 0.8) / 14.2).clamp(0.0, 1.0).powf(1.3);
        let phase = prev.map_or(0.0, |p| p.root.w) + dt.clamp(0.0, 0.1) * (1.6 + 2.6 * (v / 15.0).min(1.2));
        // На месте направление ветра ничего не значит, а делить на ноль нельзя.
        let dir = if v > 0.05 { air / v } else { Vec3::Z };
        Self { flow: dir.extend(force), root: pelvis.extend(phase % 8.0) }
    }
}
