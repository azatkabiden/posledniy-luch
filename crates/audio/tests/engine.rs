#[path = "../examples/support/analysis.rs"]
mod analysis;
#[path = "../examples/support/stage.rs"]
mod stage;

use analysis::*;
use audio::{Cue, Grind, UiSound};
use audio::offline::{Inst, Offline, instrument, layer};
use core3d::actors::*;
use core3d::glam::{Mat4, Vec3};
use core3d::level::*;
use core3d::scene::World;
use stage::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Считает обращения к куче из помеченного участка своего потока.
struct Watch;
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static HITS: Cell<u32> = const { Cell::new(0) };
}
fn note() {
    if ON.try_with(|o| o.get()).unwrap_or(false) {
        HITS.with(|h| h.set(h.get() + 1));
    }
}
// SAFETY: всё передаётся системному распределителю без изменений.
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        note();
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note();
        unsafe { System.realloc(p, l, n) }
    }
}
#[global_allocator]
static A: Watch = Watch;

const DT: f32 = 1.0 / 120.0;
const STEP: usize = 400 * 2;

struct Dice(u32);
impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    fn wild(&mut self, scale: f32) -> f32 {
        match (self.unit() * 12.0) as u32 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => -1e30,
            3 => 0.0,
            _ => (self.unit() * 2.0 - 1.0) * scale,
        }
    }
}

/// Все актёры сразу, каждый местами с мусором вместо чисел.
fn mess(d: &mut Dice, i: usize, _: &World) -> Actors {
    let mut a = nobody();
    if i / 400 % 2 == 0 {
        let mut b = bear(i as f32 * DT, DT, 0.0, d.unit() * 3600.0, 10.0, d.wild(1.0), d.wild(20.0), d.unit() < 0.05);
        if d.unit() < 0.05 {
            b.pos.x = d.wild(100.0);
        }
        a.bear = Some(b);
    }
    if i / 700 % 2 == 0 {
        a.avalanche = Some(avalanche(d.unit() * 3600.0, d.wild(60.0), d.wild(20.0), d.wild(30.0), d.wild(1.0)));
    }
    for k in 0..12 {
        let mut p = pine(k, on(d.wild(40.0), d.wild(3600.0)), Vec3::X, d.wild(15.0), 0.0, 0.0, DT);
        (p.spin, p.impact, p.crack) = (d.wild(3.0), if d.unit() < 0.1 { d.wild(20.0) } else { 0.0 }, d.unit() < 0.05);
        a.trees.push(p);
        let prop = [StageProp::RollingLog, StageProp::Groomer, StageProp::Sleigh][k as usize % 3];
        a.moving.push(MovingProp { prop, transform: Mat4::from_translation(on(d.wild(30.0), d.wild(3600.0))), vel: Vec3::new(d.wild(10.0), d.wild(10.0), d.wild(10.0)) });
    }
    if i / 500 % 3 == 0 {
        a.fireworks = Some((on(d.wild(100.0), 3500.0), if d.unit() < 0.1 { d.wild(20.0) } else { (i % 500) as f32 * DT }));
    }
    if d.unit() < 0.02 {
        a.light_picked = Some(Vec3::splat(d.wild(10.0)));
    }
    a
}

