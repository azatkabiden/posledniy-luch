//! Ледник: плечо горы под вершиной. Синие стены, ледяной жёлоб, трещины, грот и большое озеро с хижиной на берегу.
use super::course::{self, Course, Mountain, Sketch, kick};
use crate::Jump;
use crate::curve::{Table, bell, mix, smax, smooth};
use crate::dims::*;
use crate::layout::House;
use crate::relief::vn;
use crate::scatter::{Build, Woods};
use crate::story::plan::{Bump, Item, RailSpec};
use core3d::grid::Grid;
use core3d::lang::{Text, t};
use core3d::level::*;
use core3d::noise::{Rng, hu};
use core3d::scene::*;
use glam::{Vec2, vec2};
use std::sync::OnceLock;

const LEN: f32 = 2000.0;
/// Там же, где у вершины истории: плечо стоит под тем же небом и смотрит на те же пики.
const Z0: f32 = -6400.0;
/// Озеро лежит на высоте, где начинается лес.
const LAKE: f32 = 2456.0;
/// Откуда начинается лёд озера, где его дальний берег и где грот.
const SHORE: (f32, f32) = (1525.0, 2052.0);
const GROTTO: (f32, f32) = (1046.0, 1118.0);

pub struct Glacier {
    c: Course,
    /// Ледяные стены у трассы: высота, половина дна, ширина склона.
    wall: Table,
    half: Table,
    face: Table,
}

fn glacier() -> &'static Glacier {
    static G: OnceLock<Glacier> = OnceLock::new();
    G.get_or_init(Glacier::new)
}
pub fn build() -> Level {
    course::build(glacier())
}
pub fn data(w: &World) -> LevelData {
    course::data(&glacier().c, w)
}
pub fn jumps(w: &World) -> Vec<Jump> {
    glacier().c.jumps(w)
}

#[rustfmt::skip]
const fn say(text: Text) -> Phrase {
    Phrase { text, short: None }
}
const HINTS: &[(f32, Phrase)] = &[
    (30.0, say(t("Тихо. Только лёд потрескивает", "Quiet. Only the ice is ticking"))),
    (262.0, say(t("Лёд быстрый: дугу начинай раньше", "Ice is fast: turn early"))),
    (668.0, Phrase { text: t("Трещины! Прыгай с края", "Crevasses! Jump at the edge"), short: Some(t("Трещины!", "Crevasses!")) }),
    (1470.0, say(t("Озеро. Просто скользи", "The lake. Just glide"))),
];

/// Трещины: место и высота трамплина перед ними.
const CRACKS: [(f32, f32); 3] = [(752.0, 1.2), (850.0, 1.4), (945.0, 1.3)];

