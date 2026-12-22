//! Дальние горы. Замысел (где пик, где долина) задаёт поле поднятия, а форму хребтов и ущелий
//! строит водная эрозия: неявная схема stream power, O(n) на шаг, от грубой сетки к точной.
use crate::curve::{mix, smax, smooth};
use crate::relief::{Relief, vn};
use core3d::grid::Grid;
use core3d::noise::{hash2i, noised2};
use glam::{Vec2, vec2};
use rayon::prelude::*;

pub const ORIGIN: Vec2 = Vec2::new(-16000.0, -8000.0);
pub const SIZE: f32 = 32000.0;
pub const CELL: f32 = 16.0;

/// Русло: приходит слева, огибает подножие спуска и уходит точно под солнце, чтобы горизонт там был открыт.
const RIVER: &[Vec2] = &[
    vec2(17000.0, 2600.0), vec2(12500.0, 4300.0), vec2(8600.0, 4300.0), vec2(5200.0, 5500.0), vec2(2300.0, 5150.0), vec2(-300.0, 5650.0), vec2(-2700.0, 6700.0),
    vec2(-4300.0, 8800.0), vec2(-6600.0, 11300.0), vec2(-7600.0, 14500.0), vec2(-10200.0, 18000.0), vec2(-11800.0, 25000.0),
];

struct River {
    pts: Vec<(Vec2, f32)>,
}
impl River {
    fn new() -> Self {
        let mut pts = vec![];
        let mut s = 0.0;
        let n = RIVER.len();
        for i in 0..n - 1 {
            let g = |k: isize| RIVER[(i as isize + k).clamp(0, n as isize - 1) as usize];
            let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
            for k in 0..40 {
                let t = k as f32 / 40.0;
                let p = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
                // Меандры, как у настоящей реки на плоском дне.
                let dir = (c - b).normalize();
                let m = 170.0 * (s / 420.0f32).sin() + 120.0 * (s / 1130.0 + 1.0f32).sin();
                if let Some((q, _)) = pts.last() {
                    s += p.distance(*q);
                }
                pts.push((p + dir.perp() * m, s));
            }
        }
        // Дно падает на 5 м за километр, уровень под деревней −90.
        let home = pts.iter().min_by(|a, b| a.0.x.abs().total_cmp(&b.0.x.abs())).unwrap().1;
        for p in &mut pts {
            p.1 = -90.0 - 0.005 * (p.1 - home);
        }
        Self { pts }
    }
    /// (расстояние до русла, высота воды).
    fn at(&self, p: Vec2) -> (f32, f32) {
        let (mut best, mut y) = (f32::MAX, 0.0);
        for w in self.pts.windows(2) {
            let (a, d) = (w[0].0, w[1].0 - w[0].0);
            let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let e = (p - a - d * t).length_squared();
            if e < best {
                (best, y) = (e, mix(w[0].1, w[1].1, t));
            }
        }
        (best.sqrt(), y)
    }
}

/// Горная гряда замысла: центр, радиус, высота, анизотропия по углу.
struct Peak {
    c: Vec2,
    r: f32,
    h: f32,
    axis: f32,
    long: f32,
}
const PEAKS: &[Peak] = &[
    // Главная вершина: слева впереди со старта, над деревней вечером.
    Peak { c: vec2(3300.0, 10400.0), r: 4300.0, h: 3150.0, axis: 0.35, long: 1.15 },
    Peak { c: vec2(6900.0, 12300.0), r: 3900.0, h: 1650.0, axis: 0.9, long: 1.5 },
    Peak { c: vec2(8600.0, 7900.0), r: 3400.0, h: 1500.0, axis: 1.3, long: 1.4 },
    Peak { c: vec2(12000.0, 11500.0), r: 5200.0, h: 1900.0, axis: 0.5, long: 1.5 },
    Peak { c: vec2(1200.0, 16500.0), r: 5400.0, h: 1500.0, axis: 0.1, long: 1.6 },
    Peak { c: vec2(-2700.0, 14200.0), r: 3300.0, h: 850.0, axis: 0.9, long: 1.5 },
    // Правый берег долины: силуэты справа от солнца.
    Peak { c: vec2(-7700.0, 7200.0), r: 3700.0, h: 1700.0, axis: 2.1, long: 1.5 },
    Peak { c: vec2(-11800.0, 10800.0), r: 4200.0, h: 1900.0, axis: 2.2, long: 1.6 },
    Peak { c: vec2(-6200.0, 2600.0), r: 3600.0, h: 1500.0, axis: 1.7, long: 1.5 },
    // Низкая дальняя гряда под самым солнцем.
    Peak { c: vec2(-8200.0, 21500.0), r: 5200.0, h: 1050.0, axis: 0.1, long: 1.9 },
    // Тыл: за стартом гора продолжается.
    Peak { c: vec2(300.0, -2300.0), r: 3900.0, h: 1950.0, axis: 1.4, long: 1.3 },
    Peak { c: vec2(6500.0, -1500.0), r: 4200.0, h: 1700.0, axis: 1.0, long: 1.5 },
    Peak { c: vec2(-7000.0, -3500.0), r: 4600.0, h: 1700.0, axis: 1.9, long: 1.5 },
];

