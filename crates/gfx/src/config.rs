//! Quality settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// "Quiet"
    Quiet,
    /// "Balanced"
    Balanced,
    /// "Beautiful"
    Beautiful,
}

#[derive(Clone, Copy, Debug)]
pub struct RenderConfig {
    /// Render scale relative to the output (the largest, if the resolution is dynamic).
    pub scale: f32,
    /// Lower bound of the dynamic resolution.
    pub min_scale: f32,
    /// Target GPU time per frame, ms. 0 = constant resolution.
    pub target_ms: f32,
    /// Distance multiplier for detailed models.
    pub lod: f32,
    pub shadow_size: usize,
    /// Volumetric rays: grid size (0 = off).
    pub volume: [usize; 3],
    /// MetalFX instead of our own temporal upscaler. The picture is slightly sharper in motion, but on a base
    /// M5 with 3024x1964 output it costs 3.3 ms against 0.7 ms, so it is on only in "Beautiful".
    pub metalfx: bool,
    pub bloom: f32,
    pub grain: f32,
    /// Extra exposure multiplier (fades, flashes).
    pub exposure: f32,
    /// Blur towards the edges of the frame at speed, 0..1. 0 with "reduce motion".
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
