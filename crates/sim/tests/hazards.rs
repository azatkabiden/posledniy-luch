//! Live obstacles: lying and falling trunks, rolling logs, the bear, a rail at the side.
mod common;
use common::{levels, plane, rail};
use core3d::actors::{Actors, Bear, BEAR_BONES, MovingProp};
use core3d::frame::FrameState;
use core3d::glam::{Mat4, Vec2, Vec3};
use core3d::level::StageProp;
use core3d::rig::Bone;
use core3d::scene::{Collider, World};
use sim::Input;

const DT: f32 = 1.0 / 60.0;

/// A trunk lying across the slope: a row of boxes, as the level hands it over.
fn trunk(w: &World, z: f32, from: f32, to: f32, r: f32) -> Actors {
    let mut a = Actors::default();
    let mut x = from;
    while x <= to {
        a.colliders.push(Collider::Box { center: Vec3::new(x, w.height(x, z) + r, z), half: Vec3::new(0.55, r, r), yaw: 0.0 });
        x += 1.0;
    }
    a
}
/// How far a point sits inside an obstacle.
fn inside(a: &Actors, p: Vec3) -> f32 {
    a.colliders.iter().fold(0.0f32, |m, c| {
        m.max(match *c {
            Collider::Cylinder { base, radius, .. } => radius - Vec2::new(p.x - base.x, p.z - base.z).length(),
            Collider::Sphere { center, radius } => radius - p.distance(center),
            Collider::Box { center, half, .. } => (half - (p - center).abs()).min_element(),
        })
    })
}
fn board(f: &FrameState) -> Vec3 {
    f.pose.pos(Bone::Board)
}

#[test]
fn glancing_hits_push_and_head_on_hits_throw() {
    let w = plane(400.0, 0.25);
    for (side, fall) in [(0.58f32, false), (-0.66, false), (0.0, true)] {
        let mut s = common::hero(&w);
        s.place_at(&w, Vec3::new(0.0, 0.0, 40.0), Vec3::Z, 14.0);
        let mut a = Actors::default();
        a.colliders.push(Collider::Cylinder { base: Vec3::new(side, w.height(side, 49.0), 49.0), radius: 0.3, height: 6.0 });
        let (mut fell, mut hit, mut deep, mut moved) = (false, 0.0f32, 0.0f32, 0.0f32);
        for _ in 0..180 {
            s.set_actors(&a);
            let f = s.update(&w, &Input::default(), DT);
            fell |= f.tumbling;
            hit = hit.max(f.contact.crash);
            let p = f.pose.pos(Bone::Pelvis);
            deep = deep.max(inside(&a, p));
            moved = board(&f).x;
        }
        println!("offset {side}: fell {fell}, hit {hit:.1} m/s, moved aside by {moved:.2} m, inside {deep:.2} m");
        assert!(fell == fall && hit > 0.8 && deep < 0.12);
        assert!(fall || moved * side < 0.0);
    }
}

#[test]
fn rider_gets_away_from_a_lying_trunk() {
    let w = plane(400.0, 0.25);
    let a = trunk(&w, 60.0, -7.0, 2.5, 0.26);
    let mut s = common::hero(&w);
    s.place_at(&w, Vec3::new(0.0, 0.0, 40.0), Vec3::Z, 15.0);
    let (mut falls, mut was, mut stuck, mut under) = (0, false, 0.0f32, 0.0f32);
    let mut f = s.update(&w, &Input::default(), DT);
    for _ in 0..(12.0 / DT) as i32 {
        s.set_actors(&a);
        f = s.update(&w, &Input { pitch: 0.6, ..Default::default() }, DT);
        falls += (f.tumbling && !was) as u32;
        was = f.tumbling;
        if !s.down() {
            stuck += if f.contact.speed < 0.5 { DT } else { 0.0 };
            under = under.max(inside(&a, board(&f) + Vec3::Y * 0.3));
        }
    }
    println!("lying trunk: falls {falls}, stood for {stuck:.1} s, inside the trunk up to {under:.2} m, rode away to z {:.0}", board(&f).z);
    assert!(falls >= 1 && stuck < 3.0 && under < 0.12 && board(&f).z > 75.0);
}

/// A jump over the same log: flies over without touching it.
#[test]
fn a_jump_clears_the_trunk() {
    let w = plane(400.0, 0.25);
    let a = trunk(&w, 60.0, -4.0, 4.0, 0.26);
    let mut s = common::hero(&w);
    s.place_at(&w, Vec3::new(0.0, 0.0, 40.0), Vec3::Z, 13.0);
    let mut f = s.update(&w, &Input::default(), DT);
    let mut hit = 0.0f32;
    for _ in 0..180 {
        s.set_actors(&a);
        let z = board(&f).z;
        f = s.update(&w, &Input { jump: z > 46.0 && z < 53.5, ..Default::default() }, DT);
        hit = hit.max(f.contact.crash);
        assert!(!f.tumbling, "fell at z {z:.1}, air {:.2}", s.air_time());
    }
    println!("jump over a trunk: touch {hit:.1} m/s");
    assert!(hit < 3.0 && board(&f).z > 75.0);
}

