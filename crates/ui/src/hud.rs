//! The quiet line during a ride. Always a single one, at the bottom of the frame, without a
//! backing; for most of a run it is absent.
//!
//! The rest of the game has one way in: [`Hud::post`] with a [`Notice`]. When a message appears, and whether it
//! does, is up to the queue: danger and rewinding come at once, the rest waits for a calm minute and disappears if
//! none comes.
use crate::{
    layout::{MOUSE, SPACE},
    settings::Captions,
    story::{self, Line},
};
use core3d::{
    atmosphere::smooth,
    lang::{Text as Words, same, t},
    level::Goal,
};

/// Lessons in the controls and the photo mode line. The number is a bit in `Settings::seen`, so do not
/// fill the gaps: 3, 4, 7 and 8 were hints of earlier versions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Hint {
    Steer = 0,
    Jump = 1,
    Grab = 2,
    Photo = 5,
    Flip = 6,
    Balance = 9,
}

/// A piece of a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Key(Words),
    /// A gamepad stick: a letter in a ring.
    Stick(Words),
    Text(Words),
}
use Seg::{Key, Stick, Text};
const fn key(s: &'static str) -> Seg {
    Key(same(s))
}
const LEFT: Seg = Stick(same("L"));
const TURN: Seg = Text(t("поворот", "turn"));
const JUMP: Seg = Text(t("удержать и отпустить", "hold and release"));
const FLIP: Seg = Text(t("в полёте: сальто", "in the air: flip"));
const GRAB: Seg = Text(t("в полёте: грэб", "in the air: grab"));
const BALANCE: Seg = Text(t("на перилах: баланс", "on rails: balance"));
const SNAP: Seg = Text(t("снимок", "take a photo"));
const BACK: Seg = Text(t("назад", "back"));
const REWIND: Seg = Text(t("удержать: отмотать", "hold to rewind"));

impl Hint {
    /// In the order they are taught.
    pub const LESSONS: [Self; 5] = [Self::Steer, Self::Balance, Self::Jump, Self::Flip, Self::Grab];
    fn bit(self) -> u16 {
        1 << self as u8
    }
    pub fn segments(self, pad: bool) -> &'static [Seg] {
        match (self, pad) {
            (Hint::Steer, false) => const { &[key("A"), key("D"), TURN] },
            (Hint::Steer, true) => const { &[LEFT, TURN] },
            (Hint::Jump, false) => const { &[Key(SPACE), JUMP] },
            (Hint::Jump, true) => const { &[key("A"), JUMP] },
            (Hint::Flip, false) => const { &[key("W"), key("S"), FLIP] },
            (Hint::Flip, true) => const { &[LEFT, FLIP] },
            (Hint::Grab, false) => const { &[key("Shift"), GRAB] },
            (Hint::Grab, true) => const { &[key("X"), GRAB] },
            (Hint::Balance, false) => const { &[key("A"), key("D"), BALANCE] },
            (Hint::Balance, true) => const { &[LEFT, BALANCE] },
            (Hint::Photo, false) => const { &[Key(MOUSE), Text(t("обзор", "look")), key("W A S D"), Text(t("полёт", "fly")), Key(SPACE), SNAP, key("Esc"), BACK] },
            (Hint::Photo, true) => const { &[LEFT, Stick(same("R")), Text(t("полёт и обзор", "fly and look")), key("A"), SNAP, key("B"), BACK] },
        }
    }
}
/// Fell: what to rewind with.
pub fn fall_segments(pad: bool) -> &'static [Seg] {
    if pad { const { &[key("B"), REWIND] } } else { const { &[key("Tab"), REWIND] } }
}

