//! Checks without a window: a shot, a sequence of frames and a benchmark. The autopilot rides.
use crate::{
    args::{Args, At},
    game::{Game, Progress},
    paths::Paths,
    session::Session,
    stats::{self, Cost, Costs, GpuClock, Part, Series, Summary},
    system,
};
use core3d::{
    both,
    daily::Day,
    glam::vec2,
    lang::{self, Text, t, tr},
    level::{LEVELS, LevelId, STORY},
    outfits::{Look, OUTFITS},
    ride::Ride,
    rig::Bone,
};
use gpu::{Gpu, Texture, mtl::*};
use std::{
    path::Path,
    sync::{Arc, Mutex, atomic::Ordering::*, mpsc},
    time::{Duration, Instant},
};
use ui::{RideInfo, Screen, Settings, Ui, story};

const DT: f32 = 1.0 / 60.0;
/// This many seconds before a shot are drawn to no purpose: the trail, the particles and the temporal
/// accumulation fill up.
const WARM: f32 = 3.0;
/// Without a graphics card a frame takes seconds to draw, so a check on a server shortens the warm-up:
/// LUCH_WARM=0.5.
fn warm() -> f32 {
    std::env::var("LUCH_WARM").ok().and_then(|v| v.parse().ok()).unwrap_or(WARM)
}
/// No run lasts longer: a safeguard against a stuck autopilot.
const LIMIT: f32 = 900.0;

fn load(gpu: &Gpu, args: &Args) -> (Game, Settings) {
    let t = Instant::now();
    let settings = Settings { lang: lang::now(), quality: args.quality.unwrap_or(Settings::default().quality), mode: args.way.unwrap_or_default(), seen: u16::MAX, captions: args.captions, large: args.large, still: Some(args.still), ghost: args.ghost.is_some(), ..Settings::default() };
    let ride = Ride { mode: settings.mode, conditions: args.conditions, ..Ride::new(args.level.unwrap_or_default(), args.rider.unwrap_or_default()) };
    let mut g = Game::load(gpu, &Paths::find().cache(), &settings, ride, args.size, true, &Progress::default());
    g.dress(Look { outfit: args.outfit as u8, shut: false });
    g.strict = true;
    both!(eprintln!, "загрузка: {:.2} с", "loading: {:.2} s", t.elapsed().as_secs_f32());
    if let Some(lead) = args.ghost {
        // The autopilot rides the same way every time: its run is the ghost too, only at another second.
        find(&mut g, At::Progress(1.0));
        g.ghost.echo();
        g.ghost.lead = lead;
        g.restart();
    }
    (g, settings)
}

