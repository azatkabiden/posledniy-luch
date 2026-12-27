//! World, physics, renderer, effects and sound together. The rest of the app sees only this.
use crate::{
    ahead::Ahead,
    ghost::{self, Ghost},
    input::Drive,
    moves::{self, Moves, Trick},
    rewind::{Parts, Rewind, Turn},
    stats::{Cost, Part},
    system,
};
use core3d::{
    actors::Actors,
    atmosphere::{gale, smooth},
    frame::FrameState,
    glam::{Vec2, vec2},
    level::{LEVELS, Level, LevelId},
    outfits::Look,
    ride::Ride,
    rig::Bone,
    scene::World,
};
use fx::Fx;
use gfx::{Assets, LevelBuilder, LevelScene, RenderConfig, Renderer, RendererAssets, StoryAssets};
use gpu::{CommandBuffer, Gpu, SceneEffects, Texture};
use quest::{Boom, Carry, Order, Quest, Report};
use sim::{Autopilot, Input, Sim};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, TryRecvError, channel},
    },
    time::Instant,
};
use ui::{Action, Item, Quality, Settings, Ui};

/// Loading progress. The crates do not report their own, so within a stage the bar creeps with time, slowing
/// down.
pub struct Progress(Mutex<(f32, f32, Instant)>);
impl Default for Progress {
    fn default() -> Self {
        Self(Mutex::new((0.0, 0.3, Instant::now())))
    }
}
impl Progress {
    /// A stage is done: the overall share and the share to creep towards next.
    fn step(&self, done: f32, next: f32) {
        *self.0.lock().unwrap() = (done, next, Instant::now());
    }
    pub fn get(&self) -> f32 {
        let (a, b, since) = *self.0.lock().unwrap();
        a + (b - a) * 0.9 * (1.0 - (-since.elapsed().as_secs_f32() / 2.5).exp())
    }
}

/// Everything that changes together with the level. It is assembled aside and replaces the previous one as a
/// whole.
struct Stage {
    level: Level,
    sim: Sim,
    auto: Autopilot,
    quest: Quest,
    fx: Fx,
    moves: Moves,
    boom: Boom,
    ahead: Ahead,
    /// The rider has not moved from the start yet.
    fresh: bool,
}
impl Stage {
    fn new(gpu: &Gpu, builder: Option<&LevelBuilder>, kit: Arc<fx::Kit>, shared: Option<fx::Shared>, mut level: Level, ride: &Ride) -> (Self, Option<LevelScene>) {
        let homes = homes(&level.world, ride);
        // The next section is assembled while the previous one is alive, so things go in turn: distant
        // mountains, then the scene, and whatever is already in video memory leaves ordinary memory at once.
        // The physics and the effects need only the sizes of the light maps.
        let mut ready = None;
        if let Some(b) = builder.filter(|_| shared.is_some()) {
            let far = b.far(&level.world, &level.data, &homes);
            (level.world.far.data, level.world.far_sun_horizon.data) = Default::default();
            ready = Some(b.build_on(far, &level.world, &level.data));
            (level.world.sun_horizon.data, level.world.lamp_map.data) = Default::default();
        }
        // Threads of the pool, not of our own: on the move a section is assembled in the background pool, and
        // the fast cores stay with the ride.
        let (scene, (sim, fx)) = rayon::join(
            || ready.or_else(|| builder.map(|b| b.build_part(&level.world, &level.data, &homes))),
            || {
                rayon::join(
                    || Moved((Sim::with(&level.world, ride.hero), Autopilot::new(&level.world))),
                    || Moved(Fx::with(gpu, kit, &level.world, shared)),
                )
            },
        );
        let (mut sim, mut fx) = (sim.take(), fx.take());
        fx.level(&level.data);
        sim.0.set_level(&level.data);
        let quest = Quest::with(&level, ride);
        (Self { sim: sim.0, auto: sim.1, quest, fx, moves: Moves::default(), boom: Boom::default(), ahead: Ahead::new(&level), fresh: true, level }, scene)
    }
    /// Another rider, mode or conditions. The rider's place and motion stay.
    fn set_ride(&mut self, ride: &Ride) {
        self.sim.set_ride(&self.level.world, ride);
        self.sim.set_through(ride.onward().is_some());
        self.fx.set_ride(ride);
    }
    fn parts<'a>(&'a mut self, push: &'a mut f32, state: &'a mut FrameState) -> Parts<'a> {
        Parts { sim: &mut self.sim, quest: &mut self.quest, auto: &mut self.auto, moves: &mut self.moves, boom: &mut self.boom, push, state }
    }
    /// The distant mountains and the baked light are already in video memory; the physics and the sound do
    /// not need them.
    fn release(&mut self) {
        let w = &mut self.level.world;
        (w.far, w.far_sun_horizon, w.sun_horizon, w.lamp_map) = Default::default();
    }
}
/// The movements of the torchbearers: half a second of real physics, and only for the level they ride on.
/// Once recorded, they stay.
fn crew(id: LevelId) -> Option<Arc<core3d::crew::Moves>> {
    static MOVES: std::sync::OnceLock<Arc<core3d::crew::Moves>> = std::sync::OnceLock::new();
    (id.info().mates > 0).then(|| MOVES.get_or_init(|| Arc::new(sim::crew::moves())).clone())
}

