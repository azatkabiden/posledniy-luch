//! Snow effects: the track of the board, spray, snowfall, drifting snow, chimney smoke, the fire, level
//! events.
//!
//! The GPU computes all the motion. Once a frame the processor decides how much snow flies and from where,
//! and remembers only the numbers of the living particles, so a frame allocates no memory and reads nothing
//! back.
#![cfg_attr(not(metal), allow(unused_unsafe))]
mod events;
mod pool;
mod spray;
mod trail;

use bytemuck::{Pod, Zeroable};
use core3d::{
    actors::Actors,
    atmosphere::smooth,
    frame::{BoardContact, FrameState},
    level::LevelData,
    ride::Ride,
    noise::Rng,
    rig::Bone,
    scene::{PropKind, World},
};
use glam::{IVec4, Vec2, Vec3, Vec4};
use gpu::{NSString, Buffer, CommandBuffer, ComputeEncoder, ComputePso, DepthState, Frame, Gpu, RenderEncoder, RenderPso, SceneEffects, Texture, mtl::*, slots, targets};
use pool::Pool;
use spray::{Bursts, Spray};
use std::{ffi::c_void, ptr::NonNull, sync::Arc};
use trail::{Strokes, Trail};

pub use events::Grind;
use events::{AvalancheU, Events};

const GRAINS: u32 = 1 << 15;
const DUST: u32 = 1 << 12;
/// The density grid: matches `GRID` in particles.metal.
const GRID: [usize; 3] = [64, 20, 64];
const GRID_CELL: f32 = 0.30;
const PARTICLE: usize = 64;
const SMOKE_PUFFS: usize = 26;
const FLAMES: usize = 10;
const SPARKS: usize = 36;
const RIBBONS: u32 = 90;
/// Layers of the snowfall: size of the box, flakes at full strength, how far they flutter.
const FLAKES: [(f32, f32, f32); 3] = [(5.0, 60.0, 0.05), (16.0, 1150.0, 0.12), (46.0, 5200.0, 0.25)];
const HOPPERS: (f32, f32) = (24.0, 2600.0);
/// They match `STARS` and `SHELL_PUFFS` in events.metal.
const STARS: usize = 240;
const SHELL_PUFFS: usize = 7;
const RUSH: f32 = 300.0;
/// Half width of the band in which the rewind erases the trail: a board across its heading together with the
/// berm.
const WIPE: f32 = 1.35;
/// How many times smaller than the frame the avalanche picture is along each axis.
const COARSE: f32 = 3.0;

/// The layout = `FxU` in particles.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FxU {
    hmap: Vec4,
    hsize: IVec4,
    horizon: Vec4,
    grid_prev: Vec4,
    grid_cur: Vec4,
    wind: Vec4,
    drift: Vec4,
    drift_prev: Vec4,
    ground: Vec4,
    board: [Vec4; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct AirU {
    size: f32,
    amount: f32,
    sway: f32,
    salt: u32,
    count: u32,
    kind: u32,
    streak: f32,
    _pad: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DrawU {
    first: u32,
    step: i32,
    mask: u32,
    count: u32,
}

pub(crate) fn bytes<T: Pod>(e: &ComputeEncoder, slot: usize, v: &T) {
    let b = bytemuck::bytes_of(v);
    unsafe { e.setBytes_length_atIndex(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), slot) }
}
fn vbytes<T: bytemuck::NoUninit>(e: &RenderEncoder, slot: usize, v: &[T]) {
    let b: &[u8] = bytemuck::cast_slice(v);
    unsafe { e.setVertexBytes_length_atIndex(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), slot) }
}

fn fbytes<T: Pod>(e: &RenderEncoder, slot: usize, v: &T) {
    let b = bytemuck::bytes_of(v);
    unsafe { e.setFragmentBytes_length_atIndex(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), slot) }
}

/// How much of what is alive now (for debugging and measurements).
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub dust: u32,
    pub grains: u32,
}

struct Pipes {
    emit: ComputePso,
    dust: ComputePso,
    grain: ComputePso,
    grain_light: ComputePso,
    shade: ComputePso,
    draw_shade: RenderPso,
    draw_dust: RenderPso,
    draw_grain: RenderPso,
    draw_flake: RenderPso,
    draw_ribbon: RenderPso,
    draw_smoke: RenderPso,
    draw_fire: RenderPso,
    draw_spark: RenderPso,
    /// The avalanche into its own reduced picture, and its overlay on the frame.
    cloud: RenderPso,
    draw_over: RenderPso,
    draw_clod: RenderPso,
    draw_star: RenderPso,
    draw_shell: RenderPso,
    draw_rush: RenderPso,
    depth: DepthState,
    always: DepthState,
}

/// The reduced picture of the cloud: colour with alpha, and depth multiplied by alpha.
struct Coarse {
    color: Texture,
    depth: Texture,
}
impl Coarse {
    fn new(gpu: &Gpu, w: usize, h: usize) -> Self {
        let make = |f| gpu.texture(f, w, h, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Private, false);
        Self { color: make(MTLPixelFormat::RGBA16Float), depth: make(MTLPixelFormat::R16Float) }
    }
}

