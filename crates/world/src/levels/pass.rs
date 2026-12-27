//! The Pass: a saddle between two crests in a snowstorm. Lanterns and marker poles show the way, there is a hut
//! halfway, and the evening opens up at the bottom.
use super::course::{self, Course, Mountain, Sketch, kick};
use crate::Jump;
use crate::curve::{bell, mix, smax, smooth};
use crate::dims::*;
use crate::layout::House;
use crate::relief::vn;
use crate::scatter::{Build, Woods, rotate};
use crate::story::plan::{Item, RailSpec};
use core3d::grid::Grid;
use core3d::lang::{Text, t};
use core3d::level::*;
use core3d::noise::{Rng, hu};
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2, vec3};
use std::sync::OnceLock;

const LEN: f32 = 2000.0;
/// Where the sawmill begins on the story mountain: the same peaks around and the same sky above
/// them.
const Z0: f32 = -400.0;
const FOOT: f32 = 901.0;
/// The hut: metres from the start and offset.
const HUT: (f32, f32) = (985.0, 17.0);
/// Lanterns stand this many metres apart, now on the left, now on the right. Between them is a pair
/// of marker poles.
const STEP: f32 = 26.0;
const LAMP_SIDE: f32 = 11.6;
const POLE_SIDE: f32 = 9.2;

pub struct Pass {
    c: Course,
}

fn pass() -> &'static Pass {
    static P: OnceLock<Pass> = OnceLock::new();
    P.get_or_init(Pass::new)
}
pub fn build() -> Level {
    course::build(pass())
}
pub fn data(w: &World) -> LevelData {
    course::data(&pass().c, w)
}
pub fn jumps(w: &World) -> Vec<Jump> {
    pass().c.jumps(w)
}

const fn say(text: Text) -> Phrase {
    Phrase { text, short: None }
}
const HINTS: &[(f32, Phrase)] = &[
    (30.0, say(t("Держись фонарей, они доведут", "Follow the lanterns"))),
    (900.0, say(t("Хижина. Кто-то оставил свет", "A hut. Someone left a light on"))),
    (1575.0, say(t("Смотри, небо", "Look, the sky"))),
];

/// The lanterns in order: metres from the start and side. Where a rail takes the place, the lantern
/// stands opposite.
fn lanterns(c: &Course) -> impl Iterator<Item = (f32, f32)> + '_ {
    (0..).map(|i| (30.0 + STEP * i as f32, if i % 2 == 0 { 1.0 } else { -1.0 })).take_while(|l| l.0 < LEN - 25.0).map(|(d, side)| {
        let taken = c.rails.iter().any(|r| r.off * side > 0.0 && (r.z - c.z0 - 8.0..r.z - c.z0 + r.len + 14.0).contains(&d));
        (d, if taken { -side } else { side })
    })
}

