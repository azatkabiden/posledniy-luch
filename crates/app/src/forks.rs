//! The forks of the long way down. The ways aside are built together with the levels: two loops through the
//! forest and the far side of the rock in the couloir. In the levels themselves at most a signpost leads to
//! them, while here, where nobody is giving chase, the choice can be seen in advance: two fires burn at the
//! entrance like an open gate, and in the forest there is another pair behind them.
//!
//! The level world in the cache does not change: the fires are placed after loading and only for the long way
//! down.
use core3d::atmosphere::smooth;
use core3d::glam::{FloatExt, Vec2, Vec3, vec2, vec3};
use core3d::grid::Grid;
use core3d::level::{Level, LevelId, StageInstance, StageProp};
use core3d::scene::{Collider, Lamp, World};
use world::dims::{BEACON_FIRE, BEACON_RADIUS};

/// Middles of the pairs of fires: metres from the start of the section and the offset from the course along
/// X, the same as those of the ways themselves in the plan of the mountain. Next to them is half the gap
/// between the fires.
const FORKS: &[(LevelId, &[(f32, f32, f32)])] = &[
    (LevelId::BearForest, &[(770.0, 32.0, 5.6), (850.0, 66.0, 5.2), (1280.0, -34.0, 5.6), (1370.0, -70.0, 5.2)]),
    (LevelId::Avalanche, &[(562.0, 25.5, 8.0)]),
];
const FIRE: Vec3 = vec3(1.0, 0.42, 0.12);
const POWER: f32 = 26.0;
/// How far the light of a fire reaches, m.
const REACH: f32 = 34.0;

/// Light the fires at the forks of this section.
pub fn mark(level: &mut Level) {
    let Some((_, forks)) = FORKS.iter().find(|f| f.0 == level.data.id) else { return };
    let (w, d) = (&mut level.world, &mut level.data);
    let mut lamps = vec![];
    for &(z, off, half) in *forks {
        let z = w.spawn.z + z;
        let yaw = heading(w, z);
        for side in [-1.0, 1.0] {
            let x = axis(w, z) + off + side * half;
            let pos = vec3(x, w.height(x, z), z);
            d.stage.push(StageInstance { kind: StageProp::Beacon, pos, yaw, scale: 1.0, lamp_dir: Vec3::Y, lamp: POWER / 6.0 });
            w.colliders.push(Collider::Cylinder { base: pos, radius: BEACON_RADIUS, height: BEACON_FIRE });
            lamps.push(Lamp { pos: pos + Vec3::Y * BEACON_FIRE, color: FIRE, intensity: POWER, on_at: -0.1 });
        }
    }
    light(w, &lamps);
    d.stage_lamps.extend(&lamps);
    w.lamps.extend(&lamps);
}

/// X of the course at this height and its turn.
fn axis(w: &World, z: f32) -> f32 {
    let i = w.route.partition_point(|p| p.z <= z).clamp(1, w.route.len() - 1);
    let (a, b) = (w.route[i - 1], w.route[i]);
    a.x.lerp(b.x, (z - a.z) / (b.z - a.z))
}
fn heading(w: &World, z: f32) -> f32 {
    ((axis(w, z + 4.0) - axis(w, z - 4.0)) / 8.0).atan()
}