impl Glacier {
    fn new() -> Self {
        use StageProp::*;
        let mut bumps: Vec<Bump> = CRACKS.iter().map(|&(d, h)| kick(d, -1.0, h, 7.0, 14.0)).collect();
        bumps.push(kick(1362.0, 0.0, 2.2, 8.5, 18.0));
        let log = |z: f32, off: f32, len: f32| RailSpec { kind: RailKind::Log, z, off, len, width: 0.50, top: [0.42, 0.44, 0.40] };
        let rails = vec![log(1268.0, -8.0, 12.0), log(1652.0, 7.5, 13.0), log(1768.0, -7.5, 14.0), log(1884.0, 7.5, 13.0)];

        let mut items: Vec<Item> = vec![];
        let mut put = |kind, z, off, turn, scale| items.push(Item { kind, z, off, turn, scale });
        for k in 0..6 {
            put(IceArch, GROTTO.0 + ARCH_LEN * k as f32 + 6.0, 0.0, 0.0, 1.0);
        }
        // Башни на краю стен и осыпь льда под ними.
        for (d, off, turn, k) in [
            (46.0, 19.0, 0.4, 1.0), (72.0, -20.5, 1.9, 1.25), (98.0, 22.0, 2.7, 1.35), (124.0, -19.0, 4.0, 0.9), (150.0, 19.5, 5.1, 1.1), (178.0, -21.5, 0.9, 1.4), (205.0, 21.0, 3.3, 1.0),
            (236.0, -19.5, 2.2, 1.1), (268.0, 22.0, 1.2, 1.3), (700.0, -24.0, 0.3, 1.2), (716.0, 26.0, 2.4, 1.35), (800.0, -27.0, 5.5, 1.1), (806.0, 33.0, 1.0, 1.0), (900.0, 30.0, 3.8, 1.3), (906.0, -25.0, 2.0, 1.25),
            (1012.0, 27.0, 0.0, 1.2), (1014.0, -27.5, 3.0, 1.35), (1150.0, 18.0, 1.4, 1.3), (1156.0, -18.5, 4.4, 1.1), (1200.0, 24.0, 2.9, 0.9),
        ] {
            put(Serac, d, off, turn, k);
        }
        for (d, off, k) in [(60.0, 11.5, 0.8), (112.0, -11.5, 1.1), (190.0, 11.5, 1.0), (222.0, -11.5, 0.8), (724.0, 17.0, 1.2), (822.0, -18.5, 1.3), (884.0, 25.0, 1.1), (986.0, -15.0, 1.2), (1174.0, 13.0, 1.2), (1190.0, -12.5, 0.9), (1236.0, 17.0, 1.0), (1312.0, -19.0, 1.3)] {
            put(IceBlock, d, off, d * 0.7, k);
        }
        // Рыбаки ушли греться, фонари оставили гореть.
        for (d, off) in [(1612.0, 27.0), (1690.0, -21.0), (1738.0, 44.0), (1822.0, 19.0), (1858.0, -38.0), (1938.0, -17.0)] {
            put(IceHole, d, off, d * 0.37, 1.0);
        }

        let c = Course::new(Sketch {
            id: LevelId::Glacier,
            z0: Z0,
            len: LEN,
            foot: LAKE,
            route: &[
                (0.0, 0.0), (120.0, 9.0), (250.0, -10.0), (360.0, 12.0), (480.0, -14.0), (600.0, 10.0), (700.0, 0.0), (850.0, -3.0), (960.0, 0.0), (1040.0, 0.0), (1120.0, 0.0), (1170.0, 0.0), (1215.0, 4.0),
                (1310.0, -10.0), (1420.0, -4.0), (1560.0, 8.0), (1700.0, -10.0), (1850.0, 9.0), (2000.0, 0.0), (2400.0, 0.0),
            ],
            // Назад гора уходит круче вверх. За озером берег, а дальше склон падает к лесу.
            slope: &[
                (-6000.0, -0.20), (-2600.0, -0.45), (-1500.0, 0.10), (-900.0, 0.55), (-160.0, 0.42), (-40.0, 0.16), (28.0, 0.19), (90.0, 0.27), (260.0, 0.29), (330.0, 0.27), (480.0, 0.33), (640.0, 0.29), (738.0, 0.27),
                (775.0, 0.35), (836.0, 0.27), (872.0, 0.35), (932.0, 0.27), (970.0, 0.33), (1026.0, ARCH_SLOPE), (1136.0, ARCH_SLOPE), (1230.0, 0.38), (1300.0, 0.36), (1345.0, 0.30), (1400.0, 0.44), (1440.0, 0.36),
                (1545.0, 0.044), (1600.0, 0.040), (1980.0, 0.036), (2046.0, 0.026), (2062.0, -0.10), (2084.0, -0.02), (2130.0, 0.22), (2384.0, 0.42), (3600.0, 0.36), (9000.0, 0.30),
            ],
            wave: (0.035, 60.0, 1440.0),
            still: &[(GROTTO.0 - 4.0, GROTTO.1 + 4.0)],
            bumps,
            rails,
            items,
            houses: vec![House { kind: PropKind::CabinSmall, pos: vec2(20.0, 2078.0), yaw: 0.45, half: vec2(2.5, 3.0) }],
            checkpoints: &[268.0, 640.0, 998.0, 1206.0],
            fire: 5.4,
            lights: &[
                (82.0, 6.0, 1.1), (208.0, -6.0, 1.1), (392.0, 6.4, 1.1), (505.0, -6.4, 1.1), (586.0, 6.4, 1.1), (757.0, 13.6, 1.1), (951.0, 19.6, 1.1), (1064.0, -3.0, 1.1), (1100.0, 3.0, 1.1), (1290.0, 12.0, 1.1),
                (1612.0, 23.0, 1.1), (1822.0, 15.0, 1.1), (1938.0, -13.0, 1.1),
            ],
            hints: HINTS,
            places: &[(90.0, 60.0, 27), (480.0, 60.0, 28), (850.0, 70.0, 29), (1082.0, 40.0, 30), (1720.0, 120.0, 31)],
        });
        let table = |v: &[(f32, f32)]| Table::ease(&v.iter().map(|(d, x)| (Z0 + d, *x)).collect::<Vec<_>>());
        Self {
            c,
            wall: table(&[
                (-400.0, 6.0), (-30.0, 3.0), (20.0, 5.0), (80.0, 11.0), (225.0, 12.0), (300.0, 4.2), (350.0, 3.0), (670.0, 3.0), (715.0, 0.0), (944.0, 0.0), (992.0, 2.2), (1044.0, 8.8), (1118.0, 8.8), (1180.0, 3.4),
                (1235.0, 0.0), (2600.0, 0.0),
            ]),
            half: table(&[(-400.0, 14.0), (20.0, 10.0), (90.0, 8.6), (225.0, 8.6), (320.0, 5.6), (650.0, 5.6), (715.0, 16.0), (944.0, 19.0), (1000.0, 12.0), (1040.0, 7.5), (1122.0, 7.5), (1160.0, 9.0), (1230.0, 20.0), (2600.0, 20.0)]),
            face: table(&[(-400.0, 7.0), (240.0, 6.0), (320.0, 7.0), (660.0, 7.0), (1000.0, 6.0), (1040.0, 3.4), (1124.0, 3.4), (1180.0, 7.0), (2600.0, 7.0)]),
        }
    }

