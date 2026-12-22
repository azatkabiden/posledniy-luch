//! Вывод через CoreAudio: блок «звук по умолчанию» сам переезжает на новое устройство и сам пересчитывает
//! частоту. Сторож в отдельном потоке открывает его, чтобы не задерживать запуск игры, и чинит, если поток встал.
use crate::dsp::SR;
use crate::engine::Engine;
use crate::link::Shared;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Arc;
use std::sync::atomic::Ordering::*;
use std::thread::{JoinHandle, Thread};
use std::time::Duration;

type OSStatus = i32;
type Unit = *mut c_void;
const fn cc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

#[repr(C)]
struct ComponentDesc {
    kind: u32,
    sub: u32,
    maker: u32,
    flags: u32,
    mask: u32,
}
#[repr(C)]
struct StreamDesc {
    rate: f64,
    format: u32,
    flags: u32,
    bytes_per_packet: u32,
    frames_per_packet: u32,
    bytes_per_frame: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}
#[repr(C)]
struct AudioBuffer {
    channels: u32,
    bytes: u32,
    data: *mut c_void,
}
#[repr(C)]
struct BufferList {
    count: u32,
    first: AudioBuffer,
}
type RenderProc = unsafe extern "C" fn(*mut c_void, *mut u32, *const c_void, u32, u32, *mut BufferList) -> OSStatus;
#[repr(C)]
struct Callback {
    proc_: RenderProc,
    ctx: *mut c_void,
}
#[repr(C)]
struct Address {
    selector: u32,
    scope: u32,
    element: u32,
}
type ListenerProc = unsafe extern "C" fn(u32, u32, *const Address, *mut c_void) -> OSStatus;

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioComponentFindNext(after: *mut c_void, desc: *const ComponentDesc) -> *mut c_void;
    fn AudioComponentInstanceNew(comp: *mut c_void, out: *mut Unit) -> OSStatus;
    fn AudioComponentInstanceDispose(unit: Unit) -> OSStatus;
    fn AudioUnitSetProperty(unit: Unit, id: u32, scope: u32, element: u32, data: *const c_void, size: u32) -> OSStatus;
    fn AudioUnitInitialize(unit: Unit) -> OSStatus;
    fn AudioUnitUninitialize(unit: Unit) -> OSStatus;
    fn AudioOutputUnitStart(unit: Unit) -> OSStatus;
    fn AudioOutputUnitStop(unit: Unit) -> OSStatus;
}
#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectAddPropertyListener(id: u32, addr: *const Address, proc_: ListenerProc, ctx: *mut c_void) -> OSStatus;
    fn AudioObjectRemovePropertyListener(id: u32, addr: *const Address, proc_: ListenerProc, ctx: *mut c_void) -> OSStatus;
}

const GLOBAL: u32 = 0;
const INPUT: u32 = 1;
const STREAM_FORMAT: u32 = 8;
const MAX_FRAMES: u32 = 14;
const RENDER_CALLBACK: u32 = 23;
const FRAMES: u32 = 512;
const DEFAULT_OUTPUT: Address = Address { selector: cc(b"dOut"), scope: cc(b"glob"), element: 0 };
const SYSTEM_OBJECT: u32 = 1;

/// Есть ли в системе блок вывода. Сам он открывается позже, в стороже.
pub fn available() -> bool {
    !find().is_null()
}
fn find() -> *mut c_void {
    let d = ComponentDesc { kind: cc(b"auou"), sub: cc(b"def "), maker: cc(b"appl"), flags: 0, mask: 0 };
    // SAFETY: описание живёт до конца вызова.
    unsafe { AudioComponentFindNext(null_mut(), &d) }
}

unsafe extern "C" fn render(ctx: *mut c_void, _: *mut u32, _: *const c_void, _: u32, frames: u32, data: *mut BufferList) -> OSStatus {
    // SAFETY: `ctx` это движок, принадлежащий открытому `Output`; буфер на `frames` стерео-кадров дал CoreAudio.
    unsafe {
        let b = &(*data).first;
        if (*data).count == 0 || b.data.is_null() {
            return 0;
        }
        let n = (frames as usize * 2).min(b.bytes as usize / 4);
        let out = std::slice::from_raw_parts_mut(b.data as *mut f32, n);
        (*(ctx as *mut Engine)).render(out);
    }
    0
}

