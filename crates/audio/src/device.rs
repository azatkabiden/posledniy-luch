//! Output through CoreAudio: the "default sound" unit moves to a new device by itself and converts the sample
//! rate by itself. A watchdog in a separate thread opens it, so as not to hold up the game's launch, and repairs
//! it if the stream stalls.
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

/// Whether the system has an output unit. It is opened later, in the watchdog.
pub fn available() -> bool {
    !find().is_null()
}
fn find() -> *mut c_void {
    let d = ComponentDesc { kind: cc(b"auou"), sub: cc(b"def "), maker: cc(b"appl"), flags: 0, mask: 0 };
    // SAFETY: the description lives until the end of the call.
    unsafe { AudioComponentFindNext(null_mut(), &d) }
}

unsafe extern "C" fn render(ctx: *mut c_void, _: *mut u32, _: *const c_void, _: u32, frames: u32, data: *mut BufferList) -> OSStatus {
    // SAFETY: `ctx` is the engine owned by an open `Output`; CoreAudio supplied a buffer for `frames` stereo
    // frames.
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
        // SAFETY: calls follow the AudioUnit documentation; on any error `Drop` releases the unit.
        unsafe {
            if AudioComponentInstanceNew(comp, &mut unit) != 0 || unit.is_null() {
                return None;
            }
            let me = Self(unit);
            // 32-bit float, packed, interleaved channels. The device's own rate does not concern us.
            let f = StreamDesc { rate: SR as f64, format: cc(b"lpcm"), flags: 1 | 8, bytes_per_packet: 8, frames_per_packet: 1, bytes_per_frame: 8, channels: 2, bits: 32, reserved: 0 };
            let cb = Callback { proc_: render, ctx: engine as *mut Engine as *mut c_void };
            // With the display off the output switches to chunks of 4096 frames.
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
    /// The buffer size belongs to the device, so it is requested again after a change. A refusal
    /// does no harm.
    fn buffer_size(&self) {
        let n = FRAMES;
        // SAFETY: the unit is open, the data lives until the end of the call.
        unsafe { AudioUnitSetProperty(self.0, cc(b"fsiz"), GLOBAL, 0, &n as *const u32 as _, 4) };
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: `Stop` returns after the last call to `render`, and the engine is free after
        // that.
        unsafe {
            AudioOutputUnitStop(self.0);
            AudioUnitUninitialize(self.0);
            AudioComponentInstanceDispose(self.0);
        }
    }
}

unsafe extern "C" fn device_changed(_: u32, _: u32, _: *const Address, ctx: *mut c_void) -> OSStatus {
    // SAFETY: `ctx` is the watchdog's `Thread`, which lives until the listener is removed.
    unsafe { (*(ctx as *const Thread)).unpark() };
    0
}

pub struct Keeper(Option<JoinHandle<()>>);
impl Keeper {
    pub fn start(mut engine: Box<Engine>, shared: Arc<Shared>) -> Option<Self> {
        let work = move || {
            let me = std::thread::current();
            let ctx = &me as *const Thread as *mut c_void;
            // SAFETY: `me` lives until the end of the thread, and the listener is removed below.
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
                            // The device has disappeared or gone to sleep for good: open it again.
                            (out, stuck) = (None, 0);
                            continue;
                        }
                        o.buffer_size();
                    }
                }
                std::thread::park_timeout(Duration::from_millis(1500));
            }
            // Let the sound die down, but do not hold up quitting the game if the device is silent.
            for _ in 0..60 {
                if out.is_none() || shared.quiet.load(Acquire) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(8));
            }
            drop(out);
            // SAFETY: the same address, function and context as when it was added.
            unsafe { AudioObjectRemovePropertyListener(SYSTEM_OBJECT, &DEFAULT_OUTPUT, device_changed, ctx) };
        };
        std::thread::Builder::new().name("luch-audio".into()).spawn(work).ok().map(|h| Self(Some(h)))
    }
    /// Waits for silence and closes the device.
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
    /// Opens a real device, but at zero volume: only zeros go to the speakers. Run by hand: `./x
    /// test -p audio silent_device -- --ignored --nocapture`
    #[test]
    #[ignore = "needs an output device"]
    fn silent_device_runs_and_stops() {
        let sh = Arc::new(Shared::new());
        sh.set_volume(0, 0.0);
        let t = std::time::Instant::now();
        assert!(available());
        let mut k = Keeper::start(Engine::new(sh.clone(), 1), sh.clone()).unwrap();
        println!("creation {:?}", t.elapsed());
        while sh.beats.load(Relaxed) == 0 && t.elapsed().as_secs() < 5 {
            std::thread::sleep(Duration::from_millis(1));
        }
        println!("first sound after {:?}", t.elapsed());
        let (a, t0) = (sh.beats.load(Relaxed), std::time::Instant::now());
        std::thread::sleep(Duration::from_secs(4));
        let rate = (sh.beats.load(Relaxed) - a) as f64 * crate::dsp::BLOCK as f64 / t0.elapsed().as_secs_f64();
        println!("rate {rate:.0} Hz");
        assert!((rate - SR as f64).abs() < 1500.0);
        let t = std::time::Instant::now();
        sh.quit.store(true, Release);
        k.stop();
        println!("stopping {:?}", t.elapsed());
        let n = sh.beats.load(Relaxed);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(n, sh.beats.load(Relaxed), "sound keeps going after the stop");
    }
}
