//! Short samples for listening: the roar, rails, music without noise, a whole chase. Writes
//! `shots/audio/v?-*.wav`.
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

struct Shot {
    m: Moment,
    z: f32,
    actors: Actors,
    grind: Option<Grind>,
    cue: Option<Cue>,
}
fn roll(world: &World, name: &str, secs: f32, id: LevelId, layers: u32, gain: f32, f: impl Fn(f32) -> Shot) {
    let only: Vec<String> = std::env::args().skip(1).collect();
    if !only.is_empty() && !only.iter().any(|o| name.contains(o.as_str())) {
        return;
    }
    let mut a = Offline::new(world, 5);
    a.set_level(world, &level(id, &[]));
    a.set_layers(layers);
    a.record_notes(20_000);
    a.events = Some(vec![]);
    let mut out = vec![0.0f32; (secs * RATE as f32) as usize * 2];
    let mut spent = 0.0;
    for (i, b) in out.chunks_mut(RATE / FPS * 2).enumerate() {
        let t = i as f32 * DT;
        let s = f(t);
        a.set_grind(s.grind);
        if let Some(c) = s.cue {
            a.cue(c);
        }
        a.update(&frame(&s.m, t, DT, 0.0, s.z, id.tod().0 + 0.05), &s.actors, world);
        let t0 = cpu();
        a.render(b);
        spent += cpu() - t0;
    }
    // The sample is heard on its own, so quiet ones are raised; in the game the level stays as it
    // was.
    let was = lufs(&out);
    let end = out.len();
    for (i, v) in out.iter_mut().enumerate() {
        *v = (*v * gain * ((end - i) as f32 / 48_000.0).min(1.0)).clamp(-0.95, 0.95);
    }
    println!("\n{name}: core {:.2}%  in the game {was:.1} LUFS, limiter down to {:.1} dB\n   {}", 100.0 * spent / secs as f64, 20.0 * a.limiter_floor().log10(), report(&out));
    println!("   per 5 s: {}", profile(&out, 5).iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" "));
    let n: Vec<_> = a.notes().iter().filter(|n| n.inst.pitched()).collect();
    println!("   notes {}, out of scale {}", n.len(), n.iter().filter(|p| p.chord.scale >> (p.midi % 12) & 1 == 0).count());
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../shots/audio");
    wav(&dir.join(format!("{name}.wav")), &out);
    picture(&dir.join(format!("{name}.png")), &out);
}
fn at(t: f32, x: f32) -> bool {
    t - DT * 0.5 < x && x <= t + DT * 0.5
}
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}
fn cruise(t: f32, speed: f32) -> Moment {
    let turn = (t * 1.05).sin();
    Moment { speed, edge: 0.6 * turn, skid: 0.8 * turn, load: 1.0 + 0.5 * turn * turn, depth: 0.07, ..Default::default() }
}
fn jump(m: &mut Moment, t: f32, t0: f32, len: f32) {
    if (t0..t0 + len).contains(&t) {
        let k = (t - t0) / len;
        (m.air, m.edge, m.skid, m.load, m.lift) = ((len * len * 4.9 * k * (1.0 - k)).max(0.01), 0.1, 0.0, 0.0, 4.9 * len * (1.0 - 2.0 * k));
    } else if (t0 + len..t0 + len + DT).contains(&t) {
        m.impact = 3.0 + 2.5 * len;
    }
}
fn hunt(s: f32, z: f32, from: f32, to: f32, roars: &[f32]) -> Option<Bear> {
    (from..to).contains(&s).then(|| {
        let u = (s - from) / (to - from);
        let threat = 0.30 + 0.62 * ramp(0.10, 0.40, u) * (1.0 - 0.45 * ramp(0.45, 0.60, u)) + 0.28 * ramp(0.70, 0.88, u);
        let threat = threat.min(1.0) * (1.0 - ramp(0.94, 1.0, u));
        bear(s, DT, 0.0, z, 26.0 - 20.0 * threat, threat, 16.0, roars.iter().any(|r| at(s, *r)))
    })
}

