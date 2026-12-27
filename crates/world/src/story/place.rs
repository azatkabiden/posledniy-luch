//! Forest, rocks, small things and snow properties on the story mountain. Randomness is tied to the
//! place, not to the order, so at the seam between levels both windows show the same thing.
use super::plan::{LAST, END, LEN, PISTE, Plan, STREET, start};
use super::relief::{Slope, weights};
use crate::curve::{bell, mix, smooth};
use crate::dims::*;
use crate::layout::Layout;
use crate::relief::vn;
use crate::scatter::{Build, Scatter, Woods, sun_lanes};
use core3d::grid::Grid;
use core3d::noise::{Rng, hu};
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

/// The origin of the shared numbering of seeding cells.
const BASE: Vec2 = Vec2::new(-448.0, -6560.0);

/// Lamps of the sawmill: (metres from the level's start, offset). The first lamps of the whole
/// descent.
const YARD_LAMPS: &[(f32, f32)] = &[
    (150.0, -14.0), (235.0, 15.0), (300.0, -15.5), (380.0, 15.5), (455.0, -15.5), (535.0, 15.5), (600.0, -16.0), (700.0, 9.5), (765.0, 7.0), (835.0, -7.0), (900.0, 6.5), (960.0, -15.0),
    (1040.0, 15.5), (1120.0, -14.0), (1235.0, 9.5), (1325.0, -13.0), (1375.0, 13.0), (1450.0, -15.0), (1540.0, 15.0), (1620.0, -15.0), (1690.0, 14.0), (1850.0, -9.0), (1935.0, 9.5),
];

impl Slope {
    fn wooded(&self, z: f32) -> f32 {
        let upper = smooth(start(1) - 130.0, start(1) + 50.0, z) * (1.0 - smooth(start(2) + 60.0, start(2) + 250.0, z));
        let lower = smooth(start(3) - 300.0, start(3) - 60.0, z);
        upper.max(lower)
    }
}

impl Woods for Slope {
    fn corridor(&self, p: Vec2) -> f32 {
        self.plan.corridor(p)
    }
    fn density(&self, p: Vec2, c: f32) -> f32 {
        let z = p.y;
        let a = (p.x - self.plan.l.route.x.at(z)).abs();
        let grove = 0.62 * vn(p, 34.0, 221) + 0.38 * vn(p, 92.0, 222);
        let up = z + 70.0 * (vn(p, 120.0, 223) - 0.5);
        let wood = self.wooded(up);
        // Groves and loners before the forest, sparse firs on the rocks of the couloir.
        let lone = 0.50 * smooth(0.52, 0.62, grove) * smooth(start(1) - 420.0, start(1) - 120.0, up) * (1.0 - smooth(start(2) + 100.0, start(2) + 330.0, up))
            + 0.30 * smooth(0.55, 0.66, grove) * smooth(start(3) - 480.0, start(3) - 300.0, up)
            + 0.016 * weights(z)[2];
        let clump = 0.62 * vn(p, 17.0, 224) + 0.38 * vn(p, 44.0, 225);
        // The sun shines only in the upper forest; after that it is evening, and the wall is solid.
        let lanes = if z < start(2) + 300.0 { sun_lanes(p, c, |q| self.plan.corridor(q)) } else { 1.0 };
        let wall = 0.92 * mix(0.14, 1.0, smooth(0.30, 0.40, clump)) * lanes;
        let deep = mix(0.08, 0.40, smooth(0.40, 0.54, grove)) * mix(1.0, 0.42, smooth(50.0, 120.0, c)) * mix(1.0, 0.45, smooth(230.0, 390.0, p.x.abs()));
        let forest = mix(wall, deep, smooth(15.0, 34.0, c));
        let out = smooth(140.0, 390.0, p.x.abs());
        let t = mix(0.52, mix(0.30, 0.57, out), smooth(48.0, 120.0, a));
        // There are no trees beyond the edge of the grid, so the forest thins out towards it by
        // itself.
        let forest = forest * mix(1.0, 0.16, smooth(300.0, 440.0, p.x.abs()) * (1.0 - smooth(start(2), start(3), z)));
        let village = 0.42 * smooth(t, t + 0.17, grove);
        mix(mix(lone, forest, wood), village, smooth(start(LAST) + 200.0, start(LAST) + 460.0, z))
    }
    fn height(&self, near: &Grid<f32>, p: Vec2, c: f32, r: &mut Rng) -> Option<f32> {
        let (plan, l) = (&self.plan, &self.plan.l);
        let house = if p.y > start(LAST) { l.houses.iter().map(|h| h.distance(p)).fold(f32::MAX, f32::min) } else { f32::MAX };
        if house < 3.2 || p.y > start(LAST) && (l.lift_distance(p) < 6.5 || (p - l.finish()).length() < 31.0) || near.bspline(p).1.length() > 0.95 {
            return None;
        }
        let taken = |z: f32, off: f32, r: f32| (p.y - z).abs() < r + 12.0 && (plan.point(z, off) - p).length() < r;
        if plan.fallers.iter().any(|f| taken(f.z, f.off * f.side, 3.4)) || plan.roofs.iter().any(|f| taken(f.z, f.off, SHED.z + 3.5)) {
            return None;
        }
        if plan.items.iter().any(|i| taken(i.z, i.off, footprint(i.kind) + 1.6)) {
            return None;
        }
        let village = smooth(start(LAST) + 200.0, start(LAST) + 460.0, p.y);
        let age = 0.45 * vn(p, 26.0, 231) + 0.55 * r.f();
        let wall = (1.0 - smooth(10.0, 40.0, c)) * (1.0 - village);
        let edge = smooth(0.0, 24.0, c.min(house * 1.5));
        let mut tall = mix(mix(3.6, 6.6, edge) + mix(5.0, 8.5, edge) * age * age.sqrt(), 8.6 + 8.2 * age * age.sqrt(), wall);
        if r.f() < 0.16 {
            tall *= r.range(0.22, 0.5);
        }
        // At the forest boundary and on rocks the trees are low.
        tall *= mix(0.55, 1.0, self.wooded(p.y));
        Some(tall.clamp(1.6, 15.9))
    }
    fn snow(&self, z: f32) -> f32 {
        mix(0.95, 0.66, smooth(start(1), start(LAST), z))
    }
}

