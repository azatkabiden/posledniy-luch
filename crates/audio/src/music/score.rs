//! The score: winter lo-fi in related keys (F major and D minor, B-flat major and G minor), written down as notes.
//!
//! The harmony and voice leading are composed in advance: four notes of a seventh or ninth chord without the bass, with
//! neighbouring chords sharing notes. One motif runs through the whole story: two short steps up, a leap to a long
//! ninth, a descent and a rest ("la-do-SOL, fa-mi-do"). In each theme it stands on its own degree and is recognised by
//! its rhythm and contour.
use super::voices::Inst;

#[derive(Clone, Copy)]
pub struct Chord {
    pub bass: u8,
    pub v: [u8; 4],
    /// Notes the melody may use (a mask of semitones from C).
    pub scale: u16,
}
/// A note of a phrase: beat in the bar, duration in beats, pitch (MIDI).
pub type Note = (f32, f32, u8);
pub type Phrase = &'static [&'static [Note]];
/// A hit on the grid of sixteenths and its strength.
pub type Hit = (u8, f32);

pub struct Section {
    pub chords: &'static [Chord],
    pub phrases: &'static [Phrase],
}
/// How a theme sounds: tempo, swing, drum pattern, who sings.
pub struct Style {
    pub bpm: f32,
    /// Where the second eighth of a beat and the second sixteenth of an eighth stand: 0.5 is
    /// straight, 0.62 almost a triplet.
    pub swing: (f32, f32),
    pub kicks: [&'static [Hit]; 3],
    pub snare: &'static [Hit],
    pub leads: [Inst; 3],
    /// How often glass rings in the rests of the melody.
    pub bells: f32,
}
pub struct Theme {
    pub style: Style,
    pub sections: [Section; 2],
}

const fn mask(p: &[u8]) -> u16 {
    let (mut m, mut i) = (0, 0);
    while i < p.len() {
        m |= 1 << p[i];
        i += 1;
    }
    m
}
const F: u16 = mask(&[5, 7, 9, 10, 0, 2, 4]);
const BB: u16 = mask(&[10, 0, 2, 3, 5, 7, 9]);
/// The dominant of G minor.
const DH: u16 = mask(&[2, 3, 6, 7, 9, 10, 0]);
/// The dominant of D minor.
const AH: u16 = mask(&[9, 10, 1, 2, 4, 5, 7]);
/// The minor subdominant: a single warm shadow.
const BBM: u16 = mask(&[10, 0, 1, 3, 5, 7, 9]);

const fn c(bass: u8, v: [u8; 4], scale: u16) -> Chord {
    Chord { bass, v, scale }
}
// Chords of F major and D minor.
const FMAJ9: Chord = c(41, [52, 55, 57, 60], F);
const DM9: Chord = c(38, [53, 57, 60, 64], F);
const DM11: Chord = c(38, [53, 55, 60, 64], F);
const BBMAJ9: Chord = c(46, [53, 57, 60, 62], F);
const GM9: Chord = c(43, [53, 57, 58, 62], F);
const AM7: Chord = c(45, [55, 57, 60, 64], F);
const AM11: Chord = c(45, [55, 60, 62, 64], F);
const C13: Chord = c(36, [52, 57, 58, 62], F);
const C13SUS: Chord = c(36, [53, 57, 58, 62], F);
const EM7B5: Chord = c(40, [55, 58, 62, 64], F);
const A7B9: Chord = c(45, [55, 58, 61, 64], AH);
const A7ALT: Chord = c(45, [53, 55, 57, 61], AH);
const D7B9: Chord = c(38, [54, 57, 60, 63], DH);
const BBM6: Chord = c(46, [53, 55, 58, 61], BBM);
// Chords of B-flat major and G minor.
const EBMAJ9: Chord = c(39, [53, 55, 58, 62], BB);
const DM7: Chord = c(38, [53, 57, 60, 62], BB);
const CM9: Chord = c(36, [51, 55, 58, 62], BB);
const BBM9: Chord = c(46, [53, 57, 60, 62], BB);
const GMIN9: Chord = c(43, [53, 57, 58, 62], BB);
const GMIN7: Chord = c(43, [53, 55, 58, 62], BB);
const F13SUS: Chord = c(41, [51, 55, 58, 62], BB);
const F13: Chord = c(41, [51, 55, 57, 62], BB);

pub const RIDGE: usize = 0;
pub const GLADE: usize = 1;
pub const DUSK: usize = 2;
pub const LANTERNS: usize = 3;
pub const MILL: usize = 4;
pub const HUNT: usize = 5;
pub const SLIDE: usize = 6;
pub const FINALE: usize = 7;
/// Beats per bar: the whole score is in four.
pub const BEATS: usize = 4;

const LAZY: &[Hit] = &[(0, 1.0), (10, 0.80)];
const PUSHED: &[Hit] = &[(0, 1.0), (7, 0.55), (10, 0.85)];
const LATE: &[Hit] = &[(0, 1.0), (3, 0.45), (10, 0.80), (13, 0.40)];
const BACKBEAT: &[Hit] = &[(4, 0.80), (12, 0.86)];

#[rustfmt::skip]
pub static THEMES: [Theme; 8] = [
    // The Summit: bright and calm, a felt piano over a slow beat.
    Theme { style: Style { bpm: 72.0, swing: (0.54, 0.58), kicks: [LAZY, PUSHED, LAZY], snare: BACKBEAT, leads: [Inst::Piano, Inst::Keys, Inst::Box], bells: 0.34 }, sections: [
        Section { chords: &[c(46, [57, 60, 62, 65], F), AM11, GM9, FMAJ9, BBMAJ9, AM7, DM9, C13SUS], phrases: &[
            &[&[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 79)], &[(0.0, 0.5, 77), (0.5, 1.0, 76), (1.5, 1.5, 72)], &[], &[(2.5, 0.5, 67), (3.0, 1.0, 69)],
              &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 79)], &[(0.0, 0.5, 77), (0.5, 0.5, 76), (1.0, 2.0, 74)], &[(1.0, 0.5, 72), (1.5, 1.5, 69)], &[(0.0, 2.5, 67)]],
            &[&[], &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 76)], &[(0.0, 0.5, 74), (0.5, 1.5, 72)], &[(1.0, 2.0, 69)],
              &[], &[], &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 2.0, 76)], &[(0.0, 0.5, 74), (0.5, 0.5, 72), (1.0, 2.0, 74)]],
            &[&[(2.0, 2.0, 81)], &[(2.0, 1.5, 79)], &[(2.0, 1.0, 77), (3.0, 1.0, 74)], &[(2.0, 2.0, 76)],
              &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 79)], &[(0.0, 0.5, 77), (0.5, 1.0, 76), (1.5, 2.0, 72)], &[], &[]],
        ] },
        Section { chords: &[GM9, C13, AM7, D7B9, GM9, BBM6, FMAJ9, C13SUS], phrases: &[
            &[&[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[(1.0, 0.5, 67), (1.5, 0.5, 69), (2.0, 2.0, 72)], &[(0.0, 1.5, 76), (1.5, 0.5, 74), (2.0, 1.5, 72)], &[(2.0, 0.5, 69), (2.5, 0.5, 72), (3.0, 1.0, 75)],
              &[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[(1.0, 0.5, 67), (1.5, 0.5, 70), (2.0, 2.0, 73)], &[(0.0, 3.0, 72)], &[]],
            &[&[], &[(2.0, 0.5, 69), (2.5, 0.5, 72), (3.0, 1.0, 74)], &[(0.0, 2.0, 76)], &[(1.0, 1.5, 72)],
              &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 77)], &[(0.0, 0.5, 75), (0.5, 1.0, 73), (1.5, 2.0, 70)], &[(0.0, 2.5, 69)], &[]],
        ] },
    ] },
    // The Forest: the same motif in D minor, thoughtful.
    Theme { style: Style { bpm: 76.0, swing: (0.55, 0.60), kicks: [PUSHED, LAZY, LATE], snare: BACKBEAT, leads: [Inst::Keys, Inst::Piano, Inst::Pluck], bells: 0.22 }, sections: [
        Section { chords: &[DM9, BBMAJ9, GM9, A7ALT, DM9, BBMAJ9, EM7B5, A7B9], phrases: &[
            &[&[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[(0.0, 0.5, 74), (0.5, 1.0, 72), (1.5, 1.5, 69)], &[], &[(1.0, 0.5, 69), (1.5, 0.5, 70), (2.0, 1.5, 73)],
              &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[(0.0, 0.5, 77), (0.5, 1.0, 76), (1.5, 1.5, 72)], &[(1.0, 0.5, 70), (1.5, 1.5, 74)], &[(0.0, 1.0, 73), (1.5, 1.5, 69)]],
            &[&[], &[(2.0, 0.5, 69), (2.5, 0.5, 72), (3.0, 1.0, 77)], &[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[(0.0, 2.5, 67)],
              &[(2.0, 2.0, 81)], &[(2.0, 1.5, 79)], &[(2.0, 1.0, 76)], &[(1.0, 2.0, 73)]],
            &[&[(0.0, 1.0, 76), (1.5, 0.5, 74), (2.0, 1.5, 72)], &[], &[(0.0, 1.0, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[],
              &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[(0.0, 0.5, 74), (0.5, 1.0, 72), (1.5, 1.5, 69)], &[(1.0, 2.0, 70)], &[(2.0, 1.5, 69)]],
        ] },
        Section { chords: &[BBMAJ9, C13SUS, AM7, DM9, BBMAJ9, C13, FMAJ9, A7ALT], phrases: &[
            &[&[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[(2.0, 0.5, 70), (2.5, 0.5, 72), (3.0, 1.0, 74)], &[(0.0, 1.5, 76), (1.5, 0.5, 74), (2.0, 1.5, 72)], &[(2.0, 2.0, 69)],
              &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 79)], &[(0.0, 0.5, 77), (0.5, 1.0, 76), (1.5, 1.5, 72)], &[(0.0, 2.5, 69)], &[(2.0, 1.5, 73)]],
            &[&[(2.0, 2.0, 81)], &[(2.0, 2.0, 79)], &[(2.0, 2.0, 76)], &[(2.0, 2.0, 74)],
              &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 74)], &[(0.0, 1.0, 76), (1.0, 2.0, 74)], &[], &[]],
        ] },
    ] },
    // Dusk: B-flat major, lower and darker.
    Theme { style: Style { bpm: 70.0, swing: (0.55, 0.60), kicks: [LAZY, LATE, PUSHED], snare: BACKBEAT, leads: [Inst::Keys, Inst::Piano, Inst::Kalimba], bells: 0.30 }, sections: [
        Section { chords: &[EBMAJ9, DM7, CM9, BBM9, EBMAJ9, D7B9, GMIN9, F13SUS], phrases: &[
            &[&[(0.5, 0.5, 62), (1.0, 0.5, 65), (1.5, 1.5, 72)], &[(0.0, 0.5, 70), (0.5, 1.0, 69), (1.5, 1.5, 65)], &[], &[(2.0, 0.5, 67), (2.5, 1.5, 69)],
              &[(0.5, 0.5, 62), (1.0, 0.5, 65), (1.5, 1.5, 72)], &[(0.0, 0.5, 74), (0.5, 1.0, 72), (1.5, 1.5, 69)], &[(0.0, 2.5, 67)], &[]],
            &[&[(1.0, 0.5, 74), (1.5, 2.0, 77)], &[(0.0, 0.5, 74), (0.5, 2.0, 72)], &[(1.0, 0.5, 70), (1.5, 2.0, 74)], &[(0.0, 0.5, 72), (0.5, 2.5, 69)],
              &[(1.0, 0.5, 70), (1.5, 2.0, 79)], &[(0.0, 1.0, 78), (1.0, 1.5, 74)], &[(0.0, 1.5, 74), (2.0, 1.5, 69)], &[]],
            &[&[], &[(1.0, 0.5, 69), (1.5, 2.0, 72)], &[(0.0, 1.5, 70), (2.0, 1.5, 67)], &[],
              &[(0.5, 0.5, 74), (1.0, 0.5, 77), (1.5, 1.5, 84)], &[(0.0, 0.5, 82), (0.5, 1.0, 81), (1.5, 1.5, 78)], &[(0.0, 3.0, 79)], &[]],
        ] },
        Section { chords: &[CM9, F13, DM7, GMIN9, CM9, F13SUS, BBM9, D7B9], phrases: &[
            &[&[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 70)], &[(1.0, 0.5, 67), (1.5, 0.5, 69), (2.0, 2.0, 72)], &[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[],
              &[(0.5, 0.5, 62), (1.0, 0.5, 65), (1.5, 1.5, 74)], &[(0.0, 0.5, 72), (0.5, 1.0, 70), (1.5, 1.5, 67)], &[(0.0, 3.0, 65)], &[(2.0, 0.5, 66), (2.5, 1.5, 69)]],
            &[&[(2.0, 2.0, 79)], &[(2.0, 1.5, 77)], &[(2.0, 2.0, 74)], &[(2.0, 1.5, 72)],
              &[(2.0, 2.0, 70)], &[(1.0, 2.0, 67)], &[(0.0, 2.0, 69)], &[]],
        ] },
    ] },
    // Village lights: the warmest, with secondary dominants and small bells.
    Theme { style: Style { bpm: 74.0, swing: (0.56, 0.61), kicks: [PUSHED, LATE, LAZY], snare: BACKBEAT, leads: [Inst::Piano, Inst::Box, Inst::Keys], bells: 0.50 }, sections: [
        Section { chords: &[FMAJ9, D7B9, GM9, C13, AM7, D7B9, GM9, C13], phrases: &[
            &[&[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 79)], &[(0.0, 0.5, 75), (0.5, 1.0, 74), (1.5, 1.5, 72)], &[(1.0, 0.5, 70), (1.5, 2.0, 74)], &[(0.0, 0.5, 72), (0.5, 2.0, 69)],
              &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 79)], &[(0.0, 0.5, 78), (0.5, 1.0, 75), (1.5, 1.5, 72)], &[(1.0, 0.5, 70), (1.5, 2.0, 69)], &[(0.0, 2.5, 67)]],
            &[&[(0.0, 1.0, 81), (1.5, 0.5, 79), (2.0, 2.0, 76)], &[(1.0, 0.5, 72), (1.5, 2.0, 75)], &[(0.0, 1.0, 74), (1.5, 0.5, 72), (2.0, 2.0, 69)], &[],
              &[(0.0, 1.0, 79), (1.5, 0.5, 76), (2.0, 2.0, 72)], &[(1.0, 0.5, 69), (1.5, 2.0, 72)], &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 77)], &[(0.0, 0.5, 76), (0.5, 1.0, 74), (1.5, 1.5, 72)]],
            &[&[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 76)], &[], &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 74)], &[],
              &[(0.5, 0.5, 72), (1.0, 0.5, 76), (1.5, 1.5, 79)], &[], &[(0.0, 1.0, 77), (1.0, 1.0, 74), (2.0, 1.5, 69)], &[(0.0, 2.5, 72)]],
        ] },
        Section { chords: &[BBMAJ9, BBM6, c(45, [52, 55, 57, 60], F), D7B9, GM9, C13, FMAJ9, C13SUS], phrases: &[
            &[&[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 2.0, 69)], &[(0.0, 1.5, 73), (1.5, 0.5, 72), (2.0, 2.0, 70)], &[(0.0, 3.0, 72)], &[(1.0, 0.5, 69), (1.5, 0.5, 72), (2.0, 2.0, 75)],
              &[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[(1.0, 0.5, 67), (1.5, 0.5, 69), (2.0, 1.5, 74)], &[(0.0, 3.0, 72)], &[]],
            &[&[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 1.5, 81)], &[(0.0, 0.5, 79), (0.5, 1.0, 77), (1.5, 1.5, 73)], &[(0.0, 2.0, 76)], &[],
              &[(2.0, 0.5, 69), (2.5, 0.5, 70), (3.0, 1.0, 74)], &[(0.0, 2.0, 72)], &[(1.0, 2.5, 69)], &[]],
        ] },
    ] },
    // The sawmill: G Dorian, a two-chord vamp, clicking wood.
    Theme { style: Style { bpm: 82.0, swing: (0.56, 0.62), kicks: [&[(0, 1.0), (6, 0.70), (10, 0.80)], &[(0, 1.0), (3, 0.55), (6, 0.70), (11, 0.70)], &[(0, 1.0), (7, 0.70), (10, 0.85), (15, 0.45)]], snare: BACKBEAT, leads: [Inst::Pluck, Inst::Keys, Inst::Kalimba], bells: 0.12 }, sections: [
        Section { chords: &[GM9, C13, GM9, C13, EBMAJ9, D7B9, GMIN9, F13SUS], phrases: &[
            &[&[(0.5, 0.5, 70), (1.0, 0.5, 74), (1.5, 1.5, 81)], &[(0.0, 0.5, 79), (0.5, 1.0, 76), (1.5, 1.5, 74)], &[(2.0, 0.5, 69), (2.5, 0.5, 70), (3.0, 1.0, 74)], &[],
              &[(0.5, 0.5, 70), (1.0, 0.5, 74), (1.5, 1.5, 79)], &[(0.0, 0.5, 78), (0.5, 1.0, 75), (1.5, 1.5, 72)], &[(0.0, 2.5, 74)], &[]],
            &[&[(0.0, 0.25, 74), (0.75, 0.25, 74), (1.5, 0.5, 77), (2.5, 0.5, 74)], &[(0.0, 0.25, 72), (0.75, 0.25, 74), (1.5, 1.0, 69)], &[(0.0, 0.25, 74), (0.75, 0.25, 74), (1.5, 0.5, 77), (2.5, 0.5, 74)], &[(0.0, 0.25, 72), (0.75, 0.25, 69), (1.5, 1.0, 67)],
              &[(0.0, 0.25, 74), (0.75, 0.25, 74), (1.5, 0.5, 79), (2.5, 0.5, 77)], &[(0.0, 0.25, 75), (0.75, 0.25, 74), (1.5, 1.0, 72)], &[(0.0, 2.0, 69)], &[]],
            &[&[], &[(2.0, 0.5, 74), (2.5, 0.5, 76), (3.0, 1.0, 79)], &[(0.0, 1.5, 77), (2.0, 1.0, 74)], &[],
              &[(0.5, 0.5, 70), (1.0, 0.5, 74), (1.5, 1.5, 77)], &[(0.0, 0.5, 75), (0.5, 1.0, 74), (1.5, 1.5, 69)], &[(1.0, 2.0, 67)], &[]],
        ] },
        Section { chords: &[EBMAJ9, F13SUS, DM7, GMIN9, CM9, F13, BBM9, D7B9], phrases: &[
            &[&[(0.5, 0.5, 70), (1.0, 0.5, 74), (1.5, 1.5, 79)], &[(0.0, 0.5, 77), (0.5, 0.5, 75), (1.0, 2.0, 74)], &[(1.0, 0.5, 72), (1.5, 1.5, 77)], &[(0.0, 0.5, 74), (0.5, 1.5, 69)],
              &[(0.5, 0.5, 67), (1.0, 0.5, 70), (1.5, 1.5, 74)], &[(0.0, 0.5, 72), (0.5, 2.0, 69)], &[(0.0, 3.0, 74)], &[(2.0, 0.5, 69), (2.5, 0.5, 72), (3.0, 1.0, 75)]],
            &[&[(0.0, 0.25, 74), (0.75, 0.25, 74), (1.5, 1.0, 70)], &[], &[(0.0, 0.25, 74), (0.75, 0.25, 72), (1.5, 1.0, 69)], &[],
              &[(0.0, 0.25, 74), (0.75, 0.25, 74), (1.5, 1.0, 70)], &[(2.0, 0.5, 69), (2.5, 0.5, 72), (3.0, 0.5, 74)], &[(0.0, 2.0, 77)], &[(1.0, 1.0, 78)]],
        ] },
    ] },
    // The bear: D minor, a pulsing bass, the motif sounds like a question.
    Theme { style: Style { bpm: 84.0, swing: (0.53, 0.56), kicks: [&[(0, 1.0), (6, 0.65), (10, 0.85)], &[(0, 1.0), (3, 0.60), (10, 0.90), (14, 0.50)], &[(0, 1.0), (7, 0.70), (8, 0.55), (11, 0.80)]], snare: BACKBEAT, leads: [Inst::Keys, Inst::Piano, Inst::Pluck], bells: 0.10 }, sections: [
        Section { chords: &[DM9, DM11, BBMAJ9, A7B9, DM9, GM9, EM7B5, A7B9], phrases: &[
            &[&[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[(0.0, 0.5, 74), (0.5, 1.0, 72), (1.5, 1.5, 69)], &[], &[(1.0, 0.5, 69), (1.5, 0.5, 70), (2.0, 1.5, 73)],
              &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[(0.0, 0.5, 77), (0.5, 1.0, 74), (1.5, 1.5, 69)], &[(1.0, 1.5, 70)], &[(0.0, 2.0, 73)]],
            &[&[(0.0, 0.5, 62), (0.5, 0.5, 65), (1.0, 1.0, 64), (2.5, 0.5, 62), (3.0, 0.5, 60)], &[(0.0, 2.0, 57)], &[(0.0, 0.5, 62), (0.5, 0.5, 65), (1.0, 1.0, 69), (2.5, 0.5, 65)], &[(0.0, 2.0, 64)],
              &[(0.0, 0.5, 62), (0.5, 0.5, 65), (1.0, 1.0, 64), (2.5, 0.5, 62), (3.0, 0.5, 60)], &[(0.0, 2.0, 62)], &[(0.0, 0.5, 62), (0.5, 0.5, 67), (1.0, 1.5, 70)], &[(0.0, 1.0, 69), (1.5, 1.5, 73)]],
            &[&[(2.0, 2.0, 81)], &[], &[(2.0, 2.0, 77)], &[(2.0, 1.5, 76)], &[(2.0, 2.0, 81)], &[(2.0, 2.0, 79)], &[(2.0, 2.0, 74)], &[(2.0, 1.5, 73)]],
        ] },
        Section { chords: &[BBMAJ9, C13SUS, DM9, DM11, BBMAJ9, GM9, A7ALT, A7B9], phrases: &[
            &[&[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 1.5, 69)], &[(0.0, 1.5, 72), (1.5, 0.5, 70), (2.0, 1.5, 67)], &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[(0.0, 0.5, 74), (0.5, 1.0, 72), (1.5, 1.5, 69)],
              &[(0.0, 1.5, 77), (1.5, 0.5, 76), (2.0, 1.5, 74)], &[(0.0, 1.5, 74), (1.5, 0.5, 72), (2.0, 2.0, 69)], &[(0.0, 3.0, 73)], &[(0.0, 2.0, 76)]],
            &[&[(2.0, 1.5, 69)], &[(2.0, 1.5, 67)], &[(0.5, 0.5, 65), (1.0, 0.5, 69), (1.5, 1.5, 76)], &[], &[(2.0, 1.5, 74)], &[(2.0, 1.5, 72)], &[(0.0, 1.5, 69)], &[(0.0, 2.0, 73)]],
        ] },
    ] },
    // The avalanche: G minor, a step twice as wide, the snare on the third beat.
    Theme { style: Style { bpm: 80.0, swing: (0.52, 0.55), kicks: [&[(0, 1.0), (3, 0.55), (10, 0.75)], &[(0, 1.0), (6, 0.60), (11, 0.70)], &[(0, 1.0), (2, 0.50), (10, 0.80), (14, 0.60)]], snare: &[(8, 0.95)], leads: [Inst::Piano, Inst::Keys, Inst::Keys], bells: 0.08 }, sections: [
        Section { chords: &[GMIN9, EBMAJ9, CM9, D7B9, GMIN9, BBM9, EBMAJ9, D7B9], phrases: &[
            &[&[(0.5, 0.5, 70), (1.0, 0.5, 74), (1.5, 1.5, 81)], &[(0.0, 0.5, 79), (0.5, 1.0, 77), (1.5, 1.5, 74)], &[], &[(1.0, 0.5, 69), (1.5, 0.5, 72), (2.0, 1.5, 75)],
              &[(0.5, 0.5, 70), (1.0, 0.5, 74), (1.5, 1.5, 81)], &[(0.0, 0.5, 79), (0.5, 1.0, 77), (1.5, 1.5, 72)], &[(0.0, 1.5, 74), (2.0, 1.5, 70)], &[(0.0, 2.0, 69)]],
            &[&[(0.5, 0.5, 58), (1.0, 0.5, 62), (1.5, 1.5, 69)], &[(0.0, 0.5, 67), (0.5, 1.0, 65), (1.5, 1.5, 62)], &[(0.5, 0.5, 60), (1.0, 0.5, 63), (1.5, 1.5, 70)], &[(0.0, 0.5, 69), (0.5, 1.0, 66), (1.5, 1.5, 62)],
              &[], &[], &[(0.0, 1.0, 67), (1.0, 1.0, 65), (2.0, 2.0, 62)], &[(0.0, 2.0, 66)]],
        ] },
        Section { chords: &[EBMAJ9, F13SUS, GMIN9, GMIN7, CM9, DM7, EBMAJ9, D7B9], phrases: &[
            &[&[(0.0, 3.0, 74)], &[(0.0, 3.0, 72)], &[(0.0, 3.0, 69)], &[(2.0, 2.0, 67)], &[(0.0, 1.5, 74), (2.0, 2.0, 79)], &[(0.0, 3.0, 77)], &[(0.0, 1.5, 74), (2.0, 2.0, 70)], &[(0.0, 3.0, 69)]],
            &[&[], &[(0.5, 0.5, 67), (1.0, 0.5, 70), (1.5, 1.5, 77)], &[(0.0, 0.5, 75), (0.5, 1.0, 74), (1.5, 1.5, 69)], &[], &[(0.5, 0.5, 67), (1.0, 0.5, 70), (1.5, 1.5, 79)], &[(0.0, 0.5, 77), (0.5, 2.0, 74)], &[], &[(0.0, 2.0, 72)]],
        ] },
    ] },
    // The finale in the village: the motif opens up in full, then the last chord of the cadence.
    Theme { style: Style { bpm: 74.0, swing: (0.56, 0.61), kicks: [PUSHED, PUSHED, LATE], snare: BACKBEAT, leads: [Inst::Piano; 3], bells: 0.60 }, sections: [
        Section { chords: &[FMAJ9, DM9, BBMAJ9, C13SUS, AM7, D7B9, GM9, C13SUS], phrases: &[UNFOLDED] },
        Section { chords: &[FMAJ9, DM9, BBMAJ9, C13SUS, AM7, D7B9, GM9, C13SUS], phrases: &[UNFOLDED] },
    ] },
];
#[rustfmt::skip]
const UNFOLDED: Phrase = &[
    &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 2.0, 79)], &[(0.0, 0.5, 77), (0.5, 1.0, 76), (1.5, 1.5, 72), (3.0, 1.0, 69)],
    &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 2.0, 81)], &[(0.0, 0.5, 79), (0.5, 1.0, 77), (1.5, 1.5, 74), (3.0, 0.5, 72), (3.5, 0.5, 74)],
    &[(0.0, 1.5, 76), (1.5, 0.5, 79), (2.0, 2.0, 84)], &[(0.0, 0.5, 81), (0.5, 1.0, 78), (1.5, 1.5, 75), (3.0, 1.0, 72)],
    &[(0.0, 1.0, 74), (1.0, 0.5, 77), (1.5, 1.5, 81), (3.0, 1.0, 79)], &[(0.0, 3.0, 79), (3.0, 0.5, 77), (3.5, 0.5, 76)],
];

