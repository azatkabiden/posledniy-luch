//! A thin GPU layer: device, shader building, buffers, textures, reading a frame back.
//!
//! On a Mac with Apple Silicon these are direct Metal calls (`native`). On Windows, Linux and Intel Macs
//! `portable` runs the very same calls on top of wgpu, so `gfx`, `fx` and `ui` are written once.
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

/// How many frames may be in flight. Dynamic buffers keep this many copies.
pub const FRAMES_IN_FLIGHT: usize = 3;

/// How many pipelines have been built over the life of the process. The number must not grow after loading:
/// building one on the move is a stutter.
pub fn pipelines_built() -> u64 {
    BUILT.load(std::sync::atomic::Ordering::Relaxed)
}
static BUILT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn built() {
    BUILT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The common header of all shaders: structures, noise, sky, haze, tone mapping.
pub const COMMON_METAL: &str = include_str!("../shaders/common.metal");

/// A buffer with a copy for each frame in flight.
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

/// Effects that the renderer calls within a frame. Implemented by `fx`, called by `gfx`.
pub trait SceneEffects {
    /// Everything alive in the level. Called before `compute` every frame.
    fn actors(&mut self, _: &core3d::actors::Actors) {}
    /// Torch fires: place and flame size. Called before `compute` every frame.
    fn torches(&mut self, _: &[core3d::glam::Vec4]) {}
    /// Level textures: snow height (R32) and the tangent of the sun horizon (R16F). Called before `compute`
    /// every frame.
    fn ground(&mut self, _height: &Texture, _horizon: &Texture) {}
    /// Before the main pass: particle simulation, trail update. Creates its own encoders.
    fn compute(&mut self, cb: &CommandBuffer, state: &core3d::frame::FrameState, frame: &Frame, frame_buffer: &Buffer);
    /// Inside the main pass, after all opaque geometry and the sky. Attachments: `targets::*`; depth is
    /// read-only, motion is written as zero where it does not matter.
    fn draw(&mut self, enc: &RenderEncoder, frame_buffer: &Buffer);
    /// Maps of the board trail: near and far.
    fn trail(&self) -> [&Texture; 2];
}

/// Size in metres covered by trail map `i` (toroidal: uv = fract(p.xz / size)). Format RGBA8Unorm: r depth of
/// the track (255 = 0.35 m), g berm along the edges (255 = 0.20 m), b looseness/clumps, a freshness (0 = no
/// trail). Farther than half the size from the rider the data is invalid.
pub const TRAIL_EXTENT: [f32; 2] = [40.96, 327.68];
pub const TRAIL_SIZE: [usize; 2] = [1024, 2048];
