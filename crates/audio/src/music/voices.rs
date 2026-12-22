//! Инструменты: войлочное пианино, калимба, контрабас (сумма затухающих мод), щипок (Карплус-Стронг),
//! электропиано (ЧМ), пэд, щётки и мягкий пульс.
use crate::dsp::*;

const LANES: usize = 8;
const MAX: usize = 24;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Inst {
    Piano,
    Kalimba,
    Box,
    Bass,
    Pluck,
    Keys,
    Swish,
    Tap,
    Pulse,
}

/// Голос из затухающих синусов. Каждая мода это вращение вектора: точная высота даже в басу.
struct Struck {
    c: [f32; MAX],
    s: [f32; MAX],
    x: [f32; MAX],
    y: [f32; MAX],
    n: usize,
    left: f32,
    damper: f32,
    att: f32,
    rise: f32,
    felt: f32,
    felt_fall: f32,
    pan: (f32, f32),
    send: f32,
    who: (Inst, u8),
    on: bool,
}
impl Struck {
    const OFF: Self = Self {
        c: [0.0; MAX], s: [0.0; MAX], x: [0.0; MAX], y: [0.0; MAX], n: 0, left: 0.0, damper: 0.0, att: 0.0, rise: 0.0, felt: 0.0, felt_fall: 0.0,
        pan: (0.7, 0.7), send: 0.0, who: (Inst::Piano, 0), on: false,
    };
    fn add(&mut self, hz: f32, a: f32, t60: f32) {
        if self.n < MAX && hz < 9000.0 {
            let r = (-6.908 / (t60 * SR)).exp();
            let w = (std::f64::consts::TAU * hz as f64 / SR as f64).sin_cos();
            (self.c[self.n], self.s[self.n], self.x[self.n], self.y[self.n]) = (r * w.1 as f32, r * w.0 as f32, a, 0.0);
            self.n += 1;
        }
    }
    fn start(&mut self, who: Inst, midi: u8, vel: f32, dur: f32, rng: &mut Rng) {
        *self = Self::OFF;
        let m = midi as f32;
        let f0 = midi_hz(m);
        (self.who, self.left, self.on) = ((who, midi), dur, true);
        match who {
            Inst::Bass => {
                let a = 0.175 * vel;
                for (i, (g, t)) in [(0.85, 1.9), (0.90, 1.35), (0.60, 0.95), (0.33, 0.62), (0.21, 0.42), (0.13, 0.30), (0.08, 0.2), (0.05, 0.14)].into_iter().enumerate() {
                    let n = (i + 1) as f32;
                    self.add(f0 * n * (1.0 + 0.00006 * n * n), a * g, t);
                }
                self.add(f0 * 1.002, a * 0.35, 1.2);
                self.add(83.0, a * 0.25, 0.07);
                self.add(196.0, a * 0.18, 0.05);
                (self.rise, self.felt, self.felt_fall, self.damper) = (1.0 / (0.007 * SR), 0.06 * vel, 0.016, 0.16);
                (self.pan, self.send) = (pan(-0.06), 0.10);
            }
            Inst::Kalimba | Inst::Box => {
                let thumb = who == Inst::Kalimba;
                let a = if thumb { 0.155 } else { 0.088 } * vel * 2f32.powf((72.0 - m) / 40.0);
                let t = if thumb { 1.7 } else { 2.6 } * 2f32.powf((72.0 - m) / 26.0);
                self.add(f0, a, t);
                self.add(f0 * 1.0009, a * 0.3, t * 1.3);
                self.add(f0 * 2.003, a * 0.16, t * 0.45);
                self.add(f0 * 5.43, a * 0.10 * (0.4 + vel), 0.13);
                if thumb {
                    self.add(f0 * 8.9, a * 0.025, 0.05);
                    self.add(187.0, a * 0.42, 0.075);
                    self.add(331.0, a * 0.26, 0.05);
                }
                (self.rise, self.felt, self.felt_fall, self.damper) = (1.0 / (0.0022 * SR), if thumb { 0.05 * vel } else { 0.0 }, 0.007, 0.5);
                (self.pan, self.send) = (pan(((m - 74.0) / 22.0).clamp(-0.45, 0.45) + 0.12), 0.34);
            }
            _ => {
                // Войлок съедает верх: чем тише удар, тем круче спад обертонов.
                let edge = 520.0 + 1700.0 * vel * vel + f0 * 0.85;
                let b = 0.00022 * 2f32.powf((m - 60.0) / 9.0).clamp(0.4, 12.0);
                let t1 = (8.5 * 2f32.powf(-(m - 45.0) / 15.0)).clamp(1.1, 10.0);
                let a = 0.165 * vel.powf(1.25) * 2f32.powf((60.0 - m) / 60.0);
                let near = (1.0 + b).sqrt();
                for i in 0..15 {
                    let n = (i + 1) as f32;
                    let f = n * f0 * (1.0 + b * n * n).sqrt() / near;
                    // Молоточек бьёт примерно в 1/8 струны и сам гасит кратные обертоны.
                    let g = n.powf(-0.55) * (-(f - f0) / edge).exp() * (0.25 + 0.75 * (std::f32::consts::PI * n * 0.123).sin().abs() / 0.45).min(1.3);
                    if f > 6500.0 || g < 0.002 {
                        break;
                    }
                    let g = a * g * (1.0 + 0.10 * rng.white()) * if i & 2 == 0 { 1.0 } else { -1.0 };
                    let t = t1 / (1.0 + 0.32 * (n - 1.0) + (f / 3000.0).powi(2));
                    self.add(f, g, t * 0.72);
                    if i < 5 {
                        // Вторая струна хора: отсюда биения и двухступенчатое затухание.
                        self.add(f * (1.0 + 0.00035 * (1.0 + 0.5 * rng.white())), g * 0.45, t * 1.7);
                    }
                }
                let j = 1.0 + 0.06 * rng.white();
                self.add(92.0 * j, a * 0.30, 0.085);
                self.add(171.0 * j, a * 0.24, 0.065);
                self.add(287.0 * j, a * 0.14, 0.045);
                (self.rise, self.felt, self.felt_fall) = (1.0 / (lerp(0.0075, 0.0028, vel) * SR), 0.022 * vel.powf(0.7), 0.022);
                self.damper = 0.22 + 0.35 * step(72.0, 40.0, m);
                (self.pan, self.send) = (pan(((m - 64.0) / 40.0).clamp(-0.4, 0.4)), 0.30);
            }
        }
    }
    fn release(&mut self, t60: f32) {
        let k = (-6.908 / (t60 * SR)).exp();
        for i in 0..self.n {
            self.c[i] *= k;
            self.s[i] *= k;
        }
        self.left = f32::MAX;
    }
    fn run(&mut self, out: &mut Buf) {
        *out = [0.0; BLOCK];
        for b in 0..self.n.div_ceil(LANES) {
            let k = b * LANES;
            let take = |a: &[f32; MAX]| -> [f32; LANES] { std::array::from_fn(|i| a[k + i]) };
            let (c, s, mut x, mut y) = (take(&self.c), take(&self.s), take(&self.x), take(&self.y));
            for o in out.iter_mut() {
                let mut t = [0.0; LANES];
                for l in 0..LANES {
                    t[l] = c[l] * x[l] - s[l] * y[l];
                }
                for l in 0..LANES {
                    y[l] = s[l] * x[l] + c[l] * y[l];
                }
                x = t;
                // Сложение деревом: так компилятор держит всё в векторных регистрах.
                let h: [f32; 4] = std::array::from_fn(|i| y[i] + y[i + 4]);
                *o += (h[0] + h[1]) + (h[2] + h[3]);
            }
            self.x[k..k + LANES].copy_from_slice(&x);
            self.y[k..k + LANES].copy_from_slice(&y);
        }
        if self.att < 1.0 {
            for o in out.iter_mut() {
                self.att = (self.att + self.rise).min(1.0);
                *o *= self.att * self.att * (3.0 - 2.0 * self.att);
            }
        }
        let e: f32 = self.x.iter().chain(&self.y).map(|v| v * v).sum();
        self.on = e > 1e-10;
        if self.left < f32::MAX {
            self.left -= DT;
            if self.left <= 0.0 {
                self.release(self.damper);
            }
        }
    }
}