/// Pipelines and baked textures: the same for all levels. Building them anew at every level change takes
/// long.
pub struct Kit {
    pipes: Pipes,
    trail: trail::Pipes,
    puff: [Texture; 2],
    noise: Texture,
    curl: Texture,
    quads: Buffer,
}
// Metal objects may be passed between threads; objc2 simply does not declare this for resources.
unsafe impl Send for Kit {}
unsafe impl Sync for Kit {}
impl Kit {
    pub fn new(gpu: &Gpu) -> Arc<Self> {
        let lib = gpu.library("fx", SHADERS);
        let (puff, noise, curl) = bake(gpu, &lib);
        let mut quads = Vec::with_capacity(GRAINS as usize * 6);
        for i in 0..GRAINS {
            quads.extend([0, 1, 2, 2, 1, 3].map(|k| i * 4 + k));
        }
        Arc::new(Self { pipes: Pipes::new(gpu, &lib), trail: trail::Pipes::new(gpu, &lib), puff, noise, curl, quads: gpu.buffer(&quads) })
    }
}

pub struct Fx {
    /// Share of the particles: 1 the full picture, 0.5 sparing. Can be changed on the fly.
    pub quality: f32,
    /// Multiplier of the snowfall strength (a matter of taste, 0 switches it off).
    pub snowfall: f32,
    /// What run this is: the weather effects look here.
    pub ride: Ride,
    /// Strength of the snow streaks at speed (a matter of taste, 0 switches them off).
    pub speed_lines: f32,
    /// Bits: 1 smoke, 2 drifting snow, 4 dust, 8 grains, 16 fire, 32 snowfall, 64 cloud shadow, 128
    /// avalanche, 256 salvos, 512 streaks. Only for measurements.
    #[doc(hidden)]
    pub parts: u32,
    /// The player asked for less motion: the blizzard draws no streaks near the camera.
    pub calm: bool,
    /// Strength of the blizzard and the gust in this frame.
    storm: Vec2,
    gpu: Gpu,
    kit: Arc<Kit>,
    events: Events,
    /// The right ski; `None` on a snowboard.
    second: Option<BoardContact>,
    strokes: Strokes,
    /// A rewind is in progress: how many times faster than usual the world runs backwards.
    back: Option<f32>,
    /// The old trail the rewind draws again.
    old: Strokes,
    /// The place passed in the previous frame of the rewind.
    wiped: Option<Vec3>,
    /// The age of the particles. Separate from `clock`: that one goes backwards during a rewind.
    age: f32,
    coarse: Option<Coarse>,
    avalanche: Option<(AvalancheU, bool)>,
    trail: Trail,
    spray: Spray,
    bursts: Bursts,
    dust: Pool,
    grains: Pool,
    dust_buf: Buffer,
    grain_buf: Buffer,
    /// Two density grids: we write into one and read the previous one.
    grids: [Buffer; 2],
    /// The shadow of the dust cloud on the snow.
    shade: Texture,
    grid_org: Vec4,
    flip: usize,
    /// Height and sun horizon: the same textures the renderer draws the terrain from.
    ground_tex: Option<[Texture; 2]>,
    rock_tex: Texture,
    smoke: Vec<Vec4>,
    fires: Vec<Vec4>,
    near_smoke: Vec<Vec4>,
    near_fires: Vec<Vec4>,
    /// The companions' torches in this frame.
    torches: Vec<Vec4>,
    u: FxU,
    clock: f32,
    wind: Option<Vec3>,
    drift: Vec3,
    ground: Vec3,
    /// Rounds a fractional number of births at random: the stream does not depend on the frame rate.
    dice: Rng,
    back_first: bool,
    /// The sun is still above the horizon.
    sun: bool,
}

const SHADERS: &str = concat!(include_str!("../shaders/trail.metal"), "\n", include_str!("../shaders/bake.metal"), "\n", include_str!("../shaders/particles.metal"), "\n", include_str!("../shaders/air.metal"), "\n", include_str!("../shaders/events.metal"));

/// The trail and particles, which pass to the next section on entering it anyway. Copies of its own would
/// cost it twenty-five megabytes while it waits at the gate.
pub struct Shared {
    trail: [Texture; 2],
    dust: Buffer,
    grain: Buffer,
    grids: [Buffer; 2],
    shade: Texture,
}
// Metal objects may be passed between threads; objc2 simply does not declare this for resources.
unsafe impl Send for Shared {}