/// The second at which the autopilot passes the point. The physics is deterministic, so the run can be
/// repeated.
fn find(g: &mut Game, at: At) -> f32 {
    let p = match at {
        At::Seconds(s) => return s,
        At::Progress(p) => p,
    };
    again(g);
    let mut t = 0.0;
    while g.journey() < p && !g.at_finish() && t < LIMIT {
        g.demo(DT);
        t += DT;
    }
    if g.journey() < p - 0.01 && !g.at_finish() {
        both!(eprintln!, "автопилот не доехал до {p}: остановился на {:.3}", "the autopilot did not reach {p}: stopped at {:.3}", g.journey());
    }
    t
}
/// The whole run from the beginning. The long way down has to get its first section back for that, and always
/// anew: otherwise the physics clock starts from another place, and over ten minutes the repeat drifts away
/// from the first time.
fn again(g: &mut Game) {
    match g.ride_info().trip {
        Some(id) => {
            g.leave_for(id, None);
            while !g.arrive() {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        None => g.restart(),
    }
}
fn skip_to(g: &mut Game, t: f32) {
    again(g);
    for _ in 0..(t.max(0.0) / DT).round() as u32 {
        g.demo(DT);
    }
    g.reset_fx();
}

fn target(gpu: &Gpu, (w, h): (usize, usize)) -> Texture {
    gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false)
}
fn draw(gpu: &Gpu, f: impl FnOnce(&gpu::CommandBuffer)) {
    gpu::pool(|| {
        let cb = gpu.queue.commandBuffer().unwrap();
        f(&cb);
        gpu::finish(&cb);
    });
}
fn save(gpu: &Gpu, t: &Texture, path: &Path) {
    core3d::image::save_rgba8(path, t.width() as u32, t.height() as u32, &gpu.read_rgba8(t)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

struct Runner<'a> {
    gpu: &'a Gpu,
    game: Game,
    first: bool,
}
impl Runner<'_> {
    fn frame(&mut self, dt: f32, t: &Texture) {
        self.game.demo(dt);
        let mut v = *self.game.state();
        v.camera.cut |= std::mem::take(&mut self.first);
        draw(self.gpu, |cb| self.game.render(cb, &v, None, t));
    }
}

pub fn shot(gpu: &Gpu, args: &Args, out: &Path, at: At, screen: Option<Screen>) {
    both!(eprintln!, "видеокарта: {}", "graphics card: {}", gpu.describe());
    let (mut game, settings) = load(gpu, args);
    let t = target(gpu, args.size);
    if let Some(s) = screen {
        return shot_ui(gpu, args, out, at, s, game, settings, &t);
    }
    let when = find(&mut game, at);
    let warm = warm();
    skip_to(&mut game, when - warm);
    let mut r = Runner { gpu, game, first: true };
    for _ in 0..(when.min(warm) / DT).round().max(12.0) as u32 {
        r.frame(DT, &t);
    }
    save(gpu, &t, out);
    let (g, s) = (&r.game, r.game.state());
    let p = s.pose.pos(Bone::Board);
    both!(
        println!,
        "{}: {when:.1} с, путь {:.3}, x {:.0} z {:.0}, tod {:.2}, {:.1} м/с, GPU {:.2} мс",
        "{}: {when:.1} s, route {:.3}, x {:.0} z {:.0}, tod {:.2}, {:.1} m/s, GPU {:.2} ms",
        out.display(),
        g.journey(),
        p.x,
        p.z,
        s.tod,
        s.velocity.length(),
        g.stats().gpu_ms
    );
}

/// A menu screen over the real game: with the same code as in the window.
#[allow(clippy::too_many_arguments)]
fn shot_ui(gpu: &Gpu, args: &Args, out: &Path, at: At, screen: Screen, mut game: Game, settings: Settings, t: &Texture) {
    if !matches!(screen, Screen::Title | Screen::Loading | Screen::Hero | Screen::Levels | Screen::Modes | Screen::Journal) {
        let when = find(&mut game, if screen == Screen::Finish { At::Progress(1.0) } else { at });
        skip_to(&mut game, when);
        if screen == Screen::Finish {
            (0..600).for_each(|_| game.wait(DT));
        }
    }
    // Without a finish there is no outcome: otherwise the map would show a record of 0:00.
    let report = game.report().filter(|_| screen == Screen::Finish);
    let mut s = session(gpu, args, settings, if screen == Screen::Loading { None } else { Some(game) });
    // For a shot the journal and the finish need finds: every third entry is still ahead.
    for (i, e) in quest::journal::ENTRIES.iter().enumerate().filter(|(i, _)| i % 3 != 2) {
        s.ui.menu.story.find(e.key);
        if i % 9 == 0 {
            s.ui.menu.finds.push(e);
        }
    }
    // There is one new outfit in a shot of the finish, as is usual in the game.
    s.ui.menu.closet = s.ui.menu.story.closet() & !(1 << 2);
    s.ui.menu.report = report.map(|mut r| {
        let record = s.ui.menu.story.record(&mut r);
        (r, record)
    });
    if screen != Screen::Loading {
        s.stage(screen);
    }
    let skip = 150 - (warm() / DT).round().clamp(1.0, 150.0) as u32;
    let mut keys = args.script.iter().peekable();
    for i in 0..150 {
        while let Some((_, code, down)) = keys.next_if(|k| k.0 <= i as f32 * DT) {
            s.key(*code, *down, false);
        }
        s.touch();
        s.tick(DT);
        if i >= skip {
            draw(gpu, |cb| s.render(gpu, cb, t));
        }
    }
    save(gpu, t, out);
}

/// The whole game without a window. Its settings and progress live apart from the player's.
fn session(gpu: &Gpu, args: &Args, settings: Settings, game: Option<Game>) -> Session {
    let (tx, rx) = mpsc::channel();
    let paths = Paths::at(std::env::temp_dir().join("luch-shot"));
    let _ = std::fs::create_dir_all(paths.cache());
    let _ = std::fs::remove_file(paths.progress());
    let mut s = Session::new(gpu, paths, Settings { seen: if args.known { u16::MAX } else { 0 }, ..settings }, (rx, Arc::default()));
    s.reduce_motion(args.still);
    s.resize(args.size.0, args.size.1, args.scale);
    (s.conditions, s.date) = (args.conditions, args.day);
    s.ui.menu.begun = true;
    s.ui.menu.asked = args.level;
    let who = args.rider.unwrap_or_default();
    s.ui.menu.story.character = who;
    s.ui.menu.story.wear(who, (args.outfit > 0).then_some(OUTFITS[args.outfit].key));
    if args.known {
        STORY.iter().for_each(|id| finished(&mut s, *id));
        // Yesterday's run of the day is finished too: the shot of the menu shows how it is marked.
        if let Some(d) = args.day {
            let d = s.ui.menu.story.daily(Day(d.0 - 1));
            s.ui.menu.story.ridden(&d);
        }
    }
    if let Some(n) = args.say {
        s.ui.hud.hold(n);
    }
    if let Some(g) = game {
        let _ = tx.send(g);
        s.tick(DT);
        // In the window the captions are ready while still in the menu.
        while s.ui.warm() {}
    }
    s
}

fn finished(s: &mut Session, id: LevelId) {
    let mut r = quest::Report { level: id, character: Default::default(), mode: Default::default(), time: 600.0, lights: 0, lights_total: 0, goals: Default::default(), today: None, falls: 0, returns: 0, air: 0.0, rail: 0.0, combo: 0, best_time: None, pace: None, fresh: Default::default() };
    s.ui.menu.story.record(&mut r);
}

/// All the story levels in a row without drawing: every caption, when it appeared and how long it stayed, and
/// what share of the run the text took. The autopilot rides, so there are fewer tricks and rails than a
/// person would do.
pub fn words(gpu: &Gpu, args: &Args) {
    const W: usize = 5;
    let ids: &[LevelId] = args.level.as_ref().map_or(&STORY, std::slice::from_ref);
    for id in ids {
        let args = Args { level: Some(*id), ..args.clone() };
        let (game, settings) = load(gpu, &args);
        let mut s = session(gpu, &args, settings, Some(game));
        s.auto = true;
        s.stage(Screen::Ride);
        s.begin(false);
        let (mut t, mut lit, mut off, mut now, mut worst) = (0.0f32, 0.0f32, 0.0f32, None::<(String, f32)>, 0);
        println!("{id:?}");
        // Until the finish: beyond it the ride is over.
        while s.ui.menu.screen() == Screen::Ride && s.ui.menu.report.is_none() && t < LIMIT {
            let before = system::allocations();
            s.touch();
            s.tick(DT);
            // At the finish the progress is written to disk, and that is no longer the ride.
            if t > 1.0 && s.ui.menu.report.is_none() {
                worst = worst.max(system::allocations() - before);
            }
            t += DT;
            let line = s.ui.hud.line().map(|l| (story::brief(l.0), matches!(l.0, ui::Notice::Danger { .. })));
            if let Some((what, danger)) = &line {
                lit += DT;
                let g = s.game.as_ref().expect("game");
                off += if !danger && (g.grinding() || !g.state().contact.grounded) { DT } else { 0.0 };
                if now.as_ref().is_none_or(|n| n.0 != **what) {
                    now = Some((what.to_string(), t));
                }
            } else if let Some((what, from)) = now.take() {
                println!("  {from:>6.1} +{:.1}  {what}", t - from);
            }
        }
        both!(println!, "  {:>W$.1}% из {t:.0} с; в полёте и на перилах {off:.1} с; выделений памяти за кадр не больше {worst}", "  {:>W$.1}% of {t:.0} s; in the air and on rails {off:.1} s; at most {worst} allocations a frame", lit / t * 100.0);
    }
}

/// Like `film`, but the whole game rides: captions, the chase, fades, the look back.
fn film_game(gpu: &Gpu, args: &Args, dir: &Path, from: At, to: At, fps: f32) {
    let (mut game, settings) = load(gpu, args);
    let (a, b) = (find(&mut game, from), find(&mut game, to));
    skip_to(&mut game, a - WARM);
    let t = target(gpu, args.size);
    let mut s = session(gpu, args, settings, Some(game));
    s.auto = true;
    s.stage(Screen::Ride);
    let mut now = (a - WARM).max(0.0);
    let (mut n, mut next) = (0, a);
    let mut keys = args.script.iter().peekable();
    while now <= b {
        while let Some((_, code, down)) = keys.next_if(|k| k.0 <= now - a) {
            s.key(*code, *down, false);
        }
        s.touch();
        s.tick(DT);
        draw(gpu, |cb| s.render(gpu, cb, &t));
        now += DT;
        if now >= next {
            save(gpu, &t, &dir.join(format!("{n:05}.png")));
            (n, next) = (n + 1, next + 1.0 / fps);
        }
    }
    both!(println!, "{}: {n} кадров, {a:.1}..{b:.1} с спуска", "{}: {n} frames, {a:.1}..{b:.1} s of the run", dir.display());
}

pub fn film(gpu: &Gpu, args: &Args, dir: &Path, from: At, to: At, fps: f32, ui: bool) {
    if ui {
        return film_game(gpu, args, dir, from, to, fps);
    }
    let (mut game, _) = load(gpu, args);
    let (a, b) = (find(&mut game, from), find(&mut game, to));
    skip_to(&mut game, a - WARM);
    let t = target(gpu, args.size);
    let mut r = Runner { gpu, game, first: true };
    for _ in 0..(a.min(WARM) / DT).round() as u32 {
        r.frame(DT, &t);
    }
    // Sparse frames are drawn through intermediate ones: otherwise the temporal accumulation would see jumps
    // the game does not have.
    let sub = (60.0 / fps).ceil().max(1.0) as u32;
    let count = ((b - a).max(0.0) * fps).round() as u32 + 1;
    for i in 0..count {
        for _ in 0..if i == 0 { 1 } else { sub } {
            r.frame(1.0 / fps / sub as f32, &t);
        }
        save(gpu, &t, &dir.join(format!("{i:05}.png")));
    }
    both!(println!, "{}: {count} кадров, {a:.1}..{b:.1} с спуска", "{}: {count} frames, {a:.1}..{b:.1} s of the run", dir.display());
}

const ZONES: [Text; 3] = [t("хребет", "ridge"), t("лес", "forest"), t("деревня", "village")];
fn zone(z: f32) -> usize {
    if z < 1100.0 { 0 } else { 1 + (z >= 2500.0) as usize }
}

/// What one level showed.
struct Result {
    total: f32,
    gpu: Vec<Done>,
    cpu: [Series; 3],
    /// Intervals between finished frames, ms: an even feed is exactly `STEP`.
    gaps: Summary,
    late: usize,
    /// Why they were late: woken up late, the main thread, the GPU, the system queue.
    why: [usize; 4],
    /// The longest frames of the main thread, starting with the worst.
    worst: Vec<Slow>,
    costs: Costs,
    allocs: Summary,
    /// Pipelines built in the middle of the run.
    built: u64,
    video_mb: f64,
    busy: f64,
    spent: system::Work,
    frames: u32,
}
/// A finished frame: place on the course, GPU time, number of the frame and when it ended, s.
#[derive(Clone, Copy)]
struct Done {
    place: usize,
    ms: f32,
    frame: u32,
    at: f64,
}
/// A frame of the main thread: second of the run, time, what it went on.
#[derive(Clone, Copy)]
struct Slow {
    at: f32,
    ms: f32,
    /// How much later than planned the frame began: the system woke us up late.
    woke: f32,
    frame: u32,
    /// How much of `ms` the thread really ran; the rest it waited for its turn.
    ran: Option<f32>,
    cost: Cost,
}
fn gather<'a>(v: impl Iterator<Item = &'a f32>) -> Summary {
    let mut s = Series::new(600_000);
    v.for_each(|v| s.push(*v));
    s.summary()
}

