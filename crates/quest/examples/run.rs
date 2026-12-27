//! A real level with the autopilot: a log of events and a map in shots/quest. `cargo run -p quest --example
//! run [1..5]`
mod draw;
use core3d::glam::Vec3;
use core3d::level::{Character, STORY};
use core3d::rig::Bone;
use core3d::scene::Collider;
use draw::*;
use quest::{Order, Quest, RideFacts};
use std::path::Path;

fn main() {
    let only: Option<usize> = std::env::args().nth(1).and_then(|a| a.parse().ok());
    let cache = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache");
    for (k, id) in STORY.into_iter().enumerate().filter(|(k, _)| only.is_none_or(|o| o == k + 1)) {
        let l = world::load_level(&cache, id);
        let w = &l.world;
        let mut sim = sim::Sim::new(w);
        let mut pilot = sim::Autopilot::new(w);
        let mut q = Quest::new(&l, Character::Snowboarder);
        let dt = 1.0 / 60.0;
        let mut f = sim.update(w, &sim::Input::default(), dt);
        let (z0, m) = (w.spawn.z, 1.0);
        let mid = w.route.iter().map(|p| p.x).sum::<f32>() / w.route.len() as f32;
        let mut img = Img::new(((w.finish.z - z0) * m) as usize + 60, 460, Vec3::new(0.86, 0.89, 0.95));
        let to = |p: Vec3| ((p.z - z0) * m + 20.0, 230.0 - (p.x - mid) * m * 1.6);
        for c in &w.colliders {
            if let Collider::Cylinder { base, .. } = c {
                let p = to(*base);
                img.dot(p.0, p.1, 1.2, Vec3::new(0.25, 0.42, 0.3));
            }
        }
        println!("{}: {} events, {} lights, {} pines", id.title(), l.data.events.len(), l.data.lights.len(), l.data.loose_trees.len());
        let (mut closest, mut rumble, mut spent, mut n) = (f32::MAX, 0.0f32, std::time::Duration::ZERO, 0u32);
        let mut worst = std::time::Duration::ZERO;
        for i in 0..60 * 240 {
            f = sim.update(w, &pilot.input(w, &f), dt);
            let facts = RideFacts { air: sim.air_time(), down: sim.down(), progress: sim.progress(w), ..Default::default() };
            let t = std::time::Instant::now();
            q.update(&l, &f, &facts, dt);
            let e = t.elapsed();
            let a = q.actors();
            (spent, worst, n) = (spent + e, worst.max(e), n + 1);
            rumble = rumble.max(a.rumble);
            let pos = f.pose.pos(Bone::Board);
            let time = i as f32 * dt;
            let p = to(pos);
            img.dot(p.0, p.1, 1.0, Vec3::new(0.85, 0.3, 0.2));
            if let Some(b) = &a.bear {
                let p = to(b.pos);
                img.dot(p.0, p.1, 1.0, Vec3::new(0.35, 0.2, 0.1));
                closest = closest.min(b.gap.abs().max((b.pos - pos).length()));
                if i % 120 == 0 || (std::env::var("LOG").is_ok_and(|v| v.split_once('-').is_some_and(|(a, b)| (a.parse().unwrap_or(0.0)..b.parse().unwrap_or(0.0)).contains(&time))) && i % 6 == 0) {
                    println!("  {time:6.1} bear: {} gap {:.1} m, straight {:.1} m, {:.1} m/s, rider {:.1} m/s", if facts.down { "(down)" } else { "" }, b.gap, (b.pos - pos).length(), b.vel.length(), f.velocity.length());
                }
            }
            if let Some(v) = &a.avalanche {
                closest = closest.min(v.gap);
                if i % 180 == 0 {
                    println!("  {time:6.1} avalanche: gap {:.1} m, {:.1} m/s, height {:.1}, rider {:.1} m/s", v.gap, v.speed, v.height, f.velocity.length());
                }
            }
            for t in a.trees.iter() {
                let d = t.transform.w_axis.truncate() - pos;
                if t.crack {
                    println!("  {time:6.1} pine {} cracks {:.0} m away", t.index, d.z);
                }
                if t.impact > 0.0 {
                    let (a, b) = (t.transform.w_axis.truncate(), t.transform.transform_point3(Vec3::Y));
                    println!("  {time:6.1} pine {} fell at {:.0} m/s, {:.0} m to its line, length {:.0} m", t.index, t.impact, (a.z + b.z) * 0.5 - pos.z, (a - b).length());
                    img.line(to(a), to(b), 1.0, Vec3::new(0.1, 0.3, 0.7));
                }
            }
            for m in a.moving.iter() {
                let p = to(m.transform.w_axis.truncate());
                img.dot(p.0, p.1, 0.7, Vec3::new(0.8, 0.55, 0.1));
            }
            let mut end = false;
            while let Some(o) = q.take_order() {
                println!("  {time:6.1} {:.2} {o:?}", facts.progress);
                match o {
                    Order::ReturnTo(c, _) => sim.teleport(w, c.progress, 0.0),
                    Order::Finished(_) => end = true,
                    _ => {}
                }
            }
            if end {
                break;
            }
        }
        println!("  closest {closest:.1} m, shaking up to {rumble:.2}, {:?} on average, {worst:?} at worst, {:?}", spent / n.max(1), q.tally());
        img.save(&format!("run-{}", k + 1));
    }
}