impl Fx {
    pub fn new(gpu: &Gpu, world: &World) -> Self {
        Self::with(gpu, Kit::new(gpu), world, None)
    }
    /// Effects of a level on the ready pipelines of the previous one, and for the next section of the long
    /// way down in its memory too.
    pub fn with(gpu: &Gpu, kit: Arc<Kit>, world: &World, shared: Option<Shared>) -> Self {
        let (h, hz, sf) = (&world.near, &world.sun_horizon, &world.surface);
        let rock: Vec<u8> = sf.data.iter().map(|s| s.split().0.rock).collect();
        let rock_tex = gpu.texture_from(MTLPixelFormat::R8Unorm, sf.w, sf.h, 1, &rock, false);
        let smoke: Vec<Vec4> = world.smoke.iter().enumerate().map(|(i, p)| p.extend((i as f32 * 0.618).fract())).collect();
        let fires: Vec<Vec4> = world.props.iter().filter(|p| p.kind == PropKind::FirePit).map(|p| (p.pos + Vec3::Y * 0.12 * p.scale).extend(p.scale)).collect();
        let grid_bytes = GRID.iter().product::<usize>() * 4;
        let zero = |b: Buffer| {
            let cb = gpu.queue.commandBuffer().unwrap();
            let e = cb.blitCommandEncoder().unwrap();
            e.fillBuffer_range_value(&b, gpu::range(0, b.length()), 0);
            e.endEncoding();
            cb.commit();
            b
        };
        let Shared { trail, dust, grain, grids, shade } = shared.unwrap_or_else(|| Shared {
            trail: Trail::maps(gpu),
            dust: gpu.private_buffer(DUST as usize * PARTICLE),
            grain: gpu.private_buffer(GRAINS as usize * PARTICLE),
            grids: std::array::from_fn(|_| zero(gpu.private_buffer(grid_bytes))),
            shade: gpu.texture(MTLPixelFormat::R16Float, GRID[0], GRID[2], MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite, MTLStorageMode::Private, false),
        });
        Self {
            quality: 1.0,
            snowfall: 1.0,
            ride: Ride::default(),
            speed_lines: 1.0,
            parts: !0,
            calm: false,
            storm: Vec2::ZERO,
            gpu: gpu.clone(),
            events: Events::new(sf.origin, sf.cell),
            second: None,
            strokes: Strokes::new(),
            back: None,
            old: Strokes::new(),
            wiped: None,
            age: 0.0,
            coarse: None,
            avalanche: None,
            trail: Trail::on(trail),
            spray: Spray::new(world),
            bursts: Bursts::new(),
            dust: Pool::new(DUST),
            grains: Pool::new(GRAINS),
            dust_buf: dust,
            grain_buf: grain,
            grids,
            grid_org: Vec4::new(0.0, 0.0, 0.0, GRID_CELL),
            shade,
            flip: 0,
            kit,
            ground_tex: None,
            rock_tex,
            near_smoke: Vec::with_capacity(smoke.len()),
            near_fires: Vec::with_capacity(16 + core3d::crew::MAX_MATES),
            torches: Vec::with_capacity(core3d::crew::MAX_MATES),
            smoke,
            fires,
            u: FxU {
                hmap: Vec4::new(h.origin.x, h.origin.y, 1.0 / h.cell, 0.0),
                hsize: IVec4::new(h.w as i32, h.h as i32, hz.w.max(1) as i32, hz.h.max(1) as i32),
                horizon: Vec4::new(hz.origin.x, hz.origin.y, 1.0 / if hz.cell > 0.0 { hz.cell } else { 1.0 }, 0.0),
                ..Zeroable::zeroed()
            },
            clock: 0.0,
            wind: None,
            drift: Vec3::ZERO,
            ground: Vec3::ZERO,
            dice: Rng(0x7a11),
            back_first: true,
            sun: false,
        }
    }

    /// Memory for the next section: until `carry_on` only this one writes into it.
    pub fn share(&self) -> Shared {
        Shared { trail: self.trail.maps.clone(), dust: self.dust_buf.clone(), grain: self.grain_buf.clone(), grids: self.grids.clone(), shade: self.shade.clone() }
    }
    /// Pipelines for the next level.
    pub fn kit(&self) -> Arc<Kit> {
        self.kit.clone()
    }
    /// The effects over this world: this is the form the renderer takes them in. `Fx` keeps no copy of the
    /// terrain.
    pub fn over<'a>(&'a mut self, world: &'a World) -> Over<'a> {
        Over { fx: self, world }
    }

    /// Respawn: erase the trail and everything in the air.
    pub fn reset(&mut self) {
        self.trail.reset();
        self.spray.reset();
        self.dust.clear();
        self.grains.clear();
        self.events.reset();
        self.avalanche = None;
        (self.back, self.wiped) = (None, None);
        self.old.clear();
    }

    /// Rewind: `Some` is how many times faster than usual the world runs backwards, `None` is forwards again.
    /// Snowfall, smoke and drifting snow go backwards with the world. Spray never does: it settles quickly,
    /// and there is no new spray. The trail ahead of the rider is covered with snow.
    pub fn rewind(&mut self, back: Option<f32>) {
        if back.is_none() && self.back.is_some() {
            self.wiped = None;
            self.spray.reset();
            self.events.settle();
        }
        self.back = back;
    }
    /// Draws the old trail again: points in order, `first` starts a new line.
    pub fn retrace(&mut self, s: &FrameState, second: Option<&BoardContact>, first: bool, height: &core3d::grid::Grid<f32>) {
        if first {
            self.trail.pen = Default::default();
        }
        self.trail.pen.strokes(s, second, height, &mut self.old);
    }

    /// Continues the effects of the neighbouring section: the trail, flying snow and wind carry over as they
    /// are. Both worlds stand in the same coordinates, and the trail maps and particles live in world ones,
    /// so nothing shows at the border.
    pub fn carry_on(&mut self, from: &mut Fx) {
        use std::mem::swap;
        swap(&mut self.trail, &mut from.trail);
        swap(&mut self.dust, &mut from.dust);
        swap(&mut self.grains, &mut from.grains);
        swap(&mut self.dust_buf, &mut from.dust_buf);
        swap(&mut self.grain_buf, &mut from.grain_buf);
        swap(&mut self.grids, &mut from.grids);
        swap(&mut self.shade, &mut from.shade);
        swap(&mut self.coarse, &mut from.coarse);
        swap(&mut self.dice, &mut from.dice);
        (self.quality, self.speed_lines, self.parts, self.calm, self.second) = (from.quality, from.speed_lines, from.parts, from.calm, from.second);
        (self.storm, self.age, self.clock, self.wind, self.drift, self.ground) = (from.storm, from.age, from.clock, from.wind, from.drift, from.ground);
        (self.grid_org, self.flip, self.back_first, self.sun) = (from.grid_org, from.flip, from.back_first, from.sun);
        self.spray.carry_on(&from.spray);
        self.events.carry_on(&from.events);
    }
    /// The conditions of the run: weather and aurora.
    pub fn set_ride(&mut self, r: &Ride) {
        self.ride = *r;
    }
    /// The level props: checkpoint beacons and snow guns. Call it after `new` and when the level changes.
    pub fn level(&mut self, l: &LevelData) {
        self.events.level(l);
    }
    /// The slide along a rail in this frame; `None` when the rider is not on a rail. Call it before the
    /// frame.
    pub fn grind(&mut self, g: Option<Grind>) {
        self.events.grind = g;
    }
    /// Contact of the right ski (the left one is in `FrameState::contact`); `None` brings back the board.
    pub fn ski(&mut self, right: Option<BoardContact>) {
        self.second = right;
    }
    /// The flash of a salvo: colour and brightness to light the snow around with. Zero without fireworks.
    pub fn flash(&self) -> Vec3 {
        self.events.flash()
    }

