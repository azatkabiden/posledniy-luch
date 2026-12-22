//! Проверка без окна: снимок, последовательность кадров и замер. Райдера ведёт автопилот.
use crate::{
    args::{Args, At},
    game::{Game, Progress},
    paths::Paths,
    session::Session,
    stats::{self, GpuClock, Series, Summary},
    system,
};
use block2::RcBlock;
use core3d::{glam::vec2, rig::Bone};
use gpu::{Gpu, Texture, mtl::*};
use objc2::{rc::autoreleasepool, runtime::ProtocolObject};
use std::{
    path::Path,
    ptr::NonNull,
    sync::{Arc, Mutex, atomic::Ordering::*, mpsc},
    time::{Duration, Instant},
};
use ui::{RideInfo, Screen, Settings, Ui};

const DT: f32 = 1.0 / 60.0;
/// Столько секунд перед снимком рисуется вхолостую: наполняются след, частицы и временное накопление.
const WARM: f32 = 3.0;
/// Дольше спуск не бывает: предохранитель от застрявшего автопилота.
const LIMIT: f32 = 900.0;

fn load(gpu: &Gpu, args: &Args) -> (Game, Settings) {
    let t = Instant::now();
    let settings = Settings { quality: args.quality.unwrap_or(Settings::default().quality), seen: 255, ..Settings::default() };
    let g = Game::load(gpu, &Paths::find().cache(), &settings, args.size, true, &Progress::default());
    eprintln!("загрузка: {:.2} с", t.elapsed().as_secs_f32());
    (g, settings)
}

/// Секунда автопилота, на которой он проходит точку. Физика детерминирована, поэтому спуск можно повторить.
fn find(g: &mut Game, at: At) -> f32 {
    let p = match at {
        At::Seconds(s) => return s,
        At::Progress(p) => p,
    };
    g.to_top();
    let mut t = 0.0;
    while g.progress() < p && !g.at_finish() && t < LIMIT {
        g.autopilot(DT);
        t += DT;
    }
    if g.progress() < p - 0.01 && !g.at_finish() {
        eprintln!("автопилот не доехал до {p}: остановился на {:.3}", g.progress());
    }
    t
}
fn skip_to(g: &mut Game, t: f32) {
    g.to_top();
    for _ in 0..(t.max(0.0) / DT).round() as u32 {
        g.autopilot(DT);
    }
    g.reset_fx();
}

fn target(gpu: &Gpu, (w, h): (usize, usize)) -> Texture {
    gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false)
}
fn draw(gpu: &Gpu, f: impl FnOnce(&gpu::CommandBuffer)) {
    autoreleasepool(|_| {
        let cb = gpu.queue.commandBuffer().unwrap();
        f(&cb);
        cb.commit();
        cb.waitUntilCompleted();
        if let Some(e) = cb.error() {
            panic!("GPU: {}", e.localizedDescription());
        }
    });
}
fn save(gpu: &Gpu, t: &Texture, path: &Path) {
    core3d::image::save_rgba8(path, t.width() as u32, t.height() as u32, &gpu.read_rgba8(t)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

struct Runner<'a> {
    gpu: &'a Gpu,
    game: Game,
    tod: Option<f32>,
    first: bool,
}
impl Runner<'_> {
    fn frame(&mut self, dt: f32, t: &Texture) {
        self.game.autopilot(dt);
        let mut v = *self.game.state();
        v.tod = self.tod.unwrap_or(v.tod);
        v.camera.cut |= std::mem::take(&mut self.first);
        draw(self.gpu, |cb| self.game.render(cb, &v, None, t));
    }
}

