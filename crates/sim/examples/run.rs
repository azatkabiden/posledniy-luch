//! The autopilot on the real slope: time, speed, falls, jumps and the cost of a step. `run [cruise]
//! [verbose]`
use core3d::rig::Bone;
use sim::{Autopilot, Input, Sim};
use std::time::Instant;

fn main() {
    let w = world::load(&std::path::PathBuf::from(std::env::var_os("LUCH_ROOT").unwrap_or(".".into())).join("cache"));
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut s = Sim::new(&w);
    let mut p = Autopilot::new(&w);
    if let Some(c) = a.first().and_then(|c| c.parse().ok()) {
        p.cruise = c;
    }
    let loud = a.len() > 1;
    println!("{} colliders, route of {} points, finish {:?}", w.colliders.len(), w.route.len(), w.finish);
    let dt = 1.0 / 60.0;
    let mut f = s.update(&w, &Input::default(), dt);
    let (mut t, mut falls, mut cuts, mut airs, mut top) = (0.0f32, 0, 0, 0, 0.0f32);
    let (mut was_down, mut was_air, mut longest, mut path) = (false, 0.0f32, 0.0f32, 0.0f32);
    let (mut cost, mut brain, mut worst, mut n) = (0.0f64, 0.0f64, 0.0f64, 0u32);
    while !s.finished() && t < 600.0 {
        let c = Instant::now();
        let i = p.input(&w, &f);
        brain += c.elapsed().as_secs_f64();
        let c = Instant::now();
        f = s.update(&w, &i, dt);
        let e = c.elapsed().as_secs_f64();
        cost += e;
        worst = worst.max(e);
        n += 1;
        t += dt;
        path += f.contact.speed * dt;
        top = top.max(f.contact.speed);
        let q = f.pose.pos(Bone::Board);
        if f.tumbling && !was_down {
            falls += 1;
            println!("  fall t{t:.1} z{:.0} x{:.0} v{:.1}", q.z, q.x, f.contact.speed);
        }
        if f.camera.cut && t > 1.0 {
            cuts += 1;
            println!("  return t{t:.1} z{:.0} x{:.0}", q.z, q.x);
        }
        was_down = f.tumbling;
        let air = s.air_time();
        if air == 0.0 && was_air > 0.35 {
            airs += 1;
            longest = longest.max(was_air);
            if loud {
                println!("  flight {was_air:.2} s, t{t:.1} z{:.0} v{:.1} impact {:.1}", q.z, f.contact.speed, f.contact.impact);
            }
        }
        was_air = air;
        if loud && n % 60 == 0 {
            println!("t{t:5.0} z{:6.0} x{:6.1} v{:5.1} edge{:5.0} steer{:5.2} pitch{:5.2} tod{:.2} progress{:.3}", q.z, q.x, f.contact.speed, f.contact.edge.to_degrees(), i.steer, i.pitch, f.tod, s.progress(&w));
        }
    }
    println!(
        "arrived {} in {t:.0} s, average {:.1} m/s, maximum {top:.1}, falls {falls}, returns {cuts}, flights {airs} (up to {longest:.2} s), tod {:.2}",
        s.finished(), path / t, f.tod
    );
    println!("update {:.1} µs on average, {:.0} µs at worst; autopilot {:.1} µs", cost / n as f64 * 1e6, worst * 1e6, brain / n as f64 * 1e6);
}
