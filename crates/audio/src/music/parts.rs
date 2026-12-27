//! The parts of a single bar: drums, bass, chords, melody, glass and whatever makes the levels differ from
//! each other.
use super::*;

/// Chord patterns: beat, duration, strength.
const COMP: [&[(f32, f32, f32)]; 5] = [
    &[(0.0, 3.5, 0.56)],
    &[(0.0, 1.5, 0.54), (1.75, 2.0, 0.42)],
    &[(0.0, 0.9, 0.42), (1.5, 2.2, 0.50)],
    &[(0.0, 1.1, 0.52), (1.5, 0.6, 0.34), (2.75, 1.2, 0.46)],
    &[(0.0, 2.2, 0.54), (2.5, 1.3, 0.42)],
];
/// The short stabs of a chase.
const STABS: [&[(f32, f32, f32)]; 3] = [&[(0.0, 0.9, 0.52), (2.75, 0.5, 0.44)], &[(0.5, 0.45, 0.44), (1.75, 0.45, 0.40), (3.0, 0.8, 0.46)], &[(0.0, 0.5, 0.50), (0.75, 0.5, 0.40), (2.5, 1.2, 0.46)]];
/// The answer in a rest of the melody: beat and which note of the chord.
const REPLY: [&[(f32, usize)]; 3] = [&[(1.0, 1), (1.5, 2), (2.5, 3)], &[(0.5, 2), (1.0, 3), (1.75, 1), (2.5, 2)], &[(2.0, 3), (2.5, 2), (3.25, 1)]];
/// Wood blocks of the sawmill: the sixteenth and which of the three.
const WOOD: [&[(u8, u8, f32)]; 3] = [&[(2, 0, 0.55), (5, 1, 0.70), (8, 0, 0.45), (11, 1, 0.72), (14, 2, 0.55)], &[(0, 2, 0.50), (3, 0, 0.72), (6, 1, 0.50), (9, 0, 0.55), (13, 1, 0.68)], &[(3, 1, 0.70), (4, 0, 0.42), (7, 2, 0.60), (11, 0, 0.72), (15, 1, 0.52)]];

impl Music {
    /// Plays one bar of the current theme.
    pub(super) fn measure(&mut self) {
        let th = &THEMES[self.theme];
        let sec = &th.sections[self.plan.section];
        let (bar, bars) = (self.bar, sec.chords.len());
        let (ch, next) = (sec.chords[bar], sec.chords[(bar + 1) % bars]);
        self.tonic = matches!(ch.bass, 41 | 45) && ch.v.contains(&60) && ch.scale >> 4 & 1 == 1;
        let beat = 60.0 / (th.style.bpm * (1.0 + 0.005 * self.tempo.advance(0.31)));
        let len = BEATS as f32 * beat;
        self.left += len;
        (self.beat, self.len, self.now) = (beat, len, ch);
        self.band.chord(&ch.v);

        let chase = matches!(self.scene, Scene::Hunt | Scene::Slide);
        let kit = self.plan.kit[(bar >= self.plan.enter) as usize];
        let kit = if self.plan.intro && bar < 2 { Kit::Out } else { kit };
        // While the rider stands still the beat plays under its breath: this is music by the lift,
        // not a run.
        let kit = if !chase && self.ride < 0.04 && kit == Kit::Full && self.theme != FINALE { Kit::Soft } else { kit };
        let soon = self.plan.kit[(bar + 1 >= self.plan.enter) as usize];
        let arc = (0.92 + 0.12 * (std::f32::consts::PI * (bar as f32 + 0.5) / bars as f32).sin()) * if chase { 0.86 + 0.18 * self.heat } else { 1.0 };

        self.drums(kit, soon > kit, bar, bars);
        self.bass(kit, ch, next, bar, arc);
        self.chords(kit, ch, bar, bars, arc);
        let notes = self.plan.phrase.map_or(&[][..], |p| sec.phrases[p % sec.phrases.len()][bar]);
        self.melody(notes, ch, bar, bars, arc);
        if notes.is_empty() && !chase {
            if self.plan.phrase.is_none() && bar % 2 == 1 {
                self.reply(ch, arc);
            } else if self.rng.chance(th.style.bells) {
                self.glass(ch, arc);
            }
        }
        if kit == Kit::Out && !chase {
            self.music_box(ch, bar, arc);
        }
        match self.theme {
            MILL => self.wood(kit),
            LANTERNS | FINALE => self.feast(kit, ch, arc),
            SLIDE => self.rumble(ch, bar, bars),
            _ => {}
        }
        self.bar += 1;
    }

