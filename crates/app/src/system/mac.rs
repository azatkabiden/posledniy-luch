//! macOS.
use super::Work;
use std::alloc::Layout;
use std::ffi::{CStr, c_char, c_void};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    /// -2 on mains, -1 not known yet, otherwise seconds until the battery runs out.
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
/// The user's languages in order.
pub fn languages() -> Vec<String> {
    const UTF8: u32 = 0x0800_0100;
    let mut out = vec![];
    // SAFETY: an array of strings according to the documentation; it is read before it is released, and the
    // buffer length is passed.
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

/// Peak and current "memory" of the process as Activity Monitor shows it, MB.
pub fn memory_mb() -> (f64, f64) {
    unsafe {
        let mut r: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut r).cast());
        (r.ri_lifetime_max_phys_footprint as f64 / 1048576.0, r.ri_phys_footprint as f64 / 1048576.0)
    }
}
/// Processor time of all threads, seconds.
pub fn cpu_seconds() -> f64 {
    unsafe {
        let mut r: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut r);
        let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 * 1e-6;
        s(r.ru_utime) + s(r.ru_stime)
    }
}

/// `rusage_info_v6` from <sys/resource.h>: libc has only the fourth version.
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
/// The priority of the main thread of an app with a window: without it a benchmark from the terminal would
/// run on the slow cores.
pub fn interactive() {
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) };
}

/// Today's date in local time: year, month, day.
pub fn today() -> (i32, u32, u32) {
    // SAFETY: both structures are on the stack, a failure leaves zeros.
    let t = unsafe {
        let mut t: libc::tm = std::mem::zeroed();
        libc::localtime_r(&libc::time(std::ptr::null_mut()), &mut t);
        t
    };
    (t.tm_year + 1900, t.tm_mon as u32 + 1, t.tm_mday as u32)
}
/// Work done in advance: the system gives such a thread the slow cores and only spare time.
pub fn background() {
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0) };
}

pub fn console() {}
#[cfg(not(metal))]
pub fn reduce_motion() -> bool {
    false
}

/// Blocks from this size up are taken from the system directly. The macOS heap keeps them in its cache after
/// they are freed, and the loading buffers (over 100 MB) would be charged to the process until the end of the
/// game. The threshold is low: pieces of tens and hundreds of kilobytes left thirty megabytes of holes in the
/// heap. Nothing is allocated in a frame, so the cost of the call does not matter.
const BIG: usize = 1 << 15;

/// mmap pages are aligned to 16 KB: nothing in the game asks for a larger alignment, and if something does,
/// the heap will provide it.
pub fn big(l: &Layout) -> bool {
    l.size() >= BIG && l.align() <= 16384
}

pub fn map(size: usize) -> *mut u8 {
    // SAFETY: a new anonymous region, the call touches no one else's memory.
    let p = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0) };
    if p == libc::MAP_FAILED { std::ptr::null_mut() } else { p.cast() }
}
pub fn unmap(p: *mut u8, size: usize) {
    // SAFETY: the region was obtained from `map` with the same size.
    unsafe { libc::munmap(p.cast(), size) };
}
/// How many seconds this thread really ran. A frame longer than that means the thread waited or was pushed aside.
pub fn thread_seconds() -> Option<f64> {
    // SAFETY: the system only fills in the structure it is given.
    unsafe {
        let mut t: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t);
        Some(t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9)
    }
}
