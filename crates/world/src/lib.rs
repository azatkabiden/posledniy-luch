//! Гора «Последнего луча»: рельеф, расстановка и запечённый свет. Всё детерминировано.
mod bake;
mod cache;
mod curve;
pub mod dims;
mod far;
mod layout;
mod relief;
mod scatter;
mod story;

pub use core3d::scene::World;
pub use layout::Kicker;
pub use story::{cached, generate_level, level_jumps, level_trails, load_level};

use core3d::grid::Grid;
use core3d::scene::{Landmark, Surface};
use curve::{mix, smooth};
use glam::{Vec2, Vec3, vec2, vec3};
use layout::{FINISH_Z, LAMPS_Z, Layout, PISTE_HALF};
use rayon::prelude::*;
use relief::{Relief, vn, zones};
use std::path::{Path, PathBuf};

/// Прямоугольник играбельной сетки. Кратен шагу дальней, чтобы границы совпадали узел в узел.
const LO: Vec2 = vec2(-448.0, -160.0);
const HI: Vec2 = vec2(448.0, 3984.0);

/// Тыл дальней сетки нужен только эрозии и горизонту солнца: гора за стартом закрывает всё, что дальше.
/// Отрезано ровно 4096 м: плитки рельефа в рендере считаются от начала сетки, и при некратном сдвиге
/// грубые уровни брали бы другие узлы, а силуэт пика менялся бы.
const FAR_BACK: f32 = -3904.0;

pub(crate) const NAMES: [&str; 27] = [
    "Последний луч", "Закатный карниз", "Тёплая чаша", "Опушка", "Тихая просека", "Ледяной жёлоб", "Горбатый мостик", "Фонарная улица", "Часовня на пригорке", "Площадь у костра",
    // Дальше места истории.
    "Остриё", "Широкая спина", "Снежный карниз", "Большой прыжок", "Верхняя опушка", "Берлога", "Левая петля", "Правая петля", "Скальные ворота", "Чёрный зуб", "Синяя трещина", "Гребень-убежище",
    "Верхний двор", "Цеха", "Верёвочный мост", "Раскат", "Перила вдоль улицы",
];

pub(crate) fn file(cache_dir: &Path) -> PathBuf {
    cache_dir.join("world.bin")
}
/// Мир из кеша, а если его нет или он устарел, генерация с записью кеша.
pub fn load(cache_dir: &Path) -> World {
    let path = file(cache_dir);
    if let Ok(w) = cache::load(&path) {
        return w;
    }
    let w = generate();
    if let Err(e) = cache::save(&w, &path) {
        eprintln!("world: кеш не записан ({}): {e}", path.display());
    }
    w
}

/// Отмеченные трамплины: точка кромки, направление полёта, высота и половина ширины.
#[derive(Clone, Copy, Debug)]
pub struct Jump {
    pub lip: Vec3,
    pub dir: Vec2,
    pub height: f32,
    pub half_width: f32,
    /// Лежит ли кромка на осевой основного маршрута.
    pub on_route: bool,
}
pub fn jumps(w: &World) -> Vec<Jump> {
    let l = Layout::new();
    lips(&l, &l.kickers, w)
}
fn lips(l: &Layout, kickers: &[Kicker], w: &World) -> Vec<Jump> {
    kickers
        .iter()
        .map(|k| {
            let a = if k.axis == 0 { &l.route } else { &l.trails[k.axis - 1] };
            let s = a.x.slope(k.z);
            let dir = vec2(s, 1.0).normalize();
            let p = vec2(a.x.at(k.z), k.z) + vec2(dir.y, -dir.x) * k.offset;
            Jump { lip: vec3(p.x, w.height(p.x, p.y), p.y), dir, height: k.height, half_width: k.half_width, on_route: k.axis == 0 && k.offset.abs() < k.half_width + 5.0 }
        })
        .collect()
}

/// Осевые боковых троп и ручья (x, z) с шагом 8 м: для автопилота и карты.
pub fn side_trails() -> Vec<Vec<Vec2>> {
    let l = Layout::new();
    l.trails.iter().chain([&l.stream]).map(|t| (0..).map(|k| t.x.z0 + k as f32 * 8.0).take_while(|z| *z <= t.x.z1()).map(|z| vec2(t.x.at(z), z)).collect()).collect()
}

