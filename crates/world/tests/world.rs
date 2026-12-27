//! Properties of the world that the physics, the autopilot and the renderer rely on.
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2};
use std::sync::OnceLock;
use world::{World, generate, jumps, side_trails};

fn world() -> &'static World {
    static W: OnceLock<World> = OnceLock::new();
    W.get_or_init(generate)
}
fn xz(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}
/// Points of the axis, one per metre: (place, direction).
fn axis(w: &World) -> Vec<(Vec2, Vec2)> {
    let mut v = vec![];
    for s in w.route.windows(2) {
        let (a, b) = (xz(s[0]), xz(s[1]));
        let n = (b - a).length().round().max(1.0) as i32;
        v.extend((0..n).map(|k| (a.lerp(b, k as f32 / n as f32), (b - a).normalize())));
    }
    v
}
/// Downhill slope along the ride, in degrees.
fn slope(w: &World, p: Vec2, d: Vec2) -> f32 {
    (-w.near.bspline(p).1.dot(d)).atan().to_degrees()
}
fn by_jump(js: &[world::Jump], p: Vec2) -> bool {
    js.iter().any(|j| {
        let q = p - xz(j.lip);
        let t = q.dot(j.dir);
        (-24.0..14.0).contains(&t) && q.perp_dot(j.dir).abs() < j.half_width + 7.0
    })
}
/// Horizontal distance from a point to a collider.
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

#[test]
fn route_is_always_rideable() {
    let w = world();
    let js = jumps(w);
    let (mut lo, mut hi) = (90.0f32, -90.0f32);
    for (p, d) in axis(w) {
        let s = slope(w, p, d);
        if by_jump(&js, p) || p.y > 3500.0 {
            continue;
        }
        let (a, b) = if p.y < 2500.0 { (9.0, 27.0) } else if p.y < 2620.0 { (6.5, 15.0) } else { (6.5, 12.5) };
        assert!(s > a && s < b, "slope {s:.1}° at z = {:.0}", p.y);
        lo = lo.min(s);
        hi = hi.max(s);
    }
    println!("slope {lo:.1}..{hi:.1}°");
    let drop = w.spawn.y - w.finish.y;
    assert!((850.0..950.0).contains(&drop), "drop {drop}");
    let len: f32 = w.route.windows(2).map(|s| s[0].distance(s[1])).sum();
    assert!((3550.0..4000.0).contains(&len), "length {len}");
}

#[test]
fn route_is_smooth_except_marked_jumps() {
    let w = world();
    let js = jumps(w);
    let ax = axis(w);
    let mut worst = 0.0f32;
    for i in 3..ax.len() - 3 {
        let (p, d) = ax[i];
        if by_jump(&js, p) {
            continue;
        }
        let tan = |k: usize| -w.near.bspline(ax[k].0).1.dot(d);
        let k = (tan(i + 3) - tan(i - 3)) / 6.0;
        worst = worst.max(k.abs());
        // At 15 m/s this is 0.7 g: a noticeable wave, but not a blow.
        assert!(k.abs() < 0.030, "curvature {k:.3} at z = {:.0}", p.y);
    }
    println!("greatest curvature {worst:.4} 1/m");
}

/// There are no steps or bumps anywhere you ride: the second difference of height over a metre is
/// small.
#[test]
fn riding_area_has_no_steps() {
    let w = world();
    let js = jumps(w);
    let stream = side_trails().pop().unwrap();
    let mut worst = (0.0f32, Vec2::ZERO);
    for j in 100..3480usize {
        let p = w.near.node(0, j + 160);
        let axis = w.route.iter().min_by(|a, b| (a.z - p.y).abs().total_cmp(&(b.z - p.y).abs())).unwrap().x;
        let brook = stream.iter().min_by(|a, b| (a.y - p.y).abs().total_cmp(&(b.y - p.y).abs())).unwrap();
        for i in 1..w.near.w - 1 {
            let q = w.near.node(i, j + 160);
            let far = (q.x - axis).abs();
            // The rock band of the cornice, the gully and the house pads live by their own rules.
            if far > if p.y < 1200.0 { 85.0 } else { 170.0 } || by_jump(&js, q) || (q - *brook).length() < 26.0 {
                continue;
            }
            if w.props.iter().any(|h| matches!(h.kind, PropKind::CabinSmall | PropKind::CabinLarge) && xz(h.pos).distance(q) < 16.0) {
                continue;
            }
            let k = (j + 160) * w.near.w + i;
            let h = &w.near.data;
            let b = (h[k + 1] + h[k - 1] - 2.0 * h[k]).abs().max((h[k + w.near.w] + h[k - w.near.w] - 2.0 * h[k]).abs());
            if b > worst.0 {
                worst = (b, q);
            }
        }
    }
    println!("sharpest {:.3} m per metre at {}", worst.0, worst.1);
    assert!(worst.0 < 0.20, "step of {:.2} at {}", worst.0, worst.1);
}

