//! The story: sections of one mountain (`plan::SITES`). The distant mountains and the terrain are
//! shared, and a level is a window onto them.
mod place;
pub(crate) mod plan;
mod relief;
pub(crate) mod stage;
mod words;

use crate::layout::Kicker;
use crate::{Jump, bake, cache, far, levels, near_grid, route, sink};
use core3d::grid::Grid;
use core3d::lang::Text;
use core3d::level::{Level, LevelData, LevelId};
use core3d::scene::{Landmark, PropInstance, PropKind, World};
use glam::{Vec2, Vec3, vec2, vec3};
pub(crate) use place::footprint;
use plan::{END, LAST, LEN, Plan, SITES, TOP, number, start, window};
use relief::Slope;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The far grid is shifted towards the summit: four kilometres of mountains remain behind the
/// start.
const FAR_ORIGIN: Vec2 = vec2(-16000.0, -10496.0);

/// The story's distant mountains and their sun horizon, shared by all levels.
pub(crate) struct Around {
    far: Grid<f32>,
    sun: Grid<f32>,
}

fn slope() -> &'static Slope {
    static S: OnceLock<Slope> = OnceLock::new();
    S.get_or_init(|| Slope::new(Plan::new()))
}

fn around() -> Around {
    let s = slope();
    let far = far::generate(&far::Home {
        origin: FAR_ORIGIN,
        lo: vec2(-448.0, TOP - 160.0),
        hi: vec2(448.0, END + 384.0),
        shape: &|p| s.macro_height(p),
        body: Some(&|p| s.body(p)),
    });
    let sun = bake::sun_far(&far);
    Around { far, sun }
}

fn files(cache_dir: &Path, k: usize) -> [PathBuf; 2] {
    [cache_dir.join("story-far.bin"), cache_dir.join(format!("story-{}.bin", k + 1))]
}
/// Whether the level stands on this mountain.
#[cfg(test)]
pub(crate) fn on_mountain(id: LevelId) -> bool {
    number(id).is_some()
}
/// Whether there is a finished level file of exactly this version.
pub fn cached(cache_dir: &Path, id: LevelId) -> bool {
    let ready = |p: &Path| cache::current(p, cache::stamp());
    match (levels::find(id), number(id)) {
        (Some(own), _) => own.cached(cache_dir),
        (_, Some(k)) => files(cache_dir, k).iter().all(|p| ready(p)),
        _ => ready(&crate::file(cache_dir)),
    }
}

/// A level from the cache; whatever is missing is built and written.
pub fn load_level(cache_dir: &Path, id: LevelId) -> Level {
    if let Some(own) = levels::find(id) {
        return own.load(cache_dir);
    }
    let Some(k) = number(id) else { return free(crate::load(cache_dir)) };
    let ([wide, own], stamp) = (files(cache_dir, k), cache::stamp());
    let around = cache::load_far(&wide, stamp).map(|(far, sun)| Around { far, sun }).unwrap_or_else(|_| {
        let a = around();
        if let Err(e) = cache::save_far(&a.far, &a.sun, &wide, stamp) {
            eprintln!("world: cache not written ({}): {e}", wide.display());
        }
        a
    });
    if let Ok((w, glow)) = cache::load_level(&own, stamp) {
        let data = stage::build(slope(), id, &w.near, &w.route).data;
        if data.stage.len() + data.loose_trees.len() == glow.len() {
            let mut far = around.far;
            sink(&mut far, &w.near);
            return relight(w, data, &glow, (far, around.sun)).expect("light already checked");
        }
    }
    keep(build(k, around), &own, stamp)
}

