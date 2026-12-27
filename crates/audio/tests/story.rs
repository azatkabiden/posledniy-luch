//! Уровни истории: погоня, спасение, перила, лыжи, полёт.
#[path = "../examples/support/analysis.rs"]
mod analysis;
#[path = "../examples/support/stage.rs"]
mod stage;

use analysis::*;
use audio::offline::{Inst, Offline, Played, layer};
use audio::{Cue, Grind};
use core3d::actors::Actors;
use core3d::glam::Vec3;
use core3d::level::*;
use stage::*;

const DT: f32 = 1.0 / 120.0;

struct Beat {
    m: Moment,
    a: Actors,
    cue: Option<Cue>,
    grind: Option<Grind>,
}
impl Default for Beat {
    fn default() -> Self {
        Self { m: Moment { speed: 16.0, ..Default::default() }, a: nobody(), cue: None, grind: None }
    }
}
fn play(id: LevelId, seed: u32, layers: u32, secs: f32, f: impl Fn(f32) -> Beat) -> (Vec<f32>, Vec<Played>) {
    let w = world();
    let mut a = Offline::new(&w, seed);
    a.set_level(&w, &level(id, &[]));
    a.set_layers(layers);
    a.record_notes(20_000);
    let mut out = vec![0.0; (secs * 48_000.0) as usize * 2];
    for (i, b) in out.chunks_mut(800).enumerate() {
        let t = i as f32 * DT;
        let s = f(t);
        if let Some(c) = s.cue {
            a.cue(c);
        }
        a.set_grind(s.grind);
        a.update(&frame(&s.m, t, DT, 0.0, 1300.0 + 10.0 * t, id.tod().0 + 0.05), &s.a, &w);
        a.render(b);
    }
    let n = a.notes().to_vec();
    (out, n)
}
fn level_db(x: &[f32], a: f32, b: f32) -> f64 {
    let s = &x[(a * 48_000.0) as usize * 2..(b * 48_000.0) as usize * 2];
    db(s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64)
}
fn once(t: f32, at: f32) -> bool {
    t - DT * 0.5 < at && at <= t + DT * 0.5
}
fn chased(id: LevelId, t: f32, from: f32, to: f32) -> Actors {
    let mut a = nobody();
    if (from..to).contains(&t) {
        let (z, threat) = (1300.0 + 10.0 * t, 0.4 + 0.5 * ((t - from) / (to - from)));
        if id == LevelId::Avalanche {
            a.avalanche = Some(avalanche(z, 25.0, 14.0, 18.0, threat));
        } else {
            a.bear = Some(bear(t, DT, 0.0, z, 8.0, threat, 16.0, false));
        }
    }
    a
}

/// Каждый уровень с разными зёрнами: ни одной ноты вне лада, даже на поворотах и в каденции.
#[test]
fn every_level_stays_in_scale() {
    for id in STORY {
        for seed in 0..3 {
            let (_, n) = play(id, seed, layer::MUSIC, 75.0, |t| Beat {
                a: if matches!(id, LevelId::BearForest | LevelId::Avalanche) { chased(id, t, 12.0, 45.0) } else { nobody() },
                cue: if once(t, 62.0) { Some(Cue::Finish) } else { None },
                grind: (id == LevelId::Sawmill && t % 5.0 > 3.5).then_some(Grind { kind: RailKind::Steel, speed: 9.0, length: 14.0, at: 0.4, side: 0.0 }),
                ..Default::default()
            });
            assert!(n.len() > 100, "{id:?}: музыка молчит");
            for p in n.iter().filter(|p| p.inst.pitched()) {
                assert!(p.chord.scale >> (p.midi % 12) & 1 == 1, "{id:?}, зерно {seed}: {p:?}");
            }
        }
    }
}

/// Погоня отвечает ударом сразу, тема меняется с тактом, держит 80–88 ударов в минуту и уходит вместе с угрозой.
#[test]
fn hunt_starts_on_time_and_lets_go() {
    const HUNT: u8 = 5;
    for seed in 0..8 {
        let (_, n) = play(LevelId::BearForest, seed, layer::MUSIC, 60.0, |t| Beat { a: chased(LevelId::BearForest, t, 15.0, 40.0), ..Default::default() });
        let hit = n.iter().find(|p| p.time > 15.0 && p.inst == Inst::Tom).map_or(99.0, |p| p.time);
        assert!(hit < 15.8, "зерно {seed}: на медведя музыка ответила только в {hit:.2}");
        let mine: Vec<&Played> = n.iter().filter(|p| p.theme == HUNT).collect();
        let (first, last) = (mine[0].time, mine[mine.len() - 1].time);
        assert!((15.0..18.8).contains(&first) && last < 43.6, "зерно {seed}: тема погони с {first:.2} по {last:.2}");
        // Малый на второй и четвёртой долях.
        let snare: Vec<f64> = mine.iter().filter(|p| p.inst == Inst::Snare && p.vel > 0.55).map(|p| p.time).collect();
        let mut gaps: Vec<f64> = snare.windows(2).map(|w| w[1] - w[0]).filter(|g| *g > 1.0).collect();
        gaps.sort_by(f64::total_cmp);
        let bpm = 120.0 / gaps[gaps.len() / 2];
        assert!((80.0..88.0).contains(&bpm), "зерно {seed}: {bpm:.0} ударов в минуту");
    }
}

