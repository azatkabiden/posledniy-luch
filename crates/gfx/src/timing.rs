//! Frame statistics. Metal measures time per pass, the other backends only the whole frame.
use core3d::lang::{Text, t};

#[cfg(metal)]
#[path = "marks.rs"]
mod imp;
#[cfg(not(metal))]
mod imp {
    use super::*;
    use gpu::{mtl::*, *};
    use std::sync::{Arc, Mutex};

    pub struct Timing {
        trace: bool,
        pub shared: Arc<Mutex<Stats>>,
    }
    impl Timing {
        pub fn new(_: &Gpu) -> Self {
            Self { trace: std::env::var_os("GFX_TRACE").is_some(), shared: Default::default() }
        }
        pub fn render(&self, _: &MTLRenderPassDescriptor, _: usize, _: Pass) {}
        pub fn compute(&self, _: &MTLComputePassDescriptor, _: usize, _: Pass) {}
        pub fn finish(&self, cb: &CommandBuffer, frame: usize, _: [bool; PASSES], info: Stats, z: f32) {
            let (trace, shared) = (self.trace, self.shared.clone());
            on_done(cb, move |gpu_ms| {
                if trace {
                    eprintln!("T {frame} z {z:.0} gpu {gpu_ms:.2} cpu {:.2} tri {} draws {}", info.cpu_ms, info.triangles, info.draws);
                }
                if let Ok(mut g) = shared.lock() {
                    *g = Stats { gpu_ms, frames: g.frames + 1, ..info };
                }
            });
        }
    }
}
pub use imp::Timing;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Pass {
    Shadow0,
    Shadow1,
    Shadow2,
    Volume,
    Main,
    Taa,
    Bloom,
    Output,
}
pub const PASSES: usize = 8;
pub const PASS_NAMES: [Text; PASSES] = [
    t("тени: каскад 0", "shadows: cascade 0"), t("тени: каскад 1", "shadows: cascade 1"), t("тени: каскад 2", "shadows: cascade 2"), t("объём", "volumetrics"), t("основной", "main"), t("апскейл", "upscale"), t("блум", "bloom"),
    t("вывод", "output"),
];
/// Statistics of the last completed frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    /// Total GPU time of the command buffer, ms.
    pub gpu_ms: f32,
    /// Time per pass, ms (0 = the pass did not run). Order as in `PASS_NAMES`.
    pub passes: [f32; PASSES],
    /// Vertex part of the main pass, ms (runs in parallel with the fragments of neighbouring passes).
    pub main_vertex_ms: f32,
    pub triangles: usize,
    pub draws: usize,
    /// Render size before upscaling.
    pub render_size: (usize, usize),
    /// Frame preparation on the CPU, ms.
    pub cpu_ms: f32,
    /// How many frames have been measured so far.
    pub frames: u64,
}
