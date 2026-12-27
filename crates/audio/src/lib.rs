//! Звук и музыка «Последнего луча»: всё синтезируется на лету, ни одного файла с записью.
//!
//! Игровой поток раз в кадр кладёт снимок состояния (`Audio::update`), поток вывода забирает самый свежий
//! и считает звук блоками по 64 кадра. Между ними только атомики: ни блокировок, ни выделений.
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
    /// `None`, если в системе нет вывода звука. Устройство открывается в фоне и не задерживает запуск.
    pub fn new(world: &World) -> Option<Self> {
        if !device::available() {
            return None;
        }
        let shared = Arc::new(Shared::new());
        // Каждый запуск играет музыку по-своему.
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32);
        let engine = engine::Engine::new(shared.clone(), seed);
        let keeper = device::Keeper::start(engine, shared.clone())?;
        Some(Self { shared, tracker: Tracker::new(world, None), keeper })
    }

    /// Новый уровень: его лес, костры, техника и музыка. Вызывать под затемнением, до первого `update` на новом мире.
    /// Для свободного спуска подходит `LevelData::default()`.
    pub fn set_level(&mut self, world: &World, data: &LevelData) {
        stage(&mut self.tracker, world, data);
    }

    /// Подменить уровень соседним участком той же горы посреди езды: ни снег, ни ветер не прерываются.
    /// Возвращает прежний слух, чтобы уронить его в стороне.
    pub fn relay(&mut self, mut ear: Ear) -> Ear {
        ear.0.carry_on(&self.tracker);
        std::mem::replace(&mut self.tracker, ear.0).into()
    }

    /// Прежний уровень уже убран, а новый ещё собирается: снег, ветер и погоня стихают, музыка играет дальше.
    pub fn leave(&mut self) {
        silence(&self.shared, &mut self.tracker);
    }

    /// Раз в кадр, из игрового потока. Без уровня подходит `Actors::default()`.
    pub fn update(&mut self, fs: &FrameState, actors: &Actors, world: &World) {
        feed(&self.shared, &mut self.tracker, fs, actors, world, |_| ());
    }

    /// Герой и условия спуска. Звать при каждой их перемене; уровень со своим миром приходит через `set_level`.
    pub fn set_ride(&mut self, ride: &Ride) {
        self.tracker.ride = *ride;
        self.set_character(ride.hero);
    }

    /// Доска или лыжи.
    pub fn set_character(&mut self, who: Character) {
        self.tracker.cast.skier = who == Character::Skier;
    }

    /// Скольжение по перилам в этом кадре; `None`, как только райдер сошёл. Вызывать перед `update`.
    pub fn set_grind(&mut self, grind: Option<Grind>) {
        self.tracker.cast.rail = grind;
    }

    /// Разовое событие спуска.
    pub fn cue(&mut self, cue: Cue) {
        // SAFETY: `&mut self`: пишет только владелец `Audio`.
        unsafe { self.shared.ring.push(Event::Cue(cue)) };
    }

    /// Громкости 0..1 в том виде, в каком их показывает ползунок.
    pub fn set_volumes(&mut self, master: f32, music: f32, effects: f32) {
        volumes(&self.shared, master, music, effects);
    }

    /// Пауза: музыка уходит под фильтр, эффекты стихают, меню слышно.
    pub fn set_paused(&mut self, paused: bool) {
        self.shared.paused.store(paused, Relaxed);
    }

    pub fn ui(&mut self, sound: UiSound) {
        // SAFETY: `&mut self`: пишет только владелец `Audio`.
        unsafe { self.shared.ring.push(Event::Ui(sound)) };
    }

    /// Плавно затихнуть и закрыть устройство (до ~0.5 с). Вызывать перед выходом; повторный вызов безвреден.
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

/// Всё, что звук помнит о мире: лес по клеткам, костры, лампы. Собирается заранее в любом потоке.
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
    // SAFETY: трекер есть только у владельца `Audio`/`Offline`, поэтому писатель один.
    tracker.update(fs, actors, world, |e| {
        seen(&e);
        unsafe { shared.ring.push(e) }
    });
    unsafe { shared.ctl.write(tracker.ctl) };
}
fn silence(shared: &Shared, tracker: &mut Tracker) {
    let old = tracker.ctl;
    tracker.ctl = link::Controls { tod: old.tod, level: old.level, ski: old.ski, ..Default::default() };
    // SAFETY: писатель один, как и в `feed`.
    unsafe { shared.ctl.write(tracker.ctl) };
}
fn volumes(shared: &Shared, master: f32, music: f32, effects: f32) {
    // Квадрат: половина ползунка звучит примерно как половина громкости.
    for (i, v) in [master, music, effects].into_iter().enumerate() {
        shared.set_volume(i, v * v);
    }
}