/// Everything the game can say during a ride.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Notice {
    /// Appears at once, even in flight. On a familiar level only `short`.
    Danger { text: Words, short: Words },
    /// Lights are being gathered: half of the goal. It is not shown a second time in a run.
    Half { have: u8, of: u8 },
    /// A goal is completed. Goals decided at the finish stay silent on their own.
    Goal(Goal),
    /// A trick or combo new to the journal: `linked` is how many tricks are linked. With fewer than three only the
    /// name is shown.
    Trick { name: Line, linked: u8 },
    /// The first find: its name.
    Find(Words),
    /// The first time in this place.
    Place(Words),
    /// A piece of advice for the level.
    Advice(Words),
    /// The rider fell, and the run can be rewound. Call once per fall.
    Fall,
    /// Rewinding is under way: how much is left in store, 0..1. Call every frame while the button
    /// is held.
    Rewind(f32),
    /// A lesson in the controls. The queue picks it itself.
    Lesson(Hint),
}
impl Notice {
    /// The smaller, the more important.
    fn rank(&self) -> u8 {
        match self {
            Self::Danger { .. } => 0,
            Self::Rewind(_) => 1,
            Self::Fall => 2,
            Self::Goal(_) => 3,
            Self::Lesson(_) => 4,
            Self::Trick { .. } => 5,
            Self::Find(_) => 6,
            Self::Advice(_) => 7,
            Self::Half { .. } => 8,
            Self::Place(_) => 9,
        }
    }
    /// How many seconds it agrees to wait for a calm minute.
    fn patience(&self) -> f32 {
        match self {
            Self::Danger { .. } => 1.0,
            Self::Advice(_) => 4.0,
            Self::Trick { .. } | Self::Place(_) => 5.0,
            Self::Half { .. } => 6.0,
            Self::Find(_) => 8.0,
            _ => f32::MAX,
        }
    }
    fn allowed(&self, c: Captions, known: bool) -> bool {
        match c {
            Captions::None => false,
            Captions::Important => self.rank() <= 4,
            Captions::All => match self {
                Self::Advice(_) | Self::Place(_) => !known,
                Self::Trick { linked, .. } => !known || *linked < 3,
                _ => true,
            },
        }
    }
    /// Appearing, showing, leaving, s.
    fn times(&self, known: bool) -> (f32, f32, f32) {
        match self {
            Self::Danger { .. } => (0.25, if known { 0.85 } else { 1.65 }, 0.5),
            Self::Goal(_) => (0.4, 1.7, 0.5),
            Self::Half { .. } | Self::Trick { .. } => (0.4, 1.2, 0.5),
            Self::Place(_) | Self::Find(_) => (0.4, 1.5, 0.5),
            Self::Advice(s) => (0.4, 0.3 + 0.045 * s.get().chars().count() as f32, 0.5),
            Self::Lesson(_) => (0.4, LESSON.1, 0.5),
            Self::Fall => (0.3, 4.7, 0.3),
            Self::Rewind(_) => (0.3, f32::MAX, 0.3),
        }
    }
    /// One message of each kind, the longest ones: for checks and `--say`.
    #[doc(hidden)]
    pub fn samples() -> [(&'static str, Self); 14] {
        let trick = |name: core3d::lang::Text| Line::from(name.get());
        [
            ("danger", Self::Danger { text: t("Сосны падают! Ищи просвет", "Falling pines! Find the gap"), short: t("Сосны падают!", "Falling pines!") }),
            ("half", Self::Half { have: 6, of: 12 }),
            ("goal", Self::Goal(Goal::Lights(12))),
            ("air", Self::Goal(Goal::Air(9.0))),
            ("trick", Self::Trick { name: trick(t("Двойное сальто назад + 180", "Double backflip + 180")), linked: 1 }),
            ("combo", Self::Trick { name: trick(t("Сальто назад + 360", "Backflip + 360")), linked: 4 }),
            ("find", Self::Find(t("Сова на сосне", "An owl on a pine"))),
            ("place", Self::Place(t("Фонарная улица", "Lantern Street"))),
            ("advice", Self::Advice(t("С перил на перила: прыжок в конце", "Rail to rail: jump at the end"))),
            ("fall", Self::Fall),
            ("rewind", Self::Rewind(0.6)),
            ("jump", Self::Lesson(Hint::Jump)),
            ("flip", Self::Lesson(Hint::Flip)),
            ("balance", Self::Lesson(Hint::Balance)),
        ]
    }
}

/// A chase from behind: how close it is and from which side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Threat {
    /// 0 calm .. 1 about to catch up.
    pub level: f32,
    /// -1 on the left .. 1 on the right.
    pub side: f32,
    /// A wall of snow, not a beast.
    pub snow: bool,
}

