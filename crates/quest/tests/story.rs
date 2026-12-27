//! The behaviour of a whole level: the chase, pines, the avalanche, returns, goals, independence from the
//! frame rate.
mod common;
use common::*;
use core3d::actors::{BEAR_BIND, BEAR_PARENT, BearBone};
use core3d::glam::{Vec2, Vec3};
use core3d::level::*;
use core3d::noise::Rng;
use core3d::scene::Collider;
use quest::{Caught, Order, Quest, RideFacts};

/// Rides for `secs` seconds; `see` sees every frame, and the requests are collected.
fn run(l: &Level, q: &mut Quest, d: &mut Doll, secs: f32, hz: f32, speed: impl Fn(f32) -> f32, mut see: impl FnMut(&Quest, &Doll)) -> Vec<(f32, Order)> {
    let dt = 1.0 / hz;
    let (t0, mut out) = (d.t, Vec::new());
    for _ in 0..(secs * hz) as usize {
        d.ride(l, speed(d.t - t0), dt);
        let f = d.frame(l, dt);
        q.update(l, &f, &RideFacts { progress: d.progress(l), down: false, ..Default::default() }, dt);
        see(q, d);
        while let Some(o) = q.take_order() {
            out.push((d.t - t0, o));
        }
    }
    out
}
fn caught(o: &[(f32, Order)]) -> Option<(f32, Caught)> {
    o.iter().find_map(|(t, o)| if let Order::ReturnTo(_, c) = o { Some((*t, *c)) } else { None })
}

#[test]
fn bones_keep_length_feet_do_not_slip_joints_stay_in_range() {
    let l = forest();
    let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 60.0));
    let mut held: [Option<Vec3>; 4] = [None; 4];
    let paws = [BearBone::PawL, BearBone::PawR, BearBone::FootL, BearBone::FootR];
    let mut was = 0u8;
    let mut stats = (0usize, 0.0f32, 0.0f32, 0u32);
    run(&l, &mut q, &mut d, 75.0, 120.0, |t| 13.0 + 3.0 * (t * 0.4).sin(), |q, _| {
        let Some(b) = &q.actors().bear else { return };
        let p = |b2: BearBone| b.bones[b2 as usize].w_axis.truncate();
        for (i, par) in BEAR_PARENT.iter().enumerate() {
            let (want, got) = ((BEAR_BIND[i] - BEAR_BIND[*par as usize]).length(), (p(BearBone::ALL[i]) - p(*par)).length());
            assert!((want - got).abs() < 2e-3, "{:?}: {got} instead of {want}", BearBone::ALL[i]);
            assert!(b.bones[i].is_finite());
            let m = b.bones[i];
            assert!((m.x_axis.truncate().length() - 1.0).abs() < 1e-3 && (m.determinant() - 1.0).abs() < 3e-3);
        }
        for (a, m, c, fwd) in [(BearBone::ShoulderL, BearBone::ElbowL, BearBone::WristL, -1.0), (BearBone::ShoulderR, BearBone::ElbowR, BearBone::WristR, -1.0), (BearBone::ThighL, BearBone::KneeL, BearBone::HockL, 1.0), (BearBone::ThighR, BearBone::KneeR, BearBone::HockR, 1.0)] {
            let (u, v) = ((p(a) - p(m)).normalize(), (p(c) - p(m)).normalize());
            let angle = u.angle_between(v);
            assert!((0.55..3.13).contains(&angle), "{m:?} is folded to {angle}");
            // The elbow points back and the knee forward relative to the shoulder-wrist line and the side of
            // the animal.
            let hips = b.bones[if fwd < 0.0 { BearBone::Chest } else { BearBone::Hips } as usize].x_axis.truncate();
            let out = p(m) - (p(a) + p(c)) * 0.5;
            assert!(hips.cross((p(c) - p(a)).normalize()).dot(out) * -fwd >= -0.02, "{m:?} is twisted");
        }
        let neck = b.bones[BearBone::Head as usize].y_axis.truncate().angle_between(b.bones[BearBone::Neck as usize].y_axis.truncate());
        assert!(neck < 1.3, "neck {neck}");
        // A frame is a blend of two steps: a paw is planted if it was planted in both.
        let now = q.bear_planted();
        let planted = now & std::mem::replace(&mut was, now);
        stats.0 += 1;
        for i in 0..4 {
            let foot = p(paws[i]);
            let gap = foot.y - l.world.height(foot.x, foot.z);
            assert!(gap > -0.06, "paw {i} is {gap} under the snow");
            if planted >> i & 1 == 1 {
                match held[i] {
                    Some(h) => {
                        let slip = (foot - h).length();
                        stats.1 = stats.1.max(slip);
                        stats.2 += slip;
                        stats.3 += 1;
                    }
                    None => held[i] = Some(foot),
                }
            } else {
                held[i] = None;
            }
        }
    });
    println!("frames {}, sliding: worst {:.4} m, average {:.5} m", stats.0, stats.1, stats.2 / stats.3 as f32);
    assert!(stats.0 > 4000 && stats.3 > 4000);
    assert!(stats.1 < 0.03, "a paw slid by {} m", stats.1);
}

