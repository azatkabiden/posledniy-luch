//! Danger in plain view: real levels, the autopilot and the physics camera. The bear and the avalanche have
//! to get into the frame by themselves.
use core3d::actors::BearBone;
use core3d::frame::Camera;
use core3d::glam::Vec3;
use core3d::level::{Character, Level, LevelId, STORY};
use core3d::rig::Bone;
use quest::{Boom, Caught, Order, Quest, RideFacts};
use std::path::Path;

fn level(id: LevelId) -> Level {
    world::load_level(&Path::new(env!("CARGO_TARGET_TMPDIR")).join("cache"), id)
}
/// A point in a 16:10 frame.
fn seen(c: &Camera, p: Vec3) -> bool {
    let (d, right) = (p - c.eye, c.dir.cross(c.up).normalize());
    let (z, k) = (d.dot(c.dir), (c.fov_y * 0.5).tan());
    z > 0.3 && (d.dot(right) / z / (k * 1.6)).abs() < 0.97 && (d.dot(right.cross(c.dir)) / z / k).abs() < 0.97
}

struct Shot<'a> {
    t: f32,
    rider: Vec3,
    camera: Camera,
    grounded: bool,
    quest: &'a Quest,
}
/// A whole run of the autopilot; returns the reasons for the returns.
fn descend(l: &Level, cruise: f32, mut see: impl FnMut(&Shot)) -> Vec<Caught> {
    let (w, dt) = (&l.world, 1.0 / 60.0);
    let (mut sim, mut pilot, mut q, mut boom) = (sim::Sim::new(w), sim::Autopilot::new(w), Quest::new(l, Character::Snowboarder), Boom::default());
    pilot.cruise = cruise;
    let mut f = sim.update(w, &sim::Input::default(), dt);
    let mut back = vec![];
    for i in 0..60 * 400 {
        f = sim.update(w, &pilot.input(w, &f), dt);
        let facts = RideFacts { air: sim.air_time(), down: sim.down(), progress: sim.progress(w), ..Default::default() };
        q.update(l, &f, &facts, dt);
        f.camera = boom.lift(f.camera, f.pose.pos(Bone::Pelvis), &q.actors().trees, dt);
        see(&Shot { t: i as f32 * dt, rider: f.pose.pos(Bone::Board), camera: f.camera, grounded: f.contact.grounded, quest: &q });
        while let Some(o) = q.take_order() {
            match o {
                Order::ReturnTo(c, why) => {
                    back.push(why);
                    sim.teleport(w, c.progress, 5.0);
                }
                Order::Finished(_) => return back,
                _ => {}
            }
        }
    }
    panic!("did not make it");
}

#[test]
fn the_bear_runs_in_front_of_the_camera_and_trees_stay_out_of_it() {
    let l = level(LevelId::BearForest);
    for cruise in [9.8f32, 12.0, 15.5, 17.0] {
        let (mut runs, mut run, mut ahead) = (Vec::<f32>::new(), 0.0f32, 0.0f32);
        let (mut last, mut first, mut roar) = (None::<Vec3>, None, 0.0f32);
        let back = descend(&l, cruise, |s| {
            let a = s.quest.actors();
            for t in a.trees.iter() {
                let (root, axis) = (t.transform.w_axis.truncate(), t.transform.y_axis.truncate());
                if axis.normalize().y > 0.95 {
                    continue;
                }
                let f = ((s.camera.eye - root).dot(axis) / axis.length_squared()).clamp(0.0, 1.0);
                let gap = (s.camera.eye - root - axis * f).length();
                let crown = if f < 0.1 { 0.3 } else { 0.14 * axis.length() * (1.0 - f).powf(0.76) };
                assert!(gap > crown, "{cruise}: {:.1} s, the camera is in a crown: {gap:.2} m from the trunk", s.t);
            }
            let Some(b) = &a.bear else { return };
            let on = seen(&s.camera, b.bones[BearBone::Chest as usize].w_axis.truncate());
            if let Some(p) = last.replace(b.pos)
                && on
            {
                assert!((b.pos - p).length() < 0.9, "{cruise}: {:.1} s, jumped {:.1} m within the frame", s.t, (b.pos - p).length());
            }
            if on {
                run += 1.0 / 60.0;
                let way = Vec3::new(s.camera.dir.x, 0.0, s.camera.dir.z).normalize();
                if (b.pos - s.rider).dot(way) > 0.0 {
                    ahead += 1.0 / 60.0;
                    roar += if s.quest.mood().starts_with("Edge") { 1.0 / 60.0 } else { 0.0 };
                }
            } else if run > 0.0 {
                first = first.or(Some(run));
                runs.push(std::mem::take(&mut run));
            }
        });
        let good = runs.iter().filter(|r| **r > 1.4).count();
        println!("{cruise}: ahead of the rider {ahead:.1} s, episodes {runs:.1?}, at the den {first:?}, at the edge {roar:.1} s");
        assert!(back.is_empty(), "{cruise}: {back:?}");
        assert!(ahead > 12.0 && good >= 4, "{cruise}: {ahead} s, episodes {good}");
        assert!(first.is_some_and(|t| t > 2.0) && roar > 0.4);
    }
}

