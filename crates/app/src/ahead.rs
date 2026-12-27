//! A look ahead for the captions: whether the next few seconds hold anything that needs the eyes. Allocates
//! no memory.
use core3d::{
    actors::Actors,
    glam::{Vec2, Vec3, vec2},
    level::{Level, StageProp},
    scene::World,
};

/// A clear way this many seconds ahead counts as calm.
const SIGHT: f32 = 2.6;
/// A flight shorter than this is a bump: a line does not get in the way there.
const JUMP: f32 = 0.4;
const G: f32 = 9.81;

/// The rails and obstacles of a level and the length of the course.
pub struct Ahead {
    things: Vec<(Vec2, f32)>,
    length: f32,
}

fn xz(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

impl Ahead {
    pub fn new(level: &Level) -> Self {
        let rails = level.data.rails.iter().flat_map(|r| r.points.iter().step_by(4).map(|p| (xz(*p), 1.0)));
        let props = level.data.stage.iter().filter_map(|s| {
            let r = match s.kind {
                StageProp::IceBlock => 1.5,
                StageProp::KickerLip | StageProp::RopeBridge => 2.0,
                StageProp::LogStack | StageProp::SawmillShed => 3.0,
                StageProp::SawmillHall => 5.0,
                _ => return None,
            };
            Some((xz(s.pos), r * s.scale))
        });
        Self { things: rails.chain(props).collect(), length: level.world.route.windows(2).map(|w| w[0].distance(w[1])).sum() }
    }

    /// Seconds to the finish at the current pace.
    pub fn left(&self, progress: f32, speed: f32) -> f32 {
        (1.0 - progress) * self.length / speed.max(3.0)
    }

    pub fn busy(&self, world: &World, actors: &Actors, pos: Vec3, vel: Vec3) -> bool {
        let (at, v) = (xz(pos), xz(vel));
        let speed = v.length();
        if speed < 2.0 {
            return false;
        }
        let (dir, far) = (v / speed, speed * SIGHT);
        let meets = |p: Vec2, r: f32| {
            let d = p - at;
            let along = d.dot(dir);
            // The corridor widens: the farther away, the more room there still is to turn.
            along > -r && along < far + r && d.perp_dot(dir).abs() < r + 1.5 + 0.06 * along.max(0.0)
        };
        self.things.iter().any(|t| meets(t.0, t.1))
            || actors.moving.iter().any(|m| meets(xz(m.transform.w_axis.truncate()), 3.0))
            || actors.trees.iter().any(|t| t.spin.abs() > 1e-3 && meets(xz(t.transform.w_axis.truncate()), 6.0))
            || leap(|d| world.height(at.x + dir.x * d, at.y + dir.y * d), speed, far)
    }
}

/// Whether this slope will throw the rider up: a point rolls down it at a constant pace and takes off where
/// the snow drops away faster than the point can fall.
fn leap(height: impl Fn(f32) -> f32, speed: f32, far: f32) -> bool {
    const STEP: f32 = 1.0;
    let dt = STEP / speed;
    // At the start the point rolls on the slope rather than hanging above it.
    let mut y = height(0.0);
    let mut rise = (y - height(-STEP)) / dt;
    let (mut last, mut air, mut d) = (y, 0.0, 0.0);
    // A jump that began before the edge of the look ahead is followed to its end.
    while d < far || air > 0.0 {
        d += STEP;
        let ground = height(d);
        rise -= G * dt;
        y += rise * dt;
        if y > ground + 0.04 {
            air += dt;
            if air > JUMP {
                return true;
            }
        } else {
            (y, rise, air) = (ground, (ground - last) / dt, 0.0);
        }
        last = ground;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slopes_that_throw() {
        let slope = |d: f32| -0.22 * d;
        assert!(!leap(slope, 16.0, 40.0), "an even slope");
        assert!(!leap(|d| slope(d) + 0.12 * (d * 0.4).sin(), 14.0, 36.0), "small waves");
        assert!(leap(|d| slope(d) + if (12.0..20.0).contains(&d) { (d - 12.0) * 0.3 } else { 0.0 }, 14.0, 36.0), "a jump");
        assert!(leap(|d| slope(d) - if d > 25.0 { 4.0 } else { 0.0 }, 12.0, 31.0), "a drop");
        assert!(!leap(|d| slope(d) - if d > 45.0 { 4.0 } else { 0.0 }, 12.0, 31.0), "the drop is still far away");
    }
}