    fn drums(&mut self, kit: Kit, rise: bool, bar: usize, bars: usize) {
        let style = &THEMES[self.theme].style;
        let chase = matches!(self.scene, Scene::Hunt | Scene::Slide);
        let (h, ride) = (self.heat, self.ride);
        let last = bar + 1 == bars;
        // A fill: always at the end of the eight bars, sometimes in the middle, and always before the drums
        // return.
        let fill = if last || rise || bar * 2 + 2 == bars && self.plan.fill & 8 == 0 { Some(((self.plan.fill >> 4) as usize + bar) % 4) } else { None };
        if rise && kit == Kit::Out {
            // An empty bar on a breath in, with a short rise only at the end.
            for (at, v) in [(3.0, 0.26), (3.5, 0.40), (3.75, 0.52)] {
                self.play(at, 8.0, 5.0, Inst::Snare, 0, v, 0.2);
            }
        }
        if kit == Kit::Out {
            return;
        }
        let full = kit == Kit::Full;
        let kicks = style.kicks[(self.plan.kick + (bar / 2) % 2) % 3];
        for &(at, v) in kicks {
            let main = matches!(at, 0 | 10);
            let play = if chase { main || h > 0.30 && self.rng.chance(0.55 + 0.45 * h) } else { main && (full || at == 0 || self.rng.chance(0.5)) || full && self.rng.chance(0.35 + 0.60 * ride) };
            if play && !(fill == Some(1) && at > 11) {
                self.play(at as f32 * 0.25, 0.0, 4.0, Inst::Kick, 0, v * if full { 0.86 } else { 0.62 }, 0.5);
            }
        }
        if chase && h > 0.72 && self.theme == HUNT {
            self.play(2.0, 0.0, 4.0, Inst::Kick, 0, 0.58, 0.5);
        }
        for &(at, v) in style.snare {
            if fill == Some(1) && at > 8 {
                continue;
            }
            // The snare is slightly late: that is what makes the beat feel lazy.
            let who = if full { Inst::Snare } else { Inst::Rim };
            self.play(at as f32 * 0.25, 15.0, 4.0, who, 0, v * if full { 0.84 } else { 0.55 }, 0.3);
        }
        if full {
            for at in [7u8, 9, 15] {
                if self.rng.chance(0.10 + 0.16 * ride + 0.15 * h) {
                    let v = self.rng.range(0.12, 0.22);
                    self.play(at as f32 * 0.25, 10.0, 6.0, Inst::Snare, 0, v, 0.2);
                }
            }
        }
        // Hats: eighths, with sixteenths while moving; in a chase the count doubles.
        let double = self.theme == HUNT || self.theme == SLIDE && h > 0.45;
        let open = full && !chase && self.rng.chance(0.18);
        for k in 0..16u8 {
            let eighth = k % 2 == 0;
            let p = if eighth { if full { 0.95 } else { 0.70 } } else if double { 0.62 + 0.38 * h } else if full { 0.05 + 0.22 * ride } else { 0.0 };
            if (self.theme == SLIDE && !double && k % 4 == 0) || fill == Some(1) && k > 12 || !self.rng.chance(p) {
                continue;
            }
            let v = [0.40, 0.18, 0.56, 0.22][k as usize % 4] * if full { 1.0 } else { 0.65 };
            let who = if open && k == 14 { Inst::Open } else { Inst::Hat };
            self.play(k as f32 * 0.25, 4.0, 6.0, who, 0, v, 0.2);
        }
        if double && h > 0.66 && bar % 2 == 1 {
            // A roll in thirty-seconds.
            for k in 0..3 {
                self.play(3.0 + 0.125 * (k * 2 + 1) as f32, 4.0, 3.0, Inst::Hat, 0, 0.18 + 0.05 * k as f32, 0.1);
            }
        }
        if !full && !rise {
            return;
        }
        match fill {
            Some(0) => for (at, v) in [(3.25, 0.24), (3.5, 0.34), (3.75, 0.50)] {
                self.play(at, 8.0, 5.0, Inst::Snare, 0, v, 0.2);
            },
            Some(2) => for (at, n, v) in [(3.0, 53, 0.42), (3.5, 50, 0.48), (3.75, 45, 0.54)] {
                self.play(at, 6.0, 5.0, Inst::Tom, n, v, 0.5);
            },
            Some(3) => for (at, v) in [(3.5, 0.52), (3.75, 0.66)] {
                self.play(at, 0.0, 4.0, Inst::Kick, 0, v, 0.4);
            },
            // A drop: the second half of the bar hangs in the air.
            _ => {}
        }
    }

