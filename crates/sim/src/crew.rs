//! Движения факельщиков: тот же герой и та же физика, снятые на ровном склоне.
//!
//! Герой едет змейкой по местам, а не по времени, поэтому каждый её изгиб одинаков. Два подряд ложатся в круг поз,
//! передняя рука поднята с факелом. Занимает десятки миллисекунд, зовётся при загрузке уровня.
use crate::{Input, Sim};
use core3d::crew::{Clip, FRAMES, Frame, IDLE, Moves, WAVE};
use core3d::glam::{Mat3, Quat, Vec2, Vec3};
use core3d::grid::Grid;
use core3d::level::Character;
use core3d::rig::{BIND, Bone, RiderPose};
use core3d::scene::{Surface, World};
use std::f32::consts::TAU;

const DT: f32 = 1.0 / 120.0;
/// Уклон склона, на котором снимаем: такой же, как у спуска с факелами.
const SLOPE: f32 = 0.10;
const LENGTH: f32 = 640.0;
/// Насколько сильно каждый герой жмёт в дугу, чтобы размах вышел как в `SWING`.
const STEER: [f32; 2] = [0.45, 0.45];
/// Столько змеек герой входит в ровный ход.
const WARM: usize = 8;

fn slope(k: f32) -> World {
    let (w, d) = (48, (LENGTH / 4.0) as usize + 24);
    let origin = Vec2::new(-94.0, -40.0);
    let mut near = Grid::filled(origin, 4.0, w, d, 0.0f32);
    for j in 0..d {
        for i in 0..w {
            near.data[j * w + i] = -near.node(i, j).y * k;
        }
    }
    let one = || Grid::filled(origin, 400.0, 2, 2, 0.0f32);
    let route: Vec<Vec3> = (0..=(LENGTH / 8.0) as usize).map(|i| Vec3::new(0.0, -8.0 * i as f32 * k, 8.0 * i as f32)).collect();
    World {
        surface: Grid::filled(origin, 4.0, w, d, Surface { groomed: 255, powder: 0, rock: 0, sky: 255 }),
        far: one(),
        sun_horizon: one(),
        far_sun_horizon: one(),
        lamp_map: one(),
        trees: vec![],
        props: vec![],
        lamps: vec![],
        garlands: vec![],
        cables: vec![],
        smoke: vec![],
        colliders: vec![],
        landmarks: vec![],
        spawn: route[0],
        spawn_yaw: 0.0,
        finish: route[route.len() - 1],
        near,
        route,
    }
}

/// Поза относительно точки на снегу: `ahead` куда едет, `up` нормаль.
fn local(p: &RiderPose, ahead: Vec3, up: Vec3) -> Frame {
    let side = up.cross(ahead).normalize_or(Vec3::X);
    let back = Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up))).inverse();
    let at = p.pos(Bone::Board);
    std::array::from_fn(|i| {
        let (_, q, t) = p.bones[i].to_scale_rotation_translation();
        ((back * q).normalize(), back * (t - at))
    })
}

/// Поднять переднюю руку с факелом: кисть чуть впереди плеча, на высоте глаз.
fn raise(f: &mut Frame) {
    use Bone::*;
    let bone = |a: Bone, b: Bone| (BIND[b as usize] - BIND[a as usize]).length();
    let (upper, fore) = (bone(UpperArmF, ForeArmF), bone(ForeArmF, HandF));
    let chest = f[Chest as usize].0;
    let up = (chest * Vec3::Y + Vec3::Y * 1.2).normalize();
    let (ahead, out) = (chest * -Vec3::X, chest * Vec3::Z);
    let s = f[UpperArmF as usize].1;
    let to = (ahead * 0.27 + out * 0.17 + up * 0.10).clamp_length_max(0.97 * (upper + fore));
    let d = to.length();
    // Локоть смотрит вниз и наружу.
    let along = (upper * upper - fore * fore + d * d) / (2.0 * d);
    let bend = (out * 0.5 - up).reject_from_normalized(to / d).normalize();
    let elbow = s + to / d * along + bend * (upper * upper - along * along).max(0.0).sqrt();
    let hand = s + to;
    let old = [UpperArmF, ForeArmF, HandF].map(|b| f[b as usize].1);
    let turn = |a: Vec3, b: Vec3| Quat::from_rotation_arc(a.normalize(), b.normalize());
    let (q1, q2) = (turn(old[1] - old[0], elbow - s), turn(old[2] - old[1], hand - elbow));
    for b in [FingersF, PoleL] {
        let (q, p) = f[b as usize];
        f[b as usize] = (q2 * q, hand + q2 * (p - old[2]));
    }
    f[UpperArmF as usize].0 = q1 * f[UpperArmF as usize].0;
    f[ForeArmF as usize] = (q2 * f[ForeArmF as usize].0, elbow);
    f[HandF as usize] = (q2 * f[HandF as usize].0, hand);
}

