//! The lines about a run: at the finish and during a pause. No grades and no scores: what was gathered,
//! what worked out, what is new.
use crate::{
    line,
    story::{self, Line},
};
use core3d::{
    actors::List,
    both,
    lang::{self, Lang, Text, t},
    level::Goal,
    outfits::OUTFITS,
};
use quest::{Aim, Entry, Page, Report};

/// How many journal entries one run remembers.
pub const FINDS: usize = 32;
pub type Finds = List<&'static Entry, FINDS>;

#[derive(Clone, Copy)]
pub struct Row {
    pub text: Line,
    /// The number at the end of the goal line.
    pub tail: Line,
    /// The goal's bulb: lit if done.
    pub bulb: Option<bool>,
    /// A record: the line is amber.
    pub best: bool,
    /// A larger gap before the line.
    pub gap: bool,
}
pub type Rows = List<Row, 16>;
pub const ROW: f32 = crate::layout::DETAIL_STEP;
pub const GAP: f32 = 10.0;
/// The fairy lights of the lights: width, sag and the room under them, in units.
pub const GARLAND: (f32, f32) = (400.0, 13.0);
pub const GARLAND_ROOM: f32 = 46.0;

fn plain(text: Line) -> Row {
    Row { text, tail: Line::default(), bulb: None, best: false, gap: false }
}
/// 6,4 or 6.4.
fn tenths(v: f32) -> Line {
    let n = (v.max(0.0) * 10.0).round() as u32;
    line!("{}{}{}", n / 10, if lang::now() == Lang::Ru { ',' } else { '.' }, n % 10)
}
fn tail(a: &Aim) -> Line {
    let (h, o) = (a.have, a.of);
    match a.goal {
        Goal::Grind(_) if a.done => both!(line!, "{h:.0} м", "{h:.0} m"),
        // A metre not quite reached must not read as reached.
        Goal::Grind(_) => both!(line!, "{:.0} из {o:.0} м", "{:.0} of {o:.0} m", h.floor()),
        Goal::Air(_) if a.done => both!(line!, "{} с", "{} s", tenths(h)),
        Goal::Air(_) => both!(line!, "{} из {o:.0} с", "{} of {o:.0} s", tenths((h * 10.0).floor() / 10.0)),
        Goal::Flips(n) | Goal::Spins(n) if n > 1 && !a.done => both!(line!, "{h:.0} из {o:.0}", "{h:.0} of {o:.0}"),
        Goal::Lead(_) if h != o => both!(line!, "была в {:.0} м", "came within {:.0} m", h.floor()),
        _ => Line::default(),
    }
}
/// How much faster or slower than the previous best.
pub fn pace(d: f32) -> Line {
    let (long, by) = (d.abs() >= 60.0, if d.abs() >= 60.0 { story::clock(d.abs()) } else { tenths(d.abs()) });
    match (d <= 0.0, long) {
        (true, false) => both!(line!, "на {by} с быстрее лучшего", "{by} s faster than your best"),
        (false, false) => both!(line!, "на {by} с медленнее лучшего", "{by} s slower than your best"),
        (true, true) => both!(line!, "на {by} быстрее лучшего", "{by} faster than your best"),
        (false, true) => both!(line!, "на {by} медленнее лучшего", "{by} slower than your best"),
    }
}
/// "In the journal: Sleigh, Full 360 and 3 more".
fn found(finds: &Finds) -> Option<Line> {
    listed(both!(line!, "В журнале: ", "In the journal: "), finds.iter().map(|e| e.name))
}
/// "New outfit: Pine". `fresh`: bits of the outfits unlocked during this run.
fn dressed(fresh: u8) -> Option<Line> {
    let head = if fresh.count_ones() == 1 { both!(line!, "Новый наряд: ", "New outfit: ") } else { both!(line!, "Новые наряды: ", "New outfits: ") };
    listed(head, OUTFITS.iter().enumerate().filter(|(i, _)| fresh >> i & 1 == 1).map(|(_, o)| o.name))
}
fn listed(mut s: Line, mut names: impl Iterator<Item = Text>) -> Option<Line> {
    use std::fmt::Write;
    let _ = write!(s, "{}", names.next()?);
    if let Some(n) = names.next() {
        let _ = write!(s, ", {n}");
    }
    let more = names.count();
    if more > 0 {
        let _ = write!(s, "{}", both!(line!, " и ещё {more}", " and {more} more"));
    }
    Some(s)
}

/// Lights and goals at this minute.
pub fn now(r: &Report) -> Rows {
    let mut out = Rows::default();
    if r.lights_total > 0 {
        out.push(plain(both!(line!, "{} из {} {}", "{} of {} {}", r.lights, r.lights_total, story::lights(r.lights_total))));
    }
    // On a Daily Run there is one goal, its own.
    for (i, a) in r.today.iter().chain(r.goals.iter().filter(|_| r.today.is_none())).enumerate() {
        out.push(Row { tail: tail(a), bulb: Some(a.done), gap: i == 0 && !out.is_empty(), ..plain(story::goal(a.goal)) });
    }
    out
}
/// Everything about a finished run. `roomy`: the window is not low, there is room for finds and a
/// new outfit.
pub fn rows(r: &Report, record: bool, finds: &Finds, outfits: u8, roomy: bool) -> Rows {
    let mut out = now(r);
    let time = if record && r.pace.is_none() { both!(line!, "Время {}, это лучший спуск", "Time {}, your best run", story::clock(r.time)) } else { both!(line!, "Время {}", "Time {}", story::clock(r.time)) };
    out.push(Row { best: record, gap: !out.is_empty(), ..plain(time) });
    if let Some(d) = r.pace {
        out.push(plain(pace(d)));
    }
    if !r.level.info().course || r.level.is_trip() {
        // On the open mountain and on the long run there are no goals: what went best takes their
        // place.
        let more = [
            (r.air >= 0.5, r.fresh.air, both!(line!, "Самый долгий полёт {} с", "Longest flight {} s", tenths(r.air))),
            (r.rail >= 3.0, r.fresh.rail, both!(line!, "Самое длинное скольжение {:.0} м", "Longest slide {:.0} m", r.rail)),
            (r.combo >= 3, r.fresh.combo, both!(line!, "Трюков подряд {}", "Tricks in a row: {}", r.combo)),
        ];
        more.into_iter().filter(|m| m.0).for_each(|m| out.push(Row { best: m.1, ..plain(m.2) }));
    }
    [found(finds), dressed(outfits)].into_iter().flatten().filter(|_| roomy).for_each(|s| out.push(plain(s)));
    out
}
pub fn height(rows: &Rows) -> f32 {
    rows.iter().map(|r| ROW + if r.gap { GAP } else { 0.0 }).sum()
}

/// "four more somewhere out there".
pub fn unseen(n: usize, page: Page) -> Line {
    const COUNT: [Text; 10] =
        [t("одно", "one"), t("два", "two"), t("три", "three"), t("четыре", "four"), t("пять", "five"), t("шесть", "six"), t("семь", "seven"), t("восемь", "eight"), t("девять", "nine"), t("десять", "ten")];
    // Russian words need a gender: place, trick, encounter.
    let word = match (n, page) {
        (1, Page::Tricks) => Some(t("один", "one")),
        (1, Page::Encounters) => Some(t("одна", "one")),
        (2, Page::Encounters) => Some(t("две", "two")),
        _ => COUNT.get(n.wrapping_sub(1)).copied(),
    };
    match word {
        Some(w) => both!(line!, "ещё {w} где-то там", "{w} more out there"),
        None => both!(line!, "ещё {n} где-то там", "{n} more out there"),
    }
}
