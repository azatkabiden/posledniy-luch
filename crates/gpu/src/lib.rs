//! Тонкий слой видеокарты: устройство, сборка шейдеров, буферы, текстуры, чтение кадра обратно.
//!
//! На Mac с Apple Silicon это прямые вызовы Metal (`native`). На Windows, Linux и Mac с Intel те же самые
//! вызовы исполняет `portable` поверх wgpu, поэтому `gfx`, `fx` и `ui` написаны один раз.
#![cfg_attr(not(metal), allow(unused_unsafe))]
#[cfg(metal)]
mod mips;
#[cfg(metal)]
mod native;
#[cfg(not(metal))]
mod portable;
pub mod uniforms;
pub mod viewer;

#[cfg(metal)]
pub use native::*;
#[cfg(not(metal))]
pub use portable::*;
pub use uniforms::*;

/// Сколько кадров может быть в полёте. Динамические буферы держат столько копий.
pub const FRAMES_IN_FLIGHT: usize = 3;

/// Сколько конвейеров собрано за жизнь процесса. После загрузки число расти не должно: сборка на ходу это рывок.
pub fn pipelines_built() -> u64 {
    BUILT.load(std::sync::atomic::Ordering::Relaxed)
}
static BUILT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn built() {
    BUILT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Общий заголовок всех шейдеров: структуры, шум, небо, дымка, тонмаппинг.
pub const COMMON_METAL: &str = include_str!("../shaders/common.metal");

/// Буфер с копией на каждый кадр в полёте.
pub struct Ring {
    pub buffers: [Buffer; FRAMES_IN_FLIGHT],
}
impl Ring {
    pub fn new(gpu: &Gpu, bytes: usize) -> Self {
        Self { buffers: std::array::from_fn(|_| gpu.empty_buffer(bytes)) }
    }
    pub fn write<T: bytemuck::NoUninit>(&self, frame: usize, data: &[T]) -> &Buffer {
        let b = &self.buffers[frame % FRAMES_IN_FLIGHT];
        write(b, 0, data);
        b
    }
}

/// Эффекты, которые рендер вызывает внутри кадра. Реализует `fx`, вызывает `gfx`.
pub trait SceneEffects {
    /// Всё живое в уровне. Вызывается перед `compute` каждый кадр.
    fn actors(&mut self, _: &core3d::actors::Actors) {}
    /// Огни факелов: место и размер пламени. Вызывается перед `compute` каждый кадр.
    fn torches(&mut self, _: &[core3d::glam::Vec4]) {}
    /// Текстуры уровня: высота снега (R32) и тангенс горизонта солнца (R16F). Вызывается перед `compute` каждый кадр.
    fn ground(&mut self, _height: &Texture, _horizon: &Texture) {}
    /// До основного прохода: симуляция частиц, обновление следа. Энкодеры создаёт сам.
    fn compute(&mut self, cb: &CommandBuffer, state: &core3d::frame::FrameState, frame: &Frame, frame_buffer: &Buffer);
    /// Внутри основного прохода, после всей непрозрачной геометрии и неба.
    /// Вложения: `targets::*`; глубина только на чтение, движение пишется нулевым, если не важно.
    fn draw(&mut self, enc: &RenderEncoder, frame_buffer: &Buffer);
    /// Карты следа доски: ближняя и дальняя.
    fn trail(&self) -> [&Texture; 2];
}

/// Размер в метрах, который накрывает карта следа `i` (тороидальная: uv = fract(p.xz / размер)).
/// Формат RGBA8Unorm: r глубина колеи (255 = 0.35 м), g валик по краям (255 = 0.20 м),
/// b рыхлость/комки, a свежесть (0 = следа нет). Дальше половины размера от райдера данные недействительны.
pub const TRAIL_EXTENT: [f32; 2] = [40.96, 327.68];
pub const TRAIL_SIZE: [usize; 2] = [1024, 2048];
