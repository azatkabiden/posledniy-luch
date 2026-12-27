//! The whole run down the real slope on the autopilot.
mod common;
use common::cache;
use core3d::rig::Bone;
use sim::{Autopilot, Input};

#[test]
fn autopilot_rides_the_whole_mountain() {
    let w = world::load(&cache());
    for (cruise, sweep) in [(15.5, 6.0), (12.0, 7.0), (18.0, 5.0)] {
        let mut s = common::hero(&w);
        let mut p = Autopilot::new(&w);
        p.cruise = cruise;
        p.sweep = sweep;
        let dt = 1.0 / 60.0;
        let mut f = s.update(&w, &Input::default(), dt);
        let (mut t, mut falls, mut down, mut cuts, mut tod) = (0.0f32, 0, false, 0, 0.0f32);
        let (mut turn, mut jerk, mut roll, mut side, mut high) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut last = (f.camera.dir, 0.0f32);
        let (mut spike, mut hidden) = (0.0f32, 0u32);
        while !s.finished() && t < 420.0 {
            let i = p.input(&w, &f);
            f = s.update(&w, &i, dt);
            t += dt;
            falls += (f.tumbling && !down) as u32;
            down = f.tumbling;
            cuts += f.camera.cut as u32;
            assert!(f.tod >= tod && f.tod - tod < 0.002, "the time of day jumped");
            tod = f.tod;
            let c = &f.camera;
            let rate = c.dir.angle_between(last.0) / dt;
            if t > 0.5 {
                turn = turn.max(rate);
                jerk = jerk.max((rate - last.1).abs() / dt);
            }
            last = (c.dir, rate);
            let right = c.dir.cross(core3d::glam::Vec3::Y).normalize();
            roll = roll.max(c.up.dot(right).asin().abs());
            assert!(c.eye.y - w.height(c.eye.x, c.eye.z) > 0.5);
            let q = f.pose.pos(Bone::Chest) - c.eye;
            let k = q.dot(c.dir) * (c.fov_y / 2.0).tan();
            let (x, y) = (q.dot(right) / k, q.dot(right.cross(c.dir)) / k);
            side = side.max(x.abs());
            high = high.max(y.abs());
            spike = spike.max(q.length());
            // A trunk or a wall between the camera and the rider.
            hidden += w.trees.iter().any(|b| {
                let d = b.pos - c.eye;
                let a = d.dot(c.dir);
                a > 0.0 && a < q.length() - 0.8 && (d - c.dir * a).length() < 0.5
            }) as u32;
            let b = f.pose.pos(Bone::Board);
            assert!(b.y - w.height(b.x, b.z) > -0.07);
        }
        println!(
            "cruise {cruise}: {t:.0} s, falls {falls}, returns {cuts}; camera: turn up to {turn:.2} rad/s, jerk {jerk:.0} rad/s², roll {:.1}°, rider in the frame |x|<{side:.2} |y|<{high:.2}, up to {spike:.1} m, covered for {hidden} frames",
            roll.to_degrees()
        );
        assert!(s.finished() && (180.0..=330.0).contains(&t) && falls <= 1 && cuts == 0);
        assert!(tod > 0.97 && roll < 0.053 && side < 0.8 && high < 0.6);
        assert!(turn < 1.2 && jerk < 45.0);
    }
}

/// Dense forest: the corridor along the route is narrowed to 12..20 m, the trunks stand like a
/// wall.
#[test]
fn autopilot_threads_a_narrow_forest() {
    let mut w = world::load(&cache());
    let n = w.route.len();
    for i in 1..n - 1 {
        let (p, q) = (w.route[i], w.route[i + 1]);
        if !(1150.0..2450.0).contains(&p.z) {
            continue;
        }
        let right = (q - w.route[i - 1]).cross(core3d::glam::Vec3::Y).normalize();
        for side in [-1.0f32, 1.0] {
            for (j, extra) in [(0.0, 0.0), (0.5, 1.5)] {
                let half = 8.0 + 2.0 * (i as f32 * 0.37 + side).sin() + extra;
                let at = p.lerp(q, j) + right * (side * half);
                let base = core3d::glam::Vec3::new(at.x, w.height(at.x, at.z), at.z);
                w.colliders.push(core3d::scene::Collider::Cylinder { base, radius: 0.3, height: 9.0 });
            }
        }
    }
    for cruise in [12.0, 14.0, 15.5, 17.0, 19.0] {
        let (mut s, mut p) = (common::hero(&w), Autopilot::new(&w));
        p.cruise = cruise;
        let mut f = s.update(&w, &Input::default(), 1.0 / 60.0);
        let (mut t, mut falls, mut hits, mut was) = (0.0f32, 0, 0, false);
        while !s.finished() && t < 420.0 {
            let i = p.input(&w, &f);
            f = s.update(&w, &i, 1.0 / 60.0);
            t += 1.0 / 60.0;
            falls += (f.tumbling && !was) as u32;
            if f.tumbling && !was { println!("fell: z {:.0} v {:.1} in flight {:.2}", f.pose.pos(Bone::Board).z, f.contact.speed, s.air_time()); }
            was = f.tumbling;
            hits += (f.contact.crash > 0.0) as u32;
        }
        println!("narrow forest, cruise {cruise}: {t:.0} s, falls {falls}, touches {hits}");
        assert!(s.finished() && falls == 0);
    }
}
