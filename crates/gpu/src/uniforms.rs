//! Данные кадра, общие для всех шейдеров. Раскладка повторяет `struct Frame` в common.metal.
use bytemuck::{Pod, Zeroable};
use core3d::{
    atmosphere::{Atmosphere, lamp_level},
    frame::FrameState,
    rig::Bone,
    scene::Lamp,
};
use glam::{Mat4, Vec2, Vec3, Vec4};

pub const NEAR_LAMPS: usize = 12;
pub const CASCADES: usize = 3;

/// Индексы буферов, занятые во всех конвейерах сцены (gfx, fx).
pub mod slots {
    /// Вершины.
    pub const VERTICES: usize = 0;
    /// `Frame` (вершинный, фрагментный, вычислительный этапы).
    pub const FRAME: usize = 1;
    /// Свободны для конкретного прохода: 2..=9.
    pub const FIRST_FREE: usize = 2;
}
/// Цветовые вложения основного прохода.
pub mod targets {
    use crate::mtl::MTLPixelFormat;
    /// Линейный HDR до экспозиции.
    pub const COLOR: MTLPixelFormat = MTLPixelFormat::RG11B10Float;
    /// Вектор движения в пикселях рендера (prev - cur), для MetalFX.
    pub const MOTION: MTLPixelFormat = MTLPixelFormat::RG16Float;
    /// Линейная глубина вдоль взгляда, м (memoryless; прозрачное читает её через [[color(2)]]).
    pub const LINEAR_DEPTH: MTLPixelFormat = MTLPixelFormat::R32Float;
    /// Обратная глубина: 1 у ближней плоскости, 0 в бесконечности; сравнение Greater.
    pub const DEPTH: MTLPixelFormat = MTLPixelFormat::Depth32Float;
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct GpuLamp {
    /// xyz позиция, w сила (уже с учётом включения).
    pub pos: Vec4,
    /// rgb цвет.
    pub color: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Frame {
    /// С субпиксельным сдвигом.
    pub view_proj: Mat4,
    pub view_proj_nj: Mat4,
    pub prev_view_proj_nj: Mat4,
    pub inv_view_proj_nj: Mat4,
    /// xyz глаз, w время (с).
    pub eye: Vec4,
    /// xyz ось, w = tan(fov/2) * aspect
    pub right: Vec4,
    /// xyz ось, w = tan(fov/2)
    pub up: Vec4,
    /// xyz взгляд, w ближняя плоскость
    pub fwd: Vec4,
    /// Размер рендера и обратный.
    pub viewport: Vec4,
    /// xy сдвиг в пикселях, z номер кадра, w dt
    pub jitter: Vec4,
    /// xyz, w tan угла места
    pub sun_dir: Vec4,
    /// rgb, w плотность тумана для лучей
    pub sun_color: Vec4,
    pub zenith: Vec4,
    pub mid: Vec4,
    pub horizon: Vec4,
    pub glow: Vec4,
    pub cloud_lit: Vec4,
    pub cloud_dark: Vec4,
    /// rgb, w плотность
    pub fog: Vec4,
    pub fog_sun: Vec4,
    pub amb_up: Vec4,
    pub amb_down: Vec4,
    /// x tod, y звёзды, z экспозиция, w общий уровень включения ламп
    pub misc: Vec4,
    /// xyz ветер, w число ламп в near_lamps
    pub wind: Vec4,
    /// xyz центр райдера, w радиус
    pub rider: Vec4,
    /// Каскады тени солнца: мир -> [0,1]² и глубина.
    pub shadow: [Mat4; CASCADES],
    /// Дальние границы каскадов по линейной глубине.
    pub splits: Vec4,
    /// Ближайшие к камере лампы (первая всегда фонарик на рюкзаке).
    pub near_lamps: [GpuLamp; NEAR_LAMPS],
    /// x добавка к плотности дымки, y сила метели, z порыв, w полярное сияние.
    pub air: Vec4,
    /// Луч фонаря ночью: откуда и сила (0 = не горит); куда и косинус края.
    pub beam: [Vec4; 2],
}

/// Обратная бесконечная перспектива (правая система, Metal: z 0..1).
pub fn projection(fov_y: f32, aspect: f32, near: f32) -> Mat4 {
    let f = 1.0 / (fov_y * 0.5).tan();
    Mat4::from_cols(Vec4::new(f / aspect, 0.0, 0.0, 0.0), Vec4::new(0.0, f, 0.0, 0.0), Vec4::new(0.0, 0.0, 0.0, -1.0), Vec4::new(0.0, 0.0, near, 0.0))
}

pub const LANTERN_COLOR: Vec3 = Vec3::new(1.0, 0.55, 0.20);

impl Frame {
    /// Заполнить всё, кроме каскадов теней (их ставит gfx).
    /// `jitter` в пикселях рендера, `prev` это `view_proj_nj` прошлого кадра.
    pub fn new(s: &FrameState, size: Vec2, jitter: Vec2, index: u32, prev: Option<Mat4>, lamps: &[Lamp]) -> Self {
        Self::lit(s, &Atmosphere::at(s.tod), size, jitter, index, prev, lamps)
    }
    /// То же с готовым небом: погода меняет его, не трогая остального.
    pub fn lit(s: &FrameState, a: &Atmosphere, size: Vec2, jitter: Vec2, index: u32, prev: Option<Mat4>, lamps: &[Lamp]) -> Self {
        let c = &s.camera;
        let aspect = size.x / size.y;
        let view = c.view();
        let vp = projection(c.fov_y, aspect, core3d::frame::Camera::NEAR) * view;
        let shift = Mat4::from_translation(Vec3::new(2.0 * jitter.x / size.x, -2.0 * jitter.y / size.y, 0.0));
        let right = c.dir.cross(c.up).normalize();
        let up = right.cross(c.dir);
        let t = (c.fov_y * 0.5).tan();
        let sun = a.sun_dir();

        let lantern = s.pose.pos(Bone::Lantern) - Vec3::Y * 0.07;
        let dark = core3d::atmosphere::smooth((s.tod - 0.15) / 0.6);
        let mut near_lamps = [GpuLamp { pos: Vec4::ZERO, color: Vec4::ZERO }; NEAR_LAMPS];
        near_lamps[0] = GpuLamp { pos: lantern.extend(0.35 + 2.85 * dark), color: LANTERN_COLOR.extend(0.0) };
        // Ближайшие лампы вставками в массив на стеке: в кадре не должно быть выделений памяти.
        let mut dist = [f32::MAX; NEAR_LAMPS];
        let mut n = 1;
        for l in lamps.iter().filter(|l| s.tod > l.on_at) {
            let d = l.pos.distance_squared(c.eye + c.dir * 6.0);
            if d >= 90.0 * 90.0 || d >= dist[NEAR_LAMPS - 1] {
                continue;
            }
            let at = 1 + dist[1..n].partition_point(|x| *x <= d);
            n = (n + 1).min(NEAR_LAMPS);
            dist[at..n].rotate_right(1);
            near_lamps[at..n].rotate_right(1);
            dist[at] = d;
            near_lamps[at] = GpuLamp { pos: l.pos.extend(l.intensity * lamp_level(s.tod, l.on_at)), color: l.color.extend(0.0) };
        }
        let lamp_on = core3d::atmosphere::smooth((s.tod - 0.6) / 0.2);
        Self {
            view_proj: shift * vp,
            view_proj_nj: vp,
            prev_view_proj_nj: prev.unwrap_or(vp),
            inv_view_proj_nj: vp.inverse(),
            eye: c.eye.extend(s.time),
            right: right.extend(t * aspect),
            up: up.extend(t),
            fwd: c.dir.extend(core3d::frame::Camera::NEAR),
            viewport: Vec4::new(size.x, size.y, 1.0 / size.x, 1.0 / size.y),
            jitter: Vec4::new(jitter.x, jitter.y, index as f32, s.dt),
            sun_dir: sun.extend(a.sun_tan),
            sun_color: a.sun_color.extend(a.shafts),
            zenith: a.zenith.extend(0.0),
            mid: a.mid.extend(0.0),
            horizon: a.horizon.extend(0.0),
            glow: a.glow.extend(0.0),
            cloud_lit: a.cloud_lit.extend(0.0),
            cloud_dark: a.cloud_dark.extend(0.0),
            fog: a.fog.extend(a.fog_density),
            fog_sun: a.fog_sun.extend(0.0),
            amb_up: a.amb_up.extend(0.0),
            amb_down: a.amb_down.extend(0.0),
            misc: Vec4::new(s.tod, a.stars, a.exposure, lamp_on),
            wind: s.wind.extend(n as f32),
            rider: (s.pose.pos(Bone::Pelvis)).extend(1.3),
            shadow: [Mat4::IDENTITY; CASCADES],
            splits: Vec4::ZERO,
            near_lamps,
            air: Vec4::ZERO,
            beam: [Vec4::ZERO; 2],
        }
    }
}
