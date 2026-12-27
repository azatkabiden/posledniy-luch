//! The story levels offline: chases, pines, the avalanche, rails, skis and the music of each level with
//! synthetic actors.
//!
//! `cargo run --release -p audio --example story [part of a name...]`; the word `layers` adds the music and the world
//! as separate files.
#[path = "support/analysis.rs"]
mod analysis;
#[path = "support/stage.rs"]
mod stage;

use analysis::*;
use audio::offline::{Offline, RATE, layer};
use audio::{Cue, Grind};
use core3d::actors::*;
use core3d::glam::Vec3;
use core3d::level::*;
use core3d::scene::World;
use stage::*;
use std::path::PathBuf;

const FPS: usize = 120;
const DT: f32 = 1.0 / FPS as f32;

struct Take {
    world: World,
    dir: PathBuf,
    only: Vec<String>,
    split: bool,
}
/// What happens in a frame.
struct Shot {
    m: Moment,
    z: f32,
    tod: f32,
    actors: Actors,
    grind: Option<Grind>,
    cue: Option<Cue>,
}
impl Take {
    fn roll(&self, name: &str, secs: f32, id: &LevelData, who: Character, layers: u32, f: impl Fn(f32) -> Shot) -> Option<Vec<f32>> {
        if !self.only.is_empty() && !self.only.iter().any(|o| name.contains(o.as_str())) {
            return None;
        }
        let mut full = None;
        for (suffix, l) in [("", layers), ("-music", layer::MUSIC), ("-fx", !layer::MUSIC)] {
            if !suffix.is_empty() && !(self.split && layers == layer::ALL) {
                break;
            }
            let mut a = Offline::new(&self.world, 5);
            a.set_level(&self.world, id);
            a.set_character(who);
            a.set_layers(l);
            a.record_notes(30_000);
            a.events = Some(vec![]);
            let mut out = vec![0.0f32; (secs * RATE as f32) as usize * 2];
            let (mut spent, mut worst) = (0.0, 0.0f64);
            let mut window = 0.0;
            for (i, b) in out.chunks_mut(RATE / FPS * 2).enumerate() {
                let t = i as f32 * DT;
                let s = f(t);
                a.set_grind(s.grind);
                if let Some(c) = s.cue {
                    a.cue(c);
                }
                a.update(&frame(&s.m, t, DT, 3.0 * (t * 1.05).cos(), s.z, s.tod), &s.actors, &self.world);
                let c = cpu();
                a.render(b);
                let c = cpu() - c;
                (spent, window) = (spent + c, window + c);
                if i % FPS == FPS - 1 {
                    (worst, window) = (worst.max(window), 0.0);
                }
            }
            println!("\n{name}{suffix}: core {:.2}% (worst second {:.2}%)  limiter down to {:.1} dB\n   {}", 100.0 * spent / secs as f64, 100.0 * worst, 20.0 * a.limiter_floor().log10(), report(&out));
            println!("   per 2 s: {}", profile(&out, 2).iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" "));
            if l & layer::MUSIC != 0 {
                harmony(&a);
            }
            if suffix.is_empty() {
                let mut seen = std::collections::BTreeMap::new();
                for (_, e) in a.events.iter().flatten() {
                    *seen.entry(e.split([' ', '(']).next().unwrap_or("").to_string()).or_insert(0) += 1;
                }
                println!("   events {seen:?}");
            }
            wav(&self.dir.join(format!("{name}{suffix}.wav")), &out);
            picture(&self.dir.join(format!("{name}{suffix}.png")), &out);
            full = full.or(Some(out));
        }
        full
    }
}
fn harmony(a: &Offline) {
    let n: Vec<_> = a.notes().iter().filter(|n| n.inst.pitched()).collect();
    let bad = n.iter().filter(|p| p.chord.scale >> (p.midi % 12) & 1 == 0).count();
    let mut count = std::collections::BTreeMap::new();
    for p in a.notes() {
        *count.entry(format!("{:?}", p.inst)).or_insert(0) += 1;
    }
    println!("   notes {}, out of scale {bad}; {count:?}", n.len());
}
fn at(t: f32, x: f32) -> bool {
    t - DT * 0.5 < x && x <= t + DT * 0.5
}
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}
/// Riding in arcs at the usual speed.
fn cruise(t: f32, speed: f32) -> Moment {
    let turn = (t * 1.05).sin();
    Moment { speed: speed * (t / 4.0).min(1.0), edge: 0.6 * turn, skid: 0.8 * turn, load: 1.0 + 0.5 * turn * turn, depth: 0.07, ..Default::default() }
}
/// A jump at `t0` lasting `len`.
fn jump(m: &mut Moment, t: f32, t0: f32, len: f32) {
    if (t0..t0 + len).contains(&t) {
        let k = (t - t0) / len;
        (m.air, m.edge, m.skid, m.load, m.lift) = ((len * len * 9.8 / 2.0 * k * (1.0 - k)).max(0.01), 0.1, 0.0, 0.0, 4.9 * len * (1.0 - 2.0 * k));
    } else if (t0 + len..t0 + len + DT).contains(&t) {
        m.impact = 3.0 + 2.5 * len;
    }
}