pub fn generate() -> World {
    let clock = std::time::Instant::now();
    let lap = |what: &str| {
        if std::env::var_os("WORLD_TIMING").is_some() {
            eprintln!("{what}: {:.2} с", clock.elapsed().as_secs_f32());
        }
    };
    let relief = Relief::new(Layout::new());
    let mut far = far::generate(&far::Home { origin: vec2(-16000.0, -8000.0), lo: LO, hi: HI, shape: &|p| relief.macro_height(p), body: None });
    lap("дальние горы");

    let near = near_grid(LO, HI, &far, |p| relief.padded(p));
    lap("ближний рельеф");

    let mut things = scatter::build(&relief.l, &near);
    lap("расстановка");
    sink(&mut far, &near);

    let (sun_horizon, far_sun) = (bake::sun_near(&near, &far, &things.trees), bake::sun_far(&far));
    lap("горизонт солнца");
    let (far, far_sun_horizon) = (crop(&far), crop(&far_sun));
    let sky = bake::sky(&near, &things.trees, &relief.l.houses);
    lap("открытость неба");
    let lamp_map = bake::lamps(&near, &relief.l.houses, &mut things);
    things.lamps.sort_by(|a, b| a.pos.z.total_cmp(&b.pos.z));
    lap("лампы");
    let surface = surface(&relief.l, &near, &sky);

    let on = |p: Vec2| vec3(p.x, near.bspline(p).0, p.y);
    let l = &relief.l;
    let route = route(l, &near, 0.0, l.finish());
    let spawn = on(vec2(l.route.x.at(0.0), 0.0));
    let finish = on(l.finish());
    let at = |z: f32, du: f32| on(vec2(l.route.x.at(z) + du, z));
    let chapel = l.houses[0].pos;
    let places = [
        (spawn, 40.0), (at(470.0, 84.0), 60.0), (at(560.0, -175.0), 80.0), (at(1150.0, 0.0), 55.0), (on(vec2(l.trails[0].x.at(1450.0), 1450.0)), 60.0),
        (on(vec2(l.stream.x.at(1580.0), 1580.0)), 45.0), (on(vec2(l.stream.x.at(l.bridge_z), l.bridge_z)), 28.0), (at(LAMPS_Z.0 + 20.0, 0.0), 45.0), (on(chapel), 24.0), (finish, 34.0),
    ];
    let landmarks = places.iter().zip(NAMES).map(|(&(pos, radius), name)| Landmark { pos, radius, name }).collect();
    lap("готово");

    let scatter::Scatter { trees, props, lamps, garlands, cables, smoke, colliders } = things;
    World {
        near, surface, far, sun_horizon, far_sun_horizon, lamp_map, trees, props, lamps, garlands, cables, smoke, colliders, route, landmarks, spawn,
        spawn_yaw: l.route.x.slope(4.0).atan(),
        finish,
    }
}

/// Играбельная сетка с шагом метр. У края она переходит в дальнюю поверхность: одинаковая форма с обеих сторон стыка.
fn near_grid(lo: Vec2, hi: Vec2, far: &Grid<f32>, height: impl Fn(Vec2) -> f32 + Sync) -> Grid<f32> {
    let (w, h) = ((hi.x - lo.x) as usize + 1, (hi.y - lo.y) as usize + 1);
    let data: Vec<f32> = (0..w * h)
        .into_par_iter()
        .map(|k| {
            let p = lo + vec2((k % w) as f32, (k / w) as f32);
            let edge = 1.0 - smooth(1.0, 60.0, (p - lo).min(hi - p).min_element());
            match edge {
                0.0 => height(p),
                1.0 => far.bspline(p).0,
                _ => mix(height(p), far.bspline(p).0, edge),
            }
        })
        .collect();
    Grid { origin: lo, cell: 1.0, w, h, data }
}

fn crop(g: &Grid<f32>) -> Grid<f32> {
    let j = ((FAR_BACK - g.origin.y) / g.cell) as usize;
    Grid { origin: g.node(0, j), cell: g.cell, w: g.w, h: g.h - j, data: g.data[j * g.w..].to_vec() }
}

