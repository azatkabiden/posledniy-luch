//! «Последний луч»: точка входа. Режимы описаны в `args::HELP`.
mod args;
mod director;
mod game;
mod headless;
mod host;
mod icon;
mod input;
mod pad;
mod paths;
mod photo;
mod session;
mod stats;
mod system;

use args::{Args, Mode};
use game::{Game, Progress};
use std::sync::{Arc, mpsc};

#[global_allocator]
static ALLOC: system::Counting = system::Counting;

fn main() {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{}", args::HELP);
            std::process::exit(2);
        }
    };
    match &args.mode {
        Mode::Help => print!("{}", args::HELP),
        Mode::Icon { out } => std::fs::write(out, icon::icns()).expect("не записать иконку"),
        Mode::Play => play(&args),
        Mode::Shot { out, at, ui } => headless::shot(&gpu::Gpu::new(), &args, out, *at, *ui),
        Mode::Film { dir, from, to, fps } => headless::film(&gpu::Gpu::new(), &args, dir, *from, *to, *fps),
        Mode::Bench { seconds } => headless::bench(&gpu::Gpu::new(), &args, *seconds),
    }
}

fn play(args: &Args) {
    let gpu = gpu::Gpu::new();
    let paths = paths::Paths::find();
    let mut settings = paths.load_settings();
    if let Some(q) = args.quality {
        settings.quality = q;
    }
    // Мир собирается в фоне, окно с названием появляется сразу.
    let progress = Arc::new(Progress::default());
    let (tx, rx) = mpsc::channel();
    let (g, cache, p, mute) = (gpu.clone(), paths.cache(), progress.clone(), args.mute);
    std::thread::Builder::new()
        .name("загрузка".into())
        .spawn(move || {
            let _ = tx.send(Game::load(&g, &cache, &settings, (1920, 1200), mute, &p));
        })
        .expect("поток загрузки");
    let mut session = session::Session::new(&gpu, paths, settings, (rx, progress));
    session.auto = args.auto;
    host::run(gpu, session, args);
}