const STRING: usize = 768;
/// Щипок: круг задержки длиной в период, в котором шум сам превращается в струну.
struct Pluck {
    buf: [f32; STRING],
    len: usize,
    pos: usize,
    ap: f32,
    ap_x: f32,
    ap_y: f32,
    prev: f32,
    dull: f32,
    gain: f32,
    left: f32,
    fade: f32,
    level: f32,
    pan: (f32, f32),
    on: bool,
    quiet: f32,
}
impl Pluck {
    const OFF: Self = Self {
        buf: [0.0; STRING], len: 100, pos: 0, ap: 0.0, ap_x: 0.0, ap_y: 0.0, prev: 0.0, dull: 0.5, gain: 0.0, left: 0.0, fade: 0.0, level: 0.0,
        pan: (0.7, 0.7), on: false, quiet: 0.0,
    };
    fn start(&mut self, midi: u8, vel: f32, dur: f32, rng: &mut Rng) {
        let f = midi_hz(midi as f32);
        let period = SR / f;
        self.dull = lerp(0.44, 0.22, vel);
        let whole = (period - self.dull - 0.3).floor();
        self.len = (whole as usize).clamp(8, STRING);
        let d = period - self.dull - self.len as f32;
        self.ap = (1.0 - d) / (1.0 + d);
        let t60 = 3.4 * 2f32.powf((55.0 - midi as f32) / 18.0);
        self.gain = (-6.908 / (t60 * f)).exp();
        // Подушечка пальца: шум сильно сглажен и гребёнкой вырезаны узлы в точке щипка.
        let k = 1.0 - (-std::f32::consts::TAU * (420.0 + 1500.0 * vel + f) / SR).exp();
        let (mut a, mut b, mut mean) = (0.0, 0.0, 0.0);
        for i in 0..self.len + 200 {
            a += (rng.white() - a) * k;
            b += (a - b) * k;
            if i >= 200 {
                self.buf[i - 200] = b;
                mean += b;
            }
        }
        mean /= self.len as f32;
        let pick = (self.len as f32 * 0.21) as usize;
        let raw = self.buf;
        let mut rms = 0.0;
        for i in 0..self.len {
            self.buf[i] = (raw[i] - mean) - 0.8 * (raw[(i + self.len - pick) % self.len] - mean);
            rms += self.buf[i] * self.buf[i];
        }
        let norm = 1.0 / (rms / self.len as f32).sqrt().max(1e-4);
        for v in &mut self.buf[..self.len] {
            *v = (*v * norm).clamp(-3.0, 3.0);
        }
        (self.pos, self.ap_x, self.ap_y, self.prev) = (0, 0.0, 0.0, 0.0);
        (self.left, self.fade, self.level, self.on, self.quiet) = (dur, 0.0, 0.125 * vel.powf(1.2), true, 0.0);
        self.pan = pan(((midi as f32 - 62.0) / 30.0).clamp(-0.35, 0.35) - 0.22);
    }
    #[inline(always)]
    fn tick(&mut self) -> f32 {
        let i = self.pos.min(STRING - 1);
        let x = self.buf[i];
        let y = x + (self.prev - x) * self.dull;
        self.prev = x;
        let z = self.ap * y + self.ap_x - self.ap * self.ap_y;
        (self.ap_x, self.ap_y) = (y, z);
        self.buf[i] = z * self.gain;
        self.pos = if self.pos + 1 >= self.len { 0 } else { self.pos + 1 };
        self.fade = (self.fade + 1.0 / 70.0).min(1.0);
        z * self.fade * self.level
    }
}

