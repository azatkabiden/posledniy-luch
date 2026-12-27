//! Synthetic worlds for checking physics and pictures.
#![allow(dead_code)]
use core3d::glam::{Vec2, Vec3};
use core3d::frame::FrameState;
use core3d::grid::Grid;
use core3d::level::{Character, Level, LevelId, Rail, STORY};
use core3d::rig::Bone;
use core3d::scene::*;
use sim::{Input, Sim};

/// The same checks are built twice: as separate files for the snowboarder and together in `ski.rs` for the
/// skier.
pub const SKI: bool = matches!(env!("CARGO_CRATE_NAME").as_bytes(), b"ski");
pub fn hero(w: &World) -> Sim {
    Sim::with(w, if SKI { Character::Skier } else { Character::Snowboarder })
}

/// A world from a height function: a corridor 400 m wide, of length `len` along +Z.
pub fn world(len: f32, groomed: f32, powder: f32, h: impl Fn(f32, f32) -> f32) -> World {
    let (w, d) = (401usize, len as usize + 81);
    let origin = Vec2::new(-200.0, -40.0);
    let mut near = Grid::filled(origin, 1.0, w, d, 0.0f32);
    for j in 0..d {
        for i in 0..w {
            let p = near.node(i, j);
            near.data[j * w + i] = h(p.x, p.y);
        }
    }
    let s = Surface { groomed: (groomed * 255.0) as u8, powder: (powder * 255.0) as u8, rock: 0, sky: 255 };
    let on = |x: f32, z: f32, near: &Grid<f32>| Vec3::new(x, near.bspline(Vec2::new(x, z)).0, z);
    let route = (0..=(len / 8.0) as usize).map(|i| on(0.0, i as f32 * 8.0, &near)).collect::<Vec<_>>();
    let one = Grid::filled(origin, 100.0, 2, 2, 0.0f32);
    World {
        surface: Grid::filled(origin, 1.0, w, d, s),
        far: one.clone(),
        sun_horizon: one.clone(),
        far_sun_horizon: one.clone(),
        lamp_map: one,
        trees: vec![],
        props: vec![],
        lamps: vec![],
        garlands: vec![],
        cables: vec![],
        smoke: vec![],
        colliders: vec![],
        landmarks: vec![],
        spawn: route[0],
        spawn_yaw: 0.0,
        finish: *route.last().unwrap(),
        route,
        near,
    }
}
pub fn plane(len: f32, slope: f32) -> World {
    world(len, 1.0, 0.0, move |_, z| -z * slope)
}
/// A slope with a jump: a run-up, a take-off upwards at z = at, a landing on a steeper slope.
pub fn kicker(at: f32, height: f32) -> World {
    world(700.0, 0.8, 0.1, move |_, z| {
        let base = -z * 0.27;
        let t = ((z - at + 14.0) / 14.0).clamp(0.0, 1.0);
        let up = height * t * t;
        base + if z <= at { up } else { up * (1.0 - ((z - at) / 1.5).min(1.0)) }
    })
}
pub fn rolling(len: f32) -> World {
    world(len, 0.3, 0.25, |x, z| -z * 0.25 + 0.55 * (z * 0.21 + (x * 0.05).sin()).sin() + 0.8 * (x * 0.11).sin() * (z * 0.043).cos())
}
pub fn tree(world: &mut World, x: f32, z: f32, r: f32) {
    let base = Vec3::new(x, world.height(x, z), z);
    world.colliders.push(Collider::Cylinder { base, radius: r, height: 8.0 });
}
/// The world cache: `LUCH_ROOT` leads the checks away from the folder the game is played from.
pub fn cache() -> std::path::PathBuf {
    std::env::var_os("LUCH_ROOT").map_or("../..".into(), std::path::PathBuf::from).join("cache")
}

/// The step tricks are played with.
pub const DT: f32 = 1.0 / 120.0;

pub fn levels() -> impl Iterator<Item = Level> {
    STORY.into_iter().chain([LevelId::Park, LevelId::Free]).map(|id| world::load_level(&cache(), id))
}

