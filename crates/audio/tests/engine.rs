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

/// Counts heap calls from a marked stretch of its own thread.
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
// SAFETY: everything is passed to the system allocator unchanged.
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

/// All actors at once, each in places with garbage instead of numbers.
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

/// Any garbage at the input: finite numbers below the ceiling at the output, not a single denormal, not a
/// single allocation.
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
            // A change of level prepares the forest map; this is the game thread under the fade,
            // and it may allocate.
            a.set_level(&w, &stage::level([LevelId::BearForest, LevelId::Avalanche, LevelId::Sawmill, LevelId::Village, LevelId::Summit, LevelId::Free][i / 1800 % 6], &[(StageProp::SawmillHall, 30.0, 900.0), (StageProp::Beacon, 3.0, 1500.0), (StageProp::Groomer, 9.0, 2000.0)]));
        }
        // In the first frames the tracker and the engine are only warming up, but they need no
        // memory there either.
        ON.with(|o| o.set(true));
        a.update(&f, &story, &w);
        a.render(&mut buf);
        ON.with(|o| o.set(false));
        for v in &buf {
            assert!(v.is_finite() && v.abs() <= 0.9, "frame {i}: {v}");
            assert!(!v.is_subnormal(), "denormal in frame {i}");
        }
    }
    assert_eq!(HITS.with(|h| h.get()), 0, "the audio thread touches the heap");
}

/// A run: `f(time)` gives the instant, and out comes the sound of the chosen layers.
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

/// The parameters jump every 50 ms, and the kink of the signal is no greater than in the most ringing
/// steady state.
#[test]
fn jumps_do_not_click() {
    let loud = Moment { speed: 18.0, edge: 0.7, skid: 6.0, load: 2.0, depth: 0.2, groomed: 0.9, powder: 0.1, ..Default::default() };
    // The wind separately: it is smooth, so a click in it cannot hide behind the crunch.
    for layers in [layer::SNOW | layer::WIND, layer::WIND] {
        let steady = play(6.0, layers, |_| loud);
        let jumpy = play(6.0, layers, |t| match (t * 20.0) as u32 % 4 {
            0 => loud,
            1 => Moment { speed: 0.0, ..Default::default() },
            2 => Moment { air: 3.0, load: 0.0, speed: 18.0, ..Default::default() },
            _ => Moment { groomed: 0.0, powder: 1.0, skid: 0.0, ..loud },
        });
        let (s, j) = (jolt(&steady), jolt(&jumpy));
        println!("steady kink {s:.4}, with jumps {j:.4}");
        assert!(j < s * 1.35);
    }
}

#[test]
fn snow_answers_quickly() {
    // A skid at second 2, lift-off at 4, touchdown at 5.
    let x = play(6.0, layer::SNOW, |t| Moment { speed: 12.0, skid: if t > 2.0 { 5.0 } else { 0.0 }, air: if (4.0..5.0).contains(&t) { 1.0 } else { 0.0 }, ..Default::default() });
    let (calm, slide) = (loud_db(&x, 1.0, 2.0), loud_db(&x, 2.5, 4.0));
    let early = loud_db(&x, 2.06, 2.16);
    let (air, back) = (loud_db(&x, 4.2, 4.95), loud_db(&x, 5.05, 5.15));
    println!("calm {calm:.1}, skid {slide:.1}, after 60–160 ms {early:.1}, in the air {air:.1}, after touchdown {back:.1} dB");
    assert!(slide > calm + 4.0);
    assert!(early > calm + (slide - calm) * 0.5);
    assert!(air < calm - 40.0);
    assert!(back > slide - 6.0);
}

