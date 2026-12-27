//! «Последний луч»: точка входа. Режимы описаны в `args::HELP`.
// Игра запускается двойным щелчком: лишнее чёрное окно консоли на Windows ни к чему.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(metal), allow(unused_unsafe))]
mod args;
mod director;
mod game;
mod headless;
#[cfg(metal)]
mod host;
#[cfg(not(metal))]
#[path = "desktop/host.rs"]
mod host;
mod icon;
mod input;
mod moves;
#[cfg(metal)]
mod pad;
#[cfg(not(metal))]
#[path = "desktop/pad.rs"]
mod pad;
mod paths;
mod photo;
mod rumble;
mod session;
mod stats;
mod system;

use args::{Args, Mode};
use core3d::level::LevelId;
use game::{Game, Progress};
use std::sync::{Arc, mpsc};

#[global_allocator]
static ALLOC: system::Counting = system::Counting;

fn main() {
    system::console();
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{}", args::HELP);
            std::process::exit(2);
        }
    };
    match &args.mode {
        Mode::Help => print!("{}", args::HELP),
        Mode::Icon { out } => std::fs::write(out, icon::file(out)).expect("не записать иконку"),
        Mode::Play => play(&args),
        Mode::Shot { out, at, ui } => headless::shot(&gpu::Gpu::new(), &args, out, *at, *ui),
        Mode::Film { dir, from, to, fps, ui } => headless::film(&gpu::Gpu::new(), &args, dir, *from, *to, *fps, *ui),
        Mode::Bench { seconds, all, check } => headless::bench(&gpu::Gpu::new(), &args, *seconds, *all, *check),
    }
}

fn play(args: &Args) {
    // Без окна консоли упавшая игра исчезла бы молча.
    #[cfg(not(metal))]
    std::panic::set_hook(Box::new(|i| gpu::fail(&format!("Игра остановилась из-за ошибки:\n{i}"))));
    let gpu = gpu::Gpu::new();
    let paths = paths::Paths::find();
    let mut settings = paths.load_settings();
    if let Some(q) = args.quality {
        settings.quality = q;
    } else if !paths.settled() && gpu.weak() {
        // Первый запуск на встроенной видеокарте: лучше ровно и попроще. В настройках можно вернуть.
        settings.quality = ui::Quality::Quiet;
    }
    // Мир собирается в фоне, окно с названием появляется сразу.
    let progress = Arc::new(Progress::default());
    let (tx, rx) = mpsc::channel();
    let (g, cache, p, mute) = (gpu.clone(), paths.cache(), progress.clone(), args.mute);
    // Старт сразу там, куда ведёт «Продолжить».
    let story = quest::Progress::load(&paths.progress());
    let who = args.rider.unwrap_or(story.character);
    let id = args.level.unwrap_or(if settings.free { LevelId::Free } else { story.current() });
    std::thread::Builder::new()
        .name("загрузка".into())
        .stack_size(16 << 20)
        .spawn(move || {
            let _ = tx.send(Game::load(&g, &cache, &settings, id, who, (1920, 1200), mute, &p));
            Game::fill_cache(cache);
        })
        .expect("поток загрузки");
    let mut session = session::Session::new(&gpu, paths, settings, (rx, progress));
    session.auto = args.auto;
    session.ui.menu.story.character = who;
    session.ui.menu.asked = args.level;
    host::run(gpu, session, args);
}