    /// The atlas of puffs: for looking at in the example.
    #[doc(hidden)]
    pub fn atlas(&self) -> [&Texture; 2] {
        [&self.kit.puff[0], &self.kit.puff[1]]
    }

    pub fn stats(&self) -> Stats {
        Stats { dust: self.dust.live(), grains: self.grains.live() }
    }

    fn update_uniforms(&mut self, s: &FrameState, dt: f32) {
        // During a rewind the particles still age forwards, only faster, while the air runs the same way as
        // the world.
        let (own, dt) = match self.back {
            Some(k) => (dt * 3.0, -dt * k),
            None => (dt, dt),
        };
        self.age += own;
        self.clock += dt;
        // The gusts are smoothed: the column of smoke and the snowfall must not jerk along with the wind.
        let k = 1.0 - (-dt.abs() / 2.5).exp();
        let wind = self.wind.map_or(s.wind, |w| w.lerp(s.wind, k));
        self.wind = Some(wind);
        let prev = self.drift;
        self.drift += (wind * 0.75 + Vec3::NEG_Y * 0.85) * dt;
        self.ground += wind * 2.2 * dt;
        // The ridge is dry and windy, and towards the village the snowfall thickens.
        let fall = if s.tod < 0.36 { 0.24 + 0.06 * s.tod / 0.36 } else { 0.28 + 0.22 * smooth((s.tod - 0.36) / 0.5) };
        let snowfall = self.ride.now(s.storm).snowfall();
        let ridge = (1.0 - smooth((s.tod - 0.12) / 0.16)) * (wind.length() / 3.5).clamp(0.0, 1.2);
        // In a blizzard drifting snow runs everywhere and thickens with a gust.
        let ridge = ridge.max(self.storm.x * (0.45 + 0.75 * self.storm.y));
        let back = s.pose.pos(Bone::Board) - s.velocity.normalize_or_zero() * 4.0;
        let org = (back - Vec3::new(GRID[0] as f32 * 0.5, 6.0, GRID[2] as f32 * 0.5) * GRID_CELL) / GRID_CELL;
        let old = self.grid_org;
        self.grid_org = (org.floor() * GRID_CELL).extend(GRID_CELL);
        let u = &mut self.u;
        u.grid_prev = old;
        u.grid_cur = self.grid_org;
        u.wind = wind.extend(self.clock);
        u.drift = self.drift.extend(fall * self.snowfall * snowfall);
        u.drift_prev = prev.extend(own);
        u.ground = self.ground.extend(ridge);
        u.board = [Bone::BoardTail, Bone::BoardNose].map(|b| s.pose.pos(b).extend(0.0));
        self.back_first = s.camera.dir.dot(s.velocity) >= 0.0;
        let eye = s.camera.eye;
        self.near_smoke.clear();
        self.near_smoke.extend(self.smoke.iter().filter(|p| p.truncate().distance(eye) < 420.0));
        // Distant columns are drawn first.
        self.near_smoke.sort_unstable_by(|a, b| b.truncate().distance_squared(eye).total_cmp(&a.truncate().distance_squared(eye)));
        self.near_smoke.truncate(48);
        self.near_fires.clear();
        self.near_fires.extend(self.fires.iter().copied().chain((0..self.events.beacons.len()).map(|i| self.events.fire(i))).filter(|p| p.truncate().distance(eye) < 260.0).take(12));
        self.near_fires.extend(self.torches.iter().filter(|p| p.truncate().distance(eye) < 160.0));
        // A negative size: there is no flame, only warm light.
        self.near_fires.extend(self.events.glows.iter().flatten().map(|(p, t)| p.extend(-(1.0 - t / 0.9).max(0.0).powi(2))));
    }

    /// Whether there is a cloud that should cast a shadow by now.
    fn shaded(&self) -> bool {
        self.parts & 64 != 0 && self.sun && self.dust.live() > 0
    }

