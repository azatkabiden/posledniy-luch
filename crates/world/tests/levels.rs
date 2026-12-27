//! Свойства уровней истории: по ним можно проехать, они стыкуются, испытания честные.
use core3d::level::*;
use core3d::rig::Bone;
use glam::{Vec2, Vec3, vec2};
use core3d::scene::*;
use std::sync::OnceLock;
use world::{generate_level, level_jumps, level_trails};

fn levels() -> &'static [Level] {
    static L: OnceLock<Vec<Level>> = OnceLock::new();
    // Все трассы: и история, и те, что стоят рядом с ней. У долгого спуска своего мира нет, он едет по чужим.
    L.get_or_init(|| LEVELS.iter().filter(|l| l.course && !l.id.is_trip()).map(|l| generate_level(l.id)).collect())
}
/// Уровни со своей горой: по высоте и свету они в истории на месте, но встык с соседями не стоят.
const APART: [LevelId; 4] = [LevelId::Glacier, LevelId::Pass, LevelId::Park, LevelId::Torchlight];
fn level(id: LevelId) -> &'static Level {
    levels().iter().find(|l| l.data.id == id).unwrap()
}
fn xz(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

/// Расстояние до оси маршрута.
fn off(w: &World, p: Vec2) -> f32 {
    w.route.windows(2).map(|s| {
        let (a, d) = (xz(s[0]), xz(s[1]) - xz(s[0]));
        (p - a - d * ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0)).length()
    }).fold(f32::MAX, f32::min)
}
/// Горизонтальное расстояние от точки до коллайдера.
fn gap(c: &Collider, p: Vec2) -> f32 {
    match *c {
        Collider::Cylinder { base, radius, .. } => xz(base).distance(p) - radius,
        Collider::Sphere { center, radius } => xz(center).distance(p) - radius,
        Collider::Box { center, half, yaw } => {
            let (s, k) = yaw.sin_cos();
            let d = p - xz(center);
            (vec2(k * d.x - s * d.y, s * d.x + k * d.y).abs() - vec2(half.x, half.z)).max(Vec2::ZERO).length()
        }
    }
}

/// Главный маршрут проезжается без падений и возвратов.
#[test]
fn autopilot_rides_every_level() {
    let only = std::env::var("LEVEL").ok().and_then(|v| v.parse::<usize>().ok());
    let (mut bad, mut hurt) = (vec![], 0);
    for (k, Level { world: w, data }) in levels().iter().enumerate().filter(|(k, _)| only.is_none_or(|o| o == k + 1)) {
        let wide = [(15.0, 6.0), (19.0, 5.0), (15.5, 6.0), (14.0, 7.0), (16.0, 4.0), (17.0, 6.0), (18.0, 7.0), (20.0, 3.0), (21.0, 6.0)];
        // Полный перебор манер езды включают при правке трасс: STRESS=1. Там размашистые дуги шире просеки,
        // отдельные касания леса допустимы.
        for (cruise, sweep) in &wide[..if std::env::var_os("STRESS").is_some() { wide.len() } else { 3 }] {
            let mut s = sim::Sim::new(w);
            let mut p = sim::Autopilot::new(w);
            (p.cruise, p.sweep) = (*cruise, *sweep);
            let dt = 1.0 / 60.0;
            let mut f = s.update(w, &sim::Input::default(), dt);
            let (mut t, mut falls, mut cuts, mut down, mut top, mut air) = (0.0f32, 0u32, 0, false, 0.0f32, None::<(f32, Vec3)>);
            let mut airs = vec![];
            while !s.finished() && t < 300.0 {
                let i = p.input(w, &f);
                f = s.update(w, &i, dt);
                t += dt;
                let at = f.pose.pos(Bone::Board);
                if f.tumbling && !down {
                    falls += 1;
                    let near = w.colliders.iter().min_by(|a, b| gap(a, xz(at)).total_cmp(&gap(b, xz(at)))).unwrap();
                    println!("    падение на {:.0} м, {:.1} м/с, удар {:.1}/{:.1}, от оси {:.1} м, рядом {:.1} м {near:?}", at.z - w.spawn.z, f.velocity.length(), f.contact.crash, f.contact.impact, off(w, xz(at)), gap(near, xz(at)));
                }
                if f.camera.cut && t > 0.1 {
                    cuts += 1;
                    println!("    возврат на {:.0} м", at.z - w.spawn.z);
                }
                down = f.tumbling;
                top = top.max(f.velocity.length());
                match (!f.contact.grounded, air) {
                    (true, None) => air = Some((t, at)),
                    (false, Some((from, lip))) => {
                        if t - from > 0.45 {
                            airs.push((lip.z - w.spawn.z, t - from, xz(at).distance(xz(lip))));
                        }
                        air = None;
                    }
                    _ => {}
                }
            }
            println!("{} на {cruise}: {t:.0} с, до {top:.1} м/с, падений {falls}, возвратов {cuts}", data.id.title());
            println!("    полёты: {}", airs.iter().map(|(z, t, d)| format!("{z:.0}: {t:.2} с {d:.0} м")).collect::<Vec<_>>().join(", "));
            let strict = [15.0, 15.5, 19.0].contains(cruise);
            hurt += if strict { falls } else { 0 };
            if !s.finished() || falls > 1 || cuts > 0 || !(85.0..170.0).contains(&t) {
                bad.push(format!("{} на {cruise}: {t:.0} с, падений {falls}, возвратов {cuts}", k + 1));
            }
        }
    }
    // Одно касание леса на пятнадцать заездов решает округление процессора.
    assert!(bad.is_empty() && hurt <= 2, "{bad:#?}, падений {hurt}");
}

