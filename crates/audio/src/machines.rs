//! People and machines of the levels: the snowcat, sleigh, sawmill, snow gun, rope bridge. And the icy wind
//! of the couloir.
use crate::dsp::*;
use crate::link::*;
use crate::spot::Spot;
use crate::village::Creak;

const FIRST: usize = SAW;
struct Diesel {
    rng: Rng,
    /// Phase by firings and the cylinder number: each has its own strength, which gives the uneven
    /// rumble.
    ph: f32,
    cyl: usize,
    pulse: f32,
    lp: Lp1,
    body: [Svf; 3],
    clank: Svf,
    clank_t: f32,
    clank_e: f32,
    rpm: Drift,
    rev: Glide,
    beep: (f32, f32, Glide),
}
struct Saw {
    rng: Rng,
    wait: f32,
    /// Sawing a board: the share of time and the length.
    cut: (f32, f32),
    ph: [f32; 2],
    lp: Svf,
    teeth: Svf,
    load: Glide,
    creak: Creak,
}
pub struct Machines {
    spots: [Spot; SLEIGH - SAW + 1],
    diesel: Diesel,
    saw: Saw,
    bells: Modes<8>,
    jog: (f32, u32),
    snow: [Svf; 2],
    rope: Creak,
    pink: Pink,
    rng: Rng,
    ice: [([Svf; 3], Pink); 2],
    ice_d: [Drift; 4],
    ice_g: Glide,
}
/// Sleigh bells of different castings: notes of the F major pentatonic, so the sleigh is in tune
/// with the waltz.
const BELLS: [f32; 8] = [1046.5, 1174.7, 1318.5, 1568.0, 1760.0, 2093.0, 2349.3, 2637.0];

