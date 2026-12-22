//! Мир, физика, рендер, эффекты и звук вместе. Остальное приложение видит только это.
use crate::input::Drive;
use core3d::{atmosphere::smooth, frame::FrameState, scene::World};
use fx::Fx;
use gfx::{RenderConfig, Renderer, RendererAssets};
use gpu::{CommandBuffer, Gpu, SceneEffects, Texture};
use sim::{Autopilot, Input, Sim};
use std::{path::Path, sync::Mutex, time::Instant};
use ui::{Action, Item, Quality, Settings, Ui};

/// Ход загрузки. Крейты о своём ходе не сообщают, поэтому внутри этапа полоса ползёт по времени, замедляясь.
pub struct Progress(Mutex<(f32, f32, Instant)>);
impl Default for Progress {
    fn default() -> Self {
        Self(Mutex::new((0.0, 0.3, Instant::now())))
    }
}
impl Progress {
    /// Этап завершён: общая доля и доля, к которой ползти дальше.
    fn step(&self, done: f32, next: f32) {
        *self.0.lock().unwrap() = (done, next, Instant::now());
    }
    pub fn get(&self) -> f32 {
        let (a, b, since) = *self.0.lock().unwrap();
        a + (b - a) * 0.9 * (1.0 - (-since.elapsed().as_secs_f32() / 2.5).exp())
    }
}

pub struct Game {
    world: World,
    sim: Sim,
    auto: Autopilot,
    renderer: Renderer,
    fx: Fx,
    audio: Option<audio::Audio>,
    state: FrameState,
    /// Оттолкнуться после «Спуститься»: сам райдер на вершине стоит.
    push: f32,
    paused: bool,
}
// Собирается в потоке загрузки и ровно один раз переезжает в главный. Объекты Metal это допускают.
unsafe impl Send for Game {}

struct Moved<T>(T);
unsafe impl<T> Send for Moved<T> {}
impl<T> Moved<T> {
    fn take(self) -> T {
        self.0
    }
}

fn config(q: Quality) -> RenderConfig {
    RenderConfig::preset(match q {
        Quality::Quiet => gfx::Quality::Quiet,
        Quality::Balanced => gfx::Quality::Balanced,
        Quality::Beautiful => gfx::Quality::Beautiful,
    })
}

const PUSH: f32 = 1.6;

impl Game {
    pub fn load(gpu: &Gpu, cache: &Path, settings: &Settings, out: (usize, usize), mute: bool, progress: &Progress) -> Self {
        let (world, assets) = std::thread::scope(|s| {
            let w = s.spawn(|| world::load(cache));
            let a = s.spawn(|| assets(cache));
            let w = w.join().expect("мир");
            progress.step(0.35, 0.6);
            (w, a.join().expect("модели"))
        });
        progress.step(0.6, 0.97);
        // Шейдеры рендера и эффектов собираются одновременно: это самая долгая часть запуска с готовым кешем.
        let (mut renderer, fx) = std::thread::scope(|s| {
            let world = &world;
            let r = s.spawn(move || Moved(Renderer::new(gpu, world, assets, config(settings.quality))));
            let f = Fx::new(gpu, world);
            (r.join().expect("рендер").take(), f)
        });
        renderer.resize(out.0, out.1);
        let audio = if mute { None } else { audio::Audio::new(&world) };
        let mut sim = Sim::new(&world);
        let state = sim.update(&world, &Input::default(), 1.0 / 60.0);
        let mut g = Self { auto: Autopilot::new(&world), world, sim, renderer, fx, audio, state, push: 0.0, paused: false };
        g.apply(settings, false);
        g
    }