/// The radius a level's prop keeps clear of trees.
pub fn footprint(kind: core3d::level::StageProp) -> f32 {
    use core3d::level::StageProp::*;
    match kind {
        SawmillHall => 11.0,
        SawmillShed | RopeBridge => 6.5,
        Den => 5.0,
        Gate => 6.0,
        Groomer | LogStack => 3.6,
        Beacon | Sleigh | Snowgun => 2.2,
        IceBlock => 1.8,
        IceArch => 9.0,
        Serac => 3.0,
        IceHole => 2.0,
        Flag | KickerLip | RollingLog => 0.8,
    }
}

/// The random generator for a cell: the same whichever level looks at it.
fn cells(near: &Grid<f32>, step: f32, salt: u32) -> impl Iterator<Item = (Vec2, Rng)> {
    let (lo, hi) = (((near.origin - BASE) / step).ceil(), ((near.origin + near.size() - BASE) / step).floor());
    (lo.y as i32..hi.y as i32).flat_map(move |j| (lo.x as i32..hi.x as i32).map(move |i| (i, j))).map(move |(i, j)| {
        let mut r = Rng(hu((i as u32).wrapping_mul(0x9e37_79b1) ^ hu((j as u32).wrapping_add(salt))));
        (BASE + (vec2(i as f32, j as f32) + vec2(r.f(), r.f())) * step, r)
    })
}

pub fn scatter(s: &Slope, near: &Grid<f32>) -> Scatter {
    let (plan, l) = (&s.plan, &s.plan.l);
    let mut b = Build { l, near, out: Scatter::default(), r: Rng(0x5eed) };
    let village = near.origin.y > start(LAST) - LEN * 0.5;
    if village {
        b.street();
        b.houses();
        b.plaza();
        b.lift();
    }
    let inside = |p: Vec2| (p - near.origin).min(near.origin + near.size() - p).min_element() > 8.0;
    for &(d, off) in YARD_LAMPS {
        let z = start(3) + d;
        let pole = plan.point(z, off);
        if inside(pole) {
            let n = (pole - plan.point(z, 0.0)).normalize();
            let yaw = (-n.y).atan2(n.x);
            let base = b.prop(PropKind::LampPost, pole - n * LAMP_POLE_OFFSET, yaw, 1.0);
            let foot = b.ground(pole);
            b.cylinder(foot, POST_RADIUS + 0.02, 3.2);
            b.out.lamps.push(Lamp { pos: base + Vec3::Y * LAMP_GLASS_HEIGHT, color: vec3(1.0, 0.50, 0.17), intensity: 19.0, on_at: mix(0.632, 0.775, d / LEN) });
        }
    }
    rests(&mut b, plan, &inside);
    gates(&mut b, plan, &inside);
    rocks(&mut b, s);
    b.trees(s, BASE);
    litter(&mut b, s);
    b.out
}

