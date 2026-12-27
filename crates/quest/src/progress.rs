//! Story progress: plain text, so that it can be read and edited by hand.
//!
//! A line starts with a key, followed by words and `name=value` pairs. Everything this build does not know (a
//! level from a newer version, a new field, a new line) survives reading and writing untouched.
use crate::journal::{ENTRIES, Entry, Page};
use crate::{Carry, Fresh, Report};
use core3d::daily::{Daily, Day, Sky};
use core3d::level::{Character, LEVELS, LevelId, STORY};
use core3d::outfits::{Need, OUTFITS, Outfit};
use std::borrow::Cow;
use std::fmt::Write as _;
use std::path::Path;

/// The best on a level of all time, whoever was riding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Best {
    pub done: bool,
    /// The best time, s.
    pub time: Option<f32>,
    /// The most lights in one run.
    pub lights: u8,
    /// Bit i: the level's goal i has been done at least once.
    pub goals: u8,
}
/// The record of one rider on one level.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    pub time: Option<f32>,
    pub lights: u8,
    /// The longest flight, s, the longest slide, m, and the most tricks in a row.
    pub air: f32,
    pub rail: f32,
    pub combo: u8,
}

const HEROES: usize = Character::ALL.len();
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub character: Character,
    /// A hero from a newer version: the name stays in the file until another hero is picked.
    stranger: Option<String>,
    /// By the rows of `LEVELS`; in the file by name, so the order in the table may change.
    best: [Best; LEVELS.len()],
    records: [[Record; HEROES]; LEVELS.len()],
    /// The journal of finds: names of what was found, in order.
    found: Vec<Cow<'static, str>>,
    /// The chosen outfit of each rider.
    outfits: [Option<String>; HEROES],
    /// The interrupted long way down of each rider: the section to continue from and the tally before it.
    trips: [Option<(LevelId, Carry)>; HEROES],
    trip_tails: [String; HEROES],
    /// Finished runs of the day. The level and the sky are written together with the date, so a new level in
    /// the game does not change them.
    days: Vec<(Day, LevelId, &'static Sky)>,
    /// Unknown pairs in the lines of levels and records: the tail is written back as it was.
    tails: [String; LEVELS.len()],
    record_tails: [[String; HEROES]; LEVELS.len()],
    /// Unknown lines as a whole.
    rest: Vec<String>,
    /// The version of the file if it is newer than this build.
    newer: Option<u32>,
}

const MAGIC: &str = "luch-progress";
const VERSION: u32 = 2;
/// A file with more lines than this was not written by us.
const MAX_LINES: usize = 1 << 16;

