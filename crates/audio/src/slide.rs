//! The avalanche: a hum below hearing, the rumble of rolling blocks and the hiss of snow dust. It grows as it
//! nears and fills everything around.
use crate::dsp::*;
use crate::link::{Controls, SLIDE};

struct Ear {
    pink: Pink,
    deep: [Svf; 2],
    roll: [Svf; 3],
    mass: Svf,
    dust: Svf,
    far: Lp1,
    /// Blocks: envelopes of the hits in three bands.
    lump: [f32; 3],
    soft: [Lp1; 3],
    swell: Drift,
}
pub struct Slide {
    rng: Rng,
    ear: [Ear; 2],
    level: Glide,
    near: Glide,
    side: Glide,
    slow: [Drift; 2],
    /// How much the avalanche muffles the rest of the world now, 0..1.
    pub mask: f32,
}
impl Slide {
    pub fn new() -> Self {
        let ear = |s: u32| Ear {
            pink: Pink::default(),
            deep: [Svf::new(44.0, 1.1), Svf::new(66.0, 1.0)],
            roll: [Svf::new(92.0, 1.0), Svf::new(165.0, 1.1), Svf::new(290.0, 1.0)],
            mass: Svf::new(430.0, 0.55),
            dust: Svf::new(2400.0, 0.45),
            far: Lp1::hz(900.0),
            lump: [0.0; 3],
            soft: [Lp1::hz(26.0), Lp1::hz(38.0), Lp1::hz(55.0)],
            swell: Drift::new(s, 1.3),
        };
        Self { rng: Rng::new(311), ear: [ear(312), ear(313)], level: Glide::new(0.0, 0.8, 1.1), near: Glide::new(0.0, 0.5, 0.7), side: Glide::new(0.0, 0.4, 0.4), slow: [Drift::new(314, 0.35), Drift::new(315, 2.2)], mask: 0.0 }
    }
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let s = &c.src[SLIDE];
        // You hear the mass of snow itself in motion: an avalanche that has stopped is silent even
        // if it lies close by.
        let force = c.slide * step(0.5, 14.0, c.slide_speed);
        let near = self.near.to(s.gain * force).end();
        let level = self.level.to(force * (0.30 * s.gain.powf(0.6) + 0.70 * s.gain * (0.55 + 0.45 * c.slide_threat)));
        self.mask = level.end();
        if level.silent() {
            return;
        }
        let side = self.side.to(s.pan * 0.35).end();
        let slow = [self.slow[0].next(), self.slow[1].next()];
        let heave = (0.30 * slow[0] + 0.16 * slow[1]).exp();
        let rate = [5.0 + 7.0 * near, 9.0 + 14.0 * near, 14.0 + 30.0 * near].map(|r| r / SR);
        let fall = [0.16f32, 0.085, 0.045].map(|t| 1.0 - 1.0 / (t * SR));
        let mut g = [0.0; 2];
        for (n, e) in self.ear.iter_mut().enumerate() {
            let w = e.swell.next();
            e.roll[0].set(92.0 * (1.0 + 0.12 * w), 1.0);
            e.roll[2].set(290.0 * (1.0 - 0.15 * w), 1.0);
            e.mass.set(330.0 + 240.0 * near + 60.0 * w, 0.55);
            e.dust.set(1500.0 + 2100.0 * near, 0.45);
            // From afar the dust is not heard; right behind you it hisses, but without a harsh top.
            e.far.set(500.0 + 5200.0 * near * near);
            g[n] = (1.0 + if n == 0 { -side } else { side }) * heave;
        }
        let [ol, or] = out;
        let [sl, sr] = send;
        for i in 0..BLOCK {
            let m = self.rng.white();
            let a = level.at(i);
            for n in 0..2 {
                let w = 0.55 * m + 0.84 * self.rng.white();
                let e = &mut self.ear[n];
                let p = e.pink.tick(w);
                let mut roll = 0.0;
                for k in 0..3 {
                    if self.rng.unit() < rate[k] {
                        let u = self.rng.unit();
                        e.lump[k] += 0.5 + 2.2 * u * u * u;
                    }
                    e.lump[k] *= fall[k];
                    // The hit of a block is smoothed: the avalanche rolls rather than clicks.
                    let env = e.soft[k].lp(e.lump[k]);
                    roll += e.roll[k].bp(p) * (0.30 + env) * [1.5, 1.15, 0.8][k];
                }
                let deep = e.deep[0].bp(p) * 1.9 + e.deep[1].bp(p) * 1.5;
                let top = e.far.lp(e.mass.bp(p) * (0.5 + 0.35 * e.soft[1].z) + e.dust.bp(p) * 0.55 * near);
                let x = soft((deep + roll * 0.85 + top * 1.1) * 1.5 * a) * 0.118 * g[n];
                if n == 0 {
                    ol[i] += x;
                    sl[i] += x * 0.25;
                } else {
                    or[i] += x;
                    sr[i] += x * 0.25;
                }
            }
        }
    }
}
