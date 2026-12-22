//! Телеметрия на синтетическом склоне: `probe [сценарий]`.
#[path = "../tests/common/mod.rs"]
mod common;
use core3d::rig::Bone;
use sim::{Input, Sim};

fn main() {
    let what = std::env::args().nth(1).unwrap_or("carve".into());
    let w = match what.as_str() {
        "jump" => common::kicker(120.0, 2.6),
        "roll" => common::rolling(900.0),
        _ => common::plane(1600.0, 0.25),
    };
    let mut s = Sim::new(&w);
    let dt = 1.0 / 60.0;
    let mut last = None;
    for i in 0..60 * 22 {
        let t = i as f32 * dt;
        let mut inp = Input { pitch: if t < 1.0 { 1.0 } else { 0.0 }, ..Default::default() };
        match what.as_str() {
            "carve" => inp.steer = if t < 5.0 { 0.0 } else if ((t - 5.0) / 2.2) as i32 % 2 == 0 { 1.0 } else { -1.0 },
            "hold" => inp.steer = if t < 5.0 { 0.0 } else { 1.0 },
            "tuck" => inp.pitch = 1.0,
            "brake" => inp.pitch = if t < 7.0 { 1.0 } else { -1.0 },
            "jump" => {
                let z = s.update(&w, &inp, 0.0).pose.pos(Bone::Board).z;
                inp.jump = z > 100.0 && z < 118.0;
                inp.grab = z > 121.0;
            }
            _ => {}
        }
        let f = s.update(&w, &inp, dt);
        let p = f.pose.pos(Bone::Board);
        let turn = last.map_or(0.0, |v: core3d::glam::Vec3| v.cross(f.velocity).y / v.length().max(0.1) / f.velocity.length().max(0.1) / dt);
        last = Some(f.velocity);
        if i % 12 == 0 {
            let h = f.pose.pos(Bone::Pelvis).distance(p);
            println!(
                "{t:5.2} x{:7.1} z{:6.1} gap{:6.2} v{:5.1} edge{:6.1} skid{:6.2} load{:5.2} leg{:5.2} w{:6.2} R{:6.1} air{:4.2} imp{:4.1} {}{}{}",
                p.x, p.z, p.y - w.height(p.x, p.z), f.contact.speed, f.contact.edge.to_degrees(), f.contact.skid, f.contact.load, h, turn,
                f.contact.speed / turn.abs().max(0.01), s.air_time(), f.contact.impact,
                if f.tumbling { "TUMBLE " } else { "" }, if s.switch() { "sw " } else { "" }, if s.parked() { "park" } else { "" }
            );
        }
    }
}
