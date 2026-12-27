//! Уровни истории: что лежит на трассе и что на ней происходит.
//! `world` строит `Level`, `quest` ведёт события, `sim` скользит по перилам, `models`/`gfx` рисуют.
use crate::{
    lang::{Text, t},
    scene::{Lamp, TreeInstance, World},
};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[repr(u8)]
pub enum LevelId {
    /// Свободный спуск: первоначальная гора целиком, без событий.
    #[default]
    Free,
    Summit,
    BearForest,
    Avalanche,
    Sawmill,
    Village,
}
pub const STORY: [LevelId; 5] = [LevelId::Summit, LevelId::BearForest, LevelId::Avalanche, LevelId::Sawmill, LevelId::Village];

impl LevelId {
    pub fn title(self) -> Text {
        match self {
            Self::Free => t("Свободный спуск", "Free ride"),
            Self::Summit => t("Вершина", "The Summit"),
            Self::BearForest => t("Медвежий лес", "Bear Woods"),
            Self::Avalanche => t("Лавина", "Avalanche"),
            Self::Sawmill => t("Старая лесопилка", "The Old Sawmill"),
            Self::Village => t("Огни деревни", "Village Lights"),
        }
    }
    /// Время суток в начале и в конце. Уровни продолжают друг друга.
    pub fn tod(self) -> (f32, f32) {
        match self {
            Self::Free => (0.0, 1.0),
            Self::Summit => (0.0, 0.20),
            Self::BearForest => (0.20, 0.44),
            Self::Avalanche => (0.44, 0.62),
            Self::Sawmill => (0.62, 0.80),
            Self::Village => (0.80, 1.0),
        }
    }
    pub fn next(self) -> Option<Self> {
        let i = STORY.iter().position(|l| *l == self)?;
        STORY.get(i + 1).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Character {
    #[default]
    Snowboarder,
    Skier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RailKind {
    /// Стальная труба на стойках, радиус 4 см.
    Steel,
    /// Широкий бокс, ширина `width`.
    Box,
    /// Поваленный или уложенный ствол.
    Log,
    /// Конёк крыши или перила моста: своей модели нет, скользим по чужой.
    Edge,
}
#[derive(Clone, Debug)]
pub struct Rail {
    pub kind: RailKind,
    /// Верхняя линия скольжения сверху вниз, шаг ≤ 1.5 м.
    pub points: Vec<Vec3>,
    pub width: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    pub pos: Vec3,
    pub yaw: f32,
    /// Доля маршрута уровня.
    pub progress: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum EventKind {
    /// Медведь выскакивает из `from` и гонится; `gap` начальная дистанция, м.
    BearStart { from: Vec3, gap: f32 },
    BearStop,
    /// Сосна `loose_trees[tree]` падает в направлении `dir` (x, z).
    TreeFall { tree: u16, dir: Vec2 },
    /// Лавина срывается сверху и идёт по маршруту.
    AvalancheStart { gap: f32 },
    AvalancheStop,
    /// Штабель брёвен у `from` раскатывается вниз по `dir`.
    LogRoll { from: Vec3, dir: Vec2, count: u8 },
    /// Ратрак или сани едут поперёк или вдоль трассы от `from` к `to` со скоростью `speed`.
    Crossing { prop: StageProp, from: Vec3, to: Vec3, speed: f32 },
    Fireworks { at: Vec3 },
    /// Короткая фраза на экране (один раз за уровень).
    Hint(Text),
}
#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// Срабатывает, когда прогресс райдера достигает значения.
    pub at: f32,
    pub kind: EventKind,
}

/// Предметы уровней, которых нет в свободном спуске.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum StageProp {
    /// Деревянные ворота старта/финиша уровня, пролёт 9 м, высота 5 м, с фонарями.
    Gate,
    /// Парный флажок трассы.
    Flag,
    /// Снежный трамплин с деревянным бортом: рельеф уже в сетке высот, модель это только борт 4×0.4 м.
    KickerLip,
    Groomer,
    Sleigh,
    SawmillHall,
    SawmillShed,
    LogStack,
    /// Одиночное бревно 5 м, радиус 0.28 м, вдоль X.
    RollingLog,
    IceBlock,
    /// Верстовой костёр контрольной точки.
    Beacon,
    Den,
    Snowgun,
    RopeBridge,
}
pub const STAGE_PROPS: [StageProp; 14] = [
    StageProp::Gate, StageProp::Flag, StageProp::KickerLip, StageProp::Groomer, StageProp::Sleigh, StageProp::SawmillHall, StageProp::SawmillShed,
    StageProp::LogStack, StageProp::RollingLog, StageProp::IceBlock, StageProp::Beacon, StageProp::Den, StageProp::Snowgun, StageProp::RopeBridge,
];
#[derive(Clone, Copy, Debug)]
pub struct StageInstance {
    pub kind: StageProp,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub lamp_dir: Vec3,
    pub lamp: f32,
}

/// Необязательная цель. Уровень проходится и без них.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Собрать не меньше `n` огоньков.
    Lights(u8),
    /// Ни разу не упасть.
    Clean,
    /// Проскользить по перилам, м.
    Grind(f32),
    /// Сделать сальто или бочку, штук.
    Flips(u8),
    /// Провести в воздухе, с.
    Air(f32),
    /// Быстрее этого времени, с.
    Time(f32),
    /// Ни разу не подпустить погоню ближе этой дистанции, м.
    Lead(f32),
}

#[derive(Clone, Debug, Default)]
pub struct LevelData {
    pub id: LevelId,
    pub rails: Vec<Rail>,
    pub checkpoints: Vec<Checkpoint>,
    /// По возрастанию `at`.
    pub events: Vec<Event>,
    /// Деревья, которые могут упасть. В `World::trees` их нет.
    pub loose_trees: Vec<TreeInstance>,
    pub stage: Vec<StageInstance>,
    /// Огоньки для сбора, не больше 64.
    pub lights: Vec<Vec3>,
    pub goals: Vec<Goal>,
    /// Лампы предметов уровня (ворота, маяки): добавляются к `World::lamps` уже в генераторе, здесь для справки.
    pub stage_lamps: Vec<Lamp>,
}
pub struct Level {
    pub world: World,
    pub data: LevelData,
}
