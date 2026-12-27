//! Мир, физика, рендер, эффекты и звук вместе. Остальное приложение видит только это.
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

/// Всё, что меняется вместе с уровнем. Собирается в стороне и целиком подменяет прежнее.
struct Stage {
    level: Level,
    sim: Sim,
    auto: Autopilot,
    quest: Quest,
    fx: Fx,
    moves: Moves,
    boom: Boom,
    ahead: Ahead,
    /// Райдер ещё не трогался с места старта.
    fresh: bool,
}
impl Stage {
    fn new(gpu: &Gpu, builder: Option<&LevelBuilder>, kit: Arc<fx::Kit>, shared: Option<fx::Shared>, mut level: Level, ride: &Ride) -> (Self, Option<LevelScene>) {
        let homes = homes(&level.world, ride);
        // Следующий участок собирается при живом прошлом, поэтому по очереди: дальние горы, потом сцена, и всё, что
        // уже в видеопамяти, сразу уходит из обычной. Физике и эффектам от карт света нужны только их размеры.
        let mut ready = None;
        if let Some(b) = builder.filter(|_| shared.is_some()) {
            let far = b.far(&level.world, &level.data, &homes);
            (level.world.far.data, level.world.far_sun_horizon.data) = Default::default();
            ready = Some(b.build_on(far, &level.world, &level.data));
            (level.world.sun_horizon.data, level.world.lamp_map.data) = Default::default();
        }
        // Потоки набора, а не свои: участок в пути собирается в наборе фоновых, и быстрые ядра остаются езде.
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
    /// Другой герой, режим или условия. Место и ход райдера остаются.
    fn set_ride(&mut self, ride: &Ride) {
        self.sim.set_ride(&self.level.world, ride);
        self.sim.set_through(ride.onward().is_some());
        self.fx.set_ride(ride);
    }
    fn parts<'a>(&'a mut self, push: &'a mut f32, state: &'a mut FrameState) -> Parts<'a> {
        Parts { sim: &mut self.sim, quest: &mut self.quest, auto: &mut self.auto, moves: &mut self.moves, boom: &mut self.boom, push, state }
    }
    /// Дальние горы и запечённый свет уже в видеопамяти, физике и звуку они не нужны.
    fn release(&mut self) {
        let w = &mut self.level.world;
        (w.far, w.far_sun_horizon, w.sun_horizon, w.lamp_map) = Default::default();
    }
}
/// Движения факельщиков: полсекунды настоящей физики, и только для уровня, где они едут. Записанное однажды остаётся.
fn crew(id: LevelId) -> Option<Arc<core3d::crew::Moves>> {
    static MOVES: std::sync::OnceLock<Arc<core3d::crew::Moves>> = std::sync::OnceLock::new();
    (id.info().mates > 0).then(|| MOVES.get_or_init(|| Arc::new(sim::crew::moves())).clone())
}

struct Arrival {
    /// Каким спуск был, когда уровень начали собирать.
    ride: Ride,
    stage: Stage,
    scene: LevelScene,
    ear: audio::Ear,
    crew: Option<Arc<core3d::crew::Moves>>,
}
unsafe impl Send for Arrival {}
impl Arrival {
    /// Собрать уровень целиком. Зовётся в своём потоке.
    fn build(gpu: &Gpu, builder: &LevelBuilder, kit: Arc<fx::Kit>, shared: Option<fx::Shared>, mut level: Level, ride: Ride) -> Self {
        if ride.trip.is_some() {
            crate::forks::mark(&mut level);
        }
        let id = level.data.id;
        let (made, crew) = rayon::join(|| Moved(Stage::new(gpu, Some(builder), kit, shared, level, &ride)), || crew(id));
        let (mut stage, scene) = made.take();
        // Сразу, а не на въезде: следующий участок ждёт у ворот до минуты, и всё это время в памяти их два.
        stage.release();
        let ear = audio::Ear::new(&stage.level.world, &stage.level.data);
        Self { ride, stage, scene: scene.expect("сцена"), ear, crew }
    }
}

