//! Слова истории: цели, герои, время. Слова об уровнях лежат в таблице `core3d::level::LEVELS`. Рисования здесь нет.
use core3d::{
    both,
    lang::{self, Lang, Text, t},
    level::{Character, Goal},
};
use std::fmt::{self, Write};

/// Короткая строка на стеке: меню и надписи в пути собирают текст, не трогая память. Лишнее отбрасывается.
#[derive(Clone, Copy)]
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
impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self)
    }
}
#[macro_export]
macro_rules! line {
    ($($t:tt)*) => { $crate::story::Line::new(format_args!($($t)*)) };
}

/// Форма слова при числе: 1 огонёк, 2 огонька, 5 огоньков.
pub fn plural(n: u32, [one, few, many]: [&'static str; 3]) -> &'static str {
    match (n % 10, n % 100) {
        (_, 11..=14) => many,
        (1, _) => one,
        (2..=4, _) => few,
        _ => many,
    }
}

/// Слово при числе на текущем языке: у русского три формы, у английского две.
fn count(n: u32, ru: [&'static str; 3], en: [&'static str; 2]) -> &'static str {
    match lang::now() {
        Lang::Ru => plural(n, ru),
        Lang::En => en[(n != 1) as usize],
    }
}
/// «огоньков» после «14 из 23».
pub fn lights(n: u8) -> &'static str {
    // После «из» падеж родительный: из 21 огонька, из 23 огоньков.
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

/// Время как на часах: 1:52.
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
    /// Итог для проверки финиша.
    pub fn report() -> quest::Report {
        let mut goals = core3d::actors::List::default();
        LevelId::BearForest.info().goals.iter().enumerate().for_each(|(i, g)| goals.push(quest::Aim { goal: *g, have: 6.0, of: 9.0, done: i != 1 }));
        quest::Report { level: LevelId::BearForest, character: Character::Skier, mode: Mode::Usual, time: 112.0, lights: 14, lights_total: 23, goals, falls: 1, returns: 0, air: 1.4, rail: 0.0, combo: 2, best_time: Some(112.0), pace: Some(-1.4), fresh: Default::default() }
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
        assert_eq!(long.chars().count(), 80, "длинное обрезается по букве");
    }
}