    /// The front of the avalanche into the reduced picture.
    fn roll(&mut self, cb: &CommandBuffer, s: &FrameState, frame: &Frame, frame_buffer: &Buffer) {
        self.avalanche = if self.parts & 128 != 0 { self.events.avalanche(s, frame.fwd.truncate()) } else { None };
        let Some((a, true)) = &mut self.avalanche else { return };
        let k = COARSE / (0.6 + 0.4 * self.quality);
        let (w, h) = ((frame.viewport.x / k).ceil().max(8.0) as usize, (frame.viewport.y / k).ceil().max(8.0) as usize);
        if self.coarse.as_ref().is_none_or(|c| c.color.width() < w || c.color.height() < h) {
            self.coarse = Some(Coarse::new(&self.gpu, w, h));
        }
        let c = self.coarse.as_ref().expect("picture");
        (a.view.z, a.view.w) = (w as f32 / c.color.width() as f32, h as f32 / c.color.height() as f32);
        let a = *a;
        let rp = MTLRenderPassDescriptor::new();
        for (i, t) in [&c.color, &c.depth].into_iter().enumerate() {
            let at = unsafe { rp.colorAttachments().objectAtIndexedSubscript(i) };
            at.setTexture(Some(t));
            at.setLoadAction(MTLLoadAction::Clear);
            at.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
            at.setStoreAction(MTLStoreAction::Store);
        }
        let e = cb.renderCommandEncoderWithDescriptor(&rp).expect("encoder");
        e.setLabel(Some(&NSString::from_str("avalanche")));
        e.setViewport(MTLViewport { originX: 0.0, originY: 0.0, width: w as f64, height: h as f64, znear: 0.0, zfar: 1.0 });
        e.setRenderPipelineState(&self.kit.pipes.cloud);
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setVertexTexture_atIndex(Some(&self.ground()[0]), 1);
            e.setFragmentTexture_atIndex(Some(&self.kit.puff[0]), 0);
            e.setFragmentTexture_atIndex(Some(&self.kit.puff[1]), 1);
            e.setFragmentTexture_atIndex(Some(&self.kit.noise), 2);
        }
        vbytes(&e, 2, &[a]);
        vbytes(&e, 3, &[self.u]);
        self.quads(&e, events::PUFFS);
        e.endEncoding();
    }

    /// Lays the picture of the avalanche or its veil over the frame.
    fn veil(&self, e: &RenderEncoder, a: AvalancheU) {
        e.setDepthStencilState(Some(&self.kit.pipes.always));
        e.setRenderPipelineState(&self.kit.pipes.draw_over);
        fbytes(e, 2, &a);
        fbytes(e, 3, &self.u);
        unsafe {
            e.setFragmentTexture_atIndex(Some(&self.rock_tex), 5);
            if let Some(c) = &self.coarse {
                e.setFragmentTexture_atIndex(Some(&c.color), 3);
                e.setFragmentTexture_atIndex(Some(&c.depth), 4);
            } else {
                e.setFragmentTexture_atIndex(Some(&self.kit.noise), 3);
                e.setFragmentTexture_atIndex(Some(&self.kit.noise), 4);
            }
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
    }

    fn snow(&self, e: &RenderEncoder, ridge: f32) {
        let p = &self.kit.pipes;
        let air = |size: f32, amount: f32, sway: f32, salt: u32, count: u32, kind: u32| AirU { size, amount, sway, salt, count, kind, streak: 0.0, _pad: 0.0 };
        e.setRenderPipelineState(&p.draw_flake);
        if ridge > 0.02 {
            let n = (HOPPERS.1 * ridge.min(1.0) * self.quality) as u32;
            vbytes(e, 2, &[air(HOPPERS.0, ridge.min(1.0), 0.0, 53, n, 1)]);
            self.quads(e, n);
        }
        let fall = self.u.drift.w / 0.62;
        let storm = self.storm.x;
        // The blizzard flies in streaks right by the camera, and distant flakes drown in the haze anyway.
        let share = [1.0 + if self.calm { 0.5 } else { 2.2 } * storm, 1.0, 1.0 - 0.35 * storm];
        let streak = if self.calm { 0.4 } else { 3.2 } * storm * (0.5 + 0.5 * self.storm.y);
        for (i, (size, count, sway)) in FLAKES.into_iter().enumerate() {
            let n = (count * fall * share[i] * (0.3 + 0.7 * self.quality)) as u32;
            if n > 0 {
                vbytes(e, 2, &[AirU { streak, ..air(size, 1.0, sway, 11 + 13 * i as u32, n, 0) }]);
                self.quads(e, n);
            }
        }
    }

    fn quads(&self, e: &RenderEncoder, n: u32) {
        unsafe {
            e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, n.min(GRAINS) as usize * 6, MTLIndexType::UInt32, &self.kit.quads, 0);
        }
    }
}

/// `Fx` together with the world they run over.
pub struct Over<'a> {
    fx: &'a mut Fx,
    world: &'a World,
}
impl SceneEffects for Over<'_> {
    fn actors(&mut self, a: &Actors) {
        self.fx.events.set(a);
    }
    fn torches(&mut self, fires: &[Vec4]) {
        self.fx.torches.clear();
        self.fx.torches.extend_from_slice(fires);
    }
    fn ground(&mut self, height: &Texture, horizon: &Texture) {
        self.fx.ground_tex = Some([height.clone(), horizon.clone()]);
    }
    fn compute(&mut self, cb: &CommandBuffer, state: &FrameState, frame: &Frame, frame_buffer: &Buffer) {
        self.fx.compute(self.world, cb, state, frame, frame_buffer);
    }
    fn draw(&mut self, enc: &RenderEncoder, frame_buffer: &Buffer) {
        self.fx.draw(enc, frame_buffer);
    }
    fn trail(&self) -> [&Texture; 2] {
        [&self.fx.trail.maps[0], &self.fx.trail.maps[1]]
    }
}

impl Fx {
    fn ground(&self) -> &[Texture; 2] {
        self.ground_tex.as_ref().expect("the renderer provides the terrain before the first frame")
    }

