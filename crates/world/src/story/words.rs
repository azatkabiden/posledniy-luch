//! What a level says: (metres from the start, phrase). Words affect neither terrain nor light, so
//! this file is not part of the generator's fingerprint: texts can be edited without rebuilding the
//! mountain.
use core3d::{
    lang::{Text, t},
    level::{LevelId, Phrase},
};

pub fn hints(id: LevelId) -> &'static [(f32, Phrase)] {
    HINTS.iter().find(|h| h.0 == id).map_or(&[], |h| h.1)
}
/// A tip: given once, and only to someone who is here for the first time.
const fn tip(text: Text) -> Phrase {
    Phrase { text, short: None }
}
/// A danger: a full phrase and a single word.
const fn danger(text: Text, short: Text) -> Phrase {
    Phrase { text, short: Some(short) }
}
// One line of up to 34 characters. What can be seen anyway is not written here: the village's
// lights speak for it.
#[rustfmt::skip]
const HINTS: &[(LevelId, &[(f32, Phrase)])] = &[
    (LevelId::Summit, &[
        (1130.0, tip(t("Карниз. Внизу мягко", "A ledge. Soft below"))),
    ]),
    (LevelId::BearForest, &[
        (330.0, danger(t("Медведь! Не тормози", "A bear! Don’t slow down"), t("Медведь!", "A bear!"))),
        (365.0, danger(t("Сосны падают! Ищи просвет", "Falling pines! Find the gap"), t("Сосны падают!", "Falling pines!"))),
        (800.0, tip(t("На бревно можно с сугроба", "The drift leads onto the log"))),
    ]),
    (LevelId::Avalanche, &[
        (250.0, danger(t("Лавина! Только вниз", "Avalanche! Straight down"), t("Лавина!", "Avalanche!"))),
        (375.0, danger(t("Трещина! Прыгай с края", "Crevasse! Jump at the edge"), t("Трещина!", "Crevasse!"))),
        (520.0, tip(t("Левее круче и быстрее", "Left is steeper and faster"))),
    ]),
    (LevelId::Sawmill, &[
        (45.0, tip(t("На перила можно с сугроба", "The drift leads onto the rail"))),
        (260.0, tip(t("С перил на перила: прыжок в конце", "Rail to rail: jump at the end"))),
        (735.0, tip(t("Сугроб слева ведёт на крышу", "The left drift leads to the roof"))),
        (1280.0, tip(t("Слева мост, справа спокойнее", "Bridge on the left, calm right"))),
        (1410.0, danger(t("Брёвна! Держись правее", "Logs! Keep to the right"), t("Брёвна!", "Logs!"))),
    ]),
];
