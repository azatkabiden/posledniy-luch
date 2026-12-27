//! Весь сюжет автопилотом, за каждого героя: доезжает, не врезается в технику, а камера не теряет его за хвоей.
use core3d::frame::FrameState;
use core3d::glam::{Vec2, Vec3};
use core3d::level::{Character, Level, LEVELS, LevelId, StageProp};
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
    jolt: f32,
    /// Ближе всего к борту ратрака, м.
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
            println!("    {who:?} {cruise}: {:.1} с, упал на {:.3}, удар {:.1} м/с", o.time, facts.progress, f.contact.crash);
        }
        down = f.tumbling;
        // Лежащего под ёлкой ветки закрыть могут.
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
        // Склейка: направление скачет, скорость поворота считается заново.
        rate = if f.camera.cut || cut { f32::NAN } else { now };
        last = f.camera.dir;
        cut = f.camera.cut;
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
                    cut = true;
                }
                Order::Finished(_) => return o,
                _ => {}
            }
        }
    }
    panic!("{} за {who:?}: не доехал", l.data.id.title());
}

/// Округление у процессоров разное, и за два километра оно меняет весь заезд: удар о ствол то есть, то нет.
/// Поэтому случайное (падения, ветки) ограничено на всю серию, а плавность камеры и техника в каждом заезде.
fn tour(who: Character) {
    let mut bad = vec![];
    let (mut falls, mut caught, mut lost) = (0, 0, 0.0);
    // LEVEL=pass или имя любой другой трассы: только она.
    for id in LEVELS.iter().filter(|l| l.course && std::env::var("LEVEL").map_or(true, |v| v == l.key)).map(|l| l.id) {
        let l = world::load_level(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache"), id);
        for cruise in [15.5, 12.0] {
            let t = trip(&l, who, cruise, 6.0);
            println!(
                "{who:?} {:18} круиз {cruise:4}: {:5.1} с, падений {}, возвратов {}; за хвоей {:.2} с, подряд {:.2} с (к {:.1} с); камера {:.2} рад/с, {:.0} рад/с² (в {:.1} с); до ратрака {:.2} м",
                id.title(), t.time, t.falls, t.caught, t.lost, t.longest, t.when, t.turn, t.jerk, t.jolt, t.gap
            );
            (falls, caught, lost) = (falls + t.falls, caught + t.caught, lost + t.lost);
            if t.falls > 2 || t.caught > 1 || t.longest > 1.3 || t.gap < 0.3 || t.jerk > 80.0 {
                bad.push(format!("{} круиз {cruise}", id.title()));
            }
        }
    }
    assert!(bad.is_empty() && falls <= 4 && caught <= 3 && lost < 2.5, "{bad:?}, всего падений {falls}, возвратов {caught}, за хвоей {lost:.2} с");
}
#[test]
fn snowboarder_rides_the_whole_story() {
    tour(Character::Snowboarder);
}
#[test]
fn skier_rides_the_whole_story() {
    tour(Character::Skier);
}
/// Игрок часто съезжает в лес сам. Широкие дуги уводят туда же: столкновения здесь не важны, важно, что героя видно.
#[test]
fn the_camera_follows_through_the_woods() {
    let l = world::load_level(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache"), LevelId::BearForest);
    let (mut bad, mut lost) = (false, 0.0);
    for who in [Character::Snowboarder, Character::Skier] {
        for sweep in [10.0, 14.0, 18.0] {
            let t = trip(&l, who, 14.0, sweep);
            println!("{who:?} лес, дуги {sweep}: за хвоей {:.2} с, подряд {:.2} с (к {:.1} с); камера {:.2} рад/с, {:.0} рад/с² (в {:.1} с)", t.lost, t.longest, t.when, t.turn, t.jerk, t.jolt);
            lost += t.lost / 6.0;
            bad |= t.longest > 1.0 || t.jerk > 90.0;
        }
    }
    assert!(!bad && lost < 2.0, "за хвоей в среднем {lost:.2} с за заезд");
}
