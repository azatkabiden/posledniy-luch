//! "Last Light": the entry point. The modes are described in `args::HELP`.
// The game is started with a double click: an extra black console window on Windows is of no use.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(metal), allow(unused_unsafe))]
mod ahead;
mod args;
mod director;
mod forks;
mod game;
mod ghost;
mod headless;
#[cfg(metal)]
mod host;
#[cfg(not(metal))]
#[path = "desktop/host.rs"]
mod host;
mod icon;
mod input;
mod moves;
mod notice;
#[cfg(metal)]
mod pad;
#[cfg(not(metal))]
#[path = "desktop/pad.rs"]
mod pad;
mod paths;
mod photo;
mod rewind;
mod rumble;
mod session;
mod stats;
mod system;

use args::{Args, Mode};
use core3d::{lang::Lang, ride::Ride};
use game::{Game, Progress};
use std::sync::{Arc, mpsc};

#[global_allocator]
static ALLOC: system::Counting = system::Counting;

fn main() {
    system::console();
    core3d::lang::set(language());
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{}", args::HELP.get());
            std::process::exit(2);
        }
    };
    match &args.mode {
        Mode::Help => print!("{}", args::HELP.get()),
        Mode::Icon { out } => std::fs::write(out, icon::file(out)).expect("cannot write the icon"),
        Mode::Play => play(&args),
        Mode::Shot { out, at, ui } => headless::shot(&gpu::Gpu::new(), &args, out, *at, *ui),
        Mode::Film { dir, from, to, fps, ui } => headless::film(&gpu::Gpu::new(), &args, dir, *from, *to, *fps, *ui),
        Mode::Bench { seconds, all, check } => headless::bench(&gpu::Gpu::new(), &args, *seconds, *all, *check),
        Mode::Words => headless::words(&gpu::Gpu::new(), &args),
    }
}

/// The language is needed even before the options are parsed: both the errors and the help are in it.
fn language() -> Lang {
    let keys: Vec<String> = std::env::args().skip(1).collect();
    let asked = keys.iter().position(|k| k == "--lang").and_then(|i| Lang::from_tag(keys.get(i + 1)?));
    // Shots and measurements must not depend on whose computer this is.
    let bare = keys.iter().any(|k| matches!(k.as_str(), "--shot" | "--film" | "--bench" | "--words" | "--icon"));
    asked.unwrap_or_else(|| if bare { Lang::default() } else { paths::Paths::find().load_settings().lang })
}

fn play(args: &Args) {
    // Without a console window a crashed game would vanish silently.
    #[cfg(not(metal))]
    std::panic::set_hook(Box::new(|i| gpu::fail(&core3d::both!(format!, "Игра остановилась из-за ошибки:\n{i}", "The game stopped because of an error:\n{i}"))));
    let gpu = gpu::Gpu::new();
    let paths = paths::Paths::find();
    let mut settings = paths.load_settings();
    settings.lang = core3d::lang::now();
    if let Some(q) = args.quality {
        settings.quality = q;
    } else if !paths.settled() && gpu.weak() {
        // First launch on an integrated graphics card: smooth and simpler is better. The settings can bring
        // it back.
        settings.quality = ui::Quality::Quiet;
    }
    // The world is assembled in the background, and the window with the title appears at once.
    let progress = Arc::new(Progress::default());
    let (tx, rx) = mpsc::channel();
    let (g, cache, p, mute) = (gpu.clone(), paths.cache(), progress.clone(), args.mute);
    // Starts right where "Continue" leads.
    let story = quest::Progress::load(&paths.progress());
    settings.mode = args.way.unwrap_or(settings.mode);
    let who = args.rider.unwrap_or(story.character);
    let id = args.level.or(settings.aside.filter(|l| story.is_open(*l))).unwrap_or_else(|| story.current());
    let ride = Ride { mode: settings.mode, conditions: args.conditions, ..Ride::new(id, who) };
    std::thread::Builder::new()
        .name("loading".into())
        .stack_size(16 << 20)
        .spawn(move || {
            let _ = tx.send(Game::load(&g, &cache, &settings, ride, (1920, 1200), mute, &p));
            Game::fill_cache(cache);
        })
        .expect("loading thread");
    let mut session = session::Session::new(&gpu, paths, settings, (rx, progress));
    (session.auto, session.conditions, session.date) = (args.auto, args.conditions, args.day);
    session.ui.menu.story.character = who;
    session.ui.menu.asked = args.level;
    host::run(gpu, session, args);
}