/// Speed, a skid and corduroy are heard as different sounds, and the upper middle does not stick
/// out anywhere.
#[test]
fn snow_states_differ_and_never_bite() {
    let base = Moment::default();
    let hard = Moment { groomed: 0.95, powder: 0.05, depth: 0.015, ..base };
    let states = [
        ("slow", Moment { speed: 4.0, ..base }), ("powder", base), ("arc", Moment { edge: 0.75, load: 1.8, ..base }), ("skid", Moment { skid: 5.0, edge: 0.4, load: 1.5, ..base }),
        ("corduroy", hard), ("edge", Moment { speed: 17.0, edge: 0.8, load: 1.8, ..hard }),
    ];
    let mut loud = vec![];
    for (name, m) in states {
        let r = report(&play(5.0, layer::SNOW, |_| m));
        let p = |i: usize| 10f64.powf(r.bands[i].1 / 10.0);
        let (body, bite) = (p(3) + p(4) + p(5), p(6) + p(7));
        println!("{name}: LUFS {:.1}, 2–8 kHz relative to 250–2000 Hz {:.1} dB", r.lufs, db(bite / body));
        assert!(db(bite / body) < -6.0, "{name} grates on the ear");
        loud.push(r.lufs);
    }
    assert!(loud[0] < loud[1] && loud[1] < loud[3] && loud[4] < loud[5]);
    assert!(loud.iter().all(|l| (-42.0..-14.0).contains(l)));
}

/// Ice rustles dull and warm, the hum of the lake does not come at once, and without ice the layer
/// is silent to the last bit.
#[test]
fn ice_is_soft_and_only_on_ice() {
    let base = Moment { groomed: 0.0, powder: 0.0, ice: 1.0, depth: 0.0, ..Default::default() };
    for (name, m) in [("straight", base), ("arc", Moment { edge: 0.6, skid: 1.5, load: 1.5, ..base }), ("skid", Moment { skid: 5.0, edge: 0.4, load: 1.5, ..base }), ("slow", Moment { speed: 7.0, ..base })] {
        let r = report(&play(10.0, layer::SNOW, |_| m));
        let p = |i: usize| 10f64.powf(r.bands[i].1 / 10.0);
        let (body, bite) = (p(3) + p(4) + p(5), p(6) + p(7));
        println!("ice, {name}: LUFS {:.1}, 2–8 kHz relative to 250–2000 Hz {:.1} dB", r.lufs, db(bite / body));
        assert!(db(bite / body) < -12.0, "{name}: the ice rings harshly");
        assert!((-42.0..-16.0).contains(&r.lufs), "{name}: {:.1}", r.lufs);
    }
    let x = play(4.0, layer::SNOW, |t| if t < 2.0 { Moment::default() } else { base });
    let y = play(4.0, layer::SNOW, |_| Moment::default());
    assert!(x[..190_000] == y[..190_000], "the snow before the ice has changed");
}

/// The pitch of a note by autocorrelation refined with a parabola.
fn pitch(x: &[f32], near: f64) -> f64 {
    let m = mono(x);
    let m = &m[9600..9600 + 24_000];
    let lag = SR / near;
    let c = |k: usize| m[..m.len() - k].iter().zip(&m[k..]).map(|(a, b)| a * b).sum::<f64>();
    // A distant multiple of the period gives a precision of a fraction of a cent. The search window
    // is narrower than half a period, otherwise the neighbouring multiple would be caught.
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
            println!("{inst:?} {m}: {cents:+.2} cents");
            assert!(cents.abs() < limit, "{inst:?} {m} is out of tune by {cents:.1} cents");
        }
    }
}

/// Twenty runs with different seeds: not a single note out of scale, and themes change on time.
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
                assert!(n.chord.scale >> (n.midi % 12) & 1 == 1, "seed {seed}: {n:?}");
            }
        }
        // The borders of the themes are at tod 0.22, 0.47 and 0.64; a change may take no longer
        // than two bars.
        for (th, edge) in [(1, 0.22), (2, 0.47), (3, 0.64)] {
            let due = (0..240).find(|s| tod(*s as f32 * 15.0) >= edge).unwrap() as f64;
            assert!(seen[th] > due - 1.0 && seen[th] < due + 9.5, "seed {seed}: theme {th} at {:.1} instead of {due}", seen[th]);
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
    println!("riding {:.1} LUFS, pause {:.1}; 1–4 kHz: {:.0} -> {:.0}", on.lufs, off.lufs, on.bands[5].1, off.bands[5].1);
    assert!(off.lufs < on.lufs - 3.0 && off.bands[5].1 < on.bands[5].1 - 9.0);
}

/// A hit against a trunk is heard at once, a light touch (or simply losing speed) is silent.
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
    println!("before {before:.0}, at the tree {near:.0}, brushed {brush:.0} dB");
    assert!(before < -100.0 && near > -40.0 && brush < -100.0);
}