/// The rate at which the benchmark feeds frames.
const STEP: f32 = 1.0 / 120.0;
/// The limits for `--bench check` at 3024×1964. The portable graphics allocates inside wgpu, so there the
/// limit is a measured number with a margin: it catches a regression rather than demanding zero. Memory is
/// higher there too: attachment snapshots, uncompressed textures and the driver's reserve. On a Mac all of it
/// is shared, while on a computer with a discrete graphics card most of it lies in video memory.
const MEMORY_MB: f64 = if cfg!(metal) { 700.0 } else { 1050.0 };
const ALLOCS: f32 = if cfg!(metal) { 0.0 } else { 1500.0 };

/// A benchmark over the whole course. With `all`, every level in turn in one process, changing them as the
/// game does. With `check` it ends with an error if one of the limits is broken.
pub fn bench(gpu: &Gpu, args: &Args, seconds: f32, all: bool, check: bool) {
    system::interactive();
    let started = Instant::now();
    let first = Args { level: if all { Some(LEVELS[0].id) } else { args.level }, ..args.clone() };
    let (mut game, settings) = load(gpu, &first);
    let load_s = started.elapsed().as_secs_f32();
    if !all {
        let r = measure(gpu, args, &mut game, settings, seconds);
        return print(&gpu.describe(), args, &game, &r, load_s);
    }
    both!(println!, "{}, {}×{}, {:?}, {seconds:.0} с на уровень", "{}, {}×{}, {:?}, {seconds:.0} s per level", gpu.describe(), args.size.0, args.size.1, settings.quality);
    println!("{}", tr("                      смена   GPU, мс               главный поток, мс     между кадрами, мс            выделений   сборок    память, МБ", "                       swap   GPU, ms                 main thread, ms       between frames, ms          allocations   built     memory, MB"));
    println!("{}", tr("уровень             уровня, с   медиана    p99   макс  медиана    p99   макс     p99   макс  опозданий  в кадре   на ходу  сейчас  видео", "level                     s     median    p99    max   median    p99    max     p99    max       late  a frame    midway     now  video"));
    let mut change = load_s;
    let mut broken = vec![];
    for (i, id) in LEVELS.iter().map(|l| l.id).filter(|id| !id.is_trip()).enumerate() {
        if i > 0 {
            let t = Instant::now();
            // As in the game: the world is read in advance while the results of the previous run are shown.
            game.prepare(id);
            std::thread::sleep(Duration::from_millis(1500));
            let t = t + Duration::from_millis(1500);
            game.leave_for(id, None);
            while !game.arrive() {
                std::thread::sleep(Duration::from_millis(2));
            }
            change = t.elapsed().as_secs_f32();
        }
        let r = measure(gpu, args, &mut game, settings, seconds);
        let (g, c) = (gather(r.gpu.iter().map(|g| &g.ms)), gather(r.cpu.iter().flat_map(|s| s.values())));
        let name = id.title();
        println!(
            "{name:<18}{change:>11.2}{:>10.2}{:>7.2}{:>7.2}{:>9.2}{:>7.2}{:>7.2}{:>8.1}{:>7.1}{:>11}{:>9.0}{:>10}{:>8.0}{:>7.0}",
            g.median,
            g.p99,
            g.max,
            c.median,
            c.p99,
            c.max,
            r.gaps.p99,
            r.gaps.max,
            r.late,
            r.allocs.max,
            r.built,
            system::memory_mb().1,
            r.video_mb
        );
        if r.allocs.max > ALLOCS {
            broken.push(both!(format!, "{name}: {:.0} выделений памяти в кадре при пределе {ALLOCS:.0}", "{name}: {:.0} allocations a frame, the limit is {ALLOCS:.0}", r.allocs.max));
        }
        if r.built > 0 {
            broken.push(both!(format!, "{name}: {} конвейеров собрано посреди спуска", "{name}: {} pipelines built midway", r.built));
        }
    }
    let peak = system::memory_mb().0;
    both!(println!, "пик памяти за все уровни: {peak:.0} МБ", "peak memory over all levels: {peak:.0} MB");
    if peak > MEMORY_MB {
        broken.push(both!(format!, "пик памяти {peak:.0} МБ при пределе {MEMORY_MB:.0}", "peak memory {peak:.0} MB, the limit is {MEMORY_MB:.0}"));
    }
    if check {
        broken.iter().for_each(|b| both!(println!, "НАРУШЕНО: {b}", "BROKEN: {b}"));
        if !broken.is_empty() {
            std::process::exit(1);
        }
        both!(println!, "пределы соблюдены", "all limits kept");
    }
}