/// What is happening on the slope: a suitable minute is chosen from this.
#[derive(Clone, Copy, Debug)]
pub struct RideInfo {
    pub speed: f32,
    pub airborne: bool,
    pub grinding: bool,
    pub tumbling: bool,
    pub steering: bool,
    pub pitching: bool,
    pub jumping: bool,
    pub grabbing: bool,
    /// A calm level: the turn, the jump and the first flip are taught here.
    pub lessons: bool,
    /// Rails matter on this level: balance is taught here.
    pub rails: bool,
    /// A jump, a rail or an obstacle in the next few seconds.
    pub ahead: bool,
    /// Seconds to the finish at the present pace.
    pub left: f32,
    /// The level has been completed before.
    pub known: bool,
    pub captions: Captions,
    pub threat: Threat,
    pub tod: f32,
    /// Played with a gamepad.
    pub pad: bool,
}
impl Default for RideInfo {
    fn default() -> Self {
        Self {
            speed: 0.0,
            airborne: false,
            grinding: false,
            tumbling: false,
            steering: false,
            pitching: false,
            jumping: false,
            grabbing: false,
            lessons: false,
            rails: false,
            ahead: false,
            left: f32::MAX,
            known: false,
            captions: Captions::All,
            threat: Threat::default(),
            tod: 0.0,
            pad: false,
        }
    }
}

/// A lesson stays no less than the first and no longer than the second.
const LESSON: (f32, f32) = (1.5, 2.5);
/// A chase is noticeable from this closeness.
const NOTICE: f32 = 0.3;
/// From this closeness the chase is not interrupted.
const TENSE: f32 = 0.35;
/// A flight shorter than this is a bump.
const HOP: f32 = 0.12;
const CAPACITY: usize = 8;
/// How many past captions to remember: there are never more in forty seconds.
const PAST: usize = 16;
const WINDOW: f32 = 40.0;

struct Shown {
    what: Notice,
    age: f32,
    known: bool,
    /// When it began to fade and how long the fade takes.
    out: Option<(f32, f32)>,
}
impl Shown {
    fn new(what: Notice, known: bool) -> Self {
        Self { what, age: 0.0, known, out: None }
    }
    fn alpha(&self) -> f32 {
        let gone = self.out.map_or(0.0, |(at, len)| smooth((self.age - at) / len));
        smooth(self.age / self.what.times(self.known).0) * (1.0 - gone)
    }
    /// Leave within `len` seconds, unless it is already leaving faster.
    fn leave(&mut self, len: f32) {
        let end = self.age + len;
        if self.out.is_none_or(|(at, l)| at + l > end) {
            // Already fading: the new course picks up the current visibility instead of starting
            // from full.
            let done = self.out.map_or(0.0, |(at, l)| ((self.age - at) / l).clamp(0.0, 0.95));
            let whole = len / (1.0 - done);
            self.out = Some((self.age - whole * done, whole));
        }
    }
    fn gone(&self) -> bool {
        self.out.is_some_and(|(at, len)| self.age >= at + len)
    }
}

#[derive(Default)]
pub struct Hud {
    shown: Option<Shown>,
    queue: [Option<(Notice, f32)>; CAPACITY],
    clock: f32,
    /// When captions were on the screen: start and end.
    past: [(f32, f32); PAST],
    last: usize,
    /// The end of the last caption.
    ended: f32,
    /// Seconds on the snow, in flight and lying on the snow.
    ground: f32,
    air: f32,
    down: f32,
    /// Seconds since the start of the chase; negative while there is none.
    chase: f32,
    /// Whether there has been a jump since the last lesson.
    jumped: bool,
    half: bool,
    /// Falls for as long as the game has been open.
    falls: u8,
    /// The rewind was confirmed this many seconds ago.
    held: Option<f32>,
    pub pad: bool,
    known: bool,
    threat: Threat,
    tod: f32,
    /// Photo mode: its own line, the run beneath it waits.
    photo: Option<(Photo, f32)>,
    /// Show and hold: shots and measurements.
    pinned: bool,
}
#[derive(Clone, Copy)]
enum Photo {
    Keys,
    Said(Words),
}

impl Hud {
    pub fn new() -> Self {
        let mut h = Self::default();
        h.restart();
        h
    }
    /// A new run. Falls are remembered: rewinding is mentioned only the first two times.
    pub fn restart(&mut self) {
        *self = Self { pad: self.pad, falls: self.falls, chase: -1.0, ended: -100.0, past: [(-100.0, -100.0); PAST], ..Self::default() };
    }

