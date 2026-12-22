//! Разовые звуки: приземление, толчок, дерево, падение, фонарик, меню.
use crate::dsp::*;
use crate::link::{Controls, Event, UiSound};

/// Низкий удар: синус, который быстро съезжает вниз.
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
}
/// Порыв шума с атакой, спадом и ползущей частотой.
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
    /// Атака 0→1, затем спад.
    a: f32,
    d: f32,
    /// Зернистость: 0 ровный шум, 1 крошка.
    grit: f32,
    g: f32,
    pan: (f32, f32),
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
    /// Мягкая подушечка: первые миллисекунды удара сглажены.
    att: f32,
}

pub struct Hits {
    rng: Rng,
    thumps: [Thump; 8],
    puffs: [Puff; 20],
    knocks: [Knock; 12],
}

struct P {
    wait: f32,
    hz: f32,
    slide: f32,
    q: f32,
    amp: f32,
    rise: f32,
    fall: f32,
    grit: f32,
    pan: f32,
}

impl Hits {
    pub fn new() -> Self {
        let k = Knock { wait: 0, m: Modes::SILENT, amp: [0.0; 4], pan: (0.7, 0.7), send: 0.0, ui: false, on: false, att: 0.0 };
        Self { rng: Rng::new(81), thumps: [Thump::default(); 8], puffs: [Puff::default(); 20], knocks: [k; 12] }
    }
    fn blocks(t: f32) -> u32 {
        (t / DT) as u32
    }
    // Если все голоса заняты, новый звук пропускается: оборвать звучащий значит щёлкнуть.
    fn thump(&mut self, wait: f32, hi: f32, lo: f32, amp: f32, t60: f32) {
        if let Some(t) = self.thumps.iter_mut().find(|t| t.env == 0.0) {
            *t = Thump { wait: Self::blocks(wait), phase: 0.0, lo, span: hi - lo, fall: 1.0 - 1.0 / (0.030 * SR), env: amp, decay: (-6.908 / (t60 * SR)).exp(), att: 0.0 };
        }
    }
    fn puff(&mut self, p: P) {
        if let Some(b) = self.puffs.iter_mut().find(|b| !b.on) {
            *b = Puff {
                wait: Self::blocks(p.wait), f: Svf::new(p.hz, p.q), hz: p.hz, slide: (p.slide.max(0.05).ln() * DT / p.fall.max(0.02)).exp(), q: p.q, amp: p.amp,
                rise: 1.0 / (p.rise.max(0.002) * SR), fall: (-6.908 / (p.fall * SR)).exp(), a: 0.0, d: 1.0, grit: p.grit, g: 0.0, pan: pan(p.pan), on: true,
            };
        }
    }
    fn knock(&mut self, wait: f32, modes: [(f32, f32, f32); 4], amp: f32, at: f32, send: f32, ui: bool) {
        if let Some(k) = self.knocks.iter_mut().find(|k| !k.on) {
            (k.m, k.att) = (Modes::SILENT, 0.0);
            for (i, (hz, t60, a)) in modes.into_iter().enumerate() {
                k.m.tune(i, hz, t60);
                k.amp[i] = a * amp;
            }
            (k.wait, k.pan, k.send, k.ui, k.on) = (Self::blocks(wait).max(1), pan(at), send, ui, true);
        }
    }
    /// Деревянная пластинка маримбы: меню говорит в той же тональности, что и музыка.
    fn bar(&mut self, wait: f32, midi: f32, amp: f32, t60: f32) {
        let f = midi_hz(midi);
        self.knock(wait, [(f, t60, 1.0), (f * 3.93, t60 * 0.3, 0.16), (f * 0.5, t60 * 0.5, 0.18), (f * 1.004, t60 * 0.7, 0.35)], amp, 0.0, 0.25, true);
    }

