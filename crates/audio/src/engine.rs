//! All the sound processing. The same code runs in the device and in the offline checks.
use crate::dsp::*;
use crate::hits::Hits;
use crate::ice::Ice;
use crate::link::*;
use crate::master::Master;
use crate::music::Music;
use crate::rail::Rail;
use crate::reverb::Room;
use crate::snow::Snow;
use crate::village::Village;
use crate::wild::Wild;
use crate::wind::Wind;
use std::sync::Arc;
use std::sync::atomic::Ordering::*;

/// Layers for listening separately.
pub mod layer {
    pub const SNOW: u32 = 1;
    pub const WIND: u32 = 2;
    pub const HITS: u32 = 4;
    pub const VILLAGE: u32 = 8;
    pub const MUSIC: u32 = 16;
    pub const ROOM: u32 = 32;
    pub const WILD: u32 = 64;
    pub const RAIL: u32 = 128;
    pub const ALL: u32 = !0;
}

pub struct Engine {
    shared: Arc<Shared>,
    ctl: Controls,
    pub layers: u32,
    snow: Snow,
    ice: Ice,
    wind: Wind,
    hits: Hits,
    pub village: Village,
    wild: Wild,
    rail: Rail,
    pub music: Music,
    room: Room,
    pub master: Master,
    g_music: Glide,
    g_fx: Glide,
    g_ui: Glide,
    g_all: Glide,
    /// Quieter near the avalanche, and almost silent when buried.
    duck: Glide,
    hush: Glide,
    /// A veil over the whole world: a dip in the ear's harshest band and a soft top.
    veil: [[Svf; 2]; 2],
    buried: f32,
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
            ice: Ice::new(),
            wind: Wind::new(),
            hits: Hits::new(),
            village: Village::new(),
            wild: Wild::new(),
            rail: Rail::new(),
            music: Music::new(seed),
            room: Room::new(),
            master: Master::new(),
            g_music: Glide::new(0.0, 0.25, 0.15),
            g_fx: Glide::new(0.0, 0.35, 0.16),
            g_ui: Glide::new(1.0, 0.05, 0.05),
            g_all: Glide::new(0.0, 0.10, 0.07),
            duck: Glide::new(1.0, 0.9, 0.35),
            hush: Glide::new(1.0, 0.55, 0.07),
            veil: [[Svf::new(3900.0, 0.5), Svf::new(9000.0, 0.6)]; 2],
            buried: 0.0,
            out: [[0.0; BLOCK]; 2],
            used: BLOCK,
        })
    }

    /// Fills a stereo buffer (left and right interleaved) of any length.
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
        // SAFETY: the engine lives in the only audio thread, which is also the only reader.
        let (ctl, paused) = unsafe {
            let ctl = sh.ctl.read();
            while let Some(e) = sh.ring.pop() {
                match e {
                    Event::Cue(q) => {
                        self.hits.chime(q, self.music.now, self.music.grid(0.5), self.music.grid(0.25));
                        if q == Cue::Caught {
                            // Nothing is heard under the snow; the bear lets go sooner.
                            self.buried = if ctl.slide > 0.0 { 2.6 } else { 1.3 };
                        }
                        self.music.cue(q);
                    }
                    Event::Rail { on, kind, s } => {
                        self.rail.touch(on, kind, ctl.rail_len, s);
                        self.hits.event(e);
                        self.music.touch(on);
                    }
                    _ => {
                        self.hits.event(e);
                        self.wild.event(e);
                    }
                }
            }
            (ctl, sh.paused.load(Relaxed))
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
        // The effects are muted: no point in computing them.
        if !g_fx.silent() {
            if on(layer::SNOW) {
                if c.ice > 0.0 {
                    // There is almost no snow on ice: only crumbs from under the edge remain.
                    let crumbs = Controls { ground: c.ground * (1.0 - 0.86 * c.ice), ..*c };
                    self.snow.run(&crumbs, [&mut l, &mut r], [&mut sl, &mut sr]);
                } else {
                    self.snow.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
                }
                self.ice.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
            if on(layer::WIND) {
                self.wind.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
            if on(layer::VILLAGE) {
                self.village.run(c, self.music.tonic, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
        }
        self.buried -= DT;
        let hush = self.hush.to(if self.buried > 0.0 { 0.0 } else { 1.0 });
        // Everything soft drowns under the avalanche; the avalanche itself and impacts remain.
        let mask = self.wild.slide.mask;
        let duck = self.duck.to(1.0 - 0.62 * mask.min(1.0));
        if !g_fx.silent() {
            for b in [&mut l, &mut r, &mut sl, &mut sr] {
                for (i, v) in b.iter_mut().enumerate() {
                    *v *= duck.at(i);
                }
            }
            if on(layer::WILD) {
                self.wild.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
            if on(layer::RAIL) {
                self.rail.run(c, [&mut l, &mut r], [&mut sl, &mut sr]);
            }
            for b in [&mut l, &mut r, &mut sl, &mut sr] {
                for (i, v) in b.iter_mut().enumerate() {
                    *v *= hush.at(i);
                }
            }
        }
        if on(layer::HITS) {
            self.hits.run(c, [&mut l, &mut r], [&mut sl, &mut sr], &mut ui);
        }
        if on(layer::ROOM) {
            self.room.run([&sl, &sr], [&mut l, &mut r], c.forest, c.village);
        }
        for (b, [dip, top]) in [&mut l, &mut r].into_iter().zip(&mut self.veil) {
            for v in b.iter_mut() {
                *v = top.lp(dip.bell(*v, 0.55));
            }
        }
        let g_music = self.g_music.to(if on(layer::MUSIC) { sh.volume(1) * (1.0 - 0.22 * mask.min(1.0)) } else { 0.0 });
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
