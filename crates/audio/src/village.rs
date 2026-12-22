//! Звуки мира с местом в пространстве: костёр, камины, колокол, фонари, подъёмник, собака, ручей.
use crate::dsp::*;
use crate::link::*;

/// Панорама, расстояние, воздух и тень головы для одного источника.
struct Spot {
    g: [Glide; 2],
    send: Glide,
    cut: Glide,
    air: [Lp1; 2],
}
impl Spot {
    fn new() -> Self {
        let g = || Glide::new(0.0, 0.09, 0.09);
        Self { g: [g(), g()], send: g(), cut: Glide::new(4000.0, 0.09, 0.09), air: [Lp1::hz(4000.0); 2] }
    }
    fn audible(&self, s: &Source) -> bool {
        s.gain > 2e-4 || self.g[0].v + self.g[1].v > 2e-5
    }
    fn mix(&mut self, x: &Buf, s: &Source, level: f32, wet: f32, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let (l, r) = pan(s.pan * 0.85);
        let gl = self.g[0].to(l * s.gain * level);
        let gr = self.g[1].to(r * s.gain * level);
        // Отражённый звук гаснет с расстоянием медленнее прямого: по этому ухо и слышит даль.
        let ws = self.send.to(s.gain.max(0.0).powf(0.7) * level * wet);
        let cut = self.cut.to(14_000.0 / (1.0 + s.dist / 70.0) * (1.0 - 0.45 * s.rear)).end();
        self.air[0].set(cut * (1.0 - 0.4 * s.pan.max(0.0)));
        self.air[1].set(cut * (1.0 + 0.4 * s.pan.min(0.0)));
        let [ol, or] = out;
        let [sl, sr] = send;
        for i in 0..BLOCK {
            let a = self.air[0].lp(x[i]);
            let b = self.air[1].lp(x[i]);
            ol[i] += a * gl.at(i);
            or[i] += b * gr.at(i);
            let w = (a + b) * 0.5 * ws.at(i);
            sl[i] += w;
            sr[i] += w;
        }
    }
}

struct Fire {
    rng: Rng,
    low: [Svf; 2],
    flick: [Drift; 2],
    crack: [(Svf, f32, f32); 4],
    next: usize,
    burst: f32,
    /// Доля треска: у камина за стеной его почти нет.
    snap: f32,
}
impl Fire {
    fn new(seed: u32, snap: f32) -> Self {
        Self { rng: Rng::new(seed), low: [Svf::new(130.0, 0.7), Svf::new(420.0, 0.8)], flick: [Drift::new(seed + 1, 7.0), Drift::new(seed + 2, 1.1)], crack: [(Svf::new(1200.0, 2.0), 0.0, 0.99); 4], next: 0, burst: 0.0, snap }
    }
    fn run(&mut self, out: &mut Buf) {
        let f = (0.55 * self.flick[0].next() + 0.5 * self.flick[1].next()).exp();
        if self.rng.chance(1.1 * DT) {
            self.burst = self.rng.range(8.0, 38.0);
        }
        self.burst *= 1.0 - DT / 0.12;
        let rate = (2.4 + self.burst) * DT;
        if self.rng.chance(rate) {
            let u = self.rng.unit();
            let big = u > 0.93;
            let hz = if big { self.rng.range(380.0, 700.0) } else { self.rng.range(800.0, 2700.0) };
            let c = &mut self.crack[self.next];
            if c.1 < 0.01 {
                c.0.set(hz, 1.8);
                c.1 = (if big { 0.95 } else { 0.20 + 1.1 * u * u }) * self.snap;
                c.2 = 1.0 - 1.0 / (if big { 0.012 } else { self.rng.range(0.0015, 0.005) } * SR);
                self.next = (self.next + 1) % 4;
            }
        }
        for o in out.iter_mut() {
            let w = self.rng.white();
            let mut x = (self.low[0].bp(w) * 0.36 + self.low[1].bp(w) * 0.12) * f * 0.24;
            for c in &mut self.crack {
                x += c.0.bp(w * c.1);
                c.1 *= c.2;
            }
            *o = x;
        }
    }
}