    pub fn event(&mut self, e: Event) {
        let r = |rng: &mut Rng, x: f32| 1.0 + x * rng.white();
        match e {
            Event::None => {}
            Event::Land { s, hard } => {
                let j = r(&mut self.rng, 0.08);
                self.thump(0.0, 104.0 * j, 46.0 * j, 0.50 * s, 0.20 + 0.10 * s);
                self.puff(P { wait: 0.0, hz: 210.0 * j, slide: 0.6, q: 0.7, amp: 0.95 * s, rise: 0.004, fall: 0.22, grit: 0.0, pan: 0.0 });
                // Выброс снега: чуть позже самого удара, шире и дольше.
                let soft = 1.0 - 0.45 * hard;
                self.puff(P { wait: 0.008, hz: 720.0 * j, slide: 0.55, q: 0.6, amp: 0.62 * s * soft, rise: 0.016, fall: 0.42 + 0.35 * s, grit: 0.55, pan: -0.45 });
                self.puff(P { wait: 0.014, hz: 860.0 * j, slide: 0.5, q: 0.6, amp: 0.62 * s * soft, rise: 0.020, fall: 0.46 + 0.35 * s, grit: 0.55, pan: 0.45 });
                self.puff(P { wait: 0.05, hz: 5600.0, slide: 0.7, q: 0.7, amp: 0.05 * s, rise: 0.05, fall: 0.8, grit: 0.8, pan: 0.0 });
                self.knock(0.0, [(118.0 * j, 0.16, 1.0), (203.0 * j, 0.13, 0.7), (338.0 * j, 0.08, 0.4), (566.0 * j, 0.05, 0.2)], (0.06 + 0.20 * hard) * s, 0.0, 0.2, false);
            }
            Event::Jump { s } => {
                let j = r(&mut self.rng, 0.06);
                self.puff(P { wait: 0.0, hz: 620.0 * j, slide: 2.1, q: 0.9, amp: 0.30 * s, rise: 0.02, fall: 0.20, grit: 0.5, pan: 0.0 });
                self.puff(P { wait: 0.03, hz: 420.0 * j, slide: 1.6, q: 0.8, amp: 0.20 * s, rise: 0.06, fall: 0.30, grit: 0.0, pan: 0.1 });
                self.knock(0.0, [(176.0 * j, 0.11, 1.0), (301.0 * j, 0.08, 0.6), (512.0 * j, 0.05, 0.3), (840.0 * j, 0.03, 0.1)], 0.13 * s, 0.0, 0.2, false);
            }
            Event::Wood { s, pan: at } => {
                let j = r(&mut self.rng, 0.10);
                self.thump(0.0, 128.0 * j, 62.0 * j, 0.30 * s, 0.18);
                self.knock(0.0, [(171.0 * j, 0.19, 1.0), (334.0 * j, 0.14, 0.62), (587.0 * j, 0.09, 0.36), (962.0 * j, 0.05, 0.15)], 0.36 * s, at, 0.4, false);
                self.puff(P { wait: 0.0, hz: 330.0, slide: 0.7, q: 0.7, amp: 0.45 * s, rise: 0.004, fall: 0.14, grit: 0.0, pan: at });
                // С веток осыпается снег.
                self.puff(P { wait: 0.05, hz: 1500.0, slide: 0.7, q: 0.6, amp: 0.10 * s, rise: 0.05, fall: 0.5, grit: 0.6, pan: at * 0.7 });
                self.puff(P { wait: 0.28, hz: 460.0, slide: 0.6, q: 0.6, amp: 0.30 * s, rise: 0.14, fall: 0.8, grit: 0.35, pan: at * 0.5 });
                self.puff(P { wait: 0.65, hz: 380.0, slide: 0.6, q: 0.6, amp: 0.16 * s, rise: 0.10, fall: 0.6, grit: 0.35, pan: at * -0.3 });
            }
            Event::Fall { s } => {
                let j = r(&mut self.rng, 0.08);
                self.thump(0.0, 86.0 * j, 42.0 * j, 0.42 * s, 0.30);
                self.puff(P { wait: 0.0, hz: 270.0 * j, slide: 0.55, q: 0.6, amp: 0.85 * s, rise: 0.006, fall: 0.38, grit: 0.0, pan: 0.0 });
                self.puff(P { wait: 0.02, hz: 640.0 * j, slide: 0.5, q: 0.6, amp: 0.50 * s, rise: 0.04, fall: 0.9, grit: 0.4, pan: -0.3 });
                self.puff(P { wait: 0.05, hz: 760.0 * j, slide: 0.5, q: 0.6, amp: 0.45 * s, rise: 0.05, fall: 1.0, grit: 0.4, pan: 0.3 });
            }
            Event::Tinkle { s } => {
                let j = r(&mut self.rng, 0.03);
                let at = self.rng.range(-0.25, 0.25);
                let m = [(1570.0 * j, 0.42, 1.0), (2510.0 * j, 0.30, 0.42), (3890.0 * j, 0.16, 0.16), (640.0 * j, 0.05, 0.6)];
                let a = 0.012 + 0.022 * s;
                self.knock(0.0, m, a, at, 0.35, false);
                let later = self.rng.range(0.055, 0.12);
                let a = a * self.rng.range(0.3, 0.6);
                self.knock(later, m, a, at, 0.35, false);
            }
            Event::Ui(u) => match u {
                UiSound::Move => self.bar(0.0, 72.0, 0.074, 0.09),
                UiSound::Tick => self.bar(0.0, 77.0, 0.047, 0.05),
                UiSound::Select => {
                    self.bar(0.0, 72.0, 0.101, 0.16);
                    self.bar(0.075, 77.0, 0.115, 0.30);
                }
                UiSound::Back => {
                    self.bar(0.0, 72.0, 0.095, 0.14);
                    self.bar(0.075, 65.0, 0.101, 0.24);
                }
                UiSound::Open => {
                    self.bar(0.0, 65.0, 0.074, 0.22);
                    self.bar(0.06, 69.0, 0.068, 0.22);
                    self.bar(0.12, 72.0, 0.074, 0.34);
                }
                UiSound::Close => {
                    self.bar(0.0, 72.0, 0.068, 0.18);
                    self.bar(0.06, 69.0, 0.061, 0.18);
                    self.bar(0.12, 65.0, 0.074, 0.30);
                }
            },
        }
    }

