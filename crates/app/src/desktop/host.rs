//! The window on Windows, Linux and Intel Macs: feeding frames, keyboard, mouse.
use crate::{
    args::Args,
    input::key,
    pad::PadReader,
    session::{Command, Pace, Session},
    stats::{self, Cost, Costs, GpuClock, Part, Series},
    system,
};
use core3d::{
    both,
    glam::{Vec2, vec2},
    lang::{GAME, tr},
};
use gpu::{FRAMES_IN_FLIGHT, Gpu, Screen};
use std::{
    sync::{Arc, atomic::Ordering::*},
    time::{Duration, Instant},
};
use ui::Pointer;
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId},
};

/// A key by its place on the keyboard, not by its letter: WASD works in the Russian layout too.
fn code(k: PhysicalKey) -> Option<u16> {
    let PhysicalKey::Code(k) = k else { return None };
    Some(match k {
        KeyCode::KeyA => key::A,
        KeyCode::KeyS => key::S,
        KeyCode::KeyD => key::D,
        KeyCode::KeyF => key::F,
        KeyCode::KeyQ => key::Q,
        KeyCode::KeyW => key::W,
        KeyCode::KeyE => key::E,
        KeyCode::KeyR => key::R,
        KeyCode::Enter => key::ENTER,
        KeyCode::NumpadEnter => key::ENTER2,
        KeyCode::Tab => key::TAB,
        KeyCode::Space => key::SPACE,
        KeyCode::Escape => key::ESC,
        KeyCode::ArrowLeft => key::LEFT,
        KeyCode::ArrowRight => key::RIGHT,
        KeyCode::ArrowDown => key::DOWN,
        KeyCode::ArrowUp => key::UP,
        _ => return None,
    })
}

struct Shown {
    window: Arc<Window>,
    screen: Screen,
}

struct Host {
    gpu: Gpu,
    session: Session,
    pad: PadReader,
    shown: Option<Shown>,
    clock: Arc<GpuClock>,
    windowed: Option<(usize, usize)>,
    cursor: Vec2,
    dragging: bool,
    alt: bool,
    captured: bool,
    focused: bool,
    hidden: bool,
    /// The frame clock and the real time of the previous frame.
    clock_at: f64,
    born: Instant,
    /// When to draw the next frame if the rate is below that of the screen.
    due: Instant,
    mains: bool,
    check_power: f32,
    refresh: f32,
    times: [Series; 3],
    costs: Costs,
    ready: Option<f32>,
    print: bool,
    exit_after: Option<f32>,
    script: Vec<(f32, u16, bool)>,
    played: f32,
}

