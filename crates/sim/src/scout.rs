//! Разведка для камеры: что ждёт в ближайшие две секунды и как встать, чтобы это было видно.
use crate::grind::Rails;
use crate::math::*;
use crate::ride::{G, Ride};
use crate::route;
use core3d::glam::Vec3;
use core3d::scene::World;

/// На сколько секунд вперёд смотрим: камере нужна почти секунда, чтобы мягко встать.
const SIGHT: f32 = 2.4;
/// Перила узкие, на них целятся раньше.
const RAILS: f32 = 3.0;
/// Полёт короче этого просто кочка.
const HOP: f32 = 0.35;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ahead {
    /// Насколько нужно отойти вбок, 0..1, и с какой стороны цель останется в кадре: < 0 слева от героя, > 0 справа.
    pub aside: f32,
    pub lies: f32,
    /// Отойти нужно ради перил: ради них сторону можно и сменить.
    pub rail: bool,
    /// Насколько нужно подняться, 0..1.
    pub rise: f32,
}

/// Зовётся двадцать раз в секунду, память не выделяет.
pub fn look(world: &World, rails: &Rails, ride: &Ride, at: f32) -> Ahead {
    let mut out = Ahead::default();
    let flat = Vec3::new(ride.vel.x, 0.0, ride.vel.z);
    let speed = flat.length();
    if speed < 3.0 {
        return out;
    }
    let dir = flat / speed;
    let right = dir.cross(Vec3::Y);

    let here = route::ahead(&world.route, at, 0.4 * speed);
    // Перила: и те, к которым едем, и остаток тех, по которым скользим.
    if let Some(s) = ride.slide {
        out.aside = smooth(((s.length - s.s) / speed - 0.15) / 0.4);
        out.rise = out.aside;
        out.rail = true;
    }
    for (start, along) in rails.starts() {
        let d = start - ride.pos;
        let far = d.dot(dir);
        if far < -1.0 || far > speed * RAILS || along.dot(dir) < 0.6 {
            continue;
        }
        // Коридор расширяется: издалека на перила ещё можно свернуть.
        let off = d.dot(right);
        let w = 1.0 - smooth((off.abs() - 1.0 - 0.10 * far.max(0.0)) / 2.0);
        if w > out.aside {
            // Камера стоит между линией трассы и ходом, поэтому перила поперёк трассы сами уходят из-за героя.
            // В ту же сторону и отходим.
            let across = here.dot(along.cross(Vec3::Y));
            out = Ahead { aside: w, lies: off * 0.05 - across, rise: w, rail: true };
        }
    }

    // Полёт: этот и тот, что начнётся на ближайшем перегибе.
    let air = ride.flight.map_or_else(|| leap(world, ride.pos, dir, speed), |f| f.total);
    let up = smooth((air - HOP) / 0.6);
    // Место посадки прячется за героем так же, как перила, но до него далеко, и хватает половины шага.
    if !out.rail {
        (out.aside, out.lies) = (0.8 * up, here.dot(right));
    }
    out.rise = out.rise.max(up);

    // Крутой поворот самой трассы.
    let there = route::ahead(&world.route, at, SIGHT * speed);
    let bend = here.cross(there).y.abs().min(1.0).asin();
    out.rise = out.rise.max(0.7 * smooth((bend - 0.12) / 0.25));
    out
}

/// Сколько продлится ближайший полёт: точка катится по снегу и отрывается там, где он уходит вниз быстрее, чем она падает.
fn leap(world: &World, pos: Vec3, dir: Vec3, speed: f32) -> f32 {
    const STEP: f32 = 1.0;
    let height = |d: f32| {
        let p = pos + dir * d;
        world.height(p.x, p.z)
    };
    let (dt, far) = (STEP / speed, speed * SIGHT);
    let mut y = height(0.0);
    let mut rise = (y - height(-STEP)) / dt;
    let (mut last, mut air, mut most, mut d) = (y, 0.0f32, 0.0f32, 0.0);
    while d < far || air > 0.0 && air < 2.5 {
        d += STEP;
        let ground = height(d);
        rise -= G * dt;
        y += rise * dt;
        if y > ground + 0.04 {
            air += dt;
            most = most.max(air);
        } else {
            (y, rise, air) = (ground, (ground - last) / dt, 0.0);
        }
        last = ground;
    }
    most
}
