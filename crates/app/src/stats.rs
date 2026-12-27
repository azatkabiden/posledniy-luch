//! Frame time measurements: a ring of a fixed size, so no memory is allocated in a frame.
use core3d::lang::{Text, same, t};
use std::sync::{
    Arc,
    atomic::{AtomicU32, AtomicUsize, Ordering::*},
};
use std::time::Instant;

pub struct Series {
    values: Vec<f32>,
    cap: usize,
    next: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Summary {
    pub count: usize,
    pub median: f32,
    pub p95: f32,
    pub p99: f32,
    pub max: f32,
}
impl Series {
    pub fn new(cap: usize) -> Self {
        Self { values: Vec::with_capacity(cap), cap, next: 0 }
    }
    pub fn push(&mut self, v: f32) {
        if self.values.len() < self.cap {
            self.values.push(v);
        } else {
            self.values[self.next] = v;
        }
        self.next = (self.next + 1) % self.cap;
    }
    pub fn values(&self) -> &[f32] {
        &self.values
    }
    pub fn summary(&self) -> Summary {
        let mut v = self.values.clone();
        if v.is_empty() {
            return Summary::default();
        }
        v.sort_unstable_by(f32::total_cmp);
        let q = |p: f32| v[((v.len() - 1) as f32 * p).round() as usize];
        Summary { count: v.len(), median: q(0.5), p95: q(0.95), p99: q(0.99), max: v[v.len() - 1] }
    }
}

/// What the main thread spends a frame on.
#[derive(Clone, Copy)]
pub enum Part {
    /// Physics, pose, camera, autopilot.
    Sim,
    /// Level events: the chase, pines, lights.
    Quest,
    Audio,
    /// Layout and assembly of the interface shapes.
    Ui,
    /// Culling and encoding of the passes, without effects and the interface.
    Render,
    Fx,
    UiDraw,
    /// Waiting for a frame from the layer.
    Drawable,
    /// Creating, presenting and committing the command buffer.
    Commit,
    /// The autopilot. The normal game has none, so it does not count towards frame time.
    Auto,
    /// Input, window settings, events: everything that did not fall into the other parts.
    Rest,
}
pub const PARTS: usize = 11;
pub const PART_NAMES: [Text; PARTS] = [
    t("физика и камера", "physics and camera"), t("события уровня", "level events"), t("звук", "sound"), t("сборка интерфейса", "interface build"), t("рендер", "render"), t("эффекты", "effects"), t("вывод интерфейса", "interface draw"),
    t("ожидание кадра слоя", "waiting for layer"), t("отправка в GPU", "GPU submit"), t("(автопилот)", "(autopilot)"), t("остальное", "the rest"),
];
/// The rows of a check run in a window.
pub const TIMES: [Text; 3] = [MAIN, same("GPU"), t("между кадрами", "between frames")];
pub const MAIN: Text = t("CPU, главный поток", "CPU, main thread");
/// Milliseconds by parts over one frame.
#[derive(Clone, Copy, Default)]
pub struct Cost(pub [f32; PARTS]);
impl Cost {
    /// Runs it and books the time to a part.
    pub fn time<R>(&mut self, p: Part, f: impl FnOnce() -> R) -> R {
        let t = Instant::now();
        let r = f();
        self.add(p, t);
        r
    }
    /// The longest part, without the autopilot.
    pub fn heaviest(&self) -> (&'static str, f32) {
        let auto = Part::Auto as usize;
        let i = (0..PARTS).filter(|&i| i != auto).max_by(|&a, &b| self.0[a].total_cmp(&self.0[b])).unwrap_or(0);
        (PART_NAMES[i].get(), self.0[i])
    }
    pub fn add(&mut self, p: Part, since: Instant) {
        self.0[p as usize] += since.elapsed().as_secs_f32() * 1e3;
    }
}
/// Rows by parts: the same for the benchmark without a window and for a check run.
pub struct Costs([Series; PARTS]);
impl Costs {
    pub fn new(cap: usize) -> Self {
        Self(std::array::from_fn(|_| Series::new(cap)))
    }
    /// `total` is all the time of the frame on the main thread, ms. Returns the same without the autopilot.
    pub fn push(&mut self, c: &Cost, total: f32) -> f32 {
        let mut c = *c;
        c.0[Part::Rest as usize] = (total - c.0.iter().sum::<f32>()).max(0.0);
        self.0.iter_mut().zip(c.0).for_each(|(s, v)| s.push(v));
        total - c.0[Part::Auto as usize]
    }
    pub fn print(&self) {
        for (n, s) in PART_NAMES.iter().zip(&self.0) {
            let m = s.summary();
            if m.max > 0.0 {
                println!("{}", row3(&format!("  {n}"), &m));
            }
        }
    }
}

/// Shared with the completion handler of the command buffer: it comes from another thread.
#[derive(Default)]
pub struct GpuClock {
    pub in_flight: AtomicUsize,
    /// Time of the last frame, ms (f32 bits).
    last: AtomicU32,
    /// All the time the GPU has worked, µs.
    total: AtomicUsize,
    pub done: AtomicUsize,
}
impl GpuClock {
    pub fn shared() -> Arc<Self> {
        Arc::default()
    }
    pub fn finished(&self, ms: f32) {
        self.last.store(ms.to_bits(), Relaxed);
        self.total.fetch_add((ms * 1e3) as usize, Relaxed);
        self.done.fetch_add(1, Release);
        self.in_flight.fetch_sub(1, Release);
    }
    pub fn total_ms(&self) -> f64 {
        self.total.load(Relaxed) as f64 * 1e-3
    }
    pub fn last_ms(&self) -> f32 {
        f32::from_bits(self.last.load(Relaxed))
    }
}

pub fn row(name: &str, s: &Summary) -> String {
    format!("{name:<22}{:>8}{:>10.2}{:>10.2}{:>10.2}{:>10.2}", s.count, s.median, s.p95, s.p99, s.max)
}
/// The same with thousandths: some parts of a frame are shorter than a hundredth of a millisecond.
pub fn row3(name: &str, s: &Summary) -> String {
    format!("{name:<22}{:>8}{:>10.3}{:>10.3}{:>10.3}{:>10.3}", s.count, s.median, s.p95, s.p99, s.max)
}
pub const HEADER: Text = t(
    "мс                      кадров   медиана       p95       p99  максимум",
    "ms                      frames    median       p95       p99       max",
);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentiles_and_wraparound() {
        let mut s = Series::new(100);
        (1..=250).for_each(|i| s.push(i as f32));
        let m = s.summary();
        assert_eq!((m.count, m.max), (100, 250.0));
        assert!((m.median - 200.5).abs() <= 1.0 && (m.p95 - 245.0).abs() <= 1.0, "{m:?}");
        assert_eq!(Series::new(4).summary(), Summary::default());
    }
}