#[test]
fn bear_never_catches_a_decent_rider_and_always_catches_a_standing_one() {
    let l = forest();
    // The real speed of the dummy is higher because the course winds: 9.6 along Z is about 11 m/s on average.
    for (base, wave) in [(9.8f32, 1.5f32), (12.0, 3.0), (14.0, 2.0), (17.0, 2.0)] {
        let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 60.0));
        let (mut gaps, mut n, mut sum) = (f32::MAX, 0, 0.0);
        let o = run(&l, &mut q, &mut d, 660.0 / base, 60.0, |t| base + wave * (t * 0.8).sin(), |q, d| {
            if let Some(b) = &q.actors().bear
                && q.mood().starts_with("Chase")
                && b.gap > 0.0
                && d.s > 230.0
                && d.s < 730.0
            {
                gaps = gaps.min(b.gap);
                (n, sum) = (n + 1, sum + b.gap);
            }
        });
        println!("speed {base}: average gap {:.1} m, closest {gaps:.1} m", sum / n as f32);
        assert!(caught(&o).is_none(), "{base}: {:?}", caught(&o));
        assert!(gaps > 3.0 && (5.0..20.0).contains(&(sum / n as f32)));
    }
    for stop in [12.0f32, 17.0, 23.0, 31.0] {
        let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 60.0));
        let o = run(&l, &mut q, &mut d, stop + 7.0, 60.0, |t| if t < stop { 13.0 } else { 0.0 }, |_, _| {});
        let (t, why) = caught(&o).expect("must catch someone standing");
        println!("stopped at {stop}: caught after {:.2} s", t - stop);
        assert_eq!(why, Caught::Bear);
        assert!((1.9..3.2).contains(&(t - stop)), "{}", t - stop);
    }
}

/// The rider fell at speed, lay for a while and rode on: the bear either grabs them or stays behind, but does
/// not run in circles.
#[test]
fn after_a_fall_the_bear_catches_or_stays_behind() {
    let l = forest();
    let (mut got, mut fled) = (0, 0);
    for case in 0..24 {
        let (lie, at) = (0.6 + 0.25 * (case % 8) as f32, 14.0 + 4.0 * (case / 8) as f32);
        let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 60.0));
        let (dt, mut last, mut low, mut out) = (1.0 / 60.0, None::<f32>, f32::MAX, None);
        while d.t < at + lie + 9.0 && out.is_none() {
            let v = if d.t < at {
                15.0
            } else if d.t < at + lie {
                (15.0 - 14.0 * (d.t - at)).max(1.5)
            } else {
                ((15.0 - 14.0 * lie).max(1.5) + 4.0 * (d.t - at - lie)).min(15.0)
            };
            d.ride(&l, v, dt);
            let f = d.frame(&l, dt);
            let a = q.update(&l, &f, &RideFacts { progress: d.progress(&l), down: (at..at + lie).contains(&d.t), ..Default::default() }, dt);
            let gap = a.bear.map_or(f32::NAN, |b| b.gap);
            if d.t > at {
                assert!(gap.is_finite(), "case {case}: the bear is gone");
                low = low.min(gap);
                assert!(last.is_none_or(|g| (gap - g).abs() < 1.5), "case {case}: jump {last:?} -> {gap}");
            }
            last = Some(gap);
            while let Some(o) = q.take_order() {
                if let Order::ReturnTo(_, c) = o {
                    out = Some((d.t - at, c));
                }
            }
        }
        println!("lay for {lie:.2} s: closest {low:.1} m, at the end {:.1} m, {out:?}", last.unwrap());
        // A run beside the rider takes it ahead, but no farther.
        assert!(low > -10.0, "case {case}: overshot to {low} m");
        if out.is_some() { got += 1 } else { fled += 1 }
    }
    assert!(got > 0 && fled > 0, "caught {got}, got away {fled}");
}

