//! Синтетические миры для проверки физики и картинок.
#![allow(dead_code)]
use core3d::glam::{Vec2, Vec3};
use core3d::grid::Grid;
use core3d::scene::*;

/// Мир по функции высоты: коридор 400 м шириной, длина `len` вдоль +Z.
pub fn world(len: f32, groomed: f32, powder: f32, h: impl Fn(f32, f32) -> f32) -> World {
    let (w, d) = (401usize, len as usize + 81);
    let origin = Vec2::new(-200.0, -40.0);
    let mut near = Grid::filled(origin, 1.0, w, d, 0.0f32);
    for j in 0..d {
        for i in 0..w {
            let p = near.node(i, j);
            near.data[j * w + i] = h(p.x, p.y);
        }
    }
    let s = Surface { groomed: (groomed * 255.0) as u8, powder: (powder * 255.0) as u8, rock: 0, sky: 255 };
    let on = |x: f32, z: f32, near: &Grid<f32>| Vec3::new(x, near.bspline(Vec2::new(x, z)).0, z);
    let route = (0..=(len / 8.0) as usize).map(|i| on(0.0, i as f32 * 8.0, &near)).collect::<Vec<_>>();
    let one = Grid::filled(origin, 100.0, 2, 2, 0.0f32);
    World {
        surface: Grid::filled(origin, 1.0, w, d, s),
        far: one.clone(),
        sun_horizon: one.clone(),
        far_sun_horizon: one.clone(),
        lamp_map: one,
        trees: vec![],
        props: vec![],
        lamps: vec![],
        garlands: vec![],
        cables: vec![],
        smoke: vec![],
        colliders: vec![],
        landmarks: vec![],
        spawn: route[0],
        spawn_yaw: 0.0,
        finish: *route.last().unwrap(),
        route,
        near,
    }
}
pub fn plane(len: f32, slope: f32) -> World {
    world(len, 1.0, 0.0, move |_, z| -z * slope)
}
/// Склон с трамплином: разгон, вылет вверх у z = at, приземление на склон круче.
pub fn kicker(at: f32, height: f32) -> World {
    world(700.0, 0.8, 0.1, move |_, z| {
        let base = -z * 0.27;
        let t = ((z - at + 14.0) / 14.0).clamp(0.0, 1.0);
        let up = height * t * t;
        base + if z <= at { up } else { up * (1.0 - ((z - at) / 1.5).min(1.0)) }
    })
}
pub fn rolling(len: f32) -> World {
    world(len, 0.3, 0.25, |x, z| -z * 0.25 + 0.55 * (z * 0.21 + (x * 0.05).sin()).sin() + 0.8 * (x * 0.11).sin() * (z * 0.043).cos())
}
pub fn tree(world: &mut World, x: f32, z: f32, r: f32) {
    let base = Vec3::new(x, world.height(x, z), z);
    world.colliders.push(Collider::Cylinder { base, radius: r, height: 8.0 });
}
