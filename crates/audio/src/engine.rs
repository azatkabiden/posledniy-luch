//! Вся обработка звука. Один и тот же код работает в устройстве и в офлайн-проверке.
use crate::dsp::*;
use crate::hits::Hits;
use crate::link::*;
use crate::master::Master;
use crate::music::Music;
use crate::reverb::Room;
use crate::snow::Snow;
use crate::village::Village;
use crate::wind::Wind;
use std::sync::Arc;
use std::sync::atomic::Ordering::*;

/// Слои для прослушивания по отдельности.
pub mod layer {
    pub const SNOW: u32 = 1;
    pub const WIND: u32 = 2;
    pub const HITS: u32 = 4;
    pub const VILLAGE: u32 = 8;
    pub const MUSIC: u32 = 16;
    pub const ROOM: u32 = 32;
    pub const ALL: u32 = !0;
}

pub struct Engine {
    shared: Arc<Shared>,
    ctl: Controls,
    pub layers: u32,
    snow: Snow,
    wind: Wind,
    hits: Hits,
    pub village: Village,
    pub music: Music,
    room: Room,
    pub master: Master,
    g_music: Glide,
    g_fx: Glide,
    g_ui: Glide,
    g_all: Glide,
    out: [Buf; 2],
    used: usize,
}

impl Engine {
    pub fn new(shared: Arc<Shared>, seed: u32) -> Box<Self> {
        Box::new(Self {
            shared,
            ctl: Controls::default(),
            layers: layer::ALL,
            snow: Snow::new(),
            wind: Wind::new(),
            hits: Hits::new(),
            village: Village::new(),
            music: Music::new(seed),
            room: Room::new(),
            master: Master::new(),
            g_music: Glide::new(0.0, 0.25, 0.15),
            g_fx: Glide::new(0.0, 0.35, 0.16),
            g_ui: Glide::new(1.0, 0.05, 0.05),
            g_all: Glide::new(0.0, 0.10, 0.07),
            out: [[0.0; BLOCK]; 2],
            used: BLOCK,
        })
    }

    /// Заполнить стерео-буфер (левый, правый вперемежку) любой длины.
    pub fn render(&mut self, out: &mut [f32]) {
        flush_denormals();
        for f in out.chunks_exact_mut(2) {
            if self.used >= BLOCK {
                self.block();
                self.used = 0;
            }
            f[0] = self.out[0][self.used];
            f[1] = self.out[1][self.used];
            self.used += 1;
        }
    }

    fn block(&mut self) {
        let sh = &self.shared;
        // SAFETY: движок живёт в единственном потоке звука, он же единственный читатель.
        let (ctl, paused) = unsafe {
            while let Some(e) = sh.ring.pop() {
                self.hits.event(e);
            }
            (sh.ctl.read(), sh.paused.load(Relaxed))
        };
        self.ctl = ctl;
        let quit = sh.quit.load(Relaxed);
        let c = &self.ctl;
        let on = |l: u32| self.layers & l != 0;
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        let (mut sl, mut sr) = ([0.0; BLOCK], [0.0; BLOCK]);
        let (mut ml, mut mr) = ([0.0; BLOCK], [0.0; BLOCK]);
        let mut ui = [0.0; BLOCK];

        self.music.run(c, paused, [&mut ml, &mut mr]);
        let g_fx = self.g_fx.to(if paused { 0.0 } else { sh.volume(2) });
        // Эффекты заглушены: считать их незачем.
        if !g_fx.silent() {
            if on(layer::SNOW) {
                self.snow.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
            if on(layer::WIND) {
                self.wind.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
            if on(layer::VILLAGE) {
                self.village.run(c, self.music.tonic, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
        }
        if on(layer::HITS) {
            self.hits.run(c, [&mut l, &mut r], [&mut sl, &mut sr], &mut ui);
        }
        if on(layer::ROOM) {
            self.room.run([&sl, &sr], [&mut l, &mut r], c.forest, c.village);
        }
        let g_music = self.g_music.to(if on(layer::MUSIC) { sh.volume(1) } else { 0.0 });
        let g_ui = self.g_ui.to(sh.volume(2));
        let g_all = self.g_all.to(if quit { 0.0 } else { sh.volume(0) });
        for i in 0..BLOCK {
            let (e, m, u, a) = (g_fx.at(i), g_music.at(i), ui[i] * g_ui.at(i), g_all.at(i));
            self.out[0][i] = (l[i] * e + ml[i] * m + u) * a;
            self.out[1][i] = (r[i] * e + mr[i] * m + u) * a;
        }
        let [ol, or] = &mut self.out;
        self.master.run(ol, or);
        sh.beats.fetch_add(1, Relaxed);
        if quit && self.g_all.v < 1e-3 {
            sh.quiet.store(true, Release);
        }
    }
}