#[test]
fn return_gives_a_head_start_and_rewinds_what_is_ahead() {
    let l = forest();
    let (mut q, mut d) = (Quest::new(&l, Character::Skier), Doll::new(&l, 60.0));
    let o = run(&l, &mut q, &mut d, 31.0, 60.0, |t| if t < 26.0 { 13.0 } else { 0.0 }, |_, _| {});
    let Some((_, Order::ReturnTo(c, Caught::Bear))) = o.iter().find(|(_, o)| matches!(o, Order::ReturnTo(..))) else { panic!("did not catch up") };
    assert!((c.progress - 300.0 / 900.0).abs() < 1e-4, "the last point passed, not {}", c.progress);
    assert_eq!(o.iter().filter(|(_, o)| matches!(o, Order::ReturnTo(..))).count(), 1);
    let lying = |q: &Quest| q.actors().trees.iter().filter(|t| t.transform.y_axis.truncate().normalize().y < 0.5).count();
    assert_eq!(lying(&q), 2);
    d.jump_to(&l, c.progress);
    let back = run(&l, &mut q, &mut d, 0.05, 60.0, |_| 0.0, |_, _| {});
    assert!(back.is_empty(), "{back:?}");
    // The first pine fell before the checkpoint and stays down, the second is ahead and stands again.
    assert_eq!(lying(&q), 1);
    let b = q.actors().bear.expect("the chase goes on");
    assert!(b.gap > 25.0, "the head start is small: {}", b.gap);
    // Stands for a second and a half and sets off: there is time to get away.
    let o = run(&l, &mut q, &mut d, 14.0, 60.0, |t| (6.0 * (t - 1.5)).clamp(0.0, 13.0), |_, _| {});
    assert!(caught(&o).is_none());
    assert_eq!(q.tally().returns, 1);
}

#[test]
fn avalanche_follows_catches_a_standing_rider_and_dies_after_shelter() {
    let l = gully();
    let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 40.0));
    let (mut close, mut peak) = (f32::MAX, 0.0f32);
    let o = run(&l, &mut q, &mut d, 66.0, 60.0, |_| 13.0, |q, _| {
        peak = peak.max(q.actors().rumble);
        if let Some(a) = q.actors().avalanche.filter(|a| a.speed > 1.0) {
            assert!(a.front.is_finite() && a.height >= 0.0 && a.half_width > 5.0);
            if a.threat > 0.05 {
                close = close.min(a.gap);
            }
        }
    });
    assert!(caught(&o).is_none() && (12.0..45.0).contains(&close), "{close}");
    assert!(q.actors().avalanche.is_none(), "settles past the shelter");
    assert!(peak > 0.15 && q.actors().rumble < 0.02);
    assert!(o.iter().any(|(_, o)| matches!(o, Order::GoalDone(Goal::Lead(_)))));

    let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 40.0));
    let o = run(&l, &mut q, &mut d, 32.0, 60.0, |t| if t < 22.0 { 13.0 } else { 0.0 }, |_, _| {});
    let (t, why) = caught(&o).expect("buries someone standing");
    assert_eq!(why, Caught::Avalanche);
    println!("the avalanche caught up after {:.2} s", t - 22.0);
    assert!((1.5..5.0).contains(&(t - 22.0)));
}

