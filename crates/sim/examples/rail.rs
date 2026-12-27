//! The approach to a rail step by step: `rail level number speed offset [jump m]`.
use core3d::glam::Vec3;
use core3d::level::STORY;
use core3d::rig::Bone;
use sim::{Input, Sim};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let cache = std::path::PathBuf::from(std::env::var_os("LUCH_ROOT").unwrap_or(".".into())).join("cache");
    let l = world::load_level(&cache, STORY.get(a[0] as usize).copied().unwrap_or_default());
    let r = &l.data.rails[a[1] as usize];
    let w = &l.world;
    let t = r.points[1] - r.points[0];
    let flat = Vec3::new(t.x, 0.0, t.z).normalize();
    println!("{:?}, grade {:.2}", r.kind, t.y / Vec3::new(t.x, 0.0, t.z).length());
    let mut last = 0.0;
    for q in r.points.windows(2) {
        let d = q[1] - q[0];
        let a = (d.y / Vec3::new(d.x, 0.0, d.z).length()).atan();
        print!("{:.2}m {:.3} ({:+.3}) ", d.length(), a, a - last);
        last = a;
    }
    println!();
    for i in -24..12 {
        let p = r.points[0] + flat * (i as f32 * 0.5);
        print!("{:.1}:{:.2} ", i as f32 * 0.5, w.height(p.x, p.z) - r.points[0].y);
    }
    println!();
    let mut s = Sim::new(w);
    s.set_level(&l.data);
    s.place_at(w, r.points[0] - flat * 15.0 + flat.cross(Vec3::Y) * a[3], flat, a[2]);
    let mut f = s.update(w, &Input::default(), 0.0);
    for i in 0..360 {
        let p = f.pose.pos(Bone::Board) - r.points[0];
        let left = -p.dot(flat);
        f = s.update(w, &Input { jump: a.get(4).is_some_and(|j| left < 8.0 && left > *j), ..Default::default() }, 1.0 / 120.0);
        if i % 6 == 0 {
            let g = s.grind();
            println!("{:.2} s: along {:.2}, aside {:.2}, above the start {:.2}, above the snow {:.2}, speed {:.1} (up {:.1}), flight {:.2}, rail {:?}", i as f32 / 120.0, -left, p.dot(flat.cross(Vec3::Y)), p.y, f.pose.pos(Bone::Board).y - w.height(f.pose.pos(Bone::Board).x, f.pose.pos(Bone::Board).z), f.velocity.length(), f.velocity.y, s.air_time(), g.map(|g| (g.at, g.lean, g.side)));
        }
    }
}