    fn bass(&mut self, kit: Kit, ch: Chord, next: Chord, bar: usize, arc: f32) {
        let ok = |n: u8| ch.scale >> (n % 12) & 1 == 1;
        let fifth = [ch.bass + 7, ch.bass].into_iter().find(|n| *n <= 50 && ok(*n)).unwrap_or(ch.bass);
        let high = if ch.bass <= 41 { ch.bass + 12 } else { fifth };
        // The approach to the next chord: along the scale from below or above.
        let near = if next.bass > ch.bass { [next.bass - 2, next.bass - 1] } else { [next.bass + 2, next.bass + 1] };
        let lead = near.into_iter().find(|n| ok(*n)).unwrap_or(ch.bass);
        let h = self.heat;
        match self.theme {
            HUNT => {
                // A pulse in eighths: every other one at first, even once the paw is right behind.
                for (k, v) in [0.86, 0.46, 0.60, 0.50, 0.72, 0.62, 0.56, 0.52].into_iter().enumerate() {
                    if matches!(k, 0 | 3 | 5) || h > 0.25 + 0.05 * k as f32 {
                        let n = if k == 7 && next.bass != ch.bass { lead } else if k == 5 && self.plan.fill & 1 == 0 { high } else { ch.bass };
                        self.play(k as f32 * 0.5, 4.0, 4.0, Inst::Bass, n, v * arc, if k == 0 { 0.44 } else { 0.36 });
                    }
                }
            }
            SLIDE => {
                self.play(0.0, 0.0, 4.0, Inst::Bass, ch.bass, 0.92 * arc, 2.4);
                self.play(2.5, 4.0, 4.0, Inst::Bass, ch.bass, 0.72 * arc, 1.0);
                if h > 0.5 {
                    self.play(1.5, 4.0, 4.0, Inst::Bass, high, 0.46 * arc, 0.6);
                }
                self.play(3.5, 4.0, 4.0, Inst::Bass, lead, 0.52 * arc, 0.45);
            }
            _ if kit == Kit::Out => self.play(0.0, 6.0, 5.0, Inst::Bass, ch.bass, 0.58 * arc, 3.4),
            _ => {
                let full = kit == Kit::Full;
                self.play(0.0, 6.0, 5.0, Inst::Bass, ch.bass, 0.80 * arc, if full { 1.45 } else { 2.2 });
                if full && self.rng.chance(0.30 + 0.35 * self.ride) {
                    self.play(1.75, 8.0, 5.0, Inst::Bass, ch.bass, 0.48 * arc, 0.5);
                }
                let turn = self.rng.unit();
                self.play(2.5, 8.0, 5.0, Inst::Bass, if turn < 0.45 { ch.bass } else if turn < 0.75 { fifth } else { high }, 0.66 * arc, 0.95);
                if next.bass != ch.bass && self.rng.chance(if bar % 2 == 1 { 0.75 } else { 0.25 }) {
                    self.play(3.5, 8.0, 5.0, Inst::Bass, lead, 0.50 * arc, 0.45);
                }
            }
        }
    }

    /// A chord in a lazy roll from the bottom up; the top note is slightly brighter.
    pub(super) fn strum(&mut self, at: f32, inst: Inst, ch: Chord, vel: f32, dur: f32) {
        for (k, n) in ch.v.into_iter().enumerate() {
            self.play(at, 14.0 + 11.0 * k as f32, 5.0, inst, n, vel * (0.90 + 0.05 * k as f32), dur);
        }
    }