/// Любой мусор на входе: на выходе конечные числа под потолком, ни одного денормала, ни одного выделения.
#[test]
fn garbage_in_clean_sound_out() {
    let w = world();
    let mut a = Offline::new(&w, 3);
    let mut d = Dice(12345);
    let mut buf = vec![0.0f32; STEP];
    for i in 0..120 * 90 {
        let m = Moment {
            speed: d.wild(60.0), edge: d.wild(2.0), skid: d.wild(30.0), load: d.wild(6.0), depth: d.wild(2.0), groomed: d.wild(2.0), powder: d.wild(2.0),
            air: if d.unit() < 0.3 { d.wild(20.0) } else { 0.0 }, lift: d.wild(10.0), impact: if d.unit() < 0.1 { d.wild(30.0) } else { 0.0 }, crash: if d.unit() < 0.05 { d.wild(30.0) } else { 0.0 }, tumbling: d.unit() < 0.3, ice: d.wild(2.0),
        };
        let mut f = frame(&m, i as f32 * DT, DT, 0.0, d.unit() * 3600.0, d.wild(1.0));
        if d.unit() < 0.02 {
            f.camera.dir = Vec3::ZERO;
        }
        if d.unit() < 0.02 {
            f.dt = d.wild(0.1);
        }
        if d.unit() < 0.01 {
            a.set_paused(d.unit() < 0.5);
            a.ui([UiSound::Move, UiSound::Select, UiSound::Back, UiSound::Tick, UiSound::Open, UiSound::Close][(d.unit() * 6.0) as usize]);
            a.set_volumes(d.wild(1.0).max(0.5), d.wild(1.0), d.wild(1.0));
        }
        let story = mess(&mut d, i, &w);
        if d.unit() < 0.02 {
            a.cue([Cue::Checkpoint, Cue::Goal, Cue::Light, Cue::Caught, Cue::Finish][(d.unit() * 5.0) as usize]);
        }
        if d.unit() < 0.05 {
            let kind = [RailKind::Steel, RailKind::Box, RailKind::Log, RailKind::Edge][(d.unit() * 4.0) as usize];
            a.set_grind((d.unit() < 0.6).then(|| Grind { kind, speed: d.wild(30.0), length: d.wild(60.0), at: d.wild(1.0), side: d.wild(1.0) }));
            a.set_character(if d.unit() < 0.5 { Character::Skier } else { Character::Snowboarder });
        }
        if i % 1800 == 0 {
            // Смена уровня готовит карту леса, это игровой поток под затемнением: ему память можно.
            a.set_level(&w, &stage::level([LevelId::BearForest, LevelId::Avalanche, LevelId::Sawmill, LevelId::Village, LevelId::Summit, LevelId::Free][i / 1800 % 6], &[(StageProp::SawmillHall, 30.0, 900.0), (StageProp::Beacon, 3.0, 1500.0), (StageProp::Groomer, 9.0, 2000.0)]));
        }
        // Первые кадры трекер и движок только разгоняются, но память не нужна и там.
        ON.with(|o| o.set(true));
        a.update(&f, &story, &w);
        a.render(&mut buf);
        ON.with(|o| o.set(false));
        for v in &buf {
            assert!(v.is_finite() && v.abs() <= 0.9, "кадр {i}: {v}");
            assert!(!v.is_subnormal(), "денормал на кадре {i}");
        }
    }
    assert_eq!(HITS.with(|h| h.get()), 0, "поток звука трогает кучу");
}

/// Прогон: `f(время)` даёт миг, наружу звук выбранных слоёв.
fn play(secs: f32, layers: u32, f: impl Fn(f32) -> Moment) -> Vec<f32> {
    let w = world();
    let mut a = Offline::new(&w, 9);
    a.set_layers(layers);
    let mut out = vec![0.0; (secs * 48_000.0) as usize * 2];
    for (i, b) in out.chunks_mut(STEP).enumerate() {
        let t = i as f32 * DT;
        a.update(&frame(&f(t), t, DT, 0.0, 500.0, 0.1), &nobody(), &w);
        a.render(b);
    }
    out
}
fn loud_db(x: &[f32], a: f32, b: f32) -> f64 {
    let s = &x[(a * 48_000.0) as usize * 2..(b * 48_000.0) as usize * 2];
    db(s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64)
}
fn jolt(x: &[f32]) -> f32 {
    x.windows(5).map(|w| (w[4] - 2.0 * w[2] + w[0]).abs()).fold(0.0, f32::max)
}

/// Параметры скачут каждые 50 мс, а излом сигнала не больше, чем у самого звонкого ровного состояния.
#[test]
fn jumps_do_not_click() {
    let loud = Moment { speed: 18.0, edge: 0.7, skid: 6.0, load: 2.0, depth: 0.2, groomed: 0.9, powder: 0.1, ..Default::default() };
    // Ветер отдельно: он гладкий, и щелчок в нём не спрячется за хрустом.
    for layers in [layer::SNOW | layer::WIND, layer::WIND] {
        let steady = play(6.0, layers, |_| loud);
        let jumpy = play(6.0, layers, |t| match (t * 20.0) as u32 % 4 {
            0 => loud,
            1 => Moment { speed: 0.0, ..Default::default() },
            2 => Moment { air: 3.0, load: 0.0, speed: 18.0, ..Default::default() },
            _ => Moment { groomed: 0.0, powder: 1.0, skid: 0.0, ..loud },
        });
        let (s, j) = (jolt(&steady), jolt(&jumpy));
        println!("излом ровный {s:.4}, при скачках {j:.4}");
        assert!(j < s * 1.35);
    }
}

