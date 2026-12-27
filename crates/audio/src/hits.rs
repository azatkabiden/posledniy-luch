//! One-off sounds: landing, pop, wood, fall, lantern, menu.
use crate::dsp::*;
use crate::kit::{Kit, P};
use crate::link::{Controls, Cue, Event, UiSound};
use crate::music::score::Chord;

pub struct Hits {
    kit: Kit,
    /// A chain of lights sings a phrase: how many notes have been sung and how many seconds since the
    /// last light.
    streak: (u32, f32),
    /// The last note of the phrase and the seconds until it (below zero if it has already sounded).
    sung: (u8, f32),
    since: f32,
}

/// Lights closer together than this, s, sing one phrase.
const CHAIN: f32 = 3.5;
/// The phrase of the lights: the game's motif ("la-do-SOL, fa-mi-do") and an answer that comes home. The notes adapt to
/// the chord.
const PHRASE: [u8; 16] = [69, 72, 79, 77, 76, 72, 74, 79, 81, 79, 77, 74, 76, 72, 67, 69];

/// Note `k` of the phrase over chord `ch`: the closest to the intended one that moves the same way from `prev`.
/// Anchor notes come from the chord, passing ones from its scale; two equal ones in a row are impossible.
fn sing(k: usize, prev: u8, ch: Chord) -> u8 {
    let want = PHRASE[k % PHRASE.len()] as i32;
    let up = k == 0 || want > PHRASE[(k - 1) % PHRASE.len()] as i32;
    let chord = ch.v.iter().fold(1u16 << (ch.bass % 12), |m, n| m | 1 << (n % 12));
    let mask = if k % 2 == 0 { chord } else { ch.scale };
    let fits = |n: i32| mask >> (n % 12) & 1 == 1 && (k == 0 || if up { n > prev as i32 } else { n < prev as i32 });
    (0..14).flat_map(|d| [want + d, want - d]).find(|n| (60..=86).contains(n) && fits(*n)).unwrap_or(want) as u8
}

impl Hits {
    pub fn new() -> Self {
        Self { kit: Kit::new(81, 8, 20, 16), streak: (0, 9.0), sung: (0, -9.0), since: 9.0 }
    }
    /// A wooden marimba bar: the menu speaks in the same key as the music.
    fn bar(&mut self, wait: f32, midi: f32, amp: f32, t60: f32) {
        let f = midi_hz(midi);
        self.kit.knock(wait, [(f, t60, 1.0), (f * 3.93, t60 * 0.3, 0.16), (f * 0.5, t60 * 0.5, 0.18), (f * 1.004, t60 * 0.7, 0.35)], amp, 0.0, 0.25, true);
    }