/// Клык справа от главной вершины и её собственная макушка: узнаваемый силуэт из эталонного кадра.
/// (центр, высота, уклон слева по кадру, уклон справа).
const HORNS: &[(Vec2, f32, f32, f32)] = &[(vec2(3250.0, 10400.0), 4250.0, 1.25, 1.75), (vec2(1900.0, 9900.0), 2720.0, 1.05, 2.5), (vec2(4500.0, 10700.0), 2350.0, 0.95, 0.95)];

fn design(p: Vec2, river: (f32, f32)) -> f32 {
    let (dist, floor) = river;
    let warp = vec2(vn(p, 2600.0, 101), vn(p, 2600.0, 102)) - 0.5;
    let fine = vec2(vn(p, 700.0, 103), vn(p, 700.0, 104)) - 0.5;
    let q = p + warp * 1500.0 + fine * 260.0;
    // Фоновые хребты: шум, гаснущий на собственном градиенте, даёт гладкие долины и сложные гребни.
    let (mut a, mut b, mut d) = (0.0, 1.0, Vec2::ZERO);
    let mut s = q / 3300.0 + 7.3;
    for i in 0..6 {
        let (n, g) = noised2(s, 110 + i);
        d += g;
        a += b * n / (1.0 + d.length_squared());
        b *= 0.5;
        s = vec2(1.6 * s.x - 1.2 * s.y, 1.2 * s.x + 1.6 * s.y);
    }
    let mut h = 760.0 * a.powf(1.35);
    for k in PEAKS {
        let e = q - k.c;
        let (sn, cs) = k.axis.sin_cos();
        let e = vec2((cs * e.x + sn * e.y) / k.long, -sn * e.x + cs * e.y);
        let r = e.length() / k.r;
        if r < 1.25 {
            let t = e.y.atan2(e.x);
            // Рёбра звездой: между ними потом врежутся кары и кулуары.
            let rib = (t * 1.5 + 0.6 + 1.5 * r + k.axis * 3.0).sin().abs() + 0.4 * (t * 3.5 + 2.0 + 4.0 * r).sin().abs();
            let v = (1.0 - r * (0.68 + 0.30 * rib)).max(0.0);
            h = smax(h, k.h * v.powf(1.45) + 0.35 * h, 160.0);
        }
    }
    let q = p + fine * 170.0 + warp * 120.0;
    for (c, top, left, right) in HORNS {
        let e = q - *c;
        // Экранное «вправо» это −X.
        let side = smooth(-140.0, 140.0, -e.x);
        let run = vec2(e.x, e.y * 0.92).length();
        h = smax(h, top - mix(*left, *right, side) * run, 90.0);
    }
    floor + 25.0 + h * smooth(350.0, 3300.0, dist)
}

struct Level {
    n: usize,
    cell: f32,
    h: Vec<f32>,
    /// Замысел, к которому тянет поднятие.
    goal: Vec<f32>,
    /// Насколько жёстко держим форму играбельной горы.
    pin: Vec<f32>,
    home: Vec<f32>,
    /// Предельный уклон породы.
    talus: Vec<f32>,
    floor: Vec<f32>,
}

