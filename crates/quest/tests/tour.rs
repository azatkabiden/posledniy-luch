//! Весь сюжет автопилотом, за каждого героя: доезжает, не врезается в технику, а камера не теряет его за хвоей.
use core3d::frame::FrameState;
use core3d::glam::{Vec2, Vec3};
use core3d::level::{Character, Level, STORY, StageProp};
use core3d::rig::Bone;
use core3d::scene::World;
use quest::{Order, Quest, RideFacts};
use std::path::Path;

/// Радиус густой хвои на доле высоты `f` ели высотой 1: снят с моделей.
fn crown(f: f32) -> f32 {
    if (0.06..1.0).contains(&f) { 0.155 * (1.0 - f).powf(0.8) } else { 0.0 }
}
/// Крона закрывает точку `p` от камеры.
fn behind(w: &World, eye: Vec3, p: Vec3) -> bool {
    let d = p - eye;
    let n = (d.length() / 0.1) as i32;
    w.trees.iter().filter(|t| Vec2::new(t.pos.x - eye.x, t.pos.z - eye.z).length() < 14.0).any(|t| {
        // Полметра у самого героя не считаются: он имеет право задеть ветку.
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
    /// Сколько всего и сколько подряд героя не видно, с.
    lost: f32,
    longest: f32,
    when: f32,
    /// Рывок камеры, рад/с и рад/с².
    turn: f32,
    jerk: f32,
    /// Ближе всего к борту ратрака, м.
    gap: f32,
}

fn trip(l: &Level, who: Character, cruise: f32) -> Trip {
    let (w, dt) = (&l.world, 1.0 / 60.0);
    let mut sim = sim::Sim::with(w, who);
    sim.set_level(&l.data);
    let (mut pilot, mut q) = (sim::Autopilot::new(w), Quest::new(l, who));
    pilot.cruise = cruise;
    let mut f = sim.update(w, &sim::Input::default(), dt);
    let mut o = Trip { gap: 99.0, ..Trip::default() };
    let (mut down, mut run, mut last, mut rate) = (false, 0.0f32, f.camera.dir, 0.0f32);
    let mut hist: Vec<String> = vec![];
    for i in 0..60 * 400 {
        o.time = i as f32 * dt;
        pilot.watch(w, q.actors());
        sim.set_actors(q.actors());
        let inp = pilot.input(w, &f);
        let (jumping, steering) = (inp.jump, inp.steer);
        f = sim.update(w, &inp, dt);
        let facts = RideFacts { air: sim.air_time(), down: sim.down(), progress: sim.progress(w), ..Default::default() };
        q.update(l, &f, &facts, dt);
        let me = f.pose.pos(Bone::Board);
        let near = q.actors().colliders.iter().map(|c| match *c { core3d::scene::Collider::Cylinder { base, .. } => base, core3d::scene::Collider::Box { center, .. } | core3d::scene::Collider::Sphere { center, .. } => center }).min_by(|a, b| a.distance(me).total_cmp(&b.distance(me))).map(|c| c - me).unwrap_or(Vec3::NAN);
        hist.push(format!("t{:.2} v{:.1} возд {:.2} присед {} руль {:.2} до ствола {:.1?} над {:.2} spin {:?}", o.time, f.velocity.length(), sim.air_time(), jumping, steering, near, me.y - w.height(me.x, me.z), q.actors().trees.iter().map(|t| (t.spin * 100.0) as i32).collect::<Vec<_>>()));
        if f.tumbling && !down {
            if cruise == 15.5 { hist.iter().rev().step_by(4).take(22).for_each(|h| println!("       H {h}")); }
            o.falls += 1;
            println!("    {who:?} {cruise} {:.1} с упал на {:.3}, удар {:.1}", o.time, facts.progress, f.contact.crash);
            let p = f.pose.pos(Bone::Board);
            let far = |c: &core3d::scene::Collider| match *c { core3d::scene::Collider::Cylinder { base, .. } => base, core3d::scene::Collider::Box { center, .. } | core3d::scene::Collider::Sphere { center, .. } => center };
            for c in w.colliders.iter().filter(|c| far(c).distance(p) < 4.0) { println!("       DBG мир {:?} {:?}", far(c) - p, c); }
            for c in q.actors().colliders.iter().filter(|c| far(c).distance(p) < 4.0) { println!("       DBG живое {:?} {:?}", far(c) - p, c); }
            for t in q.actors().trees.iter().filter(|t| (t.transform.w_axis.truncate()-p).length()<25.0) { println!("       DBG сосна {:?} вверх {:?} spin {}", t.transform.w_axis.truncate()-p, t.transform.y_axis.truncate(), t.spin); }
            println!("       DBG v {:?}", f.velocity);
        }
        down = f.tumbling;
        run = if hidden(w, &f) { run + dt } else { 0.0 };
        o.lost += if run > 0.0 { dt } else { 0.0 };
        if run > o.longest {
            (o.longest, o.when) = (run, o.time);
        }
        let now = f.camera.dir.angle_between(last) / dt;
        if !f.camera.cut && o.time > 0.5 {
            o.turn = o.turn.max(now);
            o.jerk = o.jerk.max((now - rate).abs() / dt);
        }
        (last, rate) = (f.camera.dir, now);
        for m in q.actors().moving.iter().filter(|m| m.prop == StageProp::Groomer) {
            // Модель: 2.18 м в стороны, от -4.0 до 4.1 вдоль хода.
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
                    last = f.camera.dir;
                }
                Order::Finished(_) => return o,
                _ => {}
            }
        }
    }
    panic!("{} за {who:?}: не доехал", l.data.id.title());
}

fn tour(who: Character) {
    let mut bad = vec![];
    for id in STORY.into_iter().filter(|_| std::env::var("LEVEL").is_err()).chain(std::env::var("LEVEL").ok().map(|v| STORY[v.parse::<usize>().unwrap() - 1])) {
        let l = world::load_level(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache"), id);
        for cruise in [15.5, 12.0] {
            let t = trip(&l, who, cruise);
            println!(
                "{who:?} {:18} круиз {cruise:4}: {:5.1} с, падений {}, возвратов {}; за хвоей {:.2} с, подряд {:.2} с (к {:.1} с); камера {:.2} рад/с, {:.0} рад/с²; до ратрака {:.2} м",
                id.title(), t.time, t.falls, t.caught, t.lost, t.longest, t.when, t.turn, t.jerk, t.gap
            );
            if t.falls > 1 || t.caught > 0 || t.longest > 0.12 || t.gap < 0.3 || t.jerk > 80.0 {
                bad.push(format!("{} круиз {cruise}", id.title()));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
#[test]
fn snowboarder_rides_the_whole_story() {
    tour(Character::Snowboarder);
}
#[test]
fn skier_rides_the_whole_story() {
    tour(Character::Skier);
}
