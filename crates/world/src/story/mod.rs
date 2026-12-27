//! История: пять уровней одной горы. Дальние горы и рельеф общие, уровень это окно в них.
mod place;
mod plan;
mod relief;
mod stage;
mod words;

use crate::layout::Kicker;
use crate::{Jump, bake, cache, far, near_grid, route, sink};
use core3d::grid::Grid;
use core3d::lang::Text;
use core3d::level::{Level, LevelId};
use core3d::scene::{Landmark, PropInstance, PropKind, World};
use glam::{Vec2, Vec3, vec2, vec3};
use plan::{END, LEN, Plan, TOP, number, start, window};
use relief::Slope;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Дальняя сетка сдвинута к вершине: позади старта остаётся четыре километра гор.
const FAR_ORIGIN: Vec2 = vec2(-16000.0, -10496.0);

/// Дальние горы истории и их горизонт солнца, одни на все уровни.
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
/// Есть ли готовый файл уровня именно этой версии.
pub fn cached(cache_dir: &Path, id: LevelId) -> bool {
    match number(id) {
        Some(k) => files(cache_dir, k).iter().all(|p| cache::current(p)),
        None => cache::current(&crate::file(cache_dir)),
    }
}

/// Уровень из кеша; чего не хватает, строится и записывается.
pub fn load_level(cache_dir: &Path, id: LevelId) -> Level {
    let Some(k) = number(id) else { return free(crate::load(cache_dir)) };
    let [wide, own] = files(cache_dir, k);
    let around = cache::load_far(&wide).map(|(far, sun)| Around { far, sun }).unwrap_or_else(|_| {
        let a = around();
        if let Err(e) = cache::save_far(&a.far, &a.sun, &wide) {
            eprintln!("world: кеш не записан ({}): {e}", wide.display());
        }
        a
    });
    if let Ok((mut w, glow)) = cache::load_level(&own) {
        let built = stage::build(slope(), id, &w.near, &w.route);
        let mut data = built.data;
        if glow.len() == data.stage.len() + data.loose_trees.len() {
            let spots = data.stage.iter_mut().map(|s| (&mut s.lamp_dir, &mut s.lamp)).chain(data.loose_trees.iter_mut().map(|t| (&mut t.lamp_dir, &mut t.lamp)));
            for ((dir, lamp), g) in spots.zip(&glow) {
                (*dir, *lamp) = (vec3(g[0], g[1], g[2]), g[3]);
            }
            (w.far, w.far_sun_horizon) = (around.far, around.sun);
            sink(&mut w.far, &w.near);
            return Level { world: w, data };
        }
    }
    let level = build(k, around);
    let glow: Vec<cache::Glow> =
        level.data.stage.iter().map(|s| (s.lamp_dir, s.lamp)).chain(level.data.loose_trees.iter().map(|t| (t.lamp_dir, t.lamp))).map(|(d, l)| [d.x, d.y, d.z, l]).collect();
    // Дальние горы лежат в своём файле, на время записи уровня вынимаем их.
    let Level { mut world, data } = level;
    let (far, sun) = (std::mem::take(&mut world.far), std::mem::take(&mut world.far_sun_horizon));
    if let Err(e) = cache::save_level(&world, &glow, &own) {
        eprintln!("world: кеш не записан ({}): {e}", own.display());
    }
    (world.far, world.far_sun_horizon) = (far, sun);
    Level { world, data }
}

