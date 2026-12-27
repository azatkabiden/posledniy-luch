//! Everything the renderer, effects and sound need to know about the current frame.
use crate::rig::RiderPose;
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    /// Unit view vector.
    pub dir: Vec3,
    pub up: Vec3,
    /// Vertical field of view, radians.
    pub fov_y: f32,
    /// The camera jumped: reset the temporal history.
    pub cut: bool,
}
impl Camera {
    pub const NEAR: f32 = 0.08;
    pub fn view(&self) -> Mat4 {
        glam::camera::rh::view::look_to_mat4(self.eye, self.dir, self.up)
    }
}

/// Contact of the board with the snow over a frame: the trail, the spray and the sound come from it.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoardContact {
    pub grounded: bool,
    /// The ends of the working edge in the world (tail, nose) and the same pair in the previous frame.
    pub tail: Vec3,
    pub nose: Vec3,
    /// Edge angle, rad: >0 toes, <0 heels.
    pub edge: f32,
    /// Speed of skidding across the board, m/s (sign: + towards the toes).
    pub skid: f32,
    pub speed: f32,
    /// Depth in the snow, m.
    pub depth: f32,
    /// Pressing force / weight (1 = calm riding).
    pub load: f32,
    /// Landing impulse in this frame, m/s (0 if there was no landing).
    pub impact: f32,
    /// Impact with an obstacle in this frame, m/s (0 if there was none).
    pub crash: f32,
    pub groomed: f32,
    pub powder: f32,
    /// Ice under the board, 0..1.
    pub ice: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FrameState {
    pub time: f32,
    pub dt: f32,
    /// Time of day: 0 sunset on the ridge .. 1 evening in the village.
    pub tod: f32,
    pub camera: Camera,
    pub pose: RiderPose,
    pub velocity: Vec3,
    pub contact: BoardContact,
    /// The rider has fallen and is tumbling.
    pub tumbling: bool,
    pub wind: Vec3,
    /// Strength of the level's own storm, 0..1. Zero where the player chooses the weather.
    pub storm: f32,
}

/// A snapshot of the changing part of a structure, for the rewind: `save` and `load` copy the fields into
/// memory allocated beforehand. The structure is destructured in full, so a new field cannot be forgotten:
/// until it is in one of the lists, the code does not build.
#[macro_export]
macro_rules! moment {
    ($(#[$m:meta])* $name:ident of $own:ident { $($f:ident: $t:ty,)* } but { $($rest:ident,)* }) => {
        $(#[$m])*
        #[derive(Clone)]
        pub struct $name { $($f: $t,)* }
        impl $own {
            fn copy_of(&self) -> $name {
                let Self { $($f,)* $($rest: _,)* } = self;
                $name { $($f: $f.clone(),)* }
            }
            fn copy_to(&self, m: &mut $name) {
                $(m.$f.clone_from(&self.$f);)*
            }
            fn copy_from(&mut self, m: &$name) {
                $(self.$f.clone_from(&m.$f);)*
            }
        }
    };
}
