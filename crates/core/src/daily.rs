//! Run of the day: from the date alone, a level, the sky over it and a small goal. There is no network and no
//! chance here, and the arithmetic is all integer, so one date gives the same run on every system.
//!
//! Every level and every sky draw a number for the day, and the largest wins. This way a new level takes only
//! some of the days, and the rest stay as they were. A finished day keeps its choice in the progress and
//! never changes again.
use crate::{
    lang::{Text, t},
    level::{Goal, LEVELS, LevelId},
    noise::hu,
    ride::{Conditions, NIGHT, Weather},
};

/// The number of the day, counted from 1 January 1970.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(pub i32);
impl Day {
    /// The Gregorian calendar; the year starts in March so that the leap day comes last.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1970..=9999).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        let y = year - (month <= 2) as i32;
        let (era, of_era) = (y / 400, y % 400);
        let of_year = (153 * ((month as i32 + 9) % 12) + 2) / 5 + day as i32 - 1;
        let out = Self(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468);
        // 31 April, or 29 February of an ordinary year, would come out as a neighbouring day.
        (out.date() == (year, month, day)).then_some(out)
    }
    pub fn date(self) -> (i32, u32, u32) {
        let z = self.0.max(0) + 719_468;
        let (era, d) = (z / 146_097, z % 146_097);
        let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
        let of_year = d - (365 * y + y / 4 - y / 100);
        let m = (5 * of_year + 2) / 153;
        let month = if m < 10 { m + 3 } else { m - 9 };
        (y + era * 400 + (month <= 2) as i32, month as u32, (of_year - (153 * m + 2) / 5 + 1) as u32)
    }
    /// 2026-12-24, as in the progress and in `--day`.
    pub fn parse(s: &str) -> Option<Self> {
        let mut p = s.splitn(3, '-').map(|v| v.parse::<u32>().ok().filter(|_| v.bytes().all(|b| b.is_ascii_digit())));
        Self::new(p.next()?? as i32, p.next()??, p.next()??)
    }
}

/// From this hour the windows and fairy lights are on, and a level that starts in the evening is ridden for
/// their sake.
const LIT: f32 = 0.86;
const EVENING: f32 = 0.8;

