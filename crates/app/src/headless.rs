//! Проверка без окна: снимок, последовательность кадров и замер. Райдера ведёт автопилот.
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
    glam::vec2,
    lang::{self, Text, t, tr},
    level::{LEVELS, LevelId, STORY},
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
/// Столько секунд перед снимком рисуется вхолостую: наполняются след, частицы и временное накопление.
const WARM: f32 = 3.0;
/// Без видеокарты кадр рисуется секундами, поэтому проверка на сервере укорачивает разогрев: LUCH_WARM=0.5.
fn warm() -> f32 {
    std::env::var("LUCH_WARM").ok().and_then(|v| v.parse().ok()).unwrap_or(WARM)
}
/// Дольше спуск не бывает: предохранитель от застрявшего автопилота.
const LIMIT: f32 = 900.0;

fn load(gpu: &Gpu, args: &Args) -> (Game, Settings) {
    let t = Instant::now();
    let settings = Settings { lang: lang::now(), quality: args.quality.unwrap_or(Settings::default().quality), mode: args.way.unwrap_or_default(), seen: u16::MAX, captions: args.captions, large: args.large, still: Some(args.still), ..Settings::default() };
    let ride = Ride { mode: settings.mode, conditions: args.conditions, ..Ride::new(args.level.unwrap_or_default(), args.rider.unwrap_or_default()) };
    let g = Game::load(gpu, &Paths::find().cache(), &settings, ride, args.size, true, &Progress::default());
    both!(eprintln!, "загрузка: {:.2} с", "loading: {:.2} s", t.elapsed().as_secs_f32());
    (g, settings)
}

/// Секунда автопилота, на которой он проходит точку. Физика детерминирована, поэтому спуск можно повторить.
fn find(g: &mut Game, at: At) -> f32 {
    let p = match at {
        At::Seconds(s) => return s,
        At::Progress(p) => p,
    };
    g.restart();
    let mut t = 0.0;
    while g.progress() < p && !g.at_finish() && t < LIMIT {
        g.demo(DT);
        t += DT;
    }
    if g.progress() < p - 0.01 && !g.at_finish() {
        both!(eprintln!, "автопилот не доехал до {p}: остановился на {:.3}", "the autopilot did not reach {p}: stopped at {:.3}", g.progress());
    }
    t
}
fn skip_to(g: &mut Game, t: f32) {
    g.restart();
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
        g.progress(),
        p.x,
        p.z,
        s.tod,
        s.velocity.length(),
        g.stats().gpu_ms
    );
}

/// Экран меню над настоящей игрой: тем же кодом, что в окне.
#[allow(clippy::too_many_arguments)]
fn shot_ui(gpu: &Gpu, args: &Args, out: &Path, at: At, screen: Screen, mut game: Game, settings: Settings, t: &Texture) {
    if !matches!(screen, Screen::Title | Screen::Loading | Screen::Hero | Screen::Levels | Screen::Modes) {
        let when = find(&mut game, if screen == Screen::Finish { At::Progress(1.0) } else { at });
        skip_to(&mut game, when);
        if screen == Screen::Finish {
            (0..600).for_each(|_| game.wait(DT));
        }
    }
    let mut s = session(gpu, args, settings, if screen == Screen::Loading { None } else { Some(game) });
    if screen != Screen::Loading {
        s.stage(screen);
    }
    let skip = 150 - (warm() / DT).round().clamp(1.0, 150.0) as u32;
    for i in 0..150 {
        s.touch();
        s.tick(DT);
        if i >= skip {
            draw(gpu, |cb| s.render(gpu, cb, t));
        }
    }
    save(gpu, t, out);
}

/// Игра целиком без окна. Её настройки и прогресс живут отдельно от игрока.
fn session(gpu: &Gpu, args: &Args, settings: Settings, game: Option<Game>) -> Session {
    let (tx, rx) = mpsc::channel();
    let paths = Paths::at(std::env::temp_dir().join("luch-shot"));
    let _ = std::fs::create_dir_all(paths.cache());
    let _ = std::fs::remove_file(paths.progress());
    let mut s = Session::new(gpu, paths, Settings { seen: if args.known { u16::MAX } else { 0 }, ..settings }, (rx, Arc::default()));
    s.reduce_motion(args.still);
    s.resize(args.size.0, args.size.1, args.scale);
    s.conditions = args.conditions;
    s.ui.menu.begun = true;
    s.ui.menu.asked = args.level;
    s.ui.menu.story.character = args.rider.unwrap_or_default();
    if args.known {
        STORY.iter().for_each(|id| finished(&mut s, *id));
    }
    if let Some(n) = args.say {
        s.ui.hud.hold(n);
    }
    if let Some(g) = game {
        let _ = tx.send(g);
        s.tick(DT);
    }
    s
}