struct Arrival {
    /// What the ride was when the level began to be assembled.
    ride: Ride,
    stage: Stage,
    scene: LevelScene,
    ear: audio::Ear,
    crew: Option<Arc<core3d::crew::Moves>>,
}
unsafe impl Send for Arrival {}
impl Arrival {
    /// Assembles a level as a whole. Called in a thread of its own.
    fn build(gpu: &Gpu, builder: &LevelBuilder, kit: Arc<fx::Kit>, shared: Option<fx::Shared>, mut level: Level, ride: Ride) -> Self {
        if ride.trip.is_some() {
            crate::forks::mark(&mut level);
        }
        let id = level.data.id;
        let (made, crew) = rayon::join(|| Moved(Stage::new(gpu, Some(builder), kit, shared, level, &ride)), || crew(id));
        let (mut stage, scene) = made.take();
        // At once, not on entering: the next section waits at the gate for up to a minute, and all that time
        // there are two of them in memory.
        stage.release();
        let ear = audio::Ear::new(&stage.level.world, &stage.level.data);
        Self { ride, stage, scene: scene.expect("scene"), ear, crew }
    }
}

pub struct Game {
    gpu: Gpu,
    cache: PathBuf,
    renderer: Renderer,
    /// The frame height and quality the render scale was chosen for.
    height: usize,
    look: Quality,
    builder: LevelBuilder,
    kit: Arc<fx::Kit>,
    audio: Option<audio::Audio>,
    ride: Ride,
    /// Empty only while one level is being replaced by another under the fade.
    stage: Option<Stage>,
    /// The world of the next level, read in advance.
    spare: Option<(LevelId, Receiver<Level>)>,
    coming: Option<(LevelId, Receiver<Arrival>, Instant)>,
    /// The next section of the long way down: it is assembled while this one is being ridden.
    next: Option<(LevelId, Receiver<Arrival>)>,
    /// The tally the current section was started with.
    carry: Carry,
    /// Has only just entered the next section.
    crossed: bool,
    /// Wait for the next section at the gate instead of riding on over the old one: checks need the very same
    /// run every time.
    pub strict: bool,
    state: FrameState,
    calm: Actors,
    /// The player asked for less motion: no blizzard gusts.
    still: bool,
    /// A push after the start: on its own the rider just stands at the summit.
    push: f32,
    paused: bool,
    frozen: bool,
    tape: Rewind,
    pub ghost: Ghost,
    /// What the rider is wearing: their ghost will remember them in it.
    outfit: usize,
    /// Time of the last frame of a ride or a menu, s.
    dt: f32,
    /// The rewind button is held.
    held: bool,
    /// The first frame after a rewind: the sound must not take the move for a jolt.
    resumed: bool,
    /// The trick that has just ended.
    trick: Option<Trick>,
    /// Frame time by parts; whoever draws takes it and resets it to zero.
    pub cost: Cost,
}
// It is assembled in the loading thread and moves to the main one exactly once. Metal objects allow that.
unsafe impl Send for Game {}

/// Effects with a stopwatch: the renderer calls them from the middle of its work.
struct Timed<'a> {
    fx: fx::Over<'a>,
    cost: Cost,
}
impl SceneEffects for Timed<'_> {
    fn actors(&mut self, a: &Actors) {
        self.cost.time(Part::Fx, || self.fx.actors(a));
    }
    fn torches(&mut self, fires: &[core3d::glam::Vec4]) {
        self.fx.torches(fires);
    }
    fn ground(&mut self, height: &Texture, horizon: &Texture) {
        self.fx.ground(height, horizon);
    }
    fn compute(&mut self, cb: &CommandBuffer, state: &FrameState, frame: &gpu::Frame, frame_buffer: &gpu::Buffer) {
        self.cost.time(Part::Fx, || self.fx.compute(cb, state, frame, frame_buffer));
    }
    fn draw(&mut self, enc: &gpu::RenderEncoder, frame_buffer: &gpu::Buffer) {
        self.cost.time(Part::Fx, || self.fx.draw(enc, frame_buffer));
    }
    fn trail(&self) -> [&Texture; 2] {
        self.fx.trail()
    }
}

struct Moved<T>(T);
unsafe impl<T> Send for Moved<T> {}
impl<T> Moved<T> {
    fn take(self) -> T {
        self.0
    }
}