/// Скрип металла или дерева: прилипание и срыв через резонансы.
struct Creak {
    rng: Rng,
    wait: f32,
    t: f32,
    len: f32,
    hz: f32,
    bend: f32,
    phase: f32,
    pulse: f32,
    body: [Svf; 3],
    lp: Lp1,
    every: (f32, f32),
}
impl Creak {
    fn new(seed: u32, body: [f32; 3], every: (f32, f32)) -> Self {
        let mut rng = Rng::new(seed);
        let wait = rng.range(1.0, every.1);
        Self { rng, wait, t: 1.0, len: 1.0, hz: 100.0, bend: 0.0, phase: 0.0, pulse: 0.0, body: body.map(|f| Svf::new(f, 9.0)), lp: Lp1::hz(1400.0), every }
    }
    fn run(&mut self, out: &mut Buf, base: f32) {
        if self.t >= 1.0 {
            self.wait -= DT;
            if self.wait <= 0.0 {
                self.wait = self.rng.range(self.every.0, self.every.1);
                (self.t, self.len) = (0.0, self.rng.range(0.35, 0.8));
                self.hz = base * self.rng.range(0.85, 1.2);
                self.bend = self.rng.range(-0.25, 0.4);
            }
        }
        for o in out.iter_mut() {
            let mut x = 0.0;
            if self.t < 1.0 {
                self.t += 1.0 / (self.len * SR);
                let e = sin_turn(self.t.min(1.0) * 0.5);
                self.phase += self.hz * (1.0 + self.bend * self.t) / SR;
                if self.phase >= 1.0 {
                    self.phase -= 1.0 + 0.10 * self.rng.white();
                    self.pulse = 0.6 + 0.4 * self.rng.unit();
                }
                self.pulse *= 0.985;
                x = self.lp.lp(self.pulse) * e * e;
            }
            *o = self.body[0].bp(x) + 0.6 * self.body[1].bp(x) + 0.3 * self.body[2].bp(x);
        }
    }
}

/// Два-три глухих «вуф» издалека.
struct Dog {
    rng: Rng,
    wait: f32,
    left: u32,
    t: f32,
    pitch: f32,
    phase: f32,
    form: [Svf; 2],
    lp: Lp1,
}
impl Dog {
    fn run(&mut self, out: &mut Buf) {
        if self.t >= 1.0 {
            self.wait -= DT;
            if self.wait <= 0.0 {
                self.t = 0.0;
                if self.left == 0 {
                    self.left = 1 + (self.rng.unit() * 3.0) as u32;
                    self.pitch = self.rng.range(230.0, 260.0);
                }
                self.left -= 1;
                self.wait = if self.left > 0 { self.rng.range(0.22, 0.5) } else { self.rng.range(45.0, 110.0) };
            }
        }
        for o in out.iter_mut() {
            let mut x = 0.0;
            if self.t < 1.0 {
                self.t += 1.0 / (0.17 * SR);
                let t = self.t.min(1.0);
                let e = step(0.0, 0.12, t) * (1.0 - t).powi(2);
                let bow = sin_turn((t * 1.3).min(1.0) * 0.5);
                self.phase = (self.phase + self.pitch * (0.8 + 0.7 * bow) / SR).fract();
                let saw = soft(3.0 * sin_turn(self.phase) + 1.2 * sin_turn(self.phase * 2.0));
                x = (saw * 0.8 + self.rng.white() * 0.35) * e;
            }
            *o = self.lp.lp(self.form[0].bp(x) + 0.5 * self.form[1].bp(x));
        }
    }
}

