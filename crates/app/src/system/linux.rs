//! Linux.
use super::Work;

/// Компьютер без батареи всегда от сети.
pub fn on_mains() -> bool {
    let Ok(all) = std::fs::read_dir("/sys/class/power_supply") else { return true };
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    !all.flatten().any(|d| read(d.path().join("scope")).trim() != "Device" && read(d.path().join("status")).trim() == "Discharging")
}
/// Пик и текущая память процесса, МБ.
pub fn memory_mb() -> (f64, f64) {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0);
    (kb("VmHWM:") / 1024.0, kb("VmRSS:") / 1024.0)
}
/// Процессорное время всех потоков, секунды.
pub fn cpu_seconds() -> f64 {
    // SAFETY: структура заполняется системой целиком.
    unsafe {
        let mut r: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut r);
        let s = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 * 1e-6;
        s(r.ru_utime) + s(r.ru_stime)
    }
}
/// Общего для всех рабочих столов признака нет: размытие и тряску можно выключить в настройках игры.
pub fn reduce_motion() -> bool {
    false
}
/// Языки человека по порядку. LANGUAGE перечисляет их через двоеточие, остальные называют один.
pub fn languages() -> Vec<String> {
    let all = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].map(|k| std::env::var(k).unwrap_or_default());
    all.iter().flat_map(|v| v.split(':')).filter(|v| !v.is_empty()).map(String::from).collect()
}
pub fn work() -> Work {
    Work::default()
}
pub fn interactive() {}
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
/// Работа впрок: только в свободное время. В Linux ноль значит «этот поток».
pub fn background() {
    // SAFETY: вызов без указателей, отказ не страшен.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 15) };
}
pub fn console() {}
/// Сколько секунд этот поток правда считал. Кадр дольше этого времени значит, что поток ждал или его вытеснили.
pub fn thread_seconds() -> Option<f64> {
    // SAFETY: система только заполняет переданную структуру.
    unsafe {
        let mut t: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t);
        Some(t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9)
    }
}
