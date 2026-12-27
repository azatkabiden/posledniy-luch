//! The shared reverb: a feedback delay network with the character of a place.
use crate::dsp::*;

const N: usize = 8;
const LEN: [usize; N] = [1229, 1571, 1907, 2293, 2659, 3089, 3533, 4001];

struct Allpass {
    d: Delay,
    n: usize,
}
impl Allpass {
    fn new(n: usize) -> Self {
        Self { d: Delay::new(n + 1), n }
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let z = self.d.tap(self.n - 1);
        let v = x - 0.62 * z;
        self.d.push(v);
        z + 0.62 * v
    }
}

pub struct Fdn {
    lines: [Delay; N],
    damp: [Lp1; N],
    low: [Lp1; 2],
    gain: [f32; N],
    diff: [Allpass; 6],
    lfo: f32,
    wob: [f32; 2],
    t60: f32,
    cut: f32,
    scale: f32,
}
impl Fdn {
    pub fn new(scale: f32) -> Self {
        let mut s = Self {
            lines: LEN.map(|n| Delay::new((n as f32 * scale) as usize + 64)),
            damp: [Lp1::default(); N],
            low: [Lp1::hz(90.0); 2],
            gain: [0.0; N],
            diff: [142, 379, 107, 281, 191, 233].map(Allpass::new),
            lfo: 0.0,
            wob: [0.0; 2],
            t60: 0.0,
            cut: 0.0,
            scale,
        };
        s.set(1.5, 3000.0);
        s
    }
    /// The decay time and the frequency above which the tail dies out faster.
    pub fn set(&mut self, t60: f32, cut: f32) {
        if (t60 - self.t60).abs() < 0.004 && (cut - self.cut).abs() < 8.0 {
            return;
        }
        (self.t60, self.cut) = (t60, cut);
        for i in 0..N {
            self.gain[i] = (-6.908 * LEN[i] as f32 * self.scale / (t60 * SR)).exp();
            self.damp[i].set(cut);
        }
    }
    /// Adds the wet signal to `out`.
    pub fn run(&mut self, inp: [&Buf; 2], out: [&mut Buf; 2], wet: Ramp) {
        // Two lines drift slightly: the tail does not ring like metal at the same frequencies.
        self.lfo = (self.lfo + 0.31 * DT).fract();
        let next = [9.0 + 7.0 * sin_turn(self.lfo), 9.0 + 7.0 * sin_turn(self.lfo * 2.0 + 0.3)];
        let wob = [Ramp::line(self.wob[0], next[0]), Ramp::line(self.wob[1], next[1])];
        self.wob = next;
        let len = LEN.map(|n| (n as f32 * self.scale) as usize);
        let [ol, or] = out;
        for i in 0..BLOCK {
            let mut a = self.low[0].hp(inp[0][i]);
            let mut b = self.low[1].hp(inp[1][i]);
            for k in 0..3 {
                a = self.diff[k * 2].tick(a);
                b = self.diff[k * 2 + 1].tick(b);
            }
            let mut y = [0.0; N];
            for k in 0..N {
                y[k] = self.lines[k].tap(len[k]);
            }
            y[1] = self.lines[1].frac(len[1] as f32 + wob[0].at(i));
            y[6] = self.lines[6].frac(len[6] as f32 + wob[1].at(i));
            for k in 0..N {
                y[k] = self.damp[k].lp(y[k]) * self.gain[k];
            }
            let sum = y.iter().sum::<f32>() * 0.25;
            for k in 0..N {
                let x = if k & 1 == 0 { a } else { b };
                self.lines[k].push(x * 0.5 + y[k] - sum);
            }
            let w = wet.at(i);
            ol[i] += w * (y[0] - y[2] + y[4] - y[6] + 0.4 * (y[1] - y[5]));
            or[i] += w * (y[1] - y[3] + y[5] - y[7] + 0.4 * (y[2] - y[6]));
        }
    }
}

/// A place on the mountain: open space with an echo from the far slope, a dull forest, a village
/// street.
pub struct Room {
    fdn: Fdn,
    echo: Delay,
    echo_lp: [Lp1; 2],
    t60: Glide,
    cut: Glide,
    wet: Glide,
    far: Glide,
}
impl Room {
    pub fn new() -> Self {
        Self {
            fdn: Fdn::new(0.9),
            echo: Delay::new(40_000),
            echo_lp: [Lp1::hz(900.0), Lp1::hz(1100.0)],
            t60: Glide::new(2.4, 1.0, 1.0),
            cut: Glide::new(2500.0, 1.0, 1.0),
            wet: Glide::new(0.5, 1.0, 1.0),
            far: Glide::new(0.0, 1.0, 1.0),
        }
    }
    pub fn run(&mut self, send: [&Buf; 2], out: [&mut Buf; 2], forest: f32, village: f32) {
        let v = village.clamp(0.0, 1.0);
        let f = forest.clamp(0.0, 1.0) * (1.0 - v);
        let o = (1.0 - f - v).max(0.0);
        let t = self.t60.to(2.5 * o + 0.85 * f + 1.45 * v).end();
        let c = self.cut.to(2400.0 * o + 1700.0 * f + 3300.0 * v).end();
        let wet = self.wet.to(0.42 * o + 0.60 * f + 0.55 * v);
        let far = self.far.to(0.34 * o + 0.06 * v);
        self.fdn.set(t, c);
        let [ol, or] = out;
        for i in 0..BLOCK {
            let a = self.echo_lp[0].lp(self.echo.tap(18_911));
            let b = self.echo_lp[1].lp(self.echo.tap(31_013));
            self.echo.push(0.5 * (send[0][i] + send[1][i]) + 0.22 * b);
            let g = far.at(i);
            ol[i] += g * (a + 0.35 * b);
            or[i] += g * (b + 0.35 * a);
        }
        self.fdn.run(send, [ol, or], wet);
    }
}