/// Точки оси через метр: (место, направление).
fn axis(w: &World) -> Vec<(Vec2, Vec2)> {
    let mut v = vec![];
    for s in w.route.windows(2) {
        let (a, b) = (xz(s[0]), xz(s[1]));
        let n = (b - a).length().round().max(1.0) as i32;
        v.extend((0..n).map(|k| (a.lerp(b, k as f32 / n as f32), (b - a).normalize())));
    }
    v
}
/// Уклон вниз по ходу в градусах.
fn slope(w: &World, p: Vec2, d: Vec2) -> f32 {
    (-w.near.bspline(p).1.dot(d)).atan().to_degrees()
}
/// Рядом с кромкой: разгон, срез, трещина за ним.
fn by_jump(js: &[world::Jump], p: Vec2) -> bool {
    js.iter().any(|j| {
        let q = p - xz(j.lip);
        let t = q.dot(j.dir);
        (-27.0..24.0).contains(&t) && q.perp_dot(j.dir).abs() < j.half_width + 13.0
    })
}
fn bridge(l: &Level) -> Option<&Rail> {
    l.data.rails.iter().find(|r| r.kind == RailKind::Edge && r.width > 1.0)
}
fn by_bridge(l: &Level, p: Vec2) -> bool {
    // Ложбина под мостом и насыпной нижний берег с крутыми боками.
    bridge(l).is_some_and(|b| {
        let (t, side) = (p.y - b.points[0].z, (p.x - b.points[0].x).abs());
        (-4.0..60.0).contains(&t) && side < 16.0
    })
}

#[test]
fn routes_are_rideable_and_smooth() {
    for l in levels() {
        let w = &l.world;
        let js = level_jumps(l.data.id, w);
        let ax = axis(w);
        let free = |p: Vec2| !by_jump(&js, p) && !by_bridge(l, p);
        let (mut lo, mut hi, mut bend, mut worst) = (90.0f32, 0.0f32, 0.0f32, 0.0);
        for i in 3..ax.len() - 3 {
            let (p, d) = ax[i];
            if !free(p) {
                continue;
            }
            let tan = |k: usize| -w.near.bspline(ax[k].0).1.dot(d);
            (lo, hi) = (lo.min(slope(w, p, d)), hi.max(slope(w, p, d)));
            let k = ((tan(i + 3) - tan(i - 3)) / 6.0).abs();
            if k > bend {
                (bend, worst) = (k, p.y - w.spawn.z);
            }
        }
        let len: f32 = w.route.windows(2).map(|s| s[0].distance(s[1])).sum();
        println!("{}: уклон {lo:.1}..{hi:.1}°, кривизна {bend:.4} на {worst:.0} м, путь {len:.0} м, перепад {:.0} м", l.data.id.title(), w.spawn.y - w.finish.y);
        // Факельщики едут медленно: их спуск короче и вдвое положе.
        let calm = l.data.id == LevelId::Torchlight;
        let long = if calm { 1650.0..1900.0 } else { 1900.0..2400.0 };
        let top = if l.data.id == LevelId::Avalanche { 36.0 } else { 27.0 };
        assert!(lo > 0.3 && hi < top && bend < 0.032 && long.contains(&len));
        // Площадь деревни почти плоская, выше неё катится всегда. Замёрзшее озеро плоское всё, но лёд скользит и на двух градусах.
        let least = |p: Vec2| if l.data.id == LevelId::Glacier && p.y > w.spawn.z + 1460.0 { 1.4 } else if calm { 3.5 } else { 5.0 };
        assert!(ax.iter().filter(|(p, _)| p.y < w.finish.z - 90.0 && free(*p)).all(|(p, d)| slope(w, *p, *d) > least(*p)));
    }
    // Кулуар: средняя крутизна между первыми воротами и убежищем.
    let w = &level(LevelId::Avalanche).world;
    let v: Vec<f32> = axis(w).iter().filter(|(p, _)| (280.0..1700.0).contains(&(p.y - w.spawn.z))).map(|(p, d)| slope(w, *p, *d)).collect();
    let mean = v.iter().sum::<f32>() / v.len() as f32;
    println!("кулуар в среднем {mean:.1}°");
    assert!((26.0..31.0).contains(&mean));
}

