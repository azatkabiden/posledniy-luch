//! The Evening Park below the slope: three lines side by side. A calm one in the middle, jumps on the left, rails on
//! the right. They meet in the clearings.
use super::course::{self, Course, Mountain, Sketch, kick};
use crate::Jump;
use crate::curve::{mix, smax, smooth};
use crate::dims::*;
use crate::layout::House;
use crate::relief::vn;
use crate::scatter::{Build, Woods, rotate};
use crate::story::plan::{Bump, Item, RailSpec};
use core3d::grid::Grid;
use core3d::lang::{Text, t};
use core3d::level::*;
use core3d::noise::Rng;
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

const LEN: f32 = 2000.0;
/// The park lies where the village is: the same valley, the same peaks around it.
const Z0: f32 = 1600.0;
const FOOT: f32 = -24.0;
/// The strip groomed for all three lines, and the rows of lamps between them.
const WIDE: f32 = 26.0;
const ROW: f32 = 10.5;
const LAMP_STEP: f32 = 26.0;
/// Stretches where the lines run apart. Between them are clearings: no lamps in the middle there,
/// and that is where you change lines.
const PARTS: [(f32, f32); 3] = [(190.0, 600.0), (790.0, 1190.0), (1380.0, 1720.0)];
/// Jumps: place and height. They grow from stretch to stretch. After a jump the slope is steeper on
/// every line: rails begin at least 20 m beyond it, otherwise the ramp would throw the rider clean
/// over them.
const JUMPS: [(f32, f32); 8] = [(238.0, 1.0), (390.0, 1.2), (530.0, 1.3), (845.0, 1.5), (1005.0, 1.7), (1155.0, 1.5), (1443.0, 2.0), (1655.0, 2.5)];
const JUMP_SIDE: f32 = 20.0;
const RAIL_SIDE: f32 = -16.5;
/// Sheds by the edge: metres, offset, rotation.
const SHEDS: [(f32, f32, f32); 5] = [(182.0, 36.0, 0.25), (650.0, -36.0, -0.3), (745.0, 36.0, 0.35), (1285.0, -36.0, -0.2), (1335.0, 37.0, 0.3)];

pub struct Park {
    c: Course,
}

fn park() -> &'static Park {
    static P: OnceLock<Park> = OnceLock::new();
    P.get_or_init(Park::new)
}
pub fn build() -> Level {
    let mut l = course::build(park());
    thin(&mut l.data);
    l
}
pub fn data(w: &World) -> LevelData {
    let mut d = course::data(&park().c, w);
    thin(&mut d);
    d
}
pub fn jumps(w: &World) -> Vec<Jump> {
    park().c.jumps(w)
}
/// There are many rails here, and a light above each would be a garland rather than a find: every second
/// one keeps its light.
fn thin(d: &mut LevelData) {
    for r in d.rails.iter().skip(1).step_by(2) {
        let at = r.points[r.points.len() / 2];
        d.lights.retain(|l| (*l - at).with_y(0.0).length() > 0.1);
    }
}

const fn say(text: Text) -> Phrase {
    Phrase { text, short: None }
}
const HINTS: &[(f32, Phrase)] = &[
    (40.0, say(t("Слева прыжки, справа перила", "Jumps on the left, rails right"))),
    (655.0, say(t("Линии сходятся. Выбирай снова", "The lines meet. Pick again"))),
    (1800.0, say(t("Внизу костёр. Можно посидеть", "A fire below. Take a seat"))),
];

