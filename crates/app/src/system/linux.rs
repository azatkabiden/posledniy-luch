//! Linux.
use super::Work;

/// A computer without a battery is always on mains power.
pub fn on_mains() -> bool {
    let Ok(all) = std::fs::read_dir("/sys/class/power_supply") else { return true };
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    !all.flatten().any(|d| read(d.path().join("scope")).trim() != "Device" && read(d.path().join("status")).trim() == "Discharging")
}
/// Peak and current memory of the process, MB.
pub fn memory_mb() -> (f64, f64) {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0);
    (kb("VmHWM:") / 1024.0, kb("VmRSS:") / 1024.0)
}
/// Processor time of all threads, seconds.
pub fn cpu_seconds() -> f64 {
    // SAFETY: the system fills in the whole structure.
    unsafe {
        let mut r: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut r);
        let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 * 1e-6;
        s(r.ru_utime) + s(r.ru_stime)
    }
}
/// There is no flag shared by all desktops: blur and shaking can be switched off in the game settings.
pub fn reduce_motion() -> bool {
    false
}
/// The user's languages in order. LANGUAGE lists them separated by colons, the others name one.
pub fn languages() -> Vec<String> {
    let all = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].map(|k| std::env::var(k).unwrap_or_default());
    all.iter().flat_map(|v| v.split(':')).filter(|v| !v.is_empty()).map(String::from).collect()
}
pub fn work() -> Work {
    Work::default()
}
pub fn interactive() {}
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
/// Work done in advance: only in spare time. On Linux zero means "this thread".
pub fn background() {
    // SAFETY: a call without pointers, a failure does no harm.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 15) };
}
pub fn console() {}
/// How many seconds this thread really ran. A frame longer than that means the thread waited or was pushed aside.
pub fn thread_seconds() -> Option<f64> {
    // SAFETY: the system only fills in the structure it is given.
    unsafe {
        let mut t: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t);
        Some(t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9)
    }
}