#[test]
fn snow_answers_quickly() {
    // Занос на 2-й секунде, отрыв на 4-й, касание на 5-й.
    let x = play(6.0, layer::SNOW, |t| Moment { speed: 12.0, skid: if t > 2.0 { 5.0 } else { 0.0 }, air: if (4.0..5.0).contains(&t) { 1.0 } else { 0.0 }, ..Default::default() });
    let (calm, slide) = (loud_db(&x, 1.0, 2.0), loud_db(&x, 2.5, 4.0));
    let early = loud_db(&x, 2.06, 2.16);
    let (air, back) = (loud_db(&x, 4.2, 4.95), loud_db(&x, 5.05, 5.15));
    println!("спокойно {calm:.1}, занос {slide:.1}, через 60–160 мс {early:.1}, в воздухе {air:.1}, после касания {back:.1} дБ");
    assert!(slide > calm + 4.0);
    assert!(early > calm + (slide - calm) * 0.5);
    assert!(air < calm - 40.0);
    assert!(back > slide - 6.0);
}

/// Скорость, занос и вельвет слышны как разные звуки, а верхняя середина нигде не торчит.
#[test]
fn snow_states_differ_and_never_bite() {
    let base = Moment::default();
    let hard = Moment { groomed: 0.95, powder: 0.05, depth: 0.015, ..base };
    let states = [
        ("медленно", Moment { speed: 4.0, ..base }), ("целина", base), ("дуга", Moment { edge: 0.75, load: 1.8, ..base }), ("занос", Moment { skid: 5.0, edge: 0.4, load: 1.5, ..base }),
        ("вельвет", hard), ("кант", Moment { speed: 17.0, edge: 0.8, load: 1.8, ..hard }),
    ];
    let mut loud = vec![];
    for (name, m) in states {
        let r = report(&play(5.0, layer::SNOW, |_| m));
        let p = |i: usize| 10f64.powf(r.bands[i].1 / 10.0);
        let (body, bite) = (p(3) + p(4) + p(5), p(6) + p(7));
        println!("{name}: LUFS {:.1}, 2–8 кГц относительно 250–2000 Гц {:.1} дБ", r.lufs, db(bite / body));
        assert!(db(bite / body) < -6.0, "{name} режет слух");
        loud.push(r.lufs);
    }
    assert!(loud[0] < loud[1] && loud[1] < loud[3] && loud[4] < loud[5]);
    assert!(loud.iter().all(|l| (-42.0..-14.0).contains(l)));
}

/// Лёд шуршит глухо и тепло, гул озера приходит не сразу, а без льда слой молчит до последнего бита.
#[test]
fn ice_is_soft_and_only_on_ice() {
    let base = Moment { groomed: 0.0, powder: 0.0, ice: 1.0, depth: 0.0, ..Default::default() };
    for (name, m) in [("прямо", base), ("дуга", Moment { edge: 0.6, skid: 1.5, load: 1.5, ..base }), ("занос", Moment { skid: 5.0, edge: 0.4, load: 1.5, ..base }), ("медленно", Moment { speed: 7.0, ..base })] {
        let r = report(&play(10.0, layer::SNOW, |_| m));
        let p = |i: usize| 10f64.powf(r.bands[i].1 / 10.0);
        let (body, bite) = (p(3) + p(4) + p(5), p(6) + p(7));
        println!("лёд, {name}: LUFS {:.1}, 2–8 кГц относительно 250–2000 Гц {:.1} дБ", r.lufs, db(bite / body));
        assert!(db(bite / body) < -12.0, "{name}: лёд звенит резко");
        assert!((-42.0..-16.0).contains(&r.lufs), "{name}: {:.1}", r.lufs);
    }
    let x = play(4.0, layer::SNOW, |t| if t < 2.0 { Moment::default() } else { base });
    let y = play(4.0, layer::SNOW, |_| Moment::default());
    assert!(x[..190_000] == y[..190_000], "снег до льда изменился");
}

