//! The whole story on autopilot, for each rider: they get there, do not crash into machines, and the camera
//! does not lose them behind the needles.
use core3d::frame::FrameState;
use core3d::glam::{Vec2, Vec3};
use core3d::level::{Character, Level, LEVELS, LevelId, StageProp};
use core3d::rig::Bone;
use core3d::scene::World;
use quest::{Order, Quest, RideFacts};
use std::path::Path;

/// Radius of the dense needles at the share `f` of the height of a fir of height 1: taken from the models.
fn crown(f: f32) -> f32 {
    if (0.06..1.0).contains(&f) { 0.155 * (1.0 - f).powf(0.8) } else { 0.0 }
}
/// A crown hides the point `p` from the camera.
fn behind(w: &World, eye: Vec3, p: Vec3) -> bool {
    let d = p - eye;
    let n = (d.length() / 0.1) as i32;
    w.trees.iter().filter(|t| Vec2::new(t.pos.x - eye.x, t.pos.z - eye.z).length() < 14.0).any(|t| {
        // Half a metre around the rider does not count: they have every right to brush a branch.
        (0..n - 5).any(|i| {
            let q = eye + d * (i as f32 / n as f32) - t.pos;
            Vec2::new(q.x, q.z).length() < crown(q.y / t.height) * t.height
        })
    })
}
fn hidden(w: &World, f: &FrameState) -> bool {
    [Bone::Head, Bone::Chest, Bone::Pelvis].iter().all(|&b| behind(w, f.camera.eye, f.pose.pos(b)))
}

#[derive(Default)]
struct Trip {
    time: f32,
    falls: u32,
    caught: u32,
    /// How long the rider is hidden in all and at a stretch, s.
    lost: f32,
    longest: f32,
    when: f32,
    /// Camera jolt, rad/s and rad/s².
    turn: f32,
    jerk: f32,
    jolt: f32,
    /// Closest to the side of the snowcat, m.
    gap: f32,
}

fn trip(l: &Level, who: Character, cruise: f32, sweep: f32) -> Trip {
    let (w, dt) = (&l.world, 1.0 / 60.0);
    let mut sim = sim::Sim::with(w, who);
    sim.set_level(&l.data);
    let (mut pilot, mut q) = (sim::Autopilot::new(w), Quest::new(l, who));
    (pilot.cruise, pilot.sweep) = (cruise, sweep);
    let mut f = sim.update(w, &sim::Input::default(), dt);
    let mut o = Trip { gap: 99.0, ..Trip::default() };
    let (mut cut, mut down, mut run, mut last, mut rate) = (false, false, 0.0f32, f.camera.dir, 0.0f32);
    let mut up = 0.0;
    for i in 0..60 * 400 {
        o.time = i as f32 * dt;
        pilot.watch(w, q.actors());
        sim.set_actors(q.actors());
        let input = pilot.input(w, &f);
        f = sim.update(w, &input, dt);
        let facts = RideFacts { air: sim.air_time(), down: sim.down(), progress: sim.progress(w), ..Default::default() };
        q.update(l, &f, &facts, dt);
        if f.tumbling && !down {
            o.falls += 1;
            println!("    {who:?} {cruise}: {:.1} s, fell at {:.3}, impact {:.1} m/s", o.time, facts.progress, f.contact.crash);
        }
        down = f.tumbling;
        // Someone lying under a fir may be hidden by its branches.
        up = if f.tumbling { 0.0 } else { up + dt };
        run = if up > 1.0 && hidden(w, &f) { run + dt } else { 0.0 };
        o.lost += if run > 0.0 { dt } else { 0.0 };
        if run > o.longest {
            (o.longest, o.when) = (run, o.time);
        }
        let now = f.camera.dir.angle_between(last) / dt;
        if !f.camera.cut && !cut && o.time > 0.5 {
            o.turn = o.turn.max(now);
            let jerk = (now - rate).abs() / dt;
            if jerk > o.jerk { (o.jerk, o.jolt) = (jerk, o.time); }
        }
        // A cut: the direction jumps, and the rate of turn is worked out anew.
        rate = if f.camera.cut || cut { f32::NAN } else { now };
        last = f.camera.dir;
        cut = f.camera.cut;
        for m in q.actors().moving.iter().filter(|m| m.prop == StageProp::Groomer) {
            // The model: 2.18 m to the sides, from -4.0 to 4.1 along the heading.
            for b in [Bone::Pelvis, Bone::Chest, Bone::FootF, Bone::FootB] {
                let p = m.transform.inverse().transform_point3(f.pose.pos(b));
                let out = Vec2::new(p.x.abs() - 2.18, (p.z - 0.05).abs() - 4.05);
                o.gap = o.gap.min(out.max(Vec2::ZERO).length() + out.max_element().min(0.0));
            }
        }
        while let Some(x) = q.take_order() {
            match x {
                Order::ReturnTo(c, _) => {
                    o.caught += 1;
                    sim.teleport(w, c.progress, 5.0);
                    cut = true;
                }
                Order::Finished(_) => return o,
                _ => {}
            }
        }
    }
    panic!("{} as {who:?}: did not make it", l.data.id.title());
}