/// Три минуты езды: темп ленивый, барабаны уходят и возвращаются, одинаковых тактов подряд нет.
#[test]
fn lofi_breathes_for_three_minutes() {
    for id in [LevelId::Summit, LevelId::Sawmill, LevelId::Village] {
        let (_, n) = play(id, 7, layer::MUSIC, 185.0, |_| Beat::default());
        let snare: Vec<f64> = n.iter().filter(|p| p.inst == Inst::Snare && p.vel > 0.55).map(|p| p.time).collect();
        let mut gaps: Vec<f64> = snare.windows(2).map(|w| w[1] - w[0]).collect();
        let rest = gaps.iter().filter(|g| **g > 5.0).count();
        gaps.sort_by(f64::total_cmp);
        let bpm = 120.0 / gaps[gaps.len() / 2];
        println!("{id:?}: {bpm:.0} уд/мин, пауз барабанов {rest}");
        assert!((68.0..=84.5).contains(&bpm) && rest >= 1, "{id:?}: {bpm:.1} уд/мин, пауз {rest}");
        // Мелодия и ритм двухтактов: сколько из них повторяют соседний.
        let len = 480.0 / bpm;
        let mut cells: Vec<Vec<(i32, u8)>> = vec![vec![]; (185.0 / len) as usize + 1];
        for p in &n {
            cells[(p.time / len) as usize].push((((p.time % len) * 8.0) as i32, p.midi));
        }
        let same = cells.windows(2).filter(|w| w[0].len() > 8 && w[0] == w[1]).count();
        assert_eq!(same, 0, "{id:?}: такт повторился дословно");
    }
}

/// Рёв низкий и глухой: почти вся энергия ниже 500 Гц, выше 2 кГц тише на 28 дБ, острых пиков нет.
#[test]
fn roar_is_deep() {
    for seed in 0..3 {
        let (x, _) = play(LevelId::BearForest, seed, layer::WILD, 15.5, |t| {
            let mut a = nobody();
            let roar = [0.5, 4.2, 8.0, 11.8].iter().any(|r| once(t, *r));
            a.bear = Some(core3d::actors::Bear { steps: 0, ..bear(t, DT, 0.0, 1300.0 + 10.0 * t, 8.0, 0.0, 9.0, roar) });
            Beat { a, ..Default::default() }
        });
        for r in 0..4 {
            let from = ([0.5, 4.2, 8.0, 11.8][r] * 48_000.0) as usize * 2;
            let p = power(&mono(&x[from..from + 2 * 131_072]));
            let sum = |a: f64, b: f64| p.iter().enumerate().filter(|(i, _)| (a..b).contains(&(*i as f64 * SR / 131_072.0))).map(|(_, v)| v).sum::<f64>();
            let (low, warm, top) = (sum(20.0, 500.0), sum(150.0, 500.0), sum(2000.0, 20_000.0));
            println!("зерно {seed}, рёв {r}: ниже 500 Гц {:.0}%, 150–500 {:.0}%, выше 2 кГц {:.0} дБ", 100.0 * low / sum(20.0, 20_000.0), 100.0 * warm / sum(20.0, 20_000.0), db(top / low));
            assert!(low / sum(20.0, 20_000.0) > 0.70 && warm / sum(20.0, 20_000.0) > 0.22 && db(top / low) < -28.0);
        }
    }
}

/// Лавина позади: музыка обрывается, зал дозвучивает, затем возвращается тихая тема.
#[test]
fn rescue_falls_into_silence() {
    let (x, _) = play(LevelId::Avalanche, 3, layer::MUSIC, 50.0, |t| Beat { a: chased(LevelId::Avalanche, t, 8.0, 30.0), ..Default::default() });
    let (chase, hush, later) = (level_db(&x, 24.0, 30.0), level_db(&x, 31.6, 32.4), level_db(&x, 40.0, 50.0));
    println!("погоня {chase:.1}, срыв {hush:.1}, после {later:.1} дБ");
    assert!(hush < chase - 12.0 && later > hush + 5.0 && later < chase);
}