    /// Метры за береговой линией озера, внутри меньше нуля. Мысы и заливы, а не овал.
    fn shore(&self, p: Vec2) -> f32 {
        let d = p.y - Z0;
        let u = p.x - self.c.l.route.x.at(p.y);
        let cape = 34.0 * (vn(p, 120.0, 601) - 0.5) + 11.0 * (vn(p, 37.0, 602) - 0.5);
        let r = vec2((u - 12.0) / 172.0, (d - 1.0 - 0.5 * (SHORE.0 + SHORE.1)) / (0.5 * (SHORE.1 - SHORE.0))).abs();
        // Скруглённый прямоугольник: перед трассой и за ней берег почти прямой.
        let e = (r.x.powi(4) + r.y.powi(4)).powf(0.25) - 1.0;
        let trail = smooth(14.0, 40.0, u.abs());
        e * mix(263.0, 150.0, smooth(60.0, 170.0, u.abs())) + cape * trail
    }
    /// Доля озера и его окрестностей в форме горы.
    fn basin(d: f32) -> f32 {
        smooth(1330.0, 1560.0, d)
    }
    fn trail(&self, p: Vec2) -> (f32, f32, f32) {
        self.c.l.route.project(p.x, p.y)
    }

    fn cross(&self, u: f32, p: Vec2) -> f32 {
        let (a, d) = (u.abs(), p.y - Z0);
        let n = vn(vec2(p.y + 90.0 * (vn(p, 130.0, 13) - 0.5), u.signum() * 90.0), 170.0, 611);
        let n2 = vn(p, 95.0, 612);
        let lake = Self::basin(d);
        let mut h = 0.0;
        if lake < 1.0 {
            // Слева ледник упирается в хребет, справа, к солнцу, край низкий: свет ложится на лёд до самой трассы.
            let e = a + 40.0 * (n - 0.5);
            let ridge = if u > 0.0 { 118.0 * smooth(120.0, 400.0, e) + 40.0 * n2 * smooth(150.0, 300.0, e) } else { (20.0 + 14.0 * n2) * smooth(130.0, 280.0, e) - 0.34 * smax(a - 330.0, 0.0, 90.0) };
            h += (1.0 - lake) * (ridge + 3.5 * smooth(20.0, 120.0, a));
        }
        if lake > 0.0 {
            let e = self.shore(p);
            let left = 105.0 * smooth(10.0, 330.0, e) + 36.0 * n2 * smooth(60.0, 220.0, e);
            let right = 9.0 * smooth(4.0, 60.0, e) + 8.0 * n2 * smooth(30.0, 120.0, e) - 0.36 * smax(e - 130.0, 0.0, 90.0);
            // Берега поднимаются в стороне от трассы: сама она выкатывается на лёд без порога.
            let rise = mix(right, left, smooth(-70.0, 70.0, u));
            let apart = mix(smooth(16.0, 110.0, a), 1.0, smooth(SHORE.0, SHORE.0 + 120.0, d));
            // Дальний берег низкий: за ним открывается долина, поэтому озеро кончается небом.
            let end = 1.0 - 0.94 * smooth(SHORE.1 - 60.0, SHORE.1 + 60.0, d) * (1.0 - smooth(60.0, 260.0, a));
            h += lake * end * apart * (rise + 1.6 * smooth(-1.0, 9.0, e));
        }
        h
    }