/// Осевая с равным шагом по длине, а не по Z: прогресс и автопилот идут ровно.
fn route(l: &Layout, near: &Grid<f32>, from: f32, f: Vec2) -> Vec<Vec3> {
    let mut v = vec![];
    let (mut z, mut left) = (from, 0.0f32);
    while z < f.y {
        if left <= 0.0 {
            let x = l.route.x.at(z);
            v.push(vec3(x, near.bspline(vec2(x, z)).0, z));
            left += 8.0;
        }
        z += 0.25;
        left -= 0.25 * (1.0 + l.route.x.slope(z).powi(2)).sqrt();
    }
    v.push(vec3(f.x, near.bspline(f).0, f.y));
    v
}

/// Под играбельной сеткой дальняя поверхность опускается; два крайних ряда узлов не трогаем,
/// от них зависит совпадение на самой границе.
fn sink(far: &mut Grid<f32>, near: &Grid<f32>) {
    let (w, origin, cell) = (far.w, far.origin, far.cell);
    let (lo, hi) = (near.origin, near.origin + near.size());
    far.data.par_iter_mut().enumerate().for_each(|(k, v)| {
        let p = origin + vec2((k % w) as f32, (k / w) as f32) * cell;
        let d = (p - lo).min(hi - p).min_element();
        if d < cell * 1.5 {
            return;
        }
        let (i, j) = ((p.x - lo.x) as i32, (p.y - lo.y) as i32);
        let r = cell as i32 + 2;
        let mut low = f32::MAX;
        for b in (-r..=r).step_by(2) {
            for a in (-r..=r).step_by(2) {
                low = low.min(near.at(i + a, j + b));
            }
        }
        *v = v.min(low - 2.0);
    });
}

fn surface(l: &Layout, near: &Grid<f32>, sky: &Grid<f32>) -> Grid<Surface> {
    let fin = l.finish();
    let data = (0..near.data.len())
        .into_par_iter()
        .map(|k| {
            let p = near.node(k % near.w, k / near.w);
            let (d, ..) = l.route.project(p.x, p.y);
            let zn = zones(p.y);
            let (_, g) = near.bspline(p);
            let slope = g.length();
            let street = smooth(LAMPS_Z.0 - 60.0, LAMPS_Z.0 - 20.0, p.y) * (1.0 - smooth(FINISH_Z - 20.0, FINISH_Z + 5.0, p.y));
            let mut groomed = street * (1.0 - smooth(PISTE_HALF - 0.2, PISTE_HALF + 0.7, d.abs()));
            groomed = groomed.max(1.0 - smooth(24.0, 27.0, (p - fin - vec2(0.0, 4.0)).length()));
            // Утоптанные дорожки от крыльца к улице и плотный наст на боковых тропах.
            let mut packed = 0.0f32;
            if p.y > 2500.0 {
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
            packed = packed.max(0.22 * (1.0 - zn.village) * (1.0 - smooth(2.0, 9.0, d.abs())) * smooth(-10.0, 200.0, p.y));
            let rock = smooth(0.92, 1.30, slope + 0.42 * (vn(p, 9.0, 301) - 0.5) + 0.30 * (vn(p, 3.1, 302) - 0.5)) * smooth(30.0, 60.0, d.abs()) * (1.0 - zn.village);
            // Стенки жёлоба крутые, но снежные.
            let rock = if l.stream.covers(p.y) { rock * smooth(14.0, 24.0, l.stream.project(p.x, p.y).0.abs()) } else { rock };
            // Гребни сдувает, в низинах наметает: кривизна рельефа на 6 м.
            let bump = near.bilinear(p + vec2(6.0, 0.0)) + near.bilinear(p - vec2(6.0, 0.0)) + near.bilinear(p + vec2(0.0, 6.0)) + near.bilinear(p - vec2(0.0, 6.0)) - 4.0 * near.data[k];
            let deep = (0.62 + 0.10 * bump.clamp(-3.0, 3.0) + 0.35 * (vn(p, 27.0, 303) - 0.5)).clamp(0.12, 1.0);
            let powder = deep * (1.0 - 0.95 * groomed) * (1.0 - 0.75 * packed) * (1.0 - rock);
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            Surface { groomed: q(groomed.max(packed)), powder: q(powder), rock: q(rock), sky: q(sky.bilinear(p)) }
        })
        .collect();
    Grid { origin: near.origin, cell: near.cell, w: near.w, h: near.h, data }
}