/// Накрыло: мир смолкает и возвращается.
#[test]
fn caught_goes_quiet() {
    let (x, _) = play(LevelId::Avalanche, 3, layer::ALL & !layer::HITS, 20.0, |t| Beat { a: chased(LevelId::Avalanche, t, 1.0, 20.0), cue: if once(t, 10.0) { Some(Cue::Caught) } else { None }, ..Default::default() });
    let (before, during, after) = (level_db(&x, 8.0, 10.0), level_db(&x, 11.5, 12.5), level_db(&x, 16.0, 20.0));
    println!("до {before:.1}, под снегом {during:.1}, после {after:.1} дБ");
    assert!(during < before - 20.0 && after > during + 15.0);
}

/// Короткий прыжок музыку не меняет. В долгом она уходит вглубь, а после касания мягко, без скачка, возвращается.
#[test]
fn music_holds_its_breath() {
    let hold = |long: f32| play(LevelId::BearForest, 5, layer::MUSIC, 24.0, move |t| Beat {
        a: chased(LevelId::BearForest, t, 2.0, 24.0),
        m: Moment { speed: 16.0, air: if (18.0..18.0 + long).contains(&t) { 2.0 } else { 0.0 }, ..Default::default() },
        ..Default::default()
    }).0;
    let (long, hop, plain) = (hold(2.2), hold(0.8), hold(0.0));
    assert!(hop == plain, "короткий прыжок тронул музыку");
    // Пара первых разностей оставляет верх спектра.
    let top = |x: &[f32], a: f32, b: f32| {
        let y: Vec<f32> = x.windows(5).map(|w| w[4] - 2.0 * w[2] + w[0]).collect();
        level_db(&y, a, b)
    };
    let all = |a: f32, b: f32| level_db(&long, a, b) - level_db(&plain, a, b);
    let drop = top(&long, 19.6, 20.2) - top(&plain, 19.6, 20.2);
    let (deep, soft, back) = (all(19.6, 20.2), all(20.2, 20.45), all(21.4, 23.0));
    println!("в полёте верх {drop:.1} дБ, вся {deep:.1} дБ; сразу после касания {soft:.1}, через секунду {back:.1} дБ");
    assert!(drop < -18.0 && deep < -6.0 && soft < -1.0 && back > -1.0);
}

/// На открытой вершине музыка отступает на пару децибел, у деревни снова играет полно.
#[test]
fn music_steps_back_on_the_open_summit() {
    let w = world();
    // Первые 1000 м мира открыты, деревня начинается за 2600 м.
    let take = |z: f32| {
        let mut a = Offline::new(&w, 5);
        a.set_level(&w, &level(LevelId::Summit, &[]));
        a.set_layers(layer::MUSIC);
        let mut out = vec![0.0; 30 * 96_000];
        for (i, b) in out.chunks_mut(800).enumerate() {
            a.update(&frame(&Moment::default(), i as f32 * DT, DT, 0.0, z, 0.1), &nobody(), &w);
            a.render(b);
        }
        level_db(&out, 12.0, 30.0)
    };
    let (open, village) = (take(500.0), take(3200.0));
    println!("вершина {open:.1} дБ, деревня {village:.1} дБ");
    assert!((-4.0..-1.5).contains(&(open - village)));
}

/// Медведь слышен с той стороны, где он есть, и тем громче, чем ближе.
#[test]
fn bear_has_a_place() {
    let hear = |x: f32, gap: f32| {
        let (s, _) = play(LevelId::BearForest, 1, layer::WILD, 5.0, |t| {
            let mut a = nobody();
            let mut b = bear(t, DT, 0.0, 1300.0 + 10.0 * t, gap, 0.5, 15.0, false);
            b.pos.x = x;
            a.bear = Some(b);
            Beat { a, ..Default::default() }
        });
        let ch = |k: usize| db(s.iter().skip(k + 48_000).step_by(2).map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64);
        (ch(0), ch(1))
    };
    // Экранное «вправо» это -X.
    let (l, r) = hear(-7.0, 9.0);
    let (_, far) = hear(-7.0, 60.0);
    println!("справа: левый {l:.1}, правый {r:.1}; далеко {far:.1}");
    assert!(r > l + 3.0 && r > far + 8.0);
}