fn main() {
    let world = world();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../shots/audio");
    std::fs::create_dir_all(&dir).expect("no folder for the sound");
    let mut only: Vec<String> = std::env::args().skip(1).collect();
    let split = only.iter().any(|a| a == "layers");
    only.retain(|a| a != "layers");
    let t = Take { world, dir, only, split };
    let shot = |m: Moment, z: f32, tod: f32| Shot { m, z, tod, actors: nobody(), grind: None, cue: None };
    let board = Character::Snowboarder;

    // --- Levels ---
    t.roll("s1-summit", 60.0, &level(LevelId::Summit, &[(StageProp::Beacon, 4.0, 700.0)]), board, layer::ALL, |s| {
        let mut m = cruise(s, 6.0 + 11.0 * ramp(4.0, 30.0, s));
        jump(&mut m, s, 22.0, 1.4);
        jump(&mut m, s, 36.0, 2.2);
        Shot { cue: if at(s, 30.0) { Some(Cue::Checkpoint) } else if at(s, 42.0) { Some(Cue::Goal) } else if at(s, 52.0) { Some(Cue::Finish) } else { None }, ..shot(m, 200.0 + 14.0 * s, 0.003 * s) }
    });
    t.roll("s2-bear", 80.0, &level(LevelId::BearForest, &[]), board, layer::ALL, |s| {
        let z = 1150.0 + 16.0 * s;
        let mut m = cruise(s, 16.0 + 4.0 * ramp(14.0, 20.0, s));
        jump(&mut m, s, 36.0, 1.5);
        let mut a = nobody();
        if (14.0..58.0).contains(&s) {
            // Bursts out, drops back a little, breathes down your neck, falls behind.
            let threat = if s < 52.0 { 0.30 + 0.65 * ramp(20.0, 30.0, s) * (1.0 - 0.5 * ramp(33.0, 38.0, s)) + 0.30 * ramp(42.0, 48.0, s) } else { 0.75 * (1.0 - ramp(52.0, 54.0, s)) };
            let gap = 26.0 - 21.0 * threat + 60.0 * ramp(52.0, 58.0, s);
            a.bear = Some(bear(s, DT, 0.0, z, gap, threat, 16.0, [14.3, 29.0, 44.0].iter().any(|r| at(s, *r))));
        }
        for (i, (when, side)) in [(24.0f32, 1.0), (34.0, -1.0), (46.0, 1.0)].into_iter().enumerate() {
            let zt = 1150.0 + 16.0 * (when + 3.6);
            a.trees.push(pine(i as u16, on(side * 10.0, zt), Vec3::new(-side, 0.0, 0.05).normalize(), 13.0, when, s, DT));
        }
        Shot { actors: a, cue: if at(s, 66.0) { Some(Cue::Checkpoint) } else if at(s, 72.0) { Some(Cue::Finish) } else { None }, ..shot(m, z, 0.21 + 0.0025 * s) }
    });
    let slide = |s: f32, z: f32, end: f32| {
        let mut a = nobody();
        if (12.0..end + 9.0).contains(&s) {
            let u = s - 12.0;
            let gone = ramp(end, end + 7.0, s);
            let threat = (0.15 + 0.85 * ramp(4.0, 26.0, u)) * (1.0 - ramp(end, end + 1.2, s)) * ramp(0.0, 3.0, u);
            a.avalanche = Some(avalanche(z, 60.0 - 48.0 * ramp(3.0, 26.0, u) + 50.0 * gone, 15.0 * (0.05 + 0.95 * ramp(0.0, 5.0, u)) * (1.0 - gone), (2.0 + 6.0 * u).min(20.0) * (1.0 - gone), threat));
        }
        a
    };
    t.roll("s3-avalanche", 70.0, &level(LevelId::Avalanche, &[]), board, layer::ALL, |s| {
        let z = 200.0 + 15.0 * s;
        let mut m = cruise(s, 17.0);
        jump(&mut m, s, 33.0, 1.6);
        Shot { actors: slide(s, z, 46.0), cue: if at(s, 64.0) { Some(Cue::Finish) } else { None }, ..shot(m, z, 0.45 + 0.002 * s) }
    });
    t.roll("s3-caught", 45.0, &level(LevelId::Avalanche, &[]), board, layer::ALL, |s| {
        let z = 200.0 + 15.0 * s;
        let mut m = cruise(s, 17.0);
        let mut a = slide(s, z, 90.0);
        if (32.0..34.0).contains(&s) {
            (m.speed, m.tumbling) = (0.5, true);
        }
        if s > 34.0 {
            // The return: the avalanche is behind again, but with a head start.
            a.avalanche = Some(avalanche(z, 45.0 - 1.5 * (s - 34.0), 12.0, 16.0, 0.3 + 0.05 * (s - 34.0)));
        }
        Shot { actors: a, cue: if at(s, 32.0) { Some(Cue::Caught) } else { None }, ..shot(m, z, 0.5) }
    });
    let rails: [(f32, f32, RailKind, f32, f32); 6] = [(12.0, 14.2, RailKind::Steel, 18.0, 0.0), (17.0, 18.4, RailKind::Box, 12.0, 0.9), (22.0, 23.6, RailKind::Log, 13.0, 0.2), (27.0, 28.0, RailKind::Steel, 8.0, 1.0), (32.0, 34.0, RailKind::Edge, 16.0, 0.0), (37.0, 40.0, RailKind::Steel, 27.0, 0.6)];
    let sliding = |s: f32| rails.iter().find(|r| (r.0..r.1).contains(&s)).map(|r| Grind { kind: r.2, speed: 9.0, length: r.3, at: (s - r.0) / (r.1 - r.0), side: r.4 });
    let mill = level(LevelId::Sawmill, &[(StageProp::SawmillHall, 40.0, 700.0), (StageProp::RopeBridge, 0.0, 950.0), (StageProp::Beacon, 4.0, 500.0)]);
    t.roll("s4-sawmill", 75.0, &mill, board, layer::ALL, |s| {
        let z = 300.0 + 13.0 * s;
        let mut m = cruise(s, 14.0);
        let grind = sliding(s);
        if grind.is_some() {
            (m.edge, m.skid, m.air) = (0.0, 0.0, 0.8);
        }
        jump(&mut m, s, 44.0, 1.3);
        let mut a = nobody();
        if (50.0..60.0).contains(&s) {
            for k in 0..9 {
                let u = s - 50.0;
                let v = (4.0 * u).min(11.0) * (1.0 - ramp(58.0, 60.0, s));
                // Every bounce breaks the speed.
                let kick = if (u * 0.6 + k as f32 * 0.31).fract() < 0.5 { 1.6 } else { -1.6 };
                a.moving.push(moving(StageProp::RollingLog, on(-18.0 + 3.0 * u + k as f32 * 1.2, z + 14.0 - 2.0 * u + k as f32), Vec3::new(3.0, kick, v)));
            }
        }
        Shot { actors: a, grind, cue: if at(s, 30.0) { Some(Cue::Checkpoint) } else if at(s, 66.0) { Some(Cue::Finish) } else { None }, ..shot(m, z, 0.63 + 0.002 * s) }
    });
    t.roll("s5-village", 90.0, &level(LevelId::Village, &[]), board, layer::ALL, |s| {
        let z = 2600.0 + 940.0 * ramp(0.0, 62.0, s);
        let mut m = Moment { groomed: 0.95, powder: 0.05, depth: 0.015, ..cruise(s, 15.0 * (1.0 - ramp(56.0, 62.0, s))) };
        jump(&mut m, s, 30.0, 1.2);
        let mut a = nobody();
        if (14.0..26.0).contains(&s) {
            a.moving.push(moving(StageProp::Sleigh, on(-30.0 + 5.0 * (s - 14.0), z + 16.0 - 2.0 * (s - 14.0)), Vec3::new(5.0, 0.0, 0.0)));
        }
        if (34.0..50.0).contains(&s) {
            a.moving.push(moving(StageProp::Groomer, on(26.0 - 3.0 * (s - 34.0), z + 22.0 - 2.0 * (s - 34.0)), Vec3::new(-3.0, 0.0, 0.0)));
        }
        if s > 62.0 {
            a.fireworks = Some((on(-20.0, 3680.0), s - 62.0)).filter(|f| f.1 < 16.0);
        }
        if [40.0, 41.0, 42.1].iter().any(|x| at(s, *x)) {
            a.light_picked = Some(on(0.0, z));
        }
        Shot { actors: a, cue: if at(s, 62.0) { Some(Cue::Finish) } else { None }, ..shot(m, z, 0.80 + 0.2 * ramp(0.0, 62.0, s)) }
    });

    // --- Sounds one by one ---
    let wild = layer::WILD | layer::ROOM;
    let one = |id: LevelId| level(id, &[]);
    let still = Moment { speed: 0.0, ..Default::default() };
    for (name, gap) in [("w1-roar-near", 6.0), ("w2-roar-far", 45.0)] {
        t.roll(name, 8.0, &one(LevelId::BearForest), board, wild, |s| {
            let mut a = nobody();
            a.bear = Some(bear(s, DT, 0.0, 1300.0, gap, 0.02, 0.0, at(s, 0.5) || at(s, 4.0)));
            Shot { actors: a, ..shot(still, 1300.0, 0.3) }
        });
    }
    t.roll("w3-gallop", 10.0, &one(LevelId::BearForest), board, wild, |s| {
        let mut a = nobody();
        a.bear = Some(bear(s, DT, 0.0, 1300.0, 26.0 - 2.2 * s, 0.1 * s, 16.0, false));
        Shot { actors: a, ..shot(still, 1300.0, 0.3) }
    });
    for (name, d) in [("w4-pine-near", 14.0), ("w5-pine-far", 110.0)] {
        t.roll(name, 9.0, &one(LevelId::BearForest), board, wild, |s| {
            let mut a = nobody();
            a.trees.push(pine(0, on(8.0, 1300.0 + d), Vec3::NEG_X, 13.0, 0.5, s, DT));
            Shot { actors: a, ..shot(still, 1300.0, 0.3) }
        });
    }
    t.roll("w6-avalanche", 60.0, &one(LevelId::Avalanche), board, wild, |s| Shot { actors: slide(s + 10.0, 300.0, 40.0), ..shot(still, 300.0, 0.5) });
    t.roll("w7-logs", 9.0, &one(LevelId::Sawmill), board, wild, |s| {
        let mut a = nobody();
        for k in 0..9 {
            let kick = if (s * 0.6 + k as f32 * 0.31).fract() < 0.5 { 1.6 } else { -1.6 };
            a.moving.push(moving(StageProp::RollingLog, on(-16.0 + 3.5 * s, 312.0 + k as f32), Vec3::new(3.5, kick, (4.0 * s).min(9.0))));
        }
        Shot { actors: a, ..shot(still, 300.0, 0.7) }
    });
    t.roll("w8-groomer-sleigh", 24.0, &one(LevelId::Village), board, wild, |s| {
        let mut a = nobody();
        let u = s % 12.0;
        if s < 12.0 {
            a.moving.push(moving(StageProp::Groomer, on(18.0 - 3.0 * u, 312.0), Vec3::new(-3.0, 0.0, 0.0)));
        } else {
            a.moving.push(moving(StageProp::Sleigh, on(-26.0 + 5.0 * u, 310.0), Vec3::new(5.0, 0.0, 0.0)));
        }
        Shot { actors: a, ..shot(still, 300.0, 0.9) }
    });
    t.roll("w9-sawmill", 30.0, &mill, board, wild, |s| shot(still, 640.0 + 0.0 * s, 0.7));
    t.roll("x1-fireworks", 20.0, &one(LevelId::Village), board, wild, |s| Shot { actors: Actors { fireworks: Some((on(-20.0, 420.0), s)), ..nobody() }, ..shot(still, 300.0, 1.0) });
    t.roll("x2-couloir", 16.0, &one(LevelId::Avalanche), board, wild, |s| shot(cruise(s + 5.0, 17.0), 300.0, 0.5));
    t.roll("r1-rails", 44.0, &one(LevelId::Sawmill), board, layer::RAIL | layer::ROOM, |s| Shot { grind: sliding(s), ..shot(cruise(s, 14.0), 300.0, 0.7) });
    for (name, who) in [("k1-board", board), ("k2-skis", Character::Skier)] {
        t.roll(name, 20.0, &one(LevelId::Summit), who, layer::SNOW | layer::HITS, |s| {
            let g = ramp(9.5, 10.5, s);
            shot(Moment { groomed: 0.9 * g, powder: 0.65 - 0.6 * g, depth: 0.07 - 0.05 * g, ..cruise(s + 4.0, 15.0) }, 300.0, 0.1)
        });
    }
    t.roll("c1-cues", 14.0, &one(LevelId::Summit), board, layer::HITS | layer::ROOM, |s| {
        let q = [(1.0, Cue::Light), (1.8, Cue::Light), (2.5, Cue::Light), (3.1, Cue::Light), (5.0, Cue::Checkpoint), (8.0, Cue::Goal), (11.0, Cue::Caught)];
        Shot { cue: q.iter().find(|q| at(s, q.0)).map(|q| q.1), ..shot(still, 300.0, 0.1) }
    });
}
