//! The macOS window: a Metal layer, frames fed by CAMetalDisplayLink, input and the app menu.
//!
//! All AppKit events go into a queue and are handled at the start of a frame. System handlers can come nested
//! (a resize during the transition to full screen), and the queue saves the game from being re-entered.
use crate::{
    args::Args,
    pad::PadReader,
    session::{Command, Pace, Session},
    stats::{self, Cost, Costs, GpuClock, Part, Series},
    system,
};
use block2::RcBlock;
use core3d::{
    both,
    glam::{Vec2, vec2},
    lang::{GAME, Text, t, tr},
};
use gpu::{FRAMES_IN_FLIGHT, Gpu, mtl::*};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::ProtocolObject,
    sel,
};
use objc2_app_kit::*;
use objc2_core_foundation::CGSize;
use objc2_core_graphics::*;
use objc2_foundation::*;
use objc2_quartz_core::*;
use std::{
    cell::{Cell, RefCell},
    ptr::NonNull,
    rc::Rc,
    sync::{Arc, Mutex, atomic::Ordering::*},
    time::Instant,
};
use ui::Pointer;

#[derive(Clone, Copy, Debug)]
enum Event {
    Key { code: u16, down: bool, repeat: bool },
    Mods { shift: bool, command: bool },
    Mouse { at: Vec2, delta: Vec2, what: Pointer },
    /// Two-finger scrolling: one more way to look around.
    Scroll(Vec2),
    Size,
    Focus(bool),
    Fullscreen(bool),
}

/// Shared by the view, the delegate and the game.
struct Shared {
    events: RefCell<Vec<Event>>,
    link: RefCell<Option<Retained<CAMetalDisplayLink>>>,
    visible: Cell<bool>,
    resizing: Cell<bool>,
}
impl Shared {
    fn push(&self, e: Event) {
        self.events.borrow_mut().push(e);
        // The pause menu sleeps: the very first event wakes the feed of frames, or the response would be
        // late.
        if let Some(l) = &*self.link.borrow()
            && l.preferredFrameRateRange().maximum < 30.0
        {
            l.setPreferredFrameRateRange(CAFrameRateRange { minimum: 60.0, maximum: 60.0, preferred: 60.0 });
        }
    }
    fn wake(&self) {
        if let Some(l) = &*self.link.borrow() {
            l.setPaused(!self.visible.get());
        }
    }
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "LuchView"]
    #[ivars = Rc<Shared>]
    struct View;

    impl View {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first(&self) -> bool {
            true
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_mouse(&self, _: Option<&NSEvent>) -> bool {
            false
        }
        #[unsafe(method(keyDown:))]
        fn key_down(&self, e: &NSEvent) {
            // A combination with Cmd is a command to the system, and macOS does not send the release of such
            // a key.
            if e.modifierFlags().contains(NSEventModifierFlags::Command) {
                return;
            }
            self.ivars().push(Event::Key { code: e.keyCode(), down: true, repeat: e.isARepeat() });
        }
        #[unsafe(method(keyUp:))]
        fn key_up(&self, e: &NSEvent) {
            self.ivars().push(Event::Key { code: e.keyCode(), down: false, repeat: false });
        }
        #[unsafe(method(flagsChanged:))]
        fn flags(&self, e: &NSEvent) {
            let f = e.modifierFlags();
            self.ivars().push(Event::Mods { shift: f.contains(NSEventModifierFlags::Shift), command: f.contains(NSEventModifierFlags::Command) });
        }
        #[unsafe(method(mouseMoved:))]
        fn moved(&self, e: &NSEvent) {
            self.mouse(e, Pointer::Move);
        }
        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, e: &NSEvent) {
            self.mouse(e, Pointer::Drag);
        }
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, e: &NSEvent) {
            self.mouse(e, Pointer::Down);
        }
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, e: &NSEvent) {
            self.mouse(e, Pointer::Up);
        }
        #[unsafe(method(scrollWheel:))]
        fn scroll(&self, e: &NSEvent) {
            if e.hasPreciseScrollingDeltas() {
                self.ivars().push(Event::Scroll(vec2(e.scrollingDeltaX() as f32, e.scrollingDeltaY() as f32)));
            }
        }
        #[unsafe(method(updateTrackingAreas))]
        fn tracking(&self) {
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
            for a in self.trackingAreas() {
                self.removeTrackingArea(&a);
            }
            let o = NSTrackingAreaOptions::MouseMoved | NSTrackingAreaOptions::ActiveInKeyWindow | NSTrackingAreaOptions::InVisibleRect;
            let a = unsafe { NSTrackingArea::initWithRect_options_owner_userInfo(NSTrackingArea::alloc(), self.bounds(), o, Some(self), None) };
            self.addTrackingArea(&a);
        }
    }
);
impl View {
    fn new(mtm: MainThreadMarker, frame: NSRect, shared: Rc<Shared>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(shared);
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
    fn mouse(&self, e: &NSEvent, what: Pointer) {
        let p = self.convertPoint_fromView(e.locationInWindow(), None);
        let at = vec2(p.x as f32, (self.bounds().size.height - p.y) as f32);
        self.ivars().push(Event::Mouse { at, delta: vec2(e.deltaX() as f32, e.deltaY() as f32), what });
    }
}

struct Delegate {
    shared: Rc<Shared>,
    /// On the heap: the matrices inside need a larger alignment than an Objective-C object can hold.
    host: RefCell<Box<Host>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LuchDelegate"]
    #[ivars = Delegate]
    struct App;

