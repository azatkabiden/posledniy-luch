//! Звук и музыка «Последнего луча»: всё синтезируется на лету, ни одного файла с записью.
//!
//! Игровой поток раз в кадр кладёт снимок состояния (`Audio::update`), поток CoreAudio забирает самый свежий
//! и считает звук блоками по 64 кадра. Между ними только атомики: ни блокировок, ни выделений.
mod device;
mod dsp;
mod engine;
mod hits;
mod link;
mod master;
mod music;
pub mod offline;
mod reverb;
mod snow;
mod tracker;
mod village;
mod wind;

pub use link::UiSound;

use core3d::frame::FrameState;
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
        Some(Self { shared, tracker: Tracker::new(world), keeper })
    }

    /// Раз в кадр, из игрового потока.
    pub fn update(&mut self, fs: &FrameState, world: &World) {
        feed(&self.shared, &mut self.tracker, fs, world);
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

fn feed(shared: &Shared, tracker: &mut Tracker, fs: &FrameState, world: &World) {
    // SAFETY: трекер есть только у владельца `Audio`/`Offline`, поэтому писатель один.
    tracker.update(fs, world, |e| unsafe { shared.ring.push(e) });
    unsafe { shared.ctl.write(tracker.ctl) };
}
fn volumes(shared: &Shared, master: f32, music: f32, effects: f32) {
    // Квадрат: половина ползунка звучит примерно как половина громкости.
    for (i, v) in [master, music, effects].into_iter().enumerate() {
        shared.set_volume(i, v * v);
    }
}
