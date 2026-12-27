//! Спуск с факелами: ночная просека полого петляет через лес, выходит на белую поляну и кончается площадью с костром.
//!
//! Уклон вдвое меньше обычного: цепочка едет спокойно, и игроку незачем её обгонять. Ни прыжков, ни перил здесь нет.
use super::course::{self, Course, Mountain, Sketch};
use crate::Jump;
use crate::curve::{mix, smax, smooth};
use crate::layout::{House, Street};
use crate::relief::vn;
use crate::scatter::{Build, Woods};
use crate::story::stage::ALWAYS;
use core3d::grid::Grid;
use core3d::lang::t;
use core3d::level::*;
use core3d::noise::Rng;
use core3d::scene::*;
use glam::{Vec2, vec2};
use std::sync::OnceLock;

const LEN: f32 = 1700.0;
/// То же плечо хребта, что у ледника: над лесом стоят те же пики.
const Z0: f32 = -6400.0;
const FOOT: f32 = 2300.0;
/// Белая поляна: лес расступается, и вся цепочка видна сверху вместе с огнями деревни.
const MEADOW: (f32, f32) = (640.0, 940.0);
/// Откуда начинается деревня.
const VILLAGE: f32 = 1480.0;

pub struct Torchlight {
    c: Course,
}

fn torchlight() -> &'static Torchlight {
    static T: OnceLock<Torchlight> = OnceLock::new();
    T.get_or_init(Torchlight::new)
}
pub fn build() -> Level {
    course::build(torchlight())
}
pub fn data(w: &World) -> LevelData {
    course::data(&torchlight().c, w)
}
pub fn jumps(w: &World) -> Vec<Jump> {
    torchlight().c.jumps(w)
}

const HINTS: &[(f32, Phrase)] = &[(26.0, Phrase { text: t("Просто езжай за огнями", "Just follow the lights"), short: None })];