impl Level {
    fn node(&self, k: usize) -> Vec2 {
        ORIGIN + vec2((k % self.n) as f32, (k / self.n) as f32) * self.cell
    }
    fn is_edge(&self, k: usize) -> bool {
        let (i, j) = (k % self.n, k / self.n);
        i == 0 || j == 0 || i == self.n - 1 || j == self.n - 1
    }
    fn neighbours(&self) -> [(isize, f32); 8] {
        let n = self.n as isize;
        let (a, b) = (self.cell, self.cell * std::f32::consts::SQRT_2);
        [(-1, a), (1, a), (-n, a), (n, a), (-n - 1, b), (-n + 1, b), (n - 1, b), (n + 1, b)]
    }

    /// Заливка впадин с крошечным уклоном: без неё сток рвётся в ямах и ущелья не дорастают до реки.
    fn flood(&mut self) {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let key = |h: f32| ((h + 4096.0) * 256.0) as u32;
        let mut done = vec![false; self.h.len()];
        let mut heap = BinaryHeap::new();
        for k in 0..self.h.len() {
            if self.is_edge(k) {
                done[k] = true;
                heap.push(Reverse((key(self.h[k]), k as u32)));
            }
        }
        let nb = self.neighbours();
        while let Some(Reverse((_, k))) = heap.pop() {
            let k = k as usize;
            for (o, d) in nb {
                let q = k as isize + o;
                if q < 0 || q as usize >= done.len() || done[q as usize] {
                    continue;
                }
                let q = q as usize;
                done[q] = true;
                self.h[q] = self.h[q].max(self.h[k] + 1e-3 * d);
                heap.push(Reverse((key(self.h[q]), q as u32)));
            }
        }
    }

    fn erode(&mut self, steps: usize, flood_every: usize, rate: f32, uplift: f32, spring: f32) {
        let len = self.h.len();
        let nb = self.neighbours();
        for step in 0..steps {
            if flood_every > 0 && step % flood_every == 0 {
                self.flood();
            }
            let recv: Vec<(u32, f32)> = (0..len)
                .into_par_iter()
                .map(|k| {
                    if self.is_edge(k) {
                        return (k as u32, 0.0);
                    }
                    let (mut best, mut to, mut dist) = (0.0, k, 0.0);
                    for (i, (o, d)) in nb.into_iter().enumerate() {
                        let q = (k as isize + o) as usize;
                        // Случайный вес направления: иначе вода течёт только по восьми румбам и гребни ложатся гребёнкой.
                        let s = (self.h[k] - self.h[q]) / d * (0.72 + 0.56 * hash2i(k as i32, i as i32 + step as i32 / 3 * 8, 171));
                        if s > best {
                            (best, to, dist) = (s, q, d);
                        }
                    }
                    (to as u32, dist)
                })
                .collect();
            // Порядок «от устья к истокам» (Braun, Willett 2013).
            let mut start = vec![0u32; len + 1];
            for (k, r) in recv.iter().enumerate() {
                if r.0 as usize != k {
                    start[r.0 as usize + 1] += 1;
                }
            }
            for k in 0..len {
                start[k + 1] += start[k];
            }
            let mut fill = start.clone();
            let mut donors = vec![0u32; len];
            for (k, r) in recv.iter().enumerate() {
                if r.0 as usize != k {
                    donors[fill[r.0 as usize] as usize] = k as u32;
                    fill[r.0 as usize] += 1;
                }
            }
            let mut order: Vec<u32> = Vec::with_capacity(len);
            for (k, r) in recv.iter().enumerate() {
                if r.0 as usize == k {
                    order.push(k as u32);
                }
            }
            let mut i = 0;
            while i < order.len() {
                let k = order[i] as usize;
                order.extend_from_slice(&donors[start[k] as usize..start[k + 1] as usize]);
                i += 1;
            }
            let mut area = vec![self.cell * self.cell * 1e-6; len];
            for &k in order.iter().rev() {
                let r = recv[k as usize].0;
                if r != k {
                    area[r as usize] += area[k as usize];
                }
            }
            for &k in &order {
                let k = k as usize;
                let (r, d) = recv[k];
                let r = r as usize;
                // Поднятие тянет к замыслу, а не растит бесконечно: силуэты остаются такими, как задуманы.
                let mut h = self.h[k] + uplift * (self.goal[k] - self.h[k]).max(0.0);
                if r != k {
                    // Площадь ограничена: иначе главные притоки пилят каньоны, каких в снежных горах нет.
                    // Русло рождается только с порога площади: выше него гладкие снежные склоны, а не сплошные промоины.
                    let f = rate * (area[k] - spring).clamp(0.0, 12.0).powf(0.45) / d * 1000.0;
                    h = (h + f * self.h[r]) / (1.0 + f);
                    h = h.min(self.h[r] + self.talus[k] * d);
                }
                self.h[k] = mix(h.max(self.floor[k]), self.home[k], self.pin[k]);
            }
            self.settle(1, 0.22);
        }
    }