impl Park {
    fn new() -> Self {
        use RailKind::{Box, Log, Steel};
        use StageProp::*;
        let rail = |(kind, z, off, len): (RailKind, f32, f32, f32)| {
            let (width, top) = match kind {
                Steel => (0.08, [0.42, 0.60, 0.50]),
                Box => (0.60, [0.40, 0.48, 0.42]),
                _ => (0.50, [0.42, 0.50, 0.44]),
            };
            RailSpec { kind, z, off, len, width, top }
        };
        // The gap between neighbouring rails is 20–24 m: a second and a half of riding, so a combo
        // does not break.
        let rails = [
            (Box, 225.0, RAIL_SIDE, 10.0), (Log, 259.0, RAIL_SIDE, 12.0), (Steel, 291.0, RAIL_SIDE, 14.0), (Box, 327.0, RAIL_SIDE, 12.0),
            (Log, 445.0, RAIL_SIDE, 13.0), (Steel, 480.0, RAIL_SIDE, 16.0), (Box, 518.0, RAIL_SIDE, 14.0),
            // In the clearings a box and a log stand right by the middle: riders come to them from
            // any line.
            (Box, 688.0, 7.5, 12.0),
            (Steel, 830.0, RAIL_SIDE, 16.0), (Box, 868.0, RAIL_SIDE, 14.0), (Log, 905.0, RAIL_SIDE, 16.0), (Steel, 943.0, RAIL_SIDE, 18.0),
            (Log, 1062.0, RAIL_SIDE, 14.0), (Steel, 1098.0, RAIL_SIDE, 20.0),
            (Log, 1262.0, -7.5, 13.0),
            (Steel, 1420.0, RAIL_SIDE, 20.0), (Box, 1465.0, RAIL_SIDE, 14.0), (Steel, 1498.0, RAIL_SIDE, 24.0), (Log, 1610.0, RAIL_SIDE, 16.0), (Steel, 1649.0, RAIL_SIDE, 22.0),
        ]
        .map(rail);
        let mut items: Vec<Item> = vec![];
        let mut put = |kind, z, off, turn| items.push(Item { kind, z, off, turn, scale: 1.0 });
        for (d, off, turn) in SHEDS {
            put(SawmillShed, d, off, turn);
        }
        // Stacks at the start of each line: the wood is local, from the sawmill.
        for (d, off, turn) in [(200.0, -28.0, 0.2), (365.0, -29.0, -0.3), (570.0, 30.0, 0.2), (805.0, -28.5, 0.1), (975.0, -29.0, -0.2), (1190.0, 30.0, 0.3), (1395.0, -28.5, 0.2), (1570.0, -29.0, -0.1)] {
            put(LogStack, d, off, turn);
        }
        // Marker poles by the jumps: they show the edge.
        for (d, _) in JUMPS {
            for side in [-5.8, 5.8] {
                put(Flag, d, JUMP_SIDE + side, 0.0);
            }
        }
        let mut slope = vec![
            (-6000.0, 0.10), (-2600.0, 0.30), (-900.0, 0.34), (-160.0, 0.30), (-40.0, 0.18), (30.0, 0.20), (100.0, 0.25),
        ];
        // Gentler before a jump, steeper after it: the landing is always on a slope.
        for (d, h) in JUMPS {
            slope.extend([(d - 38.0, 0.215), (d - 6.0, 0.215), (d + 34.0, 0.29 + 0.035 * h), (d + 74.0, 0.25)]);
        }
        slope.extend([(1800.0, 0.21), (1860.0, 0.165), (1930.0, 0.135), (2010.0, 0.012), (2070.0, 0.0), (2140.0, -0.035), (2200.0, 0.02), (2390.0, 0.20), (3000.0, 0.24), (3300.0, 0.05), (4400.0, 0.0)]);
        Self {
            c: Course::new(Sketch {
                id: LevelId::Park,
                z0: Z0,
                len: LEN,
                foot: FOOT,
                // The arcs are longer than in the mountains: three lines at once lie on them.
                route: &[(0.0, 0.0), (180.0, 8.0), (400.0, -12.0), (690.0, 14.0), (980.0, -12.0), (1280.0, 14.0), (1560.0, -8.0), (1800.0, 4.0), (1960.0, 2.0), (2400.0, 2.0)],
                slope: &slope,
                wave: (0.02, 60.0, 1880.0),
                still: &[],
                // The side of a jump is short: it does not reach the bypass strip along the lamps.
                bumps: JUMPS.iter().map(|&(d, h)| Bump { fade: 2.5, ..kick(d, JUMP_SIDE, h, 4.0, 12.0 + 2.6 * h) }).collect(),
                rails: rails.to_vec(),
                items,
                houses: vec![
                    House { kind: PropKind::CabinLarge, pos: vec2(34.0, 1988.0), yaw: 1.15, half: vec2(4.0, 5.0) },
                    House { kind: PropKind::CabinSmall, pos: vec2(-33.0, 1972.0), yaw: -0.95, half: vec2(2.5, 3.0) },
                ],
                checkpoints: &[335.0, 720.0, 1240.0, 1765.0],
                fire: 9.0,
                // The calm line has lights of its own: one on the crest of each wave.
                lights: &[(130.0, 0.0, 1.1), (440.0, 2.0, 1.1), (930.0, -2.0, 1.1), (1110.0, 2.0, 1.1), (1530.0, -2.0, 1.1), (1870.0, 0.0, 1.1)],
                hints: HINTS,
                places: &[(160.0, 70.0, 36), (690.0, 70.0, 37), (1655.0, 70.0, 38), (LEN, 50.0, 39)],
            }),
        }
    }
    fn trail(&self, p: Vec2) -> (f32, f32, f32) {
        self.c.l.route.project(p.x, p.y)
    }
    /// The share of the place where the lines run apart.
    fn apart(d: f32) -> f32 {
        PARTS.iter().map(|&(a, b)| smooth(a, a + 40.0, d) * (1.0 - smooth(b - 40.0, b, d))).fold(0.0, f32::max)
    }
}