/// Перила мягкие: ничего яркого, тише ветра на той же скорости, сталь светлее бокса, длинная труба гудит ниже короткой.
#[test]
fn rails_are_soft() {
    let speed = 12.0;
    let ride = |kind: RailKind, length: f32| {
        play(LevelId::Sawmill, 1, layer::RAIL, 4.0, |t| Beat { grind: (0.5..3.5).contains(&t).then_some(Grind { kind, speed, length, at: (t - 0.5) / 3.0, side: 0.0 }), ..Default::default() }).0
    };
    let part = |x: &[f32]| {
        let p = power(&mono(&x[96_000..96_000 + 2 * 65_536]));
        let f = |i: usize| i as f64 * SR / 65_536.0;
        let all: f64 = p.iter().sum();
        let sum = |a: f64, b: f64| p.iter().enumerate().filter(|(i, _)| (a..b).contains(&f(*i))).map(|(_, v)| v).sum::<f64>() / all;
        let mean = p.iter().enumerate().filter(|(i, _)| (80.0..600.0).contains(&f(*i))).map(|(i, v)| v * f(i)).sum::<f64>() / all / sum(80.0, 600.0);
        (sum(20.0, 500.0), sum(2500.0, 20_000.0), mean)
    };
    let wind = lufs(&play(LevelId::Sawmill, 1, layer::WIND, 6.0, |_| Beat { grind: Some(Grind { kind: RailKind::Box, speed, length: 12.0, at: 0.5, side: 0.0 }), m: Moment { speed, air: 0.8, ..Default::default() }, ..Default::default() }).0[2 * 96_000..]);
    let mut low = vec![];
    for kind in [RailKind::Steel, RailKind::Box, RailKind::Log] {
        let x = ride(kind, 12.0);
        let (loud, (warm, sharp, _)) = (lufs(&x[2 * 48_000..2 * 160_000]), part(&x));
        println!("{kind:?}: {loud:.1} LUFS (ветер {wind:.1}), ниже 500 Гц {:.0}%, выше 2.5 кГц {:.3}%", 100.0 * warm, 100.0 * sharp);
        assert!(level_db(&x, 0.0, 0.49) < -100.0 && loud < wind && warm > 0.75 && sharp < 0.005);
        low.push(warm);
    }
    assert!(low[0] < low[1]);
    let (short, long) = (part(&ride(RailKind::Steel, 6.0)).2, part(&ride(RailKind::Steel, 30.0)).2);
    println!("гул трубы: 6 м {short:.0} Гц, 30 м {long:.0} Гц");
    assert!(long < short * 0.9);
}

/// Упавшая далеко сосна доходит позже: звук идёт 340 м/с.
#[test]
fn far_pine_is_late() {
    let fall = |d: f32| {
        let (x, _) = play(LevelId::BearForest, 1, layer::WILD, 5.0, |t| {
            let mut a = nobody();
            let mut p = pine(0, on(0.0, 1300.0 + 10.0 * t + d), Vec3::X, 12.0, 0.0, 9.0, DT);
            (p.spin, p.crack, p.impact) = (0.0, false, if once(t, 1.0) { 13.0 } else { 0.0 });
            p.at = on(0.0, 1310.0 + d);
            a.trees.push(p);
            Beat { a, ..Default::default() }
        });
        let i = x.iter().position(|v| v.abs() > 1e-3).unwrap() / 2;
        i as f32 / 48_000.0 - 1.0
    };
    let (near, far) = (fall(15.0), fall(200.0));
    println!("рядом через {:.0} мс, в двухстах метрах через {:.0} мс", near * 1e3, far * 1e3);
    assert!(near < 0.08 && (0.55..0.70).contains(&far));
}

/// Уровень убран, новый ещё собирается: ни шороха снега, ни ветра, ни погони прежнего спуска, только обычный тихий фон.
#[test]
fn leaving_a_level_is_quiet() {
    let w = world();
    let after = |ride: f32| {
        let mut a = Offline::new(&w, 3);
        a.set_level(&w, &level(LevelId::Avalanche, &[]));
        a.set_layers(layer::ALL & !layer::MUSIC);
        let mut out = vec![0.0; 7 * 48_000 * 2];
        for (i, b) in out.chunks_mut(800).enumerate() {
            let t = i as f32 * DT;
            if t < ride {
                a.update(&frame(&Moment { speed: 20.0, ..Default::default() }, t, DT, 0.0, 1300.0 + 10.0 * t, 0.4), &chased(LevelId::Avalanche, t, 0.5, 9.0), &w);
            } else if once(t, ride) {
                a.leave();
            }
            a.render(b);
        }
        level_db(&out, 6.0, 7.0)
    };
    let (rode, stood, riding) = (after(3.0), after(0.0), after(9.0));
    assert!((rode - stood).abs() < 3.0 && rode < riding - 10.0, "после езды {rode:.0} дБ, без неё {stood:.0} дБ, на ходу {riding:.0} дБ");
}