/// The sky of the day: hour, weather and what to call it next to the name of the level.
#[derive(Debug, PartialEq)]
pub struct Sky {
    /// The name in the progress. It does not change after a release.
    pub key: &'static str,
    /// Empty for the level's own hour: the level table names that one.
    pub name: Option<Text>,
    pub tod: Option<f32>,
    pub weather: Weather,
    pub power: f32,
    pub aurora: f32,
}
const fn sky(key: &'static str, name: Text, tod: f32, weather: Weather, power: f32) -> Sky {
    Sky { key, name: Some(name), tod: Some(tod), weather, power, aurora: 0.0 }
}
/// Every row has been looked at on every level `suits` lets it onto. The weather is weaker than from the
/// menu: the day comes up by itself, and the way has to stay visible.
pub const SKIES: &[Sky] = &[
    Sky { key: "own", name: None, tod: None, weather: Weather::Clear, power: 0.0, aurora: 0.0 },
    sky("sunset-snow", t("снег на закате", "snow at sunset"), 0.2, Weather::Snow, 0.7),
    sky("sunset-clouds", t("облака на закате", "clouds at sunset"), 0.2, Weather::Clouds, 1.0),
    sky("rose", t("розовый вечер", "a pink evening"), 0.5, Weather::Clear, 0.0),
    sky("dusk-snow", t("снег в сумерках", "snow at dusk"), 0.7, Weather::Snow, 0.8),
    sky("dusk-fog", t("туман в сумерках", "fog at dusk"), 0.87, Weather::Fog, 0.5),
    sky("dusk-storm", t("метель в сумерках", "a storm at dusk"), 0.87, Weather::Storm, 0.5),
    sky("evening", t("ясный вечер", "a clear evening"), 0.92, Weather::Clear, 0.0),
    sky("evening-snow", t("снег вечером", "snow in the evening"), 0.92, Weather::Snow, 0.8),
    sky("night", t("лунная ночь", "a moonlit night"), NIGHT, Weather::Clear, 0.0),
    sky("night-snow", t("снег ночью", "snow at night"), NIGHT, Weather::Snow, 0.6),
    Sky { key: "night-aurora", name: Some(t("сияние ночью", "aurora at night")), tod: Some(NIGHT), weather: Weather::Clear, power: 0.0, aurora: 1.0 },
];
impl Sky {
    pub fn find(key: &str) -> Option<&'static Self> {
        SKIES.iter().find(|s| s.key == key)
    }
    /// Whether this sky suits the level. The rule looks at the level table, so it works for new levels too.
    pub fn suits(&self, level: LevelId) -> bool {
        let info = level.info();
        // Clouds are good from above. Riding below them, you would see nothing but grey all the way down.
        (self.weather != Weather::Clouds || info.cloud_sea)
            // An evening level lives by its lights, and in daylight they are off.
            && (info.tod.0 < EVENING || self.tod.is_none_or(|t| t >= LIT))
    }
    fn conditions(&self) -> Conditions {
        Conditions { tod: self.tod, weather: self.weather, power: self.power, aurora: self.aurora }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Daily {
    pub day: Day,
    pub level: LevelId,
    pub sky: &'static Sky,
    pub goal: Goal,
}
/// The number a name draws for this day.
fn lot(day: Day, key: &str) -> u32 {
    key.bytes().fold(hu(day.0 as u32 ^ 0x5bd1_e995), |h, b| hu(h ^ b as u32).wrapping_mul(0x0100_0193))
}
/// A small goal out of a level goal: half as much, or a single trick. A chase and a time limit hurry you, so
/// they stay out of the day.
fn small(g: Goal) -> Option<(&'static str, Goal)> {
    Some(match g {
        Goal::Lights(n) => ("lights", Goal::Lights(n.div_ceil(2))),
        Goal::Air(s) => ("air", Goal::Air((s * 0.5).ceil())),
        Goal::Grind(m) => ("grind", Goal::Grind((m / 30.0).round() * 10.0)),
        Goal::Flips(_) => ("flips", Goal::Flips(1)),
        Goal::Spins(_) => ("spins", Goal::Spins(1)),
        Goal::Clean => ("clean", Goal::Clean),
        Goal::Time(_) | Goal::Lead(_) => return None,
    })
}
impl Daily {
    /// The run of this day. `open`: the levels the player has already reached, `night`: the night is open.
    /// Only courses with a finish are taken: that is what marks the day as done. And only those with goals:
    /// the day picks its own from them, while the long way down and the torches ask for nothing and are not
    /// something to ride in passing.
    pub fn pick(day: Day, open: impl Fn(LevelId) -> bool, night: bool) -> Self {
        let level = LEVELS.iter().filter(|l| l.course && !l.goals.is_empty() && open(l.id)).max_by_key(|l| lot(day, l.key)).map_or(LevelId::Summit, |l| l.id);
        let sky = SKIES.iter().filter(|s| s.suits(level) && (night || !s.conditions().is_night())).max_by_key(|s| lot(day, s.key)).unwrap_or(&SKIES[0]);
        Self::of(day, level, sky)
    }
    pub fn of(day: Day, level: LevelId, sky: &'static Sky) -> Self {
        let goal = level.info().goals.iter().filter_map(|g| small(*g)).max_by_key(|g| lot(day, g.0)).map_or(Goal::Clean, |g| g.1);
        Self { day, level, sky, goal }
    }
    pub fn conditions(&self) -> Conditions {
        self.sky.conditions()
    }
    /// The words after the name of the level: "snow at sunset".
    pub fn hour(&self) -> Text {
        self.sky.name.unwrap_or(self.level.info().hour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar() {
        assert_eq!(Day::new(1970, 1, 1), Some(Day(0)));
        assert_eq!(Day::new(2000, 3, 1), Some(Day(11_017)));
        assert_eq!(Day::parse("2026-12-24"), Some(Day(20_811)));
        // A century and a half in a row: no day was lost or repeated.
        let mut was = Day(0).date();
        for d in 1..55_000 {
            let now = Day(d).date();
            assert_eq!(Day::new(now.0, now.1, now.2), Some(Day(d)));
            assert!(now > was);
            was = now;
        }
        for bad in ["2026-02-29", "2026-04-31", "2026-13-01", "2026-1", "", "день", "-5-1-1", "2026-12-24x", "+2026-1-1"] {
            assert_eq!(Day::parse(bad), None, "{bad}");
        }
        assert!(Day::parse("2028-02-29").is_some());
    }

    /// The numbers are written down: if the choice shifts, the players' past days become different.
    #[test]
    fn one_date_is_one_run_everywhere() {
        let pick = |d: &str| {
            let d = Daily::pick(Day::parse(d).unwrap(), |_| true, true);
            (d.level.info().key, d.sky.key)
        };
        assert_eq!(["2026-12-24", "2026-12-25", "2026-12-26", "2027-01-01"].map(pick), EXPECTED);
    }
    const EXPECTED: [(&str, &str); 4] = [("village", "evening-snow"), ("summit", "dusk-storm"), ("sawmill", "dusk-fog"), ("village", "dusk-storm")];

    #[test]
    fn days_differ_and_stay_playable() {
        let mut seen = std::collections::HashMap::new();
        let days = 20_000..23_000;
        for d in days.clone().map(Day) {
            let a = Daily::pick(d, |_| true, true);
            assert!(a.level.info().course);
            *seen.entry(a.level.info().key).or_insert(0) += 1;
            assert!(a.sky.suits(a.level));
            *seen.entry(a.sky.key).or_insert(0) += 1;
            // A level is locked: only its own days change. The night is locked: only the nights change.
            let b = Daily::pick(d, |l| l != LevelId::Glacier, true);
            assert!(b.level != LevelId::Glacier && (a.level == LevelId::Glacier || a == b));
            let c = Daily::pick(d, |_| true, false);
            assert!(!c.conditions().is_night() && (a.conditions().is_night() || a == c));
            assert!(!matches!(a.goal, Goal::Time(_) | Goal::Lead(_)));
        }
        let courses = LEVELS.iter().filter(|l| l.course && !l.goals.is_empty()).count();
        assert_eq!(seen.len(), courses + SKIES.len(), "every level and every sky comes up");
        for (k, n) in &seen {
            let fair = days.len() / courses;
            assert!(if Sky::find(k).is_some() { *n > 20 } else { (fair * 2 / 3..fair * 3 / 2).contains(n) }, "{k}: {n}");
        }
        assert_eq!(Daily::pick(Day(20_000), |l| l == LevelId::Summit, false).level, LevelId::Summit);
    }

    #[test]
    fn sky_names_are_stable() {
        for (i, s) in SKIES.iter().enumerate() {
            assert!(SKIES[..i].iter().all(|p| p.key != s.key && p.name != s.name));
            assert!(s.key.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
            assert_eq!(s.power > 0.0, s.weather != Weather::Clear);
        }
    }
}