pub struct Game {
    gpu: Gpu,
    cache: PathBuf,
    renderer: Renderer,
    /// Высота кадра и качество, под которые подобран масштаб рендера.
    height: usize,
    look: Quality,
    builder: LevelBuilder,
    kit: Arc<fx::Kit>,
    audio: Option<audio::Audio>,
    ride: Ride,
    /// Пусто, только пока под затемнением один уровень сменяется другим.
    stage: Option<Stage>,
    /// Мир следующего уровня, прочитанный заранее.
    spare: Option<(LevelId, Receiver<Level>)>,
    coming: Option<(LevelId, Receiver<Arrival>, Instant)>,
    /// Следующий участок долгого спуска: собирается, пока едут этот.
    next: Option<(LevelId, Receiver<Arrival>)>,
    /// Счёт, с которым начат нынешний участок.
    carry: Carry,
    /// Только что въехали в следующий участок.
    crossed: bool,
    /// Ждать следующий участок у ворот, а не ехать дальше по старому: проверкам нужен один и тот же спуск каждый раз.
    pub strict: bool,
    state: FrameState,
    calm: Actors,
    /// Игрок просил меньше движения: порывы метели не ходят.
    still: bool,
    /// Оттолкнуться после старта: сам райдер на вершине стоит.
    push: f32,
    paused: bool,
    frozen: bool,
    tape: Rewind,
    pub ghost: Ghost,
    /// Во что герой одет: с этим его призрак и запомнит.
    outfit: usize,
    /// Время последнего кадра езды или меню, с.
    dt: f32,
    /// Кнопку перемотки держат.
    held: bool,
    /// Первый кадр после перемотки: звук не должен принять перестановку за рывок.
    resumed: bool,
    /// Трюк, который только что закончился.
    trick: Option<Trick>,
    /// Время кадра по частям; забирает и обнуляет тот, кто рисует.
    pub cost: Cost,
}
// Собирается в потоке загрузки и ровно один раз переезжает в главный. Объекты Metal это допускают.
unsafe impl Send for Game {}

/// Эффекты с секундомером: рендер вызывает их из середины своей работы.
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
/// Масштабы подобраны под экран MacBook, где пикселей почти две тысячи строк. На обычном мониторе те же доли дали бы
/// мыло, поэтому там они растут настолько, чтобы рисовалось столько же пикселей, но не больше самого экрана.
fn fit(c: RenderConfig, q: Quality, out: usize) -> RenderConfig {
    if cfg!(metal) {
        return c;
    }
    let base = config(q, 0.0);
    let k = (1964.0 / out.max(1) as f32).clamp(1.0, 2.0);
    RenderConfig { scale: (base.scale * k).min(1.0), min_scale: (base.min_scale * k.min(1.4)).min(1.0), ..c }
}

/// Где кончается каждый участок долгого спуска, сверху вниз: по этим точкам рендер выравнивает дальние склоны.
/// Участки одной горы одинаковой длины и стоят друг под другом, поэтому хватает того мира, который уже есть.
fn homes(w: &World, ride: &Ride) -> Vec<Vec2> {
    let long = ((w.finish.z - w.spawn.z) / 100.0).round() * 100.0;
    let end = (w.finish.z / 100.0).round() * 100.0;
    (0..ride.parts().len()).map(|i| vec2(0.0, end + long * (i as f32 - ride.part() as f32))).collect()
}

const PUSH: f32 = 1.6;
/// Скорость, с которой возвращаются на трассу, м/с.
const RETURN_SPEED: f32 = 5.0;
const ROLL_SPEED: f32 = 8.0;
/// Доля участка, после которой собирается следующий. Два уровня рядом стоят памяти, поэтому не с самого начала, а
/// запас до ворот всё равно больше полуминуты при сборке в пару секунд.
const AHEAD: f32 = 0.70;

