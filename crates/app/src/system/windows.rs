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

/// Today's date in local time: year, month, day.
pub fn today() -> (i32, u32, u32) {
    // SAFETY: SYSTEMTIME is eight WORDs: year, month, day of the week, day and time.
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(&mut t) };
    (t[0] as i32, t[1] as u32, t[3] as u32)
}
pub fn on_mains() -> bool {
    let mut p = Power::default();
    // SAFETY: the structure follows the documentation, a failure leaves a zero in it.
    unsafe { GetSystemPowerStatus(&mut p) == 0 || p.ac != 0 && p.saver == 0 }
}
/// Peak and current memory of the process, MB.
pub fn memory_mb() -> (f64, f64) {
    let mut m = Memory { size: size_of::<Memory>() as u32, ..Default::default() };
    // SAFETY: the size of the structure is passed.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.size) };
    (m.peak as f64 / 1048576.0, m.now as f64 / 1048576.0)
}
/// Processor time of all threads, seconds.
pub fn cpu_seconds() -> f64 {
    let mut t = [0u64; 4];
    let [born, died, kernel, user] = &mut t;
    // SAFETY: FILETIME is 64 bits, counted in units of 100 ns.
    unsafe { GetProcessTimes(GetCurrentProcess(), born, died, kernel, user) };
    (t[2] + t[3]) as f64 * 1e-7
}
#[link(name = "user32")]
unsafe extern "system" {
    fn SystemParametersInfoW(action: u32, n: u32, out: *mut i32, flags: u32) -> i32;
}
/// Animations are switched off in the accessibility settings.
pub fn reduce_motion() -> bool {
    let mut on = 1;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes a single BOOL.
    unsafe { SystemParametersInfoW(0x1042, 0, &mut on, 0) != 0 && on == 0 }
}
/// The user's languages in order.
pub fn languages() -> Vec<String> {
    const BY_NAME: u32 = 8;
    let (mut count, mut names) = (0, [0u16; 512]);
    let mut size = names.len() as u32;
    // SAFETY: the buffer length is passed; the answer is strings separated by zeros, with two zeros at the
    // end.
    if unsafe { GetUserPreferredUILanguages(BY_NAME, &mut count, names.as_mut_ptr(), &mut size) } == 0 {
        return vec![];
    }
    names.split(|c| *c == 0).filter(|n| !n.is_empty()).map(String::from_utf16_lossy).collect()
}
pub fn work() -> Work {
    Work::default()
}
pub fn interactive() {}
/// Work done in advance: only in spare time.
pub fn background() {
    // SAFETY: the pseudo handle of the current thread does not have to be closed.
    unsafe { SetThreadPriority(GetCurrentThread(), -15) };
}
/// The game is built without a console window, but if it was started from a terminal, that is where to print.
pub fn console() {
    // SAFETY: if the parent has no console, the call simply fails.
    unsafe { AttachConsole(u32::MAX) };
}
/// How many seconds this thread really ran. A frame longer than that means the thread waited or was pushed aside.
pub fn thread_seconds() -> Option<f64> {
    // The counter there moves in steps of 15 ms, too coarse for a frame.
    None
}
