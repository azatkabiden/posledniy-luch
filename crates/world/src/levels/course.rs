//! A kit for levels with their own mountain: axis and profile by keys, jumps, rails, gates, fires, lights and assembly
//! of the world.
//!
//! A level describes its course with a `Sketch`, and the shape of the mountain, the snow and the decoration with the
//! `Mountain` trait. Everything else is the same. Places are given as (metres from the start, offset from the axis; +
//! is screen −right), as in the story.
use crate::curve::{Table, smooth};
use crate::dims::*;
use crate::layout::{House, Kicker, Layout, Street, Trail};
use crate::scatter::{Build, Scatter, rotate};
use crate::story::footprint;
use crate::story::plan::{Bump, GATE, Item, RailSpec, Shape};
use crate::story::stage::{ALWAYS, FIRE, LANTERN, ground, rail};
use crate::{Jump, bake, far, near_grid, route, sink};
use core3d::grid::Grid;
use core3d::level::*;
use core3d::noise::Rng;
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;

/// The distant mountains stand as they do around the story's summit: this is a neighbouring
/// shoulder of the same ridge.
const FAR_ORIGIN: Vec2 = vec2(-16000.0, -10496.0);
/// The window of the near grid around the course: the same size as the story sections, so it takes the
/// same memory.
const BEHIND: f32 = 160.0;
const AHEAD: f32 = 384.0;
const SIDE: f32 = 448.0;

/// The course on paper.
pub struct Sketch<'a> {
    pub id: LevelId,
    /// Z of the start, a multiple of 16 from the origin of the far grid.
    pub z0: f32,
    pub len: f32,
    /// Height of the finish.
    pub foot: f32,
    pub route: &'a [(f32, f32)],
    /// Slope along the path. The outermost keys also set the shape of the mountain beyond the
    /// window.
    pub slope: &'a [(f32, f32)],
    /// Amplitude of the profile waves where there are no jumps or rails, and the stretch that has
    /// them.
    pub wave: (f32, f32, f32),
    /// Stretches where the slope must be exactly as in the keys.
    pub still: &'a [(f32, f32)],
    pub bumps: Vec<Bump>,
    pub rails: Vec<RailSpec>,
    pub items: Vec<Item>,
    pub houses: Vec<House>,
    pub checkpoints: &'a [f32],
    /// Offset of a checkpoint fire from the middle of the course, m.
    pub fire: f32,
    /// Lights on daring lines: metres, offset, height.
    pub lights: &'a [(f32, f32, f32)],
    pub hints: &'static [(f32, Phrase)],
    /// Places: metres, radius, index in `NAMES`.
    pub places: &'a [(f32, f32, usize)],
}

pub struct Course {
    pub id: LevelId,
    pub z0: f32,
    pub len: f32,
    pub l: Layout,
    pub bumps: Vec<Bump>,
    pub rails: Vec<RailSpec>,
    pub items: Vec<Item>,
    checkpoints: Vec<f32>,
    fire: f32,
    lights: Vec<(f32, f32, f32)>,
    hints: &'static [(f32, Phrase)],
    places: Vec<(f32, f32, usize)>,
}

/// A jump of height `h` with a run-up of `run`.
pub fn kick(z: f32, off: f32, h: f32, half: f32, run: f32) -> Bump {
    Bump { z, off, h, half, fade: 5.0, shape: Shape::Kick { run, face: 4.2 + 2.0 * h } }
}

