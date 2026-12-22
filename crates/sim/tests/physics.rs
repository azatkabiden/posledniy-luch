mod common;
use common::*;
use core3d::frame::FrameState;
use core3d::glam::Vec3;
use core3d::rig::{BOARD_SIDECUT_RADIUS, Bone};
use sim::{Input, Sim};

const DT: f32 = 1.0 / 120.0;

fn run(s: &mut Sim, w: &core3d::scene::World, input: Input, time: f32) -> core3d::frame::FrameState {
    let mut f = s.update(w, &input, 0.0);
    for _ in 0..(time / DT) as usize {
        f = s.update(w, &input, DT);
    }
    f
}

#[test]
fn terminal_speed_matches_force_balance() {
    for (pitch, area, name) in [(0.0, 0.62, "стоя"), (1.0, 0.30, "в приседе")] {
        let w = plane(3000.0, 0.27);
        let mut s = common::hero(&w);
        s.teleport(&w, 0.02, 15.0);
        let v = run(&mut s, &w, Input { pitch, ..Default::default() }, 55.0).contact.speed;
        // g·sin = трение + воздух (плюс дополнительное сопротивление выше 25 м/с).
        let a = 0.27f32.atan();
        let pull = 9.81 * (a.sin() - 0.040 * a.cos());
        let (mut lo, mut hi) = (0.0f32, 60.0f32);
        for _ in 0..50 {
            let m = (lo + hi) / 2.0;
            let drag = 0.5 * 1.05 * area / 82.0 * m * m + 0.10 * (m - 27.0).max(0.0).powi(2);
            if drag < pull { lo = m } else { hi = m }
        }
        println!("предельная скорость {name}: {v:.2} м/с, теория {lo:.2}");
        assert!((v / lo - 1.0).abs() < 0.03, "{name}: {v} против {lo}");
        assert!(v < 31.5);
    }
}

/// Радиус по кривизне скорости на ровном снегу.
fn radius(speed: f32, steer: f32) -> (f32, f32, f32, f32) {
    let w = world(600.0, 1.0, 0.0, |_, _| 0.0);
    let mut s = common::hero(&w);
    s.teleport(&w, 0.4, speed);
    let inp = Input { steer, ..Default::default() };
    let mut f = run(&mut s, &w, inp, 0.9);
    let (mut sum, mut edge, mut v, mut skid) = (0.0, 0.0, 0.0, 0.0);
    let n = 60;
    for _ in 0..n {
        let a = f.velocity;
        f = s.update(&w, &inp, DT);
        let b = f.velocity;
        sum += (a.cross(b).y / (a.length() * b.length())).asin().abs() / DT / b.length();
        edge += f.contact.edge.abs();
        v += b.length();
        skid += f.contact.skid.abs();
    }
    let n = n as f32;
    (n / sum, edge / n, v / n, skid / n)
}

#[test]
fn slow_carve_follows_sidecut() {
    for steer in [1.0, -1.0] {
        let (r, edge, v, skid) = radius(8.2, steer);
        let theory = BOARD_SIDECUT_RADIUS * edge.cos();
        println!("карвинг {v:.1} м/с, кант {:.0}°: R = {r:.2} м, Rsc·cos = {theory:.2} м, увод {skid:.2} м/с", edge.to_degrees());
        assert!((r / theory - 1.0).abs() < 0.15, "R {r} против {theory}");
        assert!(skid < 0.08 * v);
    }
}

#[test]
fn fast_turn_balances_lean() {
    for v in [12.0, 16.0, 20.0] {
        let (r, edge, v, _) = radius(v, 1.0);
        // Наклон тела меньше закантовки на работу голеностопа (~7°).
        let theory = v * v / (9.81 * (edge - 0.13).tan());
        println!("дуга {v:.1} м/с, кант {:.0}°: R = {r:.1} м, равновесие {theory:.1} м", edge.to_degrees());
        assert!((r / theory - 1.0).abs() < 0.15);
    }
}

