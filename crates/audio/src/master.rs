//! The master: DC removal and a look-ahead limiter.
use crate::dsp::*;

/// A look-ahead of 2.7 ms: the gain has time to drop before the peak, so the limiter does not rasp.
const AHEAD: usize = 128;
const CEIL: f32 = 0.84;

pub struct Master {
    hp: [Svf; 2],
    line: [Delay; 2],
    /// The minimum gain over pieces of the look-ahead window.
    mins: [f32; AHEAD / 16],
    cur: f32,
    at: usize,
    hold: f32,
    g: f32,
    g2: f32,
    release: f32,
    attack: f32,
    pub lowest: f32,
}
impl Master {
    pub fn new() -> Self {
        Self {
            hp: [Svf::new(24.0, 0.7); 2],
            line: [Delay::new(AHEAD + 1), Delay::new(AHEAD + 1)],
            mins: [1.0; AHEAD / 16],
            cur: 1.0,
            at: 0,
            hold: 1.0,
            g: 1.0,
            g2: 1.0,
            release: pole(0.18, 1.0 / SR),
            attack: pole(0.00042, 1.0 / SR),
            lowest: 1.0,
        }
    }
    pub fn run(&mut self, l: &mut Buf, r: &mut Buf) {
        for i in 0..BLOCK {
            let mut x = [self.hp[0].hp(l[i]), self.hp[1].hp(r[i])];
            if !(x[0].abs() + x[1].abs() < 1e6) {
                // This should never be reached, but NaN in headphones is worse than any pause.
                x = [0.0; 2];
                self.hp = [Svf::new(24.0, 0.7); 2];
            }
            let peak = x[0].abs().max(x[1].abs());
            let want = if peak > CEIL { CEIL / peak } else { 1.0 };
            self.cur = self.cur.min(want);
            self.at += 1;
            if self.at & 15 == 0 {
                self.mins[(self.at >> 4) & (AHEAD / 16 - 1)] = self.cur;
                self.cur = 1.0;
                self.hold = self.mins.iter().fold(1.0, |a: f32, b| a.min(*b));
            }
            let target = self.hold.min(self.cur);
            self.g += (target - self.g) * if target < self.g { self.attack } else { self.release };
            self.g2 += (self.g - self.g2) * self.attack;
            self.lowest = self.lowest.min(self.g2);
            for n in 0..2 {
                self.line[n].push(x[n]);
            }
            l[i] = (self.line[0].tap(AHEAD - 16) * self.g2).clamp(-0.89, 0.89);
            r[i] = (self.line[1].tap(AHEAD - 16) * self.g2).clamp(-0.89, 0.89);
        }
    }
}