impl Game {
    /// Долгий спуск начинается с того участка, который назван в `ride.level`, или с первого.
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
            let w = w.join().expect("мир");
            progress.step(0.35, 0.6);
            (w, a.join().expect("модели"))
        });
        progress.step(0.6, 0.97);
        // Шейдеры рендера и эффектов собираются одновременно: это самая долгая часть запуска с готовым кешем.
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
            (r.join().expect("рендер").take(), (fx, sim, auto, quest), crew.join().expect("спутники"))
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

    // ---- уровни ----

    /// Загруженный уровень или долгий спуск целиком; пусто во время смены.
    pub fn level(&self) -> Option<LevelId> {
        self.stage.as_ref().map(|_| self.ride.whole())
    }
    /// Стоит ли уже то, что просят: этот уровень, а у долгого спуска ещё и тот же участок с тем же счётом.
    pub fn stands(&self, id: LevelId, from: Option<(LevelId, Carry)>) -> bool {
        self.level() == Some(id) && from.is_none_or(|(part, carry)| (part, carry) == (self.ride.level, self.carry))
    }
    /// Прочитать мир уровня заранее. Держится только один такой, и только в обычной памяти.
    pub fn prepare(&mut self, id: LevelId) {
        if self.spare.as_ref().is_some_and(|s| s.0 == id) || self.stage.as_ref().is_some_and(|s| s.level.data.id == id) || self.coming.is_some() {
            return;
        }
        self.spare = Some((id, read(self.cache.clone(), id)));
    }
    /// Мир впрок не понадобился.
    pub fn forget(&mut self) {
        self.spare = None;
    }
    /// Отпустить старый уровень и собирать новый. Экран в это время тёмный: `render` рисует только интерфейс.
    /// `from`: участок долгого спуска и счёт, с которыми его начинают.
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
        spawn("уровень", move || {
            let level = ready.and_then(|r| r.recv().ok()).unwrap_or_else(|| world::load_level(&cache, id));
            let _ = tx.send(Arrival::build(&gpu, &builder, kit, None, level, ride));
        });
        self.coming = Some((whole, rx, Instant::now()));
    }
    /// Какой уровень собирается и сколько уже, с.
    pub fn coming(&self) -> Option<(LevelId, f32)> {
        self.coming.as_ref().map(|c| (c.0, c.2.elapsed().as_secs_f32()))
    }
    /// Забрать готовый уровень. true ровно один раз, когда он встал на место.
    pub fn arrive(&mut self) -> bool {
        let Some((_, rx, _)) = &self.coming else { return false };
        let Arrival { ride, mut stage, scene, crew, .. } = match rx.try_recv() {
            Ok(a) => a,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => panic!("уровень не собрался"),
        };
        self.coming = None;
        if ride != self.ride {
            // Героя или режим сменили, пока уровень собирался.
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
    // ---- долгий спуск ----

    /// Собрать следующий участок заранее и въехать в него у ворот. Снег, лес и координаты у соседей общие, поэтому
    /// подменяется всё сразу и на ходу: ход, поза, камера, след и частицы переходят как есть.
    fn go_on(&mut self) {
        let (Some(id), Some(st)) = (self.ride.onward(), &self.stage) else { return };
        if self.next.is_none() && st.sim.progress(&st.level.world) > AHEAD {
            let (tx, rx) = channel();
            let (gpu, builder, kit, cache, ride) = (self.gpu.clone(), self.builder.clone(), self.kit.clone(), self.cache.clone(), Ride { level: id, ..self.ride });
            let shared = st.fx.share();
            spawn("участок", move || {
                // Идёт езда: сборка не должна отнимать у неё быстрые ядра.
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
        // На перилах и в кувырке ждём: они помнят мир, в котором начались. Общего снега за воротами хватает.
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
        // Прошлое осталось в другом мире: отмотать можно до самых ворот, но не за них.
        self.tape.clear();
        self.stage = Some(stage);
        // Освобождение старого мира это миллисекунды: в кадре им не место.
        let old = Moved((old, scene, ear));
        spawn("прошлый участок", move || drop(old.take()));
    }
    /// Участок и счёт, если в этом кадре въехали в следующий.
    pub fn take_crossing(&mut self) -> Option<(LevelId, Carry)> {
        std::mem::take(&mut self.crossed).then_some((self.ride.level, self.carry))
    }
    /// Доля всего пути: у долгого спуска по всем участкам, у обычного уровня то же, что `progress`.
    pub fn journey(&self) -> f32 {
        (self.ride.part() as f32 + self.progress()) / self.ride.parts().len().max(1) as f32
    }

    /// Построить недостающие уровни, пока игрок на первом: дальше они только читаются с диска.
    pub fn fill_cache(cache: PathBuf) {
        spawn("запас", move || {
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
    /// Вал лавины только что накатил: момент оглянуться.
    pub fn looming(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.quest.glance().is_some())
    }
    /// Скоро ли прыжок, перила или препятствие и сколько секунд до финиша.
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
    /// Огоньки, цели и время спуска на эту минуту.
    pub fn report(&self) -> Option<Report> {
        self.stage.as_ref().map(|s| s.quest.report(&s.level))
    }
    pub fn progress(&self) -> f32 {
        self.stage.as_ref().map_or(0.0, |s| s.sim.progress(&s.level.world))
    }
    pub fn stats(&self) -> gfx::Stats {
        self.renderer.stats()
    }
    /// Доехал до конца и остановился.
    pub fn at_finish(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.sim.finished())
    }
    /// Сколько дрожи отдать камере, 0..1: земля под ногами и сама доска на скорости.
    pub fn rumble(&self) -> f32 {
        self.stage.as_ref().filter(|_| !self.tape.active()).map_or(0.0, |s| s.quest.actors().rumble.max(s.sim.rattle()))
    }
    pub fn grinding(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| moves::grind(&s.sim).is_some())
    }
    /// Просьбы уровня. Забирать до `None` после каждого шага.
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
    /// Настройки эффектов живут вместе с уровнем, поэтому ставятся и после его смены.
    fn quality(&mut self, q: Quality, blur: f32) {
        if let Some(s) = &mut self.stage {
            s.fx.quality = if q == Quality::Quiet { 0.5 } else { 1.0 };
            s.fx.speed_lines = blur;
            s.fx.calm = self.still;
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
    /// Мир замер под настройками, открытыми не из паузы: шорох ещё катящегося райдера не должен тянуться.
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
    /// Во что герой одет. Мир и лента перемотки об этом не знают, поэтому это не часть `Ride`.
    pub fn dress(&mut self, l: Look) {
        if !l.shut {
            self.outfit = l.outfit as usize;
        }
        self.renderer.set_look(l);
    }
    pub fn ride_info(&self) -> &Ride {
        &self.ride
    }
    /// Герой, режим и условия спуска: отсюда они расходятся по всем частям. Уровень меняют только `leave_for` и ворота долгого спуска.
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
            // Прошлое было с другим героем или при другом небе.
            self.tape.clear();
            s.set_ride(&ride);
            if anew {
                self.summon();
            }
        }
    }
    /// Спуск с начала: своя запись чиста, а лучший спуск этого героя здесь поедет рядом.
    fn summon(&mut self) {
        if let Some(s) = &self.stage {
            // В долгом спуске призрака нет: путь там выбирают сами, а его участок не должен переписать запись уровня.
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

    // ---- перемотка ----

    /// Держат ли кнопку перемотки. Действует со следующего кадра езды.
    pub fn hold_back(&mut self, held: bool) {
        self.held = held;
    }
    /// Лента сейчас идёт назад.
    pub fn rewinding(&self) -> bool {
        self.tape.active()
    }
    /// Сколько прошлого можно отмотать, 0..1.
    pub fn stock(&self) -> f32 {
        self.tape.stock()
    }
    /// Темнота вокруг старой перестановки, пока лента идёт через неё.
    pub fn dark(&self) -> f32 {
        self.tape.dark()
    }
    /// Финиш уровня уже пересечён.
    pub fn over(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.quest.finished())
    }
    /// Кадр перемотки. `None`: лента показала своё, ехать не надо. Иначе время, на которое ехать.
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
    /// Тронуться со старта. `rolling`: спуск продолжает прошлый уровень, поэтому из темноты выезжают уже на ходу.
    pub fn launch(&mut self, rolling: bool) {
        self.push = PUSH;
        // Призрака могли попросить, пока стояли на старте.
        self.summon();
        if rolling && self.ride.level.info().rolling {
            self.put(0.0, ROLL_SPEED);
        }
        if let Some(s) = &mut self.stage {
            s.fresh = false;
        }
    }
    /// Стоит на старте этого уровня: можно ехать без затемнения.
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
    /// Райдер стоит, а мир вокруг живёт.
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
    /// Вернуться на трассу: на трассе к контрольной точке (придёт `Order::ReturnTo`), на вольной горе
    /// рядом с местом остановки. true, если переставлять надо самим.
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
        // Чуть выше по склону: место, где застрял, остаётся впереди и видно.
        self.put((self.progress() - 0.004).max(0.0), RETURN_SPEED);
    }
    pub fn return_to(&mut self, progress: f32) {
        self.put(progress, RETURN_SPEED);
    }
    /// Уровень сначала; у долгого спуска участок, который стоит сейчас.
    pub fn restart(&mut self) {
        let ride = self.ride;
        let Some(s) = &mut self.stage else { return };
        s.sim.respawn(&s.level.world);
        s.auto = Autopilot::new(&s.level.world);
        // Уровень тот же, поэтому подсказки, которые уже звучали, молчат.
        s.quest = s.quest.again(&s.level, &ride);
        s.fx.reset();
        s.moves.reset();
        s.boom = Boom::default();
        self.tape.clear();
        s.fresh = true;
        (self.trick, self.push) = (None, 0.0);
        self.summon();
    }
    /// Кадр автопилота.
    pub fn autopilot(&mut self, dt: f32) {
        let Some(dt) = self.turn(dt) else { return };
        let Some(s) = &mut self.stage else { return };
        self.cost.time(Part::Auto, || s.auto.watch(&s.level.world, s.quest.actors()));
        // Сразу после рестарта состояние ещё от прошлого спуска: по нему ехать нельзя, иначе спуск не повторится.
        let input = if std::mem::take(&mut s.fresh) { Input::default() } else { self.cost.time(Part::Auto, || s.auto.input(&s.level.world, &self.state)) };
        self.step(&input, dt);
    }
    /// Автопилот без игры вокруг (снимки, замер): догнали, значит сразу к контрольной точке.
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

    /// `view` это состояние кадра, возможно, с другой камерой.
    pub fn render(&mut self, cb: &CommandBuffer, view: &FrameState, ui: Option<&mut Ui>, target: &Texture) {
        let Some(stage) = &mut self.stage else {
            // Уровень меняется: рисуется только интерфейс.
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
    std::thread::Builder::new().name(name.into()).spawn(f).expect("поток");
}
fn read(cache: PathBuf, id: LevelId) -> Receiver<Level> {
    let (tx, rx) = channel();
    spawn("мир впрок", move || {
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