    /// The only way in: tell the player something.
    pub fn post(&mut self, n: Notice) {
        if self.pinned {
            return;
        }
        match n {
            Notice::Rewind(left) => {
                if self.held.replace(0.0).is_none() {
                    self.queue = [None; CAPACITY];
                }
                if let Some(Shown { what: Notice::Rewind(now), out: None, .. }) = &mut self.shown {
                    *now = left;
                    return;
                }
                // The previous store in the queue is out of date.
                self.drop(|q| matches!(q, Notice::Rewind(_)));
            }
            Notice::Half { .. } => {
                if std::mem::replace(&mut self.half, true) {
                    return;
                }
            }
            Notice::Goal(g) => {
                if story::goal_done(g).is_none() {
                    return;
                }
                // One event, one line.
                self.drop(|q| match g {
                    Goal::Lights(_) => matches!(q, Notice::Half { .. }),
                    Goal::Flips(_) | Goal::Spins(_) => matches!(q, Notice::Trick { .. }),
                    _ => false,
                });
            }
            // Every link of a combo arrives anew: the last one speaks.
            Notice::Trick { .. } => self.drop(|q| matches!(q, Notice::Trick { .. })),
            Notice::Fall => {
                self.falls = self.falls.saturating_add(1);
                self.drop(|q| matches!(q, Notice::Fall));
            }
            _ => {}
        }
        // A full queue loses the least important.
        let slot = self.queue.iter().position(Option::is_none).or_else(|| {
            let worst = (0..CAPACITY).max_by_key(|i| self.queue[*i].map_or(0, |q| q.0.rank()))?;
            self.queue[worst].is_some_and(|q| q.0.rank() > n.rank()).then_some(worst)
        });
        if let Some(i) = slot {
            self.queue[i] = Some((n, 0.0));
        }
    }
    fn drop(&mut self, f: impl Fn(&Notice) -> bool) {
        for q in &mut self.queue {
            if q.is_some_and(|q| f(&q.0)) {
                *q = None;
            }
        }
    }

    /// Call every frame of a ride. `seen` is kept in the settings; returns true if it has changed.
    pub fn ride(&mut self, dt: f32, info: &RideInfo, seen: &mut u16) -> bool {
        (self.pad, self.known, self.tod) = (info.pad, info.known, info.tod);
        self.clock += dt;
        self.air = if info.airborne { self.air + dt } else { 0.0 };
        self.down = if info.tumbling { self.down + dt } else { 0.0 };
        let off = self.air > HOP || info.grinding || info.tumbling;
        self.ground = if off { 0.0 } else { self.ground + dt };
        self.jumped |= self.air > 0.3;

        let k = 1.0 - (-dt / 0.6).exp();
        self.threat.level += (info.threat.level - self.threat.level) * k;
        if info.threat.level > 0.0 {
            self.threat.side += (info.threat.side - self.threat.side) * k;
            self.threat.snow = info.threat.snow;
            self.chase = self.chase.max(0.0) + dt;
        } else {
            self.chase = -1.0;
        }
        if self.pinned {
            return false;
        }

        self.held = self.held.map(|t| t + dt).filter(|t| *t < 0.1);
        for q in &mut self.queue {
            if let Some((n, t)) = q {
                *t += dt;
                if *t > n.patience() || matches!(n, Notice::Fall) && *t > 0.5 && !info.tumbling || matches!(n, Notice::Rewind(_)) && self.held.is_none() {
                    *q = None;
                }
            }
        }

        // --- what is on the screen ---
        let down = self.down;
        if let Some(s) = &mut self.shown {
            if !s.what.allowed(info.captions, info.known) {
                self.shown = None;
            } else {
                let done = match s.what {
                    Notice::Rewind(_) => self.held.is_none(),
                    Notice::Fall => down == 0.0,
                    Notice::Danger { .. } => false,
                    _ => off,
                };
                if done {
                    s.leave(0.3);
                }
                if let Notice::Lesson(h) = s.what
                    && s.out.is_none()
                    && s.age > 0.4 + LESSON.0
                    && match h {
                        Hint::Steer | Hint::Balance => info.steering,
                        Hint::Jump => info.jumping,
                        Hint::Flip => info.pitching,
                        Hint::Grab => info.grabbing,
                        Hint::Photo => false,
                    }
                {
                    s.leave(0.5);
                }
            }
        }

        // --- what comes next ---
        let mut best: Option<(u8, usize)> = None;
        for (i, q) in self.queue.iter().enumerate() {
            let Some((n, _)) = q else { continue };
            let ready = match n {
                Notice::Danger { .. } | Notice::Rewind(_) => true,
                Notice::Fall => info.tumbling && (self.falls <= 2 || self.down > 3.0),
                _ => self.calm(info, n),
            };
            if ready && n.allowed(info.captions, info.known) && best.is_none_or(|b| n.rank() < b.0) {
                best = Some((n.rank(), i));
            }
        }
        if let Some(s) = &mut self.shown {
            // The urgent displaces the ordinary and an earlier urgent; two lines are never shown at
            // once.
            if best.is_some_and(|b| b.0 <= 2 && s.what.rank() >= b.0) {
                s.leave(0.12);
            }
            return false;
        }
        let lesson = self.lesson(info, *seen).map(Notice::Lesson);
        if let (Some(n @ Notice::Lesson(h)), true) = (lesson, lesson.is_some_and(|l| best.is_none_or(|b| l.rank() < b.0))) {
            *seen |= h.bit();
            self.jumped = false;
            self.show(n);
            return true;
        }
        if let Some((n, _)) = best.and_then(|b| self.queue[b.1].take()) {
            self.show(n);
        }
        false
    }

