//! Sound and music of Last Light: everything is synthesised on the fly, without a single recording.
//!
//! Once per frame the game thread puts down a snapshot of the state (`Audio::update`), and the output
//! thread takes the newest one and computes sound in blocks of 64 frames. Between them there are only
//! atomics: no locks, no allocations.
mod beast;
mod cast;
#[cfg(coreaudio)]
mod device;
#[cfg(not(coreaudio))]
#[path = "device_any.rs"]
mod device;
mod dsp;
mod engine;
mod hits;
mod ice;
mod kit;
mod link;
mod machines;
mod master;
mod music;
pub mod offline;
mod rail;
mod reverb;
mod slide;
mod snow;
mod spot;
mod timber;
mod tracker;
mod village;
mod wild;
mod wind;

pub use cast::Grind;
pub use link::{Cue, UiSound};

use core3d::actors::Actors;
use core3d::frame::FrameState;
use core3d::level::{Character, LevelData};
use core3d::ride::Ride;
use core3d::scene::World;
use link::{Event, Shared};
use std::sync::Arc;
use std::sync::atomic::Ordering::*;
use tracker::Tracker;

pub struct Audio {
    shared: Arc<Shared>,
    tracker: Tracker,
    keeper: device::Keeper,
}

impl Audio {
    /// `None` if the system has no sound output. The device opens in the background and does not hold
    /// up the launch.
    pub fn new(world: &World) -> Option<Self> {
        if !device::available() {
            return None;
        }
        let shared = Arc::new(Shared::new());
        // Every launch plays the music in its own way.
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32);
        let engine = engine::Engine::new(shared.clone(), seed);
        let keeper = device::Keeper::start(engine, shared.clone())?;
        Some(Self { shared, tracker: Tracker::new(world, None), keeper })
    }

    /// A new level: its forest, fires, machines and music. Call it under the fade, before the first `update` on the
    /// new world. For Free Ride `LevelData::default()` will do.
    pub fn set_level(&mut self, world: &World, data: &LevelData) {
        stage(&mut self.tracker, world, data);
    }

    /// Swaps the level for a neighbouring section of the same mountain in mid-ride: neither the snow
    /// nor the wind is interrupted. Returns the previous ear, so that it can be dropped off to the
    /// side.
    pub fn relay(&mut self, mut ear: Ear) -> Ear {
        ear.0.carry_on(&self.tracker);
        std::mem::replace(&mut self.tracker, ear.0).into()
    }

    /// The previous level is gone and the new one is still being assembled: snow, wind and chase die down,
    /// the music plays on.
    pub fn leave(&mut self) {
        silence(&self.shared, &mut self.tracker);
    }

    /// Once per frame, from the game thread. Without a level `Actors::default()` will do.
    pub fn update(&mut self, fs: &FrameState, actors: &Actors, world: &World) {
        feed(&self.shared, &mut self.tracker, fs, actors, world, |_| ());
    }

    /// The rider and the conditions of the run. Call on every change; a level with its own world arrives
    /// through `set_level`.
    pub fn set_ride(&mut self, ride: &Ride) {
        self.tracker.ride = *ride;
        self.set_character(ride.hero);
    }

    /// Snowboard or skis.
    pub fn set_character(&mut self, who: Character) {
        self.tracker.cast.skier = who == Character::Skier;
    }

    /// The slide along a rail in this frame; `None` as soon as the rider is off it. Call before
    /// `update`.
    pub fn set_grind(&mut self, grind: Option<Grind>) {
        self.tracker.cast.rail = grind;
    }

    /// A one-off event of the run.
    pub fn cue(&mut self, cue: Cue) {
        // SAFETY: `&mut self`: only the owner of `Audio` writes.
        unsafe { self.shared.ring.push(Event::Cue(cue)) };
    }

    /// Volumes 0..1 as the slider shows them.
    pub fn set_volumes(&mut self, master: f32, music: f32, effects: f32) {
        volumes(&self.shared, master, music, effects);
    }

    /// Pause: the music goes under a filter, the effects die down, the menu is heard.
    pub fn set_paused(&mut self, paused: bool) {
        self.shared.paused.store(paused, Relaxed);
    }

    pub fn ui(&mut self, sound: UiSound) {
        // SAFETY: `&mut self`: only the owner of `Audio` writes.
        unsafe { self.shared.ring.push(Event::Ui(sound)) };
    }

    /// Fades out and closes the device (up to ~0.5 s). Call before quitting; calling it again is harmless.
    pub fn finish(&mut self) {
        self.shared.quit.store(true, Release);
        self.keeper.stop();
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Everything the sound remembers about the world: the forest by cells, fires, lamps. Assembled in
/// advance in any thread.
pub struct Ear(Tracker);
impl Ear {
    pub fn new(world: &World, data: &LevelData) -> Self {
        Self(Tracker::new(world, Some(data)))
    }
}
impl From<Tracker> for Ear {
    fn from(t: Tracker) -> Self {
        Self(t)
    }
}

fn stage(tracker: &mut Tracker, world: &World, data: &LevelData) {
    let (skier, ride) = (tracker.cast.skier, tracker.ride);
    *tracker = Tracker::new(world, Some(data));
    (tracker.cast.skier, tracker.ride) = (skier, ride);
}
fn feed(shared: &Shared, tracker: &mut Tracker, fs: &FrameState, actors: &Actors, world: &World, mut seen: impl FnMut(&Event)) {
    // SAFETY: only the owner of `Audio`/`Offline` has the tracker, so there is one writer.
    tracker.update(fs, actors, world, |e| {
        seen(&e);
        unsafe { shared.ring.push(e) }
    });
    unsafe { shared.ctl.write(tracker.ctl) };
}
fn silence(shared: &Shared, tracker: &mut Tracker) {
    let old = tracker.ctl;
    tracker.ctl = link::Controls { tod: old.tod, level: old.level, ski: old.ski, ..Default::default() };
    // SAFETY: one writer, as in `feed`.
    unsafe { shared.ctl.write(tracker.ctl) };
}
fn volumes(shared: &Shared, master: f32, music: f32, effects: f32) {
    // Squared: half of the slider sounds roughly like half the loudness.
    for (i, v) in [master, music, effects].into_iter().enumerate() {
        shared.set_volume(i, v * v);
    }
}