fn config(q: Quality, blur: f32) -> RenderConfig {
    let preset = RenderConfig::preset(match q {
        Quality::Quiet => gfx::Quality::Quiet,
        Quality::Balanced => gfx::Quality::Balanced,
        Quality::Beautiful => gfx::Quality::Beautiful,
    });
    RenderConfig { speed_blur: blur, ..preset }
}
/// The scales were chosen for the MacBook screen, which has almost two thousand rows of pixels. On an
/// ordinary monitor the same shares would look blurry, so there they grow until just as many pixels are
/// drawn, but no more than the screen itself has.
fn fit(c: RenderConfig, q: Quality, out: usize) -> RenderConfig {
    if cfg!(metal) {
        return c;
    }
    let base = config(q, 0.0);
    let k = (1964.0 / out.max(1) as f32).clamp(1.0, 2.0);
    RenderConfig { scale: (base.scale * k).min(1.0), min_scale: (base.min_scale * k.min(1.4)).min(1.0), ..c }
}

/// Where each section of the long way down ends, from top to bottom: the renderer levels the distant slopes
/// by these points. The sections of one mountain are equally long and stand one below another, so the world
/// already at hand is enough.
fn homes(w: &World, ride: &Ride) -> Vec<Vec2> {
    let long = ((w.finish.z - w.spawn.z) / 100.0).round() * 100.0;
    let end = (w.finish.z / 100.0).round() * 100.0;
    (0..ride.parts().len()).map(|i| vec2(0.0, end + long * (i as f32 - ride.part() as f32))).collect()
}

const PUSH: f32 = 1.6;
/// The speed of returning to the course, m/s.
const RETURN_SPEED: f32 = 5.0;
const ROLL_SPEED: f32 = 8.0;
/// The share of a section after which the next one is assembled. Two levels side by side cost memory, so not
/// from the very start, and the margin before the gate is still over half a minute against a couple of
/// seconds of assembly.
const AHEAD: f32 = 0.70;

impl Game {
    /// The long way down starts from the section named in `ride.level`, or from the first one.
    pub fn load(gpu: &Gpu, cache: &Path, settings: &Settings, ride: Ride, out: (usize, usize), mute: bool, progress: &Progress) -> Self {
        let ride = if ride.level.is_trip() { Ride { trip: Some(ride.level), level: ride.level.info().parts[0], ..ride } } else { ride };
        let (level, assets) = std::thread::scope(|s| {
            let w = s.spawn(|| {
                let mut level = world::load_level(cache, ride.level);
                if ride.trip.is_some() {
                    crate::forks::mark(&mut level);
                }
                level
            });
            let a = s.spawn(|| assets(cache));
            let w = w.join().expect("world");
            progress.step(0.35, 0.6);
            (w, a.join().expect("models"))
        });
        progress.step(0.6, 0.97);
        // The shaders of the renderer and of the effects are built at the same time: this is the longest part
        // of a launch with a ready cache.
        let (mut renderer, mut stage, crew) = std::thread::scope(|s| {
            let crew = s.spawn(|| crew(ride.level));
            let world = &level.world;
            let data = &level.data;
            let homes = homes(world, &ride);
            let r = s.spawn(move || Moved(Renderer::with_level(gpu, world, data, &homes, assets, config(settings.quality, 0.0))));
            let fx = Fx::new(gpu, world);
            let mut sim = Sim::with(world, ride.hero);
            sim.set_level(data);
            let auto = Autopilot::new(world);
            let quest = Quest::with(&level, &ride);
            (r.join().expect("renderer").take(), (fx, sim, auto, quest), crew.join().expect("companions"))
        });
        stage.0.level(&level.data);
        renderer.resize(out.0, out.1);
        renderer.set_ride(&ride);
        renderer.set_moves(crew);
        let mut audio = if mute { None } else { audio::Audio::new(&level.world) };
        if let Some(a) = &mut audio {
            a.set_ride(&ride);
            a.set_level(&level.world, &level.data);
        }
        let (fx, sim, auto, quest) = stage;
        let mut stage = Stage { ahead: Ahead::new(&level), level, sim, auto, quest, fx, moves: Moves::default(), boom: Boom::default(), fresh: true };
        stage.set_ride(&ride);
        let mut state = stage.sim.update(&stage.level.world, &Input::default(), 1.0 / 60.0);
        let tape = Rewind::new(&stage.parts(&mut 0.0, &mut state));
        stage.release();
        let mut g = Self {
            gpu: gpu.clone(),
            cache: cache.into(),
            builder: renderer.builder(),
            kit: stage.fx.kit(),
            renderer,
            height: out.1,
            look: settings.quality,
            audio,
            ride,
            stage: Some(stage),
            spare: None,
            coming: None,
            next: None,
            carry: Carry::default(),
            crossed: false,
            strict: false,
            state,
            calm: Actors::default(),
            still: false,
            push: 0.0,
            paused: false,
            frozen: false,
            tape,
            ghost: Ghost::new(ride.level, ride.hero),
            outfit: 0,
            dt: 0.0,
            held: false,
            resumed: false,
            trick: None,
            cost: Cost::default(),
        };
        g.resize(out.0, out.1);
        g.apply(settings, false, false);
        g.summon();
        g
    }

    // ---- levels ----

