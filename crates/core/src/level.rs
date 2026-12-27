//! Story levels: what lies on the course and what happens on it. `world` builds a `Level`, `quest` runs the
//! events, `sim` slides along the rails, `models`/`gfx` draw.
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
    /// The name in saves.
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
    /// A steel pipe on posts, radius 4 cm.
    Steel,
    /// A wide box, `width` across.
    Box,
    /// A fallen or placed log.
    Log,
    /// A roof ridge or a bridge railing: it has no model of its own, the slide is along someone else's.
    Edge,
}
#[derive(Clone, Debug)]
pub struct Rail {
    pub kind: RailKind,
    /// The upper line of the slide from top to bottom, step ≤ 1.5 m.
    pub points: Vec<Vec3>,
    pub width: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    pub pos: Vec3,
    pub yaw: f32,
    /// Share of the level's route.
    pub progress: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum EventKind {
    /// The bear bursts out of `from` and gives chase; `gap` is the initial distance, m.
    BearStart { from: Vec3, gap: f32 },
    BearStop,
    /// The pine `loose_trees[tree]` falls in the direction `dir` (x, z).
    TreeFall { tree: u16, dir: Vec2 },
    /// The avalanche breaks loose above and follows the route.
    AvalancheStart { gap: f32 },
    AvalancheStop,
    /// A stack of logs at `from` rolls down along `dir`.
    LogRoll { from: Vec3, dir: Vec2, count: u8 },
    /// A snowcat or a sleigh goes across or along the course from `from` to `to` at `speed`.
    Crossing { prop: StageProp, from: Vec3, to: Vec3, speed: f32 },
    Fireworks { at: Vec3 },
    /// A short phrase on the screen (once per level).
    Hint(Phrase),
}
/// What the level says: advice or a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub text: Text,
    /// Only a danger has it: one word for those who already know this level.
    pub short: Option<Text>,
}
impl From<Text> for Phrase {
    fn from(text: Text) -> Self {
        Self { text, short: None }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// Fires when the rider's progress reaches this value.
    pub at: f32,
    pub kind: EventKind,
}

/// Level props that Free Ride does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum StageProp {
    /// The wooden gate at the start or finish of a level, 9 m span, 5 m high, with lanterns.
    Gate,
    /// One flag of a pair marking the course.
    Flag,
    /// A snow jump with a wooden lip: the shape is already in the height grid, the model is only the 4×0.4 m
    /// lip.
    KickerLip,
    Groomer,
    Sleigh,
    SawmillHall,
    SawmillShed,
    LogStack,
    /// A single log of 5 m, radius 0.28 m, along X.
    RollingLog,
    IceBlock,
    /// A checkpoint fire.
    Beacon,
    Den,
    Snowgun,
    RopeBridge,
    /// An ice tower on the glacier, 5.4 m.
    Serac,
    /// A section of the ice grotto, 12 m along Z, ridden through.
    IceArch,
    /// A fishing hole on the lake: a box, a rod and a lantern.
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

/// An optional goal. The level can be finished without them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Collect at least `n` lights.
    Lights(u8),
    /// Never fall.
    Clean,
    /// Slide along rails, m.
    Grind(f32),
    /// Do flips or barrel rolls, how many.
    Flips(u8),
    /// Do full spins, how many.
    Spins(u8),
    /// Spend in the air, s.
    Air(f32),
    /// Faster than this time, s.
    Time(f32),
    /// Never let the chase closer than this distance, m.
    Lead(f32),
}

#[derive(Clone, Debug, Default)]
pub struct LevelData {
    pub id: LevelId,
    pub rails: Vec<Rail>,
    pub checkpoints: Vec<Checkpoint>,
    /// In ascending order of `at`.
    pub events: Vec<Event>,
    /// Trees that may fall. They are not in `World::trees`.
    pub loose_trees: Vec<TreeInstance>,
    pub stage: Vec<StageInstance>,
    /// Lights to collect, no more than 64.
    pub lights: Vec<Vec3>,
    pub goals: Vec<Goal>,
    /// Lamps of the level props (gates, beacons): the generator already adds them to `World::lamps`, here
    /// they are for reference.
    pub stage_lamps: Vec<Lamp>,
}
pub struct Level {
    pub world: World,
    pub data: LevelData,
}