fn main() {
    let w = world();
    let still = Moment { speed: 0.0, ..Default::default() };
    let shot = |m: Moment, z: f32| Shot { m, z, actors: nobody(), grind: None, cue: None };
    let wild = layer::WILD | layer::ROOM;
    roll(&w, "v3-roar", 16.0, LevelId::BearForest, wild, 1.35, |s| {
        let mut a = nobody();
        a.bear = Some(Bear { steps: 0, ..bear(s, DT, 0.0, 1300.0, 8.0, 0.0, 0.0, [0.4, 4.2, 8.0, 11.8].iter().any(|r| at(s, *r))) });
        Shot { actors: a, ..shot(still, 1300.0) }
    });
    roll(&w, "v3-roar-far", 9.0, LevelId::BearForest, wild, 3.0, |s| {
        let mut a = nobody();
        a.bear = Some(Bear { steps: 0, ..bear(s, DT, 0.0, 1300.0, 55.0, 0.0, 0.0, [0.4, 4.6].iter().any(|r| at(s, *r))) });
        Shot { actors: a, ..shot(still, 1300.0) }
    });
    roll(&w, "v3-gallop", 10.0, LevelId::BearForest, wild, 1.6, |s| {
        let mut a = nobody();
        a.bear = Some(bear(s, DT, 0.0, 1300.0, 26.0 - 2.0 * s, 0.09 * s, 16.0, false));
        Shot { actors: a, ..shot(still, 1300.0) }
    });
    let rails = [(0.6f32, 5.4f32, RailKind::Steel, 22.0f32), (7.0, 11.4, RailKind::Box, 14.0), (13.0, 17.6, RailKind::Log, 16.0)];
    roll(&w, "v2-rails", 19.0, LevelId::Summit, layer::RAIL | layer::HITS | layer::ROOM, 5.0, |s| {
        let g = rails.iter().find(|r| (r.0..r.1).contains(&s)).map(|r| Grind { kind: r.2, speed: 9.5, length: r.3, at: (s - r.0) / (r.1 - r.0), side: if r.2 == RailKind::Steel { ramp(2.5, 3.0, s) } else { 0.3 } });
        Shot { grind: g, ..shot(Moment { speed: 9.5, air: if g.is_some() { 0.8 } else { 0.0 }, ..Default::default() }, 300.0) }
    });
    roll(&w, "v2-lofi-calm", 74.0, LevelId::Summit, layer::MUSIC, 1.0, |s| shot(cruise(s, 13.0 * ramp(0.0, 6.0, s)), 200.0 + 10.0 * s));
    roll(&w, "v2-lofi-chase", 66.0, LevelId::BearForest, layer::MUSIC, 1.0, |s| {
        let mut a = nobody();
        a.bear = hunt(s, 1200.0, 6.0, 60.0, &[]);
        let mut m = cruise(s, 17.0);
        jump(&mut m, s, 37.0, 1.8);
        Shot { actors: a, ..shot(m, 1200.0) }
    });
    // Lights at uneven intervals, as on a forest trail: two chains and a single one.
    let lights = [2.0f32, 3.05, 3.8, 4.9, 5.6, 6.5, 7.6, 12.0, 12.7, 13.4, 14.5, 15.1];
    roll(&w, "v4-lights", 19.0, LevelId::BearForest, layer::ALL, 1.0, |s| {
        let mut a = nobody();
        a.light_picked = lights.iter().any(|t| at(s, *t)).then_some(Vec3::ZERO);
        Shot { actors: a, ..shot(cruise(s, 14.0), 1200.0 + 14.0 * s) }
    });
    roll(&w, "v2-ride", 45.0, LevelId::BearForest, layer::ALL, 1.0, |s| {
        let z = 1150.0 + 16.0 * s;
        let mut m = cruise(s, 17.0);
        jump(&mut m, s, 27.0, 1.5);
        let mut a = nobody();
        a.bear = hunt(s, z, 4.0, 41.0, &[4.3, 17.0, 33.0]);
        for (i, (when, side)) in [(12.0f32, 1.0f32), (23.0, -1.0)].into_iter().enumerate() {
            a.trees.push(pine(i as u16, on(side * 10.0, 1150.0 + 16.0 * (when + 3.6)), Vec3::new(-side, 0.0, 0.05).normalize(), 13.0, when, s, DT));
        }
        Shot { actors: a, ..shot(m, z) }
    });
}