impl Pass {
    fn new() -> Self {
        let log = |z: f32, off: f32, len: f32| RailSpec { kind: RailKind::Log, z, off, len, width: 0.50, top: [0.42, 0.46, 0.42] };
        let mut items: Vec<Item> = vec![];
        let mut d = 30.0 + 0.5 * STEP;
        while d < LEN - 30.0 {
            for side in [1.0, -1.0] {
                items.push(Item { kind: StageProp::Flag, z: d, off: side * POLE_SIDE, turn: 0.0, scale: 1.0 });
            }
            d += STEP;
        }
        Self {
            c: Course::new(Sketch {
                id: LevelId::Pass,
                z0: Z0,
                len: LEN,
                foot: FOOT,
                // The arcs are wide and calm: in a snowstorm the whole turn has to be visible. The jumps are on
                // the straights.
                route: &[
                    (0.0, 0.0), (130.0, 11.0), (270.0, -13.0), (410.0, 11.0), (540.0, -2.0), (640.0, 0.0), (760.0, 13.0), (880.0, -5.0), (985.0, -2.0), (1090.0, 9.0), (1205.0, -3.0), (1330.0, -14.0),
                    (1460.0, 10.0), (1590.0, 1.0), (1720.0, 0.0), (1850.0, 9.0), (2000.0, 0.0), (2400.0, 0.0),
                ],
                // The start is right on the saddle: behind it the slope falls into another valley. Past the finish
                // our own opens up ahead.
                slope: &[
                    (-6000.0, -0.10), (-1800.0, -0.24), (-700.0, -0.30), (-160.0, -0.10), (-40.0, 0.12), (30.0, 0.20), (110.0, 0.27), (300.0, 0.30), (500.0, 0.28), (548.0, 0.26), (610.0, 0.36), (720.0, 0.30),
                    (825.0, 0.26), (885.0, 0.35), (960.0, 0.24), (1030.0, 0.25), (1100.0, 0.30), (1168.0, 0.26), (1230.0, 0.36), (1400.0, 0.30), (1600.0, 0.27), (1645.0, 0.26), (1712.0, 0.42), (1800.0, 0.32),
                    (1900.0, 0.23), (2060.0, 0.20), (2384.0, 0.28), (3600.0, 0.22), (4800.0, 0.05), (6600.0, 0.0),
                ],
                wave: (0.032, 60.0, 1900.0),
                still: &[(HUT.0 - 30.0, HUT.0 + 20.0)],
                bumps: vec![kick(560.0, 0.0, 1.1, 7.0, 14.0), kick(840.0, 0.0, 1.3, 7.0, 14.5), kick(1182.0, 0.0, 1.2, 7.0, 14.0), kick(1660.0, 0.0, 2.3, 8.0, 18.0)],
                rails: vec![log(425.0, -6.6, 12.0), log(735.0, 6.6, 13.0), log(1375.0, -6.6, 13.0), log(1830.0, 6.6, 14.0)],
                items,
                houses: vec![House { kind: PropKind::CabinSmall, pos: vec2(HUT.1, HUT.0), yaw: 0.55, half: vec2(2.5, 3.0) }],
                checkpoints: &[269.0, 639.0, 939.0, 1439.0],
                fire: 9.6,
                lights: &[
                    (75.0, 0.0, 1.1), (165.0, 5.0, 1.1), (330.0, -5.0, 1.1), (505.0, 0.0, 1.1), (690.0, -4.0, 1.1), (985.0, 8.5, 1.1), (1075.0, -4.0, 1.1), (1300.0, 5.0, 1.1), (1520.0, -5.0, 1.1), (1780.0, -4.0, 1.1),
                    (1925.0, 0.0, 1.1),
                ],
                hints: HINTS,
                places: &[(40.0, 60.0, 32), (450.0, 70.0, 33), (HUT.0, 50.0, 34), (1700.0, 80.0, 35)],
            }),
        }
    }

    fn trail(&self, p: Vec2) -> (f32, f32, f32) {
        self.c.l.route.project(p.x, p.y)
    }

    /// Across: a gentle bed with crests at the sides. They part towards the end, sooner and further on the
    /// sunset side.
    fn cross(&self, u: f32, p: Vec2) -> f32 {
        let (a, d) = (u.abs(), p.y - Z0);
        let n = vn(vec2(p.y + 90.0 * (vn(p, 130.0, 13) - 0.5), u.signum() * 90.0), 190.0, 711);
        let n2 = vn(p, 95.0, 712);
        let open = if u < 0.0 { 0.96 * smooth(1080.0, 1640.0, d) } else { 0.72 * smooth(1300.0, 1950.0, d) };
        let e = a + 60.0 * (n - 0.5);
        let ridge = (135.0 + 50.0 * (n2 - 0.5)) * smooth(95.0, 390.0, e) - 0.42 * smax(a - 470.0, 0.0, 120.0);
        let slope = 4.0 * smooth(14.0, 80.0, a) - 0.05 * open * smax(a - 60.0, 0.0, 60.0);
        slope + (1.0 - open) * ridge
    }
}