/// Pines on random terrain with riders of different speeds: at the moment of the meeting there is always a
/// way through.
#[test]
fn a_falling_pine_always_leaves_a_way() {
    let mut rng = Rng(11);
    let (mut front, mut behind) = (0, 0);
    for case in 0..60 {
        let (a, b) = (rng.range(0.5, 1.6), rng.range(0.0, 6.0));
        let mut w = world(400.0, |_| 0.0, |x, z| -z * 0.27 + a * (z * 0.13 + b).sin() + 0.8 * a * (x * 0.12 + b).sin());
        w.finish = on(&w, 0.0, 400.0);
        let side = if case % 2 == 0 { 1.0 } else { -1.0 };
        let mut data = LevelData { id: LevelId::BearForest, ..Default::default() };
        data.loose_trees = vec![pine(&w, side * rng.range(5.0, 9.5), 200.0, rng.range(10.0, 17.0))];
        let before = rng.range(30.0, 90.0);
        data.events = vec![Event { at: (200.0 - before) / 400.0, kind: EventKind::TreeFall { tree: 0, dir: Vec2::new(-side, rng.range(-0.3, 0.4)) } }];
        let l = Level { world: w, data };
        let mut q = Quest::new(&l, Character::Snowboarder);
        let v = rng.range(9.0, 20.0);
        let (mut z, mut hit_at, dt) = (60.0f32, None, 1.0 / 60.0);
        let mut t = 0.0;
        let mut met = false;
        while t < 25.0 {
            t += dt;
            z += v * dt;
            let p = on(&l.world, 0.0, z.min(398.0));
            let f = frame(&l.world, p, Vec3::new(0.0, -0.27 * v, v), dt, false);
            q.update(&l, &f, &RideFacts { progress: z.min(398.0) / 400.0, ..Default::default() }, dt);
            let tree = *q.actors().trees.iter().next().unwrap();
            if tree.impact > 0.0 {
                hit_at = hit_at.or(Some(t));
            }
            let (root, top) = (tree.transform.w_axis.truncate(), tree.transform.transform_point3(Vec3::Y));
            let line = |x: f32| {
                let k = ((x - root.x) / (top.x - root.x + 1e-6)).clamp(0.0, 1.0);
                root.lerp(top, k)
            };
            let upright = (top - root).normalize().y > 0.98;
            if !met && !upright && p.z >= line(0.0).z {
                met = true;
                // A way through: the trunk can be jumped over or passed under, or it simply is not there.
                let free = (-24..=24).map(|k| k as f32 * 0.25).filter(|&x| {
                    let q = line(x);
                    let gap = q.y - l.world.height(q.x, q.z);
                    let past = (x - top.x) * side < 0.0 || (x - root.x) * side > 0.0;
                    past || gap > 2.1 || (tree.spin.abs() < 0.8 && gap < 0.85)
                });
                assert!(free.count() >= 8, "case {case}: speed {v}, {before} m before, lean {:?}", (top - root).normalize());
                match hit_at {
                    Some(h) if t - h > 0.2 => front += 1,
                    _ => behind += 1,
                }
            }
        }
        // Fell and went still.
        let tree = *q.actors().trees.iter().next().unwrap();
        assert!(hit_at.is_some(), "case {case}: did not fall");
        assert_eq!(tree.spin, 0.0, "case {case}: did not settle");
        let (root, top) = (tree.transform.w_axis.truncate(), tree.transform.transform_point3(Vec3::Y));
        let mut low = f32::MAX;
        for k in 3..=10 {
            let q = root.lerp(top, k as f32 / 10.0);
            low = low.min(q.y - l.world.height(q.x, q.z));
        }
        assert!((-0.35..0.6).contains(&low), "case {case}: hovers or has sunk: {low}");
    }
    println!("ahead of the rider {front}, behind or overhead {behind}");
    assert!(front > 30);
}

#[test]
fn same_result_at_any_frame_rate() {
    let l = forest();
    let shot = |hz: f32| {
        let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 60.0));
        // Constant speed: where the dummy is at the moments of the steps does not depend on how time is cut
        // into frames.
        let o = run(&l, &mut q, &mut d, 24.0, hz, |_| 13.0, |_, _| {});
        let a = q.actors();
        let b = a.bear.unwrap();
        (b.pos, b.gap, a.trees.iter().map(|t| t.transform.y_axis.truncate()).collect::<Vec<_>>(), a.lights_taken, o.len())
    };
    let base = shot(120.0);
    for hz in [30.0, 60.0, 144.0, 240.0] {
        let s = shot(hz);
        let miss = (s.0 - base.0).length();
        println!("{hz} fps: the bear differs by {miss:.3} m");
        assert!(miss < 0.5, "{hz}: {miss}");
        assert_eq!((s.3, s.4), (base.3, base.4));
        for (a, b) in s.2.iter().zip(&base.2) {
            assert!((*a - *b).length() < 0.35, "{hz}: {a} {b}");
        }
    }
    let again = shot(120.0);
    assert_eq!((again.0, again.1), (base.0, base.1), "the same input, the same outcome");
}

