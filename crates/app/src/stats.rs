//! Замеры времени кадра: кольцо фиксированного размера, в кадре память не выделяется.
use std::sync::{
    Arc,
    atomic::{AtomicU32, AtomicUsize, Ordering::*},
};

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

/// Общее с обработчиком завершения командного буфера: он приходит с чужого потока.
#[derive(Default)]
pub struct GpuClock {
    pub in_flight: AtomicUsize,
    /// Время последнего кадра, мс (биты f32).
    last: AtomicU32,
    pub done: AtomicUsize,
}
impl GpuClock {
    pub fn shared() -> Arc<Self> {
        Arc::default()
    }
    pub fn finished(&self, ms: f32) {
        self.last.store(ms.to_bits(), Relaxed);
        self.done.fetch_add(1, Release);
        self.in_flight.fetch_sub(1, Release);
    }
    pub fn last_ms(&self) -> f32 {
        f32::from_bits(self.last.load(Relaxed))
    }
}

pub fn row(name: &str, s: &Summary) -> String {
    format!("{name:<22}{:>8}{:>10.2}{:>10.2}{:>10.2}{:>10.2}", s.count, s.median, s.p95, s.p99, s.max)
}
pub const HEADER: &str = "мс                      кадров   медиана       p95       p99  максимум";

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