impl Mountain for Pass {
    fn course(&self) -> &Course {
        &self.c
    }
    fn shape(&self, p: Vec2) -> f32 {
        let l = &self.c.l;
        let (u, s) = (p.x - l.route.x.at(p.y), l.route.x.slope(p.y));
        let near = 1.0 - smooth(18.0, 95.0, u.abs());
        let ze = p.y + (u * s / (1.0 + s * s)).clamp(-30.0, 30.0) * near;
        l.profile.at(ze) + self.cross(u, p)
    }
    fn body(&self, p: Vec2) -> f32 {
        let (lo, hi) = self.c.window();
        let a = (p.x.abs() - hi.x).max(lo.y - p.y).max(p.y - hi.y).max(0.0);
        let far = smooth(200.0, 1800.0, a);
        let warp = vec2(vn(p, 1500.0, 171), vn(p, 1500.0, 172)) - 0.5;
        let q = p + warp * vec2(900.0, 1500.0) * far + vec2(0.0, 0.45 * (p.x.abs() - hi.x).max(0.0) * far);
        let rib = 1.0 - (2.0 * vn(vec2(q.y + 0.6 * q.x.abs(), q.x.signum() * 700.0 + 0.25 * q.x), 1050.0, 173) - 1.0).abs();
        // The crests live at the sides of the saddle, and ahead there is only the valley.
        let ahead = smooth(hi.y + 100.0, hi.y + 1500.0, p.y);
        let side = if p.x > 0.0 { 0.20 } else { 0.32 };
        self.shape(vec2(q.x.clamp(-900.0, 900.0), q.y)) + far * (380.0 * (rib - 0.60)) * (1.0 - 0.8 * ahead) - side * smax(p.x.abs() - 900.0, 0.0, 400.0)
    }

    fn height(&self, p: Vec2) -> f32 {
        let m = self.trail(p);
        let (a, d) = (m.0.abs(), p.y - Z0);
        let flat = smooth(9.5, 30.0, a);
        let mut h = self.shape(p) - 0.7 * bell(m.0 / 13.0);
        h += flat * (3.4 * (vn(p, 42.0, 51) - 0.5) + 0.9 * (vn(p, 13.0, 52) - 0.5) + 0.25 * (vn(p, 5.6, 53) - 0.5));
        // Drifts: the wind of the pass has drawn the snow across the course in long spits.
        let q = vec2(0.94 * p.x + 0.34 * p.y, -0.34 * p.x + 0.94 * p.y);
        let dune = 1.0 - smax((2.0 * vn(vec2(q.x / 130.0, q.y / 38.0), 1.0, 721) - 1.0).abs(), 0.0, 0.22);
        h += 2.4 * (dune - 0.55) * smooth(15.0, 60.0, a) * (1.0 - smooth(1500.0, 1900.0, d));
        // Rocky ribs on the crests.
        let u = p.x - self.c.l.route.x.at(p.y);
        let wall = smooth(105.0, 230.0, a) * (1.0 - smooth(1250.0, 1700.0, d) * if u < 0.0 { 1.0 } else { 0.8 });
        if wall > 0.0 {
            let q = p + 26.0 * vec2(vn(p, 52.0, 76) - 0.5, vn(p, 52.0, 77) - 0.5) + 6.0 * vec2(vn(p, 17.0, 79) - 0.5, vn(p, 17.0, 80) - 0.5);
            let rib = 1.0 - (2.0 * vn(vec2(q.x / 78.0, q.y / 25.0), 1.0, 722) - 1.0).abs();
            let small = 1.0 - (2.0 * vn(vec2(q.x / 26.0, q.y / 11.0), 1.0, 723) - 1.0).abs();
            h += wall * smooth(0.28, 0.62, vn(p, 85.0, 724)) * (11.0 * rib * rib + 3.0 * small * rib - 4.0);
        }
        h + self.c.bump(p.y, m)
    }