pub fn shot(gpu: &Gpu, args: &Args, out: &Path, at: At, screen: Option<Screen>) {
    let (mut game, settings) = load(gpu, args);
    let t = target(gpu, args.size);
    if let Some(s) = screen {
        return shot_ui(gpu, args, out, at, s, game, settings, &t);
    }
    let when = find(&mut game, at);
    skip_to(&mut game, when - WARM);
    let mut r = Runner { gpu, game, tod: args.tod, first: true };
    for _ in 0..(when.min(WARM) / DT).round().max(12.0) as u32 {
        r.frame(DT, &t);
    }
    save(gpu, &t, out);
    let (g, s) = (&r.game, r.game.state());
    let p = s.pose.pos(Bone::Board);
    println!(
        "{}: {when:.1} с, путь {:.3}, x {:.0} z {:.0}, tod {:.2}, {:.1} м/с, GPU {:.2} мс",
        out.display(),
        g.progress(),
        p.x,
        p.z,
        args.tod.unwrap_or(s.tod),
        s.velocity.length(),
        g.stats().gpu_ms
    );
}

/// Экран меню над настоящей игрой: тем же кодом, что в окне.
#[allow(clippy::too_many_arguments)]
fn shot_ui(gpu: &Gpu, args: &Args, out: &Path, at: At, screen: Screen, mut game: Game, settings: Settings, t: &Texture) {
    if !matches!(screen, Screen::Title | Screen::Loading) {
        let when = find(&mut game, if screen == Screen::Finish { At::Progress(1.0) } else { at });
        skip_to(&mut game, when);
        if screen == Screen::Finish {
            (0..600).for_each(|_| game.wait(DT));
        }
    }
    let (tx, rx) = mpsc::channel();
    // Настройки снимка не должны попасть в настройки игрока.
    let paths = Paths { root: std::env::temp_dir().join("luch-shot") };
    let mut s = Session::new(gpu, paths, Settings { seen: 0, ..settings }, (rx, Arc::default()));
    s.resize(args.size.0, args.size.1, args.scale);
    if screen != Screen::Loading {
        let _ = tx.send(game);
        s.tick(DT);
        s.stage(screen);
    }
    for _ in 0..150 {
        s.touch();
        s.tick(DT);
        draw(gpu, |cb| s.render(gpu, cb, t));
    }
    save(gpu, t, out);
}

pub fn film(gpu: &Gpu, args: &Args, dir: &Path, from: At, to: At, fps: f32) {
    let (mut game, _) = load(gpu, args);
    let (a, b) = (find(&mut game, from), find(&mut game, to));
    skip_to(&mut game, a - WARM);
    let t = target(gpu, args.size);
    let mut r = Runner { gpu, game, tod: args.tod, first: true };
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
    println!("{}: {count} кадров, {a:.1}..{b:.1} с спуска", dir.display());
}

const ZONES: [&str; 3] = ["хребет", "лес", "деревня"];
fn zone(z: f32) -> usize {
    if z < 1100.0 { 0 } else { 1 + (z >= 2500.0) as usize }
}

