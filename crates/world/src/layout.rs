//! План горы: осевая маршрута, тропы, ручей, трамплины, дома. Чистая геометрия без высот деталей.
//! Всё задано относительно осевой, поэтому маршрут можно двигать, не ломая остальное.
use crate::curve::{Table, bell, mix, smooth};
use crate::relief::vn;
use core3d::noise::Rng;
use core3d::scene::PropKind;
use glam::{Vec2, vec2};

/// Верхняя точка старта. Река в долине на −90.
pub const START_Y: f32 = 925.0;
pub const FINISH_Z: f32 = 3600.0;
/// Половина ширины вельвета и расстояние от оси до столба фонаря.
pub const PISTE_HALF: f32 = 6.9;
pub const LAMP_SIDE: f32 = 7.6;
pub const LAMP_STEP: f32 = 11.0;
pub const LAMPS_Z: (f32, f32) = (2556.0, 3560.0);

/// Трамплин. `axis` = 0 основной маршрут, иначе номер тропы + 1.
#[derive(Clone, Copy, Debug)]
pub struct Kicker {
    pub axis: usize,
    pub z: f32,
    /// Смещение от оси (в сторону +X).
    pub offset: f32,
    pub height: f32,
    pub half_width: f32,
}

#[derive(Clone)]
pub struct Trail {
    pub x: Table,
    /// Половина свободного от деревьев коридора.
    pub half: f32,
}
impl Trail {
    /// (расстояние поперёк тропы со знаком, координата вдоль неё, метров пути на метр Z).
    #[inline]
    pub fn project(&self, x: f32, z: f32) -> (f32, f32, f32) {
        let (u, s) = (x - self.x.at(z), self.x.slope(z));
        let l2 = 1.0 + s * s;
        (u / l2.sqrt(), z + (u * s / l2).clamp(-30.0, 30.0), l2.sqrt())
    }
    pub fn covers(&self, z: f32) -> bool {
        z >= self.x.z0 && z <= self.x.z1()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct House {
    pub kind: PropKind,
    pub pos: Vec2,
    pub yaw: f32,
    /// Половины сторон сруба по локальным X и Z.
    pub half: Vec2,
}
impl House {
    /// Точка в локальных координатах дома (yaw вокруг Y, фасад в −Z).
    pub fn local(&self, p: Vec2) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        let d = p - self.pos;
        vec2(c * d.x - s * d.y, s * d.x + c * d.y)
    }
    pub fn world(&self, q: Vec2) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        self.pos + vec2(c * q.x + s * q.y, -s * q.x + c * q.y)
    }
    /// Расстояние от точки до стен (0 внутри).
    pub fn distance(&self, p: Vec2) -> f32 {
        (self.local(p).abs() - self.half).max(Vec2::ZERO).length()
    }
}

pub struct Layout {
    pub route: Trail,
    /// Высота осевой.
    pub profile: Table,
    pub trails: Vec<Trail>,
    pub stream: Trail,
    pub kickers: Vec<Kicker>,
    pub houses: Vec<House>,
    /// Нижняя и верхняя станции подъёмника.
    pub lift: (Vec2, Vec2),
    pub bridge_z: f32,
    pub street: Street,
}

/// Улица с фонарями: одинаково устроена в свободном спуске и в последнем уровне истории.
#[derive(Clone, Copy, Debug)]
pub struct Street {
    pub lamps: (f32, f32),
    pub step: f32,
    /// Расстояние от оси до столба.
    pub side: f32,
    /// Где у вельвета действуют деревенские отступы.
    pub yard: (f32, f32),
    pub finish: f32,
    /// tod загорания первой и последней лампы.
    pub on_at: (f32, f32),
}