    fn surface(&self, near: &Grid<f32>, p: Vec2, sky: f32) -> Surface {
        let (dx, zc, _) = self.trail(p);
        let (a, d) = (dx.abs(), zc - Z0);
        let slope = near.bspline(p).1.length();
        let rock = smooth(0.84, 1.20, slope + 0.42 * (vn(p, 9.0, 301) - 0.5) + 0.30 * (vn(p, 3.1, 302) - 0.5)) * smooth(40.0, 80.0, a);
        let rest = (1.0 - smooth(11.0, 28.0, d.min((LEN - d).abs()).abs())) * (1.0 - smooth(7.0, 12.0, a));
        // The snow by the hut is trampled.
        let yard = 0.5 * (1.0 - smooth(4.0, 9.0, self.c.l.houses[0].distance(p)));
        let packed = (0.26 * (1.0 - smooth(2.0, 9.0, a))).max(0.45 * rest).max(yard);
        let bump = near.bilinear(p + vec2(6.0, 0.0)) + near.bilinear(p - vec2(6.0, 0.0)) + near.bilinear(p + vec2(0.0, 6.0)) + near.bilinear(p - vec2(0.0, 6.0)) - 4.0 * near.bilinear(p);
        let deep = (0.62 + 0.10 * bump.clamp(-3.0, 3.0) + 0.32 * (vn(p, 27.0, 303) - 0.5)).clamp(0.12, 1.0);
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Surface { groomed: q(packed), powder: q(deep * (1.0 - 0.75 * packed) * (1.0 - rock)), rock: q(rock), sky: q(sky) }
    }

    fn dress(&self, b: &mut Build) {
        let c = &self.c;
        let post = |b: &mut Build, pole: Vec2, axis: Vec2| -> Vec3 {
            let n = (pole - axis).normalize();
            let yaw = (-n.y).atan2(n.x);
            let base = b.prop(PropKind::LampPost, pole - n * LAMP_POLE_OFFSET, yaw, 1.0);
            let foot = b.ground(pole);
            b.cylinder(foot, POST_RADIUS + 0.02, 3.2);
            let glass = base + Vec3::Y * LAMP_GLASS_HEIGHT;
            b.lamp(glass, vec3(1.0, 0.50, 0.17), 30.0);
            glass + rotate(yaw, GARLAND_ANCHOR)
        };
        for (d, side) in lanterns(c) {
            // The trail is wider where jumps land: riders leave an arc at an angle.
            let landing = c.bumps.iter().any(|b| b.off == 0.0 && (15.0..75.0).contains(&(d - (b.z - c.z0))));
            let pole = c.at(d, side * if landing { LAMP_SIDE + 3.0 } else { LAMP_SIDE });
            if c.l.houses.iter().all(|h| h.distance(pole) > 3.0) {
                post(b, pole, c.at(d, 0.0));
            }
        }
        // The hut's yard: two lamps and fairy lights between them, so that it can be seen from the
        // turn.
        let yard = [(HUT.0 - 15.0, 20.5), (HUT.0 - 12.0, 12.5)].map(|(d, off)| post(b, c.at(d, off), c.at(d + 8.0, off)));
        b.out.garlands.push(Garland { a: yard[0], b: yard[1], sag: 0.8, bulbs: 11 });

        // Rocks below the crests and a few boulders by the trail; the trail itself is empty.
        for k in 0..1500u32 {
            let mut r = Rng(hu(0x7a55 + k));
            let (d, off) = (r.range(-60.0, 1750.0), r.range(-300.0, 300.0));
            let p = c.at(d, off);
            let size = 0.4 + 2.4 * r.f().powi(4) + 0.5 * r.f();
            let line = 0.05 + 0.5 * smooth(100.0, 190.0, off.abs()) + 0.4 * smooth(0.60, 0.72, vn(p, 60.0, 201));
            if r.f() > line || off.abs() < 15.0 + size || !c.clear(p, size) || !b.free(p, size + 1.0) || c.l.houses.iter().any(|h| h.distance(p) < size + 6.0) {
                continue;
            }
            b.r = r;
            b.rock(p, size);
        }
        b.trees(self, vec2(-448.0, Z0 - 160.0));
    }
}