    /// Глубина трещины. Она рвёт ледник поперёк, петляет и сходит на нет в стороне от трассы, цел только снежный мост слева.
    /// Дальняя стенка поднимается так полого, что под прыгуном всегда остаётся склон: и тихий нырок с края кончается мягко.
    fn crack(dx: f32, d: f32) -> f32 {
        let mut deep = 0.0f32;
        for (i, (at, _)) in CRACKS.into_iter().enumerate() {
            if (d - at).abs() > 60.0 {
                continue;
            }
            let k = i as f32;
            let away = smooth(7.0, 24.0, (dx + 1.0).abs());
            let t = d - at - 2.0 - away * (17.0 * (vn(vec2(dx, 90.0 * k), 21.0, 661) - 0.5) + 6.0 * (vn(vec2(dx, 90.0 * k), 7.0, 662) - 0.5));
            let open = 1.0 - smooth(26.0, 62.0 + 9.0 * k, (dx - 5.0).abs());
            let wide = 27.0 * mix(0.35, 1.0, open);
            let bridge = smooth(1.7, 4.8, (dx - 11.0 - 3.0 * k).abs());
            deep = deep.max(1.5 * open.sqrt() * bridge * smooth(0.0, 0.18 * wide, t) * (1.0 - smooth(0.20 * wide, wide, t)));
        }
        deep
    }

    /// Подъезд к гроту, 0..1: здесь стены заметены, и из снега встаёт одна ледяная арка.
    fn porch(d: f32) -> f32 {
        smooth(966.0, 990.0, d) * (1.0 - smooth(1036.0, 1046.0, d))
    }

