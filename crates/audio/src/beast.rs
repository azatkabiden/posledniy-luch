//! The bear: the roar, the snarl before a lunge, grunting in time with the gallop, sniffing.
//!
//! The voice of a large animal is a rumble rather than a note: the folds are thick and loose, every
//! period has its own length and strength, every other one drops out, and an uneven pulsation of 20–35 Hz
//! lies over it all. The long throat amplifies 200–300, 500–700 and around 1100 Hz, the chest hums lower,
//! and above one and a half kilohertz there is only a wet rasp.
use crate::dsp::*;
use crate::link::{BEAR, Controls};
use crate::spot::Spot;

/// The vocal folds and their pulsation.
struct Glottis {
    rng: Rng,
    ph: f32,
    /// The number of the push in the subharmonic pattern and the length of the pattern: two,
    /// sometimes three.
    beat: u8,
    group: u8,
    len: f32,
    amp: f32,
    /// The pulsation: phase, frequency and depth of the current wave.
    flut: f32,
    rate: f32,
    deep: f32,
}
impl Glottis {
    /// (push of air, openness of the folds, pulsation 0..1).
    #[inline(always)]
    fn tick(&mut self, hz: f32, sub: f32, rough: f32, beat: &Beat) -> (f32, f32, f32) {
        self.ph += hz * self.len / SR;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
            self.beat += 1;
            if self.beat >= self.group {
                self.beat = 0;
                self.group = if self.rng.chance(0.28) { 3 } else { 2 };
            }
            let weak = self.beat > 0;
            self.len = 1.0 + 0.26 * rough * self.rng.human() + if weak { 0.07 * sub } else { -0.07 * sub };
            self.amp = (1.0 + 0.45 * rough * self.rng.human()) * if weak { 1.0 - sub } else { 1.0 };
        }
        self.flut += self.rate / SR;
        if self.flut >= 1.0 {
            self.flut -= 1.0;
            self.rate = self.rng.range(beat.rate.0, beat.rate.1);
            self.deep = self.rng.range(beat.deep.0, beat.deep.1);
        }
        let am = 1.0 - rough * 0.85 * self.deep * (0.5 - 0.5 * sin_turn(self.flut + 0.25));
        // They open smoothly and close twice as fast, without a sharp kink: that is what would
        // buzz.
        let p = self.ph;
        let flow = if p < 0.44 { 0.5 - 0.5 * sin_turn(p * (0.5 / 0.44) + 0.25) } else if p < 0.68 { 0.5 + 0.5 * sin_turn((p - 0.44) * (0.5 / 0.24) + 0.25) } else { 0.0 };
        (flow * self.amp * am, flow, am)
    }
}

/// Pulsation of the folds: limits of the frequency, Hz, and of the depth of each wave.
#[derive(Clone, Copy)]
struct Beat {
    rate: (f32, f32),
    deep: (f32, f32),
}
const BEAT: Beat = Beat { rate: (20.0, 35.0), deep: (0.45, 0.95) };

/// One utterance: from breathing in to breathing out.
#[derive(Clone, Copy)]
struct Say {
    /// Elapsed and total, s.
    t: f32,
    len: f32,
    loud: f32,
    /// The fundamental at the start and at the end, Hz: only downwards.
    tone: (f32, f32),
    rise: f32,
    /// How far the mouth opens.
    mouth: f32,
    rough: f32,
    sub: f32,
    /// Strength of the rasp and of the breath at the end.
    breath: f32,
    /// How long the breath lasts after the voice, s, and how much it breaks off in the middle.
    tail: f32,
    catch: f32,
    beat: Beat,
    shape: Shape,
    rank: u8,
}
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// Starts as a grunt and opens wide.
    Bloom,
    /// A grunt only: the mouth never opened.
    Mutter,
    /// Wide open at once, then fading.
    Burst,
}
/// The voice of this bear. All utterances are built from it: the same timbre and hoarseness, with a
/// different range and length.
const BASE: Say = Say {
    t: 9.0, len: 2.516729, loud: 0.0, tone: (81.40558, 47.328823), rise: 0.19, mouth: 1.0, rough: 0.90, sub: 0.38, breath: 0.80, tail: 0.55, catch: 0.0, beat: BEAT, shape: Shape::Bloom, rank: 0,
};
/// The roars: the first was chosen by ear and does not change, the other three are close variations (tone ±5%, length
/// ±12%). The second is lower and longer with a slow deep pulsation, the third higher and shorter with a fast one,
/// the fourth has a broken breath.
const ROARS: [Say; 4] = [
    BASE,
    Say { len: BASE.len * 1.10, tone: (BASE.tone.0 * 0.955, BASE.tone.1 * 0.955), breath: 0.95, tail: 0.78, beat: Beat { rate: (18.5, 28.0), deep: (0.60, 1.0) }, ..BASE },
    Say { len: BASE.len * 0.89, tone: (BASE.tone.0 * 1.045, BASE.tone.1 * 1.045), breath: 0.62, tail: 0.42, beat: Beat { rate: (26.0, 36.0), deep: (0.40, 0.88) }, ..BASE },
    Say { len: BASE.len * 1.03, tone: (BASE.tone.0 * 0.98, BASE.tone.1 * 0.98), breath: 0.95, tail: 0.70, catch: 0.75, beat: Beat { rate: (20.0, 32.0), deep: (0.35, 1.0) }, ..BASE },
];

