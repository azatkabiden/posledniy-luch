mod common;
use common::*;
use core3d::frame::FrameState;
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, BONES, Bone, PARENT, RiderPose};
use core3d::scene::World;
use sim::{Input, Sim};

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn rot(p: &RiderPose, b: Bone) -> Quat {
    Quat::from_mat4(&p.bones[b as usize])
}
fn local(p: &RiderPose, b: Bone) -> Quat {
    let par = PARENT[b as usize];
    if par == b { rot(p, b) } else { (rot(p, par).inverse() * rot(p, b)).normalize() }
}

fn scarf(b: Bone) -> bool {
    format!("{b:?}").starts_with("Scarf")
}

/// На чём стоит нога.
fn under(foot: Bone) -> Bone {
    match foot {
        _ if !SKI => Bone::Board,
        Bone::FootF => Bone::SkiL,
        _ => Bone::SkiR,
    }
}

fn check_body(w: &World, f: &FrameState, tag: &str) {
    let p = &f.pose;
    for &b in Bone::ALL {
        let (i, par) = (b as usize, PARENT[b as usize]);
        assert!(p.bones[i].is_finite(), "{tag}: {b:?} не число");
        if par == b {
            continue;
        }
        if SKI && par == Bone::Board && b != Bone::Pelvis {
            // Лыжи ходят порознь; расстояние между ними проверяет `play`.
            continue;
        }
        let (want, got) = ((BIND[i] - BIND[par as usize]).length(), p.pos(b).distance(p.pos(par)));
        // Шарф это ткань: его кости стоят по рядам ленты, она сминается, но почти не тянется.
        let (short, long) = if scarf(b) { (want, if f.tumbling { 0.8 } else { 0.45 } * want) } else { (4e-3, 4e-3) };
        assert!(want - got < short && got - want < long, "{tag}: длина {par:?}-{b:?} {got} вместо {want}");
        let m = core3d::glam::Mat3::from_mat4(p.bones[i]);
        assert!((m.determinant() - 1.0).abs() < 1e-3, "{tag}: {b:?} не жёсткая");
    }
    // Стопы на доске или каждая на своей лыже: положение и поворот.
    for foot in [Bone::FootF, Bone::FootB] {
        let deck = under(foot);
        let want = p.bones[deck as usize].transform_point3(BIND[foot as usize] - BIND[deck as usize]);
        assert!(p.pos(foot).distance(want) < 2e-3, "{tag}: стопа оторвалась на {}", p.pos(foot).distance(want));
        assert!(rot(p, foot).angle_between(rot(p, deck)) < 1e-2);
    }
    // Поднимаясь после падения, райдер упирается руками в рыхлый снег.
    let above = |q: Vec3| q.y - w.height(q.x, q.z);
    for (b, r) in [(Bone::Board, -0.07), (Bone::Pelvis, 0.03), (Bone::Head, 0.0), (Bone::HandF, -0.2), (Bone::HandB, -0.2)] {
        assert!(above(p.pos(b)) > r, "{tag}: {b:?} под снегом на {}", above(p.pos(b)));
    }
    let c = &f.camera;
    assert!(c.eye.is_finite() && above(c.eye) > 0.4, "{tag}: камера в снегу {}", above(c.eye));
    assert!((c.dir.length() - 1.0).abs() < 1e-3 && c.up.cross(c.dir).length() > 0.4, "{tag}: камера {c:?}");
}

/// Сгиб колена (0 прямая нога) и куда оно смотрит относительно носков.
fn knee(p: &RiderPose, l: (Bone, Bone, Bone)) -> (f32, f32) {
    let (h, k, a) = (p.pos(l.0), p.pos(l.1), p.pos(l.2));
    let bend = (k - h).angle_between(a - k);
    let mid = ((k - h).normalize() - (a - k).normalize()).normalize_or_zero();
    (bend, mid.dot(rot(p, under(l.2)) * -Vec3::X))
}
const LEGS: [(Bone, Bone, Bone); 2] = [(Bone::ThighF, Bone::ShinF, Bone::FootF), (Bone::ThighB, Bone::ShinB, Bone::FootB)];

