//! Офлайн-рендер звука в `shots/audio`: WAV, спектрограмма и цифры для каждого сценария. Динамики не трогает.
//!
//! `cargo run --release -p audio --example render [часть имени...]`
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
    /// Прогнать сценарий: `f(кадр, время)` кормит движок, звук копится.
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
        println!("\n{name}: ядро {:.2}%  лимитер до {:.1} дБ\n   {r}", 100.0 * spent / secs as f64, 20.0 * a.limiter_floor().log10());
        let p: Vec<String> = profile(&out, if secs > 100.0 { 10 } else { 4 }).iter().map(|v| format!("{v:.0}")).collect();
        println!("   по времени {}  зерно {:.1}", p.join(" "), grit(&out));
        if layers & layer::MUSIC != 0 {
            harmony(&a);
        }
        wav(&self.dir.join(format!("{name}.wav")), &out);
        picture(&self.dir.join(format!("{name}.png")), &out);
        Some(out)
    }
}

/// Что сыграно: сколько нот, сколько вне лада, и сколько долгих малых нон.
fn harmony(a: &Offline) {
    use audio::offline::Inst;
    let n: Vec<_> = a.notes().iter().filter(|n| !matches!(n.inst, Inst::Pulse | Inst::Tap | Inst::Swish)).collect();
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
    println!("   нот {}, вне лада {out}, полутоновых наложений дольше 0.4 с: {rough} из {pairs} пар; {count:?}", n.len());
}

fn main() {
    let world = world();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../shots/audio");
    std::fs::create_dir_all(&dir).expect("нет папки для звука");
    let clock = Instant::now();
    let mut a = Offline::new(&world, 1);
    println!("создание движка и трекера {:.1} мс", clock.elapsed().as_secs_f64() * 1e3);
    let clock = Instant::now();
    for i in 0..20_000 {
        let s = i as f32 / FPS as f32;
        a.update(&frame(&descent(s % 60.0), s, 1.0 / FPS as f32, 0.0, (i % 3500) as f32, 0.5), &world);
    }
    println!("update из игры {:.2} мкс на кадр (вместе с подготовкой сцены)", clock.elapsed().as_secs_f64() * 1e6 / 20_000.0);
    let t = Take { world: &world, dir, only: std::env::args().skip(1).collect() };
    let dt = 1.0 / FPS as f32;
    let still = Moment { speed: 0.0, ..Default::default() };

    // Спуск целиком и по слоям.
    let mut z;
    for (name, layers) in [("01-descent", layer::ALL), ("02-descent-fx", !layer::MUSIC), ("03-snow", layer::SNOW), ("04-wind", layer::WIND), ("05-hits", layer::HITS | layer::ROOM)] {
        z = 700.0;
        t.roll(name, 60.0, layers, |a, s| {
            let m = descent(s);
            z += m.speed * dt * if s < 12.0 { 1.0 } else { 2.0 };
            a.update(&frame(&m, s, dt, 3.0 * (s * 1.05).cos(), z, tod(z)), &world);
        });
    }
    // Снег по одному приёму за раз: по нему видно, что каждое состояние звучит по-своему.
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
        a.update(&frame(&m, s, dt, 0.0, 500.0, 0.1), &world);
    });
    // Музыка каждой зоны: только она, спокойная езда.
    for (name, z0) in [("10-music-ridge", 300.0), ("11-music-forest", 1700.0), ("12-music-dusk", 2250.0), ("13-music-village", 3000.0)] {
        t.roll(name, 60.0, layer::MUSIC, |a, s| a.update(&frame(&Moment::default(), s, dt, 0.0, z0, tod(z0)), &world));
    }
    // Весь путь музыки со всеми переходами.
    t.roll("14-music-journey", 240.0, layer::MUSIC, |a, s| {
        let z = s * 15.0;
        a.update(&frame(&Moment::default(), s, dt, 0.0, z, tod(z)), &world);
    });
    // Деревня вечером: катимся к костру и останавливаемся.
    let village = |a: &mut Offline, s: f32| {
        let z = 3300.0 + 256.0 * (1.0 - (-s / 14.0).exp());
        let m = Moment { speed: 256.0 / 14.0 * (-s / 14.0).exp(), groomed: 0.95, powder: 0.05, depth: 0.01, ..Default::default() };
        a.update(&frame(&m, s, dt, 0.0, z, tod(z)), &world);
    };
    t.roll("20-village", 60.0, layer::ALL, village);
    t.roll("21-village-world", 60.0, layer::VILLAGE | layer::ROOM, village);
    for (i, n) in ["fire", "hearth", "bell", "lamp", "lamp2", "lift", "lift2", "hum", "dog", "brook"].into_iter().enumerate() {
        t.roll(&format!("3{i}-src-{n}"), 40.0, layer::VILLAGE | layer::ROOM, |a, s| {
            a.set_sources(1 << i);
            let (x, z, tod) = match i {
                1 => (14.0, 3292.0, 1.0),
                3 | 4 => (-4.0, 3294.0, 1.0),
                5 | 6 => (32.0, 3294.0, 1.0),
                9 => (0.0, 1893.0, 0.5),
                _ => (0.0, 3552.0, 1.0),
            };
            a.update(&frame(&still, s, dt, x, z, tod), &world);
        });
    }
    // Инструменты по одному.
    use audio::offline::{Inst, instrument};
    for (n, inst, notes, vel) in [("piano", Inst::Piano, [41, 57, 74], 0.5), ("kalimba", Inst::Kalimba, [69, 76, 84], 0.6), ("box", Inst::Box, [76, 84, 91], 0.6), ("bass", Inst::Bass, [36, 41, 48], 0.6),
        ("pluck", Inst::Pluck, [53, 60, 64], 0.5), ("keys", Inst::Keys, [53, 60, 67], 0.5), ("pulse", Inst::Pulse, [0, 0, 0], 0.7), ("swish", Inst::Swish, [0, 0, 0], 0.7), ("tap", Inst::Tap, [0, 0, 0], 0.5)] {
        let name = format!("50-{n}");
        if t.only.is_empty() || t.only.iter().any(|o| name.contains(o.as_str())) {
            let len = if inst == Inst::Swish { 1.0 } else if inst == Inst::Tap { 0.17 } else { 2.0 };
            let x: Vec<f32> = notes.into_iter().flat_map(|m| instrument(inst, m, vel, len, 3.0)).collect();
            let r = report(&x);
            println!("\n{name}\n   {r}");
            picture(&t.dir.join(format!("{name}.png")), &x);
        }
    }
    // Меню и пауза поверх езды.
    t.roll("40-pause-ui", 20.0, layer::ALL, |a, s| {
        let hit = |x: f32| (s - x).abs() < dt * 0.5;
        a.set_paused((6.0..14.0).contains(&s));
        for (at, u) in [(6.0, UiSound::Open), (7.5, UiSound::Move), (8.0, UiSound::Move), (9.0, UiSound::Select), (10.0, UiSound::Tick), (10.2, UiSound::Tick), (11.5, UiSound::Back), (13.8, UiSound::Close)] {
            if hit(at) {
                a.ui(u);
            }
        }
        a.update(&frame(&descent(s + 5.0), s, dt, 0.0, 600.0 + 12.0 * s, 0.2), &world);
    });
}