/// What to measure on the long way down: at each border, the assembly of the next section and the entry into
/// it. There is no need to wait through the whole ride in real time, as the ordinary benchmark measures the
/// sections one by one. (Full length, stretches: start, s, and frames.)
fn seams(g: &mut Game) -> (f32, Vec<(f32, u32)>) {
    again(g);
    let (mut t, mut out, mut last, mut from) = (0.0, vec![], 0.0, 0);
    while !g.at_finish() && t < LIMIT {
        g.demo(DT);
        t += DT;
        let (part, now) = (g.ride_info().part(), g.journey() * g.ride_info().parts().len() as f32);
        // The start of the assembly, and at the gate three seconds before the entry and three after: each
        // section has its gate at its own share of the way.
        if g.ride_info().onward().is_some() && last < part as f32 + 0.695 && now >= part as f32 + 0.695 {
            out.push((t, (8.0 / STEP) as u32));
        }
        if part != from {
            out.push((t - 3.0, (6.0 / STEP) as u32));
            from = part;
        }
        last = now;
    }
    (t, out)
}

/// Twelve equal stretches of the course, with the physics fast-forwarded between them without drawing. Frames
/// are fed at 120 Hz, as in the game: without pauses the GPU clocks up and shows the wrong numbers.
fn measure(gpu: &Gpu, args: &Args, game: &mut Game, settings: Settings, seconds: f32) -> Result {
    const PARTS: u32 = 12;
    /// The first frames of a stretch: the shadows and the history are rebuilt, which does not happen in the
    /// game.
    const SETTLE: u32 = 24;
    let per = ((seconds / PARTS as f32 / STEP) as u32).max(30);
    let (total, spans) = if game.ride_info().trip.is_some() {
        seams(game)
    } else {
        // The last stretch ends right at the finish.
        let total = find(game, At::Progress(1.0));
        (total, (0..PARTS).map(|k| ((total - per as f32 * STEP).max(0.0) * k as f32 / (PARTS - 1) as f32, per)).collect())
    };
    // The window layer holds as many images, so memory comes out the same as in the game.
    let targets: [Texture; 3] = std::array::from_fn(|_| target(gpu, args.size));
    let mut ui = Ui::new(gpu, settings);
    ui.menu.open(Screen::Ride);
    let goals = game.data().map_or(&[][..], |d| &d.goals);
    ui.set_level(game.world().iter().flat_map(|w| &w.landmarks).map(|l| l.name), std::iter::empty(), goals);
    // With `--say` the line stays for the whole benchmark: this shows the cost of the caption itself.
    if let Some(n) = args.say {
        ui.hud.hold(n);
    }
    ui.frame(0.0, vec2(args.size.0 as f32, args.size.1 as f32), args.scale);
    while ui.warm() {}

    let clock = GpuClock::shared();
    let done = Arc::new(Mutex::new(Vec::<Done>::with_capacity(500_000)));
    // On macOS a lock allocates memory when first taken. Otherwise that would happen in the handler of a finished
    // frame and now and then count as an allocation of the game itself.
    drop(done.lock());
    let mut cpu: [Series; 3] = std::array::from_fn(|_| Series::new(200_000));
    let mut costs = Costs::new(200_000);
    let mut slow = Vec::<Slow>::with_capacity(500_000);
    let (mut allocs, mut frames, mut busy) = (Series::new(200_000), 0u32, 0.0);
    again(game);
    let mut now = 0.0;
    let mut spent = system::Work::default();
    let (built, epoch) = (gpu::pipelines_built(), Instant::now());
    for (part, (start, per)) in spans.into_iter().enumerate() {
        let part = part as u32;
        while now < start {
            game.demo(DT);
            now += DT;
        }
        game.reset_fx();
        let mut next = Instant::now();
        for i in 0..per + SETTLE {
            let measured = i >= SETTLE;
            while clock.in_flight.load(Acquire) >= gpu::FRAMES_IN_FLIGHT {
                gpu.poll();
                std::thread::sleep(Duration::from_micros(100));
            }
            next = (next + Duration::from_secs_f32(STEP)).max(Instant::now());
            // The system ends a long sleep milliseconds late, and frames would be late because of the measurement
            // itself. So before the deadline the naps are short. Besides, the portable graphics reports a finished
            // frame only when it is asked.
            if cfg!(metal) {
                std::thread::sleep((next - Duration::from_millis(3)).saturating_duration_since(Instant::now()));
            }
            while Instant::now() + Duration::from_micros(400) < next {
                gpu.poll();
                std::thread::sleep(Duration::from_micros(200));
            }
            while Instant::now() < next {
                std::hint::spin_loop();
            }
            let woke = next.elapsed().as_secs_f32() * 1e3;
            // Two seconds of riding, one second of rewinding.
            game.hold_back(args.rewind && i % 360 >= 240);

            game.cost = Cost::default();
            let (before, used, work) = (system::allocations(), system::cpu_seconds(), system::work());
            let (begin, ran) = (Instant::now(), system::thread_seconds());
            game.demo(STEP);
            now += STEP;
            let mut v = *game.state();
            v.camera.cut |= i == 0;
            let pos = v.pose.pos(Bone::Board);
            let place = zone(pos.z);
            let (ahead, left) = game.outlook();
            let info = RideInfo { speed: v.velocity.length(), ahead, left, tod: v.tod, ..Default::default() };
            ui.hud.ride(STEP, &info, &mut ui.menu.settings.seen);
            let building = Instant::now();
            ui.frame(STEP, vec2(args.size.0 as f32, args.size.1 as f32), args.scale);
            game.cost.add(Part::Ui, building);
            gpu::pool(|| {
                let opening = Instant::now();
                let cb = gpu.queue.commandBuffer().unwrap();
                game.cost.add(Part::Commit, opening);
                game.render(&cb, &v, Some(&mut ui), &targets[i as usize % targets.len()]);
                let (c, done) = (clock.clone(), done.clone());
                gpu::on_done(&cb, move |ms| {
                    if measured {
                        done.lock().unwrap().push(Done { place, ms, frame: part << 16 | i, at: epoch.elapsed().as_secs_f64() });
                    }
                    c.finished(ms);
                });
                clock.in_flight.fetch_add(1, AcqRel);
                game.cost.time(Part::Commit, || cb.commit());
            });
            if measured {
                let ms = costs.push(&game.cost, begin.elapsed().as_secs_f32() * 1e3);
                let ran = ran.zip(system::thread_seconds()).map(|(a, b)| (b - a) as f32 * 1e3 - game.cost.0[Part::Auto as usize]);
                cpu[place].push(ms);
                slow.push(Slow { at: now, ms, woke, frame: part << 16 | i, ran, cost: game.cost });
                allocs.push((system::allocations() - before) as f32);
                frames += 1;
                busy += system::cpu_seconds() - used;
                let w = system::work();
                spent.instructions += w.instructions - work.instructions;
                spent.cycles += w.cycles - work.cycles;
                spent.fast_cycles += w.fast_cycles - work.fast_cycles;
            }
        }
        // Wait for the tail: otherwise fast-forwarding the physics would count towards the time of the last
        // frame.
        while clock.in_flight.load(Acquire) > 0 {
            gpu.poll();
            std::thread::sleep(Duration::from_micros(100));
        }
    }

    let done = std::mem::take(&mut *done.lock().unwrap());
    let mut gaps = Series::new(500_000);
    for d in done.windows(2).filter(|d| d[1].frame == d[0].frame + 1) {
        gaps.push(((d[1].at - d[0].at) * 1e3) as f32);
    }
    // A frame is late if a 120 Hz screen would have shown the previous one again.
    let late = gaps.values().iter().filter(|g| **g > STEP * 1.5e3).count();
    let mut why = [0; 4];
    let main = |f: u32| slow.binary_search_by_key(&f, |s| s.frame).ok().map(|i| slow[i]);
    for d in done.windows(2).filter(|d| d[1].frame == d[0].frame + 1 && (d[1].at - d[0].at) as f32 > STEP * 1.5) {
        let (Some(a), Some(b)) = (main(d[0].frame), main(d[1].frame)) else { continue };
        let grew = [b.woke - a.woke, b.ms - a.ms, d[1].ms - d[0].ms];
        let rest = ((d[1].at - d[0].at) as f32 - STEP) * 1e3 - grew.iter().sum::<f32>();
        let k = [grew[0], grew[1], grew[2], rest];
        why[(0..4).max_by(|&i, &j| k[i].total_cmp(&k[j])).unwrap_or(3)] += 1;
    }
    slow.sort_unstable_by(|a, b| b.ms.total_cmp(&a.ms));
    slow.truncate(5);
    Result {
        total,
        gpu: done,
        cpu,
        gaps: gaps.summary(),
        late,
        why,
        worst: slow,
        costs,
        allocs: allocs.summary(),
        built: gpu::pipelines_built() - built,
        video_mb: gpu.device.currentAllocatedSize() as f64 / 1048576.0,
        busy,
        spent,
        frames,
    }
}