/// The light of the fires on the snow and the nearest pines: the same as `world` bakes, only on top of the
/// finished one.
fn light(w: &mut World, lamps: &[Lamp]) {
    let fade = |r: f32| 1.0 - smooth((r / REACH - 0.6) / 0.4);
    let old = &w.lamp_map;
    let (mut lo, mut hi) = (old.origin, old.origin + old.size());
    for l in lamps {
        let p = vec2(l.pos.x, l.pos.z);
        lo = lo.min(((p - REACH) / 2.0).floor() * 2.0);
        hi = hi.max(p + REACH);
    }
    // The loops go farther than the existing lamps shine: the light map grows out to them, and the old cells
    // stay in place.
    let n = ((hi - lo) / old.cell).ceil();
    let mut map = Grid::filled(lo, old.cell, n.x as usize + 1, n.y as usize + 1, 0.0f32);
    let shift = ((old.origin - lo) / old.cell).round();
    for j in 0..old.h {
        let at = (j + shift.y as usize) * map.w + shift.x as usize;
        map.data[at..at + old.w].copy_from_slice(&old.data[j * old.w..(j + 1) * old.w]);
    }
    for l in lamps {
        let c = vec2(l.pos.x, l.pos.z);
        let (a, b) = (((c - REACH - lo) / map.cell).max(Vec2::ZERO), (c + REACH - lo) / map.cell);
        for j in a.y as usize..=(b.y as usize).min(map.h - 1) {
            for i in a.x as usize..=(b.x as usize).min(map.w - 1) {
                let q = lo + vec2(i as f32, j as f32) * map.cell;
                if q.distance_squared(c) > REACH * REACH {
                    continue;
                }
                let (y, g) = w.near.bspline(q);
                let v = l.pos - vec3(q.x, y, q.y);
                let r2 = v.length_squared().max(0.05);
                let nl = vec3(-g.x, 1.0, -g.y).normalize().dot(v) / r2.sqrt();
                let wrap = nl.max(0.0).lerp(((nl + 0.28) / 1.28).max(0.0), 0.35);
                map.data[j * map.w + i] += l.intensity * wrap / r2 * fade(r2.sqrt());
            }
        }
    }
    w.lamp_map = map;
    for t in &mut w.trees {
        for l in lamps {
            let v = l.pos - (t.pos + Vec3::Y * t.height * 0.4);
            let r2 = v.length_squared();
            if r2 < REACH * REACH {
                let e = l.intensity / r2.max(6.0) * fade(r2.sqrt());
                t.lamp_dir = (t.lamp_dir * t.lamp + v.normalize_or(Vec3::Y) * e).normalize_or(Vec3::Y);
                t.lamp += e;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::Paths;
    use core3d::level::Character;
    use sim::{Autopilot, Input, Sim};

    /// The way aside from the course: the loops along their real axis, around the rock by points (metres from
    /// the start of the section, offset).
    fn way(name: &str, w: &World) -> Vec<Vec2> {
        match name {
            "left loop" => world::level_trails(LevelId::BearForest)[0].clone(),
            "right loop" => world::level_trails(LevelId::BearForest)[1].clone(),
            _ => (0..=95).map(|i| {
                let d = 520.0 + 2.0 * i as f32;
                let off = 26.0 * smooth((d - 520.0) / 45.0) * (1.0 - smooth((d - 645.0) / 65.0));
                vec2(axis(w, w.spawn.z + d) + off, w.spawn.z + d)
            }).collect(),
        }
    }
    /// The same mountain, but the autopilot leads aside.
    fn aside(w: &mut World, way: &[Vec2]) {
        let end = way[way.len() - 1].y;
        let turned = |p: Vec3| {
            let i = way.partition_point(|k| k.y <= p.z);
            if i == 0 || p.z >= end { p.x } else { way[i - 1].x.lerp(way[i].x, (p.z - way[i - 1].y) / (way[i].y - way[i - 1].y)) }
        };
        w.route = w.route.iter().map(|p| vec3(turned(*p), 0.0, p.z)).map(|p| p.with_y(w.height(p.x, p.z))).collect();
    }

    /// Each way can be ridden by both riders without a fall and back onto the course, and the fires are not
    /// in the way.
    #[test]
    #[ignore = "builds the world"]
    fn every_way_is_open_to_both() {
        for (name, id) in [("left loop", LevelId::BearForest), ("right loop", LevelId::BearForest), ("behind the rock", LevelId::Avalanche)] {
            for who in Character::ALL {
                let time = |turn: bool| {
                    let mut l = world::load_level(&Paths::find().cache(), id);
                    mark(&mut l);
                    let way = way(name, &l.world);
                    if turn {
                        aside(&mut l.world, &way);
                    }
                    let w = &l.world;
                    let (mut s, mut p) = (Sim::with(w, who), Autopilot::new(w));
                    s.set_level(&l.data);
                    let (from, to) = (way[0].y, way[way.len() - 1].y + 20.0);
                    let mut f = s.update(w, &Input::default(), 1.0 / 60.0);
                    let (mut t, mut far) = (0.0, 0.0f32);
                    for _ in 0..60 * 240 {
                        let at = f.pose.pos(core3d::rig::Bone::Board);
                        if at.z > to {
                            return (t, far);
                        }
                        if at.z > from {
                            assert!(!f.tumbling, "{name}, {who:?}, aside {turn}: fell at {:.0} m", at.z - w.spawn.z);
                            t += 1.0 / 60.0;
                            far = far.max((at.x - axis(w, at.z)).abs());
                        }
                        let input = p.input(w, &f);
                        f = s.update(w, &input, 1.0 / 60.0);
                    }
                    panic!("{name}, {who:?}: did not make it");
                };
                let ((main, _), (side, far)) = (time(false), time(true));
                println!("{name}, {who:?}: along the course {main:.1} s, aside {side:.1} s, no farther than {far:.1} m from the line");
            }
        }
    }
}