#[test]
fn landings_are_downhill_and_clear() {
    for l in levels() {
        let w = &l.world;
        for j in level_jumps(l.data.id, w) {
            let near: Vec<&Collider> = w.colliders.iter().filter(|c| gap(c, xz(j.lip)) < 80.0).collect();
            for t in (4..50).step_by(2) {
                let p = xz(j.lip) + j.dir * t as f32;
                if t > 20 || (t > 8 && l.data.id != LevelId::Avalanche) {
                    // За трамплином ледника трещина: её дальняя стенка почти ровная, и выкатиться из неё можно на любом ходу.
                    let least = if l.data.id == LevelId::Glacier && t <= 14 { -6.0 } else { 5.0 };
                    assert!(slope(w, p, j.dir) > least, "{:?}: плоско на {:.0} + {t}: {:.1}°", l.data.id, j.lip.z - w.spawn.z, slope(w, p, j.dir));
                }
                for c in &near {
                    assert!(gap(c, p) > j.half_width.min(9.0) - 1.6, "{:?}: {c:?} на приземлении {:.0} + {t}, {:.1} м", l.data.id, j.lip.z - w.spawn.z, gap(c, p));
                }
            }
        }
    }
}

#[test]
fn nothing_stands_on_the_way() {
    for l in levels() {
        let w = &l.world;
        let ax = axis(w);
        for c in &w.colliders {
            let near = ax.iter().map(|(p, _)| gap(c, *p)).fold(f32::MAX, f32::min);
            assert!(near > 3.0, "{:?}: {c:?} в {near:.1} м от оси", l.data.id);
        }
        for p in level_trails(l.data.id).iter().flatten() {
            let near = w.trees.iter().map(|t| xz(t.pos).distance(*p)).fold(f32::MAX, f32::min);
            assert!(near > 3.0, "дерево на тропе {p}");
        }
    }
}

/// Ступенек нет нигде, где катаются, кроме кромок, заездов на перила и домов.
#[test]
fn riding_area_has_no_steps() {
    for l in levels() {
        let w = &l.world;
        let js = level_jumps(l.data.id, w);
        let built: Vec<(Vec2, f32)> = l
            .data
            .rails
            .iter()
            // Снежный заезд на крышу длиной 19 м, бока у него крутые.
            .flat_map(|r| {
                let roof = r.kind == RailKind::Edge;
                [(xz(r.points[0]), if roof { 20.0 } else { 12.0 }), (xz(*r.points.last().unwrap()), if roof { 17.0 } else { 0.0 })]
            })
            .chain(l.data.stage.iter().filter(|p| p.kind == StageProp::SawmillHall).map(|p| (xz(p.pos), 18.0)))
            .chain(w.props.iter().filter(|h| matches!(h.kind, PropKind::CabinSmall | PropKind::CabinLarge)).map(|h| (xz(h.pos), 16.0)))
            .collect();
        let mut worst = (0.0f32, Vec2::ZERO);
        for j in 170..w.near.h - 400 {
            let p = w.near.node(0, j);
            let axis = w.route.iter().min_by(|a, b| (a.z - p.y).abs().total_cmp(&(b.z - p.y).abs())).unwrap().x;
            for i in 1..w.near.w - 1 {
                let q = w.near.node(i, j);
                // У острия вершины и в кулуаре рядом с трассой уже скалы, а на леднике над стенами стоят изломы.
                let walls = l.data.id == LevelId::Glacier && [(-200.0, 330.0), (944.0, 1240.0)].iter().any(|(a, b)| (*a..*b).contains(&(p.y - w.spawn.z)));
                let wide = if l.data.id == LevelId::Avalanche { 11.0 } else if l.data.id == LevelId::Summit && p.y < w.spawn.z + 300.0 || walls { 16.0 } else { 40.0 };
                if (q.x - axis).abs() > wide || by_jump(&js, q) || by_bridge(l, q) || built.iter().any(|(b, r)| b.distance(q) < *r) {
                    continue;
                }
                let k = j * w.near.w + i;
                if (-4..=4).any(|a: i32| (-4..=4).any(|b: i32| {
                    let near = (k as i32 + 2 * a * w.near.w as i32 + 2 * b).max(0) as usize;
                    let (s, ice) = w.surface.data[near].split();
                    // Скалы и отвесные стены льда: по ним не едут, а вдоль них.
                    s.rock > 30 || (ice > 30 || walls) && w.near.bspline(w.near.node(near % w.near.w, near / w.near.w)).1.length() > 0.6
                })) {
                    continue;
                }
                let h = &w.near.data;
                let b = (h[k + 1] + h[k - 1] - 2.0 * h[k]).abs().max((h[k + w.near.w] + h[k - w.near.w] - 2.0 * h[k]).abs());
                if b > worst.0 {
                    worst = (b, q);
                }
            }
        }
        println!("{:?}: резче всего {:.3} м на {:.0} м, x = {:.0}", l.data.id, worst.0, worst.1.y - w.spawn.z, worst.1.x);
        assert!(worst.0 < 0.20);
    }
}

