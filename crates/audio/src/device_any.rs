//! Output on Windows and Linux through cpal. A watchdog in a separate thread opens the device; it also
//! notices when the headphones are unplugged or the sound stalls, and opens the output again.
use crate::dsp::SR;
use crate::engine::Engine;
use crate::link::Shared;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, DeviceId, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub fn available() -> bool {
    cpal::default_host().default_output_device().is_some()
}

/// The engine works at 48 kHz, and the device plays at its own rate: four-point interpolation sits between
/// them.
struct Player {
    engine: Arc<Mutex<Box<Engine>>>,
    step: f64,
    at: f64,
    last: [[f32; 2]; 4],
}
impl Player {
    fn next(e: &mut Engine) -> [f32; 2] {
        let mut f = [0.0; 2];
        e.render(&mut f);
        f
    }
    fn fill<T: SizedSample + FromSample<f32>>(&mut self, out: &mut [T], channels: usize) {
        let Ok(mut e) = self.engine.try_lock() else {
            // The previous output is still closing.
            out.fill(T::from_sample(0.0));
            return;
        };
        for frame in out.chunks_mut(channels) {
            let s = if self.step == 1.0 {
                Self::next(&mut e)
            } else {
                self.at += self.step;
                while self.at >= 1.0 {
                    self.at -= 1.0;
                    self.last.rotate_left(1);
                    self.last[3] = Self::next(&mut e);
                }
                std::array::from_fn(|c| cubic(self.last.map(|p| p[c]), self.at as f32))
            };
            match frame {
                [mono] => *mono = T::from_sample((s[0] + s[1]) * 0.5),
                [l, r, rest @ ..] => {
                    (*l, *r) = (T::from_sample(s[0]), T::from_sample(s[1]));
                    rest.fill(T::from_sample(0.0));
                }
                [] => {}
            }
        }
    }
}
/// A Catmull-Rom curve between the second and third points.
fn cubic([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
}

struct Output {
    _stream: Stream,
    id: Option<DeviceId>,
    broken: Arc<AtomicBool>,
}
fn open(engine: &Arc<Mutex<Box<Engine>>>) -> Option<Output> {
    let d = cpal::default_host().default_output_device()?;
    let c = d.default_output_config().ok()?;
    let format = c.sample_format();
    let config: StreamConfig = c.into();
    let player = Player { engine: engine.clone(), step: SR as f64 / config.sample_rate as f64, at: 0.0, last: [[0.0; 2]; 4] };
    let broken = Arc::new(AtomicBool::new(false));
    let b = broken.clone();
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&d, config, player, b),
        SampleFormat::I16 => build::<i16>(&d, config, player, b),
        SampleFormat::I32 => build::<i32>(&d, config, player, b),
        SampleFormat::U16 => build::<u16>(&d, config, player, b),
        SampleFormat::U8 => build::<u8>(&d, config, player, b),
        _ => None,
    }?;
    stream.play().ok()?;
    Some(Output { _stream: stream, id: d.id().ok(), broken })
}
fn build<T: SizedSample + FromSample<f32>>(d: &Device, config: StreamConfig, mut p: Player, broken: Arc<AtomicBool>) -> Option<Stream> {
    let n = config.channels as usize;
    let failed = move |e: cpal::Error| {
        // A skipped chunk of sound or a refused priority is no reason to open the device again.
        if !matches!(e.kind(), cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied) {
            broken.store(true, Release);
        }
    };
    d.build_output_stream(config, move |out: &mut [T], _: &_| p.fill(out, n), failed, None).ok()
}

pub struct Keeper(Option<JoinHandle<()>>);
impl Keeper {
    pub fn start(engine: Box<Engine>, shared: Arc<Shared>) -> Option<Self> {
        let work = move || {
            let engine = Arc::new(Mutex::new(engine));
            let mut out: Option<Output> = None;
            let (mut last, mut stuck) = (0, 0);
            while !shared.quit.load(Acquire) {
                let now = shared.beats.load(Relaxed);
                stuck = if out.is_some() && now == last { stuck + 1 } else { 0 };
                last = now;
                let moved = |o: &Output| cpal::default_host().default_output_device().and_then(|d| d.id().ok()) != o.id;
                if out.as_ref().is_some_and(|o| stuck >= 3 || o.broken.load(Acquire) || moved(o)) {
                    (out, stuck) = (None, 0);
                }
                if out.is_none() {
                    out = open(&engine);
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
    #[test]
    fn resampling_keeps_the_tone() {
        // A 1 kHz sine remains the same sine after going from 48 to 44.1 kHz.
        let tone = |i: f64, rate: f64| (i / rate * 1000.0 * std::f64::consts::TAU).sin() as f32;
        let (mut at, mut i, mut last) = (0.0, 0.0, [0.0f32; 4]);
        for k in 1..4000 {
            at += 48_000.0 / 44_100.0;
            while at >= 1.0 {
                at -= 1.0;
                last.rotate_left(1);
                last[3] = tone(i, 48_000.0);
                i += 1.0;
            }
            if k > 8 {
                let want = tone(i - 3.0 + at, 48_000.0);
                assert!((cubic(last, at as f32) - want).abs() < 2e-3);
            }
        }
    }
}