impl Host {
    fn open(&mut self, l: &ActiveEventLoop) {
        let full = self.windowed.is_none() && self.session.ui.menu.settings.fullscreen;
        let mut a = Window::default_attributes().with_title(GAME.get()).with_min_inner_size(LogicalSize::new(640.0, 480.0));
        a = match (self.windowed, l.primary_monitor()) {
            (Some((w, h)), _) => a.with_inner_size(PhysicalSize::new(w as u32, h as u32)),
            (None, Some(m)) => {
                let (w, h) = (m.size().width as f64, m.size().height as f64);
                let w = (w * 0.84).min(h * 0.80 * 1.6);
                a.with_inner_size(PhysicalSize::new(w.round(), (w / 1.6).round()))
            }
            (None, None) => a.with_inner_size(LogicalSize::new(1280.0, 800.0)),
        };
        if full {
            a = a.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        if !cfg!(target_os = "macos") {
            a = a.with_window_icon(Icon::from_rgba(crate::icon::draw(128), 128, 128).ok());
        }
        #[cfg(target_os = "linux")]
        {
            use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11};
            // The desktop finds the icon in the .desktop file by this name.
            a = WindowAttributesExtWayland::with_name(a, "posledniy-luch", "luch");
            a = WindowAttributesExtX11::with_name(a, "posledniy-luch", "luch");
        }
        let window = Arc::new(l.create_window(a).unwrap_or_else(|e| gpu::fail(&both!(format!, "Не получилось открыть окно: {e}", "Could not open a window: {e}"))));
        let s = window.inner_size();
        let screen = Screen::new(&self.gpu, window.clone(), s.width as usize, s.height as usize);
        self.shown = Some(Shown { window, screen });
        self.session.reduce_motion(system::reduce_motion());
        self.resize();
    }
    fn resize(&mut self) {
        let Some(s) = &mut self.shown else { return };
        let (size, scale) = (s.window.inner_size(), s.window.scale_factor());
        self.hidden = size.width == 0 || size.height == 0;
        if self.hidden {
            return;
        }
        self.refresh = s.window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map_or(60.0, |r| r as f32 / 1000.0);
        s.screen.resize(size.width as usize, size.height as usize);
        self.session.resize(size.width as usize, size.height as usize, scale as f32);
    }
    fn toggle_fullscreen(&mut self) {
        let on = !self.session.ui.menu.settings.fullscreen;
        self.fullscreen(on);
        self.session.fullscreen_changed(on);
    }
    fn fullscreen(&self, on: bool) {
        if let Some(s) = &self.shown {
            s.window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
        }
    }
    fn capture_mouse(&mut self, want: bool) {
        let want = want && self.focused;
        let Some(s) = self.shown.as_ref().filter(|_| want != self.captured) else { return };
        self.captured = want;
        s.window.set_cursor_visible(!want);
        if want {
            // The cursor cannot be locked in place everywhere: then at least it does not leave the window.
            let _ = s.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| s.window.set_cursor_grab(CursorGrabMode::Confined));
        } else {
            let _ = s.window.set_cursor_grab(CursorGrabMode::None);
            let size = s.window.inner_size();
            let _ = s.window.set_cursor_position(PhysicalPosition::new(size.width / 2, size.height / 2));
        }
    }

    /// The time step. Frames are shown at even intervals, while the game wakes up slightly earlier or later:
    /// if the step looks like a whole number of screen frames, the exact value is taken, or the motion would
    /// tremble.
    fn step(&mut self) -> f32 {
        let now = self.born.elapsed().as_secs_f64();
        let raw = now - self.clock_at;
        let hz = self.refresh as f64;
        let n = (raw * hz).round();
        let dt = if (1.0..=6.0).contains(&n) && (raw * hz - n).abs() < 0.4 { n / hz } else { raw };
        self.clock_at += dt;
        dt as f32
    }

    fn frame(&mut self, l: &ActiveEventLoop) {
        let begin = Instant::now();
        self.gpu.poll();
        let dt = self.step();
        if let Some(g) = &mut self.session.game {
            g.cost = Cost::default();
            self.played += dt;
            self.ready.get_or_insert_with(|| self.born.elapsed().as_secs_f32());
        }
        let step = dt.clamp(0.0, 0.05);
        while self.script.first().is_some_and(|k| k.0 <= self.played) {
            let (_, code, down) = self.script.remove(0);
            self.session.key(code, down, false);
        }
        let mut pad = self.pad.read(dt);
        // Linux and Windows report buttons to a window in the background too: they belong to another program.
        if !self.focused {
            pad = crate::input::Pad { connected: pad.connected, ..Default::default() };
        }
        self.session.pad(pad, step);
        let draw = self.session.tick(step);
        let feel = self.session.game.as_ref().filter(|_| self.session.ui.menu.screen() == ui::Screen::Ride).map(|g| (g.state(), g.actors().rumble));
        self.pad.feel(feel, step);
        let riding = self.session.captures_mouse();
        self.capture_mouse(riding);
        for c in std::mem::take(&mut self.session.commands) {
            match c {
                Command::Quit => l.exit(),
                Command::Fullscreen(on) => self.fullscreen(on),
                Command::Rate => {}
                Command::Language => {
                    if let Some(s) = &self.shown {
                        s.window.set_title(GAME.get());
                    }
                }
            }
        }
        if let Some(t) = &mut self.exit_after {
            *t -= dt;
            if *t < 0.0 {
                self.exit_after = None;
                l.exit();
            }
        }

        let room = if self.session.wants_capture() { 2 } else { FRAMES_IN_FLIGHT };
        if !draw || self.clock.in_flight.load(Acquire) >= room {
            self.due = self.due.max(begin + Duration::from_millis(2));
            return;
        }
        let Some(s) = &mut self.shown else { return };
        let opening = Instant::now();
        let Some(d) = s.screen.next() else {
            self.session.touch();
            self.due = begin + Duration::from_millis(8);
            return;
        };
        let (w, h) = (d.texture.width(), d.texture.height());
        if self.session.drawable_mismatch(w, h) {
            self.session.resize(w, h, s.window.scale_factor() as f32);
            self.session.tick(0.0);
        }
        let waited = Instant::now();
        let Some(cb) = self.gpu.queue.commandBuffer() else { return };
        self.session.render(&self.gpu, &cb, &d.texture);
        let closing = Instant::now();
        let c = self.clock.clone();
        gpu::on_done(&cb, move |ms| c.finished(ms));
        if let Some(p) = self.session.shutter.take() {
            crate::photo::save_when_ready(&self.gpu, &cb, p);
        }
        self.clock.in_flight.fetch_add(1, AcqRel);
        s.window.pre_present_notify();
        s.screen.show(&cb, d);

        if self.session.pace() == Pace::Full
            && let Some(g) = &mut self.session.game
        {
            let ms = |d: Duration| d.as_secs_f32() * 1e3;
            g.cost.0[Part::Drawable as usize] = ms(waited - opening);
            g.cost.0[Part::Commit as usize] = ms(closing.elapsed());
            let total = self.costs.push(&g.cost, ms(begin.elapsed()));
            self.times[0].push(total);
            self.times[1].push(self.clock.last_ms());
            self.times[2].push(dt * 1e3);
        }
    }

    /// The frame rate that suits what is on the screen now. `None`: draw with every screen refresh.
    fn interval(&mut self, dt: f32) -> Option<Duration> {
        self.check_power -= dt;
        if self.check_power <= 0.0 {
            self.check_power = 3.0;
            self.mains = system::on_mains();
        }
        let full = match self.session.ui.menu.settings.rate {
            ui::Rate::Auto if self.mains => self.refresh,
            ui::Rate::Auto | ui::Rate::Fps60 => 60.0,
            ui::Rate::Fps120 => 120.0,
        }
        .min(self.refresh);
        if let Some(g) = &mut self.session.game {
            // The margin to the end of the interval is left to the system.
            g.budget((700.0 / full).clamp(4.0, 11.0));
        }
        let rate = match self.session.pace() {
            Pace::Full => full,
            Pace::Calm => 60.0,
            Pace::Idle => 15.0,
        };
        (rate < self.refresh * 0.92).then(|| Duration::from_secs_f32(1.0 / rate))
    }

    fn finish(&mut self) {
        self.capture_mouse(false);
        // Wait for the graphics card, or it will still be reading buffers that are already freed.
        let since = Instant::now();
        while self.clock.in_flight.load(Acquire) > 0 && since.elapsed().as_secs() < 5 {
            self.gpu.poll();
            std::thread::sleep(Duration::from_millis(1));
        }
        crate::photo::wait_all(&self.gpu);
        if self.print {
            both!(println!, "видеокарта: {}", "graphics card: {}", self.gpu.describe());
            println!("{}", stats::HEADER);
            for (n, s) in stats::TIMES.iter().zip(&self.times) {
                println!("{}", stats::row(n.get(), &s.summary()));
            }
            println!("{}", tr("главный поток по частям:", "main thread by part:"));
            self.costs.print();
            if let Some(t) = self.ready {
                both!(println!, "мир готов через {t:.2} с", "world ready in {t:.2} s");
            }
            both!(
                println!,
                "экран: {:?}, {:.0} Гц, кадров нарисовано: {}, GPU работал {:.1} с",
                "screen: {:?}, {:.0} Hz, frames drawn: {}, GPU busy for {:.1} s",
                self.session.ui.menu.screen(),
                self.refresh,
                self.clock.done.load(Relaxed),
                self.clock.total_ms() * 1e-3
            );
            both!(println!, "память: пик {:.0} МБ", "memory: peak {:.0} MB", system::memory_mb().0);
        }
    }
}