impl Torchlight {
    fn new() -> Self {
        use PropKind::*;
        let house = |kind, off: f32, d: f32, yaw: f32| House {
            kind,
            pos: vec2(off, d),
            yaw,
            half: match kind {
                CabinSmall => vec2(2.5, 3.0),
                CabinLarge => vec2(4.0, 5.0),
                _ => vec2(3.0, 5.0),
            },
        };
        let mut c = Course::new(Sketch {
            id: LevelId::Torchlight,
            z0: Z0,
            len: LEN,
            foot: FOOT,
            // Широкие петли: на каждой видно, как огни уходят за поворот.
            route: &[
                (0.0, 0.0), (120.0, 4.0), (290.0, -26.0), (470.0, 22.0), (640.0, -14.0), (800.0, 26.0), (960.0, 18.0), (1120.0, -24.0), (1290.0, 14.0), (1440.0, 0.0), (1560.0, 0.0), (LEN, 0.0), (2100.0, 0.0),
            ],
            slope: &[
                (-6000.0, -0.20), (-2600.0, -0.35), (-1500.0, 0.10), (-900.0, 0.45), (-200.0, 0.26), (-60.0, 0.06), (36.0, 0.075), (110.0, 0.135), (300.0, 0.115), (440.0, 0.135), (600.0, 0.10), (660.0, 0.12), (760.0, 0.165),
                (900.0, 0.13), (1040.0, 0.105), (1200.0, 0.13), (1400.0, 0.115), (1540.0, 0.105), (1630.0, 0.075), (LEN - 20.0, 0.03), (LEN + 50.0, 0.012), (LEN + 100.0, 0.06), (LEN + 180.0, 0.30), (3600.0, 0.36), (9000.0, 0.30),
            ],
            wave: (0.022, 90.0, 1500.0),
            still: &[],
            bumps: vec![],
            rails: vec![],
            items: vec![],
            houses: vec![
                house(CabinSmall, 27.0, 1512.0, 0.55),
                house(CabinSmall, -25.0, 1540.0, -0.50),
                house(CabinSmall, 24.0, 1566.0, 0.45),
                house(CabinLarge, -29.0, 1590.0, -0.60),
                house(CabinSmall, 26.0, 1618.0, 0.60),
                house(CabinSmall, -46.0, 1564.0, -0.70),
                house(CabinSmall, 49.0, 1596.0, 0.80),
                house(Chapel, 26.0, LEN + 66.0, 0.38),
                house(CabinLarge, -36.0, LEN + 14.0, -1.05),
                house(CabinLarge, 36.0, LEN + 24.0, 0.95),
                house(CabinSmall, -27.0, LEN + 46.0, -0.55),
                house(CabinSmall, 0.0, LEN + 60.0, 0.05),
            ],
            checkpoints: &[430.0, 860.0, 1300.0],
            fire: 5.4,
            lights: &[],
            hints: HINTS,
            places: &[(60.0, 50.0, 32), (780.0, 70.0, 33), (LEN - 4.0, 26.0, 34)],
        });
        let (from, to) = (Z0 + VILLAGE + 20.0, Z0 + LEN - 30.0);
        c.l.street = Street { lamps: (from, to), step: 17.0, side: 8.5, yard: (from, to), finish: Z0 + LEN, on_at: (ALWAYS, ALWAYS) };
        Self { c }
    }
    fn trail(&self, p: Vec2) -> (f32, f32, f32) {
        self.c.l.route.project(p.x, p.y)
    }
    /// Полуширина открытого снега от оси.
    fn open(&self, p: Vec2) -> f32 {
        let d = p.y - Z0;
        let side = if p.x > self.c.l.route.x.at(p.y) { 1.0 } else { -1.0 };
        let wall = 13.0 + 6.0 * (vn(vec2(p.y, side * 77.0), 48.0, 701) - 0.5);
        let glade = smooth(MEADOW.0 - 60.0, MEADOW.0 + 50.0, d) * (1.0 - smooth(MEADOW.1 - 50.0, MEADOW.1 + 40.0, d));
        let start = 1.0 - smooth(40.0, 120.0, d);
        let wall = mix(wall, 58.0 + 26.0 * (vn(p, 60.0, 702) - 0.5), glade);
        let wall = mix(wall, 24.0, start);
        mix(wall, 21.0, smooth(VILLAGE - 60.0, VILLAGE + 40.0, d))
    }
    /// Поперёк трассы: просека лежит в мягкой ложбине, слева лес поднимается к хребту, справа уходит вниз.
    fn cross(&self, u: f32, p: Vec2) -> f32 {
        let a = u.abs();
        let d = p.y - Z0;
        let n = vn(p, 150.0, 711);
        let flat = 1.0 - smooth(VILLAGE - 40.0, VILLAGE + 120.0, d);
        let bank = (1.1 + 1.6 * n) * smooth(9.0, 34.0, a) * mix(0.35, 1.0, flat);
        let left = 92.0 * smooth(90.0, 420.0, a + 60.0 * (n - 0.5)) + 14.0 * vn(p, 70.0, 712) * smooth(50.0, 160.0, a);
        let right = 9.0 * vn(p, 80.0, 713) * smooth(40.0, 140.0, a) - 0.24 * smax(a - 170.0, 0.0, 90.0);
        // За площадью склон открыт: деревня стоит на краю и смотрит в долину.
        let end = 1.0 - 0.9 * smooth(LEN + 60.0, LEN + 200.0, d) * (1.0 - smooth(80.0, 300.0, a));
        end * (bank + mix(right, left, smooth(-60.0, 60.0, u)))
    }
}

