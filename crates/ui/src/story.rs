//! Слова истории: уровни, цели, герои, время. Рисования здесь нет.
use core3d::{
    both,
    lang::{self, Lang, Text, t},
    level::{Character, Goal, LevelId},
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
/// Слово при числе на текущем языке: у русского три формы, у английского две.
fn count(n: u32, ru: [&'static str; 3], en: [&'static str; 2]) -> &'static str {
    match lang::now() {
        Lang::Ru => plural(n, ru),
        Lang::En => en[(n != 1) as usize],
    }
}
pub fn goal(g: Goal) -> Line {
    match g {
        Goal::Lights(n) => both!(line!, "Собрать {n} {}", "Gather {n} {}", count(n as u32, ["огонёк", "огонька", "огоньков"], ["light", "lights"])),
        Goal::Clean => both!(line!, "Доехать без падений", "Finish without a fall"),
        Goal::Grind(m) => both!(line!, "Проскользить по перилам {m:.0} м", "Slide {m:.0} m on rails"),
        Goal::Flips(1) => both!(line!, "Сделать сальто или бочку", "Land a flip or a barrel roll"),
        Goal::Flips(n) => both!(line!, "Сделать {n} сальто или {}", "Land {n} flips or {}", count(n as u32, ["бочку", "бочки", "бочек"], ["barrel roll", "barrel rolls"])),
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

pub fn hour(id: LevelId) -> Text {
    match id {
        LevelId::Free => t("от заката до вечера", "from sunset to evening"),
        LevelId::Summit => t("последнее солнце", "the last of the sun"),
        LevelId::BearForest => t("лучи сквозь сосны", "light through the pines"),
        LevelId::Avalanche => t("розовый снег", "pink snow"),
        LevelId::Sawmill => t("сумерки", "dusk"),
        LevelId::Village => t("вечер в огнях", "an evening of lights"),
    }
}
pub fn intro(id: LevelId) -> Text {
    match id {
        LevelId::Free => t("Вся гора одним спуском", "The whole mountain in one run"),
        LevelId::Summit => t("Облака внизу, первые прыжки", "Clouds below, first jumps"),
        LevelId::BearForest => t("Узкие просеки. Кто-то не спит", "Narrow trails. Someone is awake"),
        LevelId::Avalanche => t("Кулуар, обрывы и гул за спиной", "A couloir, drops, a rumble behind"),
        LevelId::Sawmill => t("Перила, брёвна, коньки крыш", "Rails, logs and rooftops"),
        LevelId::Village => t("Вельвет, гирлянды и праздник", "Corduroy, garlands, a feast"),
    }
}
/// Заголовок финиша.
pub fn finish(id: LevelId) -> Text {
    match id {
        LevelId::Free | LevelId::Village => t("Вот и деревня", "Home in the village"),
        LevelId::Summit => t("Вершина позади", "The summit is behind"),
        LevelId::BearForest => t("Лес позади", "Out of the woods"),
        LevelId::Avalanche => t("Снова тихо", "Quiet again"),
        LevelId::Sawmill => t("Уже видно огни", "Lights in sight"),
    }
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