/// Тихий ход тоже безопасен: кто сполз с края трещины на леднике, мягко приземляется и едет дальше.
#[test]
fn slow_riders_cross_the_crevasses() {
    slowly(LevelId::Glacier, 1000.0);
}
/// На перевале и в парке новичок доезжает до самого низа и ни разу не падает.
#[test]
fn slow_riders_come_down_the_pass_and_the_park() {
    slowly(LevelId::Pass, 1960.0);
    slowly(LevelId::Park, 1960.0);
}
fn slowly(id: LevelId, end: f32) {
    let Level { world: w, data } = level(id);
    for who in [Character::Snowboarder, Character::Skier] {
        for (cruise, sweep) in [(8.0, 0.0), (10.0, 3.0), (12.0, 6.0)] {
            let mut s = sim::Sim::with(w, who);
            s.set_level(data);
            let mut p = sim::Autopilot::new(w);
            (p.cruise, p.sweep) = (cruise, sweep);
            let mut f = s.update(w, &sim::Input::default(), 1.0 / 60.0);
            for i in 0..60 * 400 {
                let at = f.pose.pos(Bone::Board).z - w.spawn.z;
                assert!(!f.tumbling, "{id:?}, {who:?} на {cruise}: упал на {at:.0} м");
                if at > end {
                    break;
                }
                assert!(i < 60 * 399, "{who:?} на {cruise}: застрял на {at:.0} м");
                let input = p.input(w, &f);
                f = s.update(w, &input, 1.0 / 60.0);
            }
        }
    }
}

/// Каждую линию парка проходит и новичок, и быстрый: по прыжкам прямо, мимо перил по любому краю.
#[test]
fn every_line_of_the_park_is_rideable() {
    let Level { world: axis, data } = &level(LevelId::Park);
    // Автопилот держится маршрута: чтобы он поехал по линии, сдвигаем сам маршрут.
    let mut w = generate_level(LevelId::Park).world;
    for (name, side) in [("прыжки", 20.0f32), ("мимо прыжков", 12.5), ("слева от перил", -13.0), ("справа от перил", -20.0)] {
        w.route = axis.route.iter().enumerate().map(|(i, p)| {
            let d = xz(axis.route[(i + 1).min(axis.route.len() - 1)]) - xz(axis.route[i.max(1) - 1]);
            let n = vec2(d.y, -d.x).normalize();
            let at = p.z - axis.spawn.z;
            let k = ((at - 60.0) / 120.0).clamp(0.0, 1.0) * ((1950.0 - at) / 150.0).clamp(0.0, 1.0);
            let q = xz(*p) + n * side * k * k * (3.0 - 2.0 * k);
            Vec3::new(q.x, axis.height(q.x, q.y), q.y)
        }).collect();
        for who in [Character::Snowboarder, Character::Skier] {
            for cruise in [8.0, 12.0, 15.5] {
                let mut s = sim::Sim::with(&w, who);
                s.set_level(data);
                let mut p = sim::Autopilot::new(&w);
                (p.cruise, p.sweep) = (cruise, 0.0);
                let mut f = s.update(&w, &sim::Input::default(), 1.0 / 60.0);
                let mut air = 0.0f32;
                for _ in 0..60 * 400 {
                    let at = f.pose.pos(Bone::Board);
                    assert!(!f.tumbling, "{name}, {who:?} на {cruise}: упал на {:.0} м", at.z - w.spawn.z);
                    if s.finished() {
                        break;
                    }
                    air += if f.contact.grounded { 0.0 } else { 1.0 / 60.0 };
                    let input = p.input(&w, &f);
                    f = s.update(&w, &input, 1.0 / 60.0);
                }
                assert!(s.finished(), "{name}, {who:?} на {cruise}: не доехал");
                println!("{name}, {who:?} на {cruise}: в воздухе {air:.1} с");
            }
        }
    }
}