    /// Сколько здесь льда, 0..1.
    fn ice(&self, p: Vec2, slope: f32, (a, zc): (f32, f32)) -> f32 {
        let d = zc - Z0;
        let n = 0.6 * vn(p, 11.0, 621) + 0.4 * vn(p, 4.3, 622);
        if d > SHORE.0 - 60.0 {
            // Озеро: ветер намёл на лёд редкие косы, вытянутые вдоль спуска. На линии езды их почти нет.
            let q = vec2(0.94 * p.x + 0.34 * p.y, -0.34 * p.x + 0.94 * p.y);
            let drift = 0.7 * vn(vec2(q.x / 13.0, q.y / 74.0), 1.0, 623) + 0.3 * vn(p, 9.0, 624);
            let edge = smooth(0.62, 0.74, drift + 0.10 * smooth(-26.0, -3.0, self.shore(p)) - 0.10 * (1.0 - smooth(6.0, 22.0, a)));
            return smooth(1.5, -2.5, self.shore(p) + 4.0 * (n - 0.5)) * (1.0 - edge);
        }
        // Стены: везде, где склон слишком крут для снега. Не только у трассы: дальние сбросы ледника тоже синие.
        let steep = smooth(0.62, 0.92, slope + 0.35 * (n - 0.5)) * (1.0 - smooth(1290.0, 1400.0, d)) * smooth(-150.0, -90.0, d) * (1.0 - Self::porch(d) * smooth(6.0, 9.0, a) * (1.0 - smooth(60.0, 90.0, a)));
        // Дно жёлоба и грота чистое, между стенами снег лежит заплатами.
        let chute = smooth(292.0, 330.0, d + 26.0 * (n - 0.5)) * (1.0 - smooth(664.0, 700.0, d + 30.0 * (n - 0.5))) * (1.0 - smooth(7.0, 10.5, a + 3.0 * (n - 0.5)));
        let cave = smooth(1030.0, 1050.0, d + 14.0 * (n - 0.5)) * (1.0 - smooth(1124.0, 1150.0, d + 20.0 * (n - 0.5))) * (1.0 - smooth(6.0, 9.0, a));
        let patch = 0.9 * smooth(0.60, 0.68, n) * smooth(40.0, 90.0, d) * (1.0 - smooth(230.0, 280.0, d)) * (1.0 - smooth(7.0, 10.0, a));
        let crack = smooth(0.75, 1.15, Self::crack(self.trail(p).0, d));
        steep.max(chute).max(cave).max(patch).max(crack)
    }
}