impl Course {
    pub fn new(s: Sketch) -> Self {
        let Sketch { z0, len, .. } = s;
        let far = |keys: &[(f32, f32)]| keys.iter().map(|(d, v)| (z0 + d, *v)).collect::<Vec<_>>();
        let mut x = far(s.route);
        x.insert(0, (z0 - 1200.0, s.route[0].1));
        let route = Trail { x: Table::spline(&x), half: 11.0 };

        let mut bumps: Vec<Bump> = s.bumps.iter().map(|b| Bump { z: z0 + b.z, ..*b }).collect();
        let rails: Vec<RailSpec> = s.rails.iter().map(|r| RailSpec { z: z0 + r.z, ..*r }).collect();
        // A snow ramp level with the top of the rail.
        bumps.extend(rails.iter().map(|r| Bump { z: r.z - 0.3, off: r.off, h: r.top[0] - 0.04, half: 1.2 + 0.5 * r.width, fade: 1.6, shape: Shape::Kick { run: 7.0, face: 1.5 } }));
        let mut items: Vec<Item> = s.items.iter().map(|i| Item { z: z0 + i.z, ..*i }).collect();
        let lip = |b: &&Bump| matches!(b.shape, Shape::Kick { .. }) && b.h > 0.9 && b.half > 3.0;
        items.extend(bumps.iter().filter(lip).map(|b| Item { kind: StageProp::KickerLip, z: b.z, off: b.off, turn: 0.0, scale: 1.0 }));
        for d in [GATE, len - GATE] {
            items.push(Item { kind: StageProp::Gate, z: z0 + d, off: 0.0, turn: 0.0, scale: 1.0 });
        }

        // The profile: the integral of the slope along the path. The waves fall silent where the
        // exact shape matters.
        let slope = Table::ease(&far(s.slope));
        let mut quiet: Vec<(f32, f32)> = bumps.iter().filter(|b| b.half > 3.0).map(|b| (b.z + b.calm().0, b.z + b.calm().1)).collect();
        quiet.extend(rails.iter().map(|r| (r.z - 14.0, r.z + r.len + 10.0)));
        quiet.extend(s.still.iter().map(|(a, b)| (z0 + a, z0 + b)));
        let (size, from, to) = s.wave;
        let open = |z: f32| {
            let edge = smooth(z0 + from, z0 + from + 40.0, z) * (1.0 - smooth(z0 + to - 40.0, z0 + to, z));
            quiet.iter().fold(edge, |m, (a, b)| m.min(1.0 - smooth(a - 26.0, *a, z) * (1.0 - smooth(*b, b + 26.0, z))))
        };
        let mut phase = 0.0f32;
        let mut h = vec![0.0f64];
        let mut last = slope.at(slope.z0);
        for z in slope.z0 as i32 + 1..=slope.z1() as i32 {
            let z = z as f32;
            phase += std::f32::consts::TAU / (92.0 * (1.0 + 0.27 * (z * 0.0131 + 1.0).sin()));
            let g = (slope.at(z) + size * open(z) * phase.sin()) * (1.0 + route.x.slope(z).powi(2)).sqrt();
            h.push(h[h.len() - 1] - 0.5 * (g + last) as f64);
            last = g;
        }
        let base = h[(z0 + len - slope.z0) as usize];
        let profile = Table { z0: slope.z0, v: h.iter().map(|v| (v - base) as f32 + s.foot).collect() };

        let mut l = Layout {
            route,
            profile,
            trails: vec![],
            stream: Trail { x: Table { z0: 9.0e5, v: vec![0.0; 4] }, half: 0.0 },
            kickers: vec![],
            houses: s.houses,
            lift: (vec2(9.0e5, 0.0), vec2(9.0e5, 1.0)),
            bridge_z: 9.0e5,
            street: Street { lamps: (z0, z0), step: 14.0, side: 4.0, yard: (z0, z0), finish: z0 + len, on_at: (ALWAYS, ALWAYS) },
        };
        // Houses in the sketch are given in the same measures as the props.
        for h in &mut l.houses {
            let (z, off) = (z0 + h.pos.y, h.pos.x);
            (h.pos, h.yaw) = (point(&l.route, z, off), h.yaw + l.route.x.slope(z).atan());
        }
        Self {
            id: s.id, z0, len, l, bumps, rails, items,
            checkpoints: s.checkpoints.to_vec(), fire: s.fire, lights: s.lights.to_vec(), hints: s.hints, places: s.places.to_vec(),
        }
    }
    /// A point offset from the axis; `d` is metres from the start.
    pub fn at(&self, d: f32, off: f32) -> Vec2 {
        point(&self.l.route, self.z0 + d, off)
    }
    pub fn yaw(&self, z: f32) -> f32 {
        self.l.route.x.slope(z).atan()
    }
    /// The sum of the bumps at a point given in axis measures.
    pub fn bump(&self, z: f32, (d, zc, l2): (f32, f32, f32)) -> f32 {
        self.bumps.iter().filter(|b| (z - b.z).abs() < 90.0).map(|b| b.at(d, (zc - b.z) * l2)).sum()
    }
    pub fn window(&self) -> (Vec2, Vec2) {
        (vec2(-SIDE, self.z0 - BEHIND), vec2(SIDE, self.z0 + self.len + AHEAD))
    }
    /// The place is free of the level's props.
    pub fn clear(&self, p: Vec2, r: f32) -> bool {
        let far = |z: f32, off: f32, own: f32| (z - p.y).abs() > 40.0 || point(&self.l.route, z, off).distance(p) > own + r;
        self.items.iter().all(|i| far(i.z, i.off, footprint(i.kind) * i.scale.max(1.0))) && self.rails.iter().all(|t| far(t.z + 0.5 * t.len, t.off, 0.5 * t.len + 4.0))
    }
    pub fn jumps(&self, w: &World) -> Vec<Jump> {
        let own: Vec<Kicker> = self
            .bumps
            .iter()
            .filter(|b| b.half > 3.0 && b.h > 0.9 && matches!(b.shape, Shape::Kick { .. } | Shape::Drop { .. }))
            .map(|b| Kicker { axis: 0, z: b.z, offset: b.off, height: b.h, half_width: b.half })
            .collect();
        crate::lips(&self.l, &own, w)
    }
}
fn point(t: &Trail, z: f32, off: f32) -> Vec2 {
    let s = t.x.slope(z);
    vec2(t.x.at(z), z) + vec2(1.0, -s) * (off / (1.0 + s * s).sqrt())
}