    /// `ui` отдельной шиной: меню слышно и на паузе.
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2], ui: &mut Buf) {
        // Пока райдер кувыркается, вокруг мягко бухает и сыплется.
        if c.tumble > 0.5 && self.rng.chance(DT * (1.5 + 0.5 * c.speed.min(12.0))) {
            let s = self.rng.range(0.25, 0.8) * (0.3 + 0.7 * step(0.5, 9.0, c.speed));
            let at = self.rng.range(-0.5, 0.5);
            let hz = self.rng.range(220.0, 520.0);
            self.thump(0.0, 76.0, 44.0, 0.16 * s, 0.16);
            self.puff(P { wait: 0.0, hz, slide: 0.6, q: 0.6, amp: 0.42 * s, rise: 0.012, fall: 0.35, grit: 0.35, pan: at });
        }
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
                ol[i] += x;
                or[i] += x;
                sl[i] += x * 0.12;
                sr[i] += x * 0.12;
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
                // Крошка: редкие всплески, сглаженные до мягких комочков.
                let hit = if self.rng.unit() < 0.012 { self.rng.unit() * 9.0 } else { 0.0 };
                b.g += (hit - b.g) * if hit > b.g { 0.35 } else { 0.012 };
                let env = b.a * b.a * (3.0 - 2.0 * b.a) * b.d * b.amp * (1.0 - b.grit + b.grit * b.g);
                let x = b.f.bp(w * env);
                ol[i] += x * b.pan.0;
                or[i] += x * b.pan.1;
                sl[i] += x * b.pan.0 * 0.22;
                sr[i] += x * b.pan.1 * 0.22;
            }
            b.on = b.d > 1e-4;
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