impl Mountain for Park {
    fn course(&self) -> &Course {
        &self.c
    }
    fn shape(&self, p: Vec2) -> f32 {
        let l = &self.c.l;
        let (u, s) = (p.x - l.route.x.at(p.y), l.route.x.slope(p.y));
        let a = u.abs();
        let near = 1.0 - smooth(30.0, 110.0, a);
        let ze = p.y + (u * s / (1.0 + s * s)).clamp(-30.0, 30.0) * near;
        let n = vn(vec2(p.y + 90.0 * (vn(p, 130.0, 13) - 0.5), u.signum() * 90.0), 190.0, 811);
        let open = 1.0 - 0.75 * smooth(Z0 + LEN + 20.0, Z0 + LEN + 360.0, p.y);
        l.profile.at(ze) + open * (0.05 * smax(a - 34.0, 0.0, 20.0) + (34.0 + 24.0 * (n - 0.5)) * smooth(110.0, 345.0, a) - 0.40 * smax(a - 760.0, 0.0, 200.0))
    }
    fn body(&self, p: Vec2) -> f32 {
        let (lo, hi) = self.c.window();
        let a = (p.x.abs() - hi.x).max(lo.y - p.y).max(0.0);
        let far = smooth(200.0, 1800.0, a);
        let warp = vec2(vn(p, 1500.0, 171), vn(p, 1500.0, 172)) - 0.5;
        let q = p + warp * vec2(900.0, 1700.0) * far + vec2(0.0, 0.55 * a * far);
        let rib = 1.0 - (2.0 * vn(vec2(q.y + 0.6 * q.x.abs(), q.x.signum() * 700.0 + 0.25 * q.x), 1050.0, 173) - 1.0).abs();
        let end = Z0 + LEN;
        self.shape(q) + far * (420.0 * (rib - 0.55) - 0.10 * a) - 900.0 * smooth(end + 300.0, end + 2200.0, p.y)
    }