    /// The lesson for which this is a suitable minute.
    fn lesson(&self, info: &RideInfo, seen: u16) -> Option<Hint> {
        Hint::LESSONS.into_iter().find(|h| {
            seen & h.bit() == 0
                && match h {
                    Hint::Steer => info.lessons,
                    Hint::Jump => info.lessons && self.clock > 9.0 && info.speed > 7.0,
                    Hint::Flip | Hint::Grab => info.lessons && self.jumped && seen & Hint::Jump.bit() != 0,
                    Hint::Balance => info.rails,
                    Hint::Photo => false,
                }
                && Notice::Lesson(*h).allowed(info.captions, info.known)
                && self.calm(info, &Notice::Lesson(*h))
        })
    }

    /// Whether the player may be distracted by this line now.
    fn calm(&self, info: &RideInfo, n: &Notice) -> bool {
        let (gap, budget) = if info.known { (6.0, 4.0) } else { (4.0, 8.0) };
        let (rise, hold, fall) = n.times(info.known);
        // After a landing a breather is needed, while at the start there is snow under the board
        // from the very beginning.
        self.ground >= 0.5
            && self.air == 0.0
            && !info.ahead
            && info.threat.level < TENSE
            && (self.chase < 0.0 || self.chase > 4.0)
            && self.clock > 2.0
            && info.left > 6.0
            && self.clock - self.ended >= gap
            && self.spoken() + rise + hold + fall <= budget
    }
    /// How much of the last forty seconds had text on the screen.
    fn spoken(&self) -> f32 {
        let from = self.clock - WINDOW;
        self.past.iter().map(|(a, b)| (b - a.max(from)).max(0.0)).sum()
    }
    fn show(&mut self, n: Notice) {
        self.shown = Some(Shown::new(n, self.known));
        self.last = (self.last + 1) % PAST;
        self.past[self.last] = (self.clock, self.clock);
    }

    /// Moves the times; call every frame except when paused. In photo mode the line of the run
    /// waits.
    pub fn update(&mut self, dt: f32, photo: bool) {
        if let Some((what, t)) = &mut self.photo {
            *t += dt;
            if *t > what.life() {
                self.photo = None;
            }
        }
        if photo || self.pinned {
            return;
        }
        if let Some(s) = &mut self.shown {
            s.age += dt;
            let (rise, hold, fall) = s.what.times(s.known);
            if s.out.is_none() && s.age >= rise + hold {
                s.out = Some((s.age, fall));
            }
            self.past[self.last].1 = self.clock;
            self.ended = self.clock;
            if s.gone() {
                self.shown = None;
            }
        }
    }

    /// Show at once and hold until told otherwise: shots, measurements and checks of the look.
    #[doc(hidden)]
    pub fn hold(&mut self, n: Notice) {
        self.shown = Some(Shown { age: 0.8, ..Shown::new(n, self.known) });
        self.pinned = true;
    }

    /// The line of this frame and its visibility.
    pub fn line(&self) -> Option<(&Notice, f32)> {
        self.shown.as_ref().map(|s| (&s.what, s.alpha())).filter(|s| s.1 > 0.004)
    }
    /// On a familiar level danger is named with one word.
    pub fn brief(&self) -> bool {
        self.shown.as_ref().is_some_and(|s| s.known)
    }