/// Processors round differently, and over two kilometres that changes the whole run: an impact with a trunk
/// is there or not. So what is random (falls, branches) is limited over the whole series, and the smoothness
/// of the camera and the machines in every run.
fn tour(who: Character) {
    let mut bad = vec![];
    let (mut falls, mut caught, mut lost) = (0, 0, 0.0);
    // LEVEL=pass or the name of any other course: only that one.
    for id in LEVELS.iter().filter(|l| l.course && std::env::var("LEVEL").map_or(true, |v| v == l.key)).map(|l| l.id) {
        let l = world::load_level(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache"), id);
        for cruise in [15.5, 12.0] {
            let t = trip(&l, who, cruise, 6.0);
            println!(
                "{who:?} {:18} cruise {cruise:4}: {:5.1} s, falls {}, returns {}; behind needles {:.2} s, at a stretch {:.2} s (by {:.1} s); camera {:.2} rad/s, {:.0} rad/s² (at {:.1} s); to the snowcat {:.2} m",
                id.title(), t.time, t.falls, t.caught, t.lost, t.longest, t.when, t.turn, t.jerk, t.jolt, t.gap
            );
            (falls, caught, lost) = (falls + t.falls, caught + t.caught, lost + t.lost);
            if t.falls > 2 || t.caught > 1 || t.longest > 1.3 || t.gap < 0.3 || t.jerk > 80.0 {
                bad.push(format!("{} cruise {cruise}", id.title()));
            }
        }
    }
    assert!(bad.is_empty() && falls <= 4 && caught <= 3 && lost < 2.5, "{bad:?}, falls in all {falls}, returns {caught}, behind needles {lost:.2} s");
}
#[test]
fn snowboarder_rides_the_whole_story() {
    tour(Character::Snowboarder);
}
#[test]
fn skier_rides_the_whole_story() {
    tour(Character::Skier);
}
/// Players often ride off into the forest themselves. Wide arcs lead there too: collisions do not matter
/// here, what matters is that the rider can be seen.
#[test]
fn the_camera_follows_through_the_woods() {
    let l = world::load_level(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache"), LevelId::BearForest);
    let (mut bad, mut lost) = (false, 0.0);
    for who in [Character::Snowboarder, Character::Skier] {
        for sweep in [10.0, 14.0, 18.0] {
            let t = trip(&l, who, 14.0, sweep);
            println!("{who:?} forest, arcs {sweep}: behind needles {:.2} s, at a stretch {:.2} s (by {:.1} s); camera {:.2} rad/s, {:.0} rad/s² (at {:.1} s)", t.lost, t.longest, t.when, t.turn, t.jerk, t.jolt);
            lost += t.lost / 6.0;
            bad |= t.longest > 1.0 || t.jerk > 90.0;
        }
    }
    assert!(!bad && lost < 2.0, "behind needles on average {lost:.2} s per run");
}