    pub fn world(&self) -> &World {
        &self.world
    }
    pub fn state(&self) -> &FrameState {
        &self.state
    }
    pub fn progress(&self) -> f32 {
        self.sim.progress(&self.world)
    }
    pub fn stats(&self) -> gfx::Stats {
        self.renderer.stats()
    }
    /// Доехал до костра и остановился.
    pub fn at_finish(&self) -> bool {
        self.sim.finished()
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        self.renderer.resize(w, h);
    }
    pub fn apply(&mut self, s: &Settings, quality: bool) {
        if quality {
            let target_ms = self.renderer.config.target_ms;
            self.renderer.set_config(RenderConfig { target_ms, ..config(s.quality) });
        }
        self.fx.quality = if s.quality == Quality::Quiet { 0.5 } else { 1.0 };
        if let Some(a) = &mut self.audio {
            let v = |n: u8| n as f32 / 10.0;
            a.set_volumes(v(s.master), v(s.music), v(s.effects));
        }
    }
    /// Сколько GPU можно тратить на кадр, мс: под это рендер подстраивает разрешение. 0 оставляет его постоянным.
    pub fn budget(&mut self, target_ms: f32) {
        let c = self.renderer.config;
        if c.target_ms != target_ms {
            self.renderer.set_config(RenderConfig { target_ms, ..c });
        }
    }
    pub fn sound(&mut self, a: Action) {
        use audio::UiSound::*;
        let Some(out) = &mut self.audio else { return };
        out.ui(match a {
            Action::Moved => Move,
            Action::Changed(Item::Master | Item::Music | Item::Effects) => Tick,
            Action::Changed(_) | Action::Descend | Action::ToTop | Action::EnterPhoto | Action::Quit => Select,
            Action::Resume | Action::LeavePhoto => Close,
            Action::Opened => Open,
        });
    }
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
            self.paused = paused;
            if let Some(a) = &mut self.audio {
                a.set_paused(paused);
            }
        }
    }

    fn step(&mut self, input: &Input, dt: f32) {
        self.state = self.sim.update(&self.world, input, dt);
        if let Some(a) = &mut self.audio {
            a.update(&self.state, &self.world);
        }
    }
    pub fn launch(&mut self) {
        self.push = PUSH;
    }
    pub fn ride(&mut self, d: &Drive, dt: f32) {
        self.push = if self.sim.parked() { self.push - dt } else { 0.0 };
        let pitch = if self.push > 0.0 { d.pitch.max(smooth((PUSH - self.push) * 3.0)) } else { d.pitch };
        self.step(&Input { steer: d.steer, pitch, jump: d.jump, grab: d.grab, look: d.look }, dt);
    }
    /// Райдер стоит, а мир вокруг живёт.
    pub fn wait(&mut self, dt: f32) {
        self.step(&Input::default(), dt);
    }
    /// Вернуться на маршрут рядом с тем местом, где остановился.
    pub fn respawn(&mut self) {
        // Чуть выше по склону: место, где застрял, остаётся впереди и видно.
        let at = (self.progress() - 0.004).max(0.0);
        self.sim.teleport(&self.world, at, 5.0);
        self.fx.reset();
    }
    pub fn to_top(&mut self) {
        self.sim.respawn(&self.world);
        self.auto = Autopilot::new(&self.world);
        self.fx.reset();
    }
    /// Кадр автопилота.
    pub fn autopilot(&mut self, dt: f32) {
        let input = self.auto.input(&self.world, &self.state);
        self.step(&input, dt);
    }
    pub fn reset_fx(&mut self) {
        self.fx.reset();
    }

    /// `view` это состояние кадра, возможно, с другой камерой.
    pub fn render(&mut self, cb: &CommandBuffer, view: &FrameState, ui: Option<&mut Ui>, target: &Texture) {
        let fx: &mut dyn SceneEffects = &mut self.fx;
        match ui {
            Some(ui) => self.renderer.render(cb, view, Some(fx), Some(&mut |e| ui.draw(e)), target),
            None => self.renderer.render(cb, view, Some(fx), None, target),
        }
    }
}

fn assets(_cache: &Path) -> RendererAssets {
    std::thread::scope(|s| {
        let rider = s.spawn(models::rider);
        let shadow = s.spawn(models::rider_lod1);
        let trees: Vec<_> = (0..core3d::scene::TREE_VARIANTS as u8).map(|v| s.spawn(move || (0..3).map(|l| models::tree(v, l)).collect())).collect();
        let props: Vec<_> = models::PROP_KINDS.map(|k| s.spawn(move || (k, (0..2).map(|l| models::prop(k, l)).collect()))).into_iter().collect();
        let atlas = models::needle_atlas();
        RendererAssets {
            rider: rider.join().unwrap(),
            rider_shadow: shadow.join().unwrap(),
            trees: trees.into_iter().map(|t| t.join().unwrap()).collect(),
            needles: gfx::Image { w: atlas.w as usize, h: atlas.h as usize, mips: atlas.mips as usize, rgba: atlas.rgba },
            props: props.into_iter().map(|p| p.join().unwrap()).collect(),
            bulb: models::bulb(),
        }
    })
}
