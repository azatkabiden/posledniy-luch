//! A lock-free link between the game thread and the audio thread.
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering::*};

use core3d::level::LevelId;

/// A triple buffer: the writer never waits, the reader sees the newest whole snapshot.
pub struct Triple<T> {
    slots: [UnsafeCell<T>; 3],
    /// Bits 0..1: the free slot, bit 2: it holds new data.
    mid: AtomicU8,
    back: UnsafeCell<u8>,
    front: UnsafeCell<u8>,
}
const FRESH: u8 = 4;
// SAFETY: only the writer touches `back`, only the reader touches `front`, and slots change hands by swapping
// `mid`.
unsafe impl<T: Copy + Send> Sync for Triple<T> {}
impl<T: Copy> Triple<T> {
    pub fn new(v: T) -> Self {
        Self { slots: [UnsafeCell::new(v), UnsafeCell::new(v), UnsafeCell::new(v)], mid: AtomicU8::new(1), back: UnsafeCell::new(0), front: UnsafeCell::new(2) }
    }
    /// # Safety
    /// Called only by the single writer thread.
    pub unsafe fn write(&self, v: T) {
        unsafe {
            let b = &mut *self.back.get();
            *self.slots[*b as usize].get() = v;
            *b = self.mid.swap(*b | FRESH, AcqRel) & 3;
        }
    }
    /// # Safety
    /// Called only by the single reader thread.
    pub unsafe fn read(&self) -> T {
        unsafe {
            let f = &mut *self.front.get();
            if self.mid.load(Relaxed) & FRESH != 0 {
                *f = self.mid.swap(*f, AcqRel) & 3;
            }
            *self.slots[*f as usize].get()
        }
    }
}

/// Soft menu sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSound {
    /// Moving between items.
    Move,
    /// Selection.
    Select,
    /// Back.
    Back,
    /// The slider moved by one notch.
    Tick,
    /// The menu opened.
    Open,
    /// The menu closed.
    Close,
}

/// An event of the run that only the game knows about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// A checkpoint is passed.
    Checkpoint,
    /// An optional goal is done.
    Goal,
    /// A light is gathered. `Actors::light_picked` is heard without this call too, and the sound
    /// will not double.
    Light,
    /// The chase caught up: a hit, and silence until the checkpoint.
    Caught,
    /// The finish of a level.
    Finish,
}

/// A one-off event. `s` is strength 0..1, `pan` -1..1, `at` where it is heard from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    None,
    Land { s: f32, hard: f32 },
    Jump { s: f32 },
    Wood { s: f32, pan: f32 },
    Fall { s: f32 },
    /// A soft hit on the snow in the middle of a tumble.
    Bump { s: f32 },
    Tinkle { s: f32 },
    Ui(UiSound),
    Cue(Cue),
    /// A bear's paw: 0 and 1 are front, 2 and 3 are hind.
    Step { paw: u8, s: f32, at: Source },
    Roar { s: f32, at: Source },
    /// A short snarl before a lunge.
    Snarl { s: f32 },
    /// A trunk cracked.
    Crack { at: Source },
    /// A pine came down.
    Timber { s: f32, at: Source },
    /// The avalanche broke loose.
    Slab { at: Source },
    /// A log hit another log or the snow.
    Log { s: f32, at: Source },
    /// Fireworks: a launch (`up`) or a burst; `kind` 0 is a peony, 1 crackles, 2 is big.
    Shell { up: bool, kind: u8, at: Source },
    /// The board landed on a rail or left it.
    Rail { on: bool, kind: u8, s: f32 },
    /// A pole plant.
    Pole { s: f32, pan: f32 },
}

const RING: usize = 128;
/// The event queue: one writer, one reader. If the sound is stalled, extra events are lost.
pub struct Ring {
    slots: [UnsafeCell<Event>; RING],
    head: AtomicUsize,
    tail: AtomicUsize,
}
// SAFETY: only the writer writes a slot before `head` is published, and only the reader reads it before
// `tail` is published.
unsafe impl Sync for Ring {}
impl Ring {
    pub fn new() -> Self {
        Self { slots: [const { UnsafeCell::new(Event::None) }; RING], head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }
    /// # Safety
    /// Called only by the single writer thread.
    pub unsafe fn push(&self, e: Event) {
        let h = self.head.load(Relaxed);
        if h.wrapping_sub(self.tail.load(Acquire)) < RING {
            unsafe { *self.slots[h % RING].get() = e };
            self.head.store(h.wrapping_add(1), Release);
        }
    }
    /// # Safety
    /// Called only by the single reader thread.
    pub unsafe fn pop(&self) -> Option<Event> {
        let t = self.tail.load(Relaxed);
        if t == self.head.load(Acquire) {
            return None;
        }
        let e = unsafe { *self.slots[t % RING].get() };
        self.tail.store(t.wrapping_add(1), Release);
        Some(e)
    }
}

/// A source in the world relative to the listener.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Source {
    pub gain: f32,
    /// -1 left .. 1 right.
    pub pan: f32,
    pub dist: f32,
    /// 0 in front .. 1 behind.
    pub rear: f32,
}
pub const FIRE: usize = 0;
pub const HEARTH: usize = 1;
pub const CHAPEL: usize = 2;
pub const LAMP_A: usize = 3;
pub const LAMP_B: usize = 4;
pub const LIFT_A: usize = 5;
pub const LIFT_B: usize = 6;
pub const HUM: usize = 7;
pub const BROOK: usize = 8;
/// Sources of the story levels: fixed and moving.
pub const SAW: usize = 9;
pub const BRIDGE: usize = 10;
pub const SNOWGUN: usize = 11;
pub const GROOMER: usize = 12;
pub const SLEIGH: usize = 13;
pub const BEAR: usize = 14;
/// Two falling pines are heard: 15 and 16.
pub const PINE_A: usize = 15;
pub const SLIDE: usize = 17;
pub const LOGS: usize = 18;
pub const SOURCES: usize = 19;