/// A resting place at the border between levels: a bench and a woodpile opposite the fire.
fn rests(b: &mut Build, plan: &Plan, inside: &dyn Fn(Vec2) -> bool) {
    for k in 1..5 {
        let z = start(k);
        let yaw = plan.yaw(z);
        for (kind, dz, off, turn, half) in [(PropKind::Bench, -2.6, 9.4, PI * 0.5 + 0.5, vec3(0.8, 0.4, 0.25)), (PropKind::WoodPile, 3.2, 9.8, PI * 0.5, vec3(1.0, 0.55, 0.45)), (PropKind::TrailSign, 6.0, -8.0, 0.3, Vec3::ZERO)] {
            let p = plan.point(z + dz, off);
            if inside(p) {
                let at = b.prop(kind, p, yaw + turn, 1.0);
                if half == Vec3::ZERO {
                    b.cylinder(at, 0.09, 2.0);
                } else {
                    b.out.colliders.push(Collider::Box { center: at + Vec3::Y * half.y, half, yaw: yaw + turn });
                }
            }
        }
    }
    // Signposts at the forks.
    for (k, d, off) in [(1, 690.0, 7.6), (1, 1196.0, -7.6), (3, 1322.0, 9.0)] {
        let p = plan.point(start(k) + d, off);
        if inside(p) {
            let at = b.prop(PropKind::TrailSign, p, plan.yaw(start(k) + d) + 0.35 * off.signum(), 1.0);
            b.cylinder(at, 0.09, 2.0);
        }
    }
}

/// The rock gates of the couloir: a pair of huge rocks each, with fragments at the foot.
fn gates(b: &mut Build, plan: &Plan, inside: &dyn Fn(Vec2) -> bool) {
    for (i, d) in [335.0f32, 850.0, 1345.0].into_iter().enumerate() {
        for side in [1.0f32, -1.0] {
            let z = start(2) + d;
            for (dz, size, back) in [(0.0, 5.6, 0.86), (8.5, 3.6, 1.0), (-7.0, 2.6, 1.1), (14.5, 1.8, 1.2)] {
                let p = plan.point(z + dz, side * (plan.half(z + dz, side) + size * back));
                if inside(p) {
                    b.r = Rng(hu(i as u32 * 97 + (dz as i32 + 40) as u32 * 13 + (side > 0.0) as u32));
                    b.rock(p, size);
                }
            }
        }
    }
}

fn rocks(b: &mut Build, s: &Slope) {
    let l: &Layout = b.l;
    for (p, mut r) in cells(b.near, 9.0, 0x40c5) {
        let (z, pick) = (p.y, r.f());
        if pick > 0.62 {
            continue;
        }
        let w = weights(z);
        let g = b.near.bspline(p).1.length();
        let a = (p.x - l.route.x.at(z)).abs();
        let c = s.plan.corridor(p);
        let rim = smooth(215.0, 290.0, a) + smooth(0.6, 0.9, g);
        let weight = w[0] * (0.012 + 0.22 * rim) + (w[1] + w[3]) * 0.16 * smooth(0.60, 0.76, vn(p, 60.0, 201)) + w[2] * (0.34 * bell((c - 6.0) / 7.0) + 0.05);
        let size = 0.5 + 2.7 * r.f().powi(3) * mix(0.4, 1.0, w[0] + w[2]);
        if pick > weight || c < size + 1.5 || g > 1.5 || (z > start(LAST) && l.lift_distance(p) < 5.0) || !b.free(p, size) || near_stage(&s.plan, p, size) {
            continue;
        }
        b.r = r;
        b.rock(p, size);
    }
}

fn near_stage(plan: &Plan, p: Vec2, r: f32) -> bool {
    plan.items.iter().any(|i| (i.z - p.y).abs() < 30.0 && (plan.point(i.z, i.off) - p).length() < footprint(i.kind) + r)
        || plan.roofs.iter().any(|i| (i.z - p.y).abs() < 30.0 && (plan.point(i.z, i.off) - p).length() < SHED.z + 2.0 + r)
        || plan.fallers.iter().any(|f| (f.z - p.y).abs() < 16.0 && (plan.point(f.z, f.off * f.side) - p).length() < 3.0 + r)
}