/// What makes one mountain different from another.
pub trait Mountain: Sync {
    fn course(&self) -> &Course;
    /// The broad shape inside the window.
    fn shape(&self, p: Vec2) -> f32;
    /// The mountain beyond the grid window.
    fn body(&self, p: Vec2) -> f32;
    /// The broad shape with all its detail: exactly what you ride on.
    fn height(&self, p: Vec2) -> f32;
    /// Snow, rock and ice. `sky` is already computed from the terrain.
    fn surface(&self, near: &Grid<f32>, p: Vec2, sky: f32) -> Surface;
    /// Rocks, trees and everything that stands in the world without the level.
    fn dress(&self, b: &mut Build);
    /// A correction to the baked light where props rather than terrain block it: (sun horizon, share of sky).
    fn shade(&self, _p: Vec2, sun: f32, sky: f32) -> (f32, f32) {
        (sun, sky)
    }
}

/// Builds the whole level.
pub fn build(m: &dyn Mountain) -> Level {
    let c = m.course();
    let l = &c.l;
    let (lo, hi) = c.window();
    let mut far = far::generate(&far::Home { origin: FAR_ORIGIN, lo, hi, shape: &|p| m.shape(p), body: Some(&|p| m.body(p)) });
    let far_sun_horizon = bake::sun_far(&far);
    let near = near_grid(lo, hi, &far, |p| pad(l, p, m));
    let route = route(l, &near, c.z0, l.finish());

    let mut b = Build { l, near: &near, out: Scatter::default(), r: Rng(0x5eed) };
    b.houses();
    m.dress(&mut b);
    let mut things = b.out;
    let Built { mut data, colliders } = stage(c, &near, &route);
    things.colliders.extend(colliders);
    things.lamps.extend(data.stage_lamps.iter().copied());
    sink(&mut far, &near);

    let mut sun_horizon = bake::sun_near(&near, &far, &things.trees);
    let mut sky = bake::sky(&near, &things.trees, &l.houses);
    let (w, origin, cell) = (sun_horizon.w, sun_horizon.origin, sun_horizon.cell);
    sun_horizon.data.par_iter_mut().enumerate().for_each(|(k, v)| *v = m.shade(origin + vec2((k % w) as f32, (k / w) as f32) * cell, *v, 0.0).0);
    let (w, origin, cell) = (sky.w, sky.origin, sky.cell);
    sky.data.par_iter_mut().enumerate().for_each(|(k, v)| *v = m.shade(origin + vec2((k % w) as f32, (k / w) as f32) * cell, 0.0, *v).1);

    // The level's props get lamp light together with the ordinary ones: they join the shared list while it is
    // baked.
    let props = things.props.len();
    things.props.extend(data.stage.iter().map(|i| PropInstance { kind: PropKind::Stump, pos: i.pos, yaw: i.yaw, scale: i.scale, lamp_dir: Vec3::Y, lamp: 0.0 }));
    let lamp_map = bake::lamps(&near, &l.houses, &mut things);
    for (t, b) in data.stage.iter_mut().zip(things.props.drain(props..)) {
        (t.lamp_dir, t.lamp) = (b.lamp_dir, b.lamp);
    }
    things.lamps.sort_by(|a, b| a.pos.z.total_cmp(&b.pos.z));

    let surface = (0..near.data.len())
        .into_par_iter()
        .map(|k| {
            let p = near.node(k % near.w, k / near.w);
            m.surface(&near, p, sky.bilinear(p))
        })
        .collect();
    let surface = Grid { origin: near.origin, cell: near.cell, w: near.w, h: near.h, data: surface };
    let on = |p: Vec2| ground(&near, p);
    let landmarks = c.places.iter().map(|&(d, radius, n)| Landmark { pos: on(c.at(d, 0.0)), radius, name: crate::NAMES[n] }).collect();
    let (spawn, finish) = (on(c.at(0.0, 0.0)), on(l.finish()));
    let Scatter { trees, props, lamps, garlands, cables, smoke, colliders } = things;
    let world = World { near, surface, far, sun_horizon, far_sun_horizon, lamp_map, trees, props, lamps, garlands, cables, smoke, colliders, route, landmarks, spawn, spawn_yaw: c.yaw(c.z0), finish };
    Level { world, data }
}