    unsafe impl NSObjectProtocol for App {}

    unsafe impl NSApplicationDelegate for App {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn launched(&self, _: &NSNotification) {
            let mtm = self.mtm();
            NSApplication::sharedApplication(mtm).activate();
            self.ivars().host.borrow_mut().started(self);
        }
        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn close_quits(&self, _: &NSApplication) -> bool {
            true
        }
        #[unsafe(method(applicationWillTerminate:))]
        fn terminating(&self, _: &NSNotification) {
            if let Ok(mut h) = self.ivars().host.try_borrow_mut() {
                h.finish();
            }
        }
    }

    unsafe impl NSWindowDelegate for App {
        #[unsafe(method(windowDidResize:))]
        fn resized(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Size);
        }
        #[unsafe(method(windowWillStartLiveResize:))]
        fn resize_began(&self, _: &NSNotification) {
            self.ivars().shared.resizing.set(true);
        }
        #[unsafe(method(windowDidEndLiveResize:))]
        fn resize_ended(&self, _: &NSNotification) {
            self.ivars().shared.resizing.set(false);
            self.ivars().shared.push(Event::Size);
        }
        #[unsafe(method(windowDidChangeBackingProperties:))]
        fn backing(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Size);
        }
        #[unsafe(method(windowDidChangeScreen:))]
        fn screen(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Size);
        }
        #[unsafe(method(windowDidChangeOcclusionState:))]
        fn occlusion(&self, n: &NSNotification) {
            let s = &self.ivars().shared;
            if let Some(w) = n.object().and_then(|o| o.downcast::<NSWindow>().ok()) {
                s.visible.set(w.occlusionState().contains(NSWindowOcclusionState::Visible));
            }
            if let Ok(mut h) = self.ivars().host.try_borrow_mut() {
                h.seen_by_player(s.visible.get());
            }
            // The window cannot be seen, so no frames are needed at all.
            s.wake();
        }
        #[unsafe(method(windowDidBecomeKey:))]
        fn focus(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Focus(true));
        }
        #[unsafe(method(windowDidResignKey:))]
        fn blur(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Focus(false));
        }
        #[unsafe(method(windowDidEnterFullScreen:))]
        fn entered(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Fullscreen(true));
        }
        #[unsafe(method(windowDidExitFullScreen:))]
        fn left(&self, _: &NSNotification) {
            self.ivars().shared.push(Event::Fullscreen(false));
        }
    }

    unsafe impl CAMetalDisplayLinkDelegate for App {
        #[unsafe(method(metalDisplayLink:needsUpdate:))]
        fn frame(&self, _: &CAMetalDisplayLink, u: &CAMetalDisplayLinkUpdate) {
            // A system window on top (a dialog, a menu) runs its own event loop inside our frame: skip.
            if let Ok(mut h) = self.ivars().host.try_borrow_mut() {
                h.frame(u.targetTimestamp(), || Some(u.drawable()));
            }
        }
    }

    impl App {
        /// A check run on a sleeping or locked screen: the system does not ask for frames, so we ask
        /// ourselves.
        #[unsafe(method(selfTick:))]
        fn self_tick(&self, _: &NSTimer) {
            if let Ok(mut h) = self.ivars().host.try_borrow_mut() {
                let now = CACurrentMediaTime();
                // The same rate as would be asked of the screen, or measuring the pause would mean nothing.
                if h.self_driven && now - h.last < 0.94 / h.applied.0.max(1.0) as f64 {
                    return;
                }
                h.quiet = if h.self_driven || h.last == h.seen { h.quiet + 1 } else { 0 };
                h.seen = h.last;
                if h.quiet > 120 {
                    if !h.self_driven {
                        // The layer does not hand out frames by itself while CAMetalDisplayLink is alive.
                        h.self_driven = true;
                        h.close_link();
                    }
                    let layer = h.layer.clone();
                    h.frame(now, || layer.nextDrawable());
                }
            }
        }
        #[unsafe(method(accessibilityChanged:))]
        fn accessibility(&self, _: &NSNotification) {
            if let Ok(mut h) = self.ivars().host.try_borrow_mut() {
                h.session.reduce_motion(reduce_motion());
            }
        }
    }
);