#[test]
fn flight_is_ballistic() {
    let w = kicker(120.0, 2.6);
    let mut s = common::hero(&w);
    s.teleport(&w, 0.115, 14.0);
    let mut start: Option<(f32, Vec3)> = None;
    let mut best = 0.0f32;
    for _ in 0..1200 {
        let f = s.update(&w, &Input::default(), DT);
        let t = s.air_time();
        if t > 0.05 {
            let (t0, v0) = *start.get_or_insert((t, f.velocity));
            let d = t - t0;
            if d > 0.3 {
                let fall = v0.y - f.velocity.y;
                assert!((fall / (9.81 * d) - 1.0).abs() < 0.04, "{fall} за {d}");
                let (a, b) = ((v0 * Vec3::new(1.0, 0.0, 1.0)).length(), (f.velocity * Vec3::new(1.0, 0.0, 1.0)).length());
                assert!(b <= a && b > a * 0.93);
            }
            best = best.max(t);
        } else if start.is_some() {
            break;
        }
        assert!(!f.tumbling);
    }
    println!("полёт {best:.2} с");
    assert!(best > 0.7);
}

#[test]
fn braking_stops_and_holds_on_slope() {
    let w = plane(900.0, 0.27);
    let mut s = common::hero(&w);
    s.teleport(&w, 0.1, 15.0);
    let mut t = 0.0;
    let z = s.update(&w, &Input::default(), DT).pose.pos(Bone::Board).z;
    let inp = Input { pitch: -1.0, ..Default::default() };
    while !s.parked() {
        s.update(&w, &inp, DT);
        t += DT;
        assert!(t < 8.0);
    }
    let a = s.update(&w, &inp, DT).pose.pos(Bone::Board);
    let b = run(&mut s, &w, Input::default(), 5.0).pose.pos(Bone::Board);
    println!("остановка с 15 м/с за {t:.1} с, {:.0} м, сползание за 5 с {:.3} м", a.z - z, a.distance(b));
    assert!(a.distance(b) < 0.1);
    let f = run(&mut s, &w, Input { steer: 0.5, ..Default::default() }, 3.0);
    assert!(f.contact.speed > 4.0, "не поехал: {}", f.contact.speed);
}

#[test]
fn trees_crash_and_rider_recovers() {
    let mut w = plane(900.0, 0.25);
    for i in -20..=20 {
        tree(&mut w, i as f32 * 1.1, 140.0, 0.3);
    }
    let mut s = common::hero(&w);
    s.teleport(&w, 0.1, 14.0);
    let (mut fell, mut down) = (false, 0.0);
    for _ in 0..(10.0 / DT) as usize {
        let f = s.update(&w, &Input::default(), DT);
        fell |= f.tumbling;
        down += if f.tumbling { DT } else { 0.0 };
    }
    println!("лежал {down:.1} с");
    assert!(fell && down < 3.0);
    assert!(!s.update(&w, &Input::default(), DT).tumbling);
}

#[test]
fn glancing_hit_deflects_without_fall() {
    let mut w = plane(900.0, 0.25);
    tree(&mut w, 0.62, 140.0, 0.3);
    let mut s = common::hero(&w);
    s.teleport(&w, 0.1, 14.0);
    let mut f = s.update(&w, &Input::default(), DT);
    for _ in 0..600 {
        f = s.update(&w, &Input::default(), DT);
        assert!(!f.tumbling);
    }
    assert!(f.pose.pos(Bone::Board).x < -0.1 && f.contact.speed > 8.0);
}

#[test]
fn frame_rate_does_not_change_the_run() {
    let end = |dt: f32| {
        let w = rolling(700.0);
        let mut s = common::hero(&w);
        s.teleport(&w, 0.05, 10.0);
        let n = (12.0 / dt).round() as usize;
        let mut f = s.update(&w, &Input::default(), 0.0);
        for i in 0..n {
            let t = i as f32 * dt;
            f = s.update(&w, &Input { steer: if (t / 1.5) as i32 % 2 == 0 { 0.8 } else { -0.8 }, ..Default::default() }, dt);
        }
        f.pose.pos(Bone::Pelvis)
    };
    let a = end(1.0 / 240.0);
    for dt in [1.0 / 120.0, 1.0 / 60.0, 1.0 / 30.0] {
        let d = end(dt).distance(a);
        println!("dt {dt:.4}: расхождение {d:.2} м");
        assert!(d < 1.5);
    }
}