    fn chords(&mut self, kit: Kit, ch: Chord, bar: usize, bars: usize, arc: f32) {
        let chase = matches!(self.scene, Scene::Hunt | Scene::Slide);
        if self.theme == SLIDE {
            // Wide and low, under the ostinato.
            self.strum(0.0, Inst::Keys, ch, 0.56 * arc, 3.7);
            let steps = if self.heat > 0.62 { 16 } else { 8 };
            for k in 0..steps {
                let n = ch.v[[0usize, 2, 1, 3, 2, 1, 3, 1][k % 8]];
                let v = if k % (steps / 4) == 0 { 0.52 } else { 0.34 } * arc;
                self.play(4.0 * k as f32 / steps as f32, 6.0, 6.0, Inst::Pluck, n, v, 0.8);
            }
            return;
        }
        if chase {
            let p = STABS[(self.plan.comp[(bar / 2) % 2]) % 3];
            for &(at, d, v) in p {
                self.strum(at, Inst::Keys, ch, v * arc, d);
            }
            if self.heat > 0.5 {
                for (k, i) in [0usize, 2, 1, 3, 0, 2, 3, 1].into_iter().enumerate() {
                    if self.rng.chance(0.4 + 0.5 * self.heat) {
                        self.play(k as f32 * 0.5 + 0.25, 4.0, 6.0, Inst::Pluck, ch.v[i], 0.36 * arc, 0.6);
                    }
                }
            }
            return;
        }
        let who = if self.plan.felt { Inst::Piano } else { Inst::Keys };
        let k = if kit == Kit::Out || bar + 1 == bars { 0 } else { self.plan.comp[(bar / 2) % 2] };
        for &(at, d, v) in COMP[k] {
            let v = v * arc * if who == Inst::Piano { 0.74 } else { 1.0 };
            self.strum(at, who, ch, v, d);
        }
        // The second plane: a broken chord on the pluck, not in every eight bars.
        if kit == Kit::Full && self.plan.fill & 6 == 0 {
            for (k, i) in [0usize, 2, 1, 3, 2, 1].into_iter().enumerate() {
                if self.rng.chance(0.70) {
                    self.play(0.5 + 0.5 * k as f32, 6.0, 9.0, Inst::Pluck, ch.v[i], 0.34 * arc, 1.2);
                }
            }
        }
    }

    fn melody(&mut self, notes: &[Note], ch: Chord, bar: usize, bars: usize, arc: f32) {
        let p = self.plan;
        let chase = matches!(self.scene, Scene::Hunt | Scene::Slide);
        let soft = match p.lead {
            Inst::Piano => 0.56,
            Inst::Keys => 0.74,
            Inst::Box => 0.64,
            Inst::Kalimba => 0.62,
            _ => 0.66,
        };
        for (i, &(at, dur, midi)) in notes.iter().enumerate() {
            let strong = at.fract() == 0.0;
            let mut m = midi;
            if p.lift && bar * 2 >= bars && midi <= 72 || p.lead == Inst::Box && midi < 74 || p.lead == Inst::Kalimba && midi < 66 {
                m += 12;
            }
            // The long peak of the motif is sung, passing notes are lighter.
            let v = soft * arc * if dur >= 1.0 { 1.0 } else if strong { 0.88 } else { 0.80 };
            // The melody lies behind the beat.
            self.play(at, 26.0, 11.0, p.lead, m, v, dur * 1.06);
            if p.double || self.theme == FINALE {
                self.play(at, 30.0, 9.0, Inst::Box, if m < 77 { m + 12 } else { m }, v * 0.62, dur);
            }
            if chase && self.heat > 0.6 && p.lead != Inst::Piano {
                self.play(at, 26.0, 6.0, Inst::Piano, m, v * 0.5, dur);
            }
            // A grace note from below, along the scale.
            if !chase && dur >= 1.5 && i == 0 && self.rng.chance(0.18) {
                let g = if ch.scale >> ((m - 2) % 12) & 1 == 1 { m - 2 } else { m - 1 };
                if ch.scale >> (g % 12) & 1 == 1 {
                    self.play(at, -38.0, 5.0, p.lead, g, v * 0.42, 0.12);
                }
            }
        }
    }