fn reduce_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

/// How much processor and graphics card time was spent while the game was in this state.
#[derive(Clone, Copy, Default)]
struct Spent {
    wall: f64,
    cpu: f64,
    gpu: f64,
    frames: u32,
}
const PHASES: [Text; 4] = [t("спуск и фото", "ride and photo"), t("живое меню", "live menu"), t("пауза", "pause"), t("окно не видно", "window hidden")];

struct Host {
    gpu: Gpu,
    session: Session,
    pad: PadReader,
    shared: Rc<Shared>,
    window: Retained<NSWindow>,
    view: Retained<View>,
    layer: Retained<CAMetalLayer>,
    /// The events being handled; it swaps places with the queue, so no memory is allocated.
    inbox: Vec<Event>,
    clock: Arc<GpuClock>,
    /// One handler for all frames: a new block in every frame would be an extra allocation.
    on_done: RcBlock<dyn Fn(NonNull<ProtocolObject<dyn MTLCommandBuffer>>)>,
    last: f64,
    captured: bool,
    applied: (f32, f32),
    mains: bool,
    check_power: f32,
    times: [Series; 3],
    costs: Costs,
    /// When frames really appeared on the screen, seconds. Filled in only in a check run.
    shown: Arc<Mutex<Vec<f64>>>,
    on_shown: Option<RcBlock<dyn Fn(NonNull<ProtocolObject<dyn MTLDrawable>>)>>,
    spent: [Spent; 4],
    phase: (usize, Instant, f64, f64),
    born: Instant,
    /// How many seconds after the window appeared the world is ready.
    ready: Option<f32>,
    print: bool,
    exit_after: Option<f32>,
    fullscreen: bool,
    self_driven: bool,
    /// Time of the last frame at the previous check and how many checks in a row it has not changed.
    seen: f64,
    quiet: u32,
    script: Vec<(f32, u16, bool)>,
    played: f32,
}

impl Host {
    fn started(&mut self, app: &App) {
        let link = CAMetalDisplayLink::initWithMetalLayer(CAMetalDisplayLink::alloc(), &self.layer);
        link.setDelegate(Some(ProtocolObject::from_ref(app)));
        link.setPreferredFrameLatency(1.0);
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        *self.shared.link.borrow_mut() = Some(link);
        self.resize();
        self.window.makeKeyAndOrderFront(None);
        self.window.makeFirstResponder(Some(&self.view));
        if self.fullscreen {
            self.window.toggleFullScreen(None);
        }
        unsafe {
            NSWorkspace::sharedWorkspace().notificationCenter().addObserver_selector_name_object(
                app,
                sel!(accessibilityChanged:),
                Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                None,
            );
        }
        self.session.reduce_motion(reduce_motion());
        if self.exit_after.is_some() {
            unsafe { NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(1.0 / 120.0, app, sel!(selfTick:), None, true) };
        }
    }