/// The forest: sparse low firs at the top, a grove sheltering the hut from the wind, denser trees
/// towards the valley.
impl Woods for Pass {
    fn corridor(&self, p: Vec2) -> f32 {
        self.trail(p).0.abs() - 12.5
    }
    fn density(&self, p: Vec2, c: f32) -> f32 {
        let d = p.y - Z0 + 80.0 * (vn(p, 120.0, 223) - 0.5);
        let grove = 0.62 * vn(p, 34.0, 221) + 0.38 * vn(p, 92.0, 222);
        let low = smooth(900.0, 1900.0, d);
        let hut = 0.5 * bell((p - self.c.at(HUT.0 + 14.0, HUT.1 + 12.0)).length() / 22.0);
        let side = 1.0 - 0.6 * smooth(70.0, 200.0, c);
        (0.42 * smooth(mix(0.52, 0.38, low), mix(0.64, 0.54, low), grove) * side * mix(0.7, 1.0, low)).max(hut) * mix(1.0, 0.3, smooth(330.0, 440.0, p.x.abs()))
    }
    fn height(&self, near: &Grid<f32>, p: Vec2, c: f32, r: &mut Rng) -> Option<f32> {
        if near.bspline(p).1.length() > 0.85 || !self.c.clear(p, 2.0) || self.c.l.houses.iter().any(|h| h.distance(p) < 3.6) {
            return None;
        }
        let low = smooth(700.0, 1900.0, p.y - Z0);
        let age = 0.45 * vn(p, 26.0, 231) + 0.55 * r.f();
        Some(mix(2.2 + 4.2 * age, 4.6 + 8.0 * age * age.sqrt(), low) * mix(0.75, 1.0, smooth(0.0, 18.0, c))).map(|t| t.max(1.6))
    }
    fn snow(&self, z: f32) -> f32 {
        mix(1.0, 0.84, smooth(Z0 + 900.0, Z0 + 1900.0, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core3d::atmosphere::Air;
    use core3d::ride::Ride;

    /// There are no steps or pits along the axis apart from the lips of jumps.
    #[test]
    fn trail_is_smooth() {
        let g = pass();
        let mut last: Option<f32> = None;
        for d in 0..2000 {
            let d = d as f32;
            if g.c.bumps.iter().any(|b| b.half > 3.0 && (b.z - Z0 - 22.0..b.z - Z0 + 14.0).contains(&d)) {
                last = None;
                continue;
            }
            let h = Mountain::height(g, g.c.at(d, 0.0));
            if let Some(was) = last {
                assert!((0.05..0.55).contains(&(was - h)), "{d}: {:.2} m over a metre", was - h);
            }
            last = Some(h);
        }
    }

    /// Wherever the rider is, a lantern ahead and the nearest marker poles on both sides are visible in
    /// the strongest gust.
    #[test]
    fn the_next_light_is_always_in_sight() {
        let c = &pass().c;
        let lamps: Vec<f32> = lanterns(c).map(|l| l.0).collect();
        assert!(lamps.windows(2).all(|w| w[1] - w[0] < 27.0) && lamps[0] < 31.0);
        let ride = Ride::new(LevelId::Pass, Character::Snowboarder);
        for d in 0..1960 {
            let d = d as f32;
            let storm = ride.now(ride.storm(d / LEN));
            let fog = (0..200).map(|i| Air::new(&storm, 0.0, i as f32 * 0.1, false).fog).fold(0.0, f32::max);
            let lamp = lamps.iter().find(|l| **l > d + 6.0).copied().unwrap_or(LEN - 13.0);
            let seen = (-fog * (lamp - d)).exp();
            assert!(seen > 0.50, "{d}: {:.0} m to the lantern, visible {seen:.2}", lamp - d);
            // A second and a half of riding at full speed.
            assert!((-fog * 40.0).exp() > 0.48, "{d}: an obstacle is visible at {:.2}", (-fog * 40.0).exp());
        }
    }
}