/// Замер по всей трассе: двенадцать равных отрезков, между ними физика проматывается без рисования.
/// Кадры подаются с частотой 120 Гц, как в игре: без пауз GPU разгоняется и показывает не те числа.
pub fn bench(gpu: &Gpu, args: &Args, seconds: f32) {
    const PARTS: u32 = 12;
    const STEP: f32 = 1.0 / 120.0;
    /// Первые кадры отрезка: перестраиваются тени и история, в игре такого не бывает.
    const SETTLE: u32 = 24;
    let started = Instant::now();
    let (mut game, settings) = load(gpu, args);
    let load_s = started.elapsed().as_secs_f32();
    let total = find(&mut game, At::Progress(1.0));
    let t = target(gpu, args.size);
    let mut ui = Ui::new(gpu, settings);
    ui.menu.open(Screen::Ride);

    ui.set_places(game.world().landmarks.iter().map(|l| l.name));
    ui.frame(0.0, vec2(args.size.0 as f32, args.size.1 as f32), args.scale);
    while ui.warm() {}

    let clock = GpuClock::shared();
    let times = Arc::new(Mutex::new(Vec::<(usize, f32)>::with_capacity(500_000)));
    let mut cpu: [Series; 3] = std::array::from_fn(|_| Series::new(200_000));
    let (mut allocs, mut frames, mut busy) = (Series::new(200_000), 0u32, 0.0);
    let per = ((seconds / PARTS as f32 / STEP) as u32).max(30);
    game.to_top();
    let mut now = 0.0;
    for part in 0..PARTS {
        // Последний отрезок заканчивается у самого финиша.
        let start = (total - per as f32 * STEP).max(0.0) * part as f32 / (PARTS - 1) as f32;
        while now < start {
            game.autopilot(DT);
            now += DT;
        }
        game.reset_fx();
        let mut next = Instant::now();
        for i in 0..per + SETTLE {
            let measured = i >= SETTLE;
            while clock.in_flight.load(Acquire) >= gpu::FRAMES_IN_FLIGHT {
                std::thread::sleep(Duration::from_micros(100));
            }
            next = (next + Duration::from_secs_f32(STEP)).max(Instant::now());
            std::thread::sleep(next.saturating_duration_since(Instant::now()));

            let (begin, before, used) = (Instant::now(), system::allocations(), system::cpu_seconds());
            game.autopilot(STEP);
            now += STEP;
            let mut v = *game.state();
            v.camera.cut |= i == 0;
            let pos = v.pose.pos(Bone::Board);
            let place = zone(pos.z);
            let info = RideInfo { pos, speed: v.velocity.length(), ..Default::default() };
            ui.hud.ride(STEP, &info, &game.world().landmarks, &mut ui.menu.settings.seen);
            ui.frame(STEP, vec2(args.size.0 as f32, args.size.1 as f32), args.scale);
            autoreleasepool(|_| {
                let cb = gpu.queue.commandBuffer().unwrap();
                game.render(&cb, &v, Some(&mut ui), &t);
                let (c, times) = (clock.clone(), times.clone());
                let done = RcBlock::new(move |cb: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
                    let cb = unsafe { cb.as_ref() };
                    let ms = ((cb.GPUEndTime() - cb.GPUStartTime()) * 1e3) as f32;
                    if measured {
                        times.lock().unwrap().push((place, ms));
                    }
                    c.finished(ms);
                });
                unsafe { cb.addCompletedHandler(RcBlock::as_ptr(&done).cast()) };
                clock.in_flight.fetch_add(1, AcqRel);
                cb.commit();
            });
            if measured {
                cpu[place].push(begin.elapsed().as_secs_f32() * 1e3);
                allocs.push((system::allocations() - before) as f32);
                frames += 1;
                busy += system::cpu_seconds() - used;
            }
        }
    }
    while clock.in_flight.load(Acquire) > 0 {
        std::thread::sleep(Duration::from_millis(1));
    }

    let gpu_times = times.lock().unwrap();
    let on_gpu = |place: Option<usize>| -> Summary {
        let mut s = Series::new(gpu_times.len().max(1));
        gpu_times.iter().filter(|g| place.is_none_or(|z| z == g.0)).for_each(|g| s.push(g.1));
        s.summary()
    };
    let mut all = Series::new(600_000);
    cpu.iter().for_each(|s| s.values().iter().for_each(|v| all.push(*v)));
    let st = game.stats();
    println!("{}×{} (рендер {}×{}), спуск {total:.0} с, загрузка {load_s:.2} с", args.size.0, args.size.1, st.render_size.0, st.render_size.1);
    println!("{}", stats::HEADER);
    println!("{}", stats::row("GPU", &on_gpu(None)));
    for (i, z) in ZONES.iter().enumerate() {
        println!("{}", stats::row(&format!("  {z}"), &on_gpu(Some(i))));
    }
    println!("{}", stats::row("CPU, главный поток", &all.summary()));
    for (i, z) in ZONES.iter().enumerate() {
        println!("{}", stats::row(&format!("  {z}"), &cpu[i].summary()));
    }
    println!("CPU, все потоки: {:.2} мс на кадр", busy * 1e3 / frames.max(1) as f64);
    let a = allocs.summary();
    println!("выделений памяти в кадре: медиана {:.0}, p99 {:.0}, максимум {:.0}", a.median, a.p99, a.max);
    let (peak, now) = system::memory_mb();
    println!("память: пик {peak:.0} МБ, сейчас {now:.0} МБ");
    let names = gfx::PASS_NAMES.iter().zip(&st.passes).filter(|p| *p.1 > 0.0);
    println!("последний кадр по проходам, мс: {}", names.map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(", "));
}
