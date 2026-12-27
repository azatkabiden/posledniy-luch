//! What run this is: level, rider, mode and conditions. The app puts it together; `sim`, `fx`, `gfx`, `audio`
//! and `quest` read it. The default values are the game without any extras: neither the picture nor the
//! physics changes because of them.
use crate::{
    lang::{Text, t},
    level::{Character, Goal, LevelId},
};

/// How we ride. What a mode has and what it lacks is said by its row in `MODES`.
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
    /// The name in the settings and in `--mode`. It does not change after a release.
    pub key: &'static str,
    pub title: Text,
    pub about: Text,
    /// Goals, records and the tally.
    pub goals: bool,
    /// The bear, the avalanche, falling pines and logs.
    pub chase: bool,
    /// Captions during the ride.
    pub words: bool,
}
/// All the modes, in the order the menu shows them.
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
    /// A sea of clouds: the layer lies across the descent, you ride into it and come out below.
    Clouds,
    Fog,
    Storm,
}
impl Weather {
    pub const ALL: [Self; 5] = [Self::Clear, Self::Snow, Self::Clouds, Self::Fog, Self::Storm];
    /// The strength the menu switches the weather on with.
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

/// Time of day in deep night. The evening ends at 1; past it there is no sun or afterglow, and the moon
/// shines.
pub const NIGHT: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Conditions {
    /// A time of day frozen for the whole run; empty if the level drives it.
    pub tod: Option<f32>,
    pub weather: Weather,
    /// Strength of the weather 0..1. Means nothing in clear weather.
    pub power: f32,
    /// The aurora 0..1.
    pub aurora: f32,
}
impl Conditions {
    /// The strength of this very weather: zero if it is another one now.
    pub fn amount(&self, w: Weather) -> f32 {
        if self.weather == w { self.power.clamp(0.0, 1.0) } else { 0.0 }
    }
    /// How many times denser than usual the snowfall is.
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
    /// The long way down, if that is what is being ridden; `level` is then the section under the board now.
    pub trip: Option<LevelId>,
    /// The small goal of the run of the day instead of the level's goals.
    pub goal: Option<Goal>,
}
impl Ride {
    pub fn new(level: LevelId, hero: Character) -> Self {
        Self { level, hero, ..Self::default() }
    }
    /// What is being ridden: the row of the table under which the run stands on the map and in the records.
    pub fn whole(&self) -> LevelId {
        self.trip.unwrap_or(self.level)
    }
    /// The sections of the long way down; empty for an ordinary level.
    pub fn parts(&self) -> &'static [LevelId] {
        self.trip.map_or(&[], |t| t.info().parts)
    }
    /// The number of the current section.
    pub fn part(&self) -> usize {
        self.parts().iter().position(|p| *p == self.level).unwrap_or(0)
    }
    /// The section that starts right after this one, without a stop.
    pub fn onward(&self) -> Option<LevelId> {
        self.parts().get(self.part() + 1).copied()
    }
    /// Time of day of the frame. The physics works out `own` from the distance covered; the level stretches
    /// its own piece of the evening over the route.
    pub fn tod(&self, own: f32, progress: f32) -> f32 {
        let info = self.level.info();
        let (a, b) = info.tod;
        self.conditions.tod.unwrap_or(if info.course { a + (b - a) * progress } else { own })
    }
    /// Strength of the level's own storm at this share of the route. Zero where the player chooses the
    /// weather.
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
    /// The conditions of the frame. The level's own storm overrides the weather from the menu: on the pass it
    /// is the ride itself. `storm` lives in `FrameState`, so rewinding brings the storm back along with the
    /// place.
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

    /// The storm on the pass follows the route and does not depend on the menu, while the time of day from
    /// the menu stays. Other levels are not affected by it.
    #[test]
    fn the_pass_brings_its_own_storm() {
        let asked = Conditions { tod: Some(NIGHT), weather: Weather::Fog, power: 0.8, aurora: 0.3 };
        let r = Ride { conditions: asked, ..Ride::new(LevelId::Pass, Character::Skier) };
        let mut last = r.storm(0.0);
        for i in 1..=1000 {
            let s = r.storm(i as f32 / 1000.0);
            assert!((0.0..=1.0).contains(&s) && (s - last).abs() < 0.02, "the storm jumps at {i}");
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
            assert!((r.tod(0.0, 1.0) - Ride { level: next, ..r }.tod(0.0, 0.0)).abs() < 1e-6, "the sun does not jump");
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