struct Bell {
    m: [Modes<8>; 2],
    soft: Lp1,
    wait: f32,
    left: u32,
}
/// Колокол настроен на ля: его малая терция (до) и квинта (ми) принадлежат фа мажору, в котором играет музыка.
const BELL_A: f32 = 220.0;
impl Bell {
    fn new() -> Self {
        let mut b = Self { m: [Modes::SILENT; 2], soft: Lp1::hz(2600.0), wait: 9.0, left: 0 };
        let part = [(0.5, 9.0), (1.0, 6.5), (1.189, 5.0), (1.498, 3.6), (2.0, 4.2), (2.52, 1.8), (3.0, 1.4), (4.16, 0.8)];
        for (i, (r, t)) in part.into_iter().enumerate() {
            b.m[0].tune(i, BELL_A * r, t);
            // Неидеальное литьё: у каждой моды близнец, от него медленные биения.
            b.m[1].tune(i, BELL_A * r + 0.35 + 0.12 * i as f32, t * 0.9);
        }
        b
    }
    fn strike(&mut self, a: f32) {
        for (i, g) in [0.55, 0.9, 0.75, 0.30, 0.62, 0.24, 0.18, 0.10].into_iter().enumerate() {
            self.m[0].hit(i, a * g * 0.5);
            self.m[1].hit(i, a * g * 0.4);
        }
    }
}

/// Ручей: пузырьки, каждый из которых чирикает вверх.
struct Brook {
    rng: Rng,
    bub: [(f32, f32, f32, f32); 10],
    wash: Svf,
}