/// Уклон (тангенс) вдоль пути по ключам Z. Перегибы стоят сразу за трамплинами:
/// приземление всегда на более крутой участок, который затем плавно выполаживается.
const SLOPE: &[(f32, f32)] = &[
    (-1500.0, 0.35), (-700.0, 0.40), (-160.0, 0.42), (-20.0, 0.235), (30.0, 0.27), (140.0, 0.35), (320.0, 0.255), (430.0, 0.39),
    (610.0, 0.265), (740.0, 0.40), (895.0, 0.27), (1030.0, 0.36), (1185.0, 0.245), (1310.0, 0.37), (1475.0, 0.24), (1600.0, 0.35), (1780.0, 0.235),
    (1900.0, 0.36), (2080.0, 0.25), (2210.0, 0.355), (2370.0, 0.25), (2480.0, 0.215), (2580.0, 0.168), (3460.0, 0.165), (3530.0, 0.135), (3610.0, 0.012),
    (3670.0, 0.0), (3740.0, -0.035), (3800.0, 0.02), (3990.0, 0.20), (4600.0, 0.24), (4900.0, 0.05), (6000.0, 0.0),
];

const KICKERS: &[Kicker] = &[
    Kicker { axis: 0, z: 335.0, offset: 0.0, height: 1.35, half_width: 7.0 },
    Kicker { axis: 0, z: 628.0, offset: 17.0, height: 1.7, half_width: 5.0 },
    Kicker { axis: 0, z: 636.0, offset: -24.0, height: 1.3, half_width: 6.0 },
    Kicker { axis: 0, z: 912.0, offset: -15.0, height: 1.6, half_width: 5.0 },
    Kicker { axis: 0, z: 1200.0, offset: 0.0, height: 1.2, half_width: 6.0 },
    Kicker { axis: 0, z: 1492.0, offset: 5.0, height: 1.3, half_width: 3.5 },
    Kicker { axis: 0, z: 1797.0, offset: 0.0, height: 1.35, half_width: 6.0 },
    Kicker { axis: 0, z: 2098.0, offset: -5.0, height: 1.3, half_width: 3.5 },
    Kicker { axis: 1, z: 1428.0, offset: 0.0, height: 1.3, half_width: 5.0 },
    Kicker { axis: 2, z: 2092.0, offset: 0.0, height: 1.2, half_width: 5.0 },
    Kicker { axis: 3, z: 2100.0, offset: 0.0, height: 1.45, half_width: 5.0 },
    Kicker { axis: 3, z: 2245.0, offset: 0.0, height: 1.1, half_width: 5.0 },
];

/// Поляны-паузы: (z, сторона, насколько отступает лес, длина). На стороне солнца (−X) их больше: через них бьёт свет.
const GLADES: &[(f32, f32, f32, f32)] = &[
    (1335.0, -1.0, 13.0, 34.0), (1655.0, 1.0, 12.0, 30.0), (1700.0, -1.0, 9.0, 24.0), (1985.0, -1.0, 13.0, 32.0), (2275.0, -1.0, 12.0, 34.0), (2300.0, 1.0, 7.0, 26.0),
];
/// Островки ёлок посреди просеки: (z, смещение от оси, радиус). Лес с этой стороны отступает и даёт вторую полосу.
const ISLANDS: &[(f32, f32, f32)] = &[(1385.0, 11.5, 3.4), (1428.0, -11.0, 2.8), (1628.0, -11.5, 3.6), (1905.0, 11.0, 2.6), (2032.0, 11.5, 3.0), (2196.0, -11.5, 3.6), (2345.0, 11.5, 3.2)];

const FREE_STREET: Street = Street { lamps: LAMPS_Z, step: LAMP_STEP, side: LAMP_SIDE, yard: (2510.0, FINISH_Z - 30.0), finish: FINISH_Z, on_at: (0.62, 0.92) };

