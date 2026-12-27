//! Rails: a steel pipe, a box, a log, a roof ridge.
//!
//! A sliding edge does not ring: what you hear is a warm rustle and the low hum of the hollow pipe under
//! it. The modes are wide and heavily damped by the rider, the top is cut, the entry is soft. The longer
//! the pipe, the lower the hum.
use crate::dsp::*;
use crate::link::Controls;

const STEEL: usize = 0;
const EDGE: usize = 3;

/// The voice of one kind (`RailKind` in order: steel, box, log, ridge): hum bands (Hz, Q, strength), rustle (Hz,
/// strength), the lid on top, Hz.
struct Tone {
    hum: [(f32, f32, f32); 3],
    hush: (f32, f32),
    lid: f32,
    /// Metres between welds, knots or boards, and the strength of the push.
    seam: (f32, f32),
    /// Roughness 0..1.
    rough: f32,
    gain: f32,
}
const TONES: [Tone; 4] = [
    Tone { hum: [(168.0, 6.0, 1.0), (271.0, 5.0, 0.95), (402.0, 4.0, 0.60)], hush: (640.0, 0.42), lid: 1300.0, seam: (2.4, 0.35), rough: 0.35, gain: 0.90 },
    Tone { hum: [(124.0, 2.6, 0.9), (196.0, 2.4, 1.0), (290.0, 2.0, 0.55)], hush: (420.0, 0.45), lid: 780.0, seam: (3.0, 0.20), rough: 0.20, gain: 0.68 },
    Tone { hum: [(142.0, 3.2, 0.7), (233.0, 3.0, 1.0), (365.0, 2.6, 0.80)], hush: (560.0, 0.50), lid: 1050.0, seam: (0.62, 1.60), rough: 1.0, gain: 0.58 },
    Tone { hum: [(158.0, 2.6, 0.7), (248.0, 2.4, 0.9), (386.0, 2.0, 0.60)], hush: (480.0, 0.40), lid: 950.0, seam: (0.34, 0.60), rough: 0.70, gain: 0.72 },
];

pub struct Rail {
    rng: Rng,
    pink: Pink,
    g: Glide,
    v: Glide,
    side: Glide,
    /// Which voice is tuned now.
    kind: usize,
    len: f32,
    hum: [Svf; 3],
    hush: [Svf; 2],
    lid: [Svf; 2],
    low: Lp1,
    /// A push at a joint: smoothed, without a hit.
    bump: f32,
    push: f32,
    shove: f32,
    rub: f32,
    /// Below a hundred hertz there is only the wind and the music.
    thin: [Lp1; 2],
    wander: [Drift; 2],
}
impl Rail {
    pub fn new() -> Self {
        Self {
            rng: Rng::new(381),
            pink: Pink::default(),
            g: Glide::new(0.0, 0.070, 0.090),
            v: Glide::new(0.0, 0.08, 0.10),
            side: Glide::new(0.0, 0.12, 0.12),
            kind: STEEL,
            len: 10.0,
            hum: [Svf::new(132.0, 3.0), Svf::new(214.0, 2.6), Svf::new(345.0, 2.2)],
            hush: [Svf::new(520.0, 0.5); 2],
            lid: [Svf::new(1100.0, 0.55); 2],
            low: Lp1::hz(500.0),
            bump: 0.0,
            push: 0.0,
            shove: 0.0,
            rub: 0.5,
            thin: [Lp1::hz(120.0); 2],
            wander: [Drift::new(382, 2.2), Drift::new(383, 7.0)],
        }
    }
    pub fn touch(&mut self, on: bool, kind: u8, len: f32, s: f32) {
        if on {
            (self.kind, self.len) = ((kind as usize).min(EDGE), len.clamp(3.0, 40.0));
        }
        // The pipe shudders under the rider: one dull push of the hum.
        self.shove += (0.5 + 0.5 * s) * if on { 1.0 } else { 0.45 };
    }
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let v = self.v.to(if c.grind { c.rail_speed } else { self.v.v }).end();
        let vn = (v / 11.0).min(1.6);
        let side = self.side.to(c.rail_side).end();
        let g = self.g.to(if c.grind { step(0.2, 3.0, v) * (0.40 + 0.60 * vn) } else { 0.0 });
        if g.silent() && self.shove < 1e-4 && self.push < 1e-4 {
            return;
        }
        if c.grind {
            self.kind = (c.rail as usize).min(EDGE);
            self.len = c.rail_len.clamp(3.0, 40.0);
        }
        let t = &TONES[self.kind];
        let w = [self.wander[0].next(), self.wander[1].next()];
        // Length shifts the hum by no more than a fourth, and the place on the pipe sways it
        // slightly.
        let size = (9.0 / self.len).powf(0.28).clamp(0.72, 1.30) * (1.0 + 0.05 * (c.rail_at - 0.5) + 0.02 * w[0]);
        for (f, h) in self.hum.iter_mut().zip(t.hum) {
            f.set(h.0 * size, h.1);
        }
        let hush = t.hush.0 * (0.85 + 0.30 * vn) * (1.0 + 0.08 * w[0]);
        self.hush[0].set(hush, 0.45);
        self.hush[1].set(hush * 1.12, 0.45);
        // Sideways the board rustles slightly brighter, along the rail duller.
        let lid = t.lid * (0.80 + 0.22 * vn + 0.15 * side);
        self.lid[0].set(lid, 0.55);
        self.lid[1].set(lid, 0.55);
        let grip = 1.0 - t.rough * 0.32 * (0.5 + 0.5 * w[1]);
        let seam = v / t.seam.0 / SR;
        let [ol, or] = out;
        let [sl, sr] = send;
        for i in 0..BLOCK {
            let n = self.rng.white();
            let p = self.pink.tick(n);
            let q = self.pink_side(n);
            self.bump += seam;
            if self.bump >= 1.0 {
                self.bump -= 1.0 + 0.35 * self.rng.white();
                self.push += t.seam.1 * (0.4 + 0.6 * self.rng.unit());
            }
            self.push *= 0.9988;
            self.shove *= 0.99955;
            // The envelopes of the pushes are smoothed: the board rolls over a joint instead of
            // banging into it.
            self.rub += ((self.push + 0.9 * self.shove).min(2.0) - self.rub) * 0.006;
            let a = g.at(i) * grip * t.gain;
            let drive = p * (a * (0.62 + 0.75 * self.rub) + 0.55 * self.rub * self.shove.min(1.0));
            let mut hum = 0.0;
            for (f, h) in self.hum.iter_mut().zip(t.hum) {
                hum += f.bp(drive) * h.2;
            }
            let air = t.hush.1 * a * (0.75 + 0.35 * self.rub);
            let (x, y) = (hum + self.hush[0].bp(p) * air, hum + self.hush[1].bp(q) * air);
            let (x, y) = (self.thin[0].hp(x), self.thin[1].hp(y));
            let (x, y) = (self.lid[0].lp(x) * 0.25, self.lid[1].lp(y) * 0.25);
            ol[i] += x;
            or[i] += y;
            sl[i] += x * 0.22;
            sr[i] += y * 0.22;
        }
    }
    /// The second channel of the rustle: the same noise, but phase-shifted, otherwise the rail
    /// hangs in the middle of the head.
    #[inline(always)]
    fn pink_side(&mut self, n: f32) -> f32 {
        let l = self.low.lp(self.rng.white() * 1.6 + n * 0.4);
        l * 1.2
    }
}