/// Две змейки подряд: кадры по местам и размах, который вышел.
fn weave(who: Character) -> ([Vec<Frame>; 2], f32, f32) {
    let w = slope(SLOPE);
    let mut s = Sim::with(&w, who);
    s.teleport(&w, 0.03, 9.0);
    let mut f = s.update(&w, &Input::default(), DT);
    let up = Vec3::new(0.0, 1.0, SLOPE).normalize();
    // Дуга отстаёт от нажатия: опережение подобрано так, чтобы размах вышел как в `SWING`.
    let gain = STEER[who as usize];
    let steer = |z: f32| Input { steer: (gain * (z / WAVE * TAU + 0.9).sin()).clamp(-1.0, 1.0), ..Input::default() };
    let mut seen: Vec<(f32, Vec2, Frame)> = vec![];
    let end = (WARM + 3) as f32 * WAVE;
    for _ in 0..(120.0 * 90.0) as usize {
        let z = f.pose.pos(Bone::Board).z;
        if z > end {
            break;
        }
        f = s.update(&w, &steer(z), DT);
        let p = f.pose.pos(Bone::Board);
        if p.z >= WARM as f32 * WAVE {
            let ahead = Vec3::new(f.velocity.x, 0.0, f.velocity.z).normalize_or(Vec3::Z);
            seen.push((p.z, Vec2::new(p.x, f.velocity.length()), local(&f.pose, ahead, up)));
        }
    }
    let near = |z: f32| &seen[seen.partition_point(|x| x.0 < z).min(seen.len() - 1)];
    // Где в этой записи змейка идёт через середину слева направо: оттуда начинается круг.
    let n = 256;
    let wave = |i: usize| (i as f32 / n as f32 * TAU, near((WARM as f32 + i as f32 / n as f32) * WAVE).1.x);
    let mid = (0..n).map(|i| wave(i).1).sum::<f32>() / n as f32;
    let (a, b) = (0..n).map(wave).fold((0.0, 0.0), |(a, b), (t, x)| (a + (x - mid) * t.sin(), b + (x - mid) * t.cos()));
    let swing = (a * a + b * b).sqrt() * 2.0 / n as f32;
    let start = WARM as f32 + (-b).atan2(a).rem_euclid(TAU) / TAU;
    let turns = [0, 1].map(|k| {
        (0..FRAMES)
            .map(|i| {
                let mut f = near((start + k as f32 + i as f32 / FRAMES as f32) * WAVE).2;
                raise(&mut f);
                f
            })
            .collect()
    });
    let pace = seen.iter().map(|s| s.1.y).sum::<f32>() / seen.len() as f32;
    (turns, swing, pace)
}

fn stand(who: Character) -> [Vec<Frame>; 2] {
    let w = slope(0.0);
    let mut s = Sim::with(&w, who);
    let mut f = s.update(&w, &Input::default(), DT);
    let step = (IDLE / FRAMES as f32 / DT).round() as usize;
    [0, 1].map(|_| {
        (0..FRAMES)
            .map(|_| {
                (0..step).for_each(|_| f = s.update(&w, &Input::default(), DT));
                // Стоя он смотрит туда, куда смотрит грудь: сноубордист тормозит боком и так и стоит.
                let chest = f.pose.bones[Bone::Pelvis as usize].transform_vector3(-Vec3::X);
                let mut p = local(&f.pose, Vec3::new(chest.x, 0.0, chest.z).normalize_or(Vec3::Z), Vec3::Y);
                raise(&mut p);
                p
            })
            .collect()
    })
}

/// Снять движения обоих героев.
pub fn moves() -> Moves {
    let clip = |t: [Vec<Frame>; 2]| Clip::new(&t[0], &t[1]);
    std::thread::scope(|s| {
        let all = Character::ALL.map(|who| (s.spawn(move || clip(weave(who).0)), s.spawn(move || clip(stand(who)))));
        let [(a, b), (c, d)] = all.map(|(x, y)| (x.join().expect("змейка"), y.join().expect("стойка")));
        Moves { ride: [a, c], idle: [b, d] }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use core3d::crew::{Mate, SWING, flame, torch};
    use core3d::rig::BONES;

    /// Записанная змейка того же размаха, что и линия, по которой едут: иначе наклон не сходился бы с дугой.
    #[test]
    fn recorded_wave_fits_the_line() {
        let mut bad = false;
        for who in Character::ALL {
            let (_, swing, pace) = weave(who);
            println!("{who:?}: размах {swing:.2} м, ход {pace:.1} м/с");
            bad |= (swing / SWING - 1.0).abs() > 0.25 || !(7.0..14.0).contains(&pace);
        }
        assert!(!bad);
    }

    #[test]
    fn torch_is_held_high_and_moves_smoothly() {
        let t = std::time::Instant::now();
        let m = moves();
        println!("запись {:.0} мс", t.elapsed().as_secs_f32() * 1e3);
        for who in Character::ALL {
            let at = |beat: f32, rest: f32| Mate { who, outfit: 0, pos: Vec3::ZERO, up: Vec3::Y, yaw: 0.0, beat, rest, idle: beat };
            for rest in [0.0, 0.5, 1.0] {
                let mut was = None::<RiderPose>;
                for i in 0..=400 {
                    let mate = at(i as f32 / 400.0, rest);
                    let p = m.pose(&mate);
                    let fire = flame(&torch(&mate, &p));
                    assert!(fire.y > p.pos(Bone::Head).y + 0.1 && fire.distance(p.pos(Bone::Head)) > 0.3, "{who:?} {rest}: огонь {fire}, голова {}", p.pos(Bone::Head));
                    if let Some(w) = was {
                        // Четырёхсотая доля змейки это 8 см пути, поза за неё меняется на сантиметры.
                        let d = (0..BONES).map(|b| (p.bones[b].w_axis - w.bones[b].w_axis).length()).fold(0.0, f32::max);
                        assert!(d < 0.07, "{who:?} {rest}: рывок {d:.3} м на {i}");
                    }
                    was = Some(p);
                }
            }
        }
    }
}