    fn height(&self, p: Vec2) -> f32 {
        let m = self.trail(p);
        let (a, d) = (m.0.abs(), m.1 - Z0);
        let plaza = smooth(27.0, 60.0, (p - self.c.l.finish()).length());
        let mut h = self.shape(p);
        let off = smooth(WIDE + 3.0, WIDE + 22.0, a) * plaza;
        h += off * (2.4 * (vn(p, 38.0, 51) - 0.5) + 0.7 * (vn(p, 12.0, 52) - 0.5));
        // A snow bank along the edge: you ride up it like a wave. It rises and falls.
        let run = smooth(60.0, 140.0, d) * (1.0 - smooth(1780.0, 1880.0, d));
        h += run * (1.2 + 1.5 * vn(vec2(p.y, m.0.signum() * 50.0), 44.0, 821)) * smooth(WIDE - 1.0, WIDE + 10.0, a);
        // The calm line breathes: low waves that cannot launch you.
        let calm = Self::apart(d) * (1.0 - smooth(4.0, 8.5, a));
        h += 0.24 * calm * (TAU * d / 31.0).sin();
        // Level under the sheds.
        for (z, off, _) in SHEDS {
            let at = self.c.at(z, off);
            let r = at.distance(p);
            if r < 16.0 {
                h = mix(self.shape(at) + 0.9, h, smooth(4.5, 16.0, r));
            }
        }
        h + self.c.bump(p.y, m)
    }

    fn surface(&self, near: &Grid<f32>, p: Vec2, sky: f32) -> Surface {
        let (dx, zc, _) = self.trail(p);
        let (a, d) = (dx.abs(), zc - Z0);
        let end = 1.0 - smooth(LEN - 20.0, LEN + 5.0, d);
        let groomed = (smooth(4.0, 30.0, d) * end * (1.0 - smooth(WIDE - 0.4, WIDE + 0.8, a))).max(1.0 - smooth(24.0, 27.0, (p - self.c.l.finish() - vec2(0.0, 4.0)).length()));
        let yard = SHEDS.iter().map(|&(z, off, _)| 0.5 * (1.0 - smooth(6.0, 12.0, self.c.at(z, off).distance(p)))).fold(0.0, f32::max);
        let bump = near.bilinear(p + vec2(6.0, 0.0)) + near.bilinear(p - vec2(6.0, 0.0)) + near.bilinear(p + vec2(0.0, 6.0)) + near.bilinear(p - vec2(0.0, 6.0)) - 4.0 * near.bilinear(p);
        let deep = (0.62 + 0.10 * bump.clamp(-3.0, 3.0) + 0.35 * (vn(p, 27.0, 303) - 0.5)).clamp(0.12, 1.0);
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Surface { groomed: q(groomed.max(yard)), powder: q(deep * (1.0 - 0.95 * groomed) * (1.0 - 0.75 * yard)), rock: 0, sky: q(sky) }
    }

