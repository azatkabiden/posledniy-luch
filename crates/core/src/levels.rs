//! The level table: everything the game knows about a level before it is loaded. The map, story, music,
//! goals, saves and the `--level` option read it. The world itself is built by a generator in `world`
//! (`world/src/levels.rs`).
//!
//! It lives apart from `level.rs` because that file is part of the model cache fingerprint: a new level does
//! not reset it.
use crate::{
    lang::{Text, same, t},
    level::Goal,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[repr(u8)]
pub enum LevelId {
    /// Free Ride: the original mountain as a whole, without events.
    #[default]
    Free,
    Summit,
    BearForest,
    Avalanche,
    Sawmill,
    Village,
    Glacier,
    Pass,
    Park,
    /// All the sections of the story mountain in one ride.
    Long,
    Torchlight,
}

/// The music of a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// By time of day, as in Free Ride.
    ByHour,
    Ridge,
    Glade,
    Dusk,
    Mill,
    Lanterns,
}

/// Everything the game knows about a level before it is loaded. The rest is built by a generator in `world`.
#[derive(Debug)]
pub struct LevelInfo {
    pub id: LevelId,
    /// The name in saves, in cache files and in `--level`. It does not change after a release.
    pub key: &'static str,
    pub title: Text,
    /// The line under the title on the map, the line next to the map and the heading of the finish.
    pub hour: Text,
    pub intro: Text,
    pub finish: Text,
    /// Time of day at the start and at the end. The story levels continue each other.
    pub tod: (f32, f32),
    pub goals: &'static [Goal],
    /// Part of the story: it stands on the slope of the map, and the next such level follows its finish.
    pub story: bool,
    /// A course with checkpoints, a finish and a record of completion. Otherwise it is an open mountain: you
    /// ride until you stop.
    pub course: bool,
    /// What finishing it opens. A level that nothing opens is available from the start.
    pub opens: &'static [LevelId],
    /// A quiet place where lessons in the controls fit in.
    pub lessons: bool,
    /// The run continues the previous level: you come out of the dark already moving.
    pub rolling: bool,
    pub theme: Theme,
    /// A sea of clouds below.
    pub cloud_sea: bool,
    /// The wind sings in the icy ribs of the couloir.
    pub gully: bool,
    /// Fireworks at the finish.
    pub fireworks: bool,
    /// How many companions with torches ride along with the player.
    pub mates: u8,
    /// The long way down: the sections it is made of, from top to bottom. Such a row has no world of its own.
    pub parts: &'static [LevelId],
    /// The level's own storm: (share of the route, strength 0..1). Where it is given, the level drives the
    /// weather, not the menu.
    pub storm: &'static [(f32, f32)],
}
/// A blank row: the table states only what sets a level apart.
const PLAIN: LevelInfo = LevelInfo {
    id: LevelId::Free,
    key: "",
    title: same(""),
    hour: same(""),
    intro: same(""),
    finish: same(""),
    tod: (0.0, 1.0),
    goals: &[],
    story: true,
    course: true,
    opens: &[],
    lessons: false,
    rolling: true,
    theme: Theme::ByHour,
    cloud_sea: false,
    gully: false,
    fireworks: false,
    mates: 0,
    parts: &[],
    storm: &[],
};

