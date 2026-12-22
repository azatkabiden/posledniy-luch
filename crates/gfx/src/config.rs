//! Настройки качества.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// «Тихо»
    Quiet,
    /// «Баланс»
    Balanced,
    /// «Красиво»
    Beautiful,
}

#[derive(Clone, Copy, Debug)]
pub struct RenderConfig {
    /// Масштаб рендера относительно вывода (наибольший, если разрешение динамическое).
    pub scale: f32,
    /// Нижняя граница динамического разрешения.
    pub min_scale: f32,
    /// Целевое время GPU на кадр, мс. 0 = разрешение постоянное.
    pub target_ms: f32,
    /// Множитель дальности подробных моделей.
    pub lod: f32,
    pub shadow_size: usize,
    /// Объёмные лучи: размер сетки (0 = выключены).
    pub volume: [usize; 3],
    /// MetalFX вместо собственного временного апскейла. Картинка чуть резче на ходу, но на базовом M5
    /// при выводе 3024x1964 он стоит 3.3 мс против 0.7 мс, поэтому включён только в «Красиво».
    pub metalfx: bool,
    pub bloom: f32,
    pub grain: f32,
    /// Дополнительный множитель экспозиции (затемнение, вспышки).
    pub exposure: f32,
    /// Размытие к краям кадра на скорости, 0..1. При «уменьшить движение» 0.
    pub speed_blur: f32,
}
impl RenderConfig {
    pub fn preset(q: Quality) -> Self {
        let base = Self { scale: 0.59, min_scale: 0.42, target_ms: 0.0, lod: 1.0, shadow_size: 2048, volume: [144, 92, 48], metalfx: false, bloom: 0.15, grain: 0.012, exposure: 1.0, speed_blur: 1.0 };
        match q {
            Quality::Quiet => Self { scale: 0.5, min_scale: 0.36, lod: 0.7, shadow_size: 1024, volume: [112, 72, 40], ..base },
            Quality::Balanced => base,
            Quality::Beautiful => Self { scale: 0.70, min_scale: 0.5, lod: 1.35, shadow_size: 3072, volume: [208, 136, 72], metalfx: true, ..base },
        }
    }
}
impl Default for RenderConfig {
    fn default() -> Self {
        Self::preset(Quality::Balanced)
    }
}
