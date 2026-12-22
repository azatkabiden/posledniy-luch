//! Тот же движок без устройства: для рендера в файл, замеров и тестов.
use crate::engine::Engine;
pub use crate::engine::layer;
use crate::cast::Grind;
use crate::link::{Cue, Event, Shared, UiSound};
pub use crate::music::Played;
pub use crate::music::voices::Inst;
use crate::tracker::Tracker;
use core3d::actors::Actors;
use core3d::frame::FrameState;
use core3d::level::{Character, LevelData};
use core3d::scene::World;
use std::sync::Arc;
use std::sync::atomic::Ordering::*;

pub const RATE: usize = 48_000;

pub struct Offline {
    shared: Arc<Shared>,
    tracker: Tracker,
    engine: Box<Engine>,
    /// Журнал разовых событий (время игры, что случилось); ведётся, если положить сюда пустой список.
    pub events: Option<Vec<(f32, String)>>,
}
impl Offline {
    pub fn new(world: &World, seed: u32) -> Self {
        let shared = Arc::new(Shared::new());
        Self { engine: Engine::new(shared.clone(), seed), tracker: Tracker::new(world, None), shared, events: None }
    }
    pub fn set_level(&mut self, world: &World, data: &LevelData) {
        crate::stage(&mut self.tracker, world, data);
    }
    pub fn leave(&mut self) {
        crate::silence(&self.shared, &mut self.tracker);
    }
    pub fn set_character(&mut self, who: Character) {
        self.tracker.cast.skier = who == Character::Skier;
    }
    pub fn set_grind(&mut self, grind: Option<Grind>) {
        self.tracker.cast.rail = grind;
    }
    pub fn cue(&mut self, cue: Cue) {
        // SAFETY: владелец один, поток один.
        unsafe { self.shared.ring.push(Event::Cue(cue)) };
    }
    pub fn update(&mut self, fs: &FrameState, actors: &Actors, world: &World) {
        let log = &mut self.events;
        crate::feed(&self.shared, &mut self.tracker, fs, actors, world, |e| {
            if let Some(l) = log {
                l.push((fs.time, format!("{e:?}")));
            }
        });
    }
    /// Стерео вперемежку, 48 кГц.
    pub fn render(&mut self, out: &mut [f32]) {
        self.engine.render(out);
    }
    pub fn set_layers(&mut self, layers: u32) {
        self.engine.layers = layers;
    }
    /// Какие источники деревни звучат (биты по порядку: костёр, камин, колокол, фонари ×2, подъёмник ×2, гул, ручей).
    pub fn set_sources(&mut self, mask: u32) {
        self.engine.village.mask = mask;
    }
    pub fn set_volumes(&mut self, master: f32, music: f32, effects: f32) {
        crate::volumes(&self.shared, master, music, effects);
    }
    pub fn set_paused(&mut self, p: bool) {
        self.shared.paused.store(p, Relaxed);
    }
    pub fn ui(&mut self, s: UiSound) {
        // SAFETY: владелец один, поток один.
        unsafe { self.shared.ring.push(Event::Ui(s)) };
    }
    /// Начать журнал сыгранных нот.
    pub fn record_notes(&mut self, capacity: usize) {
        self.engine.music.log = Vec::with_capacity(capacity);
    }
    pub fn notes(&self) -> &[Played] {
        &self.engine.music.log
    }
    /// Самое сильное снижение громкости лимитером с начала.
    pub fn limiter_floor(&self) -> f32 {
        self.engine.master.lowest
    }
    pub fn trace(&self) -> String {
        format!("{:?}", self.tracker.ctl)
    }
}

/// Одна нота одного инструмента без эффектов: для проверки строя и тембра.
pub fn instrument(inst: Inst, midi: u8, vel: f32, dur: f32, secs: f32) -> Vec<f32> {
    use crate::dsp::{BLOCK, SR};
    use crate::music::voices::{Band, Mix};
    let one = Mix { pad: 1.0, piano: 1.0, pluck: 1.0, kalimba: 1.0, keys: 1.0, bass: 1.0, drum: 1.0, pad_cut: 900.0 };
    let mut band = Box::new(Band::new());
    let mut out = Vec::new();
    // Громкости слоёв открываются плавно, поэтому сначала дать им дойти до единицы.
    let warm = 8 * (SR as usize / BLOCK);
    for b in 0..warm + (secs * SR) as usize / BLOCK {
        if b == warm {
            band.note(inst, midi, vel, dur);
        }
        let [mut l, mut r, mut dl, mut dr, mut sl, mut sr, mut ping] = [[0.0; BLOCK]; 7];
        band.run(&one, [&mut l, &mut r], [&mut dl, &mut dr], [&mut sl, &mut sr], &mut ping);
        for i in 0..BLOCK {
            l[i] += dl[i];
            r[i] += dr[i];
        }
        if b >= warm {
            out.extend(l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]));
        }
    }
    out
}