    /// Осыпание и снег: лёгкая диффузия там, где не скала.
    fn settle(&mut self, steps: usize, k: f32) {
        let n = self.n;
        for _ in 0..steps {
            let h = &self.h;
            let next: Vec<f32> = (0..h.len())
                .into_par_iter()
                .map(|i| {
                    if self.is_edge(i) {
                        return h[i];
                    }
                    let gx = (h[i + 1] - h[i - 1]) / (2.0 * self.cell);
                    let gy = (h[i + n] - h[i - n]) / (2.0 * self.cell);
                    let soft = 1.0 - smooth(0.45, 0.95, (gx * gx + gy * gy).sqrt());
                    let m = 0.25 * (h[i - 1] + h[i + 1] + h[i - n] + h[i + n]);
                    mix(h[i], m, k * soft * (1.0 - self.pin[i]))
                })
                .collect();
            self.h = next;
        }
    }
}

fn bicubic(src: &[f32], n: usize, x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let g = |a: i32, b: i32| src[b.clamp(0, n as i32 - 1) as usize * n + a.clamp(0, n as i32 - 1) as usize];
    let c = |a: f32, b: f32, c: f32, d: f32, t: f32| b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
    let r = |b: i32| c(g(i as i32 - 1, b), g(i as i32, b), g(i as i32 + 1, b), g(i as i32 + 2, b), u);
    c(r(j as i32 - 1), r(j as i32), r(j as i32 + 1), r(j as i32 + 2), v)
}

/// Плоское дно долины с руслом, врезанным на несколько метров.
fn floor_at(p: Vec2, (dist, y): (f32, f32)) -> f32 {
    let rise = 0.030 * smax(dist - 260.0, 0.0, 200.0);
    y + 3.5 + rise + 7.0 * (vn(p, 380.0, 131) - 0.5) * smooth(60.0, 400.0, dist) - 5.0 * (1.0 - smooth(18.0, 46.0, dist))
}

/// Расстояние вне прямоугольника играбельной сетки.
fn outside(p: Vec2, lo: Vec2, hi: Vec2) -> f32 {
    (lo - p).max(p - hi).max(Vec2::ZERO).length()
}