    /// The loaded level or the long way down as a whole; empty during a change.
    pub fn level(&self) -> Option<LevelId> {
        self.stage.as_ref().map(|_| self.ride.whole())
    }
    /// Whether what is asked for is already in place: this level, and for the long way down also the same
    /// section with the same tally.
    pub fn stands(&self, id: LevelId, from: Option<(LevelId, Carry)>) -> bool {
        self.level() == Some(id) && from.is_none_or(|(part, carry)| (part, carry) == (self.ride.level, self.carry))
    }
    /// Reads the world of a level in advance. Only one such world is kept, and only in ordinary memory.
    pub fn prepare(&mut self, id: LevelId) {
        if self.spare.as_ref().is_some_and(|s| s.0 == id) || self.stage.as_ref().is_some_and(|s| s.level.data.id == id) || self.coming.is_some() {
            return;
        }
        self.spare = Some((id, read(self.cache.clone(), id)));
    }
    /// The world read in advance was not needed.
    pub fn forget(&mut self) {
        self.spare = None;
    }
    /// Lets the old level go and assembles a new one. The screen is dark meanwhile: `render` draws only the
    /// interface. `from`: the section of the long way down and the tally it is started with.
    pub fn leave_for(&mut self, id: LevelId, from: Option<(LevelId, Carry)>) {
        let whole = id;
        (self.ride.trip, self.next) = (id.is_trip().then_some(id), None);
        let (id, carry) = from.unwrap_or((id.info().parts.first().copied().unwrap_or(id), Carry::default()));
        self.carry = carry;
        self.stage = None;
        self.tape.clear();
        self.renderer.clear_level();
        if let Some(a) = &mut self.audio {
            a.leave();
        }
        (self.trick, self.push) = (None, 0.0);
        self.ride.level = id;
        self.renderer.set_ride(&self.ride);
        let ready = self.spare.take().filter(|s| s.0 == id).map(|s| s.1);
        let (tx, rx) = channel();
        let (gpu, builder, kit, cache, ride) = (self.gpu.clone(), self.builder.clone(), self.kit.clone(), self.cache.clone(), self.ride);
        spawn("level", move || {
            let level = ready.and_then(|r| r.recv().ok()).unwrap_or_else(|| world::load_level(&cache, id));
            let _ = tx.send(Arrival::build(&gpu, &builder, kit, None, level, ride));
        });
        self.coming = Some((whole, rx, Instant::now()));
    }
    /// Which level is being assembled and for how long already, s.
    pub fn coming(&self) -> Option<(LevelId, f32)> {
        self.coming.as_ref().map(|c| (c.0, c.2.elapsed().as_secs_f32()))
    }
    /// Takes a finished level. true exactly once, when it is in place.
    pub fn arrive(&mut self) -> bool {
        let Some((_, rx, _)) = &self.coming else { return false };
        let Arrival { ride, mut stage, scene, crew, .. } = match rx.try_recv() {
            Ok(a) => a,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => panic!("the level was not assembled"),
        };
        self.coming = None;
        if ride != self.ride {
            // The rider or the mode was changed while the level was being assembled.
            stage.quest = Quest::with(&stage.level, &self.ride);
        }
        stage.quest.set_carry(self.carry);
        stage.set_ride(&self.ride);
        self.renderer.install(scene);
        self.renderer.set_moves(crew);
        if let Some(a) = &mut self.audio {
            a.set_ride(&self.ride);
            a.set_level(&stage.level.world, &stage.level.data);
        }
        self.stage = Some(stage);
        self.summon();
        self.step(&Input::default(), 1.0 / 60.0);
        true
    }
    // ---- the long way down ----