#[test]
fn landings_are_downhill_and_clear() {
    let w = world();
    for j in jumps(w) {
        for t in (8..50).step_by(2) {
            let p = xz(j.lip) + j.dir * t as f32;
            assert!(slope(w, p, j.dir) > 6.0, "flat landing at z = {:.0}, t = {t}: {:.1}°", j.lip.z, slope(w, p, j.dir));
            for tree in &w.trees {
                assert!(xz(tree.pos).distance(p) > j.half_width + 1.0, "tree on the landing at z = {:.0}", j.lip.z);
            }
        }
    }
}

#[test]
fn nothing_stands_on_the_route() {
    let w = world();
    let ax = axis(w);
    for c in &w.colliders {
        let near = ax.iter().map(|(p, _)| gap(c, *p)).fold(f32::MAX, f32::min);
        assert!(near > 3.0, "{c:?} {near:.1} m from the axis");
    }
    for t in side_trails() {
        for p in t {
            let near = w.trees.iter().map(|t| xz(t.pos).distance(p)).fold(f32::MAX, f32::min);
            assert!(near > 3.0, "tree on the trail {p}");
        }
    }
}

#[test]
fn side_trails_flow_downhill() {
    let w = world();
    let js = jumps(w);
    for t in side_trails() {
        for s in t.windows(3) {
            if by_jump(&js, s[1]) {
                continue;
            }
            let g = slope(w, s[1], (s[2] - s[0]).normalize());
            assert!((3.0..34.0).contains(&g), "trail {} slope {g:.1}°", s[1]);
        }
    }
}

/// The riding area has no pits you cannot ride out of: floods the terrain with water and measures
/// how deep the puddles are.
#[test]
fn no_traps_in_the_riding_area() {
    use std::{cmp::Reverse, collections::BinaryHeap};
    let w = world();
    let c = 4;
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
        let axis = w.route.iter().map(|r| xz(*r)).min_by(|a, b| (a.y - p.y).abs().total_cmp(&(b.y - p.y).abs())).unwrap().x;
        if p.y > 0.0 && p.y < 3480.0 && (p.x - axis).abs() < 230.0 && level[k] - at(k) > worst.0 {
            worst = (level[k] - at(k), p);
        }
    }
    println!("deepest pit {:.2} m at {}", worst.0, worst.1);
    assert!(worst.0 < 1.2, "pit of {:.1} m at {}", worst.0, worst.1);
}

#[test]
fn near_and_far_meet_without_a_step() {
    let w = world();
    let (lo, hi) = (w.near.origin, w.near.origin + w.near.size());
    let (mut spline, mut mesh, mut bend) = (0.0f32, 0.0f32, 0.0f32);
    let mut check = |p: Vec2| {
        let (a, ga) = w.near.bspline(p);
        let (b, gb) = w.far.bspline(p);
        spline = spline.max((a - b).abs());
        mesh = mesh.max((a - w.far.bilinear(p)).abs());
        bend = bend.max((ga - gb).length());
    };
    // The outermost spline cell rests on the continuation of the grid, so the comparison is a metre
    // inside.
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
    println!("seam: spline {spline:.3} m, triangles {mesh:.2} m, tilt {bend:.3}");
    assert!(spline < 0.1, "step {spline}");
    assert!(mesh < 2.5, "gap under linear interpolation {mesh}");
    // Inside, the far surface never pokes through the snow.
    for j in (0..w.near.h).step_by(7) {
        for i in (0..w.near.w).step_by(7) {
            let p = w.near.node(i, j);
            let d = (p - lo).min(hi - p).min_element();
            if d >= 48.0 {
                assert!(w.far.bilinear(p) < w.near.data[j * w.near.w + i] - 1.0, "the far mountain sticks out at {p}");
            }
        }
    }
}

