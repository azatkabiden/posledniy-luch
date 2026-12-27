//! A kit of building blocks for one-off sounds: a low thump, a puff of noise, a knock. Voices come from a
//! ready pool.
use crate::dsp::*;
use crate::link::Source;

/// A low thump: a sine that quickly slides down.
#[derive(Clone, Copy, Default)]
struct Thump {
    wait: u32,
    phase: f32,
    lo: f32,
    span: f32,
    fall: f32,
    env: f32,
    decay: f32,
    att: f32,
    pan: (f32, f32),
    send: f32,
}
/// A puff of noise with an attack, a decay and a creeping frequency.
#[derive(Clone, Copy, Default)]
struct Puff {
    wait: u32,
    f: Svf,
    hz: f32,
    slide: f32,
    q: f32,
    amp: f32,
    rise: f32,
    fall: f32,
    /// Attack 0→1, then decay.
    a: f32,
    d: f32,
    /// Graininess: 0 is steady noise, 1 is crumbs.
    grit: f32,
    g: f32,
    pan: (f32, f32),
    send: f32,
    on: bool,
}
#[derive(Clone, Copy)]
struct Knock {
    wait: u32,
    m: Modes<4>,
    amp: [f32; 4],
    pan: (f32, f32),
    send: f32,
    ui: bool,
    on: bool,
    /// A soft pad: the first milliseconds of the impact are smoothed.
    att: f32,
}

/// Where and how far away the next building blocks sound.
#[derive(Clone, Copy)]
pub struct Place {
    gain: f32,
    pan: f32,
    /// How widely the parts of one sound spread.
    spread: f32,
    /// Air eats the top, Hz.
    cut: f32,
    wet: f32,
    delay: f32,
}
impl Place {
    /// Right at the rider.
    pub const HERE: Self = Self { gain: 1.0, pan: 0.0, spread: 1.0, cut: 40_000.0, wet: 1.0, delay: 0.0 };
    pub fn of(s: &Source) -> Self {
        Self {
            gain: s.gain,
            pan: s.pan * 0.85,
            spread: 1.0 / (1.0 + s.dist / 14.0),
            cut: 14_000.0 / (1.0 + s.dist / 70.0) * (1.0 - 0.45 * s.rear),
            // Reflected sound fades with distance more slowly than direct sound.
            wet: s.gain.max(1e-3).powf(-0.35).min(5.0),
            delay: 0.0,
        }
    }
    /// Sound reaches the ear at 340 m/s: what is near seems instant, what is far lags noticeably.
    pub fn late(self, dist: f32) -> Self {
        Self { delay: self.delay + dist / 340.0, ..self }
    }
    fn air(&self, hz: f32) -> f32 {
        self.gain / (1.0 + (hz / self.cut).powi(2)).sqrt()
    }
}

pub struct P {
    pub wait: f32,
    pub hz: f32,
    pub slide: f32,
    pub q: f32,
    pub amp: f32,
    pub rise: f32,
    pub fall: f32,
    pub grit: f32,
    pub pan: f32,
}

pub struct Kit {
    pub rng: Rng,
    pub at: Place,
    thumps: Vec<Thump>,
    puffs: Vec<Puff>,
    knocks: Vec<Knock>,
}
impl Kit {
    pub fn new(seed: u32, thumps: usize, puffs: usize, knocks: usize) -> Self {
        let k = Knock { wait: 0, m: Modes::SILENT, amp: [0.0; 4], pan: (0.7, 0.7), send: 0.0, ui: false, on: false, att: 0.0 };
        Self { rng: Rng::new(seed), at: Place::HERE, thumps: vec![Thump::default(); thumps], puffs: vec![Puff::default(); puffs], knocks: vec![k; knocks] }
    }
    /// A multiplier around one: two equal hits in a row give the machine away.
    pub fn vary(&mut self, x: f32) -> f32 {
        1.0 + x * self.rng.white()
    }
    fn blocks(&self, t: f32) -> u32 {
        ((t + self.at.delay) / DT) as u32
    }
    // If all voices are busy, the new sound is skipped: cutting off one that is playing means a
    // click.
    pub fn thump(&mut self, wait: f32, hi: f32, lo: f32, amp: f32, t60: f32) {
        let (wait, at) = (self.blocks(wait), self.at);
        let amp = amp * at.gain;
        if amp > 1e-4
            && let Some(t) = self.thumps.iter_mut().find(|t| t.env == 0.0)
        {
            // Bass hardly shows its side. The √2 multiplier: a hit in the centre sounds at full
            // strength.
            let (l, r) = pan(at.pan * 0.6);
            *t = Thump { wait, phase: 0.0, lo, span: hi - lo, fall: 1.0 - 1.0 / (0.030 * SR), env: amp, decay: (-6.908 / (t60 * SR)).exp(), att: 0.0, pan: (l * 1.414, r * 1.414), send: 0.12 * at.wet };
        }
    }
    pub fn puff(&mut self, p: P) {
        let (wait, at) = (self.blocks(p.wait), self.at);
        let amp = p.amp * at.air(p.hz);
        if amp > 1e-4
            && let Some(b) = self.puffs.iter_mut().find(|b| !b.on)
        {
            *b = Puff {
                wait, f: Svf::new(p.hz, p.q), hz: p.hz, slide: (p.slide.max(0.05).ln() * DT / p.fall.max(0.02)).exp(), q: p.q, amp,
                rise: 1.0 / (p.rise.max(0.002) * SR), fall: (-6.908 / (p.fall * SR)).exp(), a: 0.0, d: 1.0, grit: p.grit, g: 0.0, pan: pan(p.pan * at.spread + at.pan), send: 0.22 * at.wet, on: true,
            };
        }
    }
    pub fn knock(&mut self, wait: f32, modes: [(f32, f32, f32); 4], amp: f32, side: f32, send: f32, ui: bool) {
        let (wait, at) = (self.blocks(wait), self.at);
        if amp * at.gain > 1e-5
            && let Some(k) = self.knocks.iter_mut().find(|k| !k.on)
        {
            (k.m, k.att) = (Modes::SILENT, 0.0);
            for (i, (hz, t60, a)) in modes.into_iter().enumerate() {
                k.m.tune(i, hz, t60);
                k.amp[i] = a * amp * at.air(hz);
            }
            (k.wait, k.pan, k.send, k.ui, k.on) = (wait.max(1), pan(side * at.spread + at.pan), send * at.wet, ui, true);
        }
    }