impl Layout {
    pub fn new() -> Self {
        let route = Trail {
            x: Table::spline(&[
                (-300.0, 0.0), (0.0, 0.0), (250.0, -34.0), (520.0, 32.0), (800.0, -28.0), (1080.0, 24.0), (1320.0, -52.0), (1560.0, 14.0), (1800.0, 76.0),
                (2050.0, 6.0), (2290.0, -58.0), (2500.0, -18.0), (2710.0, 24.0), (2920.0, -14.0), (3130.0, -38.0), (3350.0, 6.0), (3560.0, 4.0), (3900.0, 4.0),
            ]),
            half: 11.0,
        };
        let side = |keys: &[(f32, f32)], half: f32| {
            let du = Table::spline(keys);
            Trail { x: Table::from_fn(du.z0 as i32, du.z1() as i32, |z| route.x.at(z) + du.at(z)), half }
        };
        let trails = vec![
            // Тихая просека: левая петля через верхний лес.
            side(&[(1150.0, 0.0), (1230.0, 34.0), (1330.0, 88.0), (1450.0, 106.0), (1580.0, 80.0), (1680.0, 24.0), (1735.0, 0.0)], 6.3),
            // Правая петля вдоль ручья.
            side(&[(1830.0, 0.0), (1910.0, -34.0), (2010.0, -74.0), (2130.0, -80.0), (2260.0, -56.0), (2350.0, -18.0), (2410.0, 0.0)], 6.0),
            // Левая нижняя петля с двумя трамплинами.
            side(&[(1950.0, 0.0), (2040.0, 45.0), (2140.0, 92.0), (2260.0, 98.0), (2370.0, 60.0), (2440.0, 14.0), (2480.0, 0.0)], 6.3),
            // Вход с чаш хребта в лес и съезд к ручью.
            side(&[(900.0, 185.0), (1040.0, 176.0), (1180.0, 128.0), (1330.0, 88.0)], 7.5),
            side(&[(900.0, -185.0), (1040.0, -180.0), (1200.0, -168.0)], 8.0),
            side(&[(1195.0, 0.0), (1290.0, -46.0), (1380.0, -96.0), (1440.0, -128.0)], 5.8),
        ];
        let bed = Table::spline(&[
            (1150.0, -175.0), (1320.0, -200.0), (1460.0, -152.0), (1600.0, -168.0), (1740.0, -112.0), (1880.0, -100.0), (2020.0, -132.0), (2160.0, -168.0),
            (2300.0, -172.0), (2420.0, -118.0), (2520.0, -78.0),
        ]);
        let stream = Trail {
            x: Table::from_fn(1150, 2520, |z| bed.at(z) + 9.0 * (z * 0.047).sin() * smooth(1150.0, 1250.0, z) * (1.0 - smooth(2400.0, 2500.0, z))),
            half: 10.8,
        };

        // Профиль: интеграл уклона вдоль пути. Волны ограничены так, чтобы уклон не вышел из коридора 10–26°.
        let base = Table::ease(SLOPE);
        let calm = |z: f32| KICKERS.iter().filter(|k| k.axis == 0).fold(1.0f32, |a, k| a.min(1.0 - smooth(-42.0, -20.0, z - k.z) * (1.0 - smooth(38.0, 62.0, z - k.z))));
        let mut phase = 0.0f32;
        let mut g = vec![];
        for z in -1500..=6000 {
            let zf = z as f32;
            // Неровный ритм: длина волны сама плывёт, иначе спуск превращается в стиральную доску.
            let long = if zf < 1100.0 { 90.0 } else if zf < 2480.0 { 63.0 } else { 56.0 };
            phase += std::f32::consts::TAU / (long * (1.0 + 0.27 * (zf * 0.0131 + 1.0).sin()));
            let b = base.at(zf) * if zf < 2560.0 { 0.975 } else { 1.0 };
            let (lo, hi) = if zf < 2500.0 { (0.185, 0.475) } else { (0.130, 0.205) };
            let room = (b - lo).min(hi - b).max(0.0) * 0.88;
            let open = smooth(20.0, 90.0, zf) * (1.0 - smooth(3440.0, 3500.0, zf)) * calm(zf);
            g.push(b + room.min(0.12) * open * phase.sin());
        }
        let at = |z: f32| g[((z + 1500.0) as usize).min(g.len() - 1)] * (1.0 + route.x.slope(z).powi(2)).sqrt();
        let mut h = vec![0.0f64; g.len()];
        for i in 1..g.len() {
            let z = i as f32 - 1500.0;
            h[i] = h[i - 1] - 0.5 * (at(z) + at(z - 1.0)) as f64;
        }
        let top = h[1500];
        let profile = Table { z0: -1500.0, v: h.iter().map(|v| (v - top) as f32 + START_Y).collect() };

        let lift = (vec2(66.0, 3556.0), vec2(212.0, 2070.0));
        let mut l = Layout { route, profile, trails, stream, kickers: KICKERS.to_vec(), houses: vec![], lift, bridge_z: 1810.0, street: FREE_STREET };
        l.houses = l.village((2604.0, 2622.0), &[]);
        l
    }