    /// The window is minimised or covered by others: the game pauses, the music goes under a filter.
    fn seen_by_player(&mut self, visible: bool) {
        self.account(if visible { self.session.pace() as usize } else { 3 });
        if visible {
            self.session.touch();
        } else {
            self.session.blur();
            // There will be no more frames, and the player needs the cursor right now.
            self.capture_mouse(false);
            if let Some(g) = &mut self.session.game {
                g.set_paused(true);
            }
        }
    }
    /// Books the time since the previous call to the previous state and moves to the new one.
    fn account(&mut self, next: usize) {
        if !self.print {
            return;
        }
        let (old, since, cpu, gpu) = self.phase;
        let (c, g) = (system::cpu_seconds(), self.clock.total_ms() * 1e-3);
        let s = &mut self.spent[old];
        s.wall += since.elapsed().as_secs_f64();
        s.cpu += c - cpu;
        s.gpu += g - gpu;
        self.phase = (next, Instant::now(), c, g);
    }

    fn resize(&mut self) {
        let scale = self.window.backingScaleFactor();
        let b = self.view.bounds().size;
        let (w, h) = ((b.width * scale).round().max(64.0), (b.height * scale).round().max(64.0));
        self.layer.setContentsScale(scale);
        self.layer.setDrawableSize(CGSize { width: w, height: h });
        self.session.resize(w as usize, h as usize, scale as f32);
    }