/// Высота ноты по автокорреляции с уточнением параболой.
fn pitch(x: &[f32], near: f64) -> f64 {
    let m = mono(x);
    let m = &m[9600..9600 + 24_000];
    let lag = SR / near;
    let c = |k: usize| m[..m.len() - k].iter().zip(&m[k..]).map(|(a, b)| a * b).sum::<f64>();
    // Дальний кратный период даёт точность в доли цента.
    // Окно поиска уже полупериода, иначе поймается соседний кратный.
    let n = (4000.0 / lag).floor().min(30.0);
    let (a, b) = ((lag * (n - 0.4)) as usize, (lag * (n + 0.4)) as usize);
    let k = (a..=b).max_by(|p, q| c(*p).total_cmp(&c(*q))).unwrap();
    let (l, o, r) = (c(k - 1), c(k), c(k + 1));
    SR * n / (k as f64 + 0.5 * (l - r) / (l - 2.0 * o + r))
}
#[test]
fn instruments_are_in_tune() {
    for (inst, notes, limit) in [(Inst::Piano, [45, 60, 74], 6.0), (Inst::Kalimba, [69, 76, 84], 4.0), (Inst::Bass, [36, 43, 48], 6.0), (Inst::Pluck, [53, 60, 67], 4.0), (Inst::Keys, [53, 60, 67], 3.0)] {
        for m in notes {
            let hz = 440.0 * 2f64.powf((m as f64 - 69.0) / 12.0);
            let cents = 1200.0 * (pitch(&instrument(inst, m, 0.6, 2.0, 1.0), hz) / hz).log2();
            println!("{inst:?} {m}: {cents:+.2} цента");
            assert!(cents.abs() < limit, "{inst:?} {m} фальшивит на {cents:.1} цента");
        }
    }
}

/// Двадцать спусков с разными зёрнами: ни одной ноты вне лада, темы сменяются вовремя.
#[test]
fn music_follows_the_sunset() {
    let w = world();
    for seed in 0..20 {
        let mut a = Offline::new(&w, seed);
        a.set_layers(layer::MUSIC);
        a.record_notes(8000);
        let mut buf = vec![0.0; STEP * 4];
        for i in 0..30 * 240 {
            let t = i as f32 / 30.0;
            a.update(&frame(&Moment::default(), t, DT, 0.0, t * 15.0, tod(t * 15.0)), &nobody(), &w);
            a.render(&mut buf);
        }
        let mut seen = [f64::MAX; 4];
        for n in a.notes() {
            seen[n.theme as usize] = seen[n.theme as usize].min(n.time);
            if n.inst.pitched() {
                assert!(n.chord.scale >> (n.midi % 12) & 1 == 1, "зерно {seed}: {n:?}");
            }
        }
        // Границы тем лежат на tod 0.22, 0.47 и 0.64; ждать смены не дольше двух тактов.
        for (th, edge) in [(1, 0.22), (2, 0.47), (3, 0.64)] {
            let due = (0..240).find(|s| tod(*s as f32 * 15.0) >= edge).unwrap() as f64;
            assert!(seen[th] > due - 1.0 && seen[th] < due + 9.5, "зерно {seed}: тема {th} в {:.1} вместо {due}", seen[th]);
        }
    }
}

#[test]
fn pause_hides_effects_and_softens_music() {
    let w = world();
    let mut a = Offline::new(&w, 4);
    let take = |a: &mut Offline, secs: f32| {
        let mut out = vec![0.0; (secs * 48_000.0) as usize * 2];
        for b in out.chunks_mut(STEP) {
            a.update(&frame(&Moment { skid: 3.0, ..Default::default() }, 0.0, DT, 0.0, 500.0, 0.1), &nobody(), &w);
            a.render(b);
        }
        out
    };
    let on = report(&take(&mut a, 8.0));
    a.set_paused(true);
    take(&mut a, 1.5);
    let off = report(&take(&mut a, 8.0));
    println!("езда {:.1} LUFS, пауза {:.1}; 1–4 кГц: {:.0} -> {:.0}", on.lufs, off.lufs, on.bands[5].1, off.bands[5].1);
    assert!(off.lufs < on.lufs - 3.0 && off.bands[5].1 < on.bands[5].1 - 9.0);
}

/// Удар о ствол слышен сразу, лёгкое касание (и просто потеря скорости) молчит.
#[test]
fn tree_hit_is_heard() {
    let w = world();
    let tree = w.trees[40].pos;
    let hit = |force: f32| {
        let mut a = Offline::new(&w, 2);
        a.set_layers(layer::HITS);
        let mut out = vec![0.0; 48_000 * 2];
        for (i, b) in out.chunks_mut(STEP).enumerate() {
            let m = Moment { speed: if i < 30 { 13.0 } else { 3.0 }, crash: if i == 30 { force } else { 0.0 }, ..Default::default() };
            a.update(&frame(&m, i as f32 * DT, DT, tree.x + 0.6, tree.z, 0.4), &nobody(), &w);
            a.render(b);
        }
        (loud_db(&out, 0.0, 0.24), loud_db(&out, 0.26, 0.5))
    };
    let (before, near) = hit(8.0);
    let (_, brush) = hit(0.4);
    println!("до {before:.0}, у дерева {near:.0}, задел {brush:.0} дБ");
    assert!(before < -100.0 && near > -40.0 && brush < -100.0);
}