/// Props and events from a finished world.
pub fn data(c: &Course, w: &World) -> LevelData {
    stage(c, &w.near, &w.route).data
}

/// A level pad under the houses.
fn pad(l: &Layout, p: Vec2, m: &dyn Mountain) -> f32 {
    l.houses.iter().fold(m.height(p), |h, house| {
        let d = house.distance(p);
        if d < 7.5 { crate::curve::mix(m.height(house.pos), h, smooth(1.2, 7.5, d)) } else { h }
    })
}

struct Built {
    data: LevelData,
    colliders: Vec<Collider>,
}

fn stage(c: &Course, near: &Grid<f32>, route: &[Vec3]) -> Built {
    use StageProp::*;
    let mut data = LevelData { id: c.id, goals: c.id.info().goals.to_vec(), ..Default::default() };
    let mut colliders = vec![];
    let progress = |d: f32| {
        let z = c.z0 + d;
        let i = route.partition_point(|p| p.z <= z).clamp(1, route.len() - 1);
        let (a, b) = (route[i - 1].z, route[i].z);
        ((i - 1) as f32 + ((z - a) / (b - a)).clamp(0.0, 1.0)) / (route.len() - 1) as f32
    };
    for spec in &c.rails {
        let (r, posts) = rail(spec, &c.l.route, near);
        data.rails.push(r);
        colliders.extend(posts);
    }

    // Checkpoint fires stand at the edge of the course, on alternating sides.
    let mut items = c.items.clone();
    for (i, &d) in c.checkpoints.iter().enumerate() {
        let pos = ground(near, c.at(d, 0.0));
        data.checkpoints.push(Checkpoint { pos, yaw: c.yaw(c.z0 + d), progress: progress(d) });
        items.push(Item { kind: Beacon, z: c.z0 + d + 2.0, off: if i % 2 == 0 { c.fire } else { -c.fire }, turn: 0.0, scale: 1.0 });
    }
    let mut lamp = |pos: Vec3, color: Vec3, intensity: f32| data.stage_lamps.push(Lamp { pos, color, intensity, on_at: ALWAYS });
    for i in &items {
        let (yaw, pos) = (c.yaw(i.z) + i.turn, ground(near, point(&c.l.route, i.z, i.off)));
        data.stage.push(StageInstance { kind: i.kind, pos, yaw, scale: i.scale, lamp_dir: Vec3::Y, lamp: 0.0 });
        let boxed = |at: Vec3, half: Vec3| Collider::Box { center: pos + rotate(yaw, at), half, yaw };
        match i.kind {
            Gate => {
                for side in [1.0f32, -1.0] {
                    let q = pos + rotate(yaw, vec3(side * GATE_HALF, 0.0, 0.0));
                    colliders.push(Collider::Cylinder { base: ground(near, vec2(q.x, q.z)), radius: GATE_POST, height: 5.0 });
                    lamp(pos + rotate(yaw, GATE_LAMP * vec3(side, 1.0, 1.0)), LANTERN, 12.0);
                }
            }
            Beacon => {
                colliders.push(Collider::Cylinder { base: pos, radius: BEACON_RADIUS, height: BEACON_FIRE });
                lamp(pos + Vec3::Y * BEACON_FIRE, FIRE, 26.0);
            }
            IceBlock => colliders.push(boxed(Vec3::Y * ICE.y * i.scale, ICE * i.scale)),
            Serac => colliders.push(Collider::Cylinder { base: pos, radius: SERAC.x * i.scale, height: SERAC.y * i.scale }),
            IceArch => {
                for side in [1.0f32, -1.0] {
                    colliders.push(boxed(vec3(side * (ARCH_PASS + 1.0), 0.5 * ARCH_TOP, 0.0), vec3(0.8, 0.5 * ARCH_TOP + 1.5, 0.5 * ARCH_LEN)));
                }
            }
            IceHole => {
                colliders.push(Collider::Cylinder { base: pos, radius: 0.75, height: 0.55 });
                lamp(pos + rotate(yaw, HOLE_LAMP), LANTERN, 15.0);
            }
            LogStack => colliders.push(boxed(Vec3::Y * STACK.y, STACK)),
            _ => {}
        }
    }

    data.events = c.hints.iter().map(|(d, phrase)| Event { at: progress(*d), kind: EventKind::Hint(*phrase) }).collect();

    // Above jumps a light lies on the flight arc at 16 m/s, at chest height.
    let mut lights: Vec<Vec3> = vec![];
    for b in c.bumps.iter().filter(|b| b.half > 3.0 && b.h > 0.9) {
        let Shape::Kick { run, .. } = b.shape else { continue };
        let lip = ground(near, point(&c.l.route, b.z, b.off));
        let s = c.l.route.x.slope(b.z);
        let fall = -c.l.profile.slope(b.z - 6.0) / (1.0 + s * s).sqrt() - 1.75 * b.h / run;
        let t = 0.8 * (5.0 + 2.6 * b.h);
        let p = point(&c.l.route, b.z + t, b.off);
        lights.push(vec3(p.x, (lip.y - fall * t - 9.81 * t * t / 512.0 + 1.25).max(ground(near, p).y + 1.2), p.y));
    }
    lights.extend(data.rails.iter().map(|r| r.points[r.points.len() / 2] + Vec3::Y * 0.95));
    lights.extend(c.lights.iter().map(|&(d, off, up)| ground(near, c.at(d, off)) + Vec3::Y * up));
    lights.sort_by(|a, b| a.z.total_cmp(&b.z));
    data.lights = lights;
    Built { data, colliders }
}
