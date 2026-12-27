//! What the rider did in a frame: from the physics into facts for the level and the name of a trick for the
//! screen.
use core3d::{
    actors::List,
    both,
    glam::Vec3,
    lang::{Text, t},
};
use quest::{Entry, RideFacts, journal::entry};
use sim::{Grab, Sim};
use std::f32::consts::{PI, TAU};
use std::fmt::Write;
use ui::{line, story::{Line, capital}};

/// The slide along a rail in this frame. Sparks, sound and metres for the goal are made from it.
#[derive(Clone, Copy, Debug)]
pub struct Grind {
    pub kind: core3d::level::RailKind,
    pub pos: Vec3,
    pub tangent: Vec3,
    pub speed: f32,
    pub length: f32,
    pub at: f32,
    pub side: f32,
}

/// Rotation gathered in flight, rad: around the vertical, flip (+ forward), barrel roll (+ right).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turns {
    pub spin: f32,
    pub flip: f32,
    pub roll: f32,
}

#[derive(Clone, Default)]
pub struct Moves {
    air: f32,
    turns: Turns,
    grab: f32,
    kind: Option<Grab>,
    rail: f32,
    /// How many tricks are linked in a row and how many seconds the rider has simply been on the snow since
    /// the last one.
    chain: u8,
    pause: f32,
    /// The last link was a rail.
    railed: bool,
}
/// A clean landing or the end of a rail.
#[derive(Clone, Copy)]
pub struct Trick {
    pub text: Line,
    /// Which one in the combo, counting from one.
    pub combo: u8,
    /// What of this is in the journal.
    pub kinds: List<&'static Entry, 8>,
}

/// From how many tricks a combo is worth mentioning.
pub const COMBO: u8 = 3;
/// A flight or a slide shorter than this is not worth mentioning.
const AIR: f32 = 0.45;
const RAIL: f32 = 3.0;
const GRAB: f32 = 0.35;
/// How long you can ride on the snow between tricks for them to stay one combo, s.
const PAUSE: f32 = 1.8;

fn grab_name(g: Grab) -> (Text, &'static str) {
    match g {
        Grab::Indy => (t("инди", "indy"), "trick-indy"),
        Grab::Melon => (t("мелон", "melon"), "trick-melon"),
        Grab::Nose => (t("грэб за нос", "nose grab"), "trick-nose"),
        Grab::Tail => (t("грэб за хвост", "tail grab"), "trick-tail"),
        Grab::Safety => (t("сейфти", "safety"), "trick-safety"),
    }
}

fn turns(sim: &Sim) -> Turns {
    let (spin, flip, roll) = sim.turns();
    Turns { spin, flip, roll }
}
/// Which rail is being ridden.
pub fn grind(sim: &Sim) -> Option<Grind> {
    sim.grind().map(|g| Grind { kind: g.kind, pos: g.pos, tangent: g.tangent, speed: g.speed, length: g.length, at: g.at, side: g.side })
}

/// A full rotation counts even when slightly short: the landing turns the board the rest of the way.
fn whole(angle: f32) -> u8 {
    ((angle.abs() + 0.95) / TAU).floor() as u8
}
fn halves(angle: f32) -> u32 {
    (angle.abs() / PI).round() as u32
}

const FRONT: [Text; 3] = [t("сальто вперёд", "frontflip"), t("двойное сальто вперёд", "double frontflip"), t("тройное сальто вперёд", "triple frontflip")];
const BACK: [Text; 3] = [t("сальто назад", "backflip"), t("двойное сальто назад", "double backflip"), t("тройное сальто назад", "triple backflip")];
const ROLL: [Text; 3] = [t("бочка", "barrel roll"), t("двойная бочка", "double barrel roll"), t("тройная бочка", "triple barrel roll")];