#[test]
fn the_avalanche_starts_in_sight_and_overtakes_along_the_edges() {
    let l = level(LevelId::Avalanche);
    for cruise in [9.8f32, 12.0, 15.5, 17.0] {
        let (mut born, mut down, mut near, mut glances, mut tall, mut last) = (None, 0.0f32, 0.0f32, 0, 0.0f32, None::<Vec3>);
        let back = descend(&l, cruise, |s| {
            let Some(a) = &s.quest.actors().avalanche else { return };
            let core = a.front + Vec3::Y * a.height * 0.4;
            let from = *born.get_or_insert(s.t);
            if s.t == from {
                assert!(seen(&s.camera, core), "{cruise}: the slab cracked outside the frame");
            }
            if let Some(p) = last.replace(a.front) {
                assert!((a.front - p).length() < 1.6, "{cruise}: {:.1} s, the front jumped {:.1} m", s.t, (a.front - p).length());
            }
            if s.t < from + 16.0 && seen(&s.camera, core) {
                down += 1.0 / 60.0;
            }
            near += if a.gap < 18.0 { 1.0 / 60.0 } else { 0.0 };
            if s.quest.glance().is_some() {
                glances += 1;
                assert!(s.grounded || glances > 1);
                tall = tall.max(a.height / a.gap);
            }
        });
        println!("{cruise}: coming down in the frame {down:.1} s, right behind {near:.1} s, glance {glances} frames, height to gap {tall:.2}");
        assert!(back.is_empty(), "{cruise}: {back:?}");
        assert!(down > 2.5 && near > 8.0 && glances > 0 && tall > 0.5, "{cruise}");
    }
}

#[test]
fn any_speed_finishes_every_level_uncaught() {
    for id in STORY {
        let l = level(id);
        for cruise in [9.8f32, 13.0, 17.0] {
            let back = descend(&l, cruise, |_| {});
            println!("{}: {cruise} m/s, returns {back:?}", id.title());
            assert!(!back.iter().any(|c| matches!(c, Caught::Bear | Caught::Avalanche)), "{}: {cruise} m/s, {back:?}", id.title());
        }
    }
}

/// The paws of a running bear do not sink into the fur: not in the gallop, not in a leap, not where the slope
/// breaks.
#[test]
fn paws_of_the_running_bear_stay_out_of_the_fur() {
    use core3d::actors::{BEAR_BIND, BEAR_SCALE};
    let l = level(LevelId::BearForest);
    for cruise in [12.0f32, 15.5] {
        // Shares of the time when 0, 1, 2, 3 and 4 paws stick out of the body, and the longest time without
        // each of them.
        let (mut seen, mut gone, mut worst) = ([0.0f32; 5], [0.0f32; 4], [0.0f32; 4]);
        let mut low = f32::MAX;
        descend(&l, cruise, |s| {
            let Some(b) = s.quest.actors().bear.as_ref().filter(|b| b.vel.length() > 6.0) else { return };
            let mut n = 0;
            let chest = b.bones[BearBone::Chest as usize].w_axis.truncate();
            for (i, paw) in [BearBone::PawL, BearBone::PawR, BearBone::FootL, BearBone::FootR].into_iter().enumerate() {
                // The middle of a paw in the stance pose of the torso: whether it is inside the chest, neck,
                // belly or rump together with the fur.
                let paw = b.bones[paw as usize].transform_point3(Vec3::new(0.0, -0.01, 0.06) * BEAR_SCALE);
                let inside = |bone: BearBone, c: [f32; 3], r: [f32; 3]| {
                    let q = (b.bones[bone as usize].inverse().transform_point3(paw) + BEAR_BIND[bone as usize]) / BEAR_SCALE;
                    ((q - Vec3::from(c)) / (Vec3::from(r) + 0.05)).length() < 1.0
                };
                let hidden = inside(BearBone::Chest, [0.0, 0.73, 0.19], [0.322, 0.365, 0.35])
                    || inside(BearBone::Chest, [0.0, 0.79, 0.42], [0.225, 0.27, 0.17])
                    || inside(BearBone::Spine, [0.0, 0.695, -0.17], [0.325, 0.35, 0.44])
                    || inside(BearBone::Hips, [0.0, 0.782, -0.455], [0.305, 0.315, 0.29]);
                let out = if hidden { 0.0 } else { 1.0 };
                if hidden && i < 2 && std::env::var_os("PAWS").is_some() { println!("{cruise} {:.2} paw {i} {} {:?}", s.t, s.quest.mood(), (b.bones[4].inverse().transform_point3(paw))) }
                n += (out > 0.0) as usize;
                gone[i] = if out > 0.0 { 0.0 } else { gone[i] + 1.0 / 60.0 };
                worst[i] = worst[i].max(gone[i]);
            }
            low = low.min(chest.y - l.world.height(chest.x, chest.z));
            seen[n] += 1.0;
        });
        let all: f32 = seen.iter().sum();
        let share = (seen[3] + seen[4]) / all;
        assert!(share > 0.97 && worst.iter().all(|w| *w < 0.25), "{cruise}: three or more paws are visible {share:.3} of the time, hidden for {worst:.2?} s");
        println!("{cruise}: paws visible {:.2?}, hidden the longest {worst:.2?} s, chest above the snow {low:.2}", seen.map(|x| x / all));
    }
}
