//! Offline sound render to `shots/audio`: a WAV, a spectrogram and figures for every scenario. The speakers
//! stay silent.
//!
//! `cargo run --release -p audio --example render [part of a name...]`
#[path = "support/analysis.rs"]
mod analysis;
#[path = "support/stage.rs"]
mod stage;

use analysis::*;
use audio::UiSound;
use audio::offline::{Offline, RATE, layer};
use core3d::scene::World;
use stage::*;
use std::path::PathBuf;
use std::time::Instant;

const FPS: usize = 120;

struct Take<'a> {
    world: &'a World,
    dir: PathBuf,
    only: Vec<String>,
}
impl Take<'_> {
    /// Runs a scenario: `f(frame, time)` feeds the engine, and the sound accumulates.
    fn roll(&self, name: &str, secs: f32, layers: u32, mut f: impl FnMut(&mut Offline, f32)) -> Option<Vec<f32>> {
        if !self.only.is_empty() && !self.only.iter().any(|o| name.contains(o.as_str())) {
            return None;
        }
        let mut a = Offline::new(self.world, 5);
        a.set_layers(layers);
        a.record_notes(20_000);
        let mut out = vec![0.0f32; (secs * RATE as f32) as usize * 2];
        let mut spent = 0.0;
        for (i, b) in out.chunks_mut(RATE / FPS * 2).enumerate() {
            f(&mut a, i as f32 / FPS as f32);
            let t = Instant::now();
            a.render(b);
            spent += t.elapsed().as_secs_f64();
        }
        let r = report(&out);
        println!("\n{name}: core {:.2}%  limiter down to {:.1} dB\n   {r}", 100.0 * spent / secs as f64, 20.0 * a.limiter_floor().log10());
        let p: Vec<String> = profile(&out, if secs > 100.0 { 10 } else { 4 }).iter().map(|v| format!("{v:.0}")).collect();
        println!("   over time {}  grain {:.1}", p.join(" "), grit(&out));
        if layers & layer::MUSIC != 0 {
            harmony(&a);
        }
        wav(&self.dir.join(format!("{name}.wav")), &out);
        picture(&self.dir.join(format!("{name}.png")), &out);
        Some(out)
    }
}

/// What was played: how many notes, how many out of scale, and how many long minor ninths.
fn harmony(a: &Offline) {
    let n: Vec<_> = a.notes().iter().filter(|n| n.inst.pitched()).collect();
    let out = n.iter().filter(|p| p.chord.scale >> (p.midi % 12) & 1 == 0).count();
    let (mut pairs, mut rough) = (0, 0);
    for (i, p) in n.iter().enumerate() {
        for q in n[i + 1..].iter().take_while(|q| q.time < p.time + p.dur as f64) {
            let lap = (p.time + p.dur as f64).min(q.time + q.dur as f64) - q.time;
            if lap > 0.4 {
                pairs += 1;
                rough += (p.midi.abs_diff(q.midi) % 12 == 1) as usize;
            }
        }
    }
    let mut count = std::collections::BTreeMap::new();
    for p in a.notes() {
        *count.entry(format!("{:?}", p.inst)).or_insert(0) += 1;
    }
    println!("   notes {}, out of scale {out}, semitone overlaps longer than 0.4 s: {rough} of {pairs} pairs; {count:?}", n.len());
}

