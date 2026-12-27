//! The names of places on the mountain and what the journal says about them.
//!
//! The world cache holds only the number of a place, so the words can be changed without rebuilding the
//! mountain. Do not reorder the numbers; add new places at the end. The `key` is in the saves and does not
//! change after a release.
use crate::{
    lang::{GAME, Text, t},
    level::LevelId::{self, *},
};

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub key: &'static str,
    pub name: Text,
    pub level: LevelId,
    pub about: Text,
}
const fn p(key: &'static str, name: Text, level: LevelId, about: Text) -> Place {
    Place { key, name, level, about }
}

pub const PLACES: [Place; 43] = [
    p("place-top", GAME, Free, t("Самый верх. Вся гора внизу", "The very top. The whole mountain below")),
    p("place-sunset-cornice", t("Закатный карниз", "Sunset Cornice"), Free, t("Снег держит последнее солнце", "The snow holds the last of the sun")),
    p("place-warm-bowl", t("Тёплая чаша", "The Warm Bowl"), Free, t("Круглая, тихая, вся в золоте", "Round, quiet and full of gold")),
    p("place-forest-edge", t("Опушка", "Forest Edge"), Free, t("Первые сосны после открытого склона", "The first pines after the open slope")),
    p("place-quiet-glade", t("Тихая просека", "The Quiet Glade"), Free, t("Слышно только снег под ногами", "Only the snow underfoot to hear")),
    p("place-ice-chute", t("Ледяной жёлоб", "The Ice Chute"), Free, t("Узко, и ручей подо льдом", "Narrow, with a stream under the ice")),
    p("place-humpback-bridge", t("Горбатый мостик", "Humpback Bridge"), Free, t("Через ручей одним прыжком", "Over the stream in one hop")),
    p("place-lantern-street", t("Фонарная улица", "Lantern Street"), Village, t("Фонари зажигаются один за другим", "The lamps come on one by one")),
    p("place-chapel", t("Часовня на пригорке", "Chapel on the Hill"), Village, t("Свет в окне горит весь вечер", "A light in the window all evening")),
    p("place-bonfire-square", t("Площадь у костра", "Bonfire Square"), Village, t("Здесь кончается спуск и ждёт огонь", "The run ends here, by the fire")),
    // The places of the story follow.
    p("place-needle", t("Остриё", "The Needle"), Summit, t("Выше уже только небо", "Nothing higher but the sky")),
    p("place-broad-back", t("Широкая спина", "The Broad Back"), Summit, t("Места хватит на любую дугу", "Room for any turn you like")),
    p("place-snow-cornice", t("Снежный карниз", "Snow Cornice"), Summit, t("Край, за которым мягко", "An edge with a soft landing")),
    p("place-big-jump", t("Большой прыжок", "The Big Jump"), Summit, t("Разгон, край и тишина", "A run-up, an edge and silence")),
    p("place-upper-edge", t("Верхняя опушка", "Upper Forest Edge"), BearForest, t("Здесь гора становится лесом", "Here the mountain turns to forest")),
    p("place-den", t("Берлога", "The Den"), BearForest, t("Хозяин спит чутко", "Its owner is a light sleeper")),
    p("place-left-loop", t("Левая петля", "The Left Loop"), BearForest, t("Тропа в обход, между сосен", "A side trail through the pines")),
    p("place-right-loop", t("Правая петля", "The Right Loop"), BearForest, t("Тропа для тех, кто не спешит", "A trail for those in no hurry")),
    p("place-rock-gate", t("Скальные ворота", "The Rock Gate"), Avalanche, t("Две скалы, а дальше только вниз", "Two rocks, then only down")),
    p("place-black-tooth", t("Чёрный зуб", "The Black Tooth"), Avalanche, t("Скала, на которой снег не держится", "A rock that no snow clings to")),
    p("place-blue-crevasse", t("Синяя трещина", "The Blue Crevasse"), Avalanche, t("Глубоко и сине. Лучше перелететь", "Deep and blue. Better to fly over")),
    p("place-shelter-ridge", t("Гребень-убежище", "Shelter Ridge"), Avalanche, t("Сюда лавина не достаёт", "The avalanche does not reach here")),
    p("place-upper-yard", t("Верхний двор", "The Upper Yard"), Sawmill, t("Штабеля и первые фонари", "Log stacks and the first lamps")),
    p("place-mill-halls", t("Цеха", "The Mill Halls"), Sawmill, t("Пилы давно молчат, ворота открыты", "The saws are silent, the gates open")),
    p("place-rope-bridge", t("Верёвочный мост", "The Rope Bridge"), Sawmill, t("Качается, но держит", "It sways, but it holds")),
    p("place-log-run", t("Раскат", "The Log Run"), Sawmill, t("Брёвнам здесь не лежится", "The logs here cannot lie still")),
    p("place-street-rails", t("Перила вдоль улицы", "The Street Rails"), Village, t("Вниз, не касаясь ступеней", "Down without touching a step")),
    p("place-blue-walls", t("Синие стены", "The Blue Walls"), Glacier, t("Лёд старше всех сосен внизу", "Ice older than any pine below")),
    p("place-blue-chute", t("Синий жёлоб", "The Blue Chute"), Glacier, t("Гладко, как стекло. Дуги пошире", "Smooth as glass. Turn wide")),
    p("place-crevasses", t("Трещины", "The Crevasses"), Glacier, t("Через каждую есть снежный мост", "Each has a bridge of snow")),
    p("place-ice-grotto", t("Ледяной грот", "The Ice Grotto"), Glacier, t("Солнце светит прямо сквозь стены", "The sun shines through its walls")),
    p("place-great-lake", t("Большое озеро", "The Great Lake"), Glacier, t("Лёд гудит, но держит", "The ice hums, but it holds")),
    p("place-saddle", t("Седловина", "The Saddle"), Pass, t("Две долины, и ветер между ними", "Two valleys and the wind between")),
    p("place-lantern-chain", t("Цепочка фонарей", "The Lantern Chain"), Pass, t("Кто-то зажигает их каждый вечер", "Someone lights them every evening")),
    p("place-pass-hut", t("Хижина на перевале", "The Pass Hut"), Pass, t("Дверь не заперта, печь ещё тёплая", "The door is open, the stove still warm")),
    p("place-clearing", t("Просвет", "The Clearing"), Pass, t("Здесь метель остаётся позади", "Here the storm stays behind")),
    p("place-three-lines", t("Три линии", "Three Lines"), Park, t("Прыжки, перила и просто дорога", "Jumps, rails and a plain easy road")),
    p("place-park-glade", t("Поляна под гирляндами", "The Garland Glade"), Park, t("Все линии сходятся здесь", "Every line meets here")),
    p("place-last-jump", t("Последний прыжок", "The Last Jump"), Park, t("Самый большой в парке. Огни внизу", "The biggest in the park, lights below")),
    p("place-park-fire", t("Костёр в парке", "The Park Fire"), Park, t("Лавка, огонь и снег на варежках", "A bench, a fire and snowy mittens")),
    p("place-torch-glade", t("Поляна сбора", "The Gathering Glade"), Torchlight, t("Здесь зажигают факелы", "This is where the torches are lit")),
    p("place-white-meadow", t("Белая поляна", "The White Meadow"), Torchlight, t("Отсюда видно всю цепочку огней", "The whole line of lights in view")),
    p("place-last-bonfire", t("Общий костёр", "The Shared Fire"), Torchlight, t("Последнего ждут дольше всех", "They wait longest for the last one")),
];
