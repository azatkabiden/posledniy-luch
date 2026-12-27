//! Everything alive and moving in a level except the rider. `quest` drives it, `gfx` and `fx` draw it,
//! `audio` hears it. The arrays are fixed: nothing is allocated in a frame.
use crate::crew::{MAX_MATES, Mate};
use crate::level::StageProp;
use crate::scene::Collider;
use glam::{Mat4, Vec3};

macro_rules! bear { ($($n:ident $p:expr, $par:ident;)*) => {
    #[repr(u8)] #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum BearBone { $($n),* }
    impl BearBone { pub const ALL: &'static [BearBone] = &[$(BearBone::$n),*]; }
    /// Bind-pose joints: the bear stands with its muzzle towards +Z, the origin is on the snow under its
    /// chest, rotations are identity.
    pub const BEAR_BIND: [Vec3; BEAR_BONES] = [$(Vec3::new($p.0 * BEAR_SCALE, $p.1 * BEAR_SCALE, $p.2 * BEAR_SCALE)),*];
    pub const BEAR_PARENT: [BearBone; BEAR_BONES] = [$(BearBone::$par),*];
}}
pub const BEAR_BONES: usize = 24;
/// A large male: about 1.4 m at the withers. The joints below are written for an animal of 1.15 m at the
/// withers and are multiplied by this size.
pub const BEAR_SCALE: f32 = 1.2;
// L is +X.
bear! {
    Hips     (0.0, 0.90, -0.52), Hips;
    Spine    (0.0, 0.95, -0.20), Hips;
    Chest    (0.0, 0.97, 0.12), Spine;
    Neck     (0.0, 1.04, 0.40), Chest;
    Head     (0.0, 1.125, 0.62), Neck;
    Jaw      (0.0, 1.040, 0.705), Head;
    EarL     (0.142, 1.250, 0.615), Head;
    EarR     (-0.142, 1.250, 0.615), Head;
    ShoulderL(0.20, 0.90, 0.26), Chest;
    ElbowL   (0.225, 0.55, 0.19), ShoulderL;
    WristL   (0.225, 0.20, 0.27), ElbowL;
    PawL     (0.225, 0.06, 0.33), WristL;
    ShoulderR(-0.20, 0.90, 0.26), Chest;
    ElbowR   (-0.225, 0.55, 0.19), ShoulderR;
    WristR   (-0.225, 0.20, 0.27), ElbowR;
    PawR     (-0.225, 0.06, 0.33), WristR;
    ThighL   (0.17, 0.80, -0.54), Hips;
    KneeL    (0.20, 0.47, -0.45), ThighL;
    HockL    (0.20, 0.17, -0.64), KneeL;
    FootL    (0.20, 0.06, -0.53), HockL;
    ThighR   (-0.17, 0.80, -0.54), Hips;
    KneeR    (-0.20, 0.47, -0.45), ThighR;
    HockR    (-0.20, 0.17, -0.64), KneeR;
    FootR    (-0.20, 0.06, -0.53), HockR;
}

#[derive(Clone, Copy, Debug)]
pub struct Bear {
    /// World matrices of the bones: `world = bones[i] * (v - BEAR_BIND[i])`.
    pub bones: [Mat4; BEAR_BONES],
    pub pos: Vec3,
    pub vel: Vec3,
    /// Distance to the rider along the route, m.
    pub gap: f32,
    /// 0 calm .. 1 about to grab (for the music, sound and camera).
    pub threat: f32,
    /// A paw touched the snow in this frame (bits: front L, R, hind L, R).
    pub steps: u8,
    pub roar: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FallingTree {
    /// Index into `LevelData::loose_trees`.
    pub index: u16,
    /// Position of the trunk: a model of height 1 is multiplied by this (scale = height of the tree).
    pub transform: Mat4,
    /// Angular velocity, rad/s (for shaking branches and the sound).
    pub spin: f32,
    /// Impact on the snow in this frame, m/s, and the point of impact.
    pub impact: f32,
    pub at: Vec3,
    /// The crack at the start of the fall, in this frame.
    pub crack: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Avalanche {
    /// Middle of the front on the snow and its heading.
    pub front: Vec3,
    pub dir: Vec3,
    pub half_width: f32,
    /// Height of the snow cloud, m.
    pub height: f32,
    pub speed: f32,
    pub gap: f32,
    pub threat: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MovingProp {
    pub prop: StageProp,
    pub transform: Mat4,
    pub vel: Vec3,
}

pub const MAX_FALLING: usize = 48;
pub const MAX_MOVING: usize = 32;
pub const MAX_DYNAMIC: usize = 96;

/// An array with a length, lives on the stack.
#[derive(Clone, Copy, Debug)]
pub struct List<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}
impl<T: Copy, const N: usize> Default for List<T, N> {
    fn default() -> Self {
        Self { items: [None; N], len: 0 }
    }
}
impl<T: Copy, const N: usize> List<T, N> {
    /// Anything extra is dropped silently: an overflow is no reason to crash in the middle of a run.
    pub fn push(&mut self, v: T) {
        if self.len < N {
            self.items[self.len] = Some(v);
            self.len += 1;
        }
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items[..self.len].iter().flatten()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Clone, Default)]
pub struct Actors {
    pub bear: Option<Bear>,
    /// All `loose_trees`: standing, falling and fallen.
    pub trees: List<FallingTree, MAX_FALLING>,
    pub avalanche: Option<Avalanche>,
    pub moving: List<MovingProp, MAX_MOVING>,
    /// Companions with torches. They are never obstacles: they make way by themselves.
    pub mates: List<Mate, MAX_MATES>,
    /// The obstacles of this frame, for the physics.
    pub colliders: List<Collider, MAX_DYNAMIC>,
    /// Bit i: light i has been collected.
    pub lights_taken: u64,
    /// A light was collected in this frame.
    pub light_picked: Option<Vec3>,
    /// A fireworks salvo: its place and how many seconds it has been going.
    pub fireworks: Option<(Vec3, f32)>,
    /// Shaking of the ground 0..1 (avalanche, falling pine, bear): camera and gamepad.
    pub rumble: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_keeps_order_and_ignores_overflow() {
        let mut l = List::<u8, 2>::default();
        (1..=3).for_each(|v| l.push(v));
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), [1, 2]);
        assert_eq!(BearBone::ALL.len(), BEAR_BONES);
    }
}