/// Deadwood and stumps by the edge of the clearings.
fn litter(b: &mut Build, s: &Slope) {
    let l: &Layout = b.l;
    let mut found = vec![];
    for (p, mut r) in cells(b.near, 13.0, 0x109) {
        let c = s.plan.corridor(p);
        let log = r.f() < 0.4;
        let mill = weights(p.y)[3];
        if r.f() > (0.24 + 0.45 * mill) * s.wooded(p.y) || c < if log { 4.4 } else { 1.0 } || c > 24.0 || p.y > END - 1500.0 || l.lift_distance(p) < 5.0 {
            continue;
        }
        found.push((p, log, r));
    }
    for (p, log, mut r) in found {
        let near_tree = b.out.trees.iter().any(|t| (vec2(t.pos.x, t.pos.z) - p).length() < if log { 2.9 } else { 1.2 });
        if near_tree || !b.free(p, 2.0) || near_stage(&s.plan, p, 2.0) {
            continue;
        }
        if log {
            let yaw = r.range(-0.6, 0.6);
            let at = b.prop(PropKind::FallenLog, p, yaw, 1.0);
            b.out.colliders.push(Collider::Box { center: at + Vec3::Y * LOG_RADIUS, half: vec3(LOG_HALF_LEN, LOG_RADIUS, LOG_RADIUS), yaw });
        } else {
            let k = r.range(0.8, 1.3);
            let at = b.prop(PropKind::Stump, p, r.f() * TAU, k);
            b.cylinder(at, 0.24 * k, 0.42 * k);
        }
    }
}

pub fn surface(s: &Slope, near: &Grid<f32>, sky: &Grid<f32>) -> Grid<Surface> {
    let l = &s.plan.l;
    let fin = l.finish();
    let data = (0..near.data.len())
        .into_par_iter()
        .map(|k| {
            let p = near.node(k % near.w, k / near.w);
            let (d, ..) = l.route.project(p.x, p.y);
            let a = d.abs();
            let w = weights(p.y);
            let slope = near.bspline(p).1.length();
            let street = smooth(STREET.lamps.0 - 70.0, STREET.lamps.0 - 10.0, p.y) * (1.0 - smooth(END - 20.0, END + 5.0, p.y));
            let groomed = (street * (1.0 - smooth(PISTE - 0.2, PISTE + 0.7, a))).max(1.0 - smooth(24.0, 27.0, (p - fin - vec2(0.0, 4.0)).length()));
            let mut packed = 0.45 * s.rest(p);
            if p.y > start(LAST) {
                for h in &l.houses {
                    let q = h.local(p);
                    if q.x.abs() < 3.0 && q.y < -h.half.y && q.y > -h.half.y - 14.0 {
                        packed = packed.max(0.55 * (1.0 - smooth(0.5, 1.3, q.x.abs())) * smooth(-h.half.y - 14.0, -h.half.y - 9.0, q.y));
                    }
                }
            }
            for t in &l.trails {
                if t.covers(p.y) {
                    packed = packed.max(0.18 * (1.0 - smooth(2.0, 6.0, t.project(p.x, p.y).0.abs())));
                }
            }
            // In the sawmill's yards the snow is packed by hauled logs, in the forest there is a
            // worn track.
            packed = packed.max(0.42 * w[3] * (1.0 - smooth(9.0, 16.0, a))).max((0.20 * w[0] + 0.26 * w[1] + 0.12 * w[2]) * (1.0 - smooth(2.0, 9.0, a)));
            let rock = smooth(0.92, 1.30, slope + 0.42 * (vn(p, 9.0, 301) - 0.5) + 0.30 * (vn(p, 3.1, 302) - 0.5)) * smooth(-1.0, 7.0, s.plan.corridor(p).max(0.0) + island(&s.plan, d, p.y)) * (1.0 - w[4]);
            let bump = near.bilinear(p + vec2(6.0, 0.0)) + near.bilinear(p - vec2(6.0, 0.0)) + near.bilinear(p + vec2(0.0, 6.0)) + near.bilinear(p - vec2(0.0, 6.0)) - 4.0 * near.data[k];
            let deep = (0.62 + 0.10 * bump.clamp(-3.0, 3.0) + 0.35 * (vn(p, 27.0, 303) - 0.5)).clamp(0.12, 1.0);
            let powder = deep * (1.0 - 0.95 * groomed) * (1.0 - 0.75 * packed) * (1.0 - rock);
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            Surface { groomed: q(groomed.max(packed)), powder: q(powder), rock: q(rock), sky: q(sky.bilinear(p)) }
        })
        .collect();
    Grid { origin: near.origin, cell: near.cell, w: near.w, h: near.h, data }
}

/// The rock of the island stands inside the corridor but still has to be rock.
fn island(plan: &Plan, d: f32, z: f32) -> f32 {
    plan.islands.iter().map(|i| 9.0 * (1.0 - smooth(0.9, 1.6, vec2((d - i.off) / i.r, (z - i.z) / i.long).length()))).fold(0.0, f32::max)
}
