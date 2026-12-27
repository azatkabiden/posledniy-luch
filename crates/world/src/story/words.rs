//! Что говорит уровень: (метры от старта, фраза). На рельеф и свет слова не влияют, поэтому этот файл
//! не входит в отпечаток генератора: тексты правят, не пересобирая гору.
use core3d::{
    lang::{Text, t},
    level::{LevelId, Phrase},
};

pub fn hints(id: LevelId) -> &'static [(f32, Phrase)] {
    HINTS.iter().find(|h| h.0 == id).map_or(&[], |h| h.1)
}
/// Совет: его дают один раз и только тому, кто здесь впервые.
const fn tip(text: Text) -> Phrase {
    Phrase { text, short: None }
}
/// Опасность: полная фраза и одно слово.
const fn danger(text: Text, short: Text) -> Phrase {
    Phrase { text, short: Some(short) }
}
// Одна строка до 34 знаков. Что видно и так, здесь не пишут: деревне хватает её огней.
#[rustfmt::skip]
const HINTS: &[(LevelId, &[(f32, Phrase)])] = &[
    (LevelId::Summit, &[
        (1130.0, tip(t("Карниз. Внизу мягко", "A ledge. Soft below"))),
    ]),
    (LevelId::BearForest, &[
        (330.0, danger(t("Медведь! Не тормози", "A bear! Do not slow down"), t("Медведь!", "A bear!"))),
        (365.0, danger(t("Сосны падают! Ищи просвет", "Falling pines! Find the gap"), t("Сосны падают!", "Falling pines!"))),
        (800.0, tip(t("На бревно можно с сугроба", "The drift leads onto the log"))),
    ]),
    (LevelId::Avalanche, &[
        (250.0, danger(t("Лавина! Только вниз", "Avalanche! Straight down"), t("Лавина!", "Avalanche!"))),
        (375.0, danger(t("Трещина: прыгай с края", "Crevasse: jump at the edge"), t("Трещина!", "Crevasse!"))),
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