/// Электропиано: две синусоиды модулируют друг друга, «язычок» даёт стеклянный край.
#[derive(Clone, Copy)]
struct Keys {
    p: f32,
    d: f32,
    env: f32,
    fall: f32,
    idx: f32,
    tine: f32,
    att: f32,
    left: f32,
    on: bool,
    midi: u8,
}

struct PadVoice {
    midi: u8,
    ph: [f32; 3],
    inc: [f32; 3],
    env: f32,
    held: bool,
}
/// Пила со сглаженным скачком: без зеркальных частот.
#[inline(always)]
fn saw(ph: &mut f32, inc: f32) -> f32 {
    *ph += inc;
    if *ph >= 1.0 {
        *ph -= 1.0;
    }
    let p = *ph;
    let mut y = 2.0 * p - 1.0;
    if p < inc {
        let t = p / inc;
        y -= t + t - t * t - 1.0;
    } else if p > 1.0 - inc {
        let t = (p - 1.0) / inc;
        y -= t * t + t + t + 1.0;
    }
    y
}

#[derive(Clone, Copy, Default)]
struct Brush {
    t: f32,
    len: f32,
    amp: f32,
    tap: bool,
}

/// Громкости слоёв аранжировки.
#[derive(Clone, Copy, Default, Debug)]
pub struct Mix {
    pub pad: f32,
    pub piano: f32,
    pub pluck: f32,
    pub kalimba: f32,
    pub keys: f32,
    pub bass: f32,
    pub brush: f32,
    pub pulse: f32,
    pub pad_cut: f32,
}