impl Machines {
    pub fn new() -> Self {
        let mut bells = Modes::SILENT;
        for (i, f) in BELLS.into_iter().enumerate() {
            bells.tune(i, f * (1.0 + 0.004 * (i as f32 * 2.3).sin()), 0.26 - 0.022 * i as f32);
        }
        let ice = || ([Svf::new(520.0, 9.0), Svf::new(870.0, 11.0), Svf::new(210.0, 1.4)], Pink::default());
        Self {
            spots: std::array::from_fn(|_| Spot::new()),
            diesel: Diesel {
                rng: Rng::new(351), ph: 0.0, cyl: 0, pulse: 0.0, lp: Lp1::hz(520.0), body: [Svf::new(74.0, 1.6), Svf::new(148.0, 1.8), Svf::new(410.0, 1.3)],
                clank: Svf::new(980.0, 2.2), clank_t: 0.0, clank_e: 0.0, rpm: Drift::new(352, 0.4), rev: Glide::new(0.0, 0.8, 0.8), beep: (0.0, 0.0, Glide::new(0.0, 0.012, 0.02)),
            },
            saw: Saw { rng: Rng::new(361), wait: 2.0, cut: (1.0, 1.0), ph: [0.0; 2], lp: Svf::new(900.0, 0.8), teeth: Svf::new(1500.0, 1.4), load: Glide::new(0.0, 0.25, 0.5), creak: Creak::new(362, [196.0, 440.0, 830.0], (4.0, 11.0)) },
            bells,
            jog: (0.0, 0),
            snow: [Svf::new(1100.0, 0.5), Svf::new(3200.0, 0.6)],
            rope: Creak::new(363, [250.0, 560.0, 940.0], (1.2, 3.8)),
            pink: Pink::default(),
            rng: Rng::new(364),
            ice: [ice(), ice()],
            ice_d: [Drift::new(371, 0.13), Drift::new(372, 0.23), Drift::new(373, 0.9), Drift::new(374, 0.31)],
            ice_g: Glide::new(0.0, 1.2, 1.5),
        }
    }
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let [ol, or] = out;
        let [sl, sr] = send;
        let mut x: Buf = [0.0; BLOCK];
        macro_rules! at {
            ($i:expr, $level:expr, $wet:expr, $make:block) => {
                if self.spots[$i - FIRST].audible(&c.src[$i]) {
                    $make
                    self.spots[$i - FIRST].mix(&x, &c.src[$i], $level, $wet, [&mut *ol, &mut *or], [&mut *sl, &mut *sr]);
                }
            };
        }
        at!(GROOMER, 0.60, 0.3, {
            let d = &mut self.diesel;
            let rev = d.rev.to((c.groomer_speed / 5.0).min(1.0)).end();
            let fire = (44.0 + 26.0 * rev) * (1.0 + 0.03 * d.rpm.next());
            // The reversing beep: a soft C, half a second on, half a second off, while the machine
            // crawls.
            d.beep.0 = (d.beep.0 + DT / 0.94).fract();
            let beep = d.beep.2.to(if d.beep.0 < 0.46 && c.groomer_speed > 0.4 { 1.0 } else { 0.0 });
            let track = c.groomer_speed.max(0.0) / 0.17 / SR;
            for (i, o) in x.iter_mut().enumerate() {
                d.ph += fire / SR;
                if d.ph >= 1.0 {
                    d.ph -= 1.0;
                    d.cyl = (d.cyl + 1) % 6;
                    d.pulse += [1.0, 0.82, 0.93, 1.08, 0.78, 0.98][d.cyl] * (1.0 + 0.08 * d.rng.white());
                }
                d.pulse *= 0.9945;
                let w = d.rng.white();
                // The tracks: link by link.
                d.clank_t += track;
                if d.clank_t >= 1.0 {
                    d.clank_t -= 1.0;
                    d.clank_e = 0.5 + 0.5 * d.rng.unit();
                }
                d.clank_e *= 0.9975;
                let p = d.lp.lp(d.pulse - 0.45 + w * 0.10 * d.pulse);
                d.beep.1 = (d.beep.1 + 1046.5 / SR).fract();
                *o = d.body[0].bp(p) * 0.9 + d.body[1].bp(p) * 0.6 + d.body[2].bp(p) * 0.35 + d.clank.bp(w * d.clank_e) * 0.16 + sin_turn(d.beep.1) * beep.at(i) * 0.050;
            }
        });
        at!(SLEIGH, 1.7, 0.5, {
            // A trot: a strong and a weak beat, each shaking a handful of bells.
            self.jog.0 += DT * (2.6 + 0.16 * c.sleigh_speed.min(10.0)) * if c.sleigh_speed > 0.3 { 1.0 } else { 0.12 };
            if self.jog.0 >= 1.0 {
                self.jog.0 = self.jog.0.fract() + 0.05 * self.rng.white();
                self.jog.1 += 1;
                let a = if self.jog.1 % 2 == 0 { 0.075 } else { 0.045 };
                for k in 0..8 {
                    if self.rng.chance(0.62) {
                        self.bells.hit(k, a * self.rng.range(0.4, 1.0) * (1.0 - 0.115 * k as f32));
                    }
                }
            }
            let v = (c.sleigh_speed / 6.0).min(1.2);
            for o in &mut x {
                let p = self.pink.tick(self.rng.white());
                *o = self.bells.tick(0.0) + self.snow[0].bp(p) * 0.16 * v;
            }
        });
        at!(SAW, 1.35, 1.0, {
            let s = &mut self.saw;
            if s.cut.0 >= 1.0 {
                s.wait -= DT;
                if s.wait <= 0.0 {
                    s.wait = s.rng.range(5.0, 12.0);
                    s.cut = (0.0, s.rng.range(1.8, 3.4));
                }
            } else {
                s.cut.0 = (s.cut.0 + DT / s.cut.1).min(1.0);
            }
            // The saw howls on G, and when it bites into a board it sags by a tone and thickens.
            let load = s.load.to(if s.cut.0 < 1.0 { 1.0 } else { 0.0 });
            let l = load.end();
            let hz = 196.0 * (1.0 - 0.11 * l);
            s.lp.set(520.0 + 800.0 * l, 0.8);
            s.creak.run(&mut x, 58.0);
            for (i, o) in x.iter_mut().enumerate() {
                for (p, k) in s.ph.iter_mut().zip([1.0, 1.0045]) {
                    *p = (*p + hz * k / SR).fract();
                }
                let tone = (s.ph[0] - 0.5) + (s.ph[1] - 0.5);
                let w = s.rng.white();
                let bite = s.teeth.bp(w * (0.35 + 0.65 * s.ph[0]));
                *o = *o * 0.9 + s.lp.lp(tone) * (0.018 + 0.085 * load.at(i)) + bite * 0.12 * load.at(i);
            }
        });
        at!(BRIDGE, 0.55, 0.3, {
            self.rope.run(&mut x, 52.0);
        });
        at!(SNOWGUN, 0.20, 0.2, {
            for o in &mut x {
                let p = self.pink.tick(self.rng.white());
                *o = self.snow[0].bp(p) * 0.8 + self.snow[1].bp(p) * 0.5;
            }
        });
        // The couloir: the wind sings in the icy ribs. Two narrow voices creep independently, with a low
        // moan below them.
        let gully = if c.level.info().gully { (1.0 - 0.8 * c.forest) * (0.35 + 0.65 * (c.air / 18.0).min(1.3)) } else { 0.0 };
        let g = self.ice_g.to(gully);
        if !g.silent() {
            let d: [f32; 4] = std::array::from_fn(|i| self.ice_d[i].next());
            let gust = (0.7 * d[3] + 0.3 * d[2]).exp();
            for (n, (f, pink)) in self.ice.iter_mut().enumerate() {
                let s = if n == 0 { 1.0 } else { -1.0 };
                f[0].set(480.0 + 110.0 * d[0] + 26.0 * s * d[1], 9.0);
                f[1].set(790.0 + 150.0 * d[1] - 40.0 * s * d[0], 11.0);
                f[2].set(190.0 + 50.0 * d[3], 1.4);
                let o = if n == 0 { &mut *ol } else { &mut *or };
                let e = if n == 0 { &mut *sl } else { &mut *sr };
                for i in 0..BLOCK {
                    let p = pink.tick(self.rng.white());
                    let y = (f[0].bp(p) * (0.30 + 0.14 * s * d[2]) + f[1].bp(p) * 0.20 + f[2].bp(p) * 0.55) * g.at(i) * gust * 0.21;
                    o[i] += y;
                    e[i] += y * 0.5;
                }
            }
        }
    }
}