#[test]
fn spins_land_straight() {
    for steer in [0.6, 1.0, -1.0] {
        let w = kicker(120.0, 2.6);
        let mut s = common::hero(&w);
        s.teleport(&w, 0.115, 13.0);
        let (mut spin, mut fell) = (0.0f32, false);
        for _ in 0..(6.0 / DT) as usize {
            let f = s.update(&w, &Input::default(), 0.0);
            let z = f.pose.pos(Bone::Board).z;
            let f = s.update(&w, &Input { jump: z > 108.0 && z < 118.6, steer: if z > 112.0 && z < 135.0 { steer } else { 0.0 }, grab: z > 122.0, ..Default::default() }, DT);
            if s.air_time() > 0.0 {
                spin = if s.trick().0.abs() > spin.abs() { s.trick().0 } else { spin };
            }
            fell |= f.tumbling;
        }
        println!("руль {steer}: вращение {:.0}°, упал: {fell}", spin.to_degrees());
        assert!(!fell && spin.abs() > 2.5);
    }
}

#[test]
fn flips_land() {
    for pitch in [-1.0, 1.0] {
        let w = kicker(120.0, 3.4);
        let mut s = common::hero(&w);
        s.teleport(&w, 0.1, 15.0);
        let (mut flip, mut fell) = (0.0f32, false);
        for _ in 0..(7.0 / DT) as usize {
            let f = s.update(&w, &Input::default(), 0.0);
            let z = f.pose.pos(Bone::Board).z;
            let f = s.update(&w, &Input { jump: z > 108.0 && z < 118.6, pitch: if z > 114.0 && z < 130.0 { pitch } else { 0.0 }, ..Default::default() }, DT);
            if s.air_time() > 0.0 {
                flip = if s.trick().1.abs() > flip.abs() { s.trick().1 } else { flip };
            }
            fell |= f.tumbling;
        }
        println!("сальто {pitch}: {:.0}°, упал: {fell}", flip.to_degrees());
        assert!(!fell && flip.abs() > 6.0);
    }
}

/// Отклик на клавишу: время до видимого наклона и до выраженной дуги, без рывков по дороге.
#[test]
fn controls_answer_at_once() {
    let w = plane(900.0, 0.25);
    let dt = 1.0 / 240.0;
    for (speed, from, to) in [(8.0, 0.0, 1.0), (13.0, 0.0, 1.0), (13.0, 0.0, -1.0), (19.0, 0.0, -1.0), (13.0, 1.0, -1.0), (13.0, -1.0, 1.0)] {
        let mut s = common::hero(&w);
        s.teleport(&w, 0.1, speed);
        let mut f = s.update(&w, &Input::default(), dt);
        for _ in 0..(1.2 / dt) as u32 {
            f = s.update(&w, &Input { steer: from, ..Default::default() }, dt);
        }
        // Наклон ног и корпуса поперёк хода, + вправо; доска отдельно.
        let read = |f: &FrameState| {
            let v = f.velocity.normalize();
            let r = v.cross(Vec3::Y).normalize();
            let tilt = |a: Vec3, b: Vec3| (b - a).dot(r).atan2((b - a).y);
            let p = &f.pose;
            (tilt(p.pos(Bone::Board), p.pos(Bone::Pelvis)), f.contact.edge, v.z.atan2(-v.x))
        };
        let (lean0, edge0, mut way) = read(&f);
        let (mut seen, mut turned, mut lean_v, mut jerk) = (None, None, 0.0f32, 0.0f32);
        let mut lean = lean0;
        for i in 1..240 {
            f = s.update(&w, &Input { steer: to, ..Default::default() }, dt);
            let (l, e, h) = read(&f);
            let t = i as f32 * dt * 1000.0;
            if (e - edge0).abs() > 0.07 || (l - lean0).abs() > 0.05 {
                seen.get_or_insert(t);
            }
            let rate = -(h - way) / dt * to;
            way = h;
            // Выраженная дуга: наклон 25° в нужную сторону и траектория заметно гнётся.
            if l * to > 0.42 && rate.abs() > 0.2 {
                turned.get_or_insert(t);
            }
            let v = (l - lean) / dt;
            lean = l;
            if i > 1 {
                jerk = jerk.max((v - lean_v).abs() / dt);
            }
            lean_v = v;
        }
        println!("{speed} м/с, руль {from}->{to}: видно через {seen:.0?} мс, дуга через {turned:.0?} мс, ускорение наклона {jerk:.0} рад/с²");
        let limit = if from == 0.0 { 350.0 } else { 520.0 };
        assert!(seen.unwrap() <= 80.0 && turned.unwrap() <= limit && jerk < 150.0);
    }
}