impl Say {
    fn live(&self) -> bool {
        self.t < self.len + self.tail
    }
    /// (loudness of the voice, mouth, breath) right now.
    fn now(&self) -> (f32, f32, f32) {
        let (t, x) = (self.t, self.t / self.len);
        let edge = step(0.0, self.rise, t) * (1.0 - step(0.52, 1.0, x));
        let (level, mouth) = match self.shape {
            Shape::Bloom => (edge * (0.34 + 0.66 * step(0.22, 0.38, x)), 0.15 + 0.85 * step(0.20, 0.42, x) * (1.0 - 0.7 * step(0.62, 1.0, x))),
            Shape::Mutter => (sin_turn(x.min(1.0) * 0.5), 0.15),
            Shape::Burst => (edge, 0.15 + 0.85 * step(0.0, 0.25, x) * (1.0 - 0.7 * step(0.55, 1.0, x))),
        };
        let out = step(0.55 * self.len, self.len, t) * (1.0 - step(self.len, self.len + self.tail, t)).powi(2);
        let gap = (t - self.len * 1.02) / 0.10;
        let out = out * (1.0 - self.catch * (-gap * gap).exp());
        (level * self.loud, mouth * self.mouth, out * self.breath * self.loud)
    }
}

pub struct Beast {
    rng: Rng,
    spot: Spot,
    glot: Glottis,
    form: [Svf; 3],
    chest: Svf,
    wet: Svf,
    /// Two cuts in a row after saturation: the voice has no business above one and a half
    /// kilohertz.
    top: [Svf; 2],
    thin: Lp1,
    /// Distance muffles, the forest gives it back.
    far: [Lp1; 2],
    wood: Delay,
    wood_lp: [Lp1; 2],
    say: Say,
    /// The last roar and which ones have been heard: the deck of four is dealt to the end.
    last: usize,
    dealt: u8,
    wait: f32,
    tone: f32,
    mouth: f32,
    spit: f32,
    /// Strength of the gallop's breath out and in, and the time since the start of the breath out,
    /// s.
    puff: (f32, f32),
    loud: Glide,
    gust: Glide,
    since: f32,
    env: [f32; 2],
    air: [Svf; 3],
    /// Sniffing: time to the next one, how many sniffs are left.
    sniff: (f32, u8),
    pink: Pink,
    wander: [Drift; 3],
}
impl Beast {
    pub fn new() -> Self {
        Self {
            rng: Rng::new(301),
            spot: Spot::new(),
            glot: Glottis { rng: Rng::new(302), ph: 0.0, beat: 0, group: 2, len: 1.0, amp: 1.0, flut: 0.0, rate: 27.0, deep: 0.7 },
            form: [Svf::new(230.0, 2.6), Svf::new(560.0, 3.0), Svf::new(1060.0, 3.2)],
            chest: Svf::new(118.0, 1.3),
            wet: Svf::new(620.0, 0.55),
            top: [Svf::new(1150.0, 0.62); 2],
            thin: Lp1::hz(150.0),
            far: [Lp1::hz(1500.0); 2],
            wood: Delay::new(24_000),
            wood_lp: [Lp1::hz(420.0), Lp1::hz(520.0)],
            say: Say { t: 1.0, len: 1.0, tone: (55.0, 50.0), mouth: 0.0, rough: 1.0, sub: 0.4, breath: 0.0, shape: Shape::Mutter, ..BASE },
            last: 9,
            dealt: 0,
            wait: 1.0,
            tone: 55.0,
            mouth: 0.0,
            spit: 0.0,
            puff: (0.0, 0.0),
            loud: Glide::new(0.0, 0.020, 0.030),
            gust: Glide::new(0.0, 0.040, 0.060),
            since: 9.0,
            env: [0.0; 2],
            air: [Svf::new(300.0, 1.1), Svf::new(640.0, 1.2), Svf::new(900.0, 1.0)],
            sniff: (1.0, 0),
            pink: Pink::default(),
            wander: [Drift::new(303, 1.7), Drift::new(304, 5.0), Drift::new(305, 0.6)],
        }
    }
    fn speak(&mut self, s: Say) {
        if !self.say.live() || s.rank > self.say.rank {
            self.say = Say { t: 0.0, ..s };
        }
    }
    pub fn roar(&mut self, s: f32) {
        if self.say.rank >= 3 && self.say.live() {
            return;
        }
        if self.dealt == 15 {
            self.dealt = 0;
        }
        let from = self.rng.bits() as usize % 4;
        // The bear is always introduced by the same voice.
        self.last = if self.last > 3 { 0 } else { (0..4).map(|k| (from + k) % 4).find(|k| self.dealt >> k & 1 == 0 && *k != self.last).unwrap_or(from) };
        self.dealt |= 1 << self.last;
        // The variations still breathe a little within the same limits; the chosen roar is exact.
        let (j, k) = (self.rng.range(-0.004, 0.004), self.rng.range(-0.01, 0.01));
        let (j, k) = if self.last == 0 { (1.0, 1.0) } else { (1.0 + j, 1.0 + k) };
        let q = ROARS[self.last];
        self.speak(Say { loud: s, rank: 3, len: q.len * k, tone: (q.tone.0 * j, q.tone.1 * j), ..q });
    }
    /// A short snarl: about to lunge. The same roar, started with the mouth already open and
    /// quickly dropped.
    pub fn snarl(&mut self, s: f32) {
        let (len, k) = (self.rng.range(0.58, 0.82), self.rng.range(0.88, 0.96));
        self.speak(Say { len, tone: (BASE.tone.0 * k, BASE.tone.0 * k * 0.80), rise: 0.09, mouth: 0.60, breath: 0.55, tail: 0.40, loud: 0.62 * s, shape: Shape::Burst, rank: 2, ..BASE });
    }
    /// The bear breathes in stride: out when the front paws hit the snow, in while airborne.
    pub fn stride(&mut self, paw: u8, s: f32) {
        if paw < 2 && self.since > 0.26 {
            self.since = 0.0;
            self.puff = (s * self.rng.range(0.8, 1.15), s * self.rng.range(0.35, 0.55));
        }
    }

    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let s = c.src[BEAR];
        self.since += DT;
        if !c.bear && !self.say.live() && !self.spot.audible(&s) {
            return;
        }
        let w: [f32; 3] = std::array::from_fn(|i| self.wander[i].next());
        let threat = c.bear_threat;
        if c.bear && !self.say.live() {
            self.wait -= DT * (0.30 + 1.2 * threat);
            if self.wait <= 0.0 {
                self.wait = self.rng.range(1.2, 3.0);
                // A grunt is the start of a roar that never opened up.
                let (len, k, loud) = (self.rng.range(0.7, 1.4), self.rng.range(0.70, 0.80), (0.35 + 0.65 * threat) * self.rng.range(0.22, 0.32));
                self.speak(Say { len, tone: (BASE.tone.0 * k, BASE.tone.0 * k * 0.86), breath: 0.35, tail: 0.45, loud, shape: Shape::Mutter, rank: 1, ..BASE });
            }
        }
        let (mut level, mut mouth, mut gust, mut tone, mut rough, mut sub) = (0.0, 0.0, 0.0, 52.0, 1.0, 0.45);
        if self.say.live() {
            self.say.t += DT;
            let q = self.say;
            (level, mouth, gust) = q.now();
            tone = lerp(q.tone.0, q.tone.1, (q.t / q.len).min(1.0).powf(1.2));
            (rough, sub) = (q.rough, q.sub);
        }
        if level < 0.12 && self.env[0] > 1e-3 {
            // A dull chesty "huff" together with the breath out: the grunt falls in time with the
            // gallop.
            level = level.max(self.env[0] * 0.26);
            (mouth, tone, rough, sub) = (mouth.max(0.15), 56.0, BASE.rough, BASE.sub);
        }
        self.tone += (tone * (1.0 + 0.035 * w[0] + 0.025 * w[1]) - self.tone) * pole(0.030, DT);
        self.mouth += (mouth - self.mouth) * pole(0.045, DT);
        let m = self.mouth;
        self.form[0].set(212.0 + 78.0 * m + 10.0 * w[2], 2.5);
        self.form[1].set(515.0 + 165.0 * m + 22.0 * w[0], 2.9);
        self.form[2].set(1010.0 + 150.0 * m, 3.2);
        self.chest.set(96.0 + 34.0 * m, 1.2);
        self.wet.set(480.0 + 420.0 * m, 0.55);
        // The quieter the voice, the more muffled it is.
        let lid = 900.0 + 1000.0 * m;
        self.top[0].set(lid, 0.62);
        self.top[1].set(lid * 1.25, 0.60);
        let cut = 1900.0 / (1.0 + s.dist / 32.0) + 160.0;
        self.far[0].set(cut * 1.6);
        self.far[1].set(cut * 2.2);
        let back = 0.75 * step(12.0, 90.0, s.dist);
        // Sniffs when walking or catching a scent.
        if c.bear && c.bear_speed < 4.0 && !self.say.live() && self.since > 1.0 {
            self.sniff.0 -= DT;
            if self.sniff.0 <= 0.0 {
                if self.sniff.1 == 0 {
                    self.sniff.1 = 2 + (self.rng.bits() % 3) as u8;
                }
                self.sniff.1 -= 1;
                self.sniff.0 = if self.sniff.1 == 0 { self.rng.range(1.4, 3.2) } else { self.rng.range(0.24, 0.34) };
                (self.since, self.puff) = (1.0, (0.0, self.rng.range(0.30, 0.50)));
            }
        }
        let loud = self.loud.to(level);
        let gust = self.gust.to(gust);
        let t = if self.since >= 1.0 { self.since - 0.82 } else { self.since };
        let next = [self.puff.0 * step(0.0, 0.045, t) * (-(t - 0.045).max(0.0) / 0.080).exp(), self.puff.1 * sin_turn(((t - 0.18) / 0.18).clamp(0.0, 1.0) * 0.5).powi(2)];
        let puff: [Ramp; 2] = std::array::from_fn(|k| Ramp::line(self.env[k], next[k]));
        self.env = next;
        let (hz, beat) = (self.tone, if self.say.live() { self.say.beat } else { BEAT });
        let mut x: Buf = [0.0; BLOCK];
        for (i, o) in x.iter_mut().enumerate() {
            let p = self.pink.tick(self.rng.white());
            let (g, open, am) = self.glot.tick(hz, sub, rough, &beat);
            // Saliva in the throat pops in rare soft lumps.
            if self.rng.unit() < 70.0 / SR {
                self.spit += 0.4 + 1.4 * self.rng.unit();
            }
            self.spit *= 0.9965;
            let src = self.thin.hp(g - 0.26);
            // The rasp lives only in the open gap and breathes with the pulsation.
            let rasp = self.wet.bp(p) * (0.20 + 0.80 * open) * am * (0.55 + 0.60 * self.spit.min(2.0));
            let v = src * 1.0 + rasp * 1.05;
            let v = self.chest.bp(v) * 0.40 + self.form[0].bp(v) * 1.95 + self.form[1].bp(v) * 1.35 + self.form[2].bp(v) * 0.80 + src * 0.06;
            // Saturation breeds overtones at 150–500 Hz: they make the low tone audible even where
            // there is no bass.
            let v = (soft(v * 3.6 + 0.25) - 0.2451) * loud.at(i) * 0.95;
            // The breath leaves through the same throat, so it is as muffled as the voice.
            let sigh = (self.air[0].bp(p) + 0.75 * self.air[1].bp(p)) * (gust.at(i) * 0.55 * (0.7 + 0.3 * am) + puff[0].at(i) * 1.5);
            let inh = self.air[2].bp(p) * puff[1].at(i) * 0.75;
            let v = self.top[0].lp(v + sigh + inh);
            let y = self.top[1].lp(v);
            let y = self.far[0].lp(y);
            let y = self.far[1].lp(y);
            // The wall of the forest answers three times, more muffled each time.
            let e = self.wood_lp[0].lp(self.wood.tap(8_350) * 0.9 + self.wood.tap(14_100) * 0.6);
            let e = self.wood_lp[1].lp(e + self.wood.tap(21_700) * 0.45);
            self.wood.push(y);
            *o = y + e * back;
        }
        let [ol, or] = out;
        let [sl, sr] = send;
        self.spot.mix(&x, &s, 0.95, 0.50, [ol, or], [sl, sr]);
    }
}
