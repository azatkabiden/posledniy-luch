//! Everything alive and dangerous around the rider: the bear, pines, the avalanche, logs, machines,
//! fireworks.
use crate::beast::Beast;
use crate::dsp::*;
use crate::kit::{Kit, P, Place};
use crate::link::*;
use crate::machines::Machines;
use crate::slide::Slide;
use crate::timber::Timber;

pub struct Wild {
    kit: Kit,
    beast: Beast,
    pub slide: Slide,
    timber: Timber,
    machines: Machines,
    void: Buf,
}
impl Wild {
    pub fn new() -> Self {
        Self { kit: Kit::new(391, 18, 34, 26), beast: Beast::new(), slide: Slide::new(), timber: Timber::new(), machines: Machines::new(), void: [0.0; BLOCK] }
    }

    pub fn event(&mut self, e: Event) {
        let k = &mut self.kit;
        match e {
            Event::Step { paw, s, at } => {
                k.at = Place::of(&at);
                let j = k.vary(0.09);
                // The front paws are heavier: they take the weight in a gallop. The snow under them settles
                // and squeaks.
                let s = 0.28 * s * if paw < 2 { 1.0 } else { 0.78 };
                let side = if paw & 1 == 0 { -0.25 } else { 0.25 };
                k.thump(0.0, 88.0 * j, 37.0 * j, 0.62 * s, 0.24);
                k.puff(P { wait: 0.0, hz: 165.0 * j, slide: 0.6, q: 0.8, amp: 1.05 * s, rise: 0.005, fall: 0.17, grit: 0.0, pan: side * 0.5 });
                k.puff(P { wait: 0.010, hz: 620.0 * j, slide: 0.55, q: 0.7, amp: 0.46 * s, rise: 0.012, fall: 0.22, grit: 0.7, pan: side });
                k.at = Place::HERE;
                self.beast.stride(paw, s);
            }
            Event::Roar { s, at } => {
                self.beast.roar(s);
                k.at = Place::of(&at);
                k.thump(0.12, 58.0, 40.0, 0.22 * s, 0.9);
                k.at = Place::HERE;
            }
            Event::Snarl { s } => self.beast.snarl(s),
            Event::Crack { at } => {
                k.at = Place::of(&at).late(at.dist);
                // The butt of the trunk bursts: the first hit, and then the fibres tear more and
                // more often and louder.
                let mut t = 0.0;
                let mut gap = 0.26;
                for n in 0..8 {
                    let j = k.vary(0.22);
                    let a = if n == 0 { 0.85 } else { 0.28 + 0.09 * n as f32 };
                    let side = 0.2 * k.rng.white();
                    k.knock(t, [(212.0 * j, 0.10, 1.0), (487.0 * j, 0.07, 0.8), (860.0 * j, 0.045, 0.45), (1290.0 * j, 0.025, 0.16)], 0.30 * a, side, 0.5, false);
                    k.puff(P { wait: t, hz: 640.0 * j, slide: 0.5, q: 0.8, amp: 0.66 * a, rise: 0.004, fall: 0.045, grit: 0.0, pan: side });
                    if n == 0 {
                        k.thump(t, 118.0, 58.0, 0.34, 0.20);
                    }
                    t += gap * k.rng.range(0.7, 1.3);
                    gap *= 0.80;
                }
                k.at = Place::HERE;
            }
            Event::Timber { s, at } => {
                k.at = Place::of(&at).late(at.dist);
                k.thump(0.0, 82.0, 31.0, 1.05 * s, 0.75);
                k.thump(0.045, 122.0, 54.0, 0.50 * s, 0.34);
                k.puff(P { wait: 0.0, hz: 125.0, slide: 0.6, q: 0.7, amp: 1.7 * s, rise: 0.006, fall: 0.42, grit: 0.0, pan: 0.0 });
                k.puff(P { wait: 0.01, hz: 340.0, slide: 0.55, q: 0.6, amp: 1.0 * s, rise: 0.010, fall: 0.70, grit: 0.15, pan: 0.0 });
                k.knock(0.0, [(92.0, 0.24, 1.0), (171.0, 0.19, 0.8), (286.0, 0.13, 0.5), (455.0, 0.08, 0.25)], 0.42 * s, 0.0, 0.5, false);
                // Branches break under the trunk.
                for _ in 0..6 {
                    let (t, j, side) = (k.rng.range(0.02, 0.34), k.vary(0.35), 0.7 * k.rng.white());
                    let a = s * k.rng.range(0.25, 0.8);
                    k.knock(t, [(530.0 * j, 0.045, 1.0), (890.0 * j, 0.035, 0.5), (1320.0 * j, 0.02, 0.15), (310.0 * j, 0.05, 0.5)], 0.14 * a, side, 0.4, false);
                    k.puff(P { wait: t, hz: 720.0 * j, slide: 0.6, q: 0.8, amp: 0.38 * a, rise: 0.004, fall: 0.05, grit: 0.0, pan: side });
                }
                // The snow cloud takes another couple of seconds to settle.
                for (t, hz, a, f, p) in [(0.05, 760.0, 0.66, 1.5, -0.6), (0.08, 900.0, 0.62, 1.7, 0.6), (0.45, 520.0, 0.42, 1.3, -0.3), (0.85, 460.0, 0.32, 1.2, 0.35), (1.35, 420.0, 0.20, 1.0, 0.0), (0.12, 1500.0, 0.09, 1.9, 0.0)] {
                    k.puff(P { wait: t, hz, slide: 0.6, q: 0.6, amp: a * s, rise: 0.10, fall: f, grit: 0.45, pan: p });
                }
                k.at = Place::HERE;
            }
            Event::Slab { at } => {
                k.at = Place::of(&at).late(at.dist);
                // The dry clap of a crack, and then the whole slope settles.
                k.knock(0.0, [(148.0, 0.20, 1.0), (263.0, 0.15, 0.7), (452.0, 0.09, 0.45), (790.0, 0.05, 0.2)], 0.95, 0.0, 1.2, false);
                k.puff(P { wait: 0.0, hz: 620.0, slide: 0.3, q: 0.6, amp: 2.2, rise: 0.003, fall: 0.35, grit: 0.0, pan: 0.0 });
                k.thump(0.03, 74.0, 27.0, 1.5, 1.4);
                k.thump(0.42, 58.0, 25.0, 1.1, 1.8);
                k.puff(P { wait: 0.35, hz: 190.0, slide: 0.6, q: 0.6, amp: 2.4, rise: 0.35, fall: 1.9, grit: 0.0, pan: -0.3 });
                k.puff(P { wait: 0.45, hz: 230.0, slide: 0.6, q: 0.6, amp: 2.2, rise: 0.40, fall: 2.1, grit: 0.0, pan: 0.3 });
                k.at = Place::HERE;
            }
            Event::Log { s, at } => {
                k.at = Place::of(&at);
                let (j, side) = (k.vary(0.16), 0.5 * k.rng.white());
                k.thump(0.0, 116.0 * j, 57.0 * j, 0.09 * s, 0.17);
                k.knock(0.0, [(139.0 * j, 0.17, 1.0), (251.0 * j, 0.13, 0.85), (418.0 * j, 0.09, 0.55), (702.0 * j, 0.05, 0.28)], 0.065 * s, side, 0.4, false);
                k.puff(P { wait: 0.0, hz: 480.0 * j, slide: 0.6, q: 0.7, amp: 0.30 * s, rise: 0.004, fall: 0.12, grit: 0.3, pan: side });
                k.at = Place::HERE;
            }
            Event::Shell { up, kind, at } => {
                k.at = Place::of(&at).late(at.dist);
                let j = k.vary(0.12);
                if up {
                    k.thump(0.0, 96.0 * j, 52.0 * j, 0.34, 0.16);
                    k.puff(P { wait: 0.02, hz: 900.0 * j, slide: 2.4, q: 1.6, amp: 0.16, rise: 0.10, fall: 1.1, grit: 0.25, pan: 0.0 });
                    k.at = Place::HERE;
                    return;
                }
                let big: f32 = if kind == 2 { 1.15 } else { 0.62 };
                // A burst far up in the sky: a soft "boom" without a click, then the mountains
                // repeat it.
                k.thump(0.0, 98.0 * j / big.max(0.8), 38.0 * j, 0.85 * big, 0.55 * big);
                k.puff(P { wait: 0.0, hz: 210.0 * j / big.max(0.8), slide: 0.5, q: 0.6, amp: 1.7 * big, rise: 0.003, fall: 0.38, grit: 0.0, pan: 0.0 });
                k.puff(P { wait: 0.004, hz: 720.0 * j, slide: 0.4, q: 0.6, amp: 0.55 * big, rise: 0.004, fall: 0.30, grit: 0.0, pan: 0.0 });
                if kind == 1 {
                    // Golden rain crackles as it dies out.
                    for _ in 0..7 {
                        let (t, u) = (0.35 + 1.4 * k.rng.unit().powf(0.8), k.vary(0.35));
                        let side = 0.8 * k.rng.white();
                        k.puff(P { wait: t, hz: 1050.0 * u, slide: 0.6, q: 1.0, amp: 0.42 * (1.8 - t).max(0.2), rise: 0.004, fall: 0.045, grit: 0.0, pan: side });
                    }
                    k.puff(P { wait: 0.3, hz: 1300.0, slide: 0.7, q: 0.6, amp: 0.13, rise: 0.25, fall: 1.4, grit: 0.85, pan: 0.0 });
                }
                k.at = Place::HERE;
            }
            _ => {}
        }
    }

    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let [ol, or] = out;
        let [sl, sr] = send;
        self.beast.run(c, [&mut *ol, &mut *or], [&mut *sl, &mut *sr]);
        self.slide.run(c, [&mut *ol, &mut *or], [&mut *sl, &mut *sr]);
        self.timber.run(c, [&mut *ol, &mut *or], [&mut *sl, &mut *sr]);
        self.machines.run(c, [&mut *ol, &mut *or], [&mut *sl, &mut *sr]);
        self.kit.run([ol, or], [sl, sr], &mut self.void);
    }
}
