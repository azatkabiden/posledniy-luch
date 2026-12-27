//! macOS.
use super::Work;
use std::alloc::Layout;
use std::ffi::{CStr, c_char, c_void};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    /// -2 от сети, -1 пока неизвестно, иначе секунды до разрядки.
    fn IOPSGetTimeRemainingEstimate() -> f64;
}
pub fn on_mains() -> bool {
    unsafe { IOPSGetTimeRemainingEstimate() == -2.0 }
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFLocaleCopyPreferredLanguages() -> *const c_void;
    fn CFArrayGetCount(array: *const c_void) -> isize;
    fn CFArrayGetValueAtIndex(array: *const c_void, i: isize) -> *const c_void;
    fn CFStringGetCString(s: *const c_void, to: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFRelease(o: *const c_void);
}
/// Языки человека по порядку.
pub fn languages() -> Vec<String> {
    const UTF8: u32 = 0x0800_0100;
    let mut out = vec![];
    // SAFETY: массив строк по документации; читаем до освобождения, длина буфера передана.
    unsafe {
        let list = CFLocaleCopyPreferredLanguages();
        if list.is_null() {
            return out;
        }
        for i in 0..CFArrayGetCount(list) {
            let mut name = [0 as c_char; 64];
            if CFStringGetCString(CFArrayGetValueAtIndex(list, i), name.as_mut_ptr(), name.len() as isize, UTF8) != 0 {
                out.push(CStr::from_ptr(name.as_ptr()).to_string_lossy().into_owned());
            }
        }
        CFRelease(list);
    }
    out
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

/// Сегодняшняя дата по местному времени: год, месяц, день.
pub fn today() -> (i32, u32, u32) {
    // SAFETY: обе структуры на стеке, отказ оставляет нули.
    let t = unsafe {
        let mut t: libc::tm = std::mem::zeroed();
        libc::localtime_r(&libc::time(std::ptr::null_mut()), &mut t);
        t
    };
    (t.tm_year + 1900, t.tm_mon as u32 + 1, t.tm_mday as u32)
}
/// Работа впрок: система отдаёт такому потоку медленные ядра и только свободное время.
pub fn background() {
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0) };
}

pub fn console() {}
#[cfg(not(metal))]
pub fn reduce_motion() -> bool {
    false
}

/// Блоки от этого размера берутся у системы напрямую. Куча macOS после освобождения держит их в кеше,
/// и буферы загрузки (больше 100 МБ) до конца игры числились бы за процессом. Порог низкий: куски в десятки
/// и сотни килобайт оставляли в куче тридцать мегабайт дыр. В кадре ничего не выделяется, поэтому цена вызова не важна.
const BIG: usize = 1 << 15;

/// Страницы mmap выровнены по 16 КБ: большего выравнивания в игре никто не просит, а если попросит, отдаст куча.
pub fn big(l: &Layout) -> bool {
    l.size() >= BIG && l.align() <= 16384
}

pub fn map(size: usize) -> *mut u8 {
    // SAFETY: новая анонимная область, чужой памяти вызов не касается.
    let p = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0) };
    if p == libc::MAP_FAILED { std::ptr::null_mut() } else { p.cast() }
}
pub fn unmap(p: *mut u8, size: usize) {
    // SAFETY: область получена от `map` с тем же размером.
    unsafe { libc::munmap(p.cast(), size) };
}
/// Сколько секунд этот поток правда считал. Кадр дольше этого времени значит, что поток ждал или его вытеснили.
pub fn thread_seconds() -> Option<f64> {
    // SAFETY: система только заполняет переданную структуру.
    unsafe {
        let mut t: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t);
        Some(t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9)
    }
}