fn main() {
    let world = world();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../shots/audio");
    std::fs::create_dir_all(&dir).expect("no folder for the sound");
    let clock = Instant::now();
    let mut a = Offline::new(&world, 1);
    println!("creating the engine and tracker {:.1} ms", clock.elapsed().as_secs_f64() * 1e3);
    let clock = Instant::now();
    for i in 0..20_000 {
        let s = i as f32 / FPS as f32;
        a.update(&frame(&descent(s % 60.0), s, 1.0 / FPS as f32, 0.0, (i % 3500) as f32, 0.5), &nobody(), &world);
    }
    println!("update from the game {:.2} µs per frame (including scene setup)", clock.elapsed().as_secs_f64() * 1e6 / 20_000.0);
    let t = Take { world: &world, dir, only: std::env::args().skip(1).collect() };
    let dt = 1.0 / FPS as f32;
    let still = Moment { speed: 0.0, ..Default::default() };

    // The whole run, then layer by layer.
    let mut z;
    for (name, layers) in [("01-descent", layer::ALL), ("02-descent-fx", !layer::MUSIC), ("03-snow", layer::SNOW), ("04-wind", layer::WIND), ("05-hits", layer::HITS | layer::ROOM)] {
        z = 700.0;
        t.roll(name, 60.0, layers, |a, s| {
            let m = descent(s);
            z += m.speed * dt * if s < 12.0 { 1.0 } else { 2.0 };
            a.update(&frame(&m, s, dt, 3.0 * (s * 1.05).cos(), z, tod(z)), &nobody(), &world);
        });
    }
    // Snow one technique at a time: shows that every state sounds different.
    t.roll("06-snow-states", 32.0, layer::SNOW, |a, s| {
        let hard = Moment { groomed: 0.95, powder: 0.05, depth: 0.015, ..Default::default() };
        let m = match (s / 4.0) as usize {
            0 => Moment { speed: 4.0, ..Default::default() },
            1 => Moment { speed: 12.0, ..Default::default() },
            2 => Moment { speed: 14.0, edge: 0.75, load: 1.8, depth: 0.2, ..Default::default() },
            3 => Moment { speed: 12.0, edge: 0.5, skid: 5.0, load: 1.6, ..Default::default() },
            4 => Moment { speed: 12.0, ..hard },
            5 => Moment { speed: 17.0, edge: 0.8, load: 1.8, ..hard },
            6 => Moment { speed: 11.0, edge: 0.4, skid: 5.0, load: 1.5, ..hard },
            _ => still,
        };
        a.update(&frame(&m, s, dt, 0.0, 500.0, 0.1), &nobody(), &world);
    });
    // The music of each zone: music only, calm riding.
    for (name, z0) in [("10-music-ridge", 300.0), ("11-music-forest", 1700.0), ("12-music-dusk", 2250.0), ("13-music-village", 3000.0)] {
        t.roll(name, 60.0, layer::MUSIC, |a, s| a.update(&frame(&Moment::default(), s, dt, 0.0, z0, tod(z0)), &nobody(), &world));
    }
    // The whole journey of the music with all its transitions.
    t.roll("14-music-journey", 240.0, layer::MUSIC, |a, s| {
        let z = s * 15.0;
        a.update(&frame(&Moment::default(), s, dt, 0.0, z, tod(z)), &nobody(), &world);
    });
    // The village in the evening: rolling up to the fire and stopping.
    let village = |a: &mut Offline, s: f32| {
        let z = 3300.0 + 256.0 * (1.0 - (-s / 14.0).exp());
        let m = Moment { speed: 256.0 / 14.0 * (-s / 14.0).exp(), groomed: 0.95, powder: 0.05, depth: 0.01, ..Default::default() };
        a.update(&frame(&m, s, dt, 0.0, z, tod(z)), &nobody(), &world);
    };
    t.roll("20-village", 60.0, layer::ALL, village);
    t.roll("21-village-world", 60.0, layer::VILLAGE | layer::ROOM, village);
    for (i, n) in ["fire", "hearth", "bell", "lamp", "lamp2", "lift", "lift2", "hum", "brook"].into_iter().enumerate() {
        t.roll(&format!("3{i}-src-{n}"), 40.0, layer::VILLAGE | layer::ROOM, |a, s| {
            a.set_sources(1 << i);
            let (x, z, tod) = match i {
                1 => (14.0, 3292.0, 1.0),
                3 | 4 => (-4.0, 3294.0, 1.0),
                5 | 6 => (32.0, 3294.0, 1.0),
                8 => (0.0, 1893.0, 0.5),
                _ => (0.0, 3552.0, 1.0),
            };
            a.update(&frame(&still, s, dt, x, z, tod), &nobody(), &world);
        });
    }
    // The instruments one by one.
    use audio::offline::{Inst, instrument};
    for (n, inst, notes, vel) in [("piano", Inst::Piano, [41, 57, 74], 0.5), ("kalimba", Inst::Kalimba, [69, 76, 84], 0.6), ("box", Inst::Box, [76, 84, 91], 0.6), ("bass", Inst::Bass, [36, 41, 48], 0.6),
        ("pluck", Inst::Pluck, [53, 60, 64], 0.5), ("keys", Inst::Keys, [53, 60, 67], 0.5), ("kick", Inst::Kick, [0, 0, 0], 0.8), ("snare", Inst::Snare, [0, 0, 0], 0.8), ("hat", Inst::Hat, [0, 0, 0], 0.5), ("block", Inst::Block, [0, 1, 2], 0.6)] {
        let name = format!("50-{n}");
        if t.only.is_empty() || t.only.iter().any(|o| name.contains(o.as_str())) {
            let len = 2.0;
            let x: Vec<f32> = notes.into_iter().flat_map(|m| instrument(inst, m, vel, len, 3.0)).collect();
            let r = report(&x);
            println!("\n{name}\n   {r}");
            picture(&t.dir.join(format!("{name}.png")), &x);
        }
    }
    // The menu and pause over the ride.
    t.roll("40-pause-ui", 20.0, layer::ALL, |a, s| {
        let hit = |x: f32| (s - x).abs() < dt * 0.5;
        a.set_paused((6.0..14.0).contains(&s));
        for (at, u) in [(6.0, UiSound::Open), (7.5, UiSound::Move), (8.0, UiSound::Move), (9.0, UiSound::Select), (10.0, UiSound::Tick), (10.2, UiSound::Tick), (11.5, UiSound::Back), (13.8, UiSound::Close)] {
            if hit(at) {
                a.ui(u);
            }
        }
        a.update(&frame(&descent(s + 5.0), s, dt, 0.0, 600.0 + 12.0 * s, 0.2), &nobody(), &world);
    });
}
