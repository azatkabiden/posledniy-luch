//! Мелочи от системы: питание, память, приоритет потоков, счётчик выделений.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

#[cfg(target_os = "macos")]
#[path = "system/mac.rs"]
mod os;
#[cfg(target_os = "linux")]
#[path = "system/linux.rs"]
mod os;
#[cfg(windows)]
#[path = "system/windows.rs"]
mod os;
pub use os::*;

/// Счётчики процессора за всю жизнь процесса. Инструкции не зависят от частоты ядра, а время зависит:
/// на свободной машине ядро между короткими кадрами засыпает и считает то же самое медленнее.
/// Есть только на Mac, в остальных местах нули.
#[derive(Clone, Copy, Default)]
pub struct Work {
    pub instructions: f64,
    pub cycles: f64,
    /// Такты быстрых ядер.
    pub fast_cycles: f64,
}

/// Считает выделения памяти: в кадре их быть не должно, и замер это проверяет.
pub struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
pub fn allocations() -> u64 {
    ALLOCS.load(Relaxed)
}
/// Большие блоки на Mac берутся у системы напрямую (`system/mac.rs`), на остальных системах куча делает это сама.
#[cfg(target_os = "macos")]
use os::{big, map, unmap};
#[cfg(not(target_os = "macos"))]
fn big(_: &Layout) -> bool {
    false
}
#[cfg(not(target_os = "macos"))]
fn map(_: usize) -> *mut u8 {
    std::ptr::null_mut()
}
#[cfg(not(target_os = "macos"))]
fn unmap(_: *mut u8, _: usize) {}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        if big(&l) { map(l.size()) } else { unsafe { System.alloc(l) } }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if big(&l) {
            unmap(p, l.size());
        } else {
            unsafe { System.dealloc(p, l) }
        }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        if big(&l) { map(l.size()) } else { unsafe { System.alloc_zeroed(l) } }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let to = unsafe { Layout::from_size_align_unchecked(n, l.align()) };
        if !big(&l) && !big(&to) {
            ALLOCS.fetch_add(1, Relaxed);
            return unsafe { System.realloc(p, l, n) };
        }
        unsafe {
            let q = self.alloc(to);
            if !q.is_null() {
                std::ptr::copy_nonoverlapping(p, q, l.size().min(n));
                self.dealloc(p, l);
            }
            q
        }
    }
}
