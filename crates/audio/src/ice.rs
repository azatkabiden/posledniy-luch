//! Ice: the rustle of a smooth glide, the muffled ring of cracks under the board and the distant hum
//! of a big lake.
//!
//! Everything lives below 2.5 kHz: the ice is heard through its depth, not as glass right by the
//! ear.
use crate::dsp::*;
use crate::link::Controls;

/// Modes of an ice plate: inharmonic, short-lived. (Hz, decay s)
const PLATE: [(f32, f32); 5] = [(262.0, 0.50), (417.0, 0.42), (643.0, 0.32), (921.0, 0.22), (1310.0, 0.14)];

struct Ear {
    pink: Pink,
    hush: Svf,
    low: Svf,
    bite: Svf,
    dull: [Lp1; 2],
}

pub struct Ice {
    rng: Rng,
    ear: [Ear; 2],
    plate: [Modes<5>; 2],
    path: [Drift; 3],
    slow: [Drift; 3],
    on: Glide,
    /// How big the ice around is: the hum comes only after a few seconds on the ice.
    lake: Glide,
    g_hush: Glide,
    g_bite: Glide,
    g_hum: Glide,
    /// The lake "sings": a rare low call that quickly slides down.
    wait: f32,
    song: f32,
    hz: f32,
    force: f32,
    side: f32,
    turn: f32,
    drone: [Svf; 2],
}

impl Ice {
    pub fn new() -> Self {
        let ear = || Ear { pink: Pink::default(), hush: Svf::new(520.0, 0.7), low: Svf::new(210.0, 0.8), bite: Svf::new(1050.0, 1.1), dull: [Lp1::hz(2100.0), Lp1::hz(3000.0)] };
        let mut plate = [Modes::SILENT, Modes::SILENT];
        for (e, m) in plate.iter_mut().enumerate() {
            for (i, (f, t)) in PLATE.iter().enumerate() {
                m.tune(i, f * (1.0 + 0.004 * e as f32), *t);
            }
        }
        Self {
            rng: Rng::new(83),
            ear: [ear(), ear()],
            plate,
            path: [Drift::new(61, 1.0), Drift::new(62, 1.0), Drift::new(63, 1.0)],
            slow: [Drift::new(64, 0.17), Drift::new(65, 0.29), Drift::new(66, 0.11)],
            on: Glide::new(0.0, 0.06, 0.12),
            lake: Glide::new(0.0, 3.5, 1.6),
            g_hush: Glide::new(0.0, 0.05, 0.10),
            g_bite: Glide::new(0.0, 0.04, 0.10),
            g_hum: Glide::new(0.0, 0.40, 0.60),
            wait: 3.0,
            song: 0.0,
            hz: 0.0,
            force: 0.0,
            side: 0.0,
            turn: 0.0,
            drone: [Svf::new(74.0, 5.0), Svf::new(111.0, 6.0)],
        }
    }

    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let on = self.on.to(c.ice * c.ground);
        let lake = self.lake.to(c.ice).end();
        if on.silent() && lake < 1e-3 && self.song < 1e-4 {
            return;
        }
        let v = (c.speed / 17.0).min(1.8);
        let slip = (c.skid / 4.0).clamp(0.0, 1.4);
        let edge = (c.edge / 0.9).min(1.1);
        let ds = c.speed * DT;
        // Smooth ice hardly changes under the board, so the rustle breathes slowly instead of
        // crunching.
        let grain = 0.30 * self.path[0].advance(ds / 5.0) + 0.22 * self.path[1].advance(ds / 1.4) + 0.14 * self.path[2].advance(ds / 0.4);
        let slow: [f32; 3] = std::array::from_fn(|i| self.slow[i].next());
        let calm = if c.tumble > 0.5 { 0.4 } else { 1.0 };
        let hush = self.g_hush.to(calm * step(0.3, 4.0, c.speed) * v.powf(0.7) * (0.75 + 0.35 * edge) * grain.exp() * 0.42);
        let bite = self.g_bite.to(calm * (0.10 * edge * edge * v + 0.42 * slip) * (grain * 1.4).exp() * 0.42);
        let hum = self.g_hum.to(lake * (0.65 + 0.35 * slow[0]) * 0.55);
        for (n, e) in self.ear.iter_mut().enumerate() {
            e.hush.set((400.0 + 190.0 * v) * (1.0 + 0.10 * slow[n]), 0.65);
            e.bite.set((760.0 + 240.0 * v + 200.0 * edge) * (1.0 - 0.10 * slow[n]), 1.0);
        }
        self.drone[0].set(74.0 * (1.0 + 0.05 * slow[1]), 5.0);
        self.drone[1].set(111.0 * (1.0 + 0.04 * slow[2]), 6.0);

        // The edge crosses a crack: a dull "dzing" of the plate, more often at speed and in an arc.
        if self.rng.chance(c.ice * c.ground * (0.35 * v + 1.3 * slip * v.min(1.0)) * DT * 2.0) {
            let a = 0.0040 + 0.0085 * self.rng.unit().powi(2);
            let p = self.rng.white() * 0.6;
            for (m, g) in self.plate.iter_mut().zip([1.0 - p.max(0.0), 1.0 + p.min(0.0)]) {
                for (k, w) in [1.0, 0.9, 0.62, 0.36, 0.16].into_iter().enumerate() {
                    m.hit(k, a * g * w * (0.4 + 1.2 * self.rng.unit()));
                }
            }
        }
        self.wait -= DT * lake;
        if self.wait < 0.0 {
            self.wait = self.rng.range(5.0, 12.0);
            self.hz = self.rng.range(150.0, 230.0);
            self.force = self.rng.range(0.45, 1.0);
            self.side = self.rng.white() * 0.7;
            self.song = 1.0;
        }
        // A wave in thick ice: high frequencies arrive first, so the sound slides down.
        let fall = pole(0.55, 1.0 / SR);
        let fade = pole(0.75, 1.0 / SR);
        let (pl, pr) = pan(self.side);
        let [ol, or] = out;
        let [sl, sr] = send;
        for i in 0..BLOCK {
            let (m, a, b) = (self.rng.white(), self.rng.white(), self.rng.white());
            let w = [0.6 * m + 0.8 * a, 0.6 * m + 0.8 * b];
            let g = on.at(i);
            self.hz += (62.0 - self.hz) * fall;
            self.turn = (self.turn + self.hz / SR).fract();
            self.song -= self.song * fade;
            let rise = (1.0 - self.song) * 9.0;
            let call = sin_turn(self.turn) * self.song * rise.min(1.0) * self.force * lake * 0.075;
            let deep = (self.drone[0].bp(m) + 0.6 * self.drone[1].bp(m)) * hum.at(i) * 0.22;
            let far = [call * pl + deep, call * pr + deep];
            for (n, (o, s)) in [(&mut ol[i], &mut sl[i]), (&mut or[i], &mut sr[i])].into_iter().enumerate() {
                let e = &mut self.ear[n];
                let pink = e.pink.tick(w[n]);
                let x = (e.hush.bp(pink) + 0.7 * e.low.bp(pink)) * hush.at(i) + e.bite.bp(pink) * bite.at(i);
                let ring = self.plate[n].tick(0.0);
                let x = e.dull[0].lp(x + ring);
                let x = e.dull[1].lp(x) * 0.62;
                *o += x * g + far[n];
                *s += (x * 0.30 + ring * 0.25) * g + far[n] * 0.7;
            }
        }
    }
}