pub fn generate_level(id: LevelId) -> Level {
    match number(id) {
        Some(k) => build(k, around()),
        None => free(crate::generate()),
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
            eprintln!("{what}: {:.2} с", clock.elapsed().as_secs_f32());
        }
    };
    let s = slope();
    let l = &s.plan.l;
    let id = core3d::level::STORY[k];
    let (lo, hi) = window(k);
    let near = near_grid(lo, hi, &far, |p| s.padded(p));
    lap("рельеф");
    let end = if k == 4 { l.finish() } else { s.plan.point(start(k + 1), 0.0) };
    let route = route(l, &near, start(k), end);
    let mut things = place::scatter(s, &near);
    lap("расстановка");
    let stage::Built { mut data, colliders } = stage::build(s, id, &near, &route);
    things.colliders.extend(colliders);
    things.lamps.extend(data.stage_lamps.iter().copied());
    sink(&mut far, &near);

    let sun_horizon = bake::sun_near(&near, &far, &things.trees);
    lap("горизонт солнца");
    let houses = if k == 4 { &l.houses[..] } else { &[] };
    let sky = bake::sky(&near, &things.trees, houses);
    lap("открытость неба");
    // Подвижные предметы получают свет ламп вместе с обычными: на время запекания подставляем их в общий список.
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
    lap("лампы");
    let surface = place::surface(s, &near, &sky);

    let on = |p: Vec2| vec3(p.x, near.bspline(p).0, p.y);
    let landmarks = landmarks(s, k).into_iter().map(|(p, radius, name)| Landmark { pos: on(p), radius, name }).collect();
    let (spawn, finish) = (on(s.plan.point(start(k), 0.0)), on(end));
    lap("готово");
    let crate::scatter::Scatter { trees, props, lamps, garlands, cables, smoke, colliders } = things;
    let world = World { near, surface, far, sun_horizon, far_sun_horizon: sun, lamp_map, trees, props, lamps, garlands, cables, smoke, colliders, route, landmarks, spawn, spawn_yaw: s.plan.yaw(start(k)), finish };
    Level { world, data }
}

/// Места уровня: (точка, радиус, имя). Имена лежат в общем списке, из кеша они читаются по номеру.
fn landmarks(s: &Slope, k: usize) -> Vec<(Vec2, f32, Text)> {
    let at = |d: f32, off: f32| s.plan.point(start(k) + d, off);
    let n = |i: usize| crate::NAMES[10 + i];
    match k {
        0 => vec![(at(0.0, 0.0), 40.0, n(0)), (at(640.0, 0.0), 60.0, n(1)), (at(1290.0, 0.0), 50.0, n(2)), (at(1640.0, 0.0), 50.0, n(3))],
        1 => vec![(at(60.0, 0.0), 45.0, n(4)), (at(298.0, 10.0), 30.0, n(5)), (at(930.0, 70.0), 45.0, n(6)), (at(1430.0, -70.0), 45.0, n(7))],
        2 => vec![(at(335.0, 0.0), 35.0, n(8)), (at(605.0, 0.0), 45.0, n(9)), (at(930.0, 0.0), 40.0, n(10)), (at(1850.0, 0.0), 45.0, n(11))],
        3 => vec![(at(330.0, 0.0), 60.0, n(12)), (at(860.0, 0.0), 55.0, n(13)), (at(1348.0, 0.0), 30.0, n(14)), (at(1470.0, 0.0), 45.0, n(15))],
        _ => {
            let l = &s.plan.l;
            vec![(at(520.0, 0.0), 50.0, crate::NAMES[7]), (l.houses[0].pos, 24.0, crate::NAMES[8]), (at(1180.0, 0.0), 45.0, n(16)), (at(LEN, 0.0), 34.0, crate::NAMES[9])]
        }
    }
}

/// Трамплины и обрывы уровня.
pub fn level_jumps(id: LevelId, w: &World) -> Vec<Jump> {
    let Some(k) = number(id) else { return crate::jumps(w) };
    let plan = &slope().plan;
    let own: Vec<Kicker> = plan.jumps().filter(|j| j.z > start(k) && j.z < start(k) + LEN).collect();
    crate::lips(&plan.l, &own, w)
}

/// Осевые боковых петель, попавших в уровень.
pub fn level_trails(id: LevelId) -> Vec<Vec<Vec2>> {
    let Some(k) = number(id) else { return crate::side_trails() };
    let of = |t: &crate::layout::Trail| (0..).map(|i| t.x.z0 + i as f32 * 8.0).take_while(|z| *z <= t.x.z1()).map(|z| vec2(t.x.at(z), z)).collect();
    slope().plan.l.trails.iter().filter(|t| t.x.z0 >= start(k) && t.x.z1() <= start(k) + LEN).map(of).collect()
}
