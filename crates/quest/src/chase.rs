//! A fair chase: how close to let the pursuer come and when it may grab. One rule for the bear and the
//! avalanche.
use crate::math::*;

/// What a chase knows about the rider.
#[derive(Clone, Copy, Debug, Default)]
pub struct Prey {
    pub pos: core3d::glam::Vec3,
    pub vel: core3d::glam::Vec3,
    /// Speed smoothed over ~1 s, and the same along the route.
    pub pace: f32,
    pub along: f32,
    /// Metres along the route.
    pub s: f32,
    /// Offset sideways from the axis of the course and the smoothed heading: that is where the camera looks
    /// if left alone.
    pub off: f32,
    pub axis: core3d::glam::Vec2,
    /// Has fallen and is not on the board yet.
    pub down: bool,
}

/// Hunger grows while the rider stands, lies or barely moves, and drops at a normal pace. Only hunger allows
/// a grab, so good riding always gets away from the chase, while someone standing is caught in 2-3 s.
#[derive(Clone, Copy, Debug)]
pub struct Hunger(pub f32);
/// Below this speed hunger grows, above the second it drops.
const SLOW: f32 = 8.0;
const FAST: f32 = 9.5;
/// The margin a chase starts with after a return: enough to gather speed from a standstill.
pub const MERCY: f32 = -1.6;

impl Hunger {
    pub fn step(&mut self, prey: &Prey, dt: f32) {
        let v = prey.pace.min(prey.vel.length() + 3.0);
        let rate = if prey.down {
            0.52
        } else if v < SLOW {
            0.60 * (1.0 - v / SLOW).powf(0.7)
        } else if v > FAST {
            -0.6
        } else {
            0.0
        };
        let floor = self.0.min(0.0);
        self.0 = (self.0 + rate * dt).clamp(floor, 1.0);
    }
    /// 0 keeps its distance .. 1 goes in for the grab.
    pub fn urge(&self) -> f32 {
        smooth(self.0)
    }
    pub fn ready(&self) -> bool {
        self.0 > 0.85
    }
}