struct Output(Unit);
impl Output {
    fn open(engine: &mut Engine) -> Option<Self> {
        let put = |u: Unit, id, scope, data: *const c_void, size: usize| unsafe { AudioUnitSetProperty(u, id, scope, 0, data, size as u32) };
        let comp = find();
        if comp.is_null() {
            return None;
        }
        let mut unit: Unit = null_mut();
        // SAFETY: вызовы по документации AudioUnit; при любой ошибке `Drop` освобождает блок.
        unsafe {
            if AudioComponentInstanceNew(comp, &mut unit) != 0 || unit.is_null() {
                return None;
            }
            let me = Self(unit);
            // Плавающие 32 бита, упакованы, каналы вперемежку. Своя частота устройства нас не касается.
            let f = StreamDesc { rate: SR as f64, format: cc(b"lpcm"), flags: 1 | 8, bytes_per_packet: 8, frames_per_packet: 1, bytes_per_frame: 8, channels: 2, bits: 32, reserved: 0 };
            let cb = Callback { proc_: render, ctx: engine as *mut Engine as *mut c_void };
            // Погасший экран переводит вывод на куски по 4096 кадров.
            let max = 4096u32;
            if put(unit, STREAM_FORMAT, INPUT, &f as *const _ as _, size_of::<StreamDesc>()) != 0
                || put(unit, RENDER_CALLBACK, INPUT, &cb as *const _ as _, size_of::<Callback>()) != 0
                || put(unit, MAX_FRAMES, GLOBAL, &max as *const _ as _, 4) != 0
                || AudioUnitInitialize(unit) != 0
            {
                return None;
            }
            me.buffer_size();
            if AudioOutputUnitStart(unit) != 0 {
                return None;
            }
            Some(me)
        }
    }
    /// Размер буфера задан устройству, поэтому после его смены просим заново. Отказ не страшен.
    fn buffer_size(&self) {
        let n = FRAMES;
        // SAFETY: блок открыт, данные живут до конца вызова.
        unsafe { AudioUnitSetProperty(self.0, cc(b"fsiz"), GLOBAL, 0, &n as *const u32 as _, 4) };
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: `Stop` возвращается после последнего вызова `render`, дальше движок свободен.
        unsafe {
            AudioOutputUnitStop(self.0);
            AudioUnitUninitialize(self.0);
            AudioComponentInstanceDispose(self.0);
        }
    }
}

unsafe extern "C" fn device_changed(_: u32, _: u32, _: *const Address, ctx: *mut c_void) -> OSStatus {
    // SAFETY: `ctx` это `Thread` сторожа, он живёт до снятия слушателя.
    unsafe { (*(ctx as *const Thread)).unpark() };
    0
}

pub struct Keeper(Option<JoinHandle<()>>);
impl Keeper {
    pub fn start(mut engine: Box<Engine>, shared: Arc<Shared>) -> Option<Self> {
        let work = move || {
            let me = std::thread::current();
            let ctx = &me as *const Thread as *mut c_void;
            // SAFETY: `me` живёт до конца потока, слушатель снимается ниже.
            unsafe { AudioObjectAddPropertyListener(SYSTEM_OBJECT, &DEFAULT_OUTPUT, device_changed, ctx) };
            let mut out: Option<Output> = None;
            let (mut last, mut stuck) = (0, 0);
            while !shared.quit.load(Acquire) {
                match &out {
                    None => out = Output::open(&mut engine),
                    Some(o) => {
                        let now = shared.beats.load(Relaxed);
                        stuck = if now == last { stuck + 1 } else { 0 };
                        last = now;
                        if stuck >= 3 {
                            // Устройство исчезло или уснуло насовсем: открыть заново.
                            (out, stuck) = (None, 0);
                            continue;
                        }
                        o.buffer_size();
                    }
                }
                std::thread::park_timeout(Duration::from_millis(1500));
            }
            // Дать звуку стихнуть, но не держать выход из игры, если устройство молчит.
            for _ in 0..60 {
                if out.is_none() || shared.quiet.load(Acquire) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(8));
            }
            drop(out);
            // SAFETY: те же адрес, функция и контекст, что и при добавлении.
            unsafe { AudioObjectRemovePropertyListener(SYSTEM_OBJECT, &DEFAULT_OUTPUT, device_changed, ctx) };
        };
        std::thread::Builder::new().name("luch-audio".into()).spawn(work).ok().map(|h| Self(Some(h)))
    }
    /// Дождаться тишины и закрыть устройство.
    pub fn stop(&mut self) {
        if let Some(h) = self.0.take() {
            h.thread().unpark();
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Открывает настоящее устройство, но с нулевой громкостью: в динамики идут одни нули.
    /// Запускать руками: `./x test -p audio silent_device -- --ignored --nocapture`
    #[test]
    #[ignore = "нужно устройство вывода"]
    fn silent_device_runs_and_stops() {
        let sh = Arc::new(Shared::new());
        sh.set_volume(0, 0.0);
        let t = std::time::Instant::now();
        assert!(available());
        let mut k = Keeper::start(Engine::new(sh.clone(), 1), sh.clone()).unwrap();
        println!("создание {:?}", t.elapsed());
        while sh.beats.load(Relaxed) == 0 && t.elapsed().as_secs() < 5 {
            std::thread::sleep(Duration::from_millis(1));
        }
        println!("первый звук через {:?}", t.elapsed());
        let (a, t0) = (sh.beats.load(Relaxed), std::time::Instant::now());
        std::thread::sleep(Duration::from_secs(4));
        let rate = (sh.beats.load(Relaxed) - a) as f64 * crate::dsp::BLOCK as f64 / t0.elapsed().as_secs_f64();
        println!("частота {rate:.0} Гц");
        assert!((rate - SR as f64).abs() < 1500.0);
        let t = std::time::Instant::now();
        sh.quit.store(true, Release);
        k.stop();
        println!("остановка {:?}", t.elapsed());
        let n = sh.beats.load(Relaxed);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(n, sh.beats.load(Relaxed), "звук идёт после остановки");
    }
}
