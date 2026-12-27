//! Что говорит уровень: (метры от старта, фраза). На рельеф и свет слова не влияют, поэтому этот файл
//! не входит в отпечаток генератора: тексты правят, не пересобирая гору.
use core3d::{
    lang::{Text, t},
    level::LevelId,
};

pub fn hints(id: LevelId) -> &'static [(f32, Text)] {
    HINTS.iter().find(|h| h.0 == id).map_or(&[], |h| h.1)
}
#[rustfmt::skip]
const HINTS: &[(LevelId, &[(f32, Text)])] = &[
    (LevelId::Summit, &[
        (25.0, t("Наклоняйся влево и вправо, доска сама пойдёт в дугу", "Lean left and right, and the board will carve on its own")),
        (235.0, t("Зажми прыжок перед кромкой и отпусти на самом краю", "Hold jump before the lip and let go right at the edge")),
        (560.0, t("В воздухе держи грэб: чем дольше, тем красивее", "Hold a grab in the air. The longer, the prettier")),
        (1130.0, t("Впереди карниз. Держись прямо, внизу мягко", "A cornice ahead. Go straight, the landing is soft")),
        (1530.0, t("Главный трамплин. Отпусти прыжок и сразу жми назад: это сальто", "The big jump. Let go, then pull back at once for a flip")),
    ]),
    (LevelId::BearForest, &[
        (40.0, t("Просека узкая. Чем раньше начнёшь дугу, тем легче", "The trail is narrow. Start your turns early")),
        (330.0, t("Медведь! Не тормози, он не любит быстрых", "A bear! Keep moving, he can’t stand fast ones")),
        (365.0, t("Сосны падают. Уходи туда, где просвет", "Pines are falling. Head for the gap")),
        (800.0, t("По бревну можно проскользить: заезжай с сугроба", "You can slide that log. Hop on from the drift")),
        (1760.0, t("Отстал. Можно выдохнуть", "He gave up. You can breathe now")),
    ]),
    (LevelId::Avalanche, &[
        (60.0, t("Тихо. Слишком тихо", "Quiet. Too quiet")),
        (250.0, t("Лавина! Вниз, и не оглядывайся", "Avalanche! Down, and don’t look back")),
        (375.0, t("Трещина впереди: прыгай с края", "A crevasse ahead. Jump from the edge")),
        (520.0, t("Левее скалы круче и быстрее", "Left of the rock is steeper and faster")),
        (1830.0, t("Гребень. Здесь она не достанет", "The ridge. It can’t reach you here")),
    ]),
    (LevelId::Sawmill, &[
        (45.0, t("Лесопилка. Заезжай на перила с сугроба и держи баланс", "The sawmill. Hop on a rail from the drift and keep your balance")),
        (260.0, t("С перил на перила: прыгай у самого конца", "Rail to rail: jump at the very end")),
        (735.0, t("Сугроб слева ведёт прямо на конёк крыши", "The drift on the left leads right onto the roof")),
        (822.0, t("Ворота цеха открыты, внутри бокс", "The mill doors are open, there’s a box inside")),
        (1280.0, t("Слева верёвочный мост. Справа спокойнее", "A rope bridge on the left. The right side is calmer")),
        (1410.0, t("Брёвна! Держись правее", "Logs! Keep right")),
    ]),
    (LevelId::Village, &[
        (30.0, t("Огни деревни. Последний спуск на сегодня", "Village lights. The last run of the day")),
        (285.0, t("Перила вдоль улицы ждут", "The rails down the street are waiting")),
    ]),
];
