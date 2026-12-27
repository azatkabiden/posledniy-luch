//! The sound of a real run: the world from the cache, physics and the autopilot, rendered to
//! `shots/audio`.
//!
//! `run [figures] [all] [wild]`: with no words it writes the full mix, `figures` only measures, `all` also
//! writes the layers, `wild` takes a ride with collisions and falls instead of a clean run.
#[path = "support/analysis.rs"]
mod analysis;

use analysis::*;
use audio::offline::{Offline, RATE, layer};
use core3d::frame::FrameState;
use core3d::rig::Bone;
use core3d::scene::World;
use sim::{Autopilot, Input, Sim};
use std::path::Path;

const FPS: usize = 120;

fn ride(w: &World, rest: f32) -> Vec<FrameState> {
    let (mut s, mut p) = (Sim::new(w), Autopilot::new(w));
    let dt = 1.0 / FPS as f32;
    let mut f = s.update(w, &Input::default(), dt);
    let mut out = vec![f];
    let mut after = 0.0;
    while after < rest && out.len() < 500 * FPS {
        let i = p.input(w, &f);
        f = s.update(w, &i, dt);
        out.push(f);
        if s.finished() {
            after += dt;
        }
    }
    out
}

/// A daredevil: in the forest and on the street, now and then stops steering around obstacles.
fn reckless(w: &World) -> Vec<FrameState> {
    let (mut s, mut p) = (Sim::new(w), Autopilot::new(w));
    let dt = 1.0 / FPS as f32;
    let mut out = vec![];
    for at in [0.40f32, 0.52, 0.80] {
        s.teleport(w, at, 14.0);
        let mut f = s.update(w, &Input::default(), dt);
        out.push(f);
        for k in 0..25 * FPS {
            let t = k as f32 * dt;
            let i = if (4.0..9.0).contains(&t) { Input { steer: 0.35, pitch: 0.6, ..Default::default() } } else { p.input(w, &f) };
            f = s.update(w, &i, dt);
            out.push(f);
        }
    }
    out
}

fn zone(tod: f32) -> usize {
    [0.22, 0.47, 0.64].iter().filter(|e| tod >= **e).count()
}
const ZONES: [&str; 4] = ["ridge", "forest", "dusk", "village"];

fn spread(name: &str, v: impl Iterator<Item = f32>) {
    let mut v: Vec<f32> = v.collect();
    v.sort_by(f32::total_cmp);
    if v.is_empty() {
        return;
    }
    let q = |p: f32| v[((v.len() - 1) as f32 * p) as usize];
    println!("  {name:<9} 5%:{:6.2} 25%:{:6.2} 50%:{:6.2} 75%:{:6.2} 95%:{:6.2} 99.5%:{:6.2} max:{:6.2}", q(0.05), q(0.25), q(0.5), q(0.75), q(0.95), q(0.995), q(1.0));
}