/// Широкие дуги у фонарей: размашистая езда по перевалу и парку не цепляет ни столба, ни вешки.
#[test]
fn wide_turns_miss_the_lamps() {
    let mut bad = vec![];
    for id in [LevelId::Pass, LevelId::Park] {
        let Level { world: w, data } = level(id);
        for who in [Character::Snowboarder, Character::Skier] {
            for (cruise, sweep) in [(12.0, 7.0), (14.0, 8.0), (17.0, 7.0), (19.0, 6.0)] {
                let mut s = sim::Sim::with(w, who);
                s.set_level(data);
                let mut p = sim::Autopilot::new(w);
                (p.cruise, p.sweep) = (cruise, sweep);
                let mut f = s.update(w, &sim::Input::default(), 1.0 / 60.0);
                let mut near = (f32::MAX, 0.0);
                for _ in 0..60 * 300 {
                    let at = f.pose.pos(Bone::Board);
                    near = w.colliders.iter().filter(|c| matches!(c, Collider::Cylinder { height, .. } if *height == 3.2)).map(|c| (gap(c, xz(at)), at.z - w.spawn.z)).fold(near, |a, b| if b.0 < a.0 { b } else { a });
                    assert!(!f.tumbling, "{id:?}, {who:?} на {cruise}, дуги {sweep}: упал на {:.0} м, до столба {:.1}", at.z - w.spawn.z, near.0);
                    if s.finished() {
                        break;
                    }
                    let input = p.input(w, &f);
                    f = s.update(w, &input, 1.0 / 60.0);
                }
                let line = format!("{id:?}, {who:?} на {cruise}, дуги {sweep}: до столба {:.2} м на {:.0} м", near.0, near.1);
                println!("{line}");
                if !s.finished() || near.0 <= 0.8 {
                    bad.push(line);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Заливаем рельеф водой и меряем лужи: из глубокой ямы не выехать.
#[test]
fn no_traps_near_the_route() {
    use std::{cmp::Reverse, collections::BinaryHeap};
    for l in levels() {
        let w = &l.world;
        let c = 2;
        let (nx, nz) = ((w.near.w - 1) / c + 1, (w.near.h - 1) / c + 1);
        let at = |k: usize| w.near.at(((k % nx) * c) as i32, ((k / nx) * c) as i32);
        let mut level = vec![f32::MAX; nx * nz];
        let mut heap = BinaryHeap::new();
        let key = |h: f32| ((h + 1000.0) * 1000.0) as u64;
        for k in 0..nx * nz {
            let (i, j) = (k % nx, k / nx);
            if i == 0 || j == 0 || i == nx - 1 || j == nz - 1 {
                level[k] = at(k);
                heap.push(Reverse((key(level[k]), k)));
            }
        }
        while let Some(Reverse((_, k))) = heap.pop() {
            let (i, j) = (k % nx, k / nx);
            for (a, b) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                let (x, y) = (i as i32 + a, j as i32 + b);
                if x < 0 || y < 0 || x >= nx as i32 || y >= nz as i32 {
                    continue;
                }
                let q = y as usize * nx + x as usize;
                if level[q] == f32::MAX {
                    level[q] = level[k].max(at(q));
                    heap.push(Reverse((key(level[q]), q)));
                }
            }
        }
        let mut worst = (0.0f32, Vec2::ZERO);
        for k in 0..nx * nz {
            let p = w.near.node((k % nx) * c, (k / nx) * c);
            if p.y < w.spawn.z || p.y > w.finish.z - 120.0 {
                continue;
            }
            let axis = w.route.iter().min_by(|a, b| (a.z - p.y).abs().total_cmp(&(b.z - p.y).abs())).unwrap().x;
            // Стены кулуара изрезаны рёбрами, туда не заехать.
            let wide = if l.data.id == LevelId::Avalanche { 45.0 } else { 90.0 };
            if (p.x - axis).abs() < wide && level[k] - at(k) > worst.0 {
                worst = (level[k] - at(k), p);
            }
        }
        println!("{:?}: яма {:.2} м на {:.0} м, x = {:.0}", l.data.id, worst.0, worst.1.y - w.spawn.z, worst.1.x);
        assert!(worst.0 < 1.2);
    }
}

#[test]
fn rails_are_honest() {
    let mut bad = vec![];
    for l in levels() {
        let w = &l.world;
        let mut worst = (9.0f32, 0.0f32);
        for r in &l.data.rails {
            let (a, b) = (r.points[0], *r.points.last().unwrap());
            let at = format!("{:?} {:?} на {:.0} м", l.data.id, r.kind, a.z - w.spawn.z);
            let len: f32 = r.points.windows(2).map(|s| s[0].distance(s[1])).sum();
            assert!((8.0..=31.0).contains(&len), "{at}: длина {len}");
            for s in r.points.windows(2) {
                let d = s[1] - s[0];
                assert!(d.length() < 1.5 && (d.y < 0.0 || r.kind == RailKind::Edge && d.y < 0.12) && d.z > 0.0, "{at}: звено {d}");
            }
            for s in r.points.windows(3) {
                let turn = (s[1] - s[0]).normalize().angle_between((s[2] - s[1]).normalize());
                if turn > 0.09 {
                    bad.push(format!("{at}: излом {:.1}° на {:.0} м", turn.to_degrees(), s[1].z - a.z));
                }
            }
            let up = |p: Vec3| p.y - w.height(p.x, p.z);
            if r.kind != RailKind::Edge {
                for p in &r.points[2..] {
                    worst = (worst.0.min(up(*p)), worst.1.max(up(*p)));
                    if !(0.30..=0.92).contains(&up(*p)) {
                        bad.push(format!("{at}: {:.2} м над снегом на {:.0} м", up(*p), p.z - a.z));
                    }
                }
            }
            // Перед заездом снег вровень с верхом перил или чуть ниже, на съезде высота посильная.
            let d = xz(r.points[1] - a).normalize();
            let from = xz(a) - d * 0.8;
            let step = a.y - w.height(from.x, from.y) - 0.8 * (r.points[1].y - a.y) / xz(r.points[1] - a).length();
            let most = if r.kind == RailKind::Edge { 0.75 } else { 0.35 };
            if !(-0.12..most).contains(&step) {
                bad.push(format!("{at}: ступень на заезде {step:.2}"));
            }
            let tail = up(b);
            if !(0.02..3.8).contains(&tail) {
                bad.push(format!("{at}: съезд с {tail:.2} м"));
            }
            if r.kind == RailKind::Edge {
                println!("{at}: заезд {step:.2}, съезд {tail:.2}");
            }
            // Коридор до и после свободен.
            let e = xz(b - r.points[r.points.len() - 2]).normalize();
            for (from, dir, n) in [(xz(a), -d, 10), (xz(b), e, 18)] {
                for i in 1..n {
                    let p = from + dir * i as f32;
                    // Перемычка ворот цеха выше головы не мешает.
                    let low = |c: &&Collider| !matches!(**c, Collider::Box { center, half, .. } if center.y - half.y > w.height(p.x, p.y) + 2.8);
                    for c in w.colliders.iter().filter(low) {
                        if gap(c, p) < 0.75 {
                            bad.push(format!("{at}: {c:?} в {i} м от конца, {:.2}", gap(c, p)));
                        }
                    }
                }
            }
        }
        println!("{:?}: {} перил, просвет {:.2}..{:.2} м", l.data.id, l.data.rails.len(), worst.0, worst.1);
    }
    assert!(bad.is_empty(), "{bad:#?}");
    let own = |id: LevelId| {
        let l = level(id);
        l.data.rails.iter().filter(|r| r.points[0].z > l.world.spawn.z && r.points[0].z < l.world.finish.z).count()
    };
    assert!(own(LevelId::Sawmill) >= 14 && own(LevelId::Village) >= 10 && own(LevelId::Summit) >= 1 && own(LevelId::BearForest) >= 3 && own(LevelId::Glacier) >= 4 && own(LevelId::Pass) >= 4 && own(LevelId::Park) >= 18);
}

#[test]
fn events_come_in_order() {
    for l in levels() {
        let (w, d) = (&l.world, &l.data);
        assert!(d.events.windows(2).all(|e| e[0].at <= e[1].at) && d.events.iter().all(|e| (0.0..1.0).contains(&e.at)));
        // Деревне слова не нужны: её огни видно и так.
        assert_eq!(d.events.iter().any(|e| matches!(e.kind, EventKind::Hint(_))), d.id != LevelId::Village);
        for e in &d.events {
            match e.kind {
                EventKind::Hint(p) => assert!([Some(p.text), p.short].iter().flatten().flat_map(|t| [t.ru, t.en]).all(|s| (4..=34).contains(&s.chars().count())), "{p:?}"),
                EventKind::TreeFall { tree, dir } => {
                    // Верхушка не достаёт до другого края: остаётся проезд.
                    let t = &d.loose_trees[tree as usize];
                    let tip = xz(t.pos) + dir * t.height;
                    let ax = axis(w);
                    let (p, a) = *ax.iter().min_by(|a, b| a.0.distance(tip).total_cmp(&b.0.distance(tip))).unwrap();
                    let side = (xz(t.pos) - p).perp_dot(a).signum();
                    let over = -(tip - p).perp_dot(a) * side;
                    let across = Vec2::new(-a.y, a.x) * side;
                    let lane = (0..60).map(|i| i as f32 * 0.25).find(|s| w.colliders.iter().any(|c| gap(c, tip + across * *s) < 0.05)).unwrap_or(15.0);
                    let here = t.pos.z - w.spawn.z;
                    assert!((dir.length() - 1.0).abs() < 1e-3 && dir.dot(a) > 0.1 && over < 5.5, "дерево {tree} на {here:.0} м заходит на {over:.1}");
                    assert!(lane > 3.6, "дерево {tree} на {here:.0} м оставляет {lane:.1} м");
                    let at = e.at * 2000.0;
                    assert!((25.0..75.0).contains(&(here - at)), "дерево {tree} падает за {:.0} м", here - at);
                }
                _ => {}
            }
        }
        let find = |f: &dyn Fn(&EventKind) -> bool| d.events.iter().find(|e| f(&e.kind)).map(|e| e.at);
        match d.id {
            LevelId::Summit => assert!(d.events.iter().all(|e| matches!(e.kind, EventKind::Hint(_))), "на вершине тихо"),
            LevelId::BearForest => {
                let (a, b) = (find(&|k| matches!(k, EventKind::BearStart { .. })).unwrap(), find(&|k| matches!(k, EventKind::BearStop)).unwrap());
                assert!((0.12..0.18).contains(&a) && (0.80..0.90).contains(&b), "{a} {b}");
                assert!((14..=24).contains(&d.loose_trees.len()));
            }
            LevelId::Avalanche => {
                let (a, b) = (find(&|k| matches!(k, EventKind::AvalancheStart { .. })).unwrap(), find(&|k| matches!(k, EventKind::AvalancheStop)).unwrap());
                assert!((0.09..0.15).contains(&a) && (0.86..0.94).contains(&b), "{a} {b}");
            }
            LevelId::Sawmill => assert!(find(&|k| matches!(k, EventKind::LogRoll { .. })).is_some() && bridge(l).is_some()),
            LevelId::Village => assert!(find(&|k| matches!(k, EventKind::Crossing { .. })).is_some() && find(&|k| matches!(k, EventKind::Fireworks { .. })).is_some()),
            _ => {}
        }
        if d.id == LevelId::Torchlight {
            // Собирать и доказывать здесь нечего.
            assert!(d.goals.is_empty() && d.lights.is_empty() && l.world.props.iter().any(|p| p.kind == PropKind::FirePit));
            continue;
        }
        assert!((3..=4).contains(&d.goals.len()));
        println!("{:?}: {} событий, {} огоньков", d.id, d.events.len(), d.lights.len());
        assert!((12..=24).contains(&d.lights.len()));
        for p in &d.lights {
            let h = p.y - w.height(p.x, p.z);
            assert!((0.6..9.0).contains(&h), "огонёк на {:.0} м висит в {h:.1} м", p.z - w.spawn.z);
            assert!(w.colliders.iter().all(|c| sim_gap(c, *p) > 0.5), "огонёк внутри предмета на {:.0} м", p.z - w.spawn.z);
        }
    }
}
/// Расстояние до коллайдера с учётом высоты: выше верха он не мешает.
fn sim_gap(c: &Collider, p: Vec3) -> f32 {
    let top = match *c {
        Collider::Cylinder { base, height, .. } => base.y + height,
        Collider::Sphere { center, radius } => center.y + radius,
        Collider::Box { center, half, .. } => center.y + half.y,
    };
    gap(c, xz(p)).max(p.y - top)
}

#[test]
fn checkpoints_are_safe() {
    for l in levels() {
        let (w, d) = (&l.world, &l.data);
        let js = level_jumps(d.id, w);
        assert!((3..=5).contains(&d.checkpoints.len()));
        let mut last = 0.03;
        for c in &d.checkpoints {
            let (p, here) = (xz(c.pos), c.pos.z - w.spawn.z);
            assert!((c.progress - w.progress(c.pos)).abs() < 1e-3 && c.progress > last && c.progress < 0.93, "{here}");
            last = c.progress;
            assert!((c.pos.y - w.height(p.x, p.y)).abs() < 0.02);
            let dir = vec2(c.yaw.sin(), c.yaw.cos());
            for t in -4..40 {
                let q = p + dir * t as f32;
                assert!(w.colliders.iter().all(|c| gap(c, q) > 2.4), "{:?}: на {here:.0} + {t} м тесно", d.id);
                let s = slope(w, q, dir);
                assert!(s > 4.0 && s < 34.0, "{:?}: на {here:.0} + {t} м уклон {s:.0}°", d.id);
            }
            for j in &js {
                let t = (xz(j.lip) - p).dot(j.dir);
                assert!(!(-12.0..45.0).contains(&t), "{:?}: на {here:.0} м трамплин через {t:.0} м", d.id);
            }
        }
    }
}

#[test]
fn levels_continue_each_other() {
    let chain: Vec<&Level> = levels().iter().filter(|l| !APART.contains(&l.data.id)).collect();
    for s in chain.windows(2) {
        let (a, b) = (&s[0].world, &s[1].world);
        assert!(a.finish.distance(b.spawn) < 0.01, "стык {:?}: {} и {}", s[0].data.id, a.finish, b.spawn);
        assert_eq!(s[0].data.id.tod().1, s[1].data.id.tod().0);
        assert_eq!(a.far.origin, b.far.origin);
        // Снег, деревья и свет ворот в общей полосе совпадают; у самых краёв сетка вливается в дальнюю.
        let (lo, hi) = (b.near.origin + 60.0, a.near.origin + a.near.size() - 60.0);
        let mut q = lo;
        while q.y < hi.y {
            q.x = lo.x;
            while q.x < hi.x {
                assert!((a.height(q.x, q.y) - b.height(q.x, q.y)).abs() < 1e-3, "снег расходится в {q}");
                q.x += 5.0;
            }
            q.y += 5.0;
        }
        let trees = |w: &World| {
            let mut v: Vec<_> = w.trees.iter().filter(|t| xz(t.pos).cmpgt(lo).all() && xz(t.pos).cmplt(hi).all() && t.pos.z < b.spawn.z + 200.0).map(|t| (t.pos.to_array().map(f32::to_bits), t.height.to_bits())).collect();
            v.sort();
            v
        };
        let (ta, tb) = (trees(a), trees(b));
        let same = ta.iter().filter(|t| tb.binary_search(t).is_ok()).count();
        println!("стык после {:?}: {} и {} деревьев рядом, общих {same}", s[0].data.id, ta.len(), tb.len());
        assert!(same as f32 > 0.97 * ta.len().max(tb.len()) as f32);
        let gates = |l: &Level| l.data.stage.iter().filter(|p| p.kind == StageProp::Gate && p.pos.distance(b.spawn) < 30.0).count();
        assert_eq!((gates(&s[0]), gates(&s[1])), (2, 2));
    }
    // Деревня стоит там же, где в свободном спуске.
    let free = world::generate_level(LevelId::Free);
    let last = &level(LevelId::Village).world;
    assert!((free.world.finish.y - last.finish.y).abs() < 1.0 && xz(free.world.finish).distance(xz(last.finish)) < 60.0, "{} {}", free.world.finish, last.finish);
    assert!((3..=6).contains(&free.data.rails.len()) && free.data.events.is_empty());
}

#[test]
fn near_and_far_meet_without_a_step() {
    for l in levels() {
        let w = &l.world;
        let (lo, hi) = (w.near.origin, w.near.origin + w.near.size());
        let (mut step, mut bend) = (0.0f32, 0.0f32);
        let mut check = |p: Vec2| {
            let ((a, ga), (b, gb)) = (w.near.bspline(p), w.far.bspline(p));
            step = step.max((a - b).abs());
            bend = bend.max((ga - gb).length());
        };
        let mut z = lo.y + 2.0;
        while z < hi.y - 2.0 {
            check(vec2(lo.x + 1.0, z));
            check(vec2(hi.x - 1.0, z));
            z += 3.0;
        }
        let mut x = lo.x + 2.0;
        while x < hi.x - 2.0 {
            check(vec2(x, lo.y + 1.0));
            check(vec2(x, hi.y - 1.0));
            x += 3.0;
        }
        let mut poke = (0.0f32, Vec2::ZERO);
        for j in (0..w.near.h).step_by(7) {
            for i in (0..w.near.w).step_by(7) {
                let p = w.near.node(i, j);
                let over = w.far.bilinear(p) - w.near.data[j * w.near.w + i];
                if (p - lo).min(hi - p).min_element() >= 48.0 && over > poke.0 {
                    poke = (over, p);
                }
            }
        }
        println!("{:?}: стык {step:.3} м, наклон {bend:.3}, дальняя торчит на {:.1} м", l.data.id, poke.0);
        assert!(step < 0.15 && poke.0 <= 0.0, "{poke:?}");
    }
}

#[test]
fn everything_stands_on_the_snow() {
    for l in levels() {
        let w = &l.world;
        let up = |p: Vec3| p.y - w.height(p.x, p.z);
        assert!((3_000..=32_000).contains(&w.trees.len()));
        for t in w.trees.iter().chain(&l.data.loose_trees) {
            assert!(up(t.pos).abs() < 0.1 && (1.5..16.0).contains(&t.height) && (t.variant as usize) < TREE_VARIANTS, "{t:?}");
        }
        for p in w.props.iter().filter(|p| !matches!(p.kind, PropKind::LiftChair | PropKind::Bridge)) {
            assert!(up(p.pos).abs() < 0.05, "{p:?}");
        }
        for p in l.data.stage.iter().filter(|p| p.kind != StageProp::RopeBridge) {
            assert!((-1.1..0.15).contains(&up(p.pos)), "{p:?} {:.2}", up(p.pos));
        }
        for c in &w.colliders {
            match *c {
                Collider::Cylinder { base, .. } => assert!(up(base).abs() < 0.1, "{c:?}"),
                Collider::Sphere { center, radius } => assert!(up(center) < radius, "{c:?}"),
                Collider::Box { center, half, .. } => assert!(center.y + half.y > w.height(center.x, center.z), "{c:?} под снегом"),
            }
        }
        for x in &w.lamps {
            assert!((0.5..5.2).contains(&up(x.pos)), "лампа на высоте {}", up(x.pos));
            assert!(w.lamp_map.bilinear(xz(x.pos)) > 0.3, "под лампой темно");
        }
    }
}

/// Код льда занимает место невозможного прежде сочетания. Если оно встретится в чужом мире, снег там вдруг станет льдом.
#[test]
fn ice_is_only_where_it_was_made() {
    for l in levels() {
        let ice = l.world.surface.data.iter().filter(|s| s.ice() > 0.0).count();
        println!("{:?}: льда {ice} м²", l.data.id);
        assert_eq!(ice > 0, l.data.id == LevelId::Glacier);
    }
    assert!(world::generate().surface.data.iter().all(|s| s.ice() == 0.0));
    // По озеру едут почти до финиша, и на оси сплошной лёд.
    let w = &level(LevelId::Glacier).world;
    let lake: Vec<f32> = axis(w).iter().filter(|(p, _)| (1580.0..1980.0).contains(&(p.y - w.spawn.z))).map(|(p, _)| w.surface_at(p.x, p.y).ice()).collect();
    assert!(lake.iter().filter(|i| **i > 0.5).count() as f32 > 0.8 * lake.len() as f32);
}

fn digest(l: &Level) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    let w = &l.world;
    for g in [&w.near, &w.far, &w.sun_horizon, &w.far_sun_horizon, &w.lamp_map] {
        bytemuck::cast_slice::<f32, u8>(&g.data).hash(&mut h);
        g.origin.to_string().hash(&mut h);
    }
    for s in &w.surface.data {
        [s.groomed, s.powder, s.rock, s.sky].hash(&mut h);
    }
    format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", w.trees, w.props, w.lamps, w.garlands, w.cables, w.smoke, w.colliders, w.route, w.landmarks, w.spawn, w.spawn_yaw, w.finish).hash(&mut h);
    let d = &l.data;
    format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", d.rails, d.checkpoints, d.events, d.loose_trees, d.stage, d.lights, d.goals, d.stage_lamps).hash(&mut h);
    h.finish()
}

#[test]
fn deterministic_and_survives_the_cache() {
    let dir = std::env::temp_dir().join(format!("luch-levels-{}", std::process::id()));
    for l in levels() {
        let id = l.data.id;
        assert_eq!(digest(&world::load_level(&dir, id)), digest(l), "{id:?}: первая загрузка");
        let t = std::time::Instant::now();
        let again = world::load_level(&dir, id);
        println!("{id:?} из кеша за {:.0} мс", t.elapsed().as_secs_f32() * 1000.0);
        assert_eq!(digest(&again), digest(l), "{id:?}: из кеша");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
