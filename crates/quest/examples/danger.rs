//! Can the danger be seen: a real level, the autopilot, the physics camera. Prints the episodes when the bear
//! or the avalanche is in the frame. `LUCH_ROOT=shots/danger cargo run -p quest --example danger [level]
//! [speed]`
use core3d::actors::BearBone;
use core3d::frame::Camera;
use core3d::glam::{Vec2, Vec3};
use core3d::level::{Character, STORY};
use core3d::rig::Bone;
use quest::{Boom, Order, Quest, RideFacts};
use std::path::PathBuf;

/// Where a point is in a 16:10 frame, in shares of half the width and height; `None` behind the back.
fn ndc(c: &Camera, p: Vec3) -> Option<Vec2> {
    let (d, right) = (p - c.eye, c.dir.cross(c.up).normalize());
    let (z, k) = (d.dot(c.dir), (c.fov_y * 0.5).tan());
    (z > 0.3).then(|| Vec2::new(d.dot(right) / z / (k * 1.6), d.dot(right.cross(c.dir)) / z / k))
}

fn main() {
    let arg = |i: usize| std::env::args().nth(i).and_then(|a| a.parse::<f32>().ok());
    let (n, cruise) = (arg(1).unwrap_or(2.0) as usize, arg(2).unwrap_or(15.5));
    let quiet = std::env::args().nth(3).is_some();
    let all = std::env::args().nth(3).is_some_and(|a| a == "v");
    let quiet = quiet && !all;
    let root = std::env::var_os("LUCH_ROOT").map_or_else(|| PathBuf::from("shots/danger"), PathBuf::from);
    let l = world::load_level(&root.join("cache"), STORY[n - 1]);
    let w = &l.world;
    let (mut sim, mut pilot, mut q, mut boom) = (sim::Sim::new(w), sim::Autopilot::new(w), Quest::new(&l, Character::Snowboarder), Boom::default());
    pilot.cruise = cruise;
    let dt = 1.0 / 60.0;
    let mut f = sim.update(w, &sim::Input::default(), dt);
    let (mut total, mut run, mut last) = (0.0f32, 0.0f32, Vec3::ZERO);
    let (mut spent, mut frames) = (0.0f32, 0.0f32);
    let (mut last_v, mut was) = (0.0, String::new());
    for i in 0..60 * 400 {
        f = sim.update(w, &pilot.input(w, &f), dt);
        let facts = RideFacts { air: sim.air_time(), down: sim.down(), progress: sim.progress(w), ..Default::default() };
        let t = std::time::Instant::now();
        q.update(&l, &f, &facts, dt);
        let e = t.elapsed().as_secs_f32() * 1e6;
        (spent, frames) = (spent + e, frames + 1.0);
        let a = q.actors();
        let pos = f.pose.pos(Bone::Board);
        f.camera = boom.lift(f.camera, f.pose.pos(Bone::Pelvis), &a.trees, dt);
        let time = i as f32 * dt;
        let mut on = false;
        if let Some(b) = &a.bear {
            let chest = b.bones[BearBone::Chest as usize].w_axis.truncate();
            let at = ndc(&f.camera, chest);
            on = at.is_some_and(|p| p.x.abs() < 0.97 && p.y.abs() < 0.97);
            let d = f.velocity.normalize_or(Vec3::Z);
            let r = b.pos - pos;
            if (on || all) && !quiet && i % 10 == 0 {
                println!("{time:6.2} s {:.0} frame {:.2} {:.2} ahead {:.1} aside {:.1}, {:.1} m/s, rider {:.1} m/s {}{}", pos.z - w.spawn.z, at.unwrap_or_default().x, at.unwrap_or_default().y, r.dot(d), r.dot(d.cross(Vec3::Y)), b.vel.length(), f.velocity.length(), q.mood(), if b.roar { " ROAR" } else { "" });
            }
            if (b.pos - last).length() > 1.2 && last != Vec3::ZERO {
                println!("{time:6.2} jump {:.1} m, {}", (b.pos - last).length(), if on { "IN FRAME" } else { "off screen" });
            }
            if (b.vel.length() - last_v).abs() > 2.0 {
                println!("{time:6.2} speed jolt {last_v:.1} -> {:.1} {}", b.vel.length(), if on { "IN FRAME" } else { "off screen" });
            }
            let mood = q.mood().split(' ').next().unwrap_or_default().to_string();
            if mood != was {
                println!("{time:6.2} s {:.0} {mood}: ahead {:.1} aside {:.1}, {:.1} m/s, rider {:.1} m/s", pos.z - w.spawn.z, r.dot(d), r.dot(d.cross(Vec3::Y)), b.vel.length(), f.velocity.length());
                was = mood;
            }
            (last, last_v) = (b.pos, b.vel.length());
        } else if a.avalanche.is_none() {
            last = Vec3::ZERO;
        }
        if let Some(v) = &a.avalanche {
            // The danger is visible if the front itself or its tongues at the edges are in the frame.
            let side = v.dir.cross(Vec3::Y).normalize_or_zero();
            let arms = ((27.0 - v.gap) / 11.0).clamp(0.0, 1.0) * 34.0;
            let seen = |p: Vec3| ndc(&f.camera, p).is_some_and(|q| q.x.abs() < 1.0 && q.y.abs() < 1.0);
            on = v.height > 1.0 && (seen(v.front + Vec3::Y * v.height * 0.4) || [-1.0f32, 1.0].iter().any(|k| seen(v.front + side * (k * v.half_width * 0.55) + v.dir * arms + Vec3::Y * 2.0)));
            if all && i % 15 == 0 {
                let at = ndc(&f.camera, v.front).unwrap_or(Vec2::splat(9.0));
                println!("{time:6.2} s {:.0} front: gap {:.1}, height {:.1}, width {:.0}, {:.1} m/s, frame {:.2} {:.2}{}, rider {:.1} m/s{}", pos.z - w.spawn.z, v.gap, v.height, v.half_width, v.speed, at.x, at.y, if on { " visible" } else { "" }, f.velocity.length(), if q.glance().is_some() { " GLANCE" } else { "" });
            }
            if (v.front - last).length() > 1.2 && last != Vec3::ZERO {
                println!("{time:6.2} front jump {:.1} m, {}", (v.front - last).length(), if on { "IN FRAME" } else { "off screen" });
            }
            last = v.front;
        }
        if on {
            (total, run) = (total + dt, run + dt);
        } else if run > 0.0 {
            if run > 0.15 {
                println!("{time:6.2} s {:.0}: in frame {run:.2} s", pos.z - w.spawn.z);
            }
            run = 0.0;
        }
        while let Some(o) = q.take_order() {
            match o {
                Order::ReturnTo(c, why) => {
                    println!("{time:6.2} return {why:?} s {:.0} {:.1} m/s", pos.z - w.spawn.z, f.velocity.length());
                    sim.teleport(w, c.progress, 5.0);
                }
                Order::Finished(r) => {
                    println!("finish {:.1} s, in frame {total:.1} s, returns {}, lead {:?}, Quest::update {:.1} µs per frame", r.time, r.returns, q.tally().lead, spent / frames);
                    return;
                }
                _ => {}
            }
        }
    }
    println!("did not make it");
}
