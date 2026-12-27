//! Что за спуск сейчас: уровень, герой, режим и условия. Собирает приложение, читают `sim`, `fx`, `gfx`, `audio` и `quest`.
//! Значения по умолчанию это игра без всяких добавок: ни картинка, ни физика от них не меняются.
use crate::{
    lang::{Text, t},
    level::{Character, Goal, LevelId},
};

/// Как едем. Что в режиме есть, а чего нет, говорит его строка в `MODES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Mode {
    #[default]
    Usual,
    Zen,
}
#[derive(Debug)]
pub struct ModeInfo {
    pub mode: Mode,
    /// Имя в настройках и в `--mode`. После выпуска не меняется.
    pub key: &'static str,
    pub title: Text,
    pub about: Text,
    /// Цели, рекорды и счёт.
    pub goals: bool,
    /// Медведь, лавина, падающие сосны и брёвна.
    pub chase: bool,
    /// Надписи во время езды.
    pub words: bool,
}
/// Все режимы, в том порядке, в каком их показывает меню.
pub const MODES: &[ModeInfo] = &[
    ModeInfo { mode: Mode::Usual, key: "usual", title: t("Как обычно", "As usual"), about: t("Погоня, цели и подсказки", "The chase, goals and hints"), goals: true, chase: true, words: true },
    ModeInfo { mode: Mode::Zen, key: "zen", title: t("Дзен", "Zen"), about: t("Ни погони, ни целей, ни слов", "No chase, no goals, no words"), goals: false, chase: false, words: false },
];
impl Mode {
    pub fn info(self) -> &'static ModeInfo {
        MODES.iter().find(|m| m.mode == self).unwrap_or(&MODES[0])
    }
    pub fn from_key(key: &str) -> Option<Self> {
        MODES.iter().find(|m| m.key == key).map(|m| m.mode)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Weather {
    #[default]
    Clear,
    Snow,
    /// Море облаков: слой лежит поперёк спуска, в него въезжают и из него выныривают.
    Clouds,
    Fog,
    Storm,
}
impl Weather {
    pub const ALL: [Self; 5] = [Self::Clear, Self::Snow, Self::Clouds, Self::Fog, Self::Storm];
    /// Сила, с которой погоду включает меню.
    pub fn usual(self) -> f32 {
        match self {
            Self::Clear => 0.0,
            Self::Snow | Self::Clouds => 1.0,
            Self::Fog => 0.8,
            Self::Storm => 0.85,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Snow => "snow",
            Self::Clouds => "clouds",
            Self::Fog => "fog",
            Self::Storm => "storm",
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.key() == key)
    }
}

/// Время суток глубокой ночи. Вечер заканчивается на 1, за ним солнца и зари уже нет, светит луна.
pub const NIGHT: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Conditions {
    /// Время суток, застывшее на весь спуск; пусто, если его ведёт уровень.
    pub tod: Option<f32>,
    pub weather: Weather,
    /// Сила погоды 0..1. У ясной ничего не значит.
    pub power: f32,
    /// Полярное сияние 0..1.
    pub aurora: f32,
}
impl Conditions {
    /// Сила именно этой погоды: ноль, если сейчас другая.
    pub fn amount(&self, w: Weather) -> f32 {
        if self.weather == w { self.power.clamp(0.0, 1.0) } else { 0.0 }
    }
    /// Во сколько раз снегопад гуще обычного.
    pub fn snowfall(&self) -> f32 {
        1.0 + 2.0 * self.amount(Weather::Snow) + 3.0 * self.amount(Weather::Storm)
    }
    pub fn is_night(&self) -> bool {
        self.tod.is_some_and(|t| t > 1.2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Ride {
    pub level: LevelId,
    pub hero: Character,
    pub mode: Mode,
    pub conditions: Conditions,
    /// Долгий спуск, если едут его; `level` тогда участок, который под доской сейчас.
    pub trip: Option<LevelId>,
    /// Маленькая цель спуска дня вместо целей уровня.
    pub goal: Option<Goal>,
}
impl Ride {
    pub fn new(level: LevelId, hero: Character) -> Self {
        Self { level, hero, ..Self::default() }
    }
    /// Что едут: строка таблицы, под которой спуск стоит на карте и в рекордах.
    pub fn whole(&self) -> LevelId {
        self.trip.unwrap_or(self.level)
    }
    /// Участки долгого спуска; у обычного уровня пусто.
    pub fn parts(&self) -> &'static [LevelId] {
        self.trip.map_or(&[], |t| t.info().parts)
    }
    /// Номер нынешнего участка.
    pub fn part(&self) -> usize {
        self.parts().iter().position(|p| *p == self.level).unwrap_or(0)
    }
    /// Участок, который начнётся сразу за этим, без остановки.
    pub fn onward(&self) -> Option<LevelId> {
        self.parts().get(self.part() + 1).copied()
    }
    /// Время суток кадра. `own` считает физика по пройденному пути; уровень растягивает на путь свой кусок вечера.
    pub fn tod(&self, own: f32, progress: f32) -> f32 {
        let info = self.level.info();
        let (a, b) = info.tod;
        self.conditions.tod.unwrap_or(if info.course { a + (b - a) * progress } else { own })
    }
    /// Сила своей метели уровня на этой доле пути. Там, где погоду выбирает игрок, ноль.
    pub fn storm(&self, progress: f32) -> f32 {
        let keys = self.level.info().storm;
        let i = keys.partition_point(|k| k.0 <= progress);
        match (i.checked_sub(1).map(|i| keys[i]), keys.get(i)) {
            (Some((a, x)), Some(&(b, y))) => x + (y - x) * crate::atmosphere::smooth((progress - a) / (b - a)),
            (Some((_, x)), None) => x,
            (None, Some(&(_, y))) => y,
            (None, None) => 0.0,
        }
    }
    /// Условия кадра. Своя метель уровня сильнее погоды из меню: на перевале она и есть спуск.
    /// `storm` лежит в `FrameState`, поэтому при перемотке назад метель возвращается вместе с местом.
    pub fn now(&self, storm: f32) -> Conditions {
        if self.level.info().storm.is_empty() { self.conditions } else { Conditions { weather: Weather::Storm, power: storm, ..self.conditions } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ride_adds_nothing() {
        let r = Ride::default();
        assert_eq!((r.conditions.snowfall(), r.conditions.aurora, r.tod(0.37, 0.9)), (1.0, 0.0, 0.37));
        assert!(r.mode.info().goals && r.mode.info().chase && r.mode.info().words);
        let r = Ride::new(LevelId::BearForest, Character::Skier);
        assert!((r.tod(0.9, 0.5) - 0.32).abs() < 1e-6);
        let c = Conditions { tod: Some(0.7), weather: Weather::Snow, power: 0.5, aurora: 0.0 };
        assert_eq!((Ride { conditions: c, ..r }.tod(0.1, 0.1), c.snowfall(), c.amount(Weather::Fog)), (0.7, 2.0, 0.0));
    }

    /// Метель перевала идёт по пути и не зависит от меню, а время суток из меню остаётся. Другим уровням своя погода не мешает.
    #[test]
    fn the_pass_brings_its_own_storm() {
        let asked = Conditions { tod: Some(NIGHT), weather: Weather::Fog, power: 0.8, aurora: 0.3 };
        let r = Ride { conditions: asked, ..Ride::new(LevelId::Pass, Character::Skier) };
        let mut last = r.storm(0.0);
        for i in 1..=1000 {
            let s = r.storm(i as f32 / 1000.0);
            assert!((0.0..=1.0).contains(&s) && (s - last).abs() < 0.02, "скачок метели на {i}");
            last = s;
        }
        assert!(r.storm(0.3) > 0.8 && r.storm(0.85) == 0.0 && r.storm(1.0) == 0.0);
        let c = r.now(r.storm(0.3));
        assert_eq!((c.tod, c.aurora, c.amount(Weather::Fog)), (Some(NIGHT), 0.3, 0.0));
        assert!(c.amount(Weather::Storm) > 0.8);
        assert_eq!((r.now(0.0).snowfall(), r.now(0.0).amount(Weather::Storm)), (1.0, 0.0));
        let other = Ride { level: LevelId::Summit, ..r };
        assert_eq!((other.storm(0.3), other.now(0.0)), (0.0, asked));
    }

    #[test]
    fn trip_goes_part_by_part() {
        let mut r = Ride { trip: Some(LevelId::Long), ..Ride::new(LevelId::Summit, Character::Skier) };
        let mut seen = 1;
        while let Some(next) = r.onward() {
            assert!((r.tod(0.0, 1.0) - Ride { level: next, ..r }.tod(0.0, 0.0)).abs() < 1e-6, "солнце не прыгает");
            (r.level, seen) = (next, seen + 1);
        }
        assert_eq!((r.whole(), seen, r.part()), (LevelId::Long, r.parts().len(), 4));
        assert_eq!((Ride::default().whole(), Ride::default().onward()), (LevelId::Free, None));
    }

    #[test]
    fn names_are_stable_and_unique() {
        for (i, m) in MODES.iter().enumerate() {
            assert_eq!(MODES.iter().position(|o| o.mode == m.mode), Some(i));
            assert_eq!(Mode::from_key(m.key), Some(m.mode));
        }
        assert!(Weather::ALL.iter().all(|w| Weather::from_key(w.key()) == Some(*w)));
        assert!(Weather::ALL.iter().all(|w| (*w == Weather::Clear) == (w.usual() == 0.0)));
    }
}