    /// Assembles the next section in advance and enters it at the gate. Neighbours share the snow, the forest
    /// and the coordinates, so everything is replaced at once and on the move: motion, pose, camera, trail
    /// and particles carry over as they are.
    fn go_on(&mut self) {
        let (Some(id), Some(st)) = (self.ride.onward(), &self.stage) else { return };
        if self.next.is_none() && st.sim.progress(&st.level.world) > AHEAD {
            let (tx, rx) = channel();
            let (gpu, builder, kit, cache, ride) = (self.gpu.clone(), self.builder.clone(), self.kit.clone(), self.cache.clone(), Ride { level: id, ..self.ride });
            let shared = st.fx.share();
            spawn("section", move || {
                // A ride is in progress: the assembly must not take the fast cores from it.
                system::background();
                let behind = |_| {
                    system::background();
                    gpu::set_aside();
                };
                let pool = rayon::ThreadPoolBuilder::new().num_threads(2).start_handler(behind).build();
                    let build = || Arrival::build(&gpu, &builder, kit, Some(shared), world::load_level(&cache, id), ride);
                let _ = tx.send(match pool {
                    Ok(p) => p.install(build),
                    Err(_) => build(),
                });
            });
            self.next = Some((id, rx));
        }
        // On a rail and in a tumble we wait: they remember the world they began in. There is enough shared
        // snow past the gate.
        if !st.quest.at_gate(&st.level) || st.sim.down() || st.sim.grind().is_some() {
            return;
        }
        let Some((_, rx)) = &self.next else { return };
        let next = if self.strict { rx.recv().ok() } else { rx.try_recv().ok() };
        if let Some(next) = next {
            self.cross(next);
        }
    }
    fn cross(&mut self, Arrival { ride, mut stage, scene, ear, .. }: Arrival) {
        let Some(mut old) = self.stage.take() else { return };
        self.next = None;
        self.ride.level = stage.level.data.id;
        if ride != self.ride {
            stage.quest = Quest::with(&stage.level, &self.ride);
        }
        stage.set_ride(&self.ride);
        stage.sim.carry_on(&stage.level.world, &old.sim);
        stage.quest.carry_on(&old.quest);
        stage.auto.carry_on(&old.auto);
        stage.fx.carry_on(&mut old.fx);
        (stage.moves, stage.boom) = (std::mem::take(&mut old.moves), std::mem::take(&mut old.boom));
        (stage.fresh, self.carry, self.crossed) = (false, old.quest.carry(), true);
        self.renderer.set_ride(&self.ride);
        let scene = self.renderer.relay(scene);
        let ear = self.audio.as_mut().map(|a| {
            a.set_ride(&self.ride);
            a.relay(ear)
        });
        // The past stayed in another world: you can rewind right up to the gate, but not beyond it.
        self.tape.clear();
        self.stage = Some(stage);
        // Freeing the old world takes milliseconds: they have no place in a frame.
        let old = Moved((old, scene, ear));
        spawn("previous section", move || drop(old.take()));
    }
    /// The section and the tally, if the next one was entered in this frame.
    pub fn take_crossing(&mut self) -> Option<(LevelId, Carry)> {
        std::mem::take(&mut self.crossed).then_some((self.ride.level, self.carry))
    }
    /// Share of the whole way: over all the sections for the long way down, the same as `progress` for an
    /// ordinary level.
    pub fn journey(&self) -> f32 {
        (self.ride.part() as f32 + self.progress()) / self.ride.parts().len().max(1) as f32
    }

    /// Builds the missing levels while the player is on the first one: from then on they are only read from
    /// disk.
    pub fn fill_cache(cache: PathBuf) {
        spawn("stock", move || {
            system::background();
            let pool = rayon::ThreadPoolBuilder::new().num_threads(2).start_handler(|_| system::background()).build();
            let Ok(pool) = pool else { return };
            for id in LEVELS.iter().map(|l| l.id).filter(|id| !id.is_trip()) {
                if !world::cached(&cache, id) {
                    pool.install(|| drop(world::load_level(&cache, id)));
                }
            }
        });
    }