fn finished(s: &mut Session, id: LevelId) {
    let mut r = quest::Report { level: id, character: Default::default(), mode: Default::default(), time: 600.0, lights: 0, lights_total: 0, goals: Default::default(), falls: 0, returns: 0, best_time: None };
    s.ui.menu.story.record(&mut r);
}

/// Все уровни истории подряд без рисования: каждая надпись, когда появилась и сколько держалась, и какую долю спуска
/// занял текст. Едет автопилот, поэтому трюков и перил меньше, чем у человека.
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
        // До финиша: дальше уже не езда.
        while s.ui.menu.screen() == Screen::Ride && s.ui.menu.report.is_none() && t < LIMIT {
            let before = system::allocations();
            s.touch();
            s.tick(DT);
            // На финише прогресс пишется на диск, и это уже не езда.
            if t > 1.0 && s.ui.menu.report.is_none() {
                worst = worst.max(system::allocations() - before);
            }
            t += DT;
            let line = s.ui.hud.line().map(|l| (story::brief(l.0), matches!(l.0, ui::Notice::Danger { .. })));
            if let Some((what, danger)) = &line {
                lit += DT;
                let g = s.game.as_ref().expect("игра");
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

/// Как `film`, но едет вся игра: надписи, погоня, затемнения, взгляд назад.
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
    while now <= b {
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
    // Редкие кадры рисуются через промежуточные: иначе временное накопление увидит рывки, которых в игре нет.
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

/// Что показал один уровень.
struct Result {
    total: f32,
    gpu: Vec<(usize, f32)>,
    cpu: [Series; 3],
    costs: Costs,
    allocs: Summary,
    busy: f64,
    spent: system::Work,
    frames: u32,
}
fn gather<'a>(v: impl Iterator<Item = &'a f32>) -> Summary {
    let mut s = Series::new(600_000);
    v.for_each(|v| s.push(*v));
    s.summary()
}

/// Замер по всей трассе. С `all` по очереди все уровни в одном процессе, со сменой как в игре.
pub fn bench(gpu: &Gpu, args: &Args, seconds: f32, all: bool) {
    system::interactive();
    let started = Instant::now();
    let first = Args { level: if all { Some(LEVELS[0].id) } else { args.level }, ..args.clone() };
    let (mut game, settings) = load(gpu, &first);
    let load_s = started.elapsed().as_secs_f32();
    if !all {
        let r = measure(gpu, args, &mut game, settings, seconds);
        return print(args, &game, &r, load_s);
    }
    both!(println!, "{}×{}, {seconds:.0} с на уровень", "{}×{}, {seconds:.0} s per level", args.size.0, args.size.1);
    println!(
        "{}",
        tr(
            "уровень             спуск, с  смена, с    GPU, мс       p95    CPU, мс       p95  выделений  память, МБ",
            "level                 run, s   swap, s    GPU, ms       p95    CPU, ms       p95     allocs  memory, MB"
        )
    );
    let mut change = load_s;
    for (i, id) in LEVELS.iter().map(|l| l.id).enumerate() {
        if i > 0 {
            let t = Instant::now();
            // Как в игре: мир прочитан впрок, пока показывают итоги прошлого спуска.
            game.prepare(id);
            std::thread::sleep(Duration::from_millis(1500));
            let t = t + Duration::from_millis(1500);
            game.leave_for(id);
            while !game.arrive() {
                std::thread::sleep(Duration::from_millis(2));
            }
            change = t.elapsed().as_secs_f32();
        }
        let r = measure(gpu, args, &mut game, settings, seconds);
        let (g, c) = (gather(r.gpu.iter().map(|g| &g.1)), gather(r.cpu.iter().flat_map(|s| s.values())));
        let name = id.title();
        println!(
            "{name:<18}{:>10.0}{change:>10.2}{:>11.2}{:>10.2}{:>11.2}{:>10.2}{:>11.0}{:>12.0}",
            r.total,
            g.median,
            g.p95,
            c.median,
            c.p95,
            r.allocs.max,
            system::memory_mb().1
        );
    }
    both!(println!, "пик памяти за все уровни: {:.0} МБ", "peak memory over all levels: {:.0} MB", system::memory_mb().0);
}

/// Двенадцать равных отрезков трассы, между ними физика проматывается без рисования.
/// Кадры подаются с частотой 120 Гц, как в игре: без пауз GPU разгоняется и показывает не те числа.
fn measure(gpu: &Gpu, args: &Args, game: &mut Game, settings: Settings, seconds: f32) -> Result {
    const PARTS: u32 = 12;
    const STEP: f32 = 1.0 / 120.0;
    /// Первые кадры отрезка: перестраиваются тени и история, в игре такого не бывает.
    const SETTLE: u32 = 24;
    let total = find(game, At::Progress(1.0));
    let t = target(gpu, args.size);
    let mut ui = Ui::new(gpu, settings);
    ui.menu.open(Screen::Ride);
    let goals = game.data().map_or(&[][..], |d| &d.goals);
    ui.set_level(game.world().iter().flat_map(|w| &w.landmarks).map(|l| l.name), std::iter::empty(), goals);
    // С `--say` строка держится весь замер: так видна цена самой надписи.
    if let Some(n) = args.say {
        ui.hud.hold(n);
    }
    ui.frame(0.0, vec2(args.size.0 as f32, args.size.1 as f32), args.scale);
    while ui.warm() {}

    let clock = GpuClock::shared();
    let times = Arc::new(Mutex::new(Vec::<(usize, f32)>::with_capacity(500_000)));
    let mut cpu: [Series; 3] = std::array::from_fn(|_| Series::new(200_000));
    let mut costs = Costs::new(200_000);
    let (mut allocs, mut frames, mut busy) = (Series::new(200_000), 0u32, 0.0);
    let per = ((seconds / PARTS as f32 / STEP) as u32).max(30);
    game.restart();
    let mut now = 0.0;
    let mut spent = system::Work::default();
    for part in 0..PARTS {
        // Последний отрезок заканчивается у самого финиша.
        let start = (total - per as f32 * STEP).max(0.0) * part as f32 / (PARTS - 1) as f32;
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
            std::thread::sleep(next.saturating_duration_since(Instant::now()));

            game.cost = Cost::default();
            let (before, used, work) = (system::allocations(), system::cpu_seconds(), system::work());
            let begin = Instant::now();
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
                game.render(&cb, &v, Some(&mut ui), &t);
                let (c, times) = (clock.clone(), times.clone());
                gpu::on_done(&cb, move |ms| {
                    if measured {
                        times.lock().unwrap().push((place, ms));
                    }
                    c.finished(ms);
                });
                clock.in_flight.fetch_add(1, AcqRel);
                game.cost.time(Part::Commit, || cb.commit());
            });
            if measured {
                let ms = begin.elapsed().as_secs_f32() * 1e3;
                cpu[place].push(costs.push(&game.cost, ms));
                allocs.push((system::allocations() - before) as f32);
                frames += 1;
                busy += system::cpu_seconds() - used;
                let w = system::work();
                spent.instructions += w.instructions - work.instructions;
                spent.cycles += w.cycles - work.cycles;
                spent.fast_cycles += w.fast_cycles - work.fast_cycles;
            }
        }
    }
    while clock.in_flight.load(Acquire) > 0 {
        gpu.poll();
        std::thread::sleep(Duration::from_millis(1));
    }

    let gpu = std::mem::take(&mut *times.lock().unwrap());
    Result { total, gpu, cpu, costs, allocs: allocs.summary(), busy, spent, frames }
}

fn print(args: &Args, game: &Game, r: &Result, load_s: f32) {
    let on_gpu = |place: Option<usize>| gather(r.gpu.iter().filter(|g| place.is_none_or(|z| z == g.0)).map(|g| &g.1));
    // Хребет, лес и деревня есть только в свободном спуске.
    let zones: &[Text] = if args.level.unwrap_or_default() == LevelId::Free { &ZONES } else { &[] };
    let (total, spent, busy) = (r.total, r.spent, r.busy);
    let st = game.stats();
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
    let n = r.frames.max(1) as f64;
    both!(print!, "CPU, все потоки: {:.2} мс на кадр", "CPU, all threads: {:.2} ms per frame", busy * 1e3 / n);
    // Счётчики процессора отдаёт только macOS.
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
    both!(println!, "память: пик {peak:.0} МБ, сейчас {now:.0} МБ", "memory: peak {peak:.0} MB, now {now:.0} MB");
    let names = gfx::PASS_NAMES.iter().zip(&st.passes).filter(|p| *p.1 > 0.0);
    both!(println!, "последний кадр по проходам, мс: {}", "last frame by pass, ms: {}", names.map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(", "));
}