pub struct Band {
    rng: Rng,
    struck: [Struck; 26],
    pluck: [Pluck; 9],
    pluck_body: [Svf; 3],
    pluck_lp: Lp1,
    keys: [Keys; 12],
    trem: f32,
    pad: [PadVoice; 12],
    pad_lp: [[Svf; 2]; 2],
    pad_drift: [Drift; 3],
    pad_hp: [Lp1; 2],
    breath: (Pink, Svf),
    felt: [Lp1; 2],
    body: [(Delay, usize, Lp1); 4],
    brush: [Brush; 4],
    brush_f: [Svf; 2],
    brush_lp: Lp1,
    beat: [(f32, f32, f32, f32); 3],
    g: [Glide; 8],
    cut: Glide,
}

impl Band {
    pub fn new() -> Self {
        let g = || Glide::new(0.0, 1.1, 1.6);
        Self {
            rng: Rng::new(201),
            struck: [const { Struck::OFF }; 26],
            pluck: [const { Pluck::OFF }; 9],
            pluck_body: [Svf::new(108.0, 5.0), Svf::new(226.0, 6.0), Svf::new(430.0, 5.0)],
            pluck_lp: Lp1::hz(3600.0),
            keys: [Keys { p: 0.0, d: 0.0, env: 0.0, fall: 0.0, idx: 0.0, tine: 0.0, att: 0.0, left: 0.0, on: false, midi: 0 }; 12],
            trem: 0.0,
            pad: std::array::from_fn(|i| PadVoice { midi: 0, ph: [0.13 * i as f32 % 1.0, 0.37, 0.71], inc: [0.0; 3], env: 0.0, held: false }),
            pad_lp: [[Svf::new(600.0, 0.6); 2]; 2],
            pad_drift: [Drift::new(211, 0.07), Drift::new(212, 0.11), Drift::new(213, 0.19)],
            pad_hp: [Lp1::hz(190.0); 2],
            breath: (Pink::default(), Svf::new(900.0, 0.8)),
            felt: [Lp1::hz(620.0), Lp1::hz(620.0)],
            body: [263usize, 337, 419, 521].map(|n| (Delay::new(n + 1), n, Lp1::hz(1500.0))),
            brush: [Brush::default(); 4],
            brush_f: [Svf::new(1500.0, 0.5), Svf::new(6200.0, 0.6)],
            brush_lp: Lp1::hz(6000.0),
            beat: [(0.0, 0.0, 0.0, 0.0); 3],
            g: std::array::from_fn(|_| g()),
            cut: Glide::new(500.0, 1.5, 1.5),
        }
    }