    pub fn event(&mut self, e: Event) {
        match e {
            Event::None => {}
            Event::Land { s, hard } => {
                let j = self.kit.vary(0.08);
                self.kit.thump(0.0, 104.0 * j, 46.0 * j, 0.50 * s, 0.20 + 0.10 * s);
                self.kit.puff(P { wait: 0.0, hz: 210.0 * j, slide: 0.6, q: 0.7, amp: 0.95 * s, rise: 0.004, fall: 0.22, grit: 0.0, pan: 0.0 });
                // A burst of snow: slightly later than the impact itself, wider and longer.
                let soft = 1.0 - 0.45 * hard;
                self.kit.puff(P { wait: 0.008, hz: 720.0 * j, slide: 0.55, q: 0.6, amp: 0.62 * s * soft, rise: 0.016, fall: 0.42 + 0.35 * s, grit: 0.55, pan: -0.45 });
                self.kit.puff(P { wait: 0.014, hz: 860.0 * j, slide: 0.5, q: 0.6, amp: 0.62 * s * soft, rise: 0.020, fall: 0.46 + 0.35 * s, grit: 0.55, pan: 0.45 });
                self.kit.puff(P { wait: 0.05, hz: 5600.0, slide: 0.7, q: 0.7, amp: 0.05 * s, rise: 0.05, fall: 0.8, grit: 0.8, pan: 0.0 });
                self.kit.knock(0.0, [(118.0 * j, 0.16, 1.0), (203.0 * j, 0.13, 0.7), (338.0 * j, 0.08, 0.4), (566.0 * j, 0.05, 0.2)], (0.06 + 0.20 * hard) * s, 0.0, 0.2, false);
            }
            Event::Jump { s } => {
                let j = self.kit.vary(0.06);
                self.kit.puff(P { wait: 0.0, hz: 620.0 * j, slide: 2.1, q: 0.9, amp: 0.30 * s, rise: 0.02, fall: 0.20, grit: 0.5, pan: 0.0 });
                self.kit.puff(P { wait: 0.03, hz: 420.0 * j, slide: 1.6, q: 0.8, amp: 0.20 * s, rise: 0.06, fall: 0.30, grit: 0.0, pan: 0.1 });
                self.kit.knock(0.0, [(176.0 * j, 0.11, 1.0), (301.0 * j, 0.08, 0.6), (512.0 * j, 0.05, 0.3), (840.0 * j, 0.03, 0.1)], 0.13 * s, 0.0, 0.2, false);
            }
            Event::Wood { s, pan: at } => {
                let j = self.kit.vary(0.10);
                self.kit.thump(0.0, 128.0 * j, 62.0 * j, 0.30 * s, 0.18);
                self.kit.knock(0.0, [(171.0 * j, 0.19, 1.0), (334.0 * j, 0.14, 0.62), (587.0 * j, 0.09, 0.36), (962.0 * j, 0.05, 0.15)], 0.36 * s, at, 0.4, false);
                self.kit.puff(P { wait: 0.0, hz: 330.0, slide: 0.7, q: 0.7, amp: 0.45 * s, rise: 0.004, fall: 0.14, grit: 0.0, pan: at });
                // Snow sifts down from the branches.
                self.kit.puff(P { wait: 0.05, hz: 1500.0, slide: 0.7, q: 0.6, amp: 0.10 * s, rise: 0.05, fall: 0.5, grit: 0.6, pan: at * 0.7 });
                self.kit.puff(P { wait: 0.28, hz: 460.0, slide: 0.6, q: 0.6, amp: 0.30 * s, rise: 0.14, fall: 0.8, grit: 0.35, pan: at * 0.5 });
                self.kit.puff(P { wait: 0.65, hz: 380.0, slide: 0.6, q: 0.6, amp: 0.16 * s, rise: 0.10, fall: 0.6, grit: 0.35, pan: at * -0.3 });
            }
            Event::Fall { s } => {
                let j = self.kit.vary(0.08);
                self.kit.thump(0.0, 86.0 * j, 42.0 * j, 0.42 * s, 0.30);
                self.kit.puff(P { wait: 0.0, hz: 270.0 * j, slide: 0.55, q: 0.6, amp: 0.85 * s, rise: 0.006, fall: 0.38, grit: 0.0, pan: 0.0 });
                self.kit.puff(P { wait: 0.02, hz: 640.0 * j, slide: 0.5, q: 0.6, amp: 0.50 * s, rise: 0.04, fall: 0.9, grit: 0.4, pan: -0.3 });
                self.kit.puff(P { wait: 0.05, hz: 760.0 * j, slide: 0.5, q: 0.6, amp: 0.45 * s, rise: 0.05, fall: 1.0, grit: 0.4, pan: 0.3 });
            }
            Event::Bump { s } => {
                let (j, at) = (self.kit.vary(0.15), self.kit.rng.range(-0.4, 0.4));
                self.kit.thump(0.0, 78.0 * j, 43.0 * j, 0.24 * s, 0.17);
                self.kit.puff(P { wait: 0.0, hz: 260.0 * j, slide: 0.6, q: 0.6, amp: 0.45 * s, rise: 0.008, fall: 0.24, grit: 0.0, pan: at * 0.4 });
                self.kit.puff(P { wait: 0.02, hz: 640.0 * j, slide: 0.5, q: 0.6, amp: 0.28 * s, rise: 0.03, fall: 0.45, grit: 0.5, pan: at });
            }
            Event::Tinkle { s } => {
                let j = self.kit.vary(0.03);
                let at = self.kit.rng.range(-0.25, 0.25);
                let m = [(1080.0 * j, 0.16, 1.0), (1630.0 * j, 0.10, 0.35), (2210.0 * j, 0.05, 0.08), (560.0 * j, 0.05, 0.7)];
                let a = 0.012 + 0.022 * s;
                self.kit.knock(0.0, m, a, at, 0.35, false);
                let later = self.kit.rng.range(0.055, 0.12);
                let a = a * self.kit.rng.range(0.3, 0.6);
                self.kit.knock(later, m, a, at, 0.35, false);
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
            Event::Rail { on, s, .. } => {
                // The voice of the rail itself is in `rail`; here is only the board: a soft "tok" on contact and
                // an even quieter one on leaving.
                let (j, a) = (self.kit.vary(0.07), if on { s } else { 0.35 * s });
                self.kit.knock(0.0, [(146.0 * j, 0.10, 1.0), (238.0 * j, 0.08, 0.8), (391.0 * j, 0.05, 0.40), (610.0 * j, 0.03, 0.12)], 0.17 * a, 0.0, 0.25, false);
                if on {
                    self.kit.thump(0.0, 122.0 * j, 72.0 * j, 0.20 * s, 0.13);
                    self.kit.puff(P { wait: 0.0, hz: 380.0 * j, slide: 0.6, q: 0.8, amp: 0.26 * s, rise: 0.008, fall: 0.09, grit: 0.0, pan: 0.0 });
                }
            }
            Event::Pole { s, pan } => {
                let j = self.kit.vary(0.10);
                // The steel tip in the crust and the dry click of the pole itself.
                self.kit.puff(P { wait: 0.0, hz: 2100.0 * j, slide: 0.5, q: 0.9, amp: 0.20 * s, rise: 0.002, fall: 0.06, grit: 0.3, pan });
                self.kit.puff(P { wait: 0.006, hz: 760.0 * j, slide: 0.6, q: 0.8, amp: 0.24 * s, rise: 0.004, fall: 0.10, grit: 0.4, pan });
                self.kit.knock(0.0, [(520.0 * j, 0.05, 1.0), (1240.0 * j, 0.035, 0.5), (2300.0 * j, 0.02, 0.2), (290.0 * j, 0.05, 0.6)], 0.045 * s, pan, 0.2, false);
            }
            // The rest sounds in the world, not at the rider.
            _ => {}
        }
    }

    /// Rewards and milestones: a few notes of the current chord. They go through the effects bus, so they are
    /// heard even without music. `wait` and `sixteenth`: seconds to the nearest eighth and sixteenth.
    pub fn chime(&mut self, cue: Cue, ch: Chord, wait: f32, sixteenth: f32) {
        let up = |k: usize| ch.v[k % 4] as f32 + 12.0 * (k / 4) as f32;
        match cue {
            Cue::Light => {
                if self.streak.1 < 0.09 {
                    return;
                }
                let next = if self.streak.1 < CHAIN { self.streak.0 + 1 } else { 0 };
                let n = sing(next as usize, if next == 0 { 0 } else { self.sung.0 }, ch);
                // A light answers at once; the nearest sixteenth pulls it in, and the phrase falls
                // into the beat.
                let t = if sixteenth < 0.10 { sixteenth } else { 0.0 };
                let t = t.max(self.sung.1 + 0.11);
                (self.streak, self.sung) = ((next, 0.0), (n, t));
                self.glass(t, n as f32, 0.075, 0.9, 0.0);
                self.glass(t + 0.07, n as f32 + 12.0, 0.022, 0.6, 0.2);
            }
            _ if self.since < 0.09 => {}
            Cue::Checkpoint => {
                self.since = 0.0;
                for (k, (i, t)) in [(1usize, 0.0), (2, 0.16), (4, 0.34)].into_iter().enumerate() {
                    self.glass(wait + t, up(i) + 12.0, 0.105 - 0.012 * k as f32, 1.3, -0.2 + 0.2 * k as f32);
                }
            }
            Cue::Goal => {
                self.since = 0.0;
                for (k, i) in [0usize, 1, 2, 3, 5].into_iter().enumerate() {
                    self.glass(wait + 0.085 * k as f32, up(i) + 12.0, 0.085, 1.1, -0.3 + 0.15 * k as f32);
                }
            }
            Cue::Caught => {
                self.since = 0.0;
                self.event(Event::Fall { s: 1.0 });
                self.kit.thump(0.0, 74.0, 31.0, 0.55, 0.75);
                self.kit.puff(P { wait: 0.0, hz: 150.0, slide: 0.5, q: 0.6, amp: 1.0, rise: 0.012, fall: 0.6, grit: 0.0, pan: 0.0 });
            }
            Cue::Finish => {}
        }
    }
    /// A glass bar: the same overtone series as the music box in the music, but with a wooden
    /// attack.
    fn glass(&mut self, wait: f32, midi: f32, amp: f32, t60: f32, side: f32) {
        let f = midi_hz(midi);
        self.kit.knock(wait, [(f, t60, 1.0), (f * 2.756, t60 * 0.20, 0.045), (f * 1.003, t60 * 1.3, 0.35), (f * 0.5, t60 * 0.3, 0.12)], amp, side, 0.6, false);
    }

    /// `ui` is a separate bus: the menu is heard even when paused.
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2], ui: &mut Buf) {
        // While the rider tumbles, snow sifts quietly around; the hits on the snow themselves
        // arrive as events.
        if c.tumble > 0.5 && self.kit.rng.chance(DT * (1.0 + 0.4 * c.speed.min(12.0))) {
            let s = self.kit.rng.range(0.25, 0.8) * (0.3 + 0.7 * step(0.5, 9.0, c.speed));
            let (at, hz) = (self.kit.rng.range(-0.5, 0.5), self.kit.rng.range(260.0, 620.0));
            self.kit.puff(P { wait: 0.0, hz, slide: 0.6, q: 0.6, amp: 0.30 * s, rise: 0.02, fall: 0.35, grit: 0.45, pan: at });
        }
        self.streak.1 += DT;
        self.sung.1 -= DT;
        self.since += DT;
        self.kit.run(out, send, ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::score::THEMES;

    /// Over any chord change the chain sings in scale, with no repeats in a row and no harsh top.
    #[test]
    fn lights_sing_a_phrase() {
        for section in THEMES.iter().flat_map(|t| &t.sections) {
            for first in 0..section.chords.len() {
                for pace in 1..6 {
                    let mut prev = 0;
                    for k in 0..40 {
                        let ch = section.chords[(first + k / pace) % section.chords.len()];
                        let n = sing(k, prev, ch);
                        assert!(n != prev && (60..=86).contains(&n) && ch.scale >> (n % 12) & 1 == 1, "{k}: {prev} -> {n}, {ch:?}");
                        prev = n;
                    }
                }
            }
        }
    }
}