pub struct Village {
    spots: [Spot; SOURCES],
    fire: [Fire; 2],
    bell: Bell,
    lamps: [Creak; 2],
    lifts: [Creak; 2],
    cable: (f32, f32, Svf),
    clack: Modes<3>,
    clack_t: f32,
    hum: ([Pink; 2], [Svf; 3], [Drift; 3], Rng),
    dog: Dog,
    brook: Brook,
    pub mask: u32,
}
impl Village {
    pub fn new() -> Self {
        let mut clack = Modes::SILENT;
        for (i, (f, t)) in [(214.0, 0.09), (467.0, 0.06), (893.0, 0.03)].into_iter().enumerate() {
            clack.tune(i, f, t);
        }
        Self {
            spots: std::array::from_fn(|_| Spot::new()),
            fire: [Fire::new(101, 1.0), Fire::new(111, 0.35)],
            bell: Bell::new(),
            lamps: [Creak::new(121, [540.0, 1130.0, 1720.0], (5.0, 14.0)), Creak::new(122, [610.0, 1240.0, 1860.0], (6.0, 17.0))],
            lifts: [Creak::new(123, [310.0, 660.0, 1180.0], (3.0, 9.0)), Creak::new(124, [280.0, 720.0, 1060.0], (4.0, 11.0))],
            cable: (0.0, 0.0, Svf::new(240.0, 2.0)),
            clack,
            clack_t: 2.0,
            hum: ([Pink::default(), Pink::default()], [Svf::new(170.0, 1.0), Svf::new(340.0, 2.0), Svf::new(520.0, 2.4)], [Drift::new(131, 0.3), Drift::new(132, 3.6), Drift::new(133, 4.7)], Rng::new(134)),
            dog: Dog { rng: Rng::new(141), wait: 14.0, left: 0, t: 1.0, pitch: 240.0, phase: 0.0, form: [Svf::new(520.0, 2.2), Svf::new(980.0, 2.6)], lp: Lp1::hz(850.0) },
            brook: Brook { rng: Rng::new(151), bub: [(0.0, 0.0, 0.0, 0.0); 10], wash: Svf::new(700.0, 0.5) },
            mask: !0,
        }
    }
    /// `tonic`: в этот блок музыка начала такт на аккорде, с которым колокол созвучен.
    pub fn run(&mut self, c: &Controls, tonic: bool, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let [ol, or] = out;
        let [sl, sr] = send;
        let mut x: Buf = [0.0; BLOCK];
        let evening = step(0.5, 0.72, c.tod);
        let on = |spots: &[Spot; SOURCES], mask: u32, i: usize| mask >> i & 1 == 1 && spots[i].audible(&c.src[i]);
        macro_rules! place {
            ($i:expr, $level:expr, $wet:expr) => {
                self.spots[$i].mix(&x, &c.src[$i], $level, $wet, [&mut *ol, &mut *or], [&mut *sl, &mut *sr])
            };
        }
        if on(&self.spots, self.mask, FIRE) {
            self.fire[0].run(&mut x);
            place!(FIRE, 6.0, 0.08);
        }
        if on(&self.spots, self.mask, HEARTH) {
            self.fire[1].run(&mut x);
            place!(HEARTH, 0.9, 0.2);
        }
        // Колокол звонит редко и только в сильную долю подходящего аккорда.
        self.bell.wait -= DT * evening;
        if self.bell.wait <= 0.0 && (tonic || self.bell.left > 0 || self.bell.wait < -12.0) {
            if self.bell.left == 0 {
                self.bell.left = 3;
            }
            self.bell.left -= 1;
            self.bell.strike([0.7, 0.85, 1.0][self.bell.left.min(2) as usize]);
            self.bell.wait = if self.bell.left > 0 { 3.0 } else { 75.0 };
        }
        if on(&self.spots, self.mask, CHAPEL) {
            for o in x.iter_mut() {
                *o = self.bell.soft.lp(self.bell.m[0].tick(0.0) + self.bell.m[1].tick(0.0));
            }
            place!(CHAPEL, 0.075 * evening, 1.0);
        }
        for i in 0..2 {
            if on(&self.spots, self.mask, LAMP_A + i) {
                self.lamps[i].run(&mut x, 96.0);
                place!(LAMP_A + i, 0.48, 0.4);
            }
            if on(&self.spots, self.mask, LIFT_A + i) {
                self.lifts[i].run(&mut x, 62.0);
                if i == 0 {
                    // Ролики подъёмника: «тук-тук», когда проходит зажим кресла.
                    self.clack_t -= DT;
                    if self.clack_t <= 0.0 {
                        let second = self.cable.1 > 0.0;
                        self.cable.1 = if second { 0.0 } else { 1.0 };
                        self.clack_t = if second { 5.6 } else { 0.21 };
                        for m in 0..3 {
                            self.clack.hit(m, [0.30, 0.16, 0.06][m] * if second { 0.7 } else { 1.0 });
                        }
                    }
                    for o in x.iter_mut() {
                        self.cable.0 = (self.cable.0 + 58.27 / SR).fract();
                        let hum = soft(1.8 * sin_turn(self.cable.0) + 0.7 * sin_turn(self.cable.0 * 2.0));
                        *o += self.clack.tick(0.0) + self.cable.2.bp(hum) * 0.022;
                    }
                }
                place!(LIFT_A + i, 0.22, 0.5);
            }
        }
        if on(&self.spots, self.mask, HUM) {
            // Уют издалека: тёплый гул и неразборчивые голоса за окнами, скорее намёк, чем речь.
            let d: [f32; 3] = std::array::from_fn(|i| self.hum.2[i].next());
            let (a, b) = ((0.8 * d[1] - 0.2).exp(), (0.8 * d[2] - 0.2).exp());
            self.hum.1[1].set(330.0 + 50.0 * d[2], 2.4);
            self.hum.1[2].set(540.0 + 110.0 * d[1], 2.8);
            for o in x.iter_mut() {
                let p = self.hum.0[0].tick(self.hum.3.white());
                *o = self.hum.1[0].bp(p) * (0.8 + 0.2 * d[0]) + self.hum.1[1].bp(p) * 0.45 * a + self.hum.1[2].bp(p) * 0.28 * b;
            }
            place!(HUM, 0.62 * evening, 0.5);
        }
        if evening > 0.5 && on(&self.spots, self.mask, DOG) {
            self.dog.run(&mut x);
            place!(DOG, 0.19, 1.4);
        }
        if on(&self.spots, self.mask, BROOK) {
            let b = &mut self.brook;
            if b.rng.chance(46.0 * DT)
                && let Some(q) = b.bub.iter_mut().find(|q| q.2 < 1e-4)
            {
                let u = b.rng.unit();
                *q = (0.0, 380.0 + 1100.0 * u * u, b.rng.range(0.04, 0.26) * (1.1 - 0.7 * u), 1.0 - 1.0 / (b.rng.range(0.007, 0.022) * SR));
            }
            for o in x.iter_mut() {
                *o = b.wash.bp(b.rng.white()) * 0.035;
                for q in &mut b.bub {
                    q.0 = (q.0 + q.1 / SR).fract();
                    q.1 *= 1.000_15;
                    *o += sin_turn(q.0) * q.2;
                    q.2 *= q.3;
                }
            }
            place!(BROOK, 0.30, 0.2);
        }
    }
}