    /// Photo mode: the flight keys.
    pub fn enter_photo(&mut self) {
        self.photo = Some((Photo::Keys, 0.0));
    }
    pub fn leave_photo(&mut self) {
        self.photo = None;
    }
    /// The answer of photo mode: whether the shot was saved.
    pub fn say(&mut self, text: Words) {
        self.photo = Some((Photo::Said(text), 0.0));
    }
    pub fn photo(&self) -> Option<(&'static [Seg], Option<Words>, f32)> {
        self.photo.map(|(what, t)| {
            let a = smooth(t / 0.3) * (1.0 - smooth((t - what.life() + 0.5) / 0.5));
            match what {
                Photo::Keys => (Hint::Photo.segments(self.pad), None, a),
                Photo::Said(w) => (&[][..], Some(w), a),
            }
        })
    }

    /// A chase: strength 0..1 past the threshold, side, whether it is snow, time of day.
    pub fn threat(&self) -> Option<(f32, f32, bool, f32)> {
        let k = smooth((self.threat.level - NOTICE) / (1.0 - NOTICE));
        (k > 0.004).then_some((k, self.threat.side, self.threat.snow, self.tod))
    }
    pub fn busy(&self) -> bool {
        self.shown.is_some() || self.photo.is_some()
    }
}
impl Photo {
    fn life(&self) -> f32 {
        match self {
            Self::Keys => 7.0,
            Self::Said(_) => 3.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    const RIDE: RideInfo = RideInfo {
        speed: 12.0,
        airborne: false,
        grinding: false,
        tumbling: false,
        steering: false,
        pitching: false,
        jumping: false,
        grabbing: false,
        lessons: false,
        rails: false,
        ahead: false,
        left: 100.0,
        known: false,
        captions: Captions::All,
        threat: Threat { level: 0.0, side: 0.0, snow: false },
        tod: 0.0,
        pad: false,
    };
    const ALL_SEEN: u16 = u16::MAX;
    const PINE: Notice = Notice::Place(t("Опушка", "Forest Edge"));
    const LOGS: Notice = Notice::Danger { text: t("Брёвна! Держись правее", "Logs! Keep to the right"), short: t("Брёвна!", "Logs!") };

    fn new() -> Hud {
        Hud::new()
    }
    /// How many of `secs` seconds had text on the screen.
    fn run(h: &mut Hud, secs: f32, info: RideInfo, seen: &mut u16) -> f32 {
        let mut lit = 0.0;
        for _ in 0..(secs / DT).round() as i32 {
            h.ride(DT, &info, seen);
            h.update(DT, false);
            lit += if h.line().is_some() { DT } else { 0.0 };
        }
        lit
    }
    fn is(h: &Hud, f: impl Fn(&Notice) -> bool) -> bool {
        h.line().is_some_and(|l| f(l.0) && l.1 > 0.9)
    }

    #[test]
    fn lessons_come_once_one_per_jump() {
        let (mut h, mut seen) = (new(), 0);
        let still = RideInfo { lessons: true, ..RIDE };
        run(&mut h, 2.6, still, &mut seen);
        assert!(is(&h, |n| matches!(n, Notice::Lesson(Hint::Steer))));
        run(&mut h, 2.5, RideInfo { steering: true, ..still }, &mut seen);
        assert!(h.line().is_none(), "turned, the lesson has left");
        run(&mut h, 5.5, still, &mut seen);
        assert!(is(&h, |n| matches!(n, Notice::Lesson(Hint::Jump))));
        assert!(run(&mut h, 60.0, still, &mut seen) < 2.5, "no jump yet, too early for the flip");
        for want in [Hint::Flip, Hint::Grab] {
            assert_eq!(run(&mut h, 0.8, RideInfo { airborne: true, ..still }, &mut seen), 0.0, "no time to read in flight");
            run(&mut h, 1.0, still, &mut seen);
            assert!(is(&h, |n| matches!(n, Notice::Lesson(h) if *h == want)));
            run(&mut h, 40.0, still, &mut seen);
        }
        let mut again = new();
        assert_eq!(run(&mut again, 30.0, still, &mut seen), 0.0, "what was seen is not repeated");
        let mut h = new();
        run(&mut h, 2.6, RideInfo { rails: true, ..RIDE }, &mut 0);
        assert!(is(&h, |n| matches!(n, Notice::Lesson(Hint::Balance))));
    }

    #[test]
    fn everything_waits_for_a_calm_moment() {
        let busy = [
            RideInfo { airborne: true, ..RIDE },
            RideInfo { grinding: true, ..RIDE },
            RideInfo { tumbling: true, ..RIDE },
            RideInfo { ahead: true, ..RIDE },
            RideInfo { left: 5.0, ..RIDE },
            RideInfo { threat: Threat { level: 0.5, ..Default::default() }, ..RIDE },
        ];
        for b in busy {
            let (mut h, mut seen) = (new(), ALL_SEEN);
            run(&mut h, 10.0, RIDE, &mut seen);
            h.post(Notice::Goal(Goal::Lights(12)));
            h.post(PINE);
            assert_eq!(run(&mut h, 6.0, b, &mut seen), 0.0, "{b:?}");
            run(&mut h, 1.2, RIDE, &mut seen);
            assert!(is(&h, |n| matches!(n, Notice::Goal(_))), "the goal waited long enough");
            assert!(run(&mut h, 20.0, RIDE, &mut seen) < 2.5, "the place did not get its turn");
            h.post(LOGS);
            run(&mut h, 0.5, b, &mut seen);
            assert!(is(&h, |n| matches!(n, Notice::Danger { .. })), "danger does not wait: {b:?}");
        }
        // The chase has only begun: the first seconds belong to it.
        let (mut h, mut seen) = (new(), ALL_SEEN);
        run(&mut h, 10.0, RIDE, &mut seen);
        h.post(Notice::Goal(Goal::Lights(12)));
        let far = RideInfo { threat: Threat { level: 0.1, ..Default::default() }, ..RIDE };
        assert_eq!(run(&mut h, 3.8, far, &mut seen), 0.0);
        assert!(run(&mut h, 1.0, far, &mut seen) > 0.5);
    }

    #[test]
    fn take_off_puts_the_line_out() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        run(&mut h, 5.0, RIDE, &mut seen);
        h.post(PINE);
        run(&mut h, 0.8, RIDE, &mut seen);
        assert!(h.line().is_some());
        // A bump does not put the line out, a jump does so in a third of a second.
        run(&mut h, 0.1, RideInfo { airborne: true, ..RIDE }, &mut seen);
        run(&mut h, 0.4, RIDE, &mut seen);
        assert!(is(&h, |_| true));
        run(&mut h, 0.5, RideInfo { airborne: true, ..RIDE }, &mut seen);
        assert!(h.line().is_none());
        assert_eq!(run(&mut h, 10.0, RIDE, &mut seen), 0.0, "and does not come back");
    }

    #[test]
    fn danger_takes_the_line() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        run(&mut h, 5.0, RIDE, &mut seen);
        h.post(PINE);
        run(&mut h, 1.0, RIDE, &mut seen);
        h.post(LOGS);
        run(&mut h, 0.45, RIDE, &mut seen);
        assert!(is(&h, |n| matches!(n, Notice::Danger { .. })));
        assert!((run(&mut h, 10.0, RIDE, &mut seen) - 2.05).abs() < 0.1);
        // A familiar level: one word and half as long.
        let known = RideInfo { known: true, ..RIDE };
        run(&mut h, 0.1, known, &mut seen);
        h.post(LOGS);
        run(&mut h, 0.4, known, &mut seen);
        assert!(h.brief());
        assert!(run(&mut h, 10.0, known, &mut seen) < 1.3);
    }