    fn compute(&mut self, world: &World, cb: &CommandBuffer, s: &FrameState, frame: &Frame, frame_buffer: &Buffer) {
        let dt = s.dt.clamp(0.0, 0.05);
        self.storm = Vec2::new(frame.air.y, frame.air.z);
        self.update_uniforms(s, dt);
        self.sun = frame.sun_color.x > 0.01;
        let e = cb.computeCommandEncoder().expect("encoder");
        e.setLabel(Some(&NSString::from_str("fx")));
        self.bursts.n = 0;
        self.strokes.clear();
        let board = s.pose.pos(Bone::Board);
        if let Some(k) = self.back {
            self.events.unwind(dt, dt * k);
            self.trail.encode(&self.kit.trail, &e, board, &[]);
            // In circles along what was passed in the frame, and then the old trail goes on top: it survives
            // even under the board itself.
            let from = self.wiped.replace(board).filter(|p| p.distance(board) < 8.0).unwrap_or(board);
            let n = (from.distance(board) / 0.8).ceil().max(1.0) as u32;
            (1..=n).for_each(|i| self.trail.wipe(&self.kit.trail, &e, from.lerp(board, i as f32 / n as f32), WIPE));
            for (p, r) in self.events.prints() {
                self.trail.wipe(&self.kit.trail, &e, p, r);
            }
            self.trail.encode(&self.kit.trail, &e, board, self.old.as_slice());
        } else {
            self.spray.emit(s, self.second.as_ref(), &world.near, &mut self.bursts);
            self.events.emit(s, &world.near, &world.surface, &mut self.bursts, &mut self.strokes);
            self.trail.pen.strokes(s, self.second.as_ref(), &world.near, &mut self.strokes);
            self.trail.encode(&self.kit.trail, &e, board, self.old.as_slice());
            self.trail.encode(&self.kit.trail, &e, board, self.strokes.as_slice());
        }
        self.old.clear();

        self.dust.expire(self.age);
        self.grains.expire(self.age);
        let (prev, cur) = (&self.grids[self.flip ^ 1], &self.grids[self.flip]);
        unsafe {
            e.setBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setBuffer_offset_atIndex(Some(prev), 0, 5);
            e.setBuffer_offset_atIndex(Some(cur), 0, 6);
            e.setTexture_atIndex(Some(&self.ground()[0]), 0);
            e.setTexture_atIndex(Some(&self.kit.curl), 1);
        }
        bytes(&e, 3, &self.u);
        let group = gpu::size(64, 1, 1);
        if self.bursts.n > 0 {
            e.setComputePipelineState(&self.kit.pipes.emit);
        }
        for i in 0..self.bursts.n {
            let b = &mut self.bursts.list[i];
            // The dust is thinned more carefully: there are few puffs, and each is noticeable.
            let q = if b.dust { 0.35 + 0.65 * self.quality } else { self.quality };
            let (pool, buf) = if b.dust { (&mut self.dust, &self.dust_buf) } else { (&mut self.grains, &self.grain_buf) };
            let (first, n) = pool.alloc((b.count * q + self.dice.f()) as u32, self.age, b.e.life.y);
            if n == 0 {
                continue;
            }
            (b.e.first, b.e.mask) = (first, pool.mask());
            bytes(&e, 2, &b.e);
            unsafe { e.setBuffer_offset_atIndex(Some(buf), 0, 4) };
            e.dispatchThreads_threadsPerThreadgroup(gpu::size(n as usize, 1, 1), group);
        }
        e.endEncoding();

        let b = cb.blitCommandEncoder().expect("encoder");
        b.fillBuffer_range_value(cur, gpu::range(0, cur.length()), 0);
        b.endEncoding();

        if self.dust.live() + self.grains.live() > 0 {
            let e = cb.computeCommandEncoder().expect("encoder");
            unsafe {
                e.setBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
                e.setBuffer_offset_atIndex(Some(prev), 0, 5);
                e.setBuffer_offset_atIndex(Some(cur), 0, 6);
                e.setTexture_atIndex(Some(&self.ground()[0]), 0);
                e.setTexture_atIndex(Some(&self.kit.curl), 1);
                e.setTexture_atIndex(Some(&self.trail.maps[0]), 2);
                e.setTexture_atIndex(Some(&self.shade), 3);
            }
            bytes(&e, 3, &self.u);
            let p = &self.kit.pipes;
            for (pool, buf, passes) in [(&self.dust, &self.dust_buf, &[&p.dust][..]), (&self.grains, &self.grain_buf, &[&p.grain, &p.grain_light][..])] {
                if pool.live() == 0 {
                    continue;
                }
                bytes(&e, 2, &[pool.tail(), pool.mask()]);
                unsafe { e.setBuffer_offset_atIndex(Some(buf), 0, 4) };
                for pso in passes {
                    e.setComputePipelineState(pso);
                    e.dispatchThreads_threadsPerThreadgroup(gpu::size(pool.live() as usize, 1, 1), group);
                }
            }
            if self.shaded() {
                e.setComputePipelineState(&self.kit.pipes.shade);
                e.dispatchThreads_threadsPerThreadgroup(gpu::size(GRID[0], GRID[2], 1), gpu::size(8, 8, 1));
            }
            e.endEncoding();
        }
        self.flip ^= 1;
        self.roll(cb, s, frame, frame_buffer);
    }

