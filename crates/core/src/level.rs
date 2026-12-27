//! Уровни истории: что лежит на трассе и что на ней происходит.
//! `world` строит `Level`, `quest` ведёт события, `sim` скользит по перилам, `models`/`gfx` рисуют.
pub use crate::levels::*;
use crate::{
    lang::Text,
    scene::{Lamp, TreeInstance, World},
};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Character {
    #[default]
    Snowboarder,
    Skier,
}
impl Character {
    pub const ALL: [Self; 2] = [Self::Snowboarder, Self::Skier];
    /// Имя в сохранениях.
    pub fn key(self) -> &'static str {
        match self {
            Self::Snowboarder => "snowboarder",
            Self::Skier => "skier",
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }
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
    Hint(Phrase),
}
/// Что говорит уровень: совет или предупреждение.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub text: Text,
    /// Есть только у опасности: одно слово для тех, кто уже знает этот уровень.
    pub short: Option<Text>,
}
impl From<Text> for Phrase {
    fn from(text: Text) -> Self {
        Self { text, short: None }
    }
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
    /// Ледяная башня на леднике, 5.4 м.
    Serac,
    /// Звено ледяного грота, 12 м вдоль Z, внутри едут.
    IceArch,
    /// Рыбацкая лунка на озере: ящик, удочка и фонарь.
    IceHole,
}
pub const STAGE_PROPS: [StageProp; 17] = [
    StageProp::Gate, StageProp::Flag, StageProp::KickerLip, StageProp::Groomer, StageProp::Sleigh, StageProp::SawmillHall, StageProp::SawmillShed,
    StageProp::LogStack, StageProp::RollingLog, StageProp::IceBlock, StageProp::Beacon, StageProp::Den, StageProp::Snowgun, StageProp::RopeBridge,
    StageProp::Serac, StageProp::IceArch, StageProp::IceHole,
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
    /// Прокрутить полных оборотов, штук.
    Spins(u8),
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