fn numbers(w: &World, run: &[FrameState]) {
    for (z, name) in ZONES.iter().enumerate() {
        let of = || run.iter().filter(move |f| zone(f.tod) == z);
        println!("{name}: {:.0} s", of().count() as f32 / FPS as f32);
        let snow = || of().filter(|f| f.contact.grounded);
        spread("speed", of().map(|f| f.contact.speed));
        spread("|edge|", snow().map(|f| f.contact.edge.abs()));
        spread("|skid|", snow().map(|f| f.contact.skid.abs()));
        spread("depth", snow().map(|f| f.contact.depth));
        spread("load", snow().map(|f| f.contact.load));
        spread("corduroy", snow().map(|f| f.contact.groomed));
        spread("looseness", snow().map(|f| f.contact.powder));
        let at = |f: &FrameState| f.pose.pos(Bone::Board);
        let near: Vec<(f32, f32)> = of().step_by(12).map(|f| {
            let p = at(f);
            let (mut n, mut d) = (0, 99.0f32);
            for t in &w.trees {
                let e = (t.pos - p).length();
                n += (e < 25.0) as u32;
                d = d.min(e);
            }
            (n as f32 / 1963.0 * 1000.0, d)
        }).collect();
        spread("trees/1000m²", near.iter().map(|v| v.0));
        spread("to a tree", near.iter().map(|v| v.1));
        // The bottom of the lantern relative to the backpack, in its own axes.
        let hang = |f: &FrameState| f.pose.bones[Bone::Pack as usize].inverse().transform_point3(f.pose.bones[Bone::Lantern as usize].transform_point3(core3d::glam::Vec3::NEG_Y * 0.25));
        let v: Vec<_> = run.windows(2).map(|w| (hang(&w[1]) - hang(&w[0])) * FPS as f32).collect();
        spread("lantern", v.windows(7).zip(run).filter(|(_, f)| zone(f.tod) == z).map(|(w, _)| (w[6] - w[0]).length()));
        spread("impact", of().filter(|f| f.contact.impact > 0.0).map(|f| f.contact.impact));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |s: &str| args.iter().any(|a| a == s);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let w = world::load(&root.join("cache"));
    let dir = root.join("shots/audio");
    std::fs::create_dir_all(&dir).expect("no folder for the sound");
    let run = if has("wild") { reckless(&w) } else { ride(&w, 25.0) };
    numbers(&w, &run);
    let mark = |z: usize| run.iter().position(|f| zone(f.tod) >= z).unwrap_or(run.len());
    let cuts = [0, mark(1), mark(2), mark(3), run.len()];

    let mut levels = vec![];
    let list = [("run", layer::ALL), ("run-music", layer::MUSIC), ("run-fx", !layer::MUSIC), ("run-snow", layer::SNOW), ("run-wind", layer::WIND), ("run-world", layer::VILLAGE | layer::ROOM), ("run-hits", layer::HITS | layer::ROOM)];
    for (name, layers) in list {
        let mut a = Offline::new(&w, 5);
        a.set_layers(layers);
        a.record_notes(20_000);
        a.events = Some(vec![]);
        let hop = RATE / FPS * 2;
        let mut x = vec![0.0f32; run.len() * hop];
        let (mut trace, clock) = (vec![], std::time::Instant::now());
        for (i, (f, b)) in run.iter().zip(x.chunks_mut(hop)).enumerate() {
            a.update(f, &core3d::actors::Actors::default(), &w);
            a.render(b);
            if i % (5 * FPS) == 0 {
                trace.push((i, a.trace()));
            }
        }
        let cost = clock.elapsed().as_secs_f64() / (run.len() as f64 / FPS as f64) * 100.0;
        let l: Vec<f64> = cuts.windows(2).map(|c| lufs(&x[c[0] * hop..c[1] * hop])).collect();
        println!("{name:<10} core {cost:.2}%  LUFS overall {:.1}; {}", lufs(&x), ZONES.iter().zip(&l).map(|(z, l)| format!("{z} {l:.1}")).collect::<Vec<_>>().join(", "));
        if layers == layer::SNOW {
            let (g, b) = crunch(&x);
            println!("   {}\n   crunch 1–4 kHz: kurtosis {g:.1} (3 for steady noise), sway 4–30 Hz {b:.2}\n   breathes by {:.1} dB (ridge)", report(&x), swing(&x[..cuts[1] * hop]));
        }
        println!("   every 5 s: {}", profile(&x, 5).iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" "));
        if layers == layer::ALL {
            println!("   {}\n   limiter down to {:.1} dB", report(&x), 20.0 * a.limiter_floor().log10());
            for (t, e) in a.events.iter().flatten() {
                let k = run.iter().position(|f| f.time >= *t).unwrap_or(0);
                let p = run[k].pose.pos(Bone::Board);
                println!("   {t:6.1} s z{:5.0} v{:4.1} {e}", p.z, run[k].contact.speed);
            }
            let mut theme = 9;
            for n in a.notes() {
                if n.theme != theme {
                    theme = n.theme;
                    println!("   theme {theme} from {:.1} s", n.time);
                }
            }
            if has("figures") {
                for (i, t) in trace {
                    println!("   {:4} s {t}", i / FPS);
                }
            }
        }
        if has("figures") {
            break;
        }
        if name == "run" || has("all") {
            let name = if has("wild") { format!("reckless-{name}") } else { name.into() };
            picture(&dir.join(format!("{name}.png")), &x);
            wav(&dir.join(format!("{name}.wav")), &x);
        }
        levels.push(l);
    }
    if levels.len() > 2 {
        for (z, name) in ZONES.iter().enumerate() {
            println!("{name}: music is louder than effects by {:+.1} dB", levels[1][z] - levels[2][z]);
        }
    }
}