/// Случайная игра: ввод меняется рывками, как с клавиатуры.
fn play(seed: u64, w: &World, time: f32, dt: impl Fn(&mut Rng) -> f32, mut each: impl FnMut(&Sim, &FrameState)) {
    let mut r = Rng(seed);
    let mut s = common::hero(w);
    let (mut t, mut next) = (0.0, 0.0);
    let mut i = Input::default();
    while t < time {
        if t >= next {
            next = t + 0.15 + r.f() * 1.6;
            let axis = |v: f32| if v < 0.33 { -1.0 } else if v < 0.66 { 0.0 } else { 1.0 };
            i = Input { steer: axis(r.f()), pitch: if r.f() < 0.2 { -1.0 } else { axis(r.f()).max(0.0) }, jump: r.f() < 0.3, grab: r.f() < 0.4, ..Default::default() };
            if r.f() < 0.1 {
                i.look = core3d::glam::Vec2::new(r.f() - 0.5, r.f() - 0.5) * 0.2;
            }
        }
        let d = dt(&mut r);
        let f = s.update(w, &i, d);
        t += d;
        if SKI && !s.down() {
            let p = &f.pose;
            let wide = (p.pos(Bone::SkiL) - p.pos(Bone::SkiR)).reject_from(rot(p, Bone::Board) * Vec3::Z).length();
            assert!((0.12..1.0).contains(&wide), "t{t:.2}: лыжи на расстоянии {wide:.2}");
        }
        each(&s, &f);
        if s.progress(w) > 0.97 {
            s.respawn(w);
        }
    }
}

fn wood() -> World {
    let mut w = rolling(1500.0);
    let mut r = Rng(77);
    for _ in 0..500 {
        let (x, z) = ((r.f() - 0.5) * 120.0, 60.0 + r.f() * 1400.0);
        tree(&mut w, x, z, 0.25 + r.f() * 0.3);
    }
    w
}

#[test]
fn random_play_stays_sane_for_ten_minutes() {
    let w = wood();
    let mut falls = 0;
    let mut was = false;
    play(5, &w, 600.0, |_| 1.0 / 60.0, |s, f| {
        check_body(&w, f, &format!("t{:.2} air{:.2} tumble{}", f.time, s.air_time(), f.tumbling));
        falls += (f.tumbling && !was) as u32;
        was = f.tumbling;
        assert!(f.contact.speed < 34.0);
    });
    println!("падений за 10 минут случайного ввода: {falls}");
}

/// Неумелый игрок на настоящей горе: деревья, дома, камни, края карты.
#[test]
fn clumsy_player_survives_the_real_mountain() {
    let w = world::load(&cache());
    for seed in [31, 32, 33] {
        let (mut falls, mut cuts, mut was, mut far) = (0, 0, false, 0.0f32);
        play(seed, &w, 600.0, |_| 1.0 / 60.0, |s, f| {
            check_body(&w, f, &format!("гора {seed} t{:.2} air{:.2} tumble{}", f.time, s.air_time(), f.tumbling));
            falls += (f.tumbling && !was) as u32;
            was = f.tumbling;
            cuts += f.camera.cut as u32;
            far = far.max(s.progress(&w));
        });
        println!("гора, сид {seed}: падений {falls}, возвратов {cuts}, дальше всего {far:.2}");
    }
}

#[test]
fn any_frame_time_is_safe() {
    let w = wood();
    for (seed, lo, hi) in [(3, 1.0 / 240.0, 1.0 / 240.0), (4, 0.1, 0.1), (6, 1.0 / 240.0, 0.1), (7, 0.0005, 0.004), (8, 0.0, 0.5)] {
        play(seed, &w, 60.0, move |r| lo + (hi - lo) * r.f().powi(3), |_, f| check_body(&w, f, &format!("сид {seed} t{:.3} dt {:.4} кувырок {}", f.time, f.dt, f.tumbling)));
    }
}