/// Assembles a level from the cache: gives moving props and pines their baked light back. Empty if their number has
/// changed.
pub(crate) fn relight(mut w: World, mut data: LevelData, glow: &[cache::Glow], (far, sun): (Grid<f32>, Grid<f32>)) -> Option<Level> {
    if glow.len() != data.stage.len() + data.loose_trees.len() {
        return None;
    }
    let spots = data.stage.iter_mut().map(|s| (&mut s.lamp_dir, &mut s.lamp)).chain(data.loose_trees.iter_mut().map(|t| (&mut t.lamp_dir, &mut t.lamp)));
    for ((dir, lamp), g) in spots.zip(glow) {
        (*dir, *lamp) = (vec3(g[0], g[1], g[2]), g[3]);
    }
    (w.far, w.far_sun_horizon) = (far, sun);
    Some(Level { world: w, data })
}
/// Writes a built level to the cache.
pub(crate) fn keep(level: Level, path: &Path, stamp: u64) -> Level {
    let glow: Vec<cache::Glow> =
        level.data.stage.iter().map(|s| (s.lamp_dir, s.lamp)).chain(level.data.loose_trees.iter().map(|t| (t.lamp_dir, t.lamp))).map(|(d, l)| [d.x, d.y, d.z, l]).collect();
    // The distant mountains live in a file of their own, so they are taken out while the level is
    // written.
    let Level { mut world, data } = level;
    let (far, sun) = (std::mem::take(&mut world.far), std::mem::take(&mut world.far_sun_horizon));
    if let Err(e) = cache::save_level(&world, &glow, path, stamp) {
        eprintln!("world: cache not written ({}): {e}", path.display());
    }
    (world.far, world.far_sun_horizon) = (far, sun);
    Level { world, data }
}

pub fn generate_level(id: LevelId) -> Level {
    match (levels::find(id), number(id)) {
        (Some(own), _) => (own.build)(),
        (_, Some(k)) => build(k, around()),
        _ => free(crate::generate()),
    }
}

fn free(mut world: World) -> Level {
    let built = stage::free(&world);
    world.colliders.extend(built.colliders);
    Level { world, data: built.data }
}

fn build(k: usize, Around { mut far, sun }: Around) -> Level {
    let clock = std::time::Instant::now();
    let lap = |what: &str| {
        if std::env::var_os("WORLD_TIMING").is_some() {
            eprintln!("{what}: {:.2} s", clock.elapsed().as_secs_f32());
        }
    };
    let s = slope();
    let l = &s.plan.l;
    let id = SITES[k];
    let (lo, hi) = window(k);
    let near = near_grid(lo, hi, &far, |p| s.padded(p));
    lap("terrain");
    let end = if k == LAST { l.finish() } else { s.plan.point(start(k + 1), 0.0) };
    let route = route(l, &near, start(k), end);
    let mut things = place::scatter(s, &near);
    lap("placement");
    let stage::Built { mut data, colliders } = stage::build(s, id, &near, &route);
    things.colliders.extend(colliders);
    things.lamps.extend(data.stage_lamps.iter().copied());
    sink(&mut far, &near);

    let sun_horizon = bake::sun_near(&near, &far, &things.trees);
    lap("sun horizon");
    let houses = if k == LAST { &l.houses[..] } else { &[] };
    let sky = bake::sky(&near, &things.trees, houses);
    lap("sky openness");
    // Moving props get lamp light together with the ordinary ones: they join the shared list while it is baked.
    let (trees, props) = (things.trees.len(), things.props.len());
    things.trees.extend(data.loose_trees.iter().copied());
    things.props.extend(data.stage.iter().map(|i| PropInstance { kind: PropKind::Stump, pos: i.pos, yaw: i.yaw, scale: i.scale, lamp_dir: Vec3::Y, lamp: 0.0 }));
    let lamp_map = bake::lamps(&near, houses, &mut things);
    for (t, b) in data.loose_trees.iter_mut().zip(things.trees.drain(trees..)) {
        (t.lamp_dir, t.lamp) = (b.lamp_dir, b.lamp);
    }
    for (t, b) in data.stage.iter_mut().zip(things.props.drain(props..)) {
        (t.lamp_dir, t.lamp) = (b.lamp_dir, b.lamp);
    }
    things.lamps.sort_by(|a, b| a.pos.z.total_cmp(&b.pos.z));
    lap("lamps");
    let surface = place::surface(s, &near, &sky);

    let on = |p: Vec2| vec3(p.x, near.bspline(p).0, p.y);
    let landmarks = landmarks(s, id, k).into_iter().map(|(p, radius, name)| Landmark { pos: on(p), radius, name }).collect();
    let (spawn, finish) = (on(s.plan.point(start(k), 0.0)), on(end));
    lap("done");
    let crate::scatter::Scatter { trees, props, lamps, garlands, cables, smoke, colliders } = things;
    let world = World { near, surface, far, sun_horizon, far_sun_horizon: sun, lamp_map, trees, props, lamps, garlands, cables, smoke, colliders, route, landmarks, spawn, spawn_yaw: s.plan.yaw(start(k)), finish };
    Level { world, data }
}