pub fn generate(relief: &Relief, lo: Vec2, hi: Vec2) -> Grid<f32> {
    let river = River::new();
    // Поле реки гладкое: считаем грубо, дальше интерполируем.
    let rn = (SIZE / 64.0) as usize + 1;
    let near_river: Vec<(f32, f32)> = (0..rn * rn).into_par_iter().map(|k| river.at(ORIGIN + vec2((k % rn) as f32, (k / rn) as f32) * 64.0)).collect();

    let build = |cell: f32, prev: Option<&Level>| -> Level {
        let n = (SIZE / cell) as usize + 1;
        let rows: Vec<[f32; 6]> = (0..n * n)
            .into_par_iter()
            .map(|k| {
                let p = ORIGIN + vec2((k % n) as f32, (k / n) as f32) * cell;
                let rv = if cell < 64.0 && near_river[((p.y - ORIGIN.y) / 64.0) as usize * rn + ((p.x - ORIGIN.x) / 64.0) as usize].0 > 700.0 {
                    let q = (p - ORIGIN) / 64.0;
                    let (i, j) = ((q.x as usize).min(rn - 2), (q.y as usize).min(rn - 2));
                    let (u, v) = (q.x - i as f32, q.y - j as f32);
                    let g = |a: usize, b: usize| near_river[(j + b) * rn + i + a];
                    let f = |s: fn(&(f32, f32)) -> f32| mix(mix(s(&g(0, 0)), s(&g(1, 0)), u), mix(s(&g(0, 1)), s(&g(1, 1)), u), v);
                    (f(|a| a.0), f(|a| a.1))
                } else {
                    river.at(p)
                };
                let floor = floor_at(p, rv);
                let out = outside(p, lo, hi);
                let pin = 1.0 - smooth(24.0, 800.0, out);
                let home = if pin > 0.0 { smax(relief.macro_height(p), floor, 60.0) } else { 0.0 };
                let goal = design(p, rv);
                let hard = vn(p, 900.0, 141);
                let hero = 1.0 - smooth(900.0, 3200.0, (p - PEAKS[0].c).length());
                let talus = mix(0.62, 1.15, smooth(0.25, 0.8, hard)) + 0.35 * (vn(p, 170.0, 142) - 0.5) + 0.60 * hero + 1.0 * (1.0 - smooth(400.0, 1000.0, (p - HORNS[1].0).length()));
                let h = match prev {
                    None => goal,
                    Some(l) => {
                        let q = (p - ORIGIN) / l.cell;
                        bicubic(&l.h, l.n, q.x, q.y) + (hash2i((k % n) as i32, (k / n) as i32, 151) - 0.5) * cell * 0.10
                    }
                };
                [mix(h, home, pin.min(0.999_999)), goal, pin * pin, home, talus, floor]
            })
            .collect();
        let col = |c: usize| rows.iter().map(|r| r[c]).collect::<Vec<f32>>();
        let mut l = Level { n, cell, h: col(0), goal: col(1), pin: col(2), home: col(3), talus: col(4), floor: col(5) };
        // Полная жёсткость только внутри прямоугольника с запасом, дальше мягкое притяжение за шаг.
        for k in 0..l.pin.len() {
            let out = outside(l.node(k), lo, hi);
            l.pin[k] = if out < 24.0 { 1.0 } else { l.pin[k] * 0.3 };
        }
        l
    };

    let mut a = build(64.0, None);
    a.erode(60, 6, 0.16, 0.06, 0.035);
    let mut b = build(32.0, Some(&a));
    drop(a);
    b.erode(20, 7, 0.16, 0.06, 0.030);
    b.settle(2, 0.5);
    let mut c = build(CELL, Some(&b));
    drop(b);
    c.erode(6, 0, 0.10, 0.05, 0.022);
    c.settle(3, 0.6);

    // Мелкий скальный рисунок на крутом: рёбра и кулуары в две-три ячейки.
    let n = c.n;
    let data: Vec<f32> = (0..n * n)
        .into_par_iter()
        .map(|k| {
            if c.is_edge(k) || c.pin[k] >= 1.0 {
                return c.h[k];
            }
            let p = c.node(k);
            let gx = (c.h[k + 1] - c.h[k - 1]) / (2.0 * CELL);
            let gy = (c.h[k + n] - c.h[k - n]) / (2.0 * CELL);
            let steep = smooth(0.55, 1.1, (gx * gx + gy * gy).sqrt());
            if steep <= 0.0 {
                return c.h[k];
            }
            let r = 1.0 - (2.0 * vn(p, 95.0, 161) - 1.0).abs();
            let r2 = 1.0 - (2.0 * vn(p, 44.0, 162) - 1.0).abs();
            c.h[k] + steep * (1.0 - c.pin[k]) * (26.0 * (r * r - 0.35) + 9.0 * (r2 - 0.5))
        })
        .collect();
    Grid { origin: ORIGIN, cell: CELL, w: n, h: n, data }
}