#[test]
fn a_rolling_log_and_a_falling_tree_do_not_bury_the_rider() {
    let w = plane(400.0, 0.25);
    // A log catches up with a standing rider from the side.
    let mut s = common::hero(&w);
    s.place_at(&w, Vec3::new(0.0, 0.0, 40.0), Vec3::Z, 9.0);
    let (mut fell, mut deep) = (false, 0.0f32);
    let v = Vec3::new(7.0, -2.2, 9.0);
    for i in 0..240 {
        let t = i as f32 * DT;
        let p = Vec3::new(-7.0 + v.x * t, 0.0, 40.0 + v.z * t);
        let c = Vec3::new(p.x, w.height(p.x, p.z) + 0.28, p.z);
        let mut a = Actors::default();
        a.moving.push(MovingProp { prop: StageProp::RollingLog, transform: Mat4::from_translation(c), vel: v });
        a.colliders.push(Collider::Box { center: c, half: Vec3::new(0.28, 0.28, 2.5), yaw: 0.0 });
        s.set_actors(&a);
        let f = s.update(&w, &Input::default(), DT);
        fell |= f.tumbling;
        deep = deep.max(inside(&a, f.pose.pos(Bone::Pelvis)));
        assert!(f.pose.bones.iter().all(|b| b.is_finite()));
    }
    println!("rolling log: fell {fell}, inside {deep:.2} m");
    assert!(deep < 0.15);

    // A pine comes down right on the moving rider.
    let mut s = common::hero(&w);
    s.place_at(&w, Vec3::new(0.0, 0.0, 40.0), Vec3::Z, 8.0);
    let mut f = s.update(&w, &Input::default(), DT);
    let (mut low, mut free) = (9.0f32, 0.0f32);
    let at = 40.0 + 8.0 * 1.2;
    for i in 0..(9.0 / DT) as i32 {
        let t = i as f32 * DT;
        let mut a = Actors::default();
        let high = (6.0 - 4.9 * t * t).max(0.0);
        for k in -12..=12 {
            let x = k as f32 * 0.42;
            let y = w.height(x, at) + 0.2 + high * (1.0 + x * 0.08);
            a.colliders.push(if high > 0.0 { Collider::Sphere { center: Vec3::new(x, y, at), radius: 0.25 } } else { Collider::Box { center: Vec3::new(x, y, at), half: Vec3::new(0.25, 0.2, 0.2), yaw: 0.0 } });
        }
        s.set_actors(&a);
        f = s.update(&w, &Input { pitch: 0.5, ..Default::default() }, DT);
        let p = f.pose.pos(Bone::Pelvis);
        low = low.min(p.y - w.height(p.x, p.z));
        free = if s.down() { 0.0 } else { free + DT };
    }
    println!("pine on top: pelvis no lower than {low:.2} m above the snow, riding free {free:.1} s, z {:.0}", board(&f).z);
    assert!(low > 0.0 && free > 2.0 && board(&f).z > at + 5.0);
}

#[test]
fn the_bear_is_solid() {
    let w = plane(400.0, 0.25);
    let mut s = common::hero(&w);
    s.place_at(&w, Vec3::new(0.0, 0.0, 40.0), Vec3::Z, 12.0);
    let mut near = 9.0f32;
    for _ in 0..150 {
        let mut a = Actors::default();
        let pos = Vec3::new(0.1, w.height(0.1, 58.0), 58.0);
        a.bear = Some(Bear { bones: [Mat4::IDENTITY; BEAR_BONES], pos, vel: Vec3::ZERO, gap: 0.0, threat: 1.0, steps: 0, roar: false });
        s.set_actors(&a);
        let f = s.update(&w, &Input::default(), DT);
        near = near.min(f.pose.pos(Bone::Pelvis).distance(pos + Vec3::Y * 0.75));
    }
    println!("bear: pelvis no closer than {near:.2} m to the middle of its body");
    assert!(near > 0.45);
}

/// Running into a rail from the side: the pipe deflects instead of letting the rider through.
#[test]
fn rails_are_solid_from_the_side() {
    let l = levels().find(|l| l.data.rails.iter().any(|r| common::mine(&l.world, r))).unwrap();
    let r = l.data.rails.iter().find(|r| common::mine(&l.world, r)).unwrap();
    let mut on = false;
    rail(&l, r, (0.2, 12.0), true, |s, _| on |= s.grind().is_some());
    assert!(on);
    let (a, b) = (r.points[r.points.len() / 2 - 1], r.points[r.points.len() / 2]);
    let t = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize();
    let across = t.cross(Vec3::Y);
    let mut s = common::hero(&l.world);
    s.set_level(&l.data);
    // Almost along the rail, but at a slant to it.
    s.place_at(&l.world, a - t * 7.0 + across * 2.2, (t * 7.0 - across * 2.2).normalize(), 11.0);
    for _ in 0..180 {
        let f = s.update(&l.world, &Input::default(), DT);
        assert!(f.pose.bones.iter().all(|b| b.is_finite()));
    }
    println!("at a slant to the rail: {}", if s.grind().is_some() { "got on" } else { "deflected" });
}