/// Places of a level: (point, radius, name). The names are in a shared list, and the cache refers
/// to them by number.
fn landmarks(s: &Slope, id: LevelId, k: usize) -> Vec<(Vec2, f32, Text)> {
    let at = |d: f32, off: f32| s.plan.point(start(k) + d, off);
    let n = |i: usize| crate::NAMES[10 + i];
    match id {
        LevelId::Summit => vec![(at(0.0, 0.0), 40.0, n(0)), (at(640.0, 0.0), 60.0, n(1)), (at(1290.0, 0.0), 50.0, n(2)), (at(1640.0, 0.0), 50.0, n(3))],
        LevelId::BearForest => vec![(at(60.0, 0.0), 45.0, n(4)), (at(298.0, 10.0), 30.0, n(5)), (at(930.0, 70.0), 45.0, n(6)), (at(1430.0, -70.0), 45.0, n(7))],
        LevelId::Avalanche => vec![(at(335.0, 0.0), 35.0, n(8)), (at(605.0, 0.0), 45.0, n(9)), (at(930.0, 0.0), 40.0, n(10)), (at(1850.0, 0.0), 45.0, n(11))],
        LevelId::Sawmill => vec![(at(330.0, 0.0), 60.0, n(12)), (at(860.0, 0.0), 55.0, n(13)), (at(1348.0, 0.0), 30.0, n(14)), (at(1470.0, 0.0), 45.0, n(15))],
        LevelId::Village => {
            let l = &s.plan.l;
            vec![(at(520.0, 0.0), 50.0, crate::NAMES[7]), (l.houses[0].pos, 24.0, crate::NAMES[8]), (at(1180.0, 0.0), 45.0, n(16)), (at(LEN, 0.0), 34.0, crate::NAMES[9])]
        }
        _ => vec![],
    }
}

/// Jumps and drops of a level.
pub fn level_jumps(id: LevelId, w: &World) -> Vec<Jump> {
    let Some(k) = number(id) else { return levels::find(id).map_or_else(|| crate::jumps(w), |own| (own.jumps)(w)) };
    let plan = &slope().plan;
    let own: Vec<Kicker> = plan.jumps().filter(|j| j.z > start(k) && j.z < start(k) + LEN).collect();
    crate::lips(&plan.l, &own, w)
}

/// Axes of the side loops that fall inside the level.
pub fn level_trails(id: LevelId) -> Vec<Vec<Vec2>> {
    let Some(k) = number(id) else { return if levels::find(id).is_some() { vec![] } else { crate::side_trails() } };
    let of = |t: &crate::layout::Trail| (0..).map(|i| t.x.z0 + i as f32 * 8.0).take_while(|z| *z <= t.x.z1()).map(|z| vec2(t.x.at(z), z)).collect();
    slope().plan.l.trails.iter().filter(|t| t.x.z0 >= start(k) && t.x.z1() <= start(k) + LEN).map(of).collect()
}