#[test]
fn joints_move_smoothly_and_stay_in_range() {
    let w = rolling(1500.0);
    let dt = 1.0 / 240.0;
    let mut last: Option<([Quat; BONES], [f32; BONES], RiderPose)> = None;
    let (mut top_v, mut top_a) = ([0.0f32; BONES], [0.0f32; BONES]);
    let (mut knees, mut ankle, mut neck, mut board_v) = ((f32::MAX, 0.0f32, f32::MAX), 0.0f32, 0.0f32, 0.0f32);
    let mut hold = 0;
    let mut hist = [0u32; 18];
    play(11, &w, 240.0, |_| dt, |s, f| {
        // Кувырок и подъём проверяются отдельно: там удар и есть удар.
        hold = if f.tumbling || f.camera.cut { 300 } else { hold - 1 };
        if hold > 0 {
            last = None;
            return;
        }
        let q: [Quat; BONES] = std::array::from_fn(|i| local(&f.pose, Bone::ALL[i]));
        let mut v = [0.0; BONES];
        if let Some((q0, v0, _)) = &last {
            for i in 0..BONES {
                v[i] = q[i].angle_between(q0[i]) / dt;
                top_v[i] = top_v[i].max(v[i]);
                if v0[i] > 0.0 {
                    top_a[i] = top_a[i].max((v[i] - v0[i]).abs() / dt);
                }
            }
            board_v = board_v.max(v[0]);
        }
        for l in LEGS {
            let (bend, toe) = knee(&f.pose, l);
            // В грэбе и в комке колено расходится вбок до упора: там предел мягче.
            let toe = if s.grab() > 0.3 || s.turns().1 != 0.0 { toe + 0.12 } else { toe };
            knees = (knees.0.min(bend), knees.1.max(bend), if bend > 0.35 { knees.2.min(toe) } else { knees.2 });
            let a = local_ankle(&f.pose, l);
            hist[(a.to_degrees() / 10.0) as usize] += 1;
            ankle = ankle.max(a);
        }
        neck = neck.max(rot(&f.pose, Bone::Chest).angle_between(rot(&f.pose, Bone::Head)));
        last = Some((q, v, f.pose));
    });
    println!("голеностоп по 10°: {hist:?}");
    println!("колено {:.0}..{:.0}°, к носкам не меньше {:.2}, голеностоп до {:.0}°, шея до {:.0}°", knees.0.to_degrees(), knees.1.to_degrees(), knees.2, ankle.to_degrees(), neck.to_degrees());
    for i in 0..BONES {
        println!("{:10?} скорость {:5.1} рад/с, ускорение {:6.0} рад/с²", Bone::ALL[i], top_v[i], top_a[i]);
        // Ткань, подвески и палки, которые обходят ноги, живее суставов.
        let name = format!("{:?}", Bone::ALL[i]);
        let soft = ["Scarf", "Pom", "Hem", "BackHem", "HoodTip", "Pack", "Lantern", "Strop", "Pole"].iter().any(|n| name.starts_with(n));
        if scarf(Bone::ALL[i]) {
            assert!(top_v[i] < 165.0, "{name}");
            continue;
        }
        if name == "Pom" && SKI {
            // На шлеме помпона нет.
            continue;
        }
        if soft {
            assert!(top_v[i] < 45.0 && top_a[i] < 5000.0, "{:?}", Bone::ALL[i]);
            continue;
        }
        assert!(top_v[i] < 26.0, "{:?} дёргается: {} рад/с", Bone::ALL[i], top_v[i]);
        assert!(top_a[i] < 2600.0, "{:?} щёлкает: {} рад/с²", Bone::ALL[i], top_a[i]);
    }
    assert!(knees.1 < 2.65 && knees.2 > 0.1 && ankle < 1.0 && neck < 1.5);
}

/// Наклон голени от нормали доски или лыжи.
fn local_ankle(p: &RiderPose, l: (Bone, Bone, Bone)) -> f32 {
    (p.pos(l.1) - p.pos(l.2)).angle_between(rot(p, under(l.2)) * Vec3::Y)
}