    fn draw(&mut self, e: &RenderEncoder, frame_buffer: &Buffer) {
        let p = &self.kit.pipes;
        e.setDepthStencilState(Some(&p.depth));
        e.setCullMode(MTLCullMode::None);
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setFragmentBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setVertexTexture_atIndex(Some(&self.ground()[1]), 0);
            e.setVertexTexture_atIndex(Some(&self.ground()[0]), 1);
            e.setFragmentTexture_atIndex(Some(&self.kit.puff[0]), 0);
            e.setFragmentTexture_atIndex(Some(&self.kit.puff[1]), 1);
            e.setFragmentTexture_atIndex(Some(&self.kit.noise), 2);
        }
        vbytes(e, 3, &[self.u]);
        let air = |size: f32, amount: f32, sway: f32, salt: u32, count: u32, kind: u32| AirU { size, amount, sway, salt, count, kind, streak: 0.0, _pad: 0.0 };

        if self.shaded() {
            e.setRenderPipelineState(&p.draw_shade);
            e.setDepthStencilState(Some(&p.always));
            unsafe {
                e.setVertexTexture_atIndex(Some(&self.shade), 2);
                e.setFragmentTexture_atIndex(Some(&self.shade), 3);
            }
            fbytes(e, 3, &self.u);
            self.quads(e, 32 * 32);
            e.setDepthStencilState(Some(&p.depth));
        }
        if self.parts & 1 != 0 && !self.near_smoke.is_empty() {
            e.setRenderPipelineState(&p.draw_smoke);
            vbytes(e, 2, &self.near_smoke);
            self.quads(e, (self.near_smoke.len() * SMOKE_PUFFS) as u32);
        }
        if let Some((a, true)) = self.avalanche {
            self.veil(e, AvalancheU { view: Vec4::new(a.view.x, 0.0, a.view.z, a.view.w), clock: a.clock.truncate().extend(0.0), ..a });
            e.setDepthStencilState(Some(&p.depth));
            e.setRenderPipelineState(&p.draw_clod);
            vbytes(e, 2, &[a]);
            self.quads(e, (events::CLODS as f32 * (0.4 + 0.6 * self.quality)) as u32);
        }
        if self.parts & 256 != 0 && !self.events.shells.is_empty() {
            let shells = &self.events.shells;
            vbytes(e, 2, shells);
            e.setRenderPipelineState(&p.draw_shell);
            self.quads(e, (shells.len() * SHELL_PUFFS) as u32);
            e.setRenderPipelineState(&p.draw_star);
            self.quads(e, (shells.len() * STARS) as u32);
        }
        let ridge = self.u.ground.w;
        if self.parts & 2 != 0 && ridge > 0.02 {
            let n = (RIBBONS as f32 * (0.5 + 0.5 * self.quality)) as u32;
            e.setRenderPipelineState(&p.draw_ribbon);
            vbytes(e, 2, &[air(56.0, ridge, 0.0, 91, n, 1)]);
            self.quads(e, n);
        }
        if self.parts & 4 != 0 && self.dust.live() > 0 {
            e.setRenderPipelineState(&p.draw_dust);
            // The ring is ordered by time of birth: this is enough in place of sorting, as the old ones are
            // nearer to the camera if it follows behind.
            let (first, step) = if self.back_first { (self.dust.head().wrapping_sub(1), -1) } else { (self.dust.tail(), 1) };
            vbytes(e, 2, &[DrawU { first, step, mask: self.dust.mask(), count: self.dust.live() }]);
            unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.dust_buf), 0, 4) };
            self.quads(e, self.dust.live());
        }
        if self.parts & 8 != 0 && self.grains.live() > 0 {
            e.setRenderPipelineState(&p.draw_grain);
            vbytes(e, 2, &[DrawU { first: self.grains.tail(), step: 1, mask: self.grains.mask(), count: self.grains.live() }]);
            unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.grain_buf), 0, 4) };
            self.quads(e, self.grains.live());
        }
        if self.parts & 16 != 0 && !self.near_fires.is_empty() {
            e.setRenderPipelineState(&p.draw_fire);
            vbytes(e, 2, &self.near_fires);
            self.quads(e, (self.near_fires.len() * FLAMES) as u32);
            e.setRenderPipelineState(&p.draw_spark);
            self.quads(e, (self.near_fires.len() * SPARKS) as u32);
        }
        if self.parts & 32 != 0 {
            self.snow(e, ridge);
        }
        let rush = self.events.rush.k.y * self.speed_lines;
        if self.parts & 512 != 0 && rush > 0.01 {
            e.setRenderPipelineState(&p.draw_rush);
            let mut u = self.events.rush;
            u.k.y = rush;
            vbytes(e, 2, &[u]);
            self.quads(e, (RUSH * (0.4 + 0.6 * self.quality)) as u32);
        }
        // The veil of the avalanche goes on top of everything.
        if let Some((a, _)) = self.avalanche.filter(|(a, _)| a.view.y > 0.004) {
            self.veil(e, AvalancheU { clock: Vec4::new(a.clock.x, a.clock.y, 0.0, a.clock.w), ..a });
        }
    }
}

/// Premultiplied alpha for both colour and motion: something translucent blends its vector with that of what
/// is behind it.
fn over_blend(a: &MTLRenderPipelineColorAttachmentDescriptor) {
    a.setBlendingEnabled(true);
    a.setSourceRGBBlendFactor(MTLBlendFactor::One);
    a.setSourceAlphaBlendFactor(MTLBlendFactor::One);
    a.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
    a.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
}

