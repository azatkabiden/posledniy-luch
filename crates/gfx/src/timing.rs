//! Статистика кадра. На Metal время меряется по проходам, на остальных движках только весь кадр.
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
pub const PASS_NAMES: [&str; PASSES] = ["тени: каскад 0", "тени: каскад 1", "тени: каскад 2", "объём", "основной", "апскейл", "блум", "вывод"];
/// Статистика последнего завершённого кадра.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    /// Полное время GPU по командному буферу, мс.
    pub gpu_ms: f32,
    /// Время по проходам, мс (0 = проход не выполнялся). Порядок `PASS_NAMES`.
    pub passes: [f32; PASSES],
    /// Вершинная часть основного прохода, мс (идёт параллельно с фрагментами соседних проходов).
    pub main_vertex_ms: f32,
    pub triangles: usize,
    pub draws: usize,
    /// Размер рендера до апскейла.
    pub render_size: (usize, usize),
    /// Подготовка кадра на процессоре, мс.
    pub cpu_ms: f32,
    /// Сколько кадров уже измерено.
    pub frames: u64,
}