#[test]
fn everything_stands_on_the_snow() {
    let w = world();
    let on = |p: Vec3, tol: f32, what: &dyn std::fmt::Debug| {
        let h = w.height(p.x, p.z);
        assert!((p.y - h).abs() < tol, "{what:?}: {:.2} m above the snow", p.y - h);
    };
    for t in &w.trees {
        on(t.pos, 0.1, t);
        assert!((1.5..16.0).contains(&t.height) && (t.variant as usize) < TREE_VARIANTS && (0.0..=1.0).contains(&t.snow));
    }
    for p in w.props.iter().filter(|p| !matches!(p.kind, PropKind::LiftChair | PropKind::Bridge)) {
        on(p.pos, 0.05, p);
    }
    for c in &w.colliders {
        match *c {
            Collider::Cylinder { base, .. } => on(base, 0.1, c),
            Collider::Sphere { center, radius } => on(center, radius, c),
            Collider::Box { center, half, .. } => assert!(center.y + half.y > w.height(center.x, center.z), "{c:?} under the snow"),
        }
    }
    // A lamp post stands where its cylinder does.
    for l in &w.lamps {
        let h = l.pos.y - w.height(l.pos.x, l.pos.z);
        assert!((0.5..4.0).contains(&h), "lamp at a height of {h}");
    }
}

#[test]
fn lamps_light_up_one_after_another() {
    let w = world();
    assert!(w.lamps.len() > 150);
    let mut prev = 0.62;
    for l in &w.lamps {
        assert!((0.62..=0.92).contains(&l.on_at) && l.on_at >= prev - 1e-4);
        prev = l.on_at;
        let p = xz(l.pos);
        assert!(w.lamp_map.contains(p) && w.lamp_map.bilinear(p) > 0.5, "dark under a lamp");
    }
    assert!(w.garlands.iter().all(|g| (7.0..16.0).contains(&g.a.distance(g.b))));
}

#[test]
fn sun_reaches_the_slope() {
    let w = world();
    // The share of axis points open to the sun at the sun height that occurs in this part of the
    // descent.
    let lit = |z0: f32, z1: f32| {
        let v: Vec<bool> = w
            .route
            .iter()
            .filter(|p| p.z > z0 && p.z < z1)
            .map(|p| w.sun_horizon.bilinear(xz(*p)) < core3d::atmosphere::Atmosphere::at(p.z / 1100.0 * 0.25).sun_tan)
            .collect();
        v.iter().filter(|b| **b).count() as f32 / v.len() as f32
    };
    let (ridge, forest) = (lit(0.0, 1100.0), lit(1100.0, 1700.0));
    println!("sun: ridge {ridge:.2}, forest {forest:.2}");
    assert!(ridge > 0.9 && forest > 0.5);
}

#[test]
fn counts_and_landmarks() {
    let w = world();
    println!("{} trees, {} props, {} colliders", w.trees.len(), w.props.len(), w.colliders.len());
    assert!((20_000..=32_000).contains(&w.trees.len()), "{} trees", w.trees.len());
    assert!((6..=10).contains(&w.landmarks.len()));
    let has = |k: PropKind| w.props.iter().any(|p| p.kind == k);
    use PropKind::*;
    for k in [
        CabinSmall, CabinLarge, Chapel, LampPost, LiftPylon, LiftChair, LiftStation, RockA, RockB, RockC, FallenLog, Stump, FencePost, TrailSign, Bench, WoodPile, FirePit, SkiRack,
        Snowman, Barrel, Bridge,
    ] {
        assert!(has(k), "no {k:?}");
    }
    assert!(!w.smoke.is_empty() && !w.cables.is_empty());
    assert_eq!(w.progress(w.spawn), 0.0);
    assert!(w.progress(w.finish) > 0.999);
}

fn digest(w: &World) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |b: &[u8]| {
        for c in b.chunks(8) {
            let mut v = [0u8; 8];
            v[..c.len()].copy_from_slice(c);
            h = (h ^ u64::from_le_bytes(v)).wrapping_mul(0x100_0000_01b3).rotate_left(23);
        }
    };
    for g in [&w.near, &w.far, &w.sun_horizon, &w.far_sun_horizon, &w.lamp_map] {
        eat(bytemuck::cast_slice(&g.data));
        eat(bytemuck::cast_slice(&[g.origin.x, g.origin.y, g.cell]));
    }
    for s in &w.surface.data {
        eat(&[s.groomed, s.powder, s.rock, s.sky]);
    }
    eat(format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", w.trees, w.props, w.lamps, w.garlands, w.cables, w.smoke, w.colliders, w.route, w.landmarks).as_bytes());
    eat(format!("{:?}{:?}{:?}", w.spawn, w.spawn_yaw, w.finish).as_bytes());
    h
}