    /// The pluck or the kalimba finishes the thought for the silent melody.
    fn reply(&mut self, ch: Chord, arc: f32) {
        let who = if self.plan.fill & 32 == 0 { Inst::Pluck } else { Inst::Kalimba };
        for &(at, i) in REPLY[self.rng.bits() as usize % 3] {
            self.play(at, 20.0, 10.0, who, ch.v[i] + 12, 0.48 * arc, 0.8);
        }
    }
    /// One or two bits of ice high above the chord.
    fn glass(&mut self, ch: Chord, arc: f32) {
        let at = [1.5, 2.0, 2.75, 3.25][self.rng.bits() as usize % 4];
        let i = self.rng.bits() as usize % 4;
        self.play(at, 10.0, 16.0, Inst::Box, ch.v[i] + 24, 0.32 * arc, 2.0);
        if self.rng.chance(0.45) {
            self.play(at + 0.5, 10.0, 16.0, Inst::Box, ch.v[(i + 1) % 4] + 24, 0.24 * arc, 2.0);
        }
    }
    /// The music box quietly picks at the chord while the drums rest.
    fn music_box(&mut self, ch: Chord, bar: usize, arc: f32) {
        let turn = [[0usize, 2, 1, 3], [1, 3, 2, 0]][bar % 2];
        for (k, i) in turn.into_iter().enumerate() {
            if self.rng.chance(0.75) {
                self.play(k as f32 + 0.5, 12.0, 14.0, Inst::Box, ch.v[i] + 24, (0.26 - 0.02 * k as f32) * arc, 1.6);
            }
        }
    }

    /// The sawmill: wood blocks argue with the beat.
    fn wood(&mut self, kit: Kit) {
        if kit == Kit::Out {
            return;
        }
        let p = WOOD[(self.plan.kick + self.bar / 4) % 3];
        for &(at, n, v) in p {
            if self.rng.chance(0.70 + 0.25 * self.ride) {
                self.play(at as f32 * 0.25, 6.0, 5.0, Inst::Block, n, v * if kit == Kit::Full { 0.85 } else { 0.6 }, 0.2);
            }
        }
    }

    /// The village: sleigh bells in the distance and a scatter of small bells, denser in the
    /// finale.
    fn feast(&mut self, kit: Kit, ch: Chord, arc: f32) {
        let grand = self.theme == FINALE;
        if kit == Kit::Full {
            for k in 0..8 {
                if self.rng.chance(if k % 2 == 1 { 0.85 } else { 0.40 }) {
                    self.play(k as f32 * 0.5, 6.0, 7.0, Inst::Jingle, 0, if k % 2 == 1 { 0.52 } else { 0.30 } * if grand { 1.2 } else { 1.0 }, 0.3);
                }
            }
        }
        if grand || self.show || self.bar % 4 == 2 {
            for (k, i) in [0usize, 1, 2, 3, 2, 1, 3].into_iter().enumerate() {
                if self.rng.chance(if grand { 0.8 } else { 0.5 }) {
                    self.play(0.5 + k as f32 * 0.5, 8.0, 9.0, Inst::Box, ch.v[i] + 24, if grand { 0.30 } else { 0.22 } * arc, 1.2);
                }
            }
        }
    }

    /// The avalanche: toms roll in as a wave, with the low hum of the electric piano stretching
    /// below them.
    fn rumble(&mut self, ch: Chord, bar: usize, bars: usize) {
        let h = self.heat;
        self.play(0.0, 0.0, 4.0, Inst::Keys, ch.bass, 0.72, 3.8);
        if bar % 2 == 1 {
            let low = if ch.bass >= 45 { ch.bass } else { ch.bass + 12 };
            let top = bar + 1 == bars;
            for k in 0..8 {
                let v = (0.16 + 0.34 * k as f32 / 8.0) * (0.5 + 0.6 * h);
                self.play(2.0 + 0.25 * k as f32, 2.0, 6.0, Inst::Tom, low + if top && k > 3 { 5 } else { 0 }, v, 0.5);
            }
        }
    }
}
