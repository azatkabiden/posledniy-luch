//! Description of the world: `world` builds it; `sim`, `gfx`, `fx` and `audio` read it.
use crate::{grid::Grid, lang::Text};
use glam::{Vec2, Vec3};

/// Height of the lantern glass above the snow and other sizes shared by the models and the placement.
pub const LAMP_GLASS_HEIGHT: f32 = 2.75;
/// Offset of the post from the lantern glass along the local +X axis of the model.
pub const LAMP_POLE_OFFSET: f32 = 0.42;
/// Where a garland is attached, relative to the centre of the glass (local).
pub const GARLAND_ANCHOR: Vec3 = Vec3::new(LAMP_POLE_OFFSET, 0.40, 0.0);

#[derive(Clone, Copy, Debug)]
pub struct TreeInstance {
    /// Base of the trunk on the surface.
    pub pos: Vec3,
    pub yaw: f32,
    /// Height of the tree in metres (the model is normalised to height 1).
    pub height: f32,
    /// Which of the `TREE_VARIANTS`.
    pub variant: u8,
    /// 0..1, multiplier of the snow load (0 bare needles, 1 buried).
    pub snow: f32,
    /// Baked lamp light: direction to the source and illuminance (linear, before multiplying by lamp_on).
    pub lamp_dir: Vec3,
    pub lamp: f32,
}
pub const TREE_VARIANTS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PropKind {
    CabinSmall, CabinLarge, Chapel,
    LampPost, LiftPylon, LiftChair, LiftStation,
    RockA, RockB, RockC, FallenLog, Stump,
    FencePost, TrailSign, Bench, WoodPile, FirePit, SkiRack, Snowman, Barrel, Bridge,
}
#[derive(Clone, Copy, Debug)]
pub struct PropInstance {
    pub kind: PropKind,
    /// The origin of the model is on the snow; for a LampPost it is the centre of the glass projected onto
    /// the snow.
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub lamp_dir: Vec3,
    pub lamp: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub pos: Vec3,
    /// Linear colour, the largest component = 1.
    pub color: Vec3,
    /// Illuminance at a distance of 1 m.
    pub intensity: f32,
    /// The tod at which the lamp comes on (they light up one by one).
    pub on_at: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Garland {
    pub a: Vec3,
    pub b: Vec3,
    pub sag: f32,
    pub bulbs: u16,
}
#[derive(Clone, Copy, Debug)]
pub struct Cable {
    pub a: Vec3,
    pub b: Vec3,
    pub sag: f32,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Collider {
    /// A vertical cylinder from `base` up.
    Cylinder { base: Vec3, radius: f32, height: f32 },
    /// A box rotated around Y.
    Box { center: Vec3, half: Vec3, yaw: f32 },
    Sphere { center: Vec3, radius: f32 },
}

/// Properties of the snow at a point. Stored as a grid with the step of `near`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Surface {
    /// 0 untouched snow .. 255 groomed corduroy.
    pub groomed: u8,
    /// Depth of loose snow, 255 = 1 m.
    pub powder: u8,
    /// Bare rock.
    pub rock: u8,
    /// Visibility of the sky (AO), 255 = open.
    pub sky: u8,
}

/// A place the interface and the music can tell about.
#[derive(Clone, Debug)]
pub struct Landmark {
    pub pos: Vec3,
    pub radius: f32,
    pub name: Text,
}

/// The whole world. The grid fields are in (x, z) coordinates.
pub struct World {
    /// The rideable mountain, step ~1 m. The surface = `near.bspline`.
    pub near: Grid<f32>,
    pub surface: Grid<Surface>,
    /// Distant mountains and the valley, step ~16 m; covers `near` too (lowered there by a couple of metres).
    pub far: Grid<f32>,
    /// tan of the elevation above which the sun is visible from the point (the azimuth of the sun is fixed,
    /// see atmosphere::sun_azimuth). Accounts for the near+far terrain and large groups of trees. Step ~2 m
    /// over `near`.
    pub sun_horizon: Grid<f32>,
    /// The same for `far`.
    pub far_sun_horizon: Grid<f32>,
    /// Illuminance of the snow by the lamps (all on), step 0.5 m, only around the village; shadows of houses
    /// and posts are included.
    pub lamp_map: Grid<f32>,
    pub trees: Vec<TreeInstance>,
    pub props: Vec<PropInstance>,
    pub lamps: Vec<Lamp>,
    pub garlands: Vec<Garland>,
    pub cables: Vec<Cable>,
    /// Tops of the chimneys.
    pub smoke: Vec<Vec3>,
    pub colliders: Vec<Collider>,
    /// The axis of the main route, step ~8 m, from top to bottom.
    pub route: Vec<Vec3>,
    pub landmarks: Vec<Landmark>,
    pub spawn: Vec3,
    /// Direction of the start (yaw around Y, 0 = +Z).
    pub spawn_yaw: f32,
    /// The finish: the village square.
    pub finish: Vec3,
}

impl World {
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.near.bspline(Vec2::new(x, z)).0
    }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        self.near.normal(Vec2::new(x, z))
    }
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        let q = (Vec2::new(x, z) - self.surface.origin) / self.surface.cell;
        self.surface.at(q.x.round() as i32, q.y.round() as i32)
    }
    /// Share of the route covered, 0..1, by the nearest point of the axis.
    pub fn progress(&self, p: Vec3) -> f32 {
        if self.route.len() < 2 {
            return 0.0;
        }
        let (mut best, mut at) = (f32::MAX, 0.0);
        for (i, w) in self.route.windows(2).enumerate() {
            let (a, d) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x - w[0].x, w[1].z - w[0].z));
            let q = Vec2::new(p.x, p.z) - a;
            let t = (q.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let e = (q - d * t).length_squared();
            if e < best {
                (best, at) = (e, i as f32 + t);
            }
        }
        at / (self.route.len() - 1) as f32
    }
}
