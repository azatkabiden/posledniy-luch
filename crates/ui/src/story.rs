//! The words of the story: goals, heroes, time. The words about the levels are in the table `core3d::level::LEVELS`.
//! There is no drawing here.
use crate::hud::{Notice, Seg, fall_segments};
use core3d::{
    both,
    daily::{Daily, Day},
    lang::{self, Lang, Text, t},
    level::{Character, Goal},
    outfits::Need,
};
use std::fmt::{self, Write};

/// A short string on the stack: menus and on-the-way captions put text together without touching memory.
/// The excess is dropped.
#[derive(Clone, Copy, PartialEq)]
pub struct Line {
    bytes: [u8; Self::CAP],
    len: usize,
}
impl Default for Line {
    fn default() -> Self {
        Self { bytes: [0; Self::CAP], len: 0 }
    }
}
impl Line {
    const CAP: usize = 160;
    pub fn new(a: fmt::Arguments) -> Self {
        let mut s = Self::default();
        let _ = s.write_fmt(a);
        s
    }
}
impl From<&str> for Line {
    fn from(s: &str) -> Self {
        Self::new(format_args!("{s}"))
    }
}
impl Write for Line {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            let n = c.len_utf8();
            if self.len + n > Self::CAP {
                break;
            }
            c.encode_utf8(&mut self.bytes[self.len..]);
            self.len += n;
        }
        Ok(())
    }
}
impl std::ops::Deref for Line {
    type Target = str;
    fn deref(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}
impl fmt::Debug for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", &**self)
    }
}
impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self)
    }
}
#[macro_export]
macro_rules! line {
    ($($t:tt)*) => { $crate::story::Line::new(format_args!($($t)*)) };
}

/// The form of a Russian word after a number: 1 огонёк, 2 огонька, 5 огоньков.
pub fn plural(n: u32, [one, few, many]: [&'static str; 3]) -> &'static str {
    match (n % 10, n % 100) {
        (_, 11..=14) => many,
        (1, _) => one,
        (2..=4, _) => few,
        _ => many,
    }
}

/// The word after a number in the current language: Russian has three forms, English two.
fn count(n: u32, ru: [&'static str; 3], en: [&'static str; 2]) -> &'static str {
    match lang::now() {
        Lang::Ru => plural(n, ru),
        Lang::En => en[(n != 1) as usize],
    }
}
/// "lights" after "14 of 23".
pub fn lights(n: u8) -> &'static str {
    // After «из» Russian takes the genitive: из 21 огонька, из 23 огоньков.
    count(n as u32, ["огонька", "огоньков", "огоньков"], ["light", "lights"])
}
pub fn goal(g: Goal) -> Line {
    match g {
        Goal::Lights(n) => both!(line!, "Собрать {n} {}", "Gather {n} {}", count(n as u32, ["огонёк", "огонька", "огоньков"], ["light", "lights"])),
        Goal::Clean => both!(line!, "Доехать без падений", "Finish without a fall"),
        Goal::Grind(m) => both!(line!, "Проскользить по перилам {m:.0} м", "Slide {m:.0} m on rails"),
        Goal::Flips(1) => both!(line!, "Сделать сальто или бочку", "Land a flip or a barrel roll"),
        Goal::Flips(n) => both!(line!, "Сделать {n} сальто или {}", "Land {n} flips or {}", count(n as u32, ["бочку", "бочки", "бочек"], ["barrel roll", "barrel rolls"])),
        Goal::Spins(1) => both!(line!, "Прокрутить полный оборот", "Land a full 360"),
        Goal::Spins(n) => both!(line!, "Прокрутить {n} полных {}", "Land {n} full {}", count(n as u32, ["оборот", "оборота", "оборотов"], ["turn", "turns"])),
        Goal::Air(s) => both!(line!, "Провести в полёте {s:.0} {}", "Spend {s:.0} {} in the air", count(s as u32, ["секунду", "секунды", "секунд"], ["second", "seconds"])),
        Goal::Time(s) => both!(line!, "Спуститься быстрее {}", "Get down in under {}", clock(s)),
        Goal::Lead(m) => both!(line!, "Держать погоню дальше {m:.0} м", "Stay {m:.0} m ahead of the chase"),
    }
}

/// The name of a day: "Today", "Yesterday", "24 December", and with the year if it was another one.
pub fn day(d: Day, today: Day) -> Line {
    match today.0 - d.0 {
        0 => return t("Сегодня", "Today").get().into(),
        1 => return t("Вчера", "Yesterday").get().into(),
        2 => return t("Позавчера", "Two days ago").get().into(),
        _ => {}
    }
    const MONTHS: [Text; 12] = [
        t("января", "January"), t("февраля", "February"), t("марта", "March"), t("апреля", "April"), t("мая", "May"), t("июня", "June"),
        t("июля", "July"), t("августа", "August"), t("сентября", "September"), t("октября", "October"), t("ноября", "November"), t("декабря", "December"),
    ];
    let (y, m, n) = d.date();
    let month = MONTHS[m as usize - 1];
    if y == today.date().0 { both!(line!, "{n} {month}", "{month} {n}") } else { both!(line!, "{n} {month} {y}", "{month} {n}, {y}") }
}
/// "The Glacier, snow at sunset".
pub fn run(d: &Daily) -> Line {
    line!("{}, {}", d.level.title(), d.hour())
}