    /// `now` is the time the frame is shown; `drawable` is taken only if there really is something to draw.
    fn frame(&mut self, now: f64, drawable: impl FnOnce() -> Option<Retained<ProtocolObject<dyn CAMetalDrawable>>>) {
        let begin = Instant::now();
        // The step comes from the schedule of the screen, not from a clock: the motion is even though the
        // frame started slightly late.
        let dt = if self.last > 0.0 { (now - self.last) as f32 } else { 1.0 / 60.0 };
        self.last = now;
        if let Some(g) = &mut self.session.game {
            g.cost = Cost::default();
        }
        let step = dt.clamp(0.0, 0.05);

        // The clock of the script starts when the world is ready, or key presses would land in the loading.
        if self.session.game.is_some() {
            self.played += dt;
            self.ready.get_or_insert_with(|| self.born.elapsed().as_secs_f32());
        }
        while self.script.first().is_some_and(|k| k.0 <= self.played) {
            let (_, code, down) = self.script.remove(0);
            self.shared.push(Event::Key { code, down, repeat: false });
        }
        self.drain();
        let pad = self.pad.read(dt);
        self.session.pad(pad, step);
        let draw = self.session.tick(step);
        let riding = self.session.captures_mouse();
        let feel = self.session.game.as_ref().filter(|_| self.session.ui.menu.screen() == ui::Screen::Ride).map(|g| (g.state(), g.actors().rumble));
        self.pad.feel(feel, step);
        self.capture_mouse(riding);
        self.run_commands();
        self.pace(dt);
        if self.phase.0 != self.session.pace() as usize {
            self.account(self.session.pace() as usize);
        }
        if let Some(t) = &mut self.exit_after {
            *t -= dt;
            if *t < 0.0 {
                self.exit_after = None;
                self.quit();
            }
        }

        let room = if self.session.wants_capture() { 2 } else { FRAMES_IN_FLIGHT };
        if !draw || self.clock.in_flight.load(Acquire) >= room {
            return;
        }
        let opening = Instant::now();
        let Some(drawable) = drawable() else { return };
        let target = drawable.texture();
        // The layer hands out frames of the old size a couple more times after a change: draw for whatever
        // has come.
        let (w, h) = (target.width(), target.height());
        if self.session.drawable_mismatch(w, h) {
            let scale = self.window.backingScaleFactor() as f32;
            self.session.resize(w, h, scale);
            self.session.tick(0.0);
        }
        let waited = Instant::now();
        let Some(cb) = self.gpu.queue.commandBuffer() else { return };
        let opened = Instant::now();
        self.session.render(&self.gpu, &cb, &target);
        let closing = Instant::now();
        if let Some(b) = &self.on_shown {
            unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(b).cast()) };
        }
        cb.presentDrawable(ProtocolObject::from_ref(&*drawable));
        unsafe { cb.addCompletedHandler(RcBlock::as_ptr(&self.on_done).cast()) };
        if let Some(p) = self.session.shutter.take() {
            crate::photo::save_when_ready(&self.gpu, &cb, p);
        }
        self.clock.in_flight.fetch_add(1, AcqRel);
        cb.commit();

        self.spent[self.session.pace() as usize].frames += 1;
        if self.session.pace() == Pace::Full
            && let Some(g) = &mut self.session.game
        {
            let ms = |d: std::time::Duration| d.as_secs_f32() * 1e3;
            g.cost.0[Part::Drawable as usize] = ms(waited - opening);
            g.cost.0[Part::Commit as usize] = ms(opened - waited) + ms(closing.elapsed());
            let total = self.costs.push(&g.cost, ms(begin.elapsed()));
            self.times[0].push(total);
            self.times[1].push(self.clock.last_ms());
            self.times[2].push(dt * 1e3);
        }
    }

    fn drain(&mut self) {
        std::mem::swap(&mut self.inbox, &mut *self.shared.events.borrow_mut());
        let scale = self.window.backingScaleFactor() as f32;
        for i in 0..self.inbox.len() {
            let s = &mut self.session;
            match self.inbox[i] {
                Event::Key { code, down, repeat } => s.key(code, down, repeat),
                Event::Mods { shift, command } => {
                    if command {
                        s.held.release_all();
                    }
                    s.held.shift = shift;
                    s.held.on_pad = false;
                }
                Event::Mouse { at, delta, what } => {
                    if self.captured {
                        s.held.mouse += delta;
                    }
                    if !self.captured || what == Pointer::Down {
                        s.pointer(at * scale, what);
                    }
                }
                Event::Scroll(d) if self.captured => s.held.mouse -= d * 0.8,
                Event::Scroll(_) => {}
                Event::Size => {
                    // While the edge is being dragged, the system stretches the picture; recreating render
                    // targets for every pixel is expensive.
                    if !self.shared.resizing.get() {
                        self.resize();
                    }
                }
                Event::Focus(true) => s.touch(),
                Event::Focus(false) => s.blur(),
                Event::Fullscreen(on) => s.fullscreen_changed(on),
            }
        }
        // An event raised the rate of the sleeping menu: `pace` has to bring it back down.
        if !self.inbox.is_empty() && self.applied.0 < 30.0 {
            self.applied.0 = 0.0;
        }
        self.inbox.clear();
    }

    fn capture_mouse(&mut self, want: bool) {
        let want = want && self.window.isKeyWindow();
        if want != self.captured {
            self.captured = want;
            CGAssociateMouseAndMouseCursorPosition(!want);
            if want { NSCursor::hide() } else { NSCursor::unhide() }
        }
    }

    fn run_commands(&mut self) {
        for i in 0..self.session.commands.len() {
            match self.session.commands[i] {
                Command::Quit => self.quit(),
                Command::Fullscreen(on) => {
                    if self.window.styleMask().contains(NSWindowStyleMask::FullScreen) != on {
                        // Put off to the end of the frame: the transition sends events to the window right
                        // away.
                        unsafe { self.window.performSelectorOnMainThread_withObject_waitUntilDone(sel!(toggleFullScreen:), None, false) };
                    }
                }
                Command::Rate => self.applied = (0.0, 0.0),
                Command::Language => {
                    let mtm = MainThreadMarker::new().expect("the main thread");
                    self.window.setTitle(&NSString::from_str(GAME.get()));
                    menu(mtm, &NSApplication::sharedApplication(mtm));
                }
            }
        }
        self.session.commands.clear();
    }

    /// The frame rate and the depth of the frame queue that suit what is on the screen now.
    fn pace(&mut self, dt: f32) {
        self.check_power -= dt;
        if self.check_power <= 0.0 {
            self.check_power = 3.0;
            let p = NSProcessInfo::processInfo();
            let hot = matches!(p.thermalState(), NSProcessInfoThermalState::Serious | NSProcessInfoThermalState::Critical);
            self.mains = system::on_mains() && !p.isLowPowerModeEnabled() && !hot;
        }
        let screen = self.window.screen().map_or(60, |s| s.maximumFramesPerSecond()) as f32;
        let full = match self.session.ui.menu.settings.rate {
            ui::Rate::Auto if self.mains => 120.0,
            ui::Rate::Auto | ui::Rate::Fps60 => 60.0,
            ui::Rate::Fps120 => 120.0,
        };
        if let Some(g) = &mut self.session.game {
            // The margin to the end of the interval is left to the system and for the case of overheating.
            g.budget(if full > 90.0 { 5.8 } else { 9.5 });
        }
        let rate = match self.session.pace() {
            Pace::Full => full,
            Pace::Calm => 60.0,
            Pace::Idle => 15.0,
        };
        let rate = f32::min(rate, screen);
        // One frame in the queue gives the lowest latency, but if the work takes more than half of the
        // interval, frames will start to drop.
        let load = self.clock.last_ms() * rate / 1000.0;
        let latency = if load > 0.62 || (self.applied.1 == 2.0 && load > 0.45) { 2.0 } else { 1.0 };
        if self.applied != (rate, latency) {
            self.applied = (rate, latency);
            if let Some(l) = &*self.shared.link.borrow() {
                l.setPreferredFrameRateRange(CAFrameRateRange { minimum: rate, maximum: rate, preferred: rate });
                l.setPreferredFrameLatency(latency);
            }
        }
    }

    /// Exit after the end of the frame: right now the game is busy, and `applicationWillTerminate` could not
    /// clean up after itself.
    fn quit(&self) {
        let app = NSApplication::sharedApplication(self.window.mtm());
        unsafe { app.performSelectorOnMainThread_withObject_waitUntilDone(sel!(terminate:), None, false) };
    }

    fn close_link(&self) {
        if let Some(l) = self.shared.link.borrow_mut().take() {
            l.invalidate();
        }
    }

    fn finish(&mut self) {
        self.session.close();
        self.close_link();
        self.capture_mouse(false);
        // Wait for the GPU, or it will still be reading buffers that are already freed.
        while self.clock.in_flight.load(Acquire) > 0 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        crate::photo::wait_all(&self.gpu);
        if self.print {
            println!("{}", stats::HEADER);
            for (n, s) in stats::TIMES.iter().zip(&self.times) {
                println!("{}", stats::row(n.get(), &s.summary()));
            }
            println!("{}", tr("главный поток по частям:", "main thread by part:"));
            self.costs.print();
            self.print_shown();
            self.account(0);
            for (n, s) in PHASES.iter().zip(&self.spent).filter(|p| p.1.wall > 0.5) {
                both!(println!, "{n}: {:.1} с, {:.1} к/с, CPU {:.1}%, GPU {:.1}%", "{n}: {:.1} s, {:.1} fps, CPU {:.1}%, GPU {:.1}%", s.wall, s.frames as f64 / s.wall, s.cpu / s.wall * 100.0, s.gpu / s.wall * 100.0);
            }
            if let Some(t) = self.ready {
                both!(println!, "мир готов через {t:.2} с", "world ready in {t:.2} s");
            }
            let hidden = if self.self_driven { tr(", окно не было видно", ", the window was not visible") } else { "" };
            both!(println!, "экран: {:?}, кадров нарисовано: {}{hidden}", "screen: {:?}, frames drawn: {}{hidden}", self.session.ui.menu.screen(), self.clock.done.load(Relaxed));
            both!(println!, "память: пик {:.0} МБ", "memory: peak {:.0} MB", system::memory_mb().0);
        }
    }
}