#[derive(Clone, Copy)]
pub struct Trick {
    pub name: &'static str,
    pub steer: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Hold the keys to the end of the flight: asks for a second rotation.
    pub hold: bool,
    pub grab: bool,
}
const fn trick(name: &'static str, steer: f32, pitch: f32, roll: f32, hold: bool) -> Trick {
    Trick { name, steer, pitch, roll, hold, grab: false }
}
pub const TRICKS: [Trick; 9] = [
    trick("back flip", 0.0, -1.0, 0.0, false),
    trick("front flip", 0.0, 1.0, 0.0, false),
    trick("roll right", 0.0, 0.0, 1.0, false),
    trick("roll left", 0.0, 0.0, -1.0, false),
    trick("cork", 0.0, -1.0, 1.0, false),
    trick("rodeo with a spin", 1.0, -1.0, -1.0, false),
    trick("back flip + 360", -1.0, -1.0, 0.0, false),
    trick("double back flip", 0.0, -1.0, 0.0, true),
    trick("double roll", 0.0, 0.0, 1.0, true),
];

/// Takes a run-up to a jump of the level, does a trick and lands. `each` sees every frame.
pub fn stunt(l: &Level, j: &world::Jump, t: Trick, mut each: impl FnMut(&Sim, &FrameState)) {
    let w = &l.world;
    let dir = Vec3::new(j.dir.x, 0.0, j.dir.y);
    let start = w.progress(j.lip) - 34.0 / (8.0 * w.route.len() as f32);
    let mut s = hero(w);
    s.set_level(&l.data);
    s.teleport(w, start.max(0.0), 16.0);
    let mut f = s.update(w, &Input::default(), DT);
    let (mut air, mut after) = (0.0f32, 0.0);
    for _ in 0..(5.0 / DT) as i32 {
        let left = (j.lip - f.pose.pos(Bone::Board)).dot(dir);
        let up = s.air_time();
        let press = left < 5.0 && (up < 0.25 || t.hold);
        let i = Input {
            jump: left > 0.0 && left < 12.0 && left > f.contact.speed * 0.11,
            steer: if press { t.steer } else { 0.0 },
            pitch: if press && left < 3.0 { t.pitch } else { 0.0 },
            roll: if press { t.roll } else { 0.0 },
            grab: t.grab && up > 0.2,
            ..Default::default()
        };
        f = s.update(w, &i, DT);
        each(&s, &f);
        air = air.max(s.air_time());
        // The landing is watched to the end of the crouch.
        after += if air > 0.6 && s.air_time() == 0.0 { DT } else { 0.0 };
        if s.down() || after > 0.5 {
            break;
        }
    }
}

/// A rail on the course: right by the start and finish there is no room for a run-up.
pub fn mine(w: &World, r: &Rail) -> bool {
    (0.02..0.985).contains(&w.progress(r.points[0]))
}
/// Enters a rail with an offset and speed and rides it. `balance`: catch the balance by steering.
pub fn rail(l: &Level, r: &Rail, (side, speed): (f32, f32), balance: bool, mut each: impl FnMut(&Sim, &FrameState)) {
    let w = &l.world;
    let t = r.points[1] - r.points[0];
    let flat = Vec3::new(t.x, 0.0, t.z).normalize();
    let mut s = hero(w);
    s.set_level(&l.data);
    s.place_at(w, r.points[0] - flat * 15.0 + flat.cross(Vec3::Y) * side, flat, speed);
    s.update(w, &Input::default(), DT);
    let mut on = false;
    for _ in 0..(6.0 / DT) as i32 {
        let g = s.grind();
        on |= g.is_some();
        let steer = if balance { g.map_or(0.0, |g| (-g.lean * 4.0).clamp(-1.0, 1.0)) } else { 0.0 };
        let f = s.update(w, &Input { steer, ..Default::default() }, DT);
        each(&s, &f);
        if s.down() || on && s.grind().is_none() && s.air_time() == 0.0 {
            break;
        }
    }
}