/// "Double back flip + barrel roll + 360 + indy"; empty if it was a plain jump.
fn name(turns: Turns, air: f32, grab: Option<Grab>) -> Option<Line> {
    let mut s = Line::default();
    if air < AIR {
        return None;
    }
    let mut add = |part: std::fmt::Arguments| {
        let _ = if s.is_empty() { s.write_fmt(part) } else { s.write_str(" + ").and_then(|()| s.write_fmt(part)) };
    };
    let many = |n: u8, names: [Text; 3]| names[(n.clamp(1, 3) - 1) as usize];
    let (flips, rolls, spin) = (whole(turns.flip), whole(turns.roll), halves(turns.spin));
    if flips > 0 {
        // In English the side is part of the word itself.
        add(format_args!("{}", if turns.flip > 0.0 { many(flips, FRONT) } else { many(flips, BACK) }));
    }
    if rolls > 0 {
        add(format_args!("{}", many(rolls, ROLL)));
    }
    if spin > 0 {
        add(format_args!("{}", spin * 180));
    }
    if let Some(g) = grab {
        add(format_args!("{}", grab_name(g).0));
    }
    if s.is_empty() { None } else { Some(capital(&s)) }
}
/// The journal entries the flight has earned.
fn kinds(turns: Turns, grab: Option<Grab>, out: &mut List<&'static Entry, 8>) {
    let (flips, rolls, spin) = (whole(turns.flip), whole(turns.roll), halves(turns.spin));
    let mut add = |yes: bool, key: &str| {
        if yes && let Some(e) = entry(key) {
            out.push(e);
        }
    };
    add(flips > 0 && turns.flip > 0.0, "trick-frontflip");
    add(flips > 0 && turns.flip < 0.0, "trick-backflip");
    add(rolls > 0, "trick-barrel");
    add(flips > 1 || rolls > 1, "trick-double");
    add(flips > 0 && spin > 1, "trick-cork");
    add(spin == 1, "trick-spin-180");
    add(spin > 1, "trick-spin-360");
    if let Some(g) = grab {
        add(true, grab_name(g).1);
    }
}
/// Everything the name of a trick is made of: words and numbers (degrees and metres). Prepared before the run.
pub fn words() -> (impl Iterator<Item = Text>, impl Iterator<Item = u16>) {
    let grabs = [Grab::Indy, Grab::Melon, Grab::Nose, Grab::Tail, Grab::Safety].map(|g| grab_name(g).0);
    (FRONT.into_iter().chain(BACK).chain(ROLL).chain(grabs).chain([RAILED]), (RAIL as u16..80).chain((1..8).map(|k| k * 180)))
}
/// The words in the name of a rail.
const RAILED: Text = t("По перилам м", "m on a rail");