fn hero(c: Character) -> usize {
    Character::ALL.iter().position(|h| *h == c).unwrap_or(0)
}
/// Names in the file: lower case Latin letters, digits and a hyphen.
fn is_key(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn seconds(v: &str) -> Option<f32> {
    v.parse().ok().filter(|t: &f32| t.is_finite() && *t > 0.0)
}

impl Progress {
    pub fn best(&self, id: LevelId) -> Best {
        self.best[id.row()]
    }
    pub fn record_of(&self, id: LevelId, who: Character) -> Record {
        self.records[id.row()][hero(who)]
    }
    /// Room for the whole journal at once, so that a find in the middle of a run asks for no memory.
    pub fn reserve(&mut self) {
        self.found.reserve(ENTRIES.len());
    }
    /// Writes a find into the journal. `key` is made of lower case Latin letters, digits and hyphens; true if
    /// it was not there yet.
    pub fn find(&mut self, key: &'static str) -> bool {
        debug_assert!(is_key(key), "name of the find: {key}");
        self.note(Cow::Borrowed(key))
    }
    fn note(&mut self, key: Cow<'static, str>) -> bool {
        let new = is_key(&key) && !self.has_found(&key);
        if new {
            self.found.push(key);
        }
        new
    }
    pub fn has_found(&self, key: &str) -> bool {
        self.found.iter().any(|k| k == key)
    }
    pub fn found(&self) -> impl Iterator<Item = &str> {
        self.found.iter().map(|k| &**k)
    }
    /// What has been found on a page of the journal, in the order of the page.
    pub fn page(&self, page: Page) -> impl Iterator<Item = &'static Entry> {
        ENTRIES.iter().filter(move |e| e.page == page && self.has_found(e.key))
    }
    /// How much on the page has not been met yet.
    pub fn unseen(&self, page: Page) -> usize {
        ENTRIES.iter().filter(|e| e.page == page && !self.has_found(e.key)).count()
    }
    /// Where the rider interrupted the long way down; empty if it starts from the summit.
    pub fn trip(&self, who: Character) -> Option<(LevelId, Carry)> {
        self.trips[hero(who)]
    }
    pub fn set_trip(&mut self, who: Character, trip: Option<(LevelId, Carry)>) {
        self.trips[hero(who)] = trip;
        self.trip_tails[hero(who)].clear();
    }
    /// The name of the chosen outfit; empty while the rider wears their usual one.
    pub fn outfit(&self, who: Character) -> Option<&str> {
        self.outfits[hero(who)].as_deref()
    }
    pub fn wear(&mut self, who: Character, key: Option<&str>) {
        debug_assert!(key.is_none_or(is_key), "name of the outfit: {key:?}");
        self.outfits[hero(who)] = key.filter(|k| is_key(k)).map(String::from);
    }
    /// The number of the outfit on the rider. An unknown name from a newer version stays in the file, and
    /// meanwhile the usual one is shown.
    pub fn dressed(&self, who: Character) -> usize {
        self.outfit(who).and_then(Outfit::find).unwrap_or(0)
    }
    /// How much has been gathered towards an outfit and how much is needed. It is worked out from the journal
    /// and the goals, so earlier finds count by themselves, and what is open is not stored separately and
    /// cannot disagree with them.
    pub fn toward(&self, need: Need) -> (usize, usize) {
        let page = |p: Page| self.page(p).count();
        match need {
            Need::Nothing => (0, 0),
            Need::Goals(n) => (LEVELS.iter().map(|l| (self.best(l.id).goals & (((1u32 << l.goals.len()) - 1) as u8)).count_ones() as usize).sum(), n as usize),
            Need::Places(n) => (page(Page::Places), n as usize),
            Need::Tricks(n) => (page(Page::Tricks), n as usize),
            Need::Campfire => (self.has_found("meet-campfire") as usize, 1),
        }
    }
    pub fn has_outfit(&self, i: usize) -> bool {
        OUTFITS.get(i).is_some_and(|o| {
            let (have, of) = self.toward(o.need);
            have >= of
        })
    }
    /// Open outfits as bits, by their numbers in `OUTFITS`.
    pub fn closet(&self) -> u8 {
        (0..OUTFITS.len()).fold(0, |b, i| b | (self.has_outfit(i) as u8) << i)
    }

    /// The run of this day: a finished one stays as it was, the others are picked by the date from what is
    /// open.
    pub fn daily(&self, day: Day) -> Daily {
        match self.days.iter().find(|d| d.0 == day) {
            Some((day, level, sky)) => Daily::of(*day, *level, sky),
            None => Daily::pick(day, |l| self.is_open(l), self.best(LevelId::Village).done),
        }
    }
    pub fn has_ridden(&self, day: Day) -> bool {
        self.days.iter().any(|d| d.0 == day)
    }
    pub fn ridden(&mut self, d: &Daily) {
        if !self.has_ridden(d.day) {
            self.days.push((d.day, d.level, d.sky));
        }
    }

    /// A level is open if nothing opens it or the one that does has been finished. If it has been finished
    /// itself, or a later story level has, it is open too: neither a damaged line nor a new level in the
    /// middle of the story locks what has been done.
    pub fn is_open(&self, id: LevelId) -> bool {
        let done = |l: LevelId| self.best(l).done;
        let later = STORY.iter().skip_while(|l| **l != id).any(|l| done(*l));
        id.opener().is_none_or(done) || done(id) || later
    }
    /// What to offer to continue from. While the story is going on, it is the farthest open level, and once
    /// that is finished, the first of the skipped ones: a new level may appear in the middle of the story.
    /// Then the one closest to having all its goals done, after it the one whose journal is incomplete, and
    /// when everything is found, the whole mountain in one descent.
    pub fn current(&self) -> LevelId {
        let waits = |k: usize| self.is_open(STORY[k]) && !self.best(STORY[k]).done;
        if let Some(first) = (0..STORY.len()).find(|k| waits(*k)) {
            let far = STORY.iter().rposition(|l| self.is_open(*l)).unwrap_or(0);
            // One finish may open two neighbours at once, and it is better to ride them in order.
            return STORY[if !waits(far) { first } else if far > 0 && waits(far - 1) { far - 1 } else { far }];
        }
        let left = |l: LevelId| (0..l.info().goals.len()).filter(|i| self.best(l).goals >> i & 1 == 0).count();
        let goals = STORY.iter().copied().filter(|l| left(*l) > 0).min_by_key(|l| left(*l));
        let unseen = |l: &LevelId| ENTRIES.iter().any(|e| e.level() == Some(*l) && !self.has_found(e.key));
        goals.or_else(|| STORY.iter().copied().find(unseen)).unwrap_or(LevelId::Free)
    }
    /// The time this rider's run is compared with: their own best, or the shared best until they have ridden
    /// here.
    pub fn rival(&self, id: LevelId, who: Character) -> Option<f32> {
        self.record_of(id, who).time.or(self.best(id).time)
    }
    /// Records a finished run. Adds a comparison with the previous one to `report` and returns true on a new
    /// time record. A run without a tally (zen) only opens the way further. An open mountain has no
    /// completion, only records.
    pub fn record(&mut self, report: &mut Report) -> bool {
        let (row, course) = (report.level.row(), report.level.info().course);
        let rival = self.rival(report.level, report.character);
        let b = &mut self.best[row];
        b.done |= course;
        if !report.mode.info().goals {
            return false;
        }
        let better = |old: Option<f32>| report.time.is_finite() && old.is_none_or(|t| report.time < t);
        let record = better(rival);
        if course {
            if better(b.time) {
                b.time = Some(report.time);
            }
            b.lights = b.lights.max(report.lights);
            for (k, a) in report.goals.iter().enumerate() {
                b.goals |= (a.done as u8) << k;
            }
        }
        let own = &mut self.records[row][hero(report.character)];
        if better(own.time) {
            own.time = Some(report.time);
        }
        own.lights = own.lights.max(report.lights);
        report.fresh = Fresh { time: record, air: report.air > own.air, rail: report.rail > own.rail, combo: report.combo > own.combo };
        (own.air, own.rail, own.combo) = (own.air.max(report.air), own.rail.max(report.rail), own.combo.max(report.combo));
        report.best_time = if record { Some(report.time) } else { rival };
        report.pace = rival.map(|t| report.time - t);
        record
    }

    /// The whole contents of the file.
    pub fn text(&self) -> String {
        let mut s = format!("{MAGIC} {}\ncharacter {}\n", self.newer.unwrap_or(VERSION), self.stranger.as_deref().filter(|_| self.character == Character::default()).unwrap_or(self.character.key()));
        for ((l, b), tail) in LEVELS.iter().zip(&self.best).zip(&self.tails).filter(|((_, b), _)| b.done) {
            let _ = writeln!(s, "{} time={:.3} lights={} goals={}{tail}", l.key, b.time.unwrap_or(0.0), b.lights, b.goals);
        }
        for ((l, own), tails) in LEVELS.iter().zip(&self.records).zip(&self.record_tails) {
            for ((who, r), tail) in Character::ALL.iter().zip(own).zip(tails).filter(|((_, r), tail)| **r != Record::default() || !tail.is_empty()) {
                let _ = write!(s, "record {} {} time={:.3} lights={}", l.key, who.key(), r.time.unwrap_or(0.0), r.lights);
                for (k, v) in [("air", r.air), ("rail", r.rail)].iter().filter(|p| p.1 > 0.0) {
                    let _ = write!(s, " {k}={v:.2}");
                }
                if r.combo > 0 {
                    let _ = write!(s, " combo={}", r.combo);
                }
                let _ = writeln!(s, "{tail}");
            }
        }
        for k in &self.found {
            let _ = writeln!(s, "find {k}");
        }
        for (who, k) in Character::ALL.iter().zip(&self.outfits) {
            if let Some(k) = k {
                let _ = writeln!(s, "outfit {} {k}", who.key());
            }
        }
        for ((who, tail), (part, c)) in Character::ALL.iter().zip(&self.trip_tails).zip(&self.trips).filter_map(|(w, t)| Some((w, t.as_ref()?))) {
            let _ = writeln!(
                s,
                "trip {} {} time={:.3} lights={} of={} falls={} returns={} air={:.2} rail={:.2} combo={}{tail}",
                who.key(),
                part.info().key,
                c.time,
                c.lights,
                c.lights_total,
                c.falls,
                c.returns,
                c.air,
                c.rail,
                c.combo
            );
        }
        for (day, level, sky) in &self.days {
            let (y, m, d) = day.date();
            let _ = writeln!(s, "day {y:04}-{m:02}-{d:02} {} {}", level.info().key, sky.key);
        }
        for l in &self.rest {
            let _ = writeln!(s, "{l}");
        }
        s
    }
    /// A damaged line does not erase the rest of the progress. A first-version file differs only in having
    /// fewer lines.
    fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.lines().take(MAX_LINES) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let Some(&key) = words.first() else { continue };
            if !is_key(key) {
                continue;
            }
            if !out.known(key, &words[1..]) {
                out.rest.push(line.trim_end().into());
            }
        }
        out
    }
    /// Parses a line; false if this build does not understand it.
    fn known(&mut self, key: &str, words: &[&str]) -> bool {
        let who = |w: &str| Character::from_key(w).map(hero);
        match (key, words) {
            (MAGIC, _) => self.newer = words.first().and_then(|v| v.parse().ok()).filter(|v| *v > VERSION),
            ("character", [w, ..]) => {
                let known = Character::from_key(w);
                self.stranger = known.is_none().then(|| (*w).into());
                self.character = known.unwrap_or_default();
            }
            ("find", [k]) if is_key(k) => {
                self.note(Cow::Owned((*k).into()));
            }
            ("outfit", [w, k]) if is_key(k) && who(w).is_some() => self.outfits[who(w).unwrap_or(0)] = Some((*k).into()),
            ("trip", [w, part, pairs @ ..]) => {
                let (Some(w), Some(part)) = (who(w), LevelId::from_key(part).filter(|p| LEVELS.iter().any(|l| l.parts.contains(p)))) else { return false };
                let (mut c, tail) = (Carry::default(), &mut self.trip_tails[w]);
                tail.clear();
                for (k, v) in pairs.iter().filter_map(|p| p.split_once('=')) {
                    match k {
                        "time" => c.time = seconds(v).unwrap_or(0.0),
                        "lights" => c.lights = v.parse().unwrap_or(0),
                        "of" => c.lights_total = v.parse().unwrap_or(0),
                        "falls" => c.falls = v.parse().unwrap_or(0),
                        "returns" => c.returns = v.parse().unwrap_or(0),
                        "air" => c.air = seconds(v).unwrap_or(0.0),
                        "rail" => c.rail = seconds(v).unwrap_or(0.0),
                        "combo" => c.combo = v.parse().unwrap_or(0),
                        _ => _ = write!(tail, " {k}={v}"),
                    }
                }
                self.trips[w] = Some((part, c));
            }
            // A level or a sky from a newer version: the line waits for it untouched.
            ("day", [d, l, s]) => {
                let (Some(day), Some(level), Some(sky)) = (Day::parse(d), LevelId::from_key(l), Sky::find(s)) else { return false };
                self.ridden(&Daily::of(day, level, sky));
            }
            ("record", [l, w, pairs @ ..]) => {
                let (Some(l), Some(w)) = (LevelId::from_key(l), who(w)) else { return false };
                let (mut r, tail) = (Record::default(), &mut self.record_tails[l.row()][w]);
                tail.clear();
                for p in pairs {
                    match p.split_once('=') {
                        Some(("time", v)) => r.time = seconds(v),
                        Some(("lights", v)) => r.lights = v.parse().unwrap_or(0),
                        Some(("air", v)) => r.air = seconds(v).unwrap_or(0.0),
                        Some(("rail", v)) => r.rail = seconds(v).unwrap_or(0.0),
                        Some(("combo", v)) => r.combo = v.parse().unwrap_or(0),
                        _ => _ = write!(tail, " {p}"),
                    }
                }
                self.records[l.row()][w] = r;
            }
            _ => {
                let Some(l) = LevelId::from_key(key) else { return false };
                let (mut b, tail) = (Best { done: true, ..Best::default() }, &mut self.tails[l.row()]);
                tail.clear();
                for p in words {
                    match p.split_once('=') {
                        Some(("time", v)) => b.time = seconds(v),
                        Some(("lights", v)) => b.lights = v.parse().unwrap_or(0),
                        Some(("goals", v)) => b.goals = v.parse().unwrap_or(0),
                        Some((k, _)) if is_key(k) => _ = write!(tail, " {p}"),
                        _ => {}
                    }
                }
                self.best[l.row()] = b;
            }
        }
        true
    }
    /// There is no file or it is damaged: we start from a clean sheet, the game does not crash.
    pub fn load(path: &Path) -> Self {
        let mut out = match std::fs::read(path) {
            Ok(b) => Self::parse(&String::from_utf8_lossy(&b)),
            Err(e) => {
                // The file exists but could not be read: set it aside, or the first save would wipe all the progress.
                if e.kind() != std::io::ErrorKind::NotFound {
                    let _ = std::fs::rename(path, path.with_extension("old"));
                }
                Self::default()
            }
        };
        // Finds happen on the move: room for all of them is allocated at once.
        out.found.reserve(ENTRIES.len());
        out
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        Self::write(&self.text(), path)
    }
    /// We write next to it and rename: a power cut in the middle of writing does not damage the old file.
    pub fn write(text: &str, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("tmp");
        {
            use std::io::Write as _;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, path)
    }
}