/// A snapshot of the game state reduced to what can be heard.
#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub tod: f32,
    pub speed: f32,
    pub ground: f32,
    /// |edge angle|, rad.
    pub edge: f32,
    /// Which way the turn leans on screen: -1 left .. 1 right.
    pub lean: f32,
    /// |sideslip|, m/s.
    pub skid: f32,
    pub depth: f32,
    pub load: f32,
    pub groomed: f32,
    pub powder: f32,
    /// Ice under the board, 0..1.
    pub ice: f32,
    pub tumble: f32,
    /// Air speed relative to the head, m/s, and where it blows from: the share in the right ear
    /// -1..1.
    pub air: f32,
    pub air_side: f32,
    /// The snowstorm together with its gust, 0..1.
    pub storm: f32,
    /// Height above the snow, m.
    pub height: f32,
    pub forest: f32,
    /// How close trees pass by on the left and right.
    pub near_l: f32,
    pub near_r: f32,
    /// Movement of the arms and torso, 0..1.
    pub body: f32,
    pub village: f32,
    pub src: [Source; SOURCES],
    /// The level table uses it to suggest the music and the voices of the place.
    pub level: LevelId,
    /// Two skis instead of a board.
    pub ski: bool,
    /// How long the flight has lasted, s (0 on a rail).
    pub flight: f32,
    pub bear: bool,
    pub bear_threat: f32,
    pub bear_speed: f32,
    /// Growth of the snow cloud 0..1; zero means there is no avalanche.
    pub slide: f32,
    pub slide_threat: f32,
    pub slide_speed: f32,
    /// The two nearest falling pines: speed of the top, m/s, and tilt 0..1.
    pub tip: [f32; 2],
    pub lean_over: [f32; 2],
    /// How many logs are rolling and how fast, m/s.
    pub logs: f32,
    pub log_speed: f32,
    pub groomer_speed: f32,
    pub sleigh_speed: f32,
    /// The slide along a rail: kind (`RailKind` as a number), speed, length, share covered, sideways
    /// turn.
    pub grind: bool,
    pub rail: u8,
    pub rail_speed: f32,
    pub rail_len: f32,
    pub rail_at: f32,
    pub rail_side: f32,
    /// Fireworks are on.
    pub show: bool,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            tod: 0.0, speed: 0.0, ground: 1.0, edge: 0.0, lean: 0.0, skid: 0.0, depth: 0.1, load: 1.0, groomed: 0.0, powder: 0.6, ice: 0.0, tumble: 0.0,
            air: 0.0, air_side: 0.0, storm: 0.0, height: 0.0, forest: 0.0, near_l: 0.0, near_r: 0.0, body: 0.0, village: 0.0, src: [Source::default(); SOURCES],
            level: LevelId::Free, ski: false, flight: 0.0, bear: false, bear_threat: 0.0, bear_speed: 0.0, slide: 0.0, slide_threat: 0.0, slide_speed: 0.0, tip: [0.0; 2], lean_over: [0.0; 2],
            logs: 0.0, log_speed: 0.0, groomer_speed: 0.0, sleigh_speed: 0.0, grind: false, rail: 0, rail_speed: 0.0, rail_len: 8.0, rail_at: 0.0, rail_side: 0.0, show: false,
        }
    }
}

pub struct Shared {
    pub ctl: Triple<Controls>,
    pub ring: Ring,
    pub volumes: [AtomicU32; 3],
    pub paused: AtomicBool,
    /// Fade everything to silence before quitting.
    pub quit: AtomicBool,
    /// How many blocks have been computed: shows that the device is alive.
    pub beats: AtomicU32,
    /// The sound has died down after `quit`.
    pub quiet: AtomicBool,
}
impl Shared {
    pub fn new() -> Self {
        Self {
            ctl: Triple::new(Controls::default()),
            ring: Ring::new(),
            volumes: [const { AtomicU32::new(0x3f80_0000) }; 3],
            paused: AtomicBool::new(false),
            quit: AtomicBool::new(false),
            beats: AtomicU32::new(0),
            quiet: AtomicBool::new(false),
        }
    }
    pub fn volume(&self, i: usize) -> f32 {
        f32::from_bits(self.volumes[i].load(Relaxed))
    }
    pub fn set_volume(&self, i: usize, v: f32) {
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        self.volumes[i].store(v.to_bits(), Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triple_never_tears_and_ends_on_last() {
        let t = std::sync::Arc::new(Triple::new([0u64; 8]));
        let w = t.clone();
        let h = std::thread::spawn(move || {
            for i in 1..=200_000u64 {
                // SAFETY: the only writer.
                unsafe { w.write([i; 8]) };
            }
        });
        let mut last = 0;
        while last < 200_000 {
            // SAFETY: the only reader.
            let v = unsafe { t.read() };
            assert!(v.iter().all(|x| *x == v[0]) && v[0] >= last);
            last = v[0];
        }
        h.join().unwrap();
    }
    #[test]
    fn ring_keeps_order_and_drops_overflow() {
        let r = Ring::new();
        // SAFETY: one thread.
        unsafe {
            for i in 0..RING * 2 {
                r.push(Event::Jump { s: i as f32 });
            }
            for i in 0..RING {
                assert_eq!(r.pop(), Some(Event::Jump { s: i as f32 }));
            }
            assert_eq!(r.pop(), None);
        }
    }
}