    #[test]
    fn important_first_and_never_too_much() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        run(&mut h, 5.0, RIDE, &mut seen);
        for i in 0..20 {
            h.post(if i % 2 == 0 { PINE } else { Notice::Find(t("Сова", "An owl")) });
        }
        h.post(Notice::Goal(Goal::Grind(120.0)));
        run(&mut h, 0.6, RIDE, &mut seen);
        assert!(is(&h, |n| matches!(n, Notice::Goal(_))), "a full queue makes room for a goal");
        for known in [false, true] {
            let (mut h, info) = (new(), RideInfo { known, ..RIDE });
            let mut lit = 0.0;
            for _ in 0..100 {
                h.post(Notice::Find(t("Сова", "An owl")));
                lit += run(&mut h, 2.0, info, &mut seen);
            }
            assert!(lit / 200.0 < if known { 0.11 } else { 0.21 }, "{known}: {lit}");
        }
    }

    #[test]
    fn goals_absorb_what_they_repeat() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        run(&mut h, 5.0, RideInfo { ahead: true, ..RIDE }, &mut seen);
        h.post(Notice::Half { have: 6, of: 12 });
        h.post(Notice::Trick { name: "Back flip".into(), linked: 1 });
        h.post(Notice::Goal(Goal::Lights(12)));
        h.post(Notice::Goal(Goal::Flips(1)));
        h.post(Notice::Goal(Goal::Clean));
        h.post(Notice::Half { have: 6, of: 12 });
        assert_eq!(h.queue.iter().flatten().count(), 2);
        assert!((run(&mut h, 30.0, RIDE, &mut seen) - 5.2).abs() < 0.2);
    }

    #[test]
    fn captions_can_be_fewer_or_none() {
        for (captions, want) in [(Captions::All, 1.0), (Captions::Important, 0.0), (Captions::None, 0.0)] {
            let (mut h, info) = (new(), RideInfo { captions, lessons: true, ..RIDE });
            run(&mut h, 5.0, info, &mut ALL_SEEN.clone());
            h.post(PINE);
            assert_eq!(run(&mut h, 8.0, info, &mut ALL_SEEN.clone()).min(1.0), want, "{captions:?}");
            h.post(LOGS);
            assert_eq!(run(&mut h, 5.0, info, &mut ALL_SEEN.clone()) > 0.0, captions != Captions::None);
            let mut seen = 0;
            run(&mut h, 60.0, info, &mut seen);
            assert_eq!(seen != 0, captions != Captions::None, "a lesson not shown does not count as learned");
        }
        // Switched off in mid-phrase: it goes out at once.
        let mut h = new();
        run(&mut h, 3.0, RIDE, &mut ALL_SEEN.clone());
        h.post(LOGS);
        run(&mut h, 0.5, RIDE, &mut ALL_SEEN.clone());
        run(&mut h, DT, RideInfo { captions: Captions::None, ..RIDE }, &mut ALL_SEEN.clone());
        assert!(h.line().is_none());
    }

    #[test]
    fn fall_and_rewind() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        let down = RideInfo { tumbling: true, speed: 0.0, ..RIDE };
        for fall in 1..=3 {
            run(&mut h, 6.0, RIDE, &mut seen);
            h.post(Notice::Fall);
            run(&mut h, 1.0, down, &mut seen);
            assert_eq!(is(&h, |n| matches!(n, Notice::Fall)), fall <= 2, "fall {fall}");
            run(&mut h, 2.8, down, &mut seen);
            assert!(is(&h, |n| matches!(n, Notice::Fall)), "lying for long: give a hint");
            run(&mut h, 0.4, RIDE, &mut seen);
            assert!(h.line().is_none(), "stood up: the hint has left");
        }
        h.post(PINE);
        for i in 0..90 {
            h.post(Notice::Rewind(1.0 - i as f32 / 90.0));
            run(&mut h, DT, down, &mut seen);
        }
        assert!(is(&h, |n| matches!(n, Notice::Rewind(left) if *left < 0.05)));
        assert!(run(&mut h, 10.0, RIDE, &mut seen) < 0.5, "released: it went out, and the queue is empty");
    }

    #[test]
    fn pause_and_photo_keep_the_line() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        run(&mut h, 5.0, RIDE, &mut seen);
        h.post(PINE);
        run(&mut h, 1.0, RIDE, &mut seen);
        h.enter_photo();
        (0..60).for_each(|_| h.update(DT, true));
        assert!(h.photo().is_some_and(|p| p.0.len() == 8 && p.2 > 0.9));
        h.say(t("Снимок сохранён", "Photo saved"));
        (0..60).for_each(|_| h.update(DT, true));
        assert!(h.photo().is_some_and(|p| p.1.is_some()));
        h.leave_photo();
        assert!(is(&h, |n| matches!(n, Notice::Place(_))), "the line of the run was waiting");
        run(&mut h, 3.0, RIDE, &mut seen);
        assert!(!h.busy());
    }

    #[test]
    fn chase_is_felt_only_when_close() {
        let (mut h, mut seen) = (new(), ALL_SEEN);
        let near = |level| RideInfo { threat: Threat { level, side: 0.6, snow: false }, ..RIDE };
        run(&mut h, 4.0, near(0.28), &mut seen);
        assert!(h.threat().is_none());
        run(&mut h, 4.0, near(0.9), &mut seen);
        assert!(h.threat().is_some_and(|t| t.0 > 0.6 && t.1 > 0.5));
        run(&mut h, 4.0, near(0.0), &mut seen);
        assert!(h.threat().is_none());
    }
}