impl Pipes {
    fn new(gpu: &Gpu, lib: &gpu::Library) -> Self {
        let draw = |vs: &str, fs: &str| {
            let d = MTLRenderPipelineDescriptor::new();
            d.setLabel(Some(&NSString::from_str(vs)));
            d.setVertexFunction(Some(&gpu.function(lib, vs)));
            d.setFragmentFunction(Some(&gpu.function(lib, fs)));
            d.setDepthAttachmentPixelFormat(targets::DEPTH);
            for (i, f) in [targets::COLOR, targets::MOTION, targets::LINEAR_DEPTH].into_iter().enumerate() {
                let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) };
                a.setPixelFormat(f);
                if i == 2 {
                    a.setWriteMask(MTLColorWriteMask::empty());
                    continue;
                }
                over_blend(&a);
            }
            gpu.render_pipeline(&d)
        };
        let cloud = {
            let d = MTLRenderPipelineDescriptor::new();
            d.setVertexFunction(Some(&gpu.function(lib, "avalanche_vs")));
            d.setFragmentFunction(Some(&gpu.function(lib, "avalanche_fs")));
            for (i, f) in [MTLPixelFormat::RGBA16Float, MTLPixelFormat::R16Float].into_iter().enumerate() {
                let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) };
                a.setPixelFormat(f);
                over_blend(&a);
            }
            gpu.render_pipeline(&d)
        };
        let ds = MTLDepthStencilDescriptor::new();
        ds.setDepthCompareFunction(MTLCompareFunction::Greater);
        ds.setDepthWriteEnabled(false);
        let any = MTLDepthStencilDescriptor::new();
        any.setDepthCompareFunction(MTLCompareFunction::Always);
        Self {
            emit: gpu.compute(lib, "fx_emit"),
            dust: gpu.compute(lib, "fx_dust"),
            grain: gpu.compute(lib, "fx_grain"),
            grain_light: gpu.compute(lib, "fx_grain_light"),
            shade: gpu.compute(lib, "fx_shade"),
            draw_shade: draw("shade_vs", "shade_fs"),
            draw_dust: draw("dust_vs", "dust_fs"),
            draw_grain: draw("grain_vs", "grain_fs"),
            draw_flake: draw("flake_vs", "grain_fs"),
            draw_ribbon: draw("ribbon_vs", "ribbon_fs"),
            draw_smoke: draw("smoke_vs", "dust_fs"),
            draw_fire: draw("fire_vs", "fire_fs"),
            draw_spark: draw("spark_vs", "grain_fs"),
            cloud,
            draw_over: draw("over_vs", "over_fs"),
            draw_clod: draw("clod_vs", "clod_fs"),
            draw_star: draw("star_vs", "grain_fs"),
            draw_shell: draw("shell_vs", "dust_fs"),
            draw_rush: draw("rush_vs", "grain_fs"),
            depth: gpu.device.newDepthStencilStateWithDescriptor(&ds).expect("depth"),
            always: gpu.device.newDepthStencilStateWithDescriptor(&any).expect("depth"),
        }
    }
}

/// Puffs, noise and swirls are computed once on the GPU: faster than keeping them in files.
fn bake(gpu: &Gpu, lib: &gpu::Library) -> ([Texture; 2], Texture, Texture) {
    let rw = MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite;
    let volume = |f, w: usize, d: usize| {
        let t = MTLTextureDescriptor::new();
        t.setTextureType(MTLTextureType::Type3D);
        t.setPixelFormat(f);
        unsafe {
            t.setWidth(w);
            t.setHeight(w);
            t.setDepth(d);
        }
        t.setUsage(rw);
        t.setStorageMode(MTLStorageMode::Private);
        gpu.device.newTextureWithDescriptor(&t).expect("volume texture")
    };
    let density = volume(MTLPixelFormat::R8Unorm, 64, 1024);
    let curl = volume(MTLPixelFormat::RGBA16Float, 32, 32);
    let puff: [Texture; 2] = std::array::from_fn(|_| gpu.texture(MTLPixelFormat::RGBA8Unorm, 512, 512, rw, MTLStorageMode::Private, true));
    let noise = gpu.texture(MTLPixelFormat::RGBA8Unorm, 256, 256, rw, MTLStorageMode::Private, true);
    let cb = gpu.queue.commandBuffer().unwrap();
    let e = cb.computeCommandEncoder().unwrap();
    let run = |name: &str, t: &[&Texture], size: MTLSize, group: MTLSize| {
        e.setComputePipelineState(&gpu.compute(lib, name));
        for (i, t) in t.iter().enumerate() {
            unsafe { e.setTexture_atIndex(Some(t), i) };
        }
        e.dispatchThreads_threadsPerThreadgroup(size, group);
    };
    run("bake_puff", &[&density], gpu::size(64, 64, 1024), gpu::size(4, 4, 4));
    run("bake_light", &[&density, &puff[0], &puff[1]], gpu::size(512, 512, 1), gpu::size(8, 8, 1));
    run("bake_curl", &[&curl], gpu::size(32, 32, 32), gpu::size(4, 4, 4));
    run("bake_noise", &[&noise], gpu::size(256, 256, 1), gpu::size(8, 8, 1));
    e.endEncoding();
    let b = cb.blitCommandEncoder().unwrap();
    [&puff[0], &puff[1], &noise].iter().for_each(|t| b.generateMipmapsForTexture(t));
    b.endEncoding();
    cb.commit();
    (puff, noise, curl)
}