    pub fn world(&self) -> Option<&World> {
        self.stage.as_ref().map(|s| &s.level.world)
    }
    pub fn state(&self) -> &FrameState {
        &self.state
    }
    pub fn actors(&self) -> &Actors {
        self.stage.as_ref().map_or(&self.calm, |s| if self.tape.active() { &self.tape.actors } else { s.quest.actors() })
    }
    /// The avalanche has only just surged: a moment to look back.
    pub fn looming(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.quest.glance().is_some())
    }
    /// Whether a jump, a rail or an obstacle is coming soon, and how many seconds are left to the finish.
    pub fn outlook(&self) -> (bool, f32) {
        self.stage.as_ref().map_or((false, f32::MAX), |s| {
            let (pos, vel) = (self.state.pose.pos(Bone::Board), self.state.velocity);
            let left = if s.level.data.id.info().course && self.ride.onward().is_none() { s.ahead.left(s.sim.progress(&s.level.world), vel.length()) } else { f32::MAX };
            (s.ahead.busy(&s.level.world, s.quest.actors(), pos, vel), left)
        })
    }
    pub fn data(&self) -> Option<&core3d::level::LevelData> {
        self.stage.as_ref().map(|s| &s.level.data)
    }
    /// Lights, goals and ride time as of this minute.
    pub fn report(&self) -> Option<Report> {
        self.stage.as_ref().map(|s| s.quest.report(&s.level))
    }
    pub fn progress(&self) -> f32 {
        self.stage.as_ref().map_or(0.0, |s| s.sim.progress(&s.level.world))
    }
    pub fn stats(&self) -> gfx::Stats {
        self.renderer.stats()
    }
    /// Reached the end and stopped.
    pub fn at_finish(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.sim.finished())
    }
    /// How much shaking to give to the camera, 0..1: the ground underfoot and the board itself at speed.
    pub fn rumble(&self) -> f32 {
        self.stage.as_ref().filter(|_| !self.tape.active()).map_or(0.0, |s| s.quest.actors().rumble.max(s.sim.rattle()))
    }
    pub fn grinding(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| moves::grind(&s.sim).is_some())
    }
    /// The requests of the level. Take them until `None` after every step.
    pub fn take_order(&mut self) -> Option<Order> {
        let o = self.stage.as_mut()?.quest.take_order();
        if let Some(Order::Finished(r)) = &o {
            self.ghost.finish(r.time, self.outfit);
        }
        o
    }
    pub fn take_trick(&mut self) -> Option<Trick> {
        self.trick.take()
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        self.height = h;
        self.renderer.set_config(fit(self.renderer.config, self.look, h));
        self.renderer.resize(w, h);
    }
    pub fn apply(&mut self, s: &Settings, quality: bool, reduce_motion: bool) {
        let blur = s.blur(reduce_motion) as f32 / 10.0;
        let now = self.renderer.config;
        if quality {
            self.renderer.set_config(fit(RenderConfig { target_ms: now.target_ms, ..config(s.quality, blur) }, s.quality, self.height));
            self.look = s.quality;
        } else if now.speed_blur != blur {
            self.renderer.set_config(RenderConfig { speed_blur: blur, ..now });
        }
        self.renderer.set_still(reduce_motion);
        self.still = reduce_motion;
        self.ghost.on = s.ghost;
        self.renderer.calm = reduce_motion;
        self.quality(s.quality, blur);
        if let Some(stage) = &mut self.stage {
            let distance = [0.86, 1.0, 1.3][s.reach as usize];
            let fov = [-0.1, 0.0, 0.14][s.view as usize];
            stage.sim.set_framing(sim::Framing { distance, fov, still: reduce_motion });
        }
        if let Some(a) = &mut self.audio {
            let v = |n: u8| n as f32 / 10.0;
            a.set_volumes(v(s.master), v(s.music), v(s.effects));
        }
    }
    /// The effect settings live together with the level, so they are applied after it changes too.
    fn quality(&mut self, q: Quality, blur: f32) {
        if let Some(s) = &mut self.stage {
            s.fx.quality = if q == Quality::Quiet { 0.5 } else { 1.0 };
            s.fx.speed_lines = blur;
            s.fx.calm = self.still;
        }
    }
    /// How much GPU time a frame may take, ms: the renderer adjusts the resolution to it. 0 keeps it
    /// constant.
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
            Action::Changed(Item::Master | Item::Music | Item::Effects | Item::Blur) => Tick,
            Action::Changed(_) | Action::Play(_) | Action::Restart | Action::Home | Action::Chosen | Action::EnterPhoto | Action::Quit => Select,
            Action::Resume | Action::LeavePhoto => Close,
            Action::Opened => Open,
        });
    }
    pub fn cue(&mut self, c: audio::Cue) {
        if let Some(a) = &mut self.audio {
            a.cue(c);
        }
    }
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
            self.paused = paused;
            if let Some(a) = &mut self.audio {
                a.set_paused(paused);
            }
        }
    }
    /// The world froze under settings opened from somewhere other than pause: the hiss of a rider still
    /// sliding must not drag on.
    pub fn freeze(&mut self, frozen: bool) {
        if self.frozen != frozen {
            self.frozen = frozen;
            if frozen && self.state.velocity.length() > 0.5
                && let Some(a) = &mut self.audio
            {
                a.leave();
            }
        }
    }
    /// What the rider is wearing. The world and the rewind tape know nothing of it, so it is not part of
    /// `Ride`.
    pub fn dress(&mut self, l: Look) {
        if !l.shut {
            self.outfit = l.outfit as usize;
        }
        self.renderer.set_look(l);
    }
    pub fn ride_info(&self) -> &Ride {
        &self.ride
    }
    /// Rider, mode and conditions of the run: from here they go out to every part. Only `leave_for` and the
    /// gates of the long way down change the level.
    pub fn set_ride(&mut self, ride: Ride) {
        let ride = Ride { level: self.ride.level, trip: self.ride.trip, ..ride };
        let was = std::mem::replace(&mut self.ride, ride);
        if was == ride {
            return;
        }
        self.renderer.set_ride(&ride);
        if let Some(a) = &mut self.audio {
            a.set_ride(&ride);
        }
        if let Some(s) = &mut self.stage {
            let anew = (was.hero, was.mode, was.goal) != (ride.hero, ride.mode, ride.goal);
            if anew {
                s.quest = Quest::with(&s.level, &ride);
                s.quest.set_carry(self.carry);
            }
            // The past was with another rider or under another sky.
            self.tape.clear();
            s.set_ride(&ride);
            if anew {
                self.summon();
            }
        }
    }
    /// A run from the beginning: its own recording is clean, and this rider's best run here goes alongside.
    fn summon(&mut self) {
        if let Some(s) = &self.stage {
            // There is no ghost on the long way down: the way there is your own choice, and its section must
            // not overwrite the recording of the level.
            let counts = self.ride.mode.info().goals && self.ride.trip.is_none();
            self.ghost.start(ghost::place(&s.level.world), self.ride.whole(), self.ride.hero, counts);
        }
    }

    fn step(&mut self, input: &Input, dt: f32) {
        let Some(st) = &mut self.stage else { return };
        let world = &st.level.world;
        let mut s = self.cost.time(Part::Sim, || {
            st.sim.set_actors(st.quest.actors());
            st.sim.update(world, input, dt)
        });
        let progress = st.sim.progress(world);
        s.tod = self.ride.tod(s.tod, progress);
        s.storm = self.ride.storm(progress);
        s.wind += s.wind.with_y(0.0).normalize_or(glam::Vec3::X) * gale(&self.ride.now(s.storm), s.time, self.still);
        let grind = moves::grind(&st.sim);
        let (facts, trick) = st.moves.update(&st.sim, grind.as_ref(), progress, dt);
        self.cost.time(Part::Quest, || st.quest.update(&st.level, &s, &facts, dt));
        self.ghost.step(&s, st.quest.time(), st.quest.finished(), dt);
        s.wind += st.quest.gust();
        self.trick = trick.or(self.trick.take());
        let actors = st.quest.actors();
        s.camera = st.boom.lift(s.camera, s.pose.pos(Bone::Pelvis), &actors.trees, dt);
        self.renderer.set_flash(st.fx.flash());
        self.renderer.set_actors(actors);
        st.fx.grind(grind.map(|g| fx::Grind { kind: g.kind, pos: g.pos, tangent: g.tangent, speed: g.speed }));
        st.fx.ski(st.sim.ski_contact(&s));
        if let Some(a) = &mut self.audio {
            a.set_grind(grind.map(|g| audio::Grind { kind: g.kind, speed: g.speed, length: g.length, at: g.at, side: g.side }));
            let mut heard = s;
            heard.camera.cut |= std::mem::take(&mut self.resumed);
            self.cost.time(Part::Audio, || a.update(&heard, actors, world));
        }
        self.state = s;
        let second = st.sim.ski_contact(&s);
        self.tape.record(&st.parts(&mut self.push, &mut self.state), second, dt);
        self.go_on();
    }

    // ---- rewind ----

    /// Whether the rewind button is held. Takes effect from the next frame of the ride.
    pub fn hold_back(&mut self, held: bool) {
        self.held = held;
    }
    /// The tape is going backwards now.
    pub fn rewinding(&self) -> bool {
        self.tape.active()
    }
    /// How much of the past can be rewound, 0..1.
    pub fn stock(&self) -> f32 {
        self.tape.stock()
    }
    /// The darkness around an old move, while the tape goes through it.
    pub fn dark(&self) -> f32 {
        self.tape.dark()
    }
    /// The finish of the level has already been crossed.
    pub fn over(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.quest.finished())
    }
    /// A frame of the rewind. `None`: the tape has shown its own, there is nothing to ride. Otherwise the
    /// time to ride for.
    fn turn(&mut self, dt: f32) -> Option<f32> {
        self.dt = dt;
        let Some(st) = &mut self.stage else { return Some(dt) };
        let was = self.tape.active();
        let second = st.sim.ski_contact(&self.state);
        let Stage { sim, quest, auto, moves, boom, fx, level, .. } = st;
        let mut parts = Parts { sim, quest, auto, moves, boom, push: &mut self.push, state: &mut self.state };
        let turn = self.tape.turn(self.held, &mut parts, second, dt, &mut |s, second, first| fx.retrace(s, second, first, &level.world.near));
        match turn {
            Turn::Ride(dt) => {
                if was {
                    st.fx.rewind(None);
                    self.ghost.jump();
                    self.resumed = true;
                }
                Some(dt)
            }
            Turn::Show(v) => {
                if !was && let Some(a) = &mut self.audio {
                    a.leave();
                }
                self.trick = None;
                self.state = v.state;
                st.fx.rewind(Some(v.pace));
                st.fx.grind(None);
                st.fx.ski(v.second);
                self.renderer.set_flash(st.fx.flash());
                self.renderer.set_actors(&self.tape.actors);
                None
            }
        }
    }
    /// Sets off from the start. `rolling`: the run continues the previous level, so it comes out of the dark
    /// already moving.
    pub fn launch(&mut self, rolling: bool) {
        self.push = PUSH;
        // The ghost may have been asked for while standing at the start.
        self.summon();
        if rolling && self.ride.level.info().rolling {
            self.put(0.0, ROLL_SPEED);
        }
        if let Some(s) = &mut self.stage {
            s.fresh = false;
        }
    }
    /// Standing at the start of this level: the ride can begin without a fade.
    pub fn fresh(&self, id: LevelId) -> bool {
        self.level() == Some(id) && self.stage.as_ref().is_some_and(|s| s.fresh)
    }
    pub fn ride(&mut self, d: &Drive, dt: f32) {
        let Some(dt) = self.turn(dt) else { return };
        let parked = self.stage.as_ref().is_some_and(|s| s.sim.parked());
        self.push = if parked { self.push - dt } else { 0.0 };
        let pitch = if self.push > 0.0 { d.pitch.max(smooth((PUSH - self.push) * 3.0)) } else { d.pitch };
        self.step(&Input { steer: d.steer, pitch, roll: d.roll, jump: d.jump, grab: d.grab, look: d.look }, dt);
    }
    /// The rider stands, and the world around lives.
    pub fn wait(&mut self, dt: f32) {
        self.held = false;
        let Some(dt) = self.turn(dt) else { return };
        self.step(&Input::default(), dt);
    }
    fn put(&mut self, progress: f32, speed: f32) {
        let Some(s) = &mut self.stage else { return };
        s.sim.teleport(&s.level.world, progress, speed);
        s.fx.reset();
        s.moves.reset();
        self.trick = None;
    }
    /// Return to the course: on a course to the checkpoint (`Order::ReturnTo` will come), on an open mountain
    /// near where the rider stopped. true if the caller has to do the moving.
    pub fn give_up(&mut self) -> bool {
        let Some(s) = &mut self.stage else { return false };
        if self.tape.active() {
            return false;
        }
        if !s.level.data.id.info().course {
            return true;
        }
        s.quest.give_up(&s.level);
        false
    }
    pub fn respawn(&mut self) {
        // Slightly higher up the slope: the place where the rider got stuck stays ahead and in sight.
        self.put((self.progress() - 0.004).max(0.0), RETURN_SPEED);
    }
    pub fn return_to(&mut self, progress: f32) {
        self.put(progress, RETURN_SPEED);
    }
    /// The level from the beginning; for the long way down, the section in place now.
    pub fn restart(&mut self) {
        let ride = self.ride;
        let Some(s) = &mut self.stage else { return };
        s.sim.respawn(&s.level.world);
        s.auto = Autopilot::new(&s.level.world);
        // The level is the same, so hints that have already been given stay silent.
        s.quest = s.quest.again(&s.level, &ride);
        s.fx.reset();
        s.moves.reset();
        s.boom = Boom::default();
        self.tape.clear();
        s.fresh = true;
        (self.trick, self.push) = (None, 0.0);
        self.summon();
    }
    /// A frame of the autopilot.
    pub fn autopilot(&mut self, dt: f32) {
        let Some(dt) = self.turn(dt) else { return };
        let Some(s) = &mut self.stage else { return };
        self.cost.time(Part::Auto, || s.auto.watch(&s.level.world, s.quest.actors()));
        // Right after a restart the state is still from the previous run: riding by it would make the run
        // unrepeatable.
        let input = if std::mem::take(&mut s.fresh) { Input::default() } else { self.cost.time(Part::Auto, || s.auto.input(&s.level.world, &self.state)) };
        self.step(&input, dt);
    }
    /// The autopilot without the game around it (shots, measurements): when caught, straight to the
    /// checkpoint.
    pub fn demo(&mut self, dt: f32) {
        self.autopilot(dt);
        while let Some(o) = self.take_order() {
            if let Order::ReturnTo(c, _) = o {
                self.put(c.progress, RETURN_SPEED);
            }
        }
    }
    pub fn reset_fx(&mut self) {
        if let Some(s) = &mut self.stage {
            s.fx.reset();
        }
    }

    /// `view` is the state of the frame, possibly with another camera.
    pub fn render(&mut self, cb: &CommandBuffer, view: &FrameState, ui: Option<&mut Ui>, target: &Texture) {
        let Some(stage) = &mut self.stage else {
            // The level is changing: only the interface is drawn.
            match ui {
                Some(ui) => self.renderer.render(cb, view, None, Some(&mut |e| ui.draw(e)), target),
                None => self.renderer.render(cb, view, None, None, target),
            }
            return;
        };
        let hero = view.pose.pos(Bone::Pelvis);
        let shade = self.ghost.shade(hero, view.camera.eye, self.tape.active(), std::mem::take(&mut self.dt));
        self.renderer.set_ghost(shade.as_ref().map(|s| (&s.pose, s.who, &s.dyes, s.seen)));
        let (start, mut fx, mut drawn) = (Instant::now(), Timed { fx: stage.fx.over(&stage.level.world), cost: Cost::default() }, Cost::default());
        match ui {
            Some(ui) => self.renderer.render(cb, view, Some(&mut fx), Some(&mut |e| drawn.time(Part::UiDraw, || ui.draw(e))), target),
            None => self.renderer.render(cb, view, Some(&mut fx), None, target),
        }
        let (fx, ui) = (fx.cost.0[Part::Fx as usize], drawn.0[Part::UiDraw as usize]);
        self.cost.0[Part::Fx as usize] += fx;
        self.cost.0[Part::UiDraw as usize] += ui;
        self.cost.0[Part::Render as usize] += start.elapsed().as_secs_f32() * 1e3 - fx - ui;
    }
}

fn spawn(name: &str, f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().name(name.into()).spawn(f).expect("thread");
}
fn read(cache: PathBuf, id: LevelId) -> Receiver<Level> {
    let (tx, rx) = channel();
    spawn("spare world", move || {
        let _ = tx.send(world::load_level(&cache, id));
    });
    rx
}

fn assets(cache: &Path) -> Assets {
    let m = models::load(cache);
    RendererAssets {
        rider: m.rider,
        rider_shadow: m.rider_shadow,
        trees: m.trees,
        needles: gfx::Image { w: m.needles.w as usize, h: m.needles.h as usize, mips: m.needles.mips as usize, rgba: m.needles.rgba },
        props: m.props,
        bulb: m.bulb,
    }
    .with(StoryAssets { bear: m.bear, bear_shadow: m.bear_shadow, skier: m.skier, skier_shadow: m.skier_shadow, stage: m.stage, light_orb: m.light_orb, rail: Some(models::rail), ..StoryAssets::default() })
}