fn print(gpu_name: &str, args: &Args, game: &Game, r: &Result, load_s: f32) {
    let on_gpu = |place: Option<usize>| gather(r.gpu.iter().filter(|g| place.is_none_or(|z| z == g.place)).map(|g| &g.ms));
    // The ridge, the forest and the village are only in Free Ride.
    let zones: &[Text] = if args.level.unwrap_or_default() == LevelId::Free { &ZONES } else { &[] };
    let (total, spent, busy) = (r.total, r.spent, r.busy);
    let st = game.stats();
    println!("{gpu_name}");
    both!(println!, "{}×{} (рендер {}×{}), спуск {total:.0} с, загрузка {load_s:.2} с", "{}×{} (rendered {}×{}), run {total:.0} s, loading {load_s:.2} s", args.size.0, args.size.1, st.render_size.0, st.render_size.1);
    println!("{}", stats::HEADER);
    println!("{}", stats::row("GPU", &on_gpu(None)));
    for (i, z) in zones.iter().enumerate() {
        println!("{}", stats::row(&format!("  {z}"), &on_gpu(Some(i))));
    }
    println!("{}", stats::row(stats::MAIN.get(), &gather(r.cpu.iter().flat_map(|s| s.values()))));
    for (i, z) in zones.iter().enumerate() {
        println!("{}", stats::row(&format!("  {z}"), &r.cpu[i].summary()));
    }
    println!("{}", tr("из него по частям:", "of that, by part:"));
    r.costs.print();
    both!(println!, "{}, опозданий {}", "{}, late {}", stats::row(tr("между кадрами", "between frames"), &r.gaps), r.late);
    if r.late > 0 {
        let [wake, main, gpu, queue] = r.why;
        both!(println!, "  отчего: поздно разбудили {wake}, главный поток {main}, GPU {gpu}, очередь системы {queue}", "  because of: late wake-up {wake}, main thread {main}, GPU {gpu}, system queue {queue}");
    }
    for w in &r.worst {
        // The autopilot does not count towards the frame.
        let (part, ms) = w.cost.heaviest();
        both!(print!, "  долгий кадр на {:.1} с: {:.2} мс, больше всего {part} {ms:.2}", "  long frame at {:.1} s: {:.2} ms, mostly {part} {ms:.2}", w.at, w.ms);
        if let Some(ran) = w.ran {
            both!(print!, ", сам поток считал {ran:.2}", ", the thread itself ran for {ran:.2}");
        }
        println!();
    }
    let n = r.frames.max(1) as f64;
    both!(print!, "CPU, все потоки: {:.2} мс на кадр", "CPU, all threads: {:.2} ms per frame", busy * 1e3 / n);
    // Only macOS gives access to the processor counters.
    if spent.cycles > 0.0 {
        both!(
            print!,
            ", {:.2} млн инструкций, частота {:.1} ГГц, на быстрых ядрах {:.0}%",
            ", {:.2} M instructions, clock {:.1} GHz, {:.0}% on fast cores",
            spent.instructions / n * 1e-6,
            spent.cycles / busy * 1e-9,
            spent.fast_cycles / spent.cycles * 100.0
        );
    }
    println!();
    let a = r.allocs;
    both!(println!, "выделений памяти в кадре: медиана {:.0}, p99 {:.0}, максимум {:.0}", "allocations per frame: median {:.0}, p99 {:.0}, max {:.0}", a.median, a.p99, a.max);
    let (peak, now) = system::memory_mb();
    both!(println!, "конвейеров собрано на ходу: {}", "pipelines built on the fly: {}", r.built);
    both!(println!, "память: пик {peak:.0} МБ, сейчас {now:.0} МБ, из неё ресурсы видеокарты {:.0} МБ", "memory: peak {peak:.0} MB, now {now:.0} MB, GPU resources {:.0} MB", r.video_mb);
    let names = gfx::PASS_NAMES.iter().zip(&st.passes).filter(|p| *p.1 > 0.0);
    both!(println!, "последний кадр по проходам, мс: {}", "last frame by pass, ms: {}", names.map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(", "));
}