    fn dress(&self, b: &mut Build) {
        let c = &self.c;
        let warm = vec3(1.0, 0.50, 0.17);
        let post = |b: &mut Build, pole: Vec2, inner: Vec2, power: f32| -> Vec3 {
            let n = (pole - inner).normalize();
            let yaw = (-n.y).atan2(n.x);
            let base = b.prop(PropKind::LampPost, pole - n * LAMP_POLE_OFFSET, yaw, 1.0);
            let foot = b.ground(pole);
            b.cylinder(foot, POST_RADIUS + 0.02, 3.2);
            let glass = base + Vec3::Y * LAMP_GLASS_HEIGHT;
            b.lamp(glass, warm, power);
            glass + rotate(yaw, GARLAND_ANCHOR)
        };
        let string = |b: &mut Build, from: Vec3, to: Vec3, sag: f32| b.out.garlands.push(Garland { a: from, b: to, sag, bulbs: (1.15 * from.distance(to)) as u16 });
        // Two rows of lamps with fairy lights divide the lines. The glass faces outwards, to the rails and jumps,
        // where light is needed more.
        for (from, to) in PARTS {
            for side in [1.0f32, -1.0] {
                let mut last: Option<Vec3> = None;
                let n = ((to - from) / LAMP_STEP) as i32;
                for k in 0..=n {
                    let d = from + LAMP_STEP * k as f32;
                    let hook = post(b, c.at(d, side * ROW), c.at(d, side * (ROW + 5.0)), 18.0);
                    if let Some(a) = last {
                        string(b, a, hook, 0.9);
                    }
                    last = Some(hook);
                }
            }
        }
        // In the clearings the lamps step back to the edges and gather the lines into a circle of
        // light.
        for (from, to) in [(40.0, 170.0), (630.0, 770.0), (1220.0, 1360.0), (1750.0, 1950.0)] {
            for side in [1.0f32, -1.0] {
                // Clear of the outer lines: both the jumps and the way past the rails lead straight into a clearing.
                let wide = if from < 100.0 { 13.0 } else { 24.5 };
                let mut last: Option<Vec3> = None;
                let n = ((to - from) / LAMP_STEP) as i32;
                for k in 0..=n {
                    let d = from + LAMP_STEP * k as f32;
                    let hook = post(b, c.at(d, side * wide), c.at(d, 0.0), 20.0);
                    if let Some(a) = last {
                        string(b, a, hook, 1.0);
                    }
                    last = Some(hook);
                }
            }
        }
        // Every jump and every rail has its own lamp on the outer side: you see the feature before you
        // reach it.
        for (d, _) in JUMPS {
            post(b, c.at(d - 4.0, JUMP_SIDE + 7.0), c.at(d, 0.0), 24.0);
        }
        for r in c.rails.iter().filter(|r| r.off == RAIL_SIDE) {
            let d = r.z - Z0 + 0.35 * r.len;
            post(b, c.at(d, RAIL_SIDE - 6.5), c.at(d, 0.0), 24.0);
        }
        // Sheds: a lamp under the roof, a bench and a barrel beside it.
        for (d, off, turn) in SHEDS {
            let (p, yaw) = (c.at(d, off), c.yaw(Z0 + d) + turn);
            let base = b.ground(p);
            b.out.colliders.push(Collider::Box { center: base + Vec3::Y * SHED_EAVE * 0.5, half: vec3(SHED.x + 0.15, SHED_EAVE * 0.5, SHED.z - 0.45), yaw });
            b.lamp(base + Vec3::Y * SHED_LAMP, warm, 15.0);
            let inward = -off.signum();
            let world = |q: Vec3| { let r = rotate(yaw, q); p + vec2(r.x, r.z) };
            let bench = world(vec3(inward * 4.6, 0.0, 1.2));
            let turn = yaw + inward * -FRAC_PI_2;
            let at = b.prop(PropKind::Bench, bench, turn, 1.0);
            b.out.colliders.push(Collider::Box { center: at + Vec3::Y * 0.4, half: vec3(0.8, 0.4, 0.25), yaw: turn });
            let at = b.prop(PropKind::Barrel, world(vec3(inward * 3.7, 0.0, -2.6)), 0.0, 1.0);
            b.cylinder(at, 0.32, 0.9);
            let at = b.prop(PropKind::SkiRack, world(vec3(inward * 4.4, 0.0, -5.8)), turn, 1.0);
            b.out.colliders.push(Collider::Box { center: at + Vec3::Y * 0.6, half: vec3(0.9, 0.6, 0.25), yaw: turn });
        }
        for (d, off, k) in [(165.0, 29.5, 1.1), (668.0, -29.0, 1.0), (1318.0, 29.5, 1.15)] {
            let at = b.prop(PropKind::Snowman, c.at(d, off), if off > 0.0 { 1.0 } else { -1.0 }, k);
            b.cylinder(at, 0.55, 1.8);
        }
        b.plaza();
        b.trees(self, vec2(-448.0, Z0 - 160.0));
    }
}

