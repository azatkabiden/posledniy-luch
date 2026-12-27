//! The sound of a real story level: the world, physics, autopilot and `quest` events. Writes
//! `shots/audio/level-N.wav`.
//!
//! `cargo run --release -p audio --example quest [1..5] [ski] [lazy]`; `lazy` makes the rider stop in the middle of a
//! chase.
#[path = "support/analysis.rs"]
mod analysis;

use analysis::*;
use audio::Cue;
use audio::offline::{Offline, RATE, layer};
use core3d::level::{Character, STORY};
use quest::{Order, Quest, RideFacts};
use std::path::Path;

const FPS: usize = 120;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |s: &str| args.iter().any(|a| a == s);
    let only: Option<usize> = args.iter().find_map(|a| a.parse().ok());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let who = if has("ski") { Character::Skier } else { Character::Snowboarder };
    for (k, id) in STORY.into_iter().enumerate().filter(|(k, _)| only.is_none_or(|o| o == k + 1)) {
        let l = world::load_level(&root.join("cache"), id);
        let w = &l.world;
        let (mut sim, mut pilot, mut q) = (sim::Sim::new(w), sim::Autopilot::new(w), Quest::new(&l, who));
        let mut outs = [layer::ALL, layer::MUSIC, !layer::MUSIC].map(|m| {
            let mut a = Offline::new(w, 5);
            a.set_level(w, &l.data);
            a.set_character(who);
            a.set_layers(m);
            (a, vec![])
        });
        outs[0].0.events = Some(vec![]);
        let dt = 1.0 / FPS as f32;
        let mut f = sim.update(w, &sim::Input::default(), dt);
        let (mut after, mut spent, mut n) = (0.0, 0.0, 0);
        let (mut air, mut flights) = (0.0f32, vec![]);
        println!("\n{} ({} with rails, {} events)", id.title(), l.data.rails.len(), l.data.events.len());
        while after < 18.0 && n < 300 * FPS {
            let t = n as f32 * dt;
            let input = if has("lazy") && (45.0..52.0).contains(&t) { sim::Input::default() } else { pilot.input(w, &f) };
            f = sim.update(w, &input, dt);
            f.time = t;
            let facts = RideFacts { air: sim.air_time(), down: sim.down(), progress: sim.progress(w), ..Default::default() };
            q.update(&l, &f, &facts, dt);
            let mut cue = None;
            while let Some(o) = q.take_order() {
                println!("  {t:6.1} {o:?}");
                cue = match o {
                    Order::CheckpointReached(_) => Some(Cue::Checkpoint),
                    Order::GoalDone(_) => Some(Cue::Goal),
                    Order::Finished(_) => Some(Cue::Finish),
                    Order::ReturnTo(c, _) => {
                        sim.teleport(w, c.progress, 6.0);
                        Some(Cue::Caught)
                    }
                    _ => cue,
                };
                if matches!(o, Order::Finished(_)) {
                    after = dt;
                }
            }
            if after > 0.0 {
                after += dt;
            }
            for (i, (a, out)) in outs.iter_mut().enumerate() {
                if let Some(c) = cue {
                    a.cue(c);
                }
                a.update(&f, q.actors(), w);
                let at = out.len();
                out.resize(at + RATE / FPS * 2, 0.0f32);
                let c = cpu();
                a.render(&mut out[at..]);
                spent += if i == 0 { cpu() - c } else { 0.0 };
            }
            // The length of the last flight is only known at touchdown.
            match sim.air_time() {
                a if a > 0.0 => air = a,
                _ if air > 1.0 => flights.push((t - air, std::mem::take(&mut air))),
                _ => air = 0.0,
            }
            n += 1;
        }
        let secs = n as f64 * dt as f64;
        println!("  {secs:.0} s, core {:.2}%, limiter down to {:.1} dB", 100.0 * spent / secs, 20.0 * outs[0].0.limiter_floor().log10());
        for ((_, x), name) in outs.iter().zip(["all", "music", "world"]) {
            println!("  {name}: LUFS {:.1}; per 5 s {}", lufs(x), profile(x, 5).iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" "));
        }
        println!("  {}", report(&outs[0].1));
        let mut seen = std::collections::BTreeMap::new();
        for (_, e) in outs[0].0.events.iter().flatten() {
            *seen.entry(e.split([' ', '(']).next().unwrap_or("").to_string()).or_insert(0) += 1;
        }
        println!("  events {seen:?}");
        let lights: Vec<f32> = outs[0].0.events.iter().flatten().filter(|(_, e)| e.contains("Light")).map(|(t, _)| *t).collect();
        println!("  chains of lights: {}", lights.chunk_by(|a, b| b - a < 3.5).map(|c| format!("{:.1}+{}", c[0], c.len())).collect::<Vec<_>>().join(" "));
        println!("  gaps between lights: {}", lights.windows(2).map(|w| w[1] - w[0]).filter(|d| *d < 3.5).map(|d| format!("{d:.2}")).collect::<Vec<_>>().join(" "));
        println!("  flights longer than a second: {}", flights.iter().map(|(t, d)| format!("{t:.1}+{d:.1}")).collect::<Vec<_>>().join(" "));
        let name = format!("level-{}{}", k + 1, if has("lazy") { "-caught" } else { "" });
        let dir = root.join("shots/audio");
        wav(&dir.join(format!("{name}.wav")), &outs[0].1);
        picture(&dir.join(format!("{name}.png")), &outs[0].1);
    }
}
