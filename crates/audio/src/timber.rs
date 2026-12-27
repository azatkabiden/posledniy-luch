//! Wood in motion: falling pines and rolling logs.
use crate::dsp::*;
use crate::link::{Controls, LOGS, PINE_A};
use crate::spot::Spot;

/// One falling pine: the groan of the trunk, the crackle of fibres, the whistle of the crown.
struct Pine {
    rng: Rng,
    spot: Spot,
    phase: f32,
    pulse: f32,
    lp: Lp1,
    body: [Svf; 4],
    snap: [(Svf, f32, f32); 5],
    next: usize,
    crown: [Svf; 2],
    pink: Pink,
    tip: Glide,
    lean: Glide,
    wander: Drift,
}
impl Pine {
    fn new(seed: u32) -> Self {
        Self {
            rng: Rng::new(seed),
            spot: Spot::new(),
            phase: 0.0,
            pulse: 0.0,
            lp: Lp1::hz(1500.0),
            body: [Svf::new(168.0, 7.0), Svf::new(392.0, 8.0), Svf::new(710.0, 8.0), Svf::new(1180.0, 7.0)],
            snap: [(Svf::new(900.0, 1.6), 0.0, 0.99); 5],
            next: 0,
            crown: [Svf::new(420.0, 0.7), Svf::new(1500.0, 0.6)],
            pink: Pink::default(),
            tip: Glide::new(0.0, 0.05, 0.06),
            lean: Glide::new(0.0, 0.10, 0.30),
            wander: Drift::new(seed + 1, 2.4),
        }
    }
}

pub struct Timber {
    pines: [Pine; 2],
    rng: Rng,
    spot: Spot,
    wood: Modes<5>,
    turn: f32,
    rumble: [Lp1; 2],
    g: Glide,
}
impl Timber {
    pub fn new() -> Self {
        let mut wood = Modes::SILENT;
        for (i, (f, t)) in [(104.0, 0.12), (187.0, 0.10), (302.0, 0.07), (496.0, 0.045), (810.0, 0.03)].into_iter().enumerate() {
            wood.tune(i, f, t);
        }
        Self { pines: [Pine::new(321), Pine::new(331)], rng: Rng::new(341), spot: Spot::new(), wood, turn: 0.0, rumble: [Lp1::hz(700.0), Lp1::hz(1400.0)], g: Glide::new(0.0, 0.08, 0.25) }
    }
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let [ol, or] = out;
        let [sl, sr] = send;
        let mut x: Buf = [0.0; BLOCK];
        for (k, p) in self.pines.iter_mut().enumerate() {
            let s = &c.src[PINE_A + k];
            let tip = p.tip.to(c.tip[k]).end();
            let lean = p.lean.to(if c.tip[k] > 0.0 { 1.0 - 0.5 * c.lean_over[k] } else { 0.0 }).end();
            if tip < 1e-3 && !p.spot.audible(s) {
                continue;
            }
            let w = p.wander.next();
            // First the trunk groans, then the fibres tear more and more often, and in the end the
            // crown drowns out everything.
            let groan = lean * step(0.0, 0.5, tip) * (1.0 - step(5.0, 13.0, tip));
            let hz = 26.0 + 46.0 * step(0.1, 5.0, tip) + 9.0 * w;
            let rate = lean * (4.0 + 85.0 * step(0.3, 7.0, tip)) * (1.0 - step(9.0, 16.0, tip)) * DT;
            if tip > 0.05 && p.rng.chance(rate) {
                let u = p.rng.unit();
                let hz = p.rng.range(320.0, 1150.0) * (1.0 - 0.4 * u);
                let fall = 1.0 - 1.0 / (p.rng.range(0.0015, 0.007) * SR);
                let q = &mut p.snap[p.next];
                if q.1 < 0.01 {
                    q.0.set(hz, 1.7);
                    (q.1, q.2) = ((0.15 + 1.3 * u * u * u) * step(0.0, 4.0, tip).max(0.3), fall);
                    p.next = (p.next + 1) % p.snap.len();
                }
            }
            let whoosh = (tip / 14.0).min(1.5).powf(1.8);
            p.crown[0].set(230.0 + 34.0 * tip, 0.8);
            p.crown[1].set(900.0 + 95.0 * tip, 0.7);
            for o in &mut x {
                p.phase += hz / SR;
                if p.phase >= 1.0 {
                    p.phase -= 1.0 + 0.35 * p.rng.white();
                    p.pulse = 0.4 + 0.8 * p.rng.unit();
                }
                p.pulse *= 0.982;
                let white = p.rng.white();
                let e = p.lp.lp(p.pulse) * groan;
                let creak = p.body[0].bp(e) + 0.7 * p.body[1].bp(e) + 0.4 * p.body[2].bp(e) + 0.2 * p.body[3].bp(e);
                let mut snap = 0.0;
                for q in &mut p.snap {
                    snap += q.0.bp(white * q.1);
                    q.1 *= q.2;
                }
                let n = p.pink.tick(white);
                let crown = (p.crown[0].bp(n) + 0.36 * p.crown[1].bp(n)) * whoosh;
                *o = creak * 1.1 + snap * 0.8 + crown * 0.75;
            }
            p.spot.mix(&x, s, 0.85, 0.45, [&mut *ol, &mut *or], [&mut *sl, &mut *sr]);
        }
        // Logs: every turn beats the knots against the slope, and together it is a wooden rumble.
        let s = &c.src[LOGS];
        let crowd = c.logs.min(12.0).sqrt() * (c.log_speed / 9.0).min(1.5);
        let g = self.g.to(crowd);
        if g.silent() && !self.spot.audible(s) {
            return;
        }
        let rate = c.logs.min(12.0) * c.log_speed / 1.76 * 2.4 / SR;
        let mut hit = 0.0f32;
        for (i, o) in x.iter_mut().enumerate() {
            let w = self.rng.white();
            if self.rng.unit() < rate {
                let u = self.rng.unit();
                hit += 0.10 + 0.55 * u * u;
            }
            self.turn += (hit - self.turn) * 0.06;
            hit *= 0.94;
            let r = self.rumble[0].lp(w);
            let r = self.rumble[1].lp(r);
            *o = self.wood.tick((r * 0.010 + self.turn * 0.014) * g.at(i));
        }
        self.spot.mix(&x, s, 0.42, 0.35, [ol, or], [sl, sr]);
    }
}