impl Mountain for Glacier {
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
        // Хребет слева выше трассы, справа склон сразу уходит вниз и не закрывает солнце.
        let side = if p.x > 0.0 { 0.16 } else { 0.34 };
        self.shape(vec2(q.x.clamp(-900.0, 900.0), q.y)) + far * (380.0 * (rib - 0.60)) - side * smax(p.x.abs() - 900.0, 0.0, 400.0)
    }

    fn height(&self, p: Vec2) -> f32 {
        let m = self.trail(p);
        let (dx, zc, _) = m;
        let (a, d) = (dx.abs(), p.y - Z0);
        let mut h = self.shape(p);
        let lake = Self::basin(d);
        let flat = smooth(9.0, 30.0, a);
        // Застывшие волны ледника. На озере ровно, у берега снег.
        let land = mix(1.0, smooth(2.0, 26.0, self.shore(p)), lake);
        h += flat * land * (3.0 * (vn(p, 42.0, 51) - 0.5) + 0.8 * (vn(p, 13.0, 52) - 0.5) + 0.25 * (vn(p, 5.6, 53) - 0.5));

        // Стены: ледник лежит выше трассы, она прорезана в нём. Лёд откалывается столбами, поэтому край изрезан.
        let (w, half, face) = (self.wall.at(zc), self.half.at(zc), self.face.at(zc));
        if w > 0.01 {
            let rough = smooth(3.5, 7.0, w);
            // У входа в грот края ровные, со средним вылетом: ряд сколов издалека читался как кольца огромного червя.
            let calm = Self::porch(d);
            let block = mix(vn(vec2(zc, dx.signum() * 60.0), 13.0, 631), 0.55, calm);
            let e = a - half - rough * (3.4 * (block - 0.35).max(0.0) + 1.1 * (vn(p, 5.0, 632) - 0.5));
            let step = 1.0 - rough * (0.30 * mix(vn(vec2(zc, dx.signum() * 60.0), 8.5, 633), 0.5, calm) + 0.12 * vn(p, 6.0, 634));
            let up = smooth(0.0, face, e);
            // Дальше от трассы ледник снова опускается к своей обычной высоте.
            h += w * mix(step, 0.75, smooth(16.0, 48.0, a)) * up * (1.0 - smooth(28.0, 150.0, a));
        }
        // Ледопад на левом склоне: ступени и сбросы, которые видно со старта.
        let fall = smooth(70.0, 130.0, dx) * (1.0 - smooth(250.0, 330.0, dx)) * smooth(-40.0, 60.0, d) * (1.0 - smooth(1180.0, 1300.0, d));
        if fall > 0.0 {
            let q = p + 16.0 * vec2(vn(p, 33.0, 641) - 0.5, vn(p, 33.0, 642) - 0.5);
            let s = 6.0 * vn(vec2(q.x * 0.55, q.y), 34.0, 643);
            let f = s - s.floor();
            h += fall * (4.4 * (s.floor() + smooth(0.62, 0.98, f)) - 13.0 + 1.6 * (vn(p, 7.0, 644) - 0.5));
        }
        h - Self::crack(dx, zc - Z0) + self.c.bump(p.y, m)
    }

    fn surface(&self, near: &Grid<f32>, p: Vec2, sky: f32) -> Surface {
        let (dx, zc, _) = self.trail(p);
        let (a, d) = (dx.abs(), zc - Z0);
        let slope = near.bspline(p).1.length();
        let ice = self.ice(p, slope, (a, zc));
        // Скала только высоко на хребте слева: внизу ледник, на нём камней нет.
        let high = smooth(210.0, 300.0, dx + 60.0 * (vn(p, 80.0, 651) - 0.5));
        // Там, где кончается лёд сбросов, скала проступает постепенно.
        let high = high * smooth(1300.0, 1450.0, d + 70.0 * (vn(p, 60.0, 652) - 0.5));
        let rock = high * smooth(0.80, 1.15, slope + 0.42 * (vn(p, 9.0, 301) - 0.5) + 0.30 * (vn(p, 3.1, 302) - 0.5));
        let rest = (1.0 - smooth(11.0, 28.0, d.min((LEN - d).abs()).abs())) * (1.0 - smooth(7.0, 12.0, a));
        let packed = (0.24 * (1.0 - smooth(2.0, 9.0, a))).max(0.45 * rest);
        let bump = near.bilinear(p + vec2(6.0, 0.0)) + near.bilinear(p - vec2(6.0, 0.0)) + near.bilinear(p + vec2(0.0, 6.0)) + near.bilinear(p - vec2(0.0, 6.0)) - 4.0 * near.bilinear(p);
        let deep = (0.50 + 0.10 * bump.clamp(-3.0, 3.0) + 0.30 * (vn(p, 27.0, 303) - 0.5)).clamp(0.10, 1.0);
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        // Лёд пишется кодом поверх скалы, поэтому сама скала никогда не бывает сплошной вместе со снегом.
        let powder = deep * (1.0 - 0.75 * packed) * (1.0 - rock);
        Surface { groomed: q(packed), powder: q(powder), rock: q(rock).min(254), sky: q(sky) }.iced(if ice > 0.02 { ice } else { 0.0 })
    }

    fn dress(&self, b: &mut Build) {
        let c = &self.c;
        // Морена: камни, которые ледник принёс к озеру.
        for k in 0..900u32 {
            let mut r = Rng(hu(0x91ac + k));
            let (d, off) = (r.range(1215.0, 2210.0), r.range(-230.0, 230.0));
            let p = c.at(d, off);
            let size = 0.35 + 2.0 * r.f().powi(4) + 0.4 * r.f();
            let line = if d < SHORE.0 { smooth(18.0, 30.0, off.abs()) * bell((off.abs() - 44.0) / 26.0) } else { bell((self.shore(p) - 9.0) / 9.0) * smooth(2.0, 6.0, self.shore(p)) };
            if r.f() > 0.62 * line || off.abs() < 16.0 + size || !c.clear(p, size) || !b.free(p, size + 1.0) || c.l.houses.iter().any(|h| h.distance(p) < size + 6.0) {
                continue;
            }
            b.r = r;
            b.rock(p, size);
        }
        b.trees(self, vec2(-448.0, Z0 - 160.0));
    }

    /// Стены у грота горизонт уже учёл, а свод стоит отдельным предметом и тень бросает сам. Солнце сквозь лёд здесь
    /// впускаем намеренно: иначе грот был бы чёрной трубой, а в нём главное, как светятся стены.
    fn shade(&self, p: Vec2, sun: f32, sky: f32) -> (f32, f32) {
        let (dx, zc, _) = self.trail(p);
        let d = zc - Z0;
        let side = 1.0 - smooth(8.0, 13.0, dx.abs());
        let open = smooth(GROTTO.0 - 6.0, GROTTO.0 + 3.0, d) * (1.0 - smooth(GROTTO.1 - 3.0, GROTTO.1 + 8.0, d)) * side;
        let roof = smooth(GROTTO.0 - 3.0, GROTTO.0 + 10.0, d) * (1.0 - smooth(GROTTO.1 - 10.0, GROTTO.1 + 3.0, d)) * side;
        (mix(sun, sun.min(-0.05), open), mix(sky, 0.52, roof))
    }
}