impl Host {
    /// Evenness of display: the intervals between frames really appearing on the screen.
    fn print_shown(&self) {
        let shown = self.shown.lock().unwrap();
        let mut s = Series::new(shown.len().max(1));
        // Breaks longer than a quarter of a second are a pause, not a dropped frame.
        shown.windows(2).map(|w| ((w[1] - w[0]) * 1e3) as f32).filter(|d| (0.0..250.0).contains(d)).for_each(|d| s.push(d));
        let m = s.summary();
        if m.count > 0 {
            let late = s.values().iter().filter(|d| **d > m.median * 1.5).count();
            println!("{}", stats::row(tr("показ на экране", "on screen"), &m));
            both!(println!, "частота показа {:.1} Гц, опозданий {late} из {}", "display rate {:.1} Hz, late {late} of {}", 1000.0 / m.median, m.count);
        }
    }
}

fn menu(mtm: MainThreadMarker, app: &NSApplication) {
    let bar = NSMenu::new(mtm);
    let add = |title: &str, items: &[(&str, Option<objc2::runtime::Sel>, &str, NSEventModifierFlags)]| {
        let m = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        for (name, action, key, mods) in items {
            if name.is_empty() {
                m.addItem(&NSMenuItem::separatorItem(mtm));
                continue;
            }
            let i = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(name), *action, &NSString::from_str(key)) };
            i.setKeyEquivalentModifierMask(*mods);
            m.addItem(&i);
        }
        let holder = NSMenuItem::new(mtm);
        holder.setSubmenu(Some(&m));
        bar.addItem(&holder);
        m
    };
    let (cmd, none) = (NSEventModifierFlags::Command, NSEventModifierFlags::empty());
    let game = GAME.get();
    add(game, &[
        (tr("О программе", "About"), Some(sel!(orderFrontStandardAboutPanel:)), "", none),
        ("", None, "", none),
        (&both!(format!, "Скрыть «{game}»", "Hide {game}"), Some(sel!(hide:)), "h", cmd),
        (tr("Скрыть остальные", "Hide Others"), Some(sel!(hideOtherApplications:)), "h", cmd | NSEventModifierFlags::Option),
        ("", None, "", none),
        (&both!(format!, "Завершить «{game}»", "Quit {game}"), Some(sel!(terminate:)), "q", cmd),
    ]);
    let w = add(tr("Окно", "Window"), &[
        (tr("Свернуть", "Minimize"), Some(sel!(performMiniaturize:)), "m", cmd),
        (tr("Закрыть", "Close"), Some(sel!(performClose:)), "w", cmd),
        ("", None, "", none),
        (tr("Полный экран", "Enter Full Screen"), Some(sel!(toggleFullScreen:)), "f", cmd | NSEventModifierFlags::Control),
    ]);
    app.setMainMenu(Some(&bar));
    app.setWindowsMenu(Some(&w));
}