/// The forest stands as a wall behind the snow bank: the park glows inside it like a room.
impl Woods for Park {
    fn corridor(&self, p: Vec2) -> f32 {
        let (dx, zc, _) = self.trail(p);
        // By the start the clearing is still narrow.
        dx.abs() - mix(17.0, WIDE + 12.0, smooth(30.0, 150.0, zc - Z0))
    }
    fn density(&self, p: Vec2, c: f32) -> f32 {
        let grove = 0.62 * vn(p, 34.0, 221) + 0.38 * vn(p, 92.0, 222);
        let clump = 0.62 * vn(p, 17.0, 224) + 0.38 * vn(p, 44.0, 225);
        let wall = 0.90 * mix(0.14, 1.0, smooth(0.30, 0.42, clump));
        let deep = mix(0.08, 0.40, smooth(0.40, 0.54, grove)) * mix(1.0, 0.45, smooth(50.0, 130.0, c)) * mix(1.0, 0.45, smooth(230.0, 390.0, p.x.abs()));
        // By the square the forest parts: the valley is visible below.
        let end = smooth(1880.0, 2010.0, p.y - Z0);
        mix(mix(wall, deep, smooth(13.0, 30.0, c)), 0.35 * smooth(0.50, 0.64, grove), end)
    }
    fn height(&self, near: &Grid<f32>, p: Vec2, c: f32, r: &mut Rng) -> Option<f32> {
        let l = &self.c.l;
        if near.bspline(p).1.length() > 0.95 || !self.c.clear(p, 1.6) || (p - l.finish()).length() < 33.0 || l.houses.iter().any(|h| h.distance(p) < 3.6) {
            return None;
        }
        let age = 0.45 * vn(p, 26.0, 231) + 0.55 * r.f();
        let mut tall = mix(8.4 + 7.2 * age * age.sqrt(), 5.0 + 7.5 * age * age.sqrt(), smooth(10.0, 40.0, c));
        if r.f() < 0.16 {
            tall *= r.range(0.25, 0.5);
        }
        Some(tall.max(1.6))
    }
    fn snow(&self, _z: f32) -> f32 {
        0.82
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The calm line passes everything by: no side of a jump, no posts and no ramps on it.
    #[test]
    fn the_calm_line_stays_free() {
        let c = &park().c;
        for b in &c.bumps {
            assert!(b.off.abs() - b.half > 5.0, "the bump at {:.0} m reaches into the middle", b.z - Z0);
        }
        assert!(c.bumps.iter().filter(|b| b.off == JUMP_SIDE).all(|b| b.off - b.half - b.fade > ROW + 2.5));
        assert!(c.items.iter().filter(|i| i.kind != StageProp::Gate).all(|i| i.off.abs() > 9.0));
        // The gap between rails of one group: the pause on the snow is shorter than the one that breaks a
        // combo (1.8 s at 14 m/s).
        let line: Vec<_> = c.rails.iter().filter(|r| r.off == RAIL_SIDE).collect();
        let gaps: Vec<f32> = line.windows(2).map(|r| r[1].z - r[0].z - r[0].len).collect();
        assert!(gaps.iter().filter(|g| (18.0..25.2).contains(*g)).count() >= 11 && gaps.iter().all(|g| *g >= 18.0), "{gaps:?}");
    }

    /// The calm line rolls along by itself and never scares, and there is a slope below every jump.
    #[test]
    fn lines_keep_rolling() {
        let g = park();
        let fall = |d: f32, off: f32| Mountain::height(g, g.c.at(d, off)) - Mountain::height(g, g.c.at(d + 1.0, off));
        for d in 0..1905 {
            let v = fall(d as f32, 0.0);
            assert!((0.09..0.45).contains(&v), "{d}: {v:.2} m over a metre");
        }
        for (z, h) in JUMPS {
            for t in 12..50 {
                let v = fall(z + t as f32, JUMP_SIDE);
                assert!(v > 0.12, "jump {z}, height {h}: after {t} m, {v:.2} m over a metre");
            }
        }
    }
}