/// Лес сюда почти не поднимается: низкие ели держатся за береговые камни.
impl Woods for Glacier {
    fn corridor(&self, p: Vec2) -> f32 {
        let d = p.y - Z0;
        if d < 1500.0 { -1.0 } else { (self.shore(p) - 5.0).min(self.trail(p).0.abs() - 11.0) }
    }
    fn density(&self, p: Vec2, c: f32) -> f32 {
        let grove = 0.62 * vn(p, 34.0, 221) + 0.38 * vn(p, 92.0, 222);
        let d = p.y - Z0;
        0.55 * smooth(0.50, 0.60, grove) * smooth(1560.0, 1800.0, d) * (1.0 - smooth(60.0, 150.0, c)) + 0.40 * smooth(0.42, 0.55, grove) * smooth(2110.0, 2230.0, d)
    }
    fn height(&self, near: &Grid<f32>, p: Vec2, _c: f32, r: &mut Rng) -> Option<f32> {
        let c = &self.c;
        if near.bspline(p).1.length() > 0.8 || !c.clear(p, 2.0) || c.l.houses.iter().any(|h| h.distance(p) < 4.0) {
            return None;
        }
        Some(2.4 + 4.6 * r.f() * r.f())
    }
    fn snow(&self, _z: f32) -> f32 {
        0.92
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Звенья грота стоят на прямой с тем уклоном, под который скошена модель, иначе свод пошёл бы ступенями.
    #[test]
    fn grotto_is_straight() {
        let l = &glacier().c.l;
        for d in (GROTTO.0 as i32..=GROTTO.1 as i32).step_by(3) {
            let z = Z0 + d as f32;
            assert!(l.route.x.slope(z).abs() < 0.03, "{d}: ось гнётся {}", l.route.x.slope(z));
            assert!((-l.profile.slope(z) - ARCH_SLOPE).abs() < 0.012, "{d}: уклон {}", -l.profile.slope(z));
        }
    }

    /// Вдоль оси нет ни порогов, ни ям, кроме губ трамплинов и дальних стенок трещин.
    #[test]
    fn trail_is_smooth() {
        let g = glacier();
        let mut last = None;
        for d in 0..2000 {
            let d = d as f32;
            let lip = |z: f32| (z - 12.0..z + 34.0).contains(&d);
            if CRACKS.iter().any(|c| lip(c.0)) || lip(1362.0) {
                last = None;
                continue;
            }
            let h = Mountain::height(g, g.c.at(d, 0.0));
            if let Some(was) = last {
                let drop: f32 = was - h;
                assert!((-0.02..0.62).contains(&drop), "{d}: за метр {drop:.2} м");
            }
            last = Some(h);
        }
    }
}