impl ApplicationHandler for Host {
    fn resumed(&mut self, l: &ActiveEventLoop) {
        if self.shown.is_none() {
            self.open(l);
        }
    }

    fn window_event(&mut self, l: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let s = &mut self.session;
        match e {
            WindowEvent::CloseRequested => l.exit(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Moved(_) => self.resize(),
            WindowEvent::Focused(on) => {
                self.focused = on;
                if on {
                    s.touch();
                } else {
                    s.blur();
                    self.capture_mouse(false);
                }
            }
            WindowEvent::Occluded(on) => {
                self.hidden = on;
                if on {
                    s.blur();
                    if let Some(g) = &mut s.game {
                        g.set_paused(true);
                    }
                } else {
                    s.touch();
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                self.alt = m.state().alt_key();
                s.held.shift = m.state().shift_key();
                if m.state().super_key() {
                    s.held.release_all();
                }
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                let (down, repeat) = (event.state == ElementState::Pressed, event.repeat);
                let full = matches!(event.physical_key, PhysicalKey::Code(KeyCode::F11)) || self.alt && matches!(event.physical_key, PhysicalKey::Code(KeyCode::Enter));
                if full {
                    if down && !repeat {
                        self.toggle_fullscreen();
                    }
                } else if let Some(c) = code(event.physical_key) {
                    s.key(c, down, repeat);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = vec2(position.x as f32, position.y as f32);
                if !self.captured {
                    s.pointer(self.cursor, if self.dragging { Pointer::Drag } else { Pointer::Move });
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.dragging = state == ElementState::Pressed;
                if !self.captured || self.dragging {
                    s.pointer(self.cursor, if self.dragging { Pointer::Down } else { Pointer::Up });
                }
            }
            WindowEvent::MouseWheel { delta: MouseScrollDelta::PixelDelta(d), .. } if self.captured => s.held.mouse -= vec2(d.x as f32, d.y as f32) * 0.8,
            WindowEvent::RedrawRequested => {
                let before = self.clock_at;
                self.frame(l);
                if let Some(d) = self.interval((self.clock_at - before) as f32) {
                    // Counted from the previous deadline, not from "now": otherwise the delays would add up.
                    self.due = (self.due + d).max(Instant::now());
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = e
            && self.captured
        {
            self.session.held.mouse += vec2(delta.0 as f32, delta.1 as f32);
        }
    }

    fn about_to_wait(&mut self, l: &ActiveEventLoop) {
        let now = Instant::now();
        // The window cannot be seen: frames are not needed, but the world may still be loading and the music
        // is playing out.
        if self.hidden {
            if self.exit_after.is_some() {
                self.frame(l);
            }
            l.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(100)));
        } else if self.due > now {
            l.set_control_flow(ControlFlow::WaitUntil(self.due));
        } else {
            l.set_control_flow(ControlFlow::Wait);
            if let Some(s) = &self.shown {
                s.window.request_redraw();
            }
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.session.close();
        self.finish();
        // The sound closes in `Drop`, while the window has to outlive everything that draws into it.
        self.session.game = None;
    }
}

pub fn run(gpu: Gpu, session: Session, args: &Args) {
    let l = EventLoop::new().unwrap_or_else(|e| gpu::fail(&both!(format!, "Нет доступа к экрану: {e}", "No access to the display: {e}")));
    let mut host = Host {
        gpu,
        session,
        pad: PadReader::new(),
        shown: None,
        clock: GpuClock::shared(),
        windowed: args.windowed,
        cursor: Vec2::ZERO,
        dragging: false,
        alt: false,
        captured: false,
        focused: true,
        hidden: false,
        clock_at: 0.0,
        born: Instant::now(),
        due: Instant::now(),
        mains: true,
        check_power: 0.0,
        refresh: 60.0,
        times: std::array::from_fn(|_| Series::new(20_000)),
        costs: Costs::new(20_000),
        ready: None,
        print: args.exit_after.is_some(),
        exit_after: args.exit_after,
        script: args.script.clone(),
        played: 0.0,
    };
    if let Err(e) = l.run_app(&mut host) {
        gpu::fail(&both!(format!, "Окно закрылось с ошибкой: {e}", "The window closed with an error: {e}"));
    }
}