impl Mountain for Torchlight {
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
        let side = if p.x > 0.0 { 0.10 } else { 0.32 };
        self.shape(vec2(q.x.clamp(-900.0, 900.0), q.y)) + far * (380.0 * (rib - 0.60)) - side * smax(p.x.abs() - 900.0, 0.0, 400.0)
    }
    fn height(&self, p: Vec2) -> f32 {
        let (dx, ..) = self.trail(p);
        let rough = smooth(10.0, 30.0, dx.abs());
        self.shape(p) + rough * (1.8 * (vn(p, 38.0, 721) - 0.5) + 0.6 * (vn(p, 13.0, 722) - 0.5) + 0.2 * (vn(p, 5.6, 723) - 0.5))
    }
    fn surface(&self, _near: &Grid<f32>, p: Vec2, sky: f32) -> Surface {
        let (dx, zc, _) = self.trail(p);
        let (a, d) = (dx.abs(), zc - Z0);
        // Вельвет укатали под вечер: по нему и едут. На площади он шире.
        let wide = mix(8.0, 15.0, smooth(VILLAGE + 60.0, LEN - 20.0, d) * (1.0 - smooth(LEN + 24.0, LEN + 44.0, d)));
        let groomed = (1.0 - smooth(wide, wide + 2.6, a + 1.2 * (vn(p, 7.0, 731) - 0.5))) * smooth(-40.0, -20.0, d) * (1.0 - smooth(LEN + 30.0, LEN + 44.0, d));
        let deep = (0.55 + 0.35 * (vn(p, 27.0, 303) - 0.5)).clamp(0.1, 1.0);
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Surface { groomed: q(groomed), powder: q(deep * (1.0 - groomed)), rock: 0, sky: q(sky) }
    }
    fn dress(&self, b: &mut Build) {
        b.plaza();
        b.street();
        b.trees(self, vec2(-448.0, Z0 - 160.0));
    }
}

impl Woods for Torchlight {
    fn corridor(&self, p: Vec2) -> f32 {
        self.trail(p).0.abs() - self.open(p)
    }
    fn density(&self, p: Vec2, c: f32) -> f32 {
        let d = p.y - Z0;
        let grove = 0.62 * vn(p, 34.0, 221) + 0.38 * vn(p, 92.0, 222);
        let clump = 0.62 * vn(p, 17.0, 224) + 0.38 * vn(p, 44.0, 225);
        // Стена у просеки, за ней реже: в темноте глубины леса всё равно не видно.
        let wall = 0.92 * mix(0.14, 1.0, smooth(0.30, 0.40, clump));
        let deep = mix(0.08, 0.36, smooth(0.40, 0.54, grove)) * mix(1.0, 0.45, smooth(55.0, 150.0, c));
        let forest = mix(wall, deep, smooth(15.0, 34.0, c));
        let village = 0.34 * smooth(0.46, 0.62, grove) * (1.0 - 0.8 * smooth(LEN + 90.0, LEN + 160.0, d) * (1.0 - smooth(60.0, 200.0, c)));
        mix(forest, village, smooth(VILLAGE - 30.0, VILLAGE + 40.0, d))
    }
    fn height(&self, near: &Grid<f32>, p: Vec2, c: f32, r: &mut Rng) -> Option<f32> {
        let l = &self.c.l;
        let house = l.houses.iter().map(|h| h.distance(p)).fold(f32::MAX, f32::min);
        if house < 3.4 || p.distance(l.finish()) < 34.0 || !self.c.clear(p, 2.0) || near.bspline(p).1.length() > 0.9 {
            return None;
        }
        let age = 0.45 * vn(p, 26.0, 231) + 0.55 * r.f();
        let edge = 1.0 - smooth(10.0, 40.0, c);
        let mut tall = mix(4.6 + 6.0 * age * age.sqrt(), 7.6 + 7.4 * age * age.sqrt(), edge);
        if r.f() < 0.18 {
            tall *= r.range(0.25, 0.5);
        }
        Some((tall * mix(1.0, 0.8, smooth(VILLAGE - 30.0, VILLAGE + 40.0, p.y - Z0))).clamp(1.6, 15.0))
    }
    fn snow(&self, _z: f32) -> f32 {
        0.85
    }
}
