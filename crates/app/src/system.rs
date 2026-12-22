//! Мелочи от macOS: питание, память, счётчик выделений.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    /// -2 от сети, -1 пока неизвестно, иначе секунды до разрядки.
    fn IOPSGetTimeRemainingEstimate() -> f64;
}
pub fn on_mains() -> bool {
    unsafe { IOPSGetTimeRemainingEstimate() == -2.0 }
}

/// Пик и текущая «память» процесса, как её показывает Мониторинг системы, МБ.
pub fn memory_mb() -> (f64, f64) {
    unsafe {
        let mut r: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut r).cast());
        (r.ri_lifetime_max_phys_footprint as f64 / 1048576.0, r.ri_phys_footprint as f64 / 1048576.0)
    }
}
/// Процессорное время всех потоков, секунды.
pub fn cpu_seconds() -> f64 {
    unsafe {
        let mut r: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut r);
        let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 * 1e-6;
        s(r.ru_utime) + s(r.ru_stime)
    }
}

/// Считает выделения памяти: в кадре их быть не должно, и замер это проверяет.
pub struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
pub fn allocations() -> u64 {
    ALLOCS.load(Relaxed)
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}