/// All the levels. The order of the rows is the order of the story and the order on the map.
pub const LEVELS: &[LevelInfo] = &[
    LevelInfo {
        id: LevelId::Summit,
        key: "summit",
        title: t("Вершина", "The Summit"),
        hour: t("последнее солнце", "the last of the sun"),
        intro: t("Облака внизу, первые прыжки", "Clouds below, first jumps"),
        finish: t("Вершина позади", "The summit is behind you"),
        tod: (0.0, 0.20),
        goals: &[Goal::Lights(12), Goal::Flips(1), Goal::Air(9.0), Goal::Spins(1)],
        // The forest opens together with the glacier: whoever finished the summit before the glacier appeared
        // has lost nothing.
        opens: &[LevelId::Glacier, LevelId::BearForest],
        lessons: true,
        rolling: false,
        theme: Theme::Ridge,
        cloud_sea: true,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Glacier,
        key: "glacier",
        title: t("Ледник", "The Glacier"),
        hour: t("солнце внутри льда", "sun inside the ice"),
        intro: t("Трещины, грот и большое озеро", "Crevasses, a grotto, a great lake"),
        finish: t("Хижина у озера", "The cabin by the lake"),
        // The sun stands where it went behind the shoulder of the summit and where the forest will begin: any
        // lower and it no longer reaches the bottom of the chute.
        tod: (0.20, 0.20),
        goals: &[Goal::Lights(10), Goal::Air(6.0), Goal::Clean],
        theme: Theme::Ridge,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::BearForest,
        key: "bear-forest",
        title: t("Медвежий лес", "Bear Woods"),
        hour: t("лучи сквозь сосны", "light through the pines"),
        intro: t("Узкие просеки. Кто-то не спит", "Narrow trails. Someone is awake"),
        finish: t("Лес позади", "Out of the woods"),
        tod: (0.20, 0.44),
        goals: &[Goal::Lights(10), Goal::Clean, Goal::Lead(9.0)],
        opens: &[LevelId::Avalanche],
        theme: Theme::Glade,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Avalanche,
        key: "avalanche",
        title: t("Лавина", "Avalanche"),
        hour: t("розовый снег", "pink snow"),
        intro: t("Кулуар, обрывы и гул за спиной", "A couloir, drops, a rumble behind"),
        finish: t("Снова тихо", "Quiet again"),
        tod: (0.44, 0.62),
        goals: &[Goal::Lights(9), Goal::Air(9.0), Goal::Lead(30.0)],
        // The sawmill opens together with the pass: whoever finished the avalanche before the pass appeared
        // has lost nothing.
        opens: &[LevelId::Pass, LevelId::Sawmill],
        theme: Theme::Dusk,
        gully: true,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Pass,
        key: "pass",
        title: t("Перевал", "The Pass"),
        hour: t("метель и фонари", "snowstorm and lanterns"),
        intro: t("От фонаря к фонарю, к чистому небу", "Lantern to lantern, to a clear sky"),
        finish: t("Метель позади", "The storm is behind"),
        // The hour stands still: the sky the storm hid at the start is the same when it clears at the end.
        tod: (0.62, 0.62),
        goals: &[Goal::Lights(12), Goal::Air(8.0), Goal::Clean],
        theme: Theme::Dusk,
        // It flares up in the first turns, eases off at the hut, then comes the last squall, and everything
        // falls quiet.
        storm: &[(0.0, 0.35), (0.09, 0.90), (0.22, 1.0), (0.42, 1.0), (0.49, 0.60), (0.53, 0.60), (0.61, 1.0), (0.69, 0.90), (0.83, 0.0)],
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Sawmill,
        key: "sawmill",
        title: t("Старая лесопилка", "The Old Sawmill"),
        hour: t("сумерки", "dusk"),
        intro: t("Перила, брёвна, коньки крыш", "Rails, logs and rooftops"),
        finish: t("Уже видно огни", "Lights in sight"),
        tod: (0.62, 0.80),
        goals: &[Goal::Lights(10), Goal::Grind(120.0), Goal::Clean],
        opens: &[LevelId::Village],
        theme: Theme::Mill,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Village,
        key: "village",
        title: t("Огни деревни", "Village Lights"),
        hour: t("вечер в огнях", "an evening of lights"),
        intro: t("Вельвет, гирлянды и праздник", "Corduroy, fairy lights, a party"),
        finish: t("Вот и деревня", "Home in the village"),
        tod: (0.80, 1.0),
        goals: &[Goal::Lights(10), Goal::Grind(90.0), Goal::Time(150.0)],
        opens: &[LevelId::Torchlight, LevelId::Long],
        theme: Theme::Lanterns,
        fireworks: true,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Torchlight,
        key: "torchlight",
        title: t("Спуск с факелами", "Torchlight"),
        hour: t("ночь, огни цепочкой", "night, a line of lights"),
        intro: t("Ехать вместе. Спешить некуда", "Ride along. There is no hurry"),
        finish: t("Все у костра", "Everyone by the fire"),
        // Deep night: the light comes from the moon and the torches.
        tod: (1.5, 1.5),
        rolling: false,
        theme: Theme::Lanterns,
        mates: 10,
        ..PLAIN
    },
    // Outside the story: people come here just to ride, so the park is open at once and holds nobody up.
    LevelInfo {
        id: LevelId::Park,
        key: "park",
        title: t("Вечерний парк", "The Evening Park"),
        hour: t("тёплые лампы", "warm lamps"),
        intro: t("Прыжки, перила и спокойная линия", "Jumps, rails and an easy line"),
        finish: t("Ещё разок?", "One more?"),
        tod: (0.86, 1.0),
        goals: &[Goal::Lights(12), Goal::Grind(120.0), Goal::Air(12.0)],
        story: false,
        rolling: false,
        theme: Theme::Lanterns,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Free,
        key: "free",
        title: t("Свободный спуск", "Free Ride"),
        hour: t("от заката до вечера", "from sunset to evening"),
        intro: t("Вся гора одним спуском", "The whole mountain in one run"),
        finish: t("Вот и деревня", "Home in the village"),
        story: false,
        course: false,
        lessons: true,
        rolling: false,
        ..PLAIN
    },
    LevelInfo {
        id: LevelId::Long,
        key: "long-descent",
        title: t("Долгий спуск", "The Long Way Down"),
        hour: t("от солнца до фонарей", "from sunlight to lanterns"),
        intro: t("От вершины до деревни, без остановок", "Summit to village, without a stop"),
        finish: t("Вся гора позади", "The whole mountain behind"),
        story: false,
        rolling: false,
        parts: &[LevelId::Summit, LevelId::BearForest, LevelId::Avalanche, LevelId::Sawmill, LevelId::Village],
        ..PLAIN
    },
];