/// Ни одна кость не прыгает за шаг физики, что бы ни происходило: падение, подъём, трюк.
#[test]
fn nothing_teleports_between_steps() {
    let w = wood();
    for seed in 20..26 {
        let mut last: Option<RiderPose> = None;
        let mut was = false;
        let mut top = 0.0f32;
        play(seed, &w, 60.0, |_| 1.0 / 240.0, |s, f| {
            if let Some(p) = last.filter(|_| !f.camera.cut) {
                for &b in Bone::ALL {
                    let d = p.pos(b).distance(f.pose.pos(b)) * 240.0 - f.velocity.length();
                    let a = rot(&p, b).angle_between(rot(&f.pose, b)) * 240.0;
                    top = top.max(a);
                    assert!(d < 40.0 && a < 100.0, "{b:?} прыгнула: {d:.0} м/с, {a:.0} рад/с, t{:.3} кувырок {was}->{} воздух {:.2}", f.time, f.tumbling, s.air_time());
                }
            }
            was = f.tumbling;
            last = Some(f.pose);
        });
        println!("сид {seed}: быстрее всего {top:.0} рад/с");
    }
}

#[test]
fn every_grab_reaches_the_board() {
    let w = kicker(120.0, 3.2);
    let board = [
        ("indy", 0.0, Bone::HandB, Bone::Board, Vec3::new(-0.128, 0.0, -0.03)),
        ("melon", 0.0, Bone::HandF, Bone::Board, Vec3::new(0.145, 0.06, 0.16)),
        ("nose", 1.0, Bone::HandF, Bone::Board, Vec3::new(-0.05, 0.07, 0.62)),
        ("tail", -1.0, Bone::HandB, Bone::Board, Vec3::new(-0.05, 0.07, -0.62)),
    ];
    // Правая рука берёт правую лыжу, левая левую; носок лыжи смотрит в −X.
    let skis = [
        ("safety", 0.0, Bone::HandB, Bone::SkiR, Vec3::new(0.10, 0.06, -0.10)),
        ("safety left", 0.0, Bone::HandF, Bone::SkiL, Vec3::new(0.10, 0.06, 0.10)),
        ("nose", 1.0, Bone::HandB, Bone::SkiR, Vec3::new(-0.33, 0.06, -0.05)),
        ("tail", -1.0, Bone::HandB, Bone::SkiR, Vec3::new(0.36, 0.07, -0.06)),
    ];
    let mut missed = false;
    for (name, pitch, hand, deck, at) in if SKI { skis } else { board } {
        let mut s = common::hero(&w);
        s.teleport(&w, 0.1, 14.0);
        if name == "melon" || name == "safety left" {
            s.next_grab();
        }
        let (mut best, mut held) = (f32::MAX, 0.0);
        let mut z = 0.0;
        for _ in 0..800 {
            let i = Input { jump: z > 108.0 && z < 118.6, grab: z > 121.0, pitch: if z > 121.0 && z < 145.0 { pitch * 0.6 } else { 0.0 }, ..Default::default() };
            let f = s.update(&w, &i, 1.0 / 120.0);
            z = f.pose.pos(Bone::Board).z;
            if s.air_time() > 0.0 {
                let d = f.pose.pos(hand).distance(f.pose.bones[deck as usize].transform_point3(at));
                best = best.min(d);
                held += if d < 0.09 { 1.0 / 120.0 } else { 0.0 };
            }
        }
        println!("{name}: рука до канта {best:.3} м, держит {held:.2} с");
        missed |= best > 0.08 || held < 0.2;
    }
    assert!(!missed);
}

/// Падение не выбивает из спуска: кувырок с подъёмом укладываются в 2.2 с, удар виден один раз.
/// Изредка едва вставшего сбивает снова: такая пара идёт одним падением.
#[test]
fn falls_are_short_and_reported() {
    let w = wood();
    let (mut longest, mut falls, mut hits, mut pairs) = (0.0f32, 0, 0, 0);
    for seed in 40..46 {
        let mut t = 0.0f32;
        play(seed, &w, 200.0, |_| 1.0 / 60.0, |s, f| {
            hits += (f.contact.crash > 0.0) as u32;
            assert!(f.contact.crash == 0.0 || (0.8..45.0).contains(&f.contact.crash));
            if s.down() && !f.camera.cut {
                t += 1.0 / 60.0;
            } else {
                falls += (t > 0.0) as u32;
                pairs += (t > 2.25) as u32;
                longest = longest.max(t);
                t = 0.0;
            }
        });
    }
    println!("падений {falls}, самое долгое {longest:.2} с, кадров с ударом {hits}");
    assert!(falls > 5 && pairs <= 1 && longest <= 4.5 && hits > falls / 3);
}