#[test]
fn lights_goals_and_report() {
    let l = forest();
    let (mut q, mut d) = (Quest::new(&l, Character::Skier), Doll::new(&l, 0.0));
    let dt = 1.0 / 60.0;
    let (mut picked, mut done, mut report, mut steps) = (0, vec![], None, vec![]);
    for i in 0..60 * 80 {
        d.ride(&l, 13.0, dt);
        let f = d.frame(&l, dt);
        let facts = RideFacts { flips: (i == 300) as u8, barrels: (i == 700) as u8, progress: d.progress(&l), ..Default::default() };
        let a = q.update(&l, &f, &facts, dt);
        picked += a.light_picked.is_some() as u32;
        while let Some(o) = q.take_order() {
            match o {
                Order::GoalDone(g) => done.push(g),
                Order::GoalHalf(a) | Order::GoalLast(a) => steps.push((a.goal, a.have)),
                Order::Finished(r) => report = Some(r),
                Order::ReturnTo(..) => panic!("should not have been caught"),
                _ => {}
            }
        }
    }
    let mut r = report.expect("a finish");
    assert_eq!(picked, r.lights as u32);
    assert_eq!(q.actors().lights_taken.count_ones(), picked);
    assert!(r.lights >= 12, "{}", r.lights);
    assert_eq!(done.len(), 5, "{done:?}");
    assert_eq!(steps, [(Goal::Flips(2), 1.0), (Goal::Lights(12), 6.0), (Goal::Lights(12), 11.0)], "the half and the last step once each");
    assert!(r.goals.iter().all(|g| g.done));
    assert!((55.0..80.0).contains(&r.time));
    let mut p = quest::Progress::default();
    assert!(!p.is_open(LevelId::Avalanche));
    assert!(p.record(&mut r) && r.best_time == Some(r.time));
    assert!(p.is_open(LevelId::Avalanche) && !p.is_open(LevelId::Sawmill));
}

#[test]
fn rolling_logs_and_groomer_stay_on_the_slope() {
    let l = forest();
    let (mut q, mut d) = (Quest::new(&l, Character::Snowboarder), Doll::new(&l, 700.0));
    let (mut most, mut far, mut groomer) = (0, 0.0f32, 0.0f32);
    let mut last: Vec<Vec3> = vec![];
    run(&l, &mut q, &mut d, 30.0, 120.0, |t| if t < 8.0 { 13.0 } else { 3.0 }, |q, _| {
        let logs: Vec<_> = q.actors().moving.iter().filter(|m| m.prop == StageProp::RollingLog).map(|m| m.transform.w_axis.truncate()).collect();
        most = most.max(logs.len());
        for (i, p) in logs.iter().enumerate() {
            let h = p.y - l.world.height(p.x, p.z);
            assert!((-0.7..4.0).contains(&h), "log {i} at a height of {h}");
            if last.len() == logs.len() {
                assert!((*p - last[i]).length() < 0.4, "the log jumped");
            }
            far = far.max(p.z - 790.0);
        }
        last = logs;
        for m in q.actors().moving.iter().filter(|m| m.prop == StageProp::Groomer) {
            let p = m.transform.w_axis.truncate();
            assert!((p.y - l.world.height(p.x, p.z)).abs() < 0.6);
            groomer = groomer.max(p.x);
        }
    });
    assert_eq!(most, 9);
    assert!(far > 8.0, "the logs only rolled as far as {far}");
    assert!(groomer > winding(860.0) + 17.0);
}

#[test]
fn garbage_input_never_breaks_anything() {
    let mut rng = Rng(5);
    for l in [forest(), gully()] {
        let mut q = Quest::new(&l, Character::Snowboarder);
        for i in 0..6000 {
            let wild = |r: &mut Rng| match r.next_u32() % 40 {
                0 => f32::NAN,
                1 => f32::INFINITY,
                2 => -1e9,
                _ => r.range(-3.0, 900.0),
            };
            let p = Vec3::new(wild(&mut rng) * 0.1, wild(&mut rng) * -0.27, wild(&mut rng));
            let v = Vec3::new(wild(&mut rng), 0.0, wild(&mut rng)) * 0.05;
            let dt = if i % 50 == 0 { wild(&mut rng) } else { 1.0 / 60.0 };
            let mut f = frame(&l.world, Vec3::ZERO, v, dt, i % 97 == 0);
            f.pose = core3d::rig::RiderPose::bind(core3d::glam::Mat4::from_translation(p));
            let facts = RideFacts { flips: rng.next_u32() as u8, grind: wild(&mut rng), air: wild(&mut rng), down: i % 3 == 0, progress: wild(&mut rng) / 900.0, ..Default::default() };
            let a = q.update(&l, &f, &facts, dt);
            assert!(a.rumble.is_finite() && (0.0..=1.0).contains(&a.rumble));
            if let Some(b) = &a.bear {
                assert!(b.bones.iter().all(|m| m.is_finite()) && b.pos.is_finite() && b.threat.is_finite(), "frame {i}");
            }
            assert!(a.trees.iter().all(|t| t.transform.is_finite()) && a.moving.iter().all(|m| m.transform.is_finite()));
            assert!(a.avalanche.is_none_or(|a| a.front.is_finite() && a.gap.is_finite()));
            assert!(a.colliders.iter().all(|c| match *c {
                Collider::Box { center, .. } | Collider::Sphere { center, .. } => center.is_finite(),
                Collider::Cylinder { base, .. } => base.is_finite(),
            }));
            while q.take_order().is_some() {}
        }
    }
}