#[test]
fn deterministic_and_survives_the_cache() {
    let w = world();
    assert_eq!(digest(w), digest(&generate()), "two runs gave different worlds");
    let dir = std::env::temp_dir().join(format!("luch-world-{}", std::process::id()));
    let first = world::load(&dir);
    let t = std::time::Instant::now();
    let second = world::load(&dir);
    println!("loading from the cache {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
    assert_eq!(digest(&first), digest(w));
    assert_eq!(digest(&second), digest(w));
    // A broken file does not crash the game but leads to a new generation.
    let file = dir.join("world.bin");
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    assert_eq!(digest(&world::load(&dir)), digest(w));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The forest stands right by the course on both sides, but not on it.
#[test]
fn forest_walls_the_route() {
    let w = world();
    let ax: Vec<_> = axis(w).into_iter().filter(|(p, _)| (1150.0..2420.0).contains(&p.y)).collect();
    let tall: Vec<(Vec2, f32)> = w.trees.iter().filter(|t| t.height > 6.0).map(|t| (xz(t.pos), t.height)).collect();
    let (mut walled, mut open, mut longest) = ([0usize; 2], 0.0f32, 0.0f32);
    let mut heights = vec![];
    for (p, d) in &ax {
        let mut near = [false; 2];
        for (q, h) in &tall {
            let v = *q - *p;
            let side = v.perp_dot(*d);
            if v.dot(*d).abs() < 9.0 && side.abs() < 16.0 {
                near[(side > 0.0) as usize] = true;
                heights.push(*h);
            }
        }
        walled[0] += near[0] as usize;
        walled[1] += near[1] as usize;
        open = if near[0] || near[1] { 0.0 } else { open + 1.0 };
        longest = longest.max(open);
    }
    heights.sort_by(f32::total_cmp);
    let part = walled.map(|n| n as f32 / ax.len() as f32);
    println!("wall closer than 16 m: {:.0}% and {:.0}% of the path, longest stretch without trees {longest} m, median height {:.1} m", part[0] * 100.0, part[1] * 100.0, heights[heights.len() / 2]);
    assert!(part[0] > 0.55 && part[1] > 0.55, "{part:?}");
    for (i, t) in side_trails().iter().enumerate() {
        let on: Vec<_> = t.iter().filter(|p| (1150.0..2420.0).contains(&p.y)).collect();
        let part = on.iter().filter(|p| tall.iter().filter(|(q, _)| q.distance(***p) < 16.0).count() >= 3).count() as f32 / on.len().max(1) as f32;
        println!("trail {i}: firs nearby on {:.0}% of the path", part * 100.0);
        // The tails of the upper trails at the edge of the forest do not count.
        assert!(on.len() < 12 || part > 0.7, "trail {i}: {part}");
    }
    assert!(longest < 60.0, "{longest}");
    assert!(heights[heights.len() / 2] > 8.0);
}

/// The autopilot rides the whole mountain: the forest has closed in, but the way remains, and the
/// crowns do not push the camera.
#[test]
fn autopilot_gets_down_clean() {
    let w = world();
    for (cruise, sweep) in [(15.5, 6.0), (12.0, 7.0), (18.0, 5.0)] {
        let mut s = sim::Sim::new(w);
        let mut p = sim::Autopilot::new(w);
        (p.cruise, p.sweep) = (cruise, sweep);
        let dt = 1.0 / 60.0;
        let mut f = s.update(w, &sim::Input::default(), dt);
        let (mut t, mut falls, mut down) = (0.0f32, 0, false);
        let (mut dir, mut rate, mut jerk) = (f.camera.dir, 0.0f32, (0.0f32, Vec3::ZERO));
        while !s.finished() && t < 420.0 {
            let i = p.input(w, &f);
            f = s.update(w, &i, dt);
            t += dt;
            falls += (f.tumbling && !down) as u32;
            down = f.tumbling;
            let r = f.camera.dir.angle_between(dir) / dt;
            if t > 0.5 && (r - rate).abs() / dt > jerk.0 {
                jerk = ((r - rate).abs() / dt, f.camera.eye);
            }
            (dir, rate) = (f.camera.dir, r);
        }
        println!("cruise {cruise}: descent {t:.0} s, falls {falls}, camera jerk {:.0} rad/s² at {:.0}", jerk.0, jerk.1);
        assert!(s.finished() && falls == 0 && (200.0..=300.0).contains(&t), "{t:.0} s, falls {falls}");
    }
}
