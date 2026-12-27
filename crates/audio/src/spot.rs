//! The place of a sound in space.
use crate::dsp::*;
use crate::link::Source;

/// Panning, distance, air and head shadow for one source.
pub struct Spot {
    g: [Glide; 2],
    send: Glide,
    cut: Glide,
    air: [Lp1; 2],
}
impl Spot {
    pub fn new() -> Self {
        let g = || Glide::new(0.0, 0.09, 0.09);
        Self { g: [g(), g()], send: g(), cut: Glide::new(4000.0, 0.09, 0.09), air: [Lp1::hz(4000.0); 2] }
    }
    pub fn audible(&self, s: &Source) -> bool {
        s.gain > 2e-4 || self.g[0].v + self.g[1].v > 2e-5
    }
    pub fn mix(&mut self, x: &Buf, s: &Source, level: f32, wet: f32, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let (l, r) = pan(s.pan * 0.85);
        let gl = self.g[0].to(l * s.gain * level);
        let gr = self.g[1].to(r * s.gain * level);
        // Reflected sound fades with distance more slowly than direct sound: that is how the ear
        // hears distance.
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