/// The Dock icon for a launch without the bundle.
fn dock_icon(app: &NSApplication) {
    const N: usize = 256;
    let px = crate::icon::draw(N);
    unsafe {
        let rep = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), N as isize, N as isize, 8, 4, true, false, NSDeviceRGBColorSpace, NSBitmapFormat::AlphaNonpremultiplied, (N * 4) as isize, 32,
        );
        let Some(rep) = rep else { return };
        std::ptr::copy_nonoverlapping(px.as_ptr(), rep.bitmapData(), px.len());
        let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(N as f64 / 2.0, N as f64 / 2.0));
        image.addRepresentation(&rep);
        app.setApplicationIconImage(Some(&image));
    }
}

pub fn run(gpu: Gpu, session: Session, args: &Args) {
    let mtm = MainThreadMarker::new().expect("the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    menu(mtm, &app);
    if NSBundle::mainBundle().bundleURL().pathExtension().is_none_or(|e| e.to_string() != "app") {
        dock_icon(&app);
    }

    // The size from the command line is in screen pixels, so that measurements in a window and without one
    // agree.
    let screen = NSScreen::mainScreen(mtm);
    let scale = screen.as_ref().map_or(1.0, |s| s.backingScaleFactor());
    let room = screen.as_ref().map_or(NSSize::new(1280.0, 800.0), |s| s.visibleFrame().size);
    let size = match args.windowed {
        Some((w, h)) => NSSize::new(w as f64 / scale, h as f64 / scale),
        None => {
            let w = (room.width * 0.86).min((room.height * 0.86) * 1.6);
            NSSize::new(w.round(), (w / 1.6).round())
        }
    };
    let frame = NSRect::new(NSPoint::new(0.0, 0.0), size);
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable;
    let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false) };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&NSString::from_str(GAME.get()));
    window.setContentMinSize(NSSize::new(640.0, 480.0));
    window.setCollectionBehavior(NSWindowCollectionBehavior::FullScreenPrimary);
    window.setTabbingMode(NSWindowTabbingMode::Disallowed);
    window.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.11, 0.09, 0.2, 1.0)));
    window.center();

    let shared = Rc::new(Shared { events: RefCell::new(Vec::with_capacity(256)), link: RefCell::new(None), visible: Cell::new(true), resizing: Cell::new(false) });
    let view = View::new(mtm, frame, shared.clone());
    let layer = CAMetalLayer::new();
    layer.setDevice(Some(&gpu.device));
    layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    layer.setFramebufferOnly(true);
    layer.setMaximumDrawableCount(3);
    layer.setOpaque(true);
    // While the window is dragged by its edge, a frame of the old size fills it completely without
    // distortion.
    layer.setContentsGravity(unsafe { kCAGravityResizeAspectFill });
    // The colours were chosen in sRGB: without the tag the wide gamut of the screen would make the sunset
    // garish.
    layer.setColorspace(CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })).as_deref());
    view.setLayer(Some(&layer));
    view.setWantsLayer(true);
    view.setLayerContentsRedrawPolicy(NSViewLayerContentsRedrawPolicy::Never);
    window.setContentView(Some(&view));

    let clock = GpuClock::shared();
    let c = clock.clone();
    let on_done = RcBlock::new(move |cb: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
        let cb = unsafe { cb.as_ref() };
        c.finished(((cb.GPUEndTime() - cb.GPUStartTime()) * 1e3) as f32);
    });
    let shown = Arc::new(Mutex::new(Vec::with_capacity(100_000)));
    let fullscreen = args.windowed.is_none() && session.ui.menu.settings.fullscreen;
    let host = Host {
        gpu,
        session,
        pad: PadReader::new(),
        shared: shared.clone(),
        window: window.clone(),
        view,
        layer,
        inbox: Vec::with_capacity(256),
        clock,
        on_done,
        last: 0.0,
        captured: false,
        applied: (0.0, 0.0),
        mains: true,
        check_power: 0.0,
        times: std::array::from_fn(|_| Series::new(20_000)),
        costs: Costs::new(20_000),
        on_shown: args.exit_after.map(|_| {
            let shown = shown.clone();
            RcBlock::new(move |d: NonNull<ProtocolObject<dyn MTLDrawable>>| {
                let t = unsafe { d.as_ref() }.presentedTime();
                // Zero: the system dropped the frame without showing it.
                if t > 0.0 {
                    shown.lock().unwrap().push(t);
                }
            })
        }),
        shown,
        spent: Default::default(),
        phase: (Pace::Calm as usize, Instant::now(), 0.0, 0.0),
        born: Instant::now(),
        ready: None,
        print: args.exit_after.is_some(),
        exit_after: args.exit_after,
        fullscreen,
        self_driven: false,
        seen: 0.0,
        quiet: 0,
        script: args.script.clone(),
        played: 0.0,
    };
    let delegate: Retained<App> = {
        let this = App::alloc(mtm).set_ivars(Delegate { shared, host: RefCell::new(Box::new(host)) });
        unsafe { msg_send![super(this), init] }
    };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    window.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