#[test]
fn zen_has_no_chase_no_goals_and_no_words() {
    use core3d::ride::{Mode, Ride};
    let zen = |l: &Level| Quest::with(l, &Ride { mode: Mode::Zen, ..Ride::new(l.data.id, Character::Snowboarder) });
    let calm = |q: &Quest| {
        let a = q.actors();
        assert!(a.bear.is_none() && a.avalanche.is_none() && a.trees.iter().all(|t| t.transform.y_axis.truncate().normalize().y > 0.99));
        assert!(a.moving.iter().all(|m| m.prop != StageProp::RollingLog));
    };
    let l = forest();
    let (mut q, mut d, mut groomer, mut picked) = (zen(&l), Doll::new(&l, 0.0), false, 0);
    let o = run(&l, &mut q, &mut d, 80.0, 60.0, |_| 13.0, |q, _| {
        calm(q);
        groomer |= !q.actors().moving.is_empty();
        picked += q.actors().light_picked.is_some() as u32;
    });
    // The snowcat and the lights stay: they hurry nobody.
    assert!(groomer && picked > 10, "{groomer} {picked}");
    // The journal remembers encounters here too, but there are no words.
    assert!(o.iter().any(|(_, o)| matches!(o, Order::Met(e) if e.key == "meet-groomer")));
    let o: Vec<_> = o.into_iter().filter(|(_, o)| !matches!(o, Order::Met(_))).collect();
    let [(_, Order::Finished(r))] = o[..] else { panic!("{o:?}") };
    assert!(r.mode == Mode::Zen && r.goals.is_empty());

    // A return to the course does not bring the chase along.
    let l = gully();
    let (mut q, mut d) = (zen(&l), Doll::new(&l, 300.0));
    run(&l, &mut q, &mut d, 10.0, 60.0, |_| 13.0, |q, _| calm(q));
    q.give_up(&l);
    let Some(Order::ReturnTo(c, Caught::Off)) = q.take_order() else { panic!() };
    d.jump_to(&l, c.progress);
    assert!(run(&l, &mut q, &mut d, 5.0, 60.0, |_| 5.0, |q, _| calm(q)).is_empty());
}

/// The run of the day speaks of its one goal, and the level's goals are counted silently as always.
#[test]
fn day_has_its_own_small_goal() {
    use core3d::ride::{Mode, Ride};
    let l = forest();
    let ride = |mode| Ride { mode, goal: Some(Goal::Lights(3)), ..Ride::new(l.data.id, Character::Snowboarder) };
    let go = |mode| {
        let (mut q, mut d) = (Quest::with(&l, &ride(mode)), Doll::new(&l, 0.0));
        let o = run(&l, &mut q, &mut d, 80.0, 60.0, |_| 13.0, |_, _| {});
        let Some((_, Order::Finished(r))) = o.last().copied() else { panic!("{o:?}") };
        (o.iter().filter_map(|(_, o)| if let Order::GoalDone(g) = o { Some(*g) } else { None }).collect::<Vec<_>>(), r)
    };
    let (told, r) = go(Mode::Usual);
    assert_eq!(told, [Goal::Lights(3)]);
    assert!(r.today.is_some_and(|a| a.done && a.of == 3.0));
    assert_eq!(r.goals.len(), l.data.goals.len(), "the day's goal does not get into the level's list");
    let plain = Quest::new(&l, Character::Snowboarder).report(&l);
    assert!(plain.today.is_none() && r.goals.iter().zip(plain.goals.iter()).all(|(a, b)| a.goal == b.goal));
    assert!(r.goals.iter().any(|a| a.done), "{:?}", r.goals);
    let (told, r) = go(Mode::Zen);
    assert!(told.is_empty() && r.today.is_none());
}
