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

/// Счётчики процессора за всю жизнь процесса. Инструкции не зависят от частоты ядра, а время зависит:
/// на свободной машине ядро между короткими кадрами засыпает и считает то же самое медленнее.
#[derive(Clone, Copy, Default)]
pub struct Work {
    pub instructions: f64,
    pub cycles: f64,
    /// Такты быстрых ядер.
    pub fast_cycles: f64,
}
/// `rusage_info_v6` из <sys/resource.h>: в libc есть только четвёртая версия.
#[repr(C)]
struct RusageV6 {
    uuid: [u8; 16],
    v: [u64; 56],
}
pub fn work() -> Work {
    let mut r = RusageV6 { uuid: [0; 16], v: [0; 56] };
    unsafe { libc::proc_pid_rusage(libc::getpid(), 6, (&raw mut r).cast()) };
    let at = |i: usize| r.v[i] as f64;
    Work { instructions: at(29), cycles: at(30), fast_cycles: at(39) }
}
/// Приоритет главного потока приложения с окном: без него замер из терминала шёл бы на медленных ядрах.
pub fn interactive() {
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) };
}

/// Работа впрок: система отдаёт такому потоку медленные ядра и только свободное время.
pub fn background() {
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0) };
}

/// Считает выделения памяти: в кадре их быть не должно, и замер это проверяет.
pub struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
pub fn allocations() -> u64 {
    ALLOCS.load(Relaxed)
}
/// Блоки от этого размера берутся у системы напрямую. Куча macOS после освобождения держит их в кеше,
/// и буферы загрузки (больше 100 МБ) до конца игры числились бы за процессом.
const BIG: usize = 1 << 20;

/// Страницы mmap выровнены по 16 КБ: большего выравнивания в игре никто не просит, а если попросит, отдаст куча.
fn big(l: &Layout) -> bool {
    l.size() >= BIG && l.align() <= 16384
}

fn map(size: usize) -> *mut u8 {
    // SAFETY: новая анонимная область, чужой памяти вызов не касается.
    let p = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0) };
    if p == libc::MAP_FAILED { std::ptr::null_mut() } else { p.cast() }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        if big(&l) { map(l.size()) } else { unsafe { System.alloc(l) } }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if big(&l) {
            unsafe { libc::munmap(p.cast(), l.size()) };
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