/// A short cadence: subdominant, dominant, tonic. The end of the motif comes home over it.
#[rustfmt::skip]
pub static HOME: [(Chord, &[Note]); 3] = [
    (GM9, &[(0.5, 0.5, 69), (1.0, 0.5, 72), (1.5, 0.5, 74)]),
    (C13SUS, &[(0.0, 1.0, 79), (1.0, 0.5, 77), (1.5, 0.5, 76)]),
    (c(41, [52, 55, 57, 62], F), &[(0.0, 5.0, 72), (0.5, 4.0, 81)]),
];
#[rustfmt::skip]
pub static EVENING: [(Chord, &[Note]); 3] = [
    (CM9, &[(0.5, 0.5, 62), (1.0, 0.5, 65), (1.5, 0.5, 67)]),
    (F13SUS, &[(0.0, 1.0, 72), (1.0, 0.5, 70), (1.5, 0.5, 69)]),
    (c(46, [53, 55, 60, 62], BB), &[(0.0, 5.0, 65), (0.5, 4.0, 74)]),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn each(mut f: impl FnMut(usize, usize, &Chord, &Note)) {
        for (t, th) in THEMES.iter().enumerate() {
            for s in &th.sections {
                for p in s.phrases {
                    assert_eq!(p.len(), s.chords.len(), "theme {t}: phrase of the wrong length");
                    for (b, bar) in p.iter().enumerate() {
                        for n in *bar {
                            f(t, b, &s.chords[b], n);
                            assert!(n.0 + n.1 <= BEATS as f32 + 1e-3, "the note runs past the bar");
                        }
                    }
                }
            }
        }
        for (b, (c, notes)) in HOME.iter().chain(&EVENING).enumerate() {
            notes.iter().for_each(|n| f(99, b, c, n));
        }
    }
    #[test]
    fn melody_stays_in_scale() {
        each(|t, b, c, n| assert!(c.scale >> (n.2 % 12) & 1 == 1, "theme {t}, bar {b}, note {} out of scale", n.2));
    }
    /// A minor ninth above a chord note is the only interval that really grates here.
    #[test]
    fn long_notes_avoid_minor_ninth() {
        let mut bad = vec![];
        each(|t, b, c, n| {
            // The lowered ninth of the dominant (E-flat over D7) is here on purpose.
            if n.1 >= 1.0 && c.scale != DH && (c.v.iter().any(|v| n.2 > *v && (n.2 - v) % 12 == 1) || (n.2 - c.bass) % 12 == 1) {
                bad.push((t, b, *n));
            }
        });
        assert!(bad.is_empty(), "{bad:?}");
    }
    #[test]
    fn voices_move_smoothly() {
        for th in &THEMES {
            for s in &th.sections {
                for i in 0..s.chords.len() {
                    let (a, b) = (s.chords[i].v, s.chords[(i + 1) % s.chords.len()].v);
                    let total: i32 = a.iter().zip(b).map(|(x, y)| (*x as i32 - y as i32).abs()).sum();
                    assert!(total <= 14, "leap of the voices {a:?} -> {b:?}: {total}");
                    assert!(s.chords[i].v.iter().all(|n| s.chords[i].scale >> (n % 12) & 1 == 1), "{a:?} out of scale");
                }
            }
        }
    }
    /// The motif of the story (two steps up, a leap to a long note) is in every theme.
    #[test]
    fn motif_is_everywhere() {
        for (t, th) in THEMES.iter().enumerate() {
            let found = th.sections.iter().flat_map(|s| s.phrases).flat_map(|p| p.iter()).filter(|b| b.len() == 3 && b[0].0 == 0.5 && b[1].0 == 1.0 && b[2].0 == 1.5 && b[1].2 - b[0].2 <= 5 && b[2].2 - b[1].2 >= 4).count();
            assert!(found >= 2, "theme {t}: motif found {found} times");
        }
    }
}