    /// `ui` is a separate bus: the menu is heard even when paused.
    pub fn run(&mut self, out: [&mut Buf; 2], send: [&mut Buf; 2], ui: &mut Buf) {
        let [ol, or] = out;
        let [sl, sr] = send;
        for t in &mut self.thumps {
            if t.env == 0.0 {
                continue;
            }
            if t.wait > 0 {
                t.wait -= 1;
                continue;
            }
            for i in 0..BLOCK {
                t.att = (t.att + 1.0 / 90.0).min(1.0);
                t.span *= t.fall;
                t.phase = (t.phase + (t.lo + t.span) / SR).fract();
                t.env *= t.decay;
                let x = sin_turn(t.phase) * t.env * t.att;
                ol[i] += x * t.pan.0;
                or[i] += x * t.pan.1;
                sl[i] += x * t.pan.0 * t.send;
                sr[i] += x * t.pan.1 * t.send;
            }
            if t.env < 1e-5 {
                t.env = 0.0;
            }
        }
        for b in &mut self.puffs {
            if !b.on {
                continue;
            }
            if b.wait > 0 {
                b.wait -= 1;
                continue;
            }
            b.hz *= b.slide;
            b.f.set(b.hz, b.q);
            for i in 0..BLOCK {
                if b.a < 1.0 {
                    b.a = (b.a + b.rise).min(1.0);
                } else {
                    b.d *= b.fall;
                }
                let w = self.rng.white();
                // Crumbs: rare spikes smoothed into soft lumps.
                let hit = if self.rng.unit() < 0.012 { self.rng.unit() * 9.0 } else { 0.0 };
                b.g += (hit - b.g) * if hit > b.g { 0.35 } else { 0.012 };
                let env = b.a * b.a * (3.0 - 2.0 * b.a) * b.d * b.amp * (1.0 - b.grit + b.grit * b.g);
                let x = b.f.bp(w * env);
                ol[i] += x * b.pan.0;
                or[i] += x * b.pan.1;
                sl[i] += x * b.pan.0 * b.send;
                sr[i] += x * b.pan.1 * b.send;
            }
            b.on = b.d * b.amp > 3e-6;
        }
        for k in &mut self.knocks {
            if !k.on {
                continue;
            }
            if k.wait > 0 {
                k.wait -= 1;
                if k.wait == 0 {
                    for m in 0..4 {
                        k.m.hit(m, k.amp[m]);
                    }
                }
                continue;
            }
            for i in 0..BLOCK {
                k.att = (k.att + 1.0 / 110.0).min(1.0);
                let x = k.m.tick(0.0) * k.att;
                if k.ui {
                    ui[i] += x;
                    sl[i] += x * k.send * 0.3;
                    sr[i] += x * k.send * 0.3;
                } else {
                    ol[i] += x * k.pan.0;
                    or[i] += x * k.pan.1;
                    sl[i] += x * k.pan.0 * k.send;
                    sr[i] += x * k.pan.1 * k.send;
                }
            }
            k.on = k.m.energy() > 1e-11;
        }
    }
}