impl Moves {
    /// Call it after every physics step. The second part of the answer comes in the frame of a landing or at
    /// the end of a rail.
    pub fn update(&mut self, sim: &Sim, grind: Option<&Grind>, progress: f32, dt: f32) -> (RideFacts, Option<Trick>) {
        self.step(sim.air_time(), turns(sim), (sim.grab() > 0.6).then(|| sim.grab_kind()), sim.down(), grind.map(|g| g.speed * dt), progress, dt)
    }
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, air: f32, turns: Turns, grab: Option<Grab>, down: bool, slid: Option<f32>, progress: f32, dt: f32) -> (RideFacts, Option<Trick>) {
        let mut facts = RideFacts { air, down, progress, grind: slid.unwrap_or(0.0), ..Default::default() };
        let mut done = None;
        if down {
            // A combo dies out silently.
            (self.chain, self.railed) = (0, false);
        } else if air <= 0.0 && slid.is_none() && self.air <= 0.0 && self.rail <= 0.0 {
            self.pause += dt;
            // You jump from rail to rail: there is no snow between them.
            self.railed &= self.pause < 0.2;
            if self.pause > PAUSE {
                self.chain = 0;
            }
        }
        if air > 0.0 {
            // A new jump may have begun in the same frame the previous one ended.
            if air < self.air {
                (self.grab, self.kind) = (0.0, None);
            }
            (self.air, self.turns) = (air, turns);
            if grab.is_some() {
                (self.grab, self.kind) = (self.grab + dt, grab);
            }
        } else if self.air > 0.0 {
            if !down {
                (facts.flips, facts.barrels) = (whole(self.turns.flip), whole(self.turns.roll));
                facts.spins = (halves(self.turns.spin) / 2) as u8;
                let held = self.kind.filter(|_| self.grab > GRAB);
                if let Some(text) = name(self.turns, self.air, held) {
                    let mut trick = self.link(text);
                    kinds(self.turns, held, &mut trick.kinds);
                    done = Some(trick);
                }
            }
            (self.air, self.grab, self.kind, self.pause) = (0.0, 0.0, None, 0.0);
        }
        match slid {
            Some(m) => self.rail += m,
            None if self.rail > 0.0 => {
                if self.rail > RAIL && !down {
                    let mut trick = self.link(both!(line!, "По перилам {:.0} м", "{:.0} m on a rail", self.rail));
                    entry("trick-rail").into_iter().for_each(|e| trick.kinds.push(e));
                    if std::mem::replace(&mut self.railed, true) {
                        entry("trick-rail-to-rail").into_iter().for_each(|e| trick.kinds.push(e));
                    }
                    done = Some(trick);
                }
                (self.rail, self.pause) = (0.0, 0.0);
            }
            None => {}
        }
        if let Some(d) = &mut done {
            facts.combo = d.combo;
            if d.combo >= COMBO {
                entry("trick-chain").into_iter().for_each(|e| d.kinds.push(e));
            }
        }
        (facts, done)
    }
    /// One more link.
    fn link(&mut self, text: Line) -> Trick {
        self.chain = self.chain.saturating_add(1);
        Trick { text, combo: self.chain, kinds: List::default() }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;
    fn jump(t: Turns, secs: f32, grab: bool, down: bool) -> (RideFacts, Option<String>) {
        let (f, s) = fly(&mut Moves::default(), t, secs, grab.then_some(Grab::Indy), down);
        (f, s.map(|s| s.text.to_string()))
    }
    fn fly(m: &mut Moves, t: Turns, secs: f32, grab: Option<Grab>, down: bool) -> (RideFacts, Option<Trick>) {
        let n = (secs * 60.0) as i32;
        for i in 1..=n {
            let k = i as f32 / n as f32;
            let t = Turns { spin: t.spin * k, flip: t.flip * k, roll: t.roll * k };
            let (f, s) = m.step(i as f32 / 60.0, t, grab, false, None, 0.0, STEP);
            assert!(s.is_none() && f.flips == 0, "nothing has been done in the air yet");
        }
        let (f, s) = m.step(0.0, Turns::default(), None, down, None, 0.0, STEP);
        assert!(m.step(0.0, Turns::default(), None, down, None, 0.0, STEP).1.is_none(), "one landing, one line");
        (f, s)
    }
    /// Rides for `secs` seconds on the snow or on a rail.
    fn glide(m: &mut Moves, secs: f32, rail: Option<f32>) -> Option<Trick> {
        (0..(secs / STEP) as i32).filter_map(|_| m.step(0.0, Turns::default(), None, false, rail.map(|v| v * STEP), 0.0, STEP).1).last()
    }

    /// The words of the names are prepared before the run: no combination may meet the font in the middle of it.
    #[test]
    fn every_name_is_made_of_ready_words() {
        let (parts, numbers) = words();
        let parts: Vec<Text> = parts.collect();
        let mut ready: std::collections::HashSet<String> = numbers.map(|n| n.to_string()).chain(["+".into()]).collect();
        for w in parts.iter().flat_map(|t| [t.ru, t.en]).flat_map(|t| t.split(' ')) {
            ready.extend([w.to_string(), capital(w).to_string()]);
        }
        let angles = |n: i32| (-n..=n).map(|k| k as f32 * TAU);
        let grabs = [None, Some(Grab::Indy), Some(Grab::Melon), Some(Grab::Nose), Some(Grab::Tail), Some(Grab::Safety)];
        for (flip, roll) in angles(3).flat_map(|f| angles(3).map(move |r| (f, r))) {
            for (spin, grab) in (0..8).flat_map(|k| grabs.map(|g| (k as f32 * PI, g))) {
                let Some(n) = name(Turns { spin, flip, roll }, 1.0, grab) else { continue };
                assert!(n.split(' ').all(|w| ready.contains(w)), "{}", &*n);
            }
        }
        assert!("По перилам 14 м".split(' ').chain("14 m on a rail".split(' ')).all(|w| ready.contains(w)));
    }
    #[test]
    fn tricks_are_named_and_counted() {
        let t = |spin, flip, roll| Turns { spin, flip, roll };
        let (f, s) = jump(t(TAU + 0.2, -TAU + 0.3, 0.0), 1.4, false, false);
        assert_eq!((f.flips, f.spins, f.barrels, s.as_deref()), (1, 1, 0, Some("Сальто назад + 360")));
        assert_eq!(jump(t(0.0, 0.0, TAU), 1.0, false, false).1.as_deref(), Some("Бочка"));
        assert_eq!(jump(t(-PI, 2.0 * TAU, 0.0), 2.0, true, false).1.as_deref(), Some("Двойное сальто вперёд + 180 + инди"));
        assert_eq!(jump(t(0.3, 0.4, 0.0), 1.2, false, false).1, None, "a plain jump");
        assert_eq!(jump(t(PI, 0.0, 0.0), 0.2, false, false).1, None, "a bump");
        let (f, s) = jump(t(0.0, -TAU, 0.0), 1.4, false, true);
        assert_eq!((f.flips, s), (0, None), "fell: does not count");
    }

    #[test]
    fn rails_add_up_to_one_line() {
        let mut m = Moves::default();
        let mut sum = 0.0;
        for _ in 0..140 {
            let (f, s) = m.step(0.0, Turns::default(), None, false, Some(0.1), 0.0, 0.01);
            assert!(s.is_none());
            sum += f.grind;
        }
        let (_, s) = m.step(0.1, Turns::default(), None, false, None, 0.0, 0.01);
        assert_eq!(s.as_ref().map(|s| &*s.text), Some("По перилам 14 м"));
        assert!((sum - 14.0).abs() < 0.01);
    }

    #[test]
    fn tricks_link_across_a_short_pause() {
        let flip = Turns { flip: -TAU, ..Default::default() };
        let keys = |t: &Trick| t.kinds.iter().map(|e| e.key).collect::<Vec<_>>();
        let mut m = Moves::default();
        let a = fly(&mut m, flip, 1.2, Some(Grab::Safety), false).1.unwrap();
        assert_eq!((a.combo, keys(&a)), (1, vec!["trick-backflip", "trick-safety"]));
        // A rail after a flight, then from rail to rail through a plain jump: it keeps the combo going but
        // does not count as a link.
        glide(&mut m, 1.0, None);
        assert!(glide(&mut m, 1.0, Some(9.0)).is_none());
        let b = glide(&mut m, 0.1, None).unwrap();
        assert_eq!((b.combo, keys(&b)), (2, vec!["trick-rail"]));
        assert!(fly(&mut m, Turns::default(), 0.8, None, false).1.is_none());
        glide(&mut m, 1.0, Some(9.0));
        let (f, c) = m.step(0.02, Turns::default(), None, false, None, 0.0, STEP);
        let c = c.unwrap();
        assert_eq!((f.combo, c.combo, keys(&c)), (3, 3, vec!["trick-rail", "trick-rail-to-rail", "trick-chain"]));
        m.step(0.0, Turns::default(), None, false, None, 0.0, STEP);
        // A longer pause: the count starts over.
        glide(&mut m, 2.0, None);
        assert_eq!(fly(&mut m, flip, 1.2, None, false).1.unwrap().combo, 1);
        // A fall ends the combo without saying anything.
        assert!(fly(&mut m, flip, 1.2, None, true).1.is_none());
        assert_eq!(fly(&mut m, flip, 1.2, None, false).1.unwrap().combo, 1);
    }

    #[test]
    fn journal_knows_every_trick() {
        for g in [Grab::Indy, Grab::Melon, Grab::Nose, Grab::Tail, Grab::Safety] {
            assert!(entry(grab_name(g).1).is_some_and(|e| e.small));
        }
        let all = ["frontflip", "backflip", "barrel", "double", "cork", "spin-180", "spin-360", "rail", "rail-to-rail", "chain"];
        assert!(all.iter().all(|k| entry(&format!("trick-{k}")).is_some()));
    }
}