    pub fn note(&mut self, inst: Inst, midi: u8, vel: f32, dur: f32) {
        let rng = &mut self.rng;
        match inst {
            Inst::Piano | Inst::Kalimba | Inst::Box | Inst::Bass => {
                for v in self.struck.iter_mut().filter(|v| v.on && v.left < f32::MAX) {
                    // Та же клавиша или новый бас: прежний звук мягко глушится.
                    if v.who == (inst, midi) || (inst == Inst::Bass && v.who.0 == Inst::Bass) {
                        v.release(0.12);
                    }
                }
                if let Some(v) = self.struck.iter_mut().find(|v| !v.on) {
                    v.start(inst, midi, vel, dur, rng);
                }
            }
            Inst::Pluck => {
                if let Some(v) = self.pluck.iter_mut().find(|v| !v.on) {
                    v.start(midi, vel, dur, rng);
                }
            }
            Inst::Keys => {
                if let Some(k) = self.keys.iter_mut().find(|k| !k.on) {
                    let t60 = 4.2 * 2f32.powf((60.0 - midi as f32) / 24.0);
                    *k = Keys { p: 0.0, d: midi_hz(midi as f32) / SR, env: 0.185 * vel, fall: (-6.908 / (t60 * SR)).exp(), idx: 0.24 * vel, tine: 0.026 * vel, att: 0.0, left: dur, on: true, midi };
                }
            }
            Inst::Swish | Inst::Tap => {
                if let Some(b) = self.brush.iter_mut().find(|b| b.len == 0.0) {
                    *b = Brush { t: 0.0, len: dur, amp: vel, tap: inst == Inst::Tap };
                }
            }
            Inst::Pulse => {
                if let Some(b) = self.beat.iter_mut().find(|b| b.1 < 1e-5) {
                    *b = (0.0, vel, 0.0, dur);
                }
            }
        }
    }

    /// Новый аккорд пэда: общие звуки тянутся, остальные голоса переливаются.
    pub fn chord(&mut self, notes: &[u8]) {
        for v in &mut self.pad {
            v.held &= notes.contains(&v.midi);
        }
        for n in notes {
            if self.pad.iter().any(|v| v.held && v.midi == *n) {
                continue;
            }
            // Затухающий голос той же высоты подхватывается, новый берётся только из смолкших.
            let free = self.pad.iter().position(|v| v.midi == *n && v.env > 0.0).or_else(|| self.pad.iter().position(|v| !v.held && v.env < 1e-4));
            if let Some(i) = free {
                let v = &mut self.pad[i];
                let f = midi_hz(*n as f32) / SR;
                (v.midi, v.held, v.inc) = (*n, true, [f * 0.9977, f * 1.0021, f * 1.0003]);
            }
        }
    }

