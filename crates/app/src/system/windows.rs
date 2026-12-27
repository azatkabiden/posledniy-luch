//! Windows.
use super::Work;
use std::ffi::c_void;

#[repr(C)]
#[derive(Default)]
struct Power {
    ac: u8,
    battery: u8,
    percent: u8,
    saver: u8,
    left: u32,
    full: u32,
}
#[repr(C)]
#[derive(Default)]
struct Memory {
    size: u32,
    faults: u32,
    peak: usize,
    now: usize,
    rest: [usize; 6],
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemPowerStatus(p: *mut Power) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn GetCurrentThread() -> *mut c_void;
    fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32;
    fn K32GetProcessMemoryInfo(process: *mut c_void, m: *mut Memory, size: u32) -> i32;
    fn GetProcessTimes(process: *mut c_void, born: *mut u64, died: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GetLocalTime(t: *mut [u16; 8]);
    fn AttachConsole(pid: u32) -> i32;
    fn GetUserPreferredUILanguages(flags: u32, count: *mut u32, names: *mut u16, size: *mut u32) -> i32;
}

/// Сегодняшняя дата по местному времени: год, месяц, день.
pub fn today() -> (i32, u32, u32) {
    // SAFETY: SYSTEMTIME это восемь WORD: год, месяц, день недели, день и время.
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(&mut t) };
    (t[0] as i32, t[1] as u32, t[3] as u32)
}
pub fn on_mains() -> bool {
    let mut p = Power::default();
    // SAFETY: структура по документации, отказ оставит в ней ноль.
    unsafe { GetSystemPowerStatus(&mut p) == 0 || p.ac != 0 && p.saver == 0 }
}
/// Пик и текущая память процесса, МБ.
pub fn memory_mb() -> (f64, f64) {
    let mut m = Memory { size: size_of::<Memory>() as u32, ..Default::default() };
    // SAFETY: размер структуры передан.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.size) };
    (m.peak as f64 / 1048576.0, m.now as f64 / 1048576.0)
}
/// Процессорное время всех потоков, секунды.
pub fn cpu_seconds() -> f64 {
    let mut t = [0u64; 4];
    let [born, died, kernel, user] = &mut t;
    // SAFETY: FILETIME это 64 бита, счёт идёт по 100 нс.
    unsafe { GetProcessTimes(GetCurrentProcess(), born, died, kernel, user) };
    (t[2] + t[3]) as f64 * 1e-7
}
#[link(name = "user32")]
unsafe extern "system" {
    fn SystemParametersInfoW(action: u32, n: u32, out: *mut i32, flags: u32) -> i32;
}
/// Анимации выключены в специальных возможностях.
pub fn reduce_motion() -> bool {
    let mut on = 1;
    // SAFETY: SPI_GETCLIENTAREAANIMATION пишет один BOOL.
    unsafe { SystemParametersInfoW(0x1042, 0, &mut on, 0) != 0 && on == 0 }
}
/// Языки человека по порядку.
pub fn languages() -> Vec<String> {
    const BY_NAME: u32 = 8;
    let (mut count, mut names) = (0, [0u16; 512]);
    let mut size = names.len() as u32;
    // SAFETY: длина буфера передана; ответ это строки через ноль, в конце два нуля.
    if unsafe { GetUserPreferredUILanguages(BY_NAME, &mut count, names.as_mut_ptr(), &mut size) } == 0 {
        return vec![];
    }
    names.split(|c| *c == 0).filter(|n| !n.is_empty()).map(String::from_utf16_lossy).collect()
}
pub fn work() -> Work {
    Work::default()
}
pub fn interactive() {}
/// Работа впрок: только в свободное время.
pub fn background() {
    // SAFETY: псевдоописатель текущего потока закрывать не нужно.
    unsafe { SetThreadPriority(GetCurrentThread(), -15) };
}
/// Игра собрана без окна консоли, но если её запустили из терминала, печатать надо туда.
pub fn console() {
    // SAFETY: без консоли у родителя вызов просто откажет.
    unsafe { AttachConsole(u32::MAX) };
}
/// Сколько секунд этот поток правда считал. Кадр дольше этого времени значит, что поток ждал или его вытеснили.
pub fn thread_seconds() -> Option<f64> {
    // Там счётчик идёт шагами по 15 мс, для кадра это слишком грубо.
    None
}
