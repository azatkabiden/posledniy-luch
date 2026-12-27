//! No memory is allocated in a frame: not while riding, not in a fall, not by the autopilot.
mod common;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Count;
thread_local! {
    // Tests run in parallel: each counts only its own thread.
    static N: Cell<usize> = const { Cell::new(0) };
}
fn count() -> usize {
    N.with(Cell::get)
}
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Count = Count;

#[test]
fn frames_do_not_allocate() {
    let mut w = common::rolling(1500.0);
    for i in 0..60 {
        common::tree(&mut w, ((i * 37) % 40) as f32 - 20.0, 160.0 + i as f32 * 20.0, 0.4);
    }
    // For the first ten seconds the rider goes straight: a palisade across the slope guarantees a
    // fall.
    for i in -30..=30 {
        common::tree(&mut w, i as f32, 45.0, 0.4);
    }
    let mut s = common::hero(&w);
    let mut p = sim::Autopilot::new(&w);
    let mut f = s.update(&w, &sim::Input::default(), 0.01);
    let (mut falls, before) = (0, count());
    for i in 0..60 * 90 {
        let auto = p.input(&w, &f);
        let input = if (i / 600) % 2 == 0 { sim::Input { pitch: 1.0, ..Default::default() } } else { auto };
        f = s.update(&w, &input, 1.0 / 60.0);
        falls += f.tumbling as u32;
    }
    assert_eq!(count(), before);
    assert!(falls > 0, "the scenario must include a fall");
}

/// Flips, rolls, rails, a lying trunk and a pine flying by also do without allocations.
#[test]
fn tricks_rails_and_actors_do_not_allocate() {
    use core3d::actors::{Actors, MovingProp};
    use core3d::glam::{Mat4, Vec3};
    use core3d::level::{LevelData, Rail, RailKind, StageProp};
    let w = common::kicker(70.0, 3.2);
    let mut s = common::hero(&w);
    let mut data = LevelData::default();
    let points = (0..=16).map(|i| 180.0 + 1.5 * i as f32).map(|z| Vec3::new(0.0, w.height(0.0, z) + 0.45, z)).collect();
    data.rails.push(Rail { kind: RailKind::Steel, points, width: 0.1 });
    s.set_level(&data);
    let z = 330.0;
    let mut a = Actors::default();
    for i in -8..=8 {
        let x = i as f32;
        a.colliders.push(core3d::scene::Collider::Box { center: Vec3::new(x, w.height(x, z) + 0.25, z), half: Vec3::new(0.55, 0.25, 0.25), yaw: 0.0 });
    }
    a.moving.push(MovingProp { prop: StageProp::RollingLog, transform: Mat4::from_translation(Vec3::new(0.0, w.height(0.0, z), z)), vel: Vec3::ZERO });
    s.set_actors(&a);
    let mut f = s.update(&w, &sim::Input::default(), 0.01);
    let before = count();
    let (mut turned, mut slid, mut fell) = (0.0f32, 0, 0);
    for k in 0..6 {
        s.place_at(&w, Vec3::new(0.0, 0.0, 25.0), Vec3::Z, 15.0);
        for _ in 0..60 * 24 {
            let z = f.pose.pos(core3d::rig::Bone::Board).z;
            let jump = (55.0..68.0).contains(&z);
            let press = (66.0..76.0).contains(&z);
            let sign = [1.0, -1.0][k % 2];
            let i = sim::Input {
                jump,
                pitch: if press && k < 4 { sign } else { 0.0 },
                roll: if press && k > 1 { sign } else { 0.0 },
                grab: s.air_time() > 0.5,
                ..Default::default()
            };
            s.set_actors(&a);
            f = s.update(&w, &i, 1.0 / 60.0);
            let (_, flip, roll) = s.turns();
            turned = turned.max(flip.abs()).max(roll.abs());
            slid += s.grind().is_some() as u32;
            fell += f.tumbling as u32;
        }
    }
    // The counter first: printing itself allocates memory too.
    let after = count();
    println!("turned up to {turned:.1}, frames on a rail {slid}, in a fall {fell}");
    assert_eq!(after, before);
    assert!(turned > 6.0 && slid > 0 && fell > 0);
}