    pub fn run(&mut self, m: &Mix, l: &mut Buf, r: &mut Buf, sl: &mut Buf, sr: &mut Buf) {
        let to = [m.pad, m.piano, m.pluck, m.kalimba, m.keys, m.bass, m.brush, m.pulse];
        let [g_pad, g_piano, g_pluck, g_kal, g_keys, g_bass, g_brush, g_pulse] = std::array::from_fn(|i| self.g[i].to(to[i]));
        // Модальные голоса.
        let mut felt: Buf = [0.0; BLOCK];
        let mut wood: Buf = [0.0; BLOCK];
        let mut tmp: Buf = [0.0; BLOCK];
        for v in self.struck.iter_mut().filter(|v| v.on) {
            v.run(&mut tmp);
            let g = match v.who.0 {
                Inst::Bass => g_bass,
                Inst::Piano => g_piano,
                _ => g_kal,
            };
            let to_body = if v.who.0 == Inst::Bass { 0.15 } else { 0.30 };
            let fall = 1.0 - 1.0 / (v.felt_fall.max(0.001) * SR);
            for i in 0..BLOCK {
                let x = tmp[i] * g.at(i);
                felt[i] += v.felt * g.at(i);
                v.felt *= fall;
                l[i] += x * v.pan.0;
                r[i] += x * v.pan.1;
                sl[i] += x * v.pan.0 * v.send;
                sr[i] += x * v.pan.1 * v.send;
                wood[i] += x * to_body;
            }
        }
        // Щипок с корпусом.
        tmp = [0.0; BLOCK];
        let mut pl: Buf = [0.0; BLOCK];
        let mut any = false;
        for v in self.pluck.iter_mut().filter(|v| v.on) {
            any = true;
            v.left -= DT;
            if v.left <= 0.0 && v.left > -DT {
                v.gain *= 0.90;
            }
            let mut peak = 0.0f32;
            for i in 0..BLOCK {
                let x = v.tick();
                peak = peak.max(x.abs());
                tmp[i] += x * v.pan.0;
                pl[i] += x * v.pan.1;
            }
            // Тишина должна продержаться дольше периода струны.
            v.quiet = if peak < 2e-5 { v.quiet + DT } else { 0.0 };
            v.on = v.quiet < 0.02;
        }
        if any || self.pluck_lp.z.abs() > 1e-6 {
            for i in 0..BLOCK {
                let g = g_pluck.at(i);
                let mono = self.pluck_lp.lp(tmp[i] + pl[i]) * 0.5;
                let b = self.pluck_body[0].bp(mono) * 0.8 + self.pluck_body[1].bp(mono) * 0.7 + self.pluck_body[2].bp(mono) * 0.35;
                let (a, c) = ((tmp[i] * 0.45 + mono * 0.55 + b) * g, (pl[i] * 0.45 + mono * 0.55 + b) * g);
                l[i] += a;
                r[i] += c;
                sl[i] += a * 0.32;
                sr[i] += c * 0.32;
            }
        }
        // Электропиано.
        self.trem = (self.trem + 4.3 * DT).fract();
        let t0 = sin_turn(self.trem);
        for k in self.keys.iter_mut().filter(|k| k.on) {
            k.left -= DT;
            if k.left <= 0.0 && k.left > -DT {
                k.fall = (-6.908 / (0.28 * SR)).exp();
            }
            let side = (0.5 + 0.12 * t0 + (k.midi as f32 - 60.0) * 0.012).clamp(0.2, 0.8);
            for i in 0..BLOCK {
                k.p = (k.p + k.d).fract();
                k.env *= k.fall;
                k.idx *= 0.999_975;
                k.tine *= 0.999_6;
                k.att = (k.att + 1.0 / 190.0).min(1.0);
                let m = sin_turn(k.p) * k.idx;
                let x = (sin_turn(k.p + m) + sin_turn(k.p * 7.0) * k.tine * 2.0) * k.env * k.att * g_keys.at(i);
                pour(l, r, sl, sr, i, x * (1.0 - side), x * side, 0.24);
            }
            k.on = k.env > 1e-5;
        }
        // Пэд.
        let d = [self.pad_drift[0].next(), self.pad_drift[1].next(), self.pad_drift[2].next()];
        let cut = self.cut.to(m.pad_cut).end() * (0.28 * d[0] + 0.12 * d[2]).exp();
        for (n, f) in self.pad_lp.iter_mut().enumerate() {
            let c = cut * if n == 0 { 1.0 + 0.10 * d[1] } else { 1.0 - 0.10 * d[1] };
            f[0].set(c, 0.62);
            f[1].set(c * 1.7, 0.6);
        }
        self.breath.1.set(cut * 1.25, 0.9);
        let mut pad = [[0.0f32; BLOCK]; 2];
        let (up, down) = (pole(1.5, DT), pole(0.95, DT));
        let mut total = 0.0;
        for v in &mut self.pad {
            if !v.held && v.env < 1e-4 {
                v.env = 0.0;
                continue;
            }
            let a = v.env;
            v.env += if v.held { (1.0 - v.env) * up } else { -v.env * down };
            total += v.env;
            let e = Ramp::line(a * a, v.env * v.env);
            let low = (62.0 - v.midi as f32).clamp(-12.0, 24.0) * 0.012 + 1.0;
            for i in 0..BLOCK {
                let g = e.at(i) * low;
                let s = sin_turn(v.ph[2]);
                v.ph[2] = (v.ph[2] + v.inc[2]).fract();
                let a = saw(&mut v.ph[0], v.inc[0]);
                let b = saw(&mut v.ph[1], v.inc[1]);
                pad[0][i] += (a * 0.8 + b * 0.25 + s * 0.8) * g;
                pad[1][i] += (b * 0.8 + a * 0.25 + s * 0.8) * g;
            }
        }
        for i in 0..BLOCK {
            let g = g_pad.at(i) * 0.018;
            let br = self.breath.1.bp(self.breath.0.tick(self.rng.white())) * total * 0.10;
            let mut o = [0.0; 2];
            for n in 0..2 {
                let x = self.pad_lp[n][0].lp(pad[n][i] + br);
                o[n] = self.pad_hp[n].hp(self.pad_lp[n][1].lp(x)) * g;
            }
            pour(l, r, sl, sr, i, o[0], o[1], 0.5);
        }
        // Войлок, дека, щётки, пульс.
        let mut sw = [0.0f32; 2];
        for i in 0..BLOCK {
            let w = self.rng.white();
            let f = self.felt[0].lp(w);
            let f = self.felt[1].lp(f) * felt[i] * 4.0;
            let drive = wood[i] + f * 0.4;
            let mut y = [0.0; 4];
            for (y, (d, n, _)) in y.iter_mut().zip(&self.body) {
                *y = d.tap(n - 1);
            }
            let s = (y[0] + y[1] + y[2] + y[3]) * 0.5;
            for (y, (d, _, lp)) in y.iter().zip(&mut self.body) {
                d.push(drive + 0.80 * lp.lp(y - s));
            }
            let mut wet = 0.0;
            let mut hf = 0.0;
            for b in &mut self.brush {
                if b.len == 0.0 {
                    continue;
                }
                b.t += 1.0 / SR;
                let t = b.t / b.len;
                if t >= 1.0 {
                    b.len = 0.0;
                    continue;
                }
                let e = if b.tap { step(0.0, 0.03, t) * (1.0 - t).powi(4) } else { sin_turn(t.powf(0.75) * 0.5).powi(2) * 0.42 };
                wet += e * b.amp;
                hf += if b.tap { 0.6 * e * b.amp } else { e * b.amp };
            }
            let gb = g_brush.at(i);
            sw[0] = self.brush_f[0].bp(w) * wet * 0.075;
            sw[1] = self.brush_lp.lp(self.brush_f[1].bp(w)) * hf * 0.045;
            let brush = (sw[0] + sw[1]) * gb;
            let mut low = 0.0;
            for b in &mut self.beat {
                if b.1 < 1e-5 {
                    continue;
                }
                b.2 = (b.2 + 1.0 / 260.0).min(1.0);
                b.3 *= 0.999_2;
                b.0 = (b.0 + (54.0 + 40.0 * b.3) / SR).fract();
                b.1 *= 0.999_55;
                low += (sin_turn(b.0) + 0.22 * sin_turn(b.0 * 2.0)) * b.1 * b.2;
            }
            let base = low * 0.20 * g_pulse.at(i) + f * 0.55;
            pour(l, r, sl, sr, i, base + brush * 0.92 + (y[0] - y[2]) * 0.16, base + brush * 1.08 + (y[1] - y[3]) * 0.16, 0.12);
        }
    }
}
#[inline(always)]
fn pour(l: &mut Buf, r: &mut Buf, sl: &mut Buf, sr: &mut Buf, i: usize, a: f32, b: f32, send: f32) {
    l[i] += a;
    r[i] += b;
    sl[i] += a * send;
    sr[i] += b * send;
}