/// How to unlock an outfit: one short phrase and how much has been reached.
pub fn need(n: Need, have: usize) -> Line {
    let so_far = |s: Line| if have > 0 { both!(line!, "{s}, есть {have}", "{s}, {have} so far") } else { s };
    match n {
        Need::Nothing => Line::default(),
        Need::Goals(n) => so_far(both!(line!, "Выполни {n} {}", "Complete {n} {}", count(n as u32, ["цель", "цели", "целей"], ["goal", "goals"]))),
        Need::Places(n) => so_far(both!(line!, "Найди {n} {}", "Find {n} {}", count(n as u32, ["место", "места", "мест"], ["place", "places"]))),
        Need::Tricks(n) => so_far(both!(line!, "Сделай {n} {}", "Land {n} {}", count(n as u32, ["разный трюк", "разных трюка", "разных трюков"], ["trick", "different tricks"]))),
        Need::Campfire => both!(line!, "Посиди у костра в деревне", "Sit by the fire in the village"),
    }
}

/// The same goal once it is completed. Empty for those decided at the finish: on the way they are
/// not mentioned.
pub fn goal_done(g: Goal) -> Option<Line> {
    Some(match g {
        Goal::Lights(n) => both!(line!, "{n} {}", "{n} {} gathered", count(n as u32, ["огонёк собран", "огонька собрано", "огоньков собрано"], ["light", "lights"])),
        Goal::Grind(m) => both!(line!, "{m:.0} м по перилам", "{m:.0} m on rails"),
        Goal::Air(s) => both!(line!, "{s:.0} {} в полёте", "{s:.0} {} in the air", count(s as u32, ["секунда", "секунды", "секунд"], ["second", "seconds"])),
        Goal::Flips(1) => both!(line!, "Переворот удался", "Flip landed"),
        Goal::Flips(n) => both!(line!, "{n} {}", "{n} {} landed", count(n as u32, ["переворот", "переворота", "переворотов"], ["flip", "flips"])),
        Goal::Spins(1) => both!(line!, "Полный оборот", "Full 360 landed"),
        Goal::Spins(n) => both!(line!, "{n} полных {}", "{n} full {}", count(n as u32, ["оборот", "оборота", "оборотов"], ["turn", "turns"])),
        Goal::Clean | Goal::Time(_) | Goal::Lead(_) => return None,
    })
}

/// A message as one line: for the logs of checks.
pub fn brief(n: &Notice) -> Line {
    let keys = |s: &[Seg]| {
        let mut out = Line::default();
        for s in s {
            let _ = match s {
                Seg::Key(t) | Seg::Stick(t) => write!(out, "[{t}] "),
                Seg::Text(t) => write!(out, "{t} "),
            };
        }
        out
    };
    match n {
        Notice::Danger { text, .. } => line!("! {text}"),
        Notice::Half { have, of: n } => line!("~ {}", of(*have, *n)),
        Notice::Goal(g) => line!("* {}", goal_done(*g).unwrap_or_default()),
        Notice::Trick { name, linked } => line!("{linked}x {name}"),
        Notice::Find(t) | Notice::Place(t) => line!("« {t} »"),
        Notice::Advice(t) => line!("{t}"),
        Notice::Fall => keys(fall_segments(false)),
        Notice::Rewind(left) => line!("<< {left:.2}"),
        Notice::Lesson(h) => keys(h.segments(false)),
    }
}

/// With a capital letter.
pub fn capital(s: &str) -> Line {
    let mut out = Line::default();
    let mut c = s.chars();
    let _ = c.next().map_or(Ok(()), |f| f.to_uppercase().try_for_each(|f| out.write_char(f)));
    let _ = out.write_str(c.as_str());
    out
}

/// The fairy lights at half of the goal: "6 of 12".
pub fn of(have: u8, of: u8) -> Line {
    both!(line!, "{have} из {of}", "{have} of {of}")
}

/// Time as on a clock: 1:52.
pub fn clock(s: f32) -> Line {
    let n = s.max(0.0).round() as u32;
    line!("{}:{:02}", n / 60, n % 60)
}

pub fn hero(c: Character) -> Text {
    match c {
        Character::Snowboarder => t("Сноубордист", "Snowboarder"),
        Character::Skier => t("Лыжник", "Skier"),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use core3d::{level::LevelId, ride::Mode};
    /// A result for checking the finish.
    pub fn report() -> quest::Report {
        let mut goals = core3d::actors::List::default();
        LevelId::BearForest.info().goals.iter().enumerate().for_each(|(i, g)| goals.push(quest::Aim { goal: *g, have: 6.0, of: 9.0, done: i != 1 }));
        quest::Report { level: LevelId::BearForest, character: Character::Skier, mode: Mode::Usual, time: 112.0, lights: 14, lights_total: 23, goals, today: None, falls: 1, returns: 0, air: 1.4, rail: 0.0, combo: 2, best_time: Some(112.0), pace: Some(-1.4), fresh: Default::default() }
    }
    #[test]
    fn words() {
        assert_eq!(&*goal(Goal::Lights(12)), "Собрать 12 огоньков");
        assert_eq!(&*goal(Goal::Lights(21)), "Собрать 21 огонёк");
        assert_eq!(&*goal(Goal::Lights(3)), "Собрать 3 огонька");
        assert_eq!(&*goal(Goal::Time(150.0)), "Спуститься быстрее 2:30");
        assert_eq!(&*clock(59.7), "1:00");
        assert_eq!(&*clock(8.2), "0:08");
        let long = Line::from("ё".repeat(500).as_str());
        assert_eq!(long.chars().count(), 80, "long text is cut at a letter");
    }
}
