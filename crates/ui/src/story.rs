//! Слова истории: уровни, цели, герои, время. Рисования здесь нет.
use core3d::level::{Character, Goal, LevelId};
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

/// Цели уровней. Мир выбранного уровня ещё не загружен, а карта уже их показывает;
/// с настоящими уровнями таблицу сверяет тест приложения.
pub fn goals(id: LevelId) -> &'static [Goal] {
    use Goal::*;
    match id {
        LevelId::Free => &[],
        LevelId::Summit => &[Lights(12), Flips(1), Air(9.0)],
        LevelId::BearForest => &[Lights(10), Clean, Lead(9.0)],
        LevelId::Avalanche => &[Lights(9), Air(9.0), Lead(30.0)],
        LevelId::Sawmill => &[Lights(10), Grind(120.0), Clean],
        LevelId::Village => &[Lights(10), Grind(90.0), Time(150.0)],
    }
}
pub fn goal(g: Goal) -> Line {
    match g {
        Goal::Lights(n) => line!("Собрать {n} {}", plural(n as u32, ["огонёк", "огонька", "огоньков"])),
        Goal::Clean => line!("Доехать без падений"),
        Goal::Grind(m) => line!("Проскользить по перилам {m:.0} м"),
        Goal::Flips(1) => line!("Сделать сальто или бочку"),
        Goal::Flips(n) => line!("Сделать {n} сальто или {}", plural(n as u32, ["бочку", "бочки", "бочек"])),
        Goal::Air(s) => line!("Провести в полёте {s:.0} {}", plural(s as u32, ["секунду", "секунды", "секунд"])),
        Goal::Time(s) => line!("Спуститься быстрее {}", clock(s)),
        Goal::Lead(m) => line!("Держать погоню дальше {m:.0} м"),
    }
}

/// Время как на часах: 1:52.
pub fn clock(s: f32) -> Line {
    let n = s.max(0.0).round() as u32;
    line!("{}:{:02}", n / 60, n % 60)
}

pub fn hour(id: LevelId) -> &'static str {
    match id {
        LevelId::Free => "от заката до вечера",
        LevelId::Summit => "последнее солнце",
        LevelId::BearForest => "лучи сквозь сосны",
        LevelId::Avalanche => "розовый снег",
        LevelId::Sawmill => "сумерки",
        LevelId::Village => "вечер в огнях",
    }
}
pub fn intro(id: LevelId) -> &'static str {
    match id {
        LevelId::Free => "Вся гора одним спуском",
        LevelId::Summit => "Облака внизу, первые прыжки",
        LevelId::BearForest => "Узкие просеки. Кто-то не спит",
        LevelId::Avalanche => "Кулуар, обрывы и гул за спиной",
        LevelId::Sawmill => "Перила, брёвна, коньки крыш",
        LevelId::Village => "Вельвет, гирлянды и праздник",
    }
}
/// Заголовок финиша.
pub fn finish(id: LevelId) -> &'static str {
    match id {
        LevelId::Free | LevelId::Village => "Вот и деревня",
        LevelId::Summit => "Вершина позади",
        LevelId::BearForest => "Лес позади",
        LevelId::Avalanche => "Снова тихо",
        LevelId::Sawmill => "Уже видно огни",
    }
}

pub fn hero(c: Character) -> &'static str {
    match c {
        Character::Snowboarder => "Сноубордист",
        Character::Skier => "Лыжник",
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Итог для проверки финиша.
    pub fn report() -> quest::Report {
        let mut goals = core3d::actors::List::default();
        super::goals(LevelId::BearForest).iter().enumerate().for_each(|(i, g)| goals.push((*g, i != 1)));
        quest::Report { level: LevelId::BearForest, character: Character::Skier, time: 112.0, lights: 14, lights_total: 23, goals, falls: 1, returns: 0, best_time: Some(112.0) }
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