    /// Боковое расстояние от линии подъёмника.
    pub fn lift_distance(&self, p: Vec2) -> f32 {
        let (a, d) = (self.lift.0, self.lift.1 - self.lift.0);
        let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        (p - a - d * t).length()
    }
    pub fn finish(&self) -> Vec2 {
        vec2(self.route.x.at(self.street.finish), self.street.finish)
    }

    /// Дома улицы. `from` начало рядов слева и справа, `keep` круги (центр, радиус), где дома стоять не должны.
    pub fn village(&self, from: (f32, f32), keep: &[(Vec2, f32)]) -> Vec<House> {
        use PropKind::*;
        let mut r = Rng(0x51_0e);
        let mut v: Vec<House> = vec![];
        let fin = self.finish();
        let size = |k: PropKind| match k {
            CabinSmall => vec2(2.5, 3.0),
            CabinLarge => vec2(4.0, 5.0),
            Chapel => vec2(3.0, 5.0),
            _ => vec2(3.0, 5.0),
        };
        let put = |v: &mut Vec<House>, kind: PropKind, pos: Vec2, yaw: f32| {
            let h = House { kind, pos, yaw, half: size(kind) };
            let rad = h.half.length();
            let free = v.iter().all(|o| (o.pos - pos).length() > rad + o.half.length() + 4.5);
            let lift = self.lift_distance(pos) > rad + 4.0;
            let (d, ..) = self.route.project(pos.x, pos.y);
            let kept = keep.iter().all(|(c, r)| (*c - pos).length() > rad + r);
            if free && lift && kept && (d.abs() > rad + self.street.side + 1.6 || pos.y > FINISH_Z) {
                v.push(h);
            }
        };
        // Площадь: часовня на пригорке по оси взгляда чуть левее, два больших дома по бокам.
        put(&mut v, Chapel, fin + vec2(26.0, 66.0), 0.38);
        put(&mut v, CabinLarge, fin + vec2(-33.0, 14.0), -1.05);
        put(&mut v, CabinLarge, fin + vec2(35.0, 24.0), 0.95);
        put(&mut v, CabinSmall, fin + vec2(-25.0, 43.0), -0.55);
        put(&mut v, CabinSmall, fin + vec2(2.0, 58.0), 0.05);
        // Улица: ряд у вельвета и редкий второй ряд выше по склону. Фасады развёрнуты навстречу едущему.
        for side in [1.0f32, -1.0] {
            let mut z = if side > 0.0 { from.0 } else { from.1 };
            while z < 3540.0 {
                let big = r.f() < 0.22;
                let kind = if big { CabinLarge } else { CabinSmall };
                let u = side * (r.range(15.0, 21.5) + self.street.side - LAMP_SIDE + if big { 2.5 } else { 0.0 });
                put(&mut v, kind, vec2(self.route.x.at(z) + u, z), side * r.range(0.35, 0.85));
                if r.f() < 0.42 {
                    let zz = z + r.range(-9.0, 12.0);
                    put(&mut v, CabinSmall, vec2(self.route.x.at(zz) + side * r.range(36.0, 52.0), zz), side * r.range(0.25, 0.95));
                }
                // Дома стоят гнёздами: два-три рядом, потом просвет с видом на долину.
                z += if r.f() < 0.62 { r.range(17.0, 25.0) } else { r.range(44.0, 70.0) };
            }
        }
        v
    }

