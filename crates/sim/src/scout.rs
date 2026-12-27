//! Scouting for the camera: what awaits in the next two seconds and how to stand so that it can be
//! seen.
use crate::grind::Rails;
use crate::math::*;
use crate::ride::{G, Ride};
use crate::route;
use core3d::glam::Vec3;
use core3d::scene::World;

/// How many seconds ahead we look: the camera needs almost a second to take its place gently.
const SIGHT: f32 = 2.4;
/// Rails are narrow, so they are aimed at earlier.
const RAILS: f32 = 3.0;
/// A flight shorter than this is just a bump.
const HOP: f32 = 0.35;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ahead {
    /// How far aside to move, 0..1, and on which side the target will stay in the frame: < 0 left of the hero, > 0
    /// right.
    pub aside: f32,
    pub lies: f32,
    /// The move is for the sake of a rail: that is worth changing sides for.
    pub rail: bool,
    /// How far to rise, 0..1.
    pub rise: f32,
}

/// Called twenty times a second, allocates no memory.
pub fn look(world: &World, rails: &Rails, ride: &Ride, at: f32) -> Ahead {
    let mut out = Ahead::default();
    let flat = Vec3::new(ride.vel.x, 0.0, ride.vel.z);
    let speed = flat.length();
    if speed < 3.0 {
        return out;
    }
    let dir = flat / speed;
    let right = dir.cross(Vec3::Y);

    let here = route::ahead(&world.route, at, 0.4 * speed);
    // Rails: both those being approached and what is left of the one being ridden.
    if let Some(s) = ride.slide {
        out.aside = smooth(((s.length - s.s) / speed - 0.15) / 0.4);
        out.rise = out.aside;
        out.rail = true;
    }
    for (start, along) in rails.starts() {
        let d = start - ride.pos;
        let far = d.dot(dir);
        if far < -1.0 || far > speed * RAILS || along.dot(dir) < 0.6 {
            continue;
        }
        // The corridor widens: from afar one can still turn onto a rail.
        let off = d.dot(right);
        let w = 1.0 - smooth((off.abs() - 1.0 - 0.10 * far.max(0.0)) / 2.0);
        if w > out.aside {
            // The camera stands between the line of the course and the heading, so a rail across the course
            // comes out from behind the hero by itself. The camera moves to that same side.
            let across = here.dot(along.cross(Vec3::Y));
            out = Ahead { aside: w, lies: off * 0.05 - across, rise: w, rail: true };
        }
    }

    // Flight: this one and the one that will start at the nearest break of slope.
    let air = ride.flight.map_or_else(|| leap(world, ride.pos, dir, speed), |f| f.total);
    let up = smooth((air - HOP) / 0.6);
    // The landing spot hides behind the hero just as a rail does, but it is far away and half a step
    // is enough.
    if !out.rail {
        (out.aside, out.lies) = (0.8 * up, here.dot(right));
    }
    out.rise = out.rise.max(up);

    // A sharp turn of the course itself.
    let there = route::ahead(&world.route, at, SIGHT * speed);
    let bend = here.cross(there).y.abs().min(1.0).asin();
    out.rise = out.rise.max(0.7 * smooth((bend - 0.12) / 0.25));
    out
}

/// How long the nearest flight will last: a point rolls over the snow and leaves it where the snow drops away faster
/// than the point falls.
fn leap(world: &World, pos: Vec3, dir: Vec3, speed: f32) -> f32 {
    const STEP: f32 = 1.0;
    let height = |d: f32| {
        let p = pos + dir * d;
        world.height(p.x, p.z)
    };
    let (dt, far) = (STEP / speed, speed * SIGHT);
    let mut y = height(0.0);
    let mut rise = (y - height(-STEP)) / dt;
    let (mut last, mut air, mut most, mut d) = (y, 0.0f32, 0.0f32, 0.0);
    while d < far || air > 0.0 && air < 2.5 {
        d += STEP;
        let ground = height(d);
        rise -= G * dt;
        y += rise * dt;
        if y > ground + 0.04 {
            air += dt;
            most = most.max(air);
        } else {
            (y, rise, air) = (ground, (ground - last) / dt, 0.0);
        }
        last = ground;
    }
    most
}