const fn chapters() -> usize {
    let (mut n, mut i) = (0, 0);
    while i < LEVELS.len() {
        n += LEVELS[i].story as usize;
        i += 1;
    }
    n
}
/// The story levels in order. Derived from the table.
pub const STORY: [LevelId; chapters()] = {
    let mut out = [LevelId::Free; chapters()];
    let (mut n, mut i) = (0, 0);
    while i < LEVELS.len() {
        if LEVELS[i].story {
            out[n] = LEVELS[i].id;
            n += 1;
        }
        i += 1;
    }
    out
};

impl LevelId {
    /// The number of the row in `LEVELS`.
    pub fn row(self) -> usize {
        LEVELS.iter().position(|l| l.id == self).unwrap_or(0)
    }
    pub fn info(self) -> &'static LevelInfo {
        &LEVELS[self.row()]
    }
    pub fn from_key(key: &str) -> Option<Self> {
        LEVELS.iter().find(|l| l.key == key).map(|l| l.id)
    }
    pub fn title(self) -> Text {
        self.info().title
    }
    pub fn tod(self) -> (f32, f32) {
        self.info().tod
    }
    /// A long way down made of several sections.
    pub fn is_trip(self) -> bool {
        !self.info().parts.is_empty()
    }
    /// Which level opens this one.
    pub fn opener(self) -> Option<Self> {
        LEVELS.iter().find(|l| l.opens.contains(&self)).map(|l| l.id)
    }
    /// The next level of the story.
    pub fn next(self) -> Option<Self> {
        let i = STORY.iter().position(|l| *l == self)?;
        STORY.get(i + 1).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_whole() {
        for (i, l) in LEVELS.iter().enumerate() {
            assert_eq!(l.id.row(), i, "{:?} appears twice", l.id);
            assert_eq!(LevelId::from_key(l.key), Some(l.id));
            assert!(!l.key.is_empty() && l.key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "{}", l.key);
            assert!(l.storm.windows(2).all(|w| w[0].0 < w[1].0) && l.storm.iter().all(|k| (0.0..=1.0).contains(&k.0) && (0.0..=1.0).contains(&k.1)));
            assert!(l.goals.len() <= 8 && l.tod.0 <= l.tod.1);
            assert!([l.title, l.hour, l.intro, l.finish].iter().all(|t| !t.ru.is_empty() && !t.en.is_empty()));
        }
        assert!(LEVELS.iter().any(|l| l.opens.is_empty()));
        assert!(STORY[0].opener().is_none(), "the story has a beginning");
        assert_eq!((STORY[0].next(), STORY[STORY.len() - 1].next()), (Some(STORY[1]), None));
        assert_eq!(LevelId::Free.next(), None);
        for l in LEVELS.iter().filter(|l| l.id.is_trip()) {
            // The sun sets evenly: each section starts at the hour the previous one ended on.
            assert!(!l.story && l.parts.windows(2).all(|p| p[0].tod().1 == p[1].tod().0));
            assert!(l.parts.iter().all(|p| p.info().course && !p.is_trip()));
            assert_eq!((l.parts[0].tod().0, l.parts[l.parts.len() - 1].tod().1), l.tod);
        }
    }
}