    /// Половина просеки основного маршрута с одной стороны (`side` = ±1). Стены леса дышат независимо,
    /// поэтому просека изгибается сильнее самой оси и всё время закрывает даль.
    fn half(&self, z: f32, side: f32) -> f32 {
        let wall = 8.7 + 4.2 * (vn(vec2(z, side * 77.0), 36.0, 401) - 0.5);
        let open = mix(34.0, wall, smooth(740.0, 1130.0, z));
        let mut half = mix(open, 13.0, smooth(2440.0, 2545.0, z));
        for &(at, s, wide, len) in GLADES {
            if s == side {
                half += wide * bell((z - at) / len);
            }
        }
        for &(at, off, r) in ISLANDS {
            if off * side > 0.0 {
                half += (off.abs() + r + 6.5 - wall).max(0.0) * bell((z - at) / 21.0).powf(0.6);
            }
        }
        half
    }

    /// Насколько точка внутри коридора троп: ≤ 0 чистый снег, больше нуля метры до края коридора.
    pub fn corridor(&self, p: Vec2) -> f32 {
        let mut m = f32::MAX;
        let z = p.y;
        let (d, zc, _) = self.route.project(p.x, z);
        m = m.min(d.abs() - self.half(zc, d.signum()));
        for (i, t) in self.trails.iter().chain([&self.stream]).enumerate() {
            // Концы тропы скруглены: сразу за ней не должно стоять дерево.
            let past = (t.x.z0 - z).max(z - t.x.z1()).max(0.0);
            if past < 12.0 {
                let q = vec2(t.project(p.x, z).0, past);
                let wave = 2.4 * (vn(vec2(z, q.x.signum() * 60.0 + 500.0 * i as f32), 31.0, 402) - 0.5);
                m = m.min(q.length() - t.half - wave);
            }
        }
        for &(at, off, r) in ISLANDS {
            let c = vec2(d - off, (zc - at) * 0.55).length();
            m = m.max(r - c);
        }
        for k in &self.kickers {
            let (s, t) = self.kicker_local(k, p);
            // Разгон и вся линия приземления с запасом по бокам.
            let along = (-26.0 - t).max(t - 58.0);
            m = m.min(along.max(s.abs() - k.half_width - 5.0));
        }
        m
    }
    /// Координаты относительно кромки трамплина: поперёк и вдоль спуска.
    pub fn kicker_local(&self, k: &Kicker, p: Vec2) -> (f32, f32) {
        let a = if k.axis == 0 { &self.route } else { &self.trails[k.axis - 1] };
        let (d, zc, l) = a.project(p.x, p.y);
        (d - k.offset, (zc - k.z) * l)
    }
    pub fn kick(&self, p: Vec2) -> f32 {
        let mut h = 0.0;
        for k in &self.kickers {
            if (p.y - k.z).abs() > 60.0 {
                continue;
            }
            let (s, t) = self.kicker_local(k, p);
            let len = 11.0 + 3.0 * k.height;
            let up = if t < 0.0 {
                let r = (t / len + 1.0).max(0.0);
                r * r * (1.0 + 0.25 * (1.0 - r))
            } else {
                1.0 - smooth(0.0, 4.2 + 2.0 * k.height, t)
            };
            // Перед разгоном лёгкая ложбинка: она собирает скорость и подсказывает место.
            let dip = -0.22 * bell((t + len + 5.0) / 7.0);
            h += (k.height * up + dip) * (1.0 - smooth(k.half_width, k.half_width + 5.0, s.abs()));
        }
        h
    }
}
impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}
