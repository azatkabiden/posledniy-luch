//! Названия мест. В кеше мира лежит только номер, поэтому слова можно менять, не пересобирая гору:
//! этот файл не входит в отпечаток генератора. Номера не переставлять, новые места дописывать в конец.
use core3d::lang::{GAME, Text, t};

pub const NAMES: [Text; 32] = [
    GAME,
    t("Закатный карниз", "Sunset Cornice"),
    t("Тёплая чаша", "The Warm Bowl"),
    t("Опушка", "Forest Edge"),
    t("Тихая просека", "The Quiet Glade"),
    t("Ледяной жёлоб", "The Ice Chute"),
    t("Горбатый мостик", "Humpback Bridge"),
    t("Фонарная улица", "Lantern Street"),
    t("Часовня на пригорке", "Chapel on the Hill"),
    t("Площадь у костра", "Bonfire Square"),
    // Дальше места истории.
    t("Остриё", "The Needle"),
    t("Широкая спина", "The Broad Back"),
    t("Снежный карниз", "Snow Cornice"),
    t("Большой прыжок", "The Big Jump"),
    t("Верхняя опушка", "Upper Forest Edge"),
    t("Берлога", "The Den"),
    t("Левая петля", "The Left Loop"),
    t("Правая петля", "The Right Loop"),
    t("Скальные ворота", "The Rock Gate"),
    t("Чёрный зуб", "The Black Tooth"),
    t("Синяя трещина", "The Blue Crevasse"),
    t("Гребень-убежище", "Shelter Ridge"),
    t("Верхний двор", "The Upper Yard"),
    t("Цеха", "The Mill Halls"),
    t("Верёвочный мост", "The Rope Bridge"),
    t("Раскат", "The Log Run"),
    t("Перила вдоль улицы", "The Street Rails"),
    t("Синие стены", "The Blue Walls"),
    t("Синий жёлоб", "The Blue Chute"),
    t("Трещины", "The Crevasses"),
    t("Ледяной грот", "The Ice Grotto"),
    t("Большое озеро", "The Great Lake"),
];
