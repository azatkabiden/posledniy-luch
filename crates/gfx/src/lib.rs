//! Scene renderer: terrain, snow, forest, village, sky, air and post-processing.
//!
//! A frame (all in one command buffer): sun shadows -> ray volume -> main pass in tile memory (opaque, sky,
//! haze, halos, effects) -> temporal upscaling -> bloom -> output with the interface.
#![cfg_attr(not(metal), allow(unused_unsafe))]
mod actors;
mod assets;
mod bake;
mod config;
mod crew;
mod cull;
mod level;
mod light;
mod pipelines;
mod scatter;
mod terrain;
mod timing;
mod uniforms;
mod upscale;
#[cfg(metal)]
mod metalfx;

pub use assets::{Assets, Image, RendererAssets, StoryAssets};
pub use config::{Quality, RenderConfig};
pub use level::{LevelBuilder, LevelScene};
pub use timing::{PASS_NAMES, PASSES, Pass, Stats};

use actors::{ActorInst, BearSkin, Cast};
use assets::{BankBuilder, MeshRef, Skinned, Span};
use core3d::{atmosphere::{Atmosphere, MOON}, frame::FrameState, level::*, mesh::DYES, outfits::{self, Look}, ride::{Ride, Weather}, rig::{BONES, Bone, RiderPose}, scene::World};
use cull::Frustum;
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec4};
use gpu::{mtl::*, *};
use level::Kit;
use light::Cascades;
use pipelines::Pipelines;
use scatter::{Batch, GpuPoint, Group};
use std::{ffi::c_void, ptr::NonNull, sync::Arc, time::Instant};
use terrain::FOREST_RANGE;
use timing::Timing;
use uniforms::*;
use upscale::Upscaler;

pub(crate) fn set_vertex_bytes<T: bytemuck::NoUninit>(e: &RenderEncoder, v: &T, i: usize) {
    let b = bytemuck::bytes_of(v);
    unsafe { e.setVertexBytes_length_atIndex(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), i) };
}
pub(crate) fn set_fragment_bytes<T: bytemuck::NoUninit>(e: &RenderEncoder, v: &T, i: usize) {
    let b = bytemuck::bytes_of(v);
    unsafe { e.setFragmentBytes_length_atIndex(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), i) };
}

/// A piece of the shared index buffer many times over, starting at instance `first`: the shader sees the
/// index with it included.
fn instances(e: &RenderEncoder, s: Span, indices: &Buffer, first: usize, count: usize) {
    unsafe { e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(MTLPrimitiveType::Triangle, s.count, MTLIndexType::UInt32, indices, s.first * 4, count, 0, first) };
}

/// Textures that depend on the frame size.
struct Targets {
    out: (usize, usize),
    /// Largest render size; the actual one changes every frame.
    max: (usize, usize),
    color: Texture,
    motion: Texture,
    linear: Texture,
    depth: Texture,
    bloom: Vec<Texture>,
    bloom_up: Vec<Texture>,
    rays: [Texture; 2],
    upscaler: Upscaler,
}

/// What the weather did to the sky in this frame.
struct Sky {
    atm: Atmosphere,
    air: core3d::atmosphere::Air,
    /// How visible the cloud layer underfoot is.
    bank: f32,
    moon: f32,
    aurora: f32,
}

pub struct Renderer {
    gpu: Gpu,
    /// What kind of run it is: weather and aurora for the sky, fog and light. The time of day is already in
    /// `FrameState`.
    pub ride: Ride,
    /// The player asked for less motion: gusts and wisps of fog do not move.
    pub calm: bool,
    pub config: RenderConfig,
    p: Pipelines,
    tiles: bake::Tiles,
    impostors: bake::Impostors,
    bank: (Buffer, Buffer),
    atlas: Texture,
    /// Both heroes: [mesh, simplified one for the shadow].
    riders: [[Skinned; 2]; 2],
    who: Character,
    /// The outfit, its colours and what is visible now: the hero changes clothes over a fraction of a second
    /// rather than in a snap.
    look: Look,
    dyes: [Vec4; DYES],
    worn: [Vec4; DYES],
    bear: [Skinned; 2],
    bulb: MeshRef,
    orb: MeshRef,
    torch: MeshRef,
    crew: crew::Crew,
    boxes: Buffer,
    no_trail: Texture,
    builder: LevelBuilder,
    /// The current level. Between `clear_level` and `install` there is none, and only the interface is drawn
    /// on black.
    lv: Option<LevelScene>,
    cast: Cast,
    // dynamics
    t: Targets,
    shadow: Texture,
    volume: [Texture; 3],
    vol_on: bool,
    frames: Ring,
    skins: Ring,
    ghosts: Ring,
    /// The ghost of this frame: bone matrices, who it is and how visible.
    ghost: Option<Shade>,
    ids_ring: Ring,
    nodes_ring: Ring,
    actor_ring: Ring,
    bear_ring: Ring,
    orb_ring: Ring,
    cascades: Cascades,
    timing: Timing,
    index: u32,
    scale: f32,
    seen: u64,
    slow: u32,
    prev_vp: Option<Mat4>,
    prev_skin: Option<[Mat4; BONES]>,
    prev_cloth: Option<ClothU>,
    prev_time: f32,
    /// Vanishing point and strength of the motion blur, smoothed over time.
    rush: Vec3,
    flash: Vec3,
    /// Where the torch points, smoothed over time.
    aim: Vec3,
    frame: Frame,
    view_now: Mat4,
    // reused lists: no memory is allocated during a frame
    ids: Vec<u32>,
    batches: Vec<Batch>,
    shadow_batches: [Vec<Batch>; 3],
    far_runs: Vec<(u32, u32)>,
}

const VERTEX_TEX: [usize; 10] = [0, 1, 7, 8, 9, 10, 11, 12, 14, 19];
const IDS_CAP: usize = 1 << 18;
struct Shade {
    skin: [Mat4; BONES],
    /// The previous frame: without it the upscaler would smear the figure along with the snow.
    prev: [Mat4; BONES],
    foot: Vec3,
    dyes: [Vec4; DYES],
    who: Character,
    seen: f32,
}
/// The ghost's light on screen: the amber of a lantern.
const GHOST: Vec3 = Vec3::new(1.0, 0.36, 0.11);
/// The same on sunlit snow: denser, otherwise amber over bright snow looks pale pink.
const GHOST_DAY: Vec3 = Vec3::new(1.0, 0.225, 0.028);
/// A new outfit comes through by two thirds in this many seconds.
const DRESS: f32 = 0.07;

impl Renderer {
    /// The renderer together with Free Ride or the first level. `RendererAssets::with` opens up the story.
    pub fn new(gpu: &Gpu, world: &World, a: impl Into<Assets>, config: RenderConfig) -> Self {
        Self::with_level(gpu, world, &LevelData::default(), &[], a, config)
    }
    pub fn with_level(gpu: &Gpu, world: &World, data: &LevelData, homes: &[Vec2], a: impl Into<Assets>, config: RenderConfig) -> Self {
        let clock = Instant::now();
        let lap = |s: &str| {
            if std::env::var_os("GFX_TIMING").is_some() {
                eprintln!("gfx {s}: {:.0} ms, GPU memory {} MB", clock.elapsed().as_secs_f32() * 1000.0, gpu.device.currentAllocatedSize() >> 20);
            }
        };
        let Assets { base: a, story } = a.into();
        let mut bank = BankBuilder::default();
        let mut groups = vec![];
        let mut imp = vec![];
        for (v, lods) in a.trees.iter().enumerate() {
            let refs: Vec<MeshRef> = lods.iter().map(|m| bank.add(m)).collect();
            let m = &lods[0];
            let half = m.vertices.iter().map(|v| v.pos[0].hypot(v.pos[2])).fold(0.05, f32::max) * 1.02;
            let (lo, hi) = m.bounds();
            imp.push((refs[0], vec4(half, lo.y.max(-0.03), hi.y * 1.01, 0.0)));
            // The impostor is taken from the detailed model and is more accurate up close than the third
            // mesh, so it replaces the second one directly.
            groups.push(Group { lods: refs, steps: [1.9, 5.2, 5.2], impostor: Some(v as u32), crown: half, limit: 400.0 });
        }
        for lods in a.props.iter().map(|p| &p.1).chain(story.stage.iter().map(|p| &p.1)) {
            let refs: Vec<MeshRef> = lods.iter().map(|m| bank.add(m)).collect();
            let r = refs[0].radius;
            groups.push(Group { lods: refs, steps: [r * 9.0, r * 26.0, f32::MAX], impostor: None, crown: 0.0, limit: r * 900.0 });
        }
        let (bulb, orb, torch) = (bank.add(&a.bulb), bank.add(&story.light_orb), bank.add(&crew::stick()));
        let kit = Arc::new(Kit { groups, trees: a.trees.len(), props: a.props.iter().map(|p| p.0).collect(), stage: story.stage.iter().map(|p| p.0).collect(), rail: story.rail });
        let libs = pipelines::libraries(gpu);
        let builder = LevelBuilder { gpu: gpu.clone(), horizon: bake::horizon_pso(gpu, &libs), kit };
        let (p, lv) = rayon::join(|| Pipelines::new(gpu, &libs), || builder.build_part(world, data, homes));
        lap("pipelines and level");
        let bank = bank.finish(gpu);
        lap("models");
        let atlas = a.needles.upload(gpu);
        let tiles = bake::tiles(gpu, &libs);
        let impostors = bake::impostors(gpu, &libs, &bank.0, &bank.1, &atlas, &tiles.noise, &imp);
        lap("baking");

        let hero = |m: &core3d::mesh::SkinnedMesh, low: &core3d::mesh::SkinnedMesh| [Skinned::new(gpu, m), Skinned::new(gpu, if low.mesh.indices.is_empty() { m } else { low })];
        let cell = std::mem::size_of::<Frame>().next_multiple_of(256) + std::mem::size_of::<Scene>();
        let out = Self {
            t: Self::targets(gpu, &config, 64, 64),
            shadow: Self::shadow_map(gpu, config.shadow_size),
            volume: Self::volumes(gpu, config.volume),
            vol_on: false,
            boxes: gpu.buffer(&impostors.boxes),
            riders: [hero(&a.rider, &a.rider_shadow), hero(&story.skier, &story.skier_shadow)],
            ride: Ride::default(),
            calm: false,
            aim: Vec3::ZERO,
            who: Character::Snowboarder,
            look: Look::default(),
            dyes: [Vec4::ONE; DYES],
            worn: [Vec4::ONE; DYES],
            bear: hero(&story.bear, &story.bear_shadow),
            no_trail: level::blank(gpu),
            frames: Ring::new(gpu, cell),
            ghosts: Ring::new(gpu, BONES * 128 + DYES * 16 + 32),
            ghost: None,
            skins: Ring::new(gpu, BONES * 128 + 2 * std::mem::size_of::<ClothU>() + DYES * 16),
            ids_ring: Ring::new(gpu, IDS_CAP * 4),
            nodes_ring: Ring::new(gpu, 8192 * 16),
            actor_ring: Ring::new(gpu, actors::MAX_INST * std::mem::size_of::<ActorInst>()),
            bear_ring: Ring::new(gpu, std::mem::size_of::<BearSkin>()),
            orb_ring: Ring::new(gpu, actors::MAX_ORBS * std::mem::size_of::<GpuPoint>()),
            cascades: Cascades::new(),
            timing: Timing::new(gpu),
            index: 0,
            scale: config.scale,
            seen: 0,
            slow: 0,
            prev_vp: None,
            prev_skin: None,
            prev_cloth: None,
            prev_time: 0.0,
            rush: Vec3::ZERO,
            flash: Vec3::ZERO,
            frame: bytemuck::Zeroable::zeroed(),
            view_now: Mat4::IDENTITY,
            ids: Vec::with_capacity(IDS_CAP),
            batches: Vec::with_capacity(1024),
            shadow_batches: std::array::from_fn(|_| Vec::with_capacity(512)),
            far_runs: Vec::with_capacity(1024),
            gpu: gpu.clone(),
            config,
            p,
            tiles,
            impostors,
            bank,
            atlas,
            bulb,
            orb,
            torch,
            crew: crew::Crew::new(gpu),
            builder,
            lv: Some(lv),
            cast: Cast::new(),
        };
        lap("done");
        out
    }

    /// Change the level in place. Pipelines, models, atlases and impostors stay; the old terrain is released
    /// before the new one loads. Runs on the calling thread; to keep frames going while loading, use
    /// `clear_level` + `builder` + `install`.
    pub fn set_level(&mut self, world: &World, data: &LevelData) {
        self.clear_level();
        let lv = self.builder.build(world, data);
        self.install(lv);
    }
    /// Release the current level's memory. Until `install`, `render` draws only the interface on black.
    pub fn clear_level(&mut self) {
        self.lv = None;
    }
    /// A level builder for another thread.
    pub fn builder(&self) -> LevelBuilder {
        self.builder.clone()
    }
    /// Accept a finished level. Instant.
    pub fn install(&mut self, lv: LevelScene) {
        self.lv = Some(lv);
        self.cascades.invalidate();
        self.cast.reset();
        self.prev_vp = None;
        self.prev_skin = None;
        self.vol_on = false;
    }
    /// Swap the level on the move for the neighbouring section of the same mountain. Snow, forest and camera
    /// match at the border, so the frame history and the shadows stay. Returns the previous one: better to
    /// drop it elsewhere, that takes milliseconds.
    pub fn relay(&mut self, mut lv: LevelScene) -> Option<LevelScene> {
        if let Some(old) = &self.lv {
            // Each section has its own valley floor: the haze creeps to the new one instead of jumping.
            lv.haze = old.base.valley.x - lv.base.valley.x + old.haze;
        }
        self.cast.reset();
        self.lv.replace(lv)
    }
    /// The hero and the conditions of the run.
    pub fn set_ride(&mut self, r: &Ride) {
        self.set_rider(r.hero);
        self.ride = *r;
    }
    /// "Reduce motion": lights fade out in place rather than fly into the lantern.
    pub fn set_still(&mut self, on: bool) {
        self.cast.still = on;
    }
    /// Who is riding. Without a skier mesh the snowboarder stays.
    pub fn set_rider(&mut self, c: Character) {
        if self.who != c {
            self.who = c;
            self.prev_skin = None;
            self.dyes = outfits::dyes(c, self.look);
            self.worn = self.dyes;
        }
    }
    /// What the hero wears. The model is the same, only the colour table changes. May be called every frame.
    pub fn set_look(&mut self, l: Look) {
        if self.look != l {
            self.look = l;
            self.dyes = outfits::dyes(self.who, l);
        }
    }
    /// Recorded movements of the torchbearers. Needed only by the level that has them.
    pub fn set_moves(&mut self, m: Option<Arc<core3d::crew::Moves>>) {
        self.crew.set_moves(m);
    }
    /// The ghost beside the hero: its pose, whose it is, the outfit colours and how visible it is. Takes
    /// effect from the next frame.
    pub fn set_ghost(&mut self, g: Option<(&RiderPose, Character, &[Vec4; DYES], f32)>) {
        let was = self.ghost.take().map(|g| g.skin);
        self.ghost = g.map(|(pose, who, dyes, seen)| {
            let skin = pose.skin_matrices();
            Shade { skin, prev: was.unwrap_or(skin), foot: pose.pos(Bone::Board), dyes: *dyes, who, seen }
        });
    }
    fn hero(&self) -> &[Skinned; 2] {
        self.model(self.who)
    }
    fn model(&self, who: Character) -> &[Skinned; 2] {
        let r = &self.riders[who as usize];
        if r[0].is_empty() { &self.riders[0] } else { r }
    }
    /// Everything alive in this frame. Called before `render`; without a call the previous state stays.
    pub fn set_actors(&mut self, a: &core3d::actors::Actors) {
        (*self.cast.now).clone_from(a);
    }

    fn shadow_map(gpu: &Gpu, n: usize) -> Texture {
        let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::Depth16Unorm, n, n, false) };
        d.setTextureType(MTLTextureType::Type2DArray);
        unsafe { d.setArrayLength(CASCADES) };
        d.setUsage(MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget);
        d.setStorageMode(MTLStorageMode::Private);
        gpu.device.newTextureWithDescriptor(&d).unwrap()
    }
    fn volumes(gpu: &Gpu, n: [usize; 3]) -> [Texture; 3] {
        std::array::from_fn(|_| {
            let d = MTLTextureDescriptor::new();
            d.setTextureType(MTLTextureType::Type3D);
            d.setPixelFormat(MTLPixelFormat::RGBA16Float);
            unsafe {
                d.setWidth(n[0].max(1));
                d.setHeight(n[1].max(1));
                d.setDepth(n[2].max(1));
            }
            d.setUsage(MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite);
            d.setStorageMode(MTLStorageMode::Private);
            gpu.device.newTextureWithDescriptor(&d).unwrap()
        })
    }
    fn targets(gpu: &Gpu, c: &RenderConfig, w: usize, h: usize) -> Targets {
        let at = |s: f32| (((w as f32 * s).round() as usize).max(16), ((h as f32 * s).round() as usize).max(16));
        let max = at(c.scale);
        let min = if c.target_ms > 0.0 { at(c.min_scale.min(c.scale)) } else { max };
        let rt = |f, usage, mode| gpu.texture(f, max.0, max.1, MTLTextureUsage::RenderTarget | usage, mode, false);
        let read = MTLTextureUsage::ShaderRead;
        let levels = 5;
        let bl = |i: usize| {
            let (bw, bh) = ((w >> (i + 2)).max(2), (h >> (i + 2)).max(2));
            gpu.texture(MTLPixelFormat::RG11B10Float, bw, bh, read | MTLTextureUsage::ShaderWrite, MTLStorageMode::Private, false)
        };
        Targets {
            out: (w, h),
            max,
            color: rt(targets::COLOR, read, MTLStorageMode::Private),
            motion: rt(targets::MOTION, read, MTLStorageMode::Private),
            linear: rt(targets::LINEAR_DEPTH, MTLTextureUsage::empty(), MTLStorageMode::Memoryless),
            depth: rt(targets::DEPTH, read, MTLStorageMode::Private),
            bloom: (0..levels).map(bl).collect(),
            bloom_up: (0..levels - 1).map(bl).collect(),
            rays: std::array::from_fn(|_| gpu.texture(MTLPixelFormat::R16Float, (w / 6).max(2), (h / 6).max(2), read | MTLTextureUsage::ShaderWrite, MTLStorageMode::Private, false)),
            upscaler: Upscaler::new(gpu, max, min, (w, h), c.metalfx),
        }
    }

    /// Output size in pixels.
    pub fn resize(&mut self, out_w: usize, out_h: usize) {
        if self.t.out != (out_w, out_h) {
            self.t = Self::targets(&self.gpu, &self.config, out_w.max(16), out_h.max(16));
            self.prev_vp = None;
        }
    }
    /// Change the quality settings on the move.
    pub fn set_config(&mut self, c: RenderConfig) {
        let old = std::mem::replace(&mut self.config, c);
        if old.shadow_size != c.shadow_size {
            self.shadow = Self::shadow_map(&self.gpu, c.shadow_size);
            self.cascades.invalidate();
        }
        if old.volume != c.volume {
            self.volume = Self::volumes(&self.gpu, c.volume);
            self.vol_on = false;
        }
        if old.scale != c.scale || old.min_scale != c.min_scale || old.metalfx != c.metalfx || (old.target_ms > 0.0) != (c.target_ms > 0.0) {
            let (w, h) = self.t.out;
            self.t = Self::targets(&self.gpu, &c, w, h);
            self.scale = c.scale;
            self.prev_vp = None;
        }
    }
    pub fn stats(&self) -> Stats {
        *self.timing.shared.lock().unwrap()
    }
    /// Data of the last frame (matrices, lamps, light): for the interface and debugging.
    pub fn frame(&self) -> &Frame {
        &self.frame
    }
    pub fn uses_metalfx(&self) -> bool {
        self.t.upscaler.is_metalfx()
    }

    /// Light of a firework salvo: colour with brightness, 1 is one nearby burst. It holds until another is
    /// set, so this is called every frame.
    pub fn set_flash(&mut self, light: Vec3) {
        self.flash = light.clamp(Vec3::ZERO, Vec3::splat(4.0));
    }

    /// Dynamic resolution: quickly down under overload, slowly up, in large steps.
    fn adapt(&mut self) {
        let c = &self.config;
        if c.target_ms <= 0.0 {
            self.scale = c.scale;
            return;
        }
        let s = self.stats();
        if s.frames == self.seen {
            return;
        }
        self.seen = s.frames;
        let load = s.gpu_ms / c.target_ms;
        if load > 1.0 {
            self.slow += 4;
        } else if load < 0.80 {
            self.slow = self.slow.saturating_sub(1);
        }
        const MID: u32 = 60;
        if self.slow > MID + 20 {
            self.scale = (self.scale * (1.0 / load).sqrt().clamp(0.90, 0.98)).max(c.min_scale);
            self.slow = MID;
        } else if self.slow == 0 {
            self.scale = (self.scale * 1.03).min(c.scale);
            self.slow = MID;
        }
    }

    pub fn render(&mut self, cb: &CommandBuffer, state: &FrameState, mut effects: Option<&mut dyn SceneEffects>, overlay: Option<&mut dyn FnMut(&RenderEncoder)>, target: &Texture) {
        let clock = Instant::now();
        self.resize(target.width(), target.height());
        let Some(mut lv) = self.lv.take() else { return self.blackout(cb, overlay, target) };
        self.adapt();
        gpu::errands(cb);
        let cfg = self.config;
        let n = self.index as usize;
        let slot = n % FRAMES_IN_FLIGHT;
        let out = self.t.out;
        let rs = (((out.0 as f32 * self.scale).round() as usize).clamp(16, self.t.max.0), ((out.1 as f32 * self.scale).round() as usize).clamp(16, self.t.max.1));
        let cut = state.camera.cut || self.prev_vp.is_none();

        // --- frame data ---
        let phases = (8.0 / (self.scale * self.scale)).ceil() as u32;
        let jitter = vec2(halton(self.index % phases + 1, 2) - 0.5, halton(self.index % phases + 1, 3) - 0.5);
        let sky = self.weather(&lv, state);
        let (atm, air) = (sky.atm, sky.air);
        let mut f = Frame::lit(state, &atm, vec2(rs.0 as f32, rs.1 as f32), jitter, self.index, if cut { None } else { self.prev_vp }, &lv.lamps);
        f.air = vec4(air.fog, air.storm, air.gust, sky.aurora);
        self.torch(&mut f, &lv, state, &sky, cut);
        let sun = atm.sun_dir();
        let (eye, dir) = (state.camera.eye, state.camera.dir);
        let rider = state.pose.pos(Bone::Pelvis);
        let has_sun = atm.sun_color.x > 0.004;
        let has_lamps = actors::any_lit(&lv.lamps, state.tod);
        let fr = Frustum::new(f.view_proj_nj);
        let zoom = 0.4766 / (state.camera.fov_y * 0.5).tan();
        let kit = self.builder.kit.clone();
        self.cast.gather(&mut lv, &kit, &self.orb, &fr, f.near_lamps[0].pos.truncate(), eye, cfg.lod * zoom, state.time, state.dt, cut);
        self.crew.gather(&self.cast.now.mates, n, &fr, eye, cfg.lod * zoom, state.wind, state.time, state.dt, cut);
        let moving_lamps = self.cast.light(&mut f, eye, &self.crew.torches);
        self.cast.torches(&self.crew, &self.torch, &fr, eye);
        if self.cast.stirred {
            self.cascades.touch(1, 0);
            self.cascades.touch(2, 0);
        } else if self.cast.busy() {
            // A falling pine casts a shadow beyond the near cascade too: the middle one is updated every
            // other frame.
            self.cascades.touch(1, 2);
        }
        let redraw = if has_sun { self.cascades.update(eye, dir, rider, sun, cfg.shadow_size) } else { [false; 3] };
        for i in 0..CASCADES {
            f.shadow[i] = self.cascades.c[i].m;
            f.splits[i] = self.cascades.c[i].size;
        }

        let mut s = lv.base;
        s.valley.x += lv.haze;
        lv.haze *= (-0.35 * state.dt).exp();
        s.sh = sky_sh(&atm, state.tod);
        if sky.moon > 0.0 {
            add_light(&mut s.sh, (sun + Vec3::Y * 0.42).normalize(), MOON * sky.moon);
        }
        let veil = air.veil();
        if veil > 0.0 {
            // Fog glows by itself and lights the snow: otherwise the slope comes out darker than the air
            // above it.
            add_light(&mut s.sh, Vec3::Y, atm.fog * veil * 0.42);
        }
        if sky.aurora > 0.0 {
            // The aurora breathes: its glow on the snow drifts slowly between green and purple.
            let k = if self.calm { 0.5 } else { 0.5 + 0.5 * (state.time * 0.21).sin() };
            add_light(&mut s.sh, Vec3::new(0.12, 0.93, 0.35).normalize(), Vec3::new(0.012, 0.050, 0.030).lerp(Vec3::new(0.044, 0.026, 0.062), 0.55 * k) * sky.aurora);
        }
        // The bursts are high and all around, so fireworks shine as another sky from above: no new lamps or
        // shadows.
        let glow = self.flash / (1.0 + self.flash.max_element() * 0.35);
        s.sh[0] += (glow * 0.075).extend(0.0);
        s.sh[1] += (glow * 0.060).extend(0.0);
        for (c, k) in [(&mut f.zenith, 0.006), (&mut f.mid, 0.012), (&mut f.cloud_lit, 0.10), (&mut f.cloud_dark, 0.07)] {
            *c += (glow * k).extend(0.0);
        }
        s.alpen = alpenglow(state.tod).extend(0.00056);
        let ground = lv.near.bilinear(vec2(eye.x, eye.z));
        let inside = lv.near.contains(vec2(eye.x, eye.z));
        let eye_h = if inside { (eye.y - ground).abs() } else { 0.0 };
        s.focus = rider.extend(eye_h);
        // Level radii grow with the focal length: triangles keep the same size on screen.
        let (nr, fr_) = (8.5 * cfg.lod.clamp(0.7, 1.3) * zoom.clamp(0.8, 2.0), 1000.0 * cfg.lod.clamp(0.7, 1.3) * zoom.clamp(0.8, 2.0));
        s.lod = vec4(nr, fr_, (self.scale).log2() - 0.35, effects.is_some() as u32 as f32);
        for i in 0..CASCADES {
            let c = &self.cascades.c[i];
            let texel = c.size / cfg.shadow_size as f32;
            s.shadow_p[i] = vec4(texel * 1.6 + 0.006, c.size, c.depth, texel * 1.5);
        }
        let vol_n = cfg.volume;
        let volume = vol_n[0] > 0 && (has_sun && atm.shafts > 1e-5);
        s.volume = vec4(1.2, 170.0, (170.0f32 / 1.2).ln(), volume as u32 as f32);
        s.vol_size = vec4(vol_n[0] as f32, vol_n[1] as f32, vol_n[2] as f32, (self.vol_on && !cut) as u32 as f32);
        s.extra.x = if cut { state.time } else { self.prev_time };
        s.extra.w = moving_lamps as f32;
        self.cast.shade(&mut s);
        let mut near = [(70.0f32, usize::MAX); SHADED_RAILS];
        for (i, (c, r, _)) in lv.rails.list.iter().enumerate() {
            let d = c.distance(eye) - r;
            let at = near.partition_point(|n| n.0 <= d);
            if at < near.len() {
                near[at..].rotate_right(1);
                near[at] = (d, i);
            }
        }
        for (k, (_, i)) in near.into_iter().filter(|n| n.1 != usize::MAX).enumerate() {
            s.rails[k * 2..k * 2 + 2].copy_from_slice(&lv.rails.arcs[i]);
        }
        // Towards the forest the clouds in the valley disperse.
        s.clouds.y *= 1.0 - core3d::atmosphere::smooth((state.tod - 0.10) / 0.12);
        if sky.bank > 0.0 {
            s.clouds = vec4(lv.bank.x, sky.bank, 15.0, 9.0);
        }
        // Nothing is visible below the cloud layer or behind the fog, so there is nothing to draw there.
        let sight = air.sight();
        let low = if sky.bank > 0.5 { lv.bank.x - 10.0 } else { f32::MIN };

        // --- culling ---
        let vp = f.view_proj_nj;
        self.view_now = vp;
        self.ids.clear();
        self.batches.clear();
        lv.scatter.view(&kit.groups, &fr, eye, rider, cfg.lod * zoom, sight, &mut self.ids, &mut self.batches);
        for i in 0..CASCADES {
            self.shadow_batches[i].clear();
            if redraw[i] {
                let c = &self.cascades.c[i];
                // Farther than two of its heights a pine's shadow is already blurred by the penumbra: a
                // simple mesh is enough, and with a low sun the forest costs a third as much.
                let (reach, min_lod, near) = [(60.0, 1, 0.4), (170.0, 2, 1.0), (260.0, 2, 1.0)][i];
                lv.scatter.shadow(&kit.groups, c.m, c.size, c.depth, reach, eye, cfg.lod * near, min_lod, &mut self.ids, &mut self.shadow_batches[i]);
            }
        }
        let festive = sky.aurora > 0.05;
        let mut points = |all: &[GpuPoint], r: f32, range: f32| {
            let a = self.ids.len();
            if has_lamps {
                scatter::visible_points(all, &fr, eye, r, range.min(sight), state.tod, low, &mut self.ids);
            }
            (a, self.ids.len() - a)
        };
        let bulbs = {
            let a = points(&lv.bulbs.1[..if festive { lv.bulbs.1.len() } else { lv.plain[0] }], 0.2, 320.0);
            (a.0, a.1)
        };
        let halos = points(&lv.halos.1[..if festive { lv.halos.1.len() } else { lv.plain[1] }], 9.0, 420.0);
        let cables = {
            let a = self.ids.len();
            for (i, c) in lv.cables.1.iter().enumerate() {
                let (p, q) = (Vec3::from(c.a), Vec3::from(c.b));
                if fr.aabb(p.min(q) - Vec3::Y * c.sag * 1.1 - 0.1, p.max(q) + 0.1) && eye.distance((p + q) * 0.5) < 700.0 + p.distance(q) {
                    self.ids.push(i as u32);
                }
            }
            (a, self.ids.len() - a)
        };
        self.ids.truncate(IDS_CAP);
        lv.terrain.select(&fr, eye, rider, eye_h, nr, fr_, sight);
        lv.terrain.nodes.truncate(8192);
        lv.terrain.forest.visible(&mut self.far_runs, &fr, eye, FOREST_RANGE.min(sight));

        // --- ring buffers ---
        let scene_at = std::mem::size_of::<Frame>().next_multiple_of(256);
        let fb = self.frames.write(slot, std::slice::from_ref(&f)).clone();
        write(&fb, scene_at, std::slice::from_ref(&s));
        let cur = state.pose.skin_matrices();
        let sb = self.skins.write(slot, &cur).clone();
        write(&sb, BONES * 64, if cut { &cur } else { self.prev_skin.as_ref().unwrap_or(&cur) });
        let cloth = ClothU::next(self.prev_cloth.as_ref(), state.wind - state.velocity, rider, state.dt);
        let cloth_prev = if cut { cloth } else { self.prev_cloth.unwrap_or(cloth) };
        write(&sb, BONES * 128, &[cloth, cloth_prev]);
        if self.worn != self.dyes {
            let k = if cut { 1.0 } else { 1.0 - (-state.dt.max(0.004) / DRESS).exp() };
            self.worn.iter_mut().zip(&self.dyes).for_each(|(a, b)| *a = if a.abs_diff_eq(*b, 0.004) { *b } else { a.lerp(*b, k) });
        }
        write(&sb, BONES * 128 + 2 * std::mem::size_of::<ClothU>(), &self.worn);
        let ids = self.ids_ring.write(slot, &self.ids).clone();
        let nodes = self.nodes_ring.write(slot, &lv.terrain.nodes).clone();
        self.actor_ring.write(slot, &self.cast.inst);
        self.orb_ring.write(slot, &self.cast.orbs);
        if let Some(b) = &self.cast.bear {
            self.bear_ring.write(slot, b);
        }

        if let Some(fx) = effects.as_deref_mut() {
            fx.actors(&self.cast.now);
            fx.torches(&self.crew.fires);
            fx.ground(&lv.terrain.near_h, &lv.terrain.sun_h);
            fx.compute(cb, state, &f, &fb);
        }
        let mut used = [false; PASSES];
        let mut info = Stats { render_size: rs, ..Default::default() };

        // --- shadows ---
        for i in 0..CASCADES {
            if redraw[i] {
                used[i] = true;
                self.draw_shadow(cb, n, i, &lv, &fb, &sb, &ids, &mut info);
            }
        }

        // --- volume ---
        let hist = 1 + (self.index & 1) as usize;
        if volume {
            used[Pass::Volume as usize] = true;
            let d = MTLComputePassDescriptor::new();
            self.timing.compute(&d, n, Pass::Volume);
            let e = cb.computeCommandEncoderWithDescriptor(&d).unwrap();
            unsafe {
                e.setBuffer_offset_atIndex(Some(&fb), 0, 1);
                e.setBuffer_offset_atIndex(Some(&fb), scene_at, 2);
                e.setComputePipelineState(&self.p.vol_scatter);
                for (i, t) in [&self.volume[hist], &self.volume[3 - hist], &self.shadow, &lv.terrain.hollow, &self.tiles.noise, &self.tiles.blue].into_iter().enumerate() {
                    e.setTexture_atIndex(Some(t), i);
                }
            }
            e.dispatchThreads_threadsPerThreadgroup(size(vol_n[0], vol_n[1], vol_n[2]), size(8, 8, 4));
            e.setComputePipelineState(&self.p.vol_integrate);
            unsafe {
                e.setTexture_atIndex(Some(&self.volume[hist]), 0);
                e.setTexture_atIndex(Some(&self.volume[0]), 1);
            }
            e.dispatchThreads_threadsPerThreadgroup(size(vol_n[0], vol_n[1], 1), size(8, 8, 1));
            e.endEncoding();
        }
        self.vol_on = volume;

        // --- main pass ---
        let light = match (has_sun, has_lamps) {
            (true, false) => 0,
            (true, true) => 1,
            _ => 2 + (f.beam[0].w > 0.0) as usize,
        };
        let rp = MTLRenderPassDescriptor::new();
        for (i, t) in [&self.t.color, &self.t.motion, &self.t.linear].into_iter().enumerate() {
            let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(i) };
            a.setTexture(Some(t));
            // The sky covers the whole background, so only depth has to be cleared.
            a.setLoadAction(if i == 2 { MTLLoadAction::Clear } else { MTLLoadAction::DontCare });
            a.setStoreAction(if i == 2 { MTLStoreAction::DontCare } else { MTLStoreAction::Store });
            a.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
        }
        let da = rp.depthAttachment();
        da.setTexture(Some(&self.t.depth));
        da.setLoadAction(MTLLoadAction::Clear);
        da.setClearDepth(0.0);
        da.setStoreAction(MTLStoreAction::Store);
        self.timing.render(&rp, n, Pass::Main);
        used[Pass::Main as usize] = true;
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        let e: &RenderEncoder = &e;
        e.setViewport(MTLViewport { originX: 0.0, originY: 0.0, width: rs.0 as f64, height: rs.1 as f64, znear: 0.0, zfar: 1.0 });
        e.setScissorRect(MTLScissorRect { x: 0, y: 0, width: rs.0, height: rs.1 });
        e.setFrontFacingWinding(MTLWinding::CounterClockwise);
        let none = [&self.no_trail; 2];
        self.bind_scene(e, &lv, &fb, scene_at, effects.as_ref().map_or(none, |f| f.trail()));
        self.draw_opaque(e, &lv, slot, light, &sb, &ids, &nodes, bulbs, state, &mut info);

        // Sky only where there is nothing; haze only where there is something.
        let vol = volume as usize;
        e.setDepthStencilState(Some(&self.p.ds_sky));
        e.setRenderPipelineState(&self.p.sky[if sky.moon > 0.0 || sky.aurora > 0.0 { 2 } else { vol }]);
        set_vertex_bytes(e, &0.0f32, 0);
        unsafe { e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3) };
        e.setDepthStencilState(Some(&self.p.ds_fog));
        e.setRenderPipelineState(&self.p.fog[vol]);
        set_vertex_bytes(e, &1e-9f32, 0);
        unsafe { e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3) };
        info.draws += 2;

        e.setDepthStencilState(Some(&self.p.ds_test));
        let strips = |pso: &RenderPso, data: &Buffer, list: (usize, usize), verts: usize| {
            if list.1 > 0 {
                e.setRenderPipelineState(pso);
                unsafe {
                    e.setVertexBuffer_offset_atIndex(Some(data), 0, 3);
                    e.setVertexBuffer_offset_atIndex(Some(&ids), 0, 4);
                    e.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(MTLPrimitiveType::TriangleStrip, 0, verts, list.1, list.0);
                }
            }
        };
        strips(&self.p.cable, &lv.cables.0, cables, 50);
        if state.tod > 0.58 && lv.terrain.spark_count > 0 && sight > 900.0 && low == f32::MIN {
            strips(&self.p.spark, &lv.terrain.sparks, (0, lv.terrain.spark_count), 4);
        }
        strips(&self.p.halo[(air.fog > 0.0 || festive) as usize], &lv.halos.0, halos, 4);
        strips(&self.p.orb, &self.orb_ring.buffers[slot], (0, self.cast.orbs.len()), 4);
        self.draw_glass(e, &lv, slot, &ids, &mut info);
        if let Some(fx) = effects {
            fx.draw(e, &fb);
        }
        // Last: only the ghost itself needs its depth, and it will not hide anything else.
        if let Some(g) = &self.ghost {
            self.draw_ghost(e, g, &fb, slot, atm.exposure, &mut info);
        }
        e.endEncoding();

        // --- upscaling ---
        used[Pass::Taa as usize] = true;
        // In f64: coordinates are in kilometres, while the precision needed is a fraction of a pixel.
        let back = (self.prev_vp.unwrap_or(vp).as_dmat4() * vp.as_dmat4().inverse()).as_mat4();
        let input = upscale::Input { color: &self.t.color, depth: &self.t.depth, motion: &self.t.motion, size: rs, jitter, reset: cut, exposure: atm.exposure, frame: (self.index % 4096) as f32, blue: &self.tiles.blue, back };
        let full = self.t.upscaler.encode(cb, &self.p, &input).clone();
        // Rays through the trees: only when the sun is in the frame or just beyond its edge.
        let q = f.view_proj_nj * sun.extend(0.0);
        let at = vec2(q.x / q.w.max(1e-4) * 0.5 + 0.5, 0.5 - q.y / q.w.max(1e-4) * 0.5);
        let off = (at - Vec2::splat(0.5)).abs().max_element() - 0.5;
        // The sun in the frame must not blind: its halo lays a bright veil over the way ahead, so it is
        // weaker when riding into the light.
        let glare = if q.w > 0.05 { (atm.sun_color.x / 7.4).min(1.0) * (1.0 - off / 0.45).clamp(0.0, 1.0) } else { 0.0 };
        let k = if q.w > 0.05 { (atm.shafts / 0.0065).min(1.0) * (atm.sun_color.x / 7.4).min(1.0) * (1.0 - off / 0.45).clamp(0.0, 1.0) } else { 0.0 };
        let rays = (k > 0.01).then(|| upscale::RayU { sun: at, uv_scale: vec2(rs.0 as f32 / self.t.max.0 as f32, rs.1 as f32 / self.t.max.1 as f32), aspect: out.0 as f32 / out.1 as f32, reach: 0.62, pad: [0.0; 2] });
        self.draw_bloom(cb, n, &full, rays.as_ref());
        used[Pass::Bloom as usize] = true;

        let own = !self.t.upscaler.is_metalfx() as usize;

        // --- output ---
        let rp = MTLRenderPassDescriptor::new();
        let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
        a.setTexture(Some(target));
        a.setLoadAction(MTLLoadAction::DontCare);
        a.setStoreAction(MTLStoreAction::Store);
        self.timing.render(&rp, n, Pass::Output);
        used[Pass::Output as usize] = true;
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        e.setRenderPipelineState(&self.p.output[own]);
        let (blur, hero) = self.rush(state, &f, out);
        let post = PostU { exposure: atm.exposure * cfg.exposure, bloom: cfg.bloom * (1.0 - 0.55 * glare), vignette: 0.55, grain: cfg.grain, size: vec2(out.0 as f32, out.1 as f32), uv_scale: Vec2::ONE, rays: (if rays.is_some() { Vec3::new(3.0, 1.45, 0.58) * k } else { Vec3::ZERO }).extend((self.index % 4096) as f32), blur, hero };
        set_fragment_bytes(&e, &post, 0);
        unsafe {
            e.setFragmentTexture_atIndex(Some(&full), 0);
            e.setFragmentTexture_atIndex(Some(&self.t.bloom_up[0]), 1);
            e.setFragmentTexture_atIndex(Some(&self.t.rays[1]), 2);
            e.setFragmentTexture_atIndex(Some(&self.tiles.blue), 3);
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        if let Some(o) = overlay {
            o(&e);
        }
        e.endEncoding();

        self.lv = Some(lv);
        self.prev_vp = Some(vp);
        self.prev_skin = Some(cur);
        self.prev_cloth = Some(cloth);
        self.prev_time = state.time;
        self.frame = f;
        self.index = self.index.wrapping_add(1);
        info.cpu_ms = clock.elapsed().as_secs_f32() * 1000.0;
        self.timing.finish(cb, n, used, info, rider.z);
    }

    /// Sky and air of this frame, weather included. On a clear evening this is exactly `Atmosphere::at`.
    fn weather(&self, lv: &LevelScene, state: &FrameState) -> Sky {
        use core3d::atmosphere::{Air, moon, smooth};
        let c = &self.ride.now(state.storm);
        let clouds = if lv.bank.y > 0.0 { c.amount(Weather::Clouds) } else { 0.0 };
        let (y, deep) = (state.camera.eye.y - lv.bank.x, lv.bank.y);
        let edge = deep * 0.34;
        // From above the layer is drawn as a surface, inside it is fog, from below an even dome.
        let (inside, above, under) = if clouds > 0.0 { (smooth((edge + 1.0 - y) / edge) * smooth((y + deep) / edge), smooth((y - 3.0) / edge.min(8.0)), smooth((3.0 - y) / edge.min(8.0))) } else { (0.0, 0.0, 0.0) };
        let air = Air::new(c, clouds * inside, state.time, self.calm);
        let open = 1.0 - air.veil();
        let dark = smooth((state.tod - 0.60) / 0.22);
        Sky {
            atm: Atmosphere::at(state.tod).under(under * clouds).through(&air, state.tod).inside(clouds * inside, &Atmosphere::at(state.tod)),
            air,
            bank: clouds * above,
            moon: moon(state.tod) * open * (1.0 - under * clouds * 0.75),
            aurora: c.aurora.clamp(0.0, 1.0) * dark * open * (1.0 - under * clouds),
        }
    }

    /// The torch beam: at night and in dark bad weather. It points where the rider is heading, at the snow
    /// thirty metres ahead.
    fn torch(&mut self, f: &mut Frame, lv: &LevelScene, state: &FrameState, sky: &Sky, cut: bool) {
        use core3d::atmosphere::{moon, smooth};
        let power = moon(state.tod).max(smooth((state.tod - 0.62) / 0.2) * sky.air.veil() * 0.8);
        let from = state.pose.pos(Bone::Neck) + Vec3::Y * 0.18;
        let board = state.pose.pos(Bone::BoardNose) - state.pose.pos(Bone::BoardTail);
        let way = state.velocity.length();
        // At a standstill there is no velocity: it shines along the board.
        let go = (board.normalize_or_zero() * (1.5 - way).max(0.0) + state.velocity).with_y(0.0).normalize_or(Vec3::Z);
        let at = from + go * (22.0 + 0.45 * way.min(26.0));
        let ground = if lv.near.contains(vec2(at.x, at.z)) { lv.near.bilinear(vec2(at.x, at.z)) } else { from.y - 7.0 };
        let want = (at.with_y(ground + 0.5) - from).normalize();
        let k = if cut || self.aim == Vec3::ZERO { 1.0 } else { 1.0 - (-state.dt * 7.0).exp() };
        self.aim = self.aim.lerp(want, k).normalize_or(want);
        if power > 0.01 {
            f.beam = [(from + self.aim * 0.35).extend(6.5 * power), self.aim.extend(0.945)];
        }
    }

    /// No level: a black frame with the interface on top.
    fn blackout(&mut self, cb: &CommandBuffer, overlay: Option<&mut dyn FnMut(&RenderEncoder)>, target: &Texture) {
        let rp = MTLRenderPassDescriptor::new();
        let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
        a.setTexture(Some(target));
        a.setLoadAction(MTLLoadAction::Clear);
        a.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 1.0 });
        a.setStoreAction(MTLStoreAction::Store);
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        if let Some(o) = overlay {
            o(&e);
        }
        e.endEncoding();
    }

    /// Blur towards the edges at speed: the vanishing point is where the rider is heading, not the middle of
    /// the frame.
    fn rush(&mut self, state: &FrameState, f: &Frame, out: (usize, usize)) -> (Vec4, Vec4) {
        let aspect = out.0 as f32 / out.1 as f32;
        let v = state.velocity.length();
        let q = f.view_proj_nj * (state.velocity / v.max(1e-3)).extend(0.0);
        // The camera may look back as well: the motion lines are the same, with the vanishing point on the
        // other side.
        let w = if q.w.abs() < 0.05 { 0.05f32.copysign(q.w) } else { q.w };
        let at = vec2(q.x / w * 0.5 + 0.5, 0.5 - q.y / w * 0.5).clamp(Vec2::splat(-0.4), Vec2::splat(1.4));
        // Looking across the movement the picture flows sideways, and radial blur would be a lie there.
        let along = core3d::atmosphere::smooth((q.w.abs() - 0.35) / 0.4);
        let want = core3d::atmosphere::smooth((v - 11.0) / 13.0) * along * (1.0 + 0.3 * self.cast.threat) * self.config.speed_blur;
        let k = if self.prev_vp.is_none() || state.camera.cut { 1.0 } else { 1.0 - (-state.dt * 5.0).exp() };
        self.rush += (at.extend(want) - self.rush) * k;
        let q = f.view_proj_nj * (state.pose.pos(Bone::Pelvis) + Vec3::Y * 0.05).extend(1.0);
        let r = 1.45 / q.w.max(0.3) / f.up.w * 0.5;
        let hero = vec4(q.x / q.w.max(0.1) * 0.5 + 0.5, 0.5 - q.y / q.w.max(0.1) * 0.5, aspect / r, 1.0 / r);
        (vec4(self.rush.x, self.rush.y, if self.rush.z > 0.01 { self.rush.z } else { 0.0 }, aspect), hero)
    }

    /// One set of textures for the whole pass: only buffers change between calls.
    fn draw_ghost(&self, e: &RenderEncoder, g: &Shade, fb: &Buffer, slot: usize, exposure: f32, info: &mut Stats) {
        // Divide by the exposure: equally quiet at night and in the sun.
        let day = core3d::atmosphere::smooth((1.30 - exposure) / 0.35);
        let tone = (GHOST.lerp(GHOST_DAY, day) / exposure.max(1e-3)).extend(g.seen);
        // Order as in GhostU.
        let b = self.ghosts.write(slot, &g.skin);
        write(b, BONES * 64, &g.prev);
        write(b, BONES * 128, &g.dyes);
        write(b, BONES * 128 + DYES * 16, &[tone, g.foot.extend(day)]);
        let m = &self.model(g.who)[0];
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setFragmentBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setVertexBuffer_offset_atIndex(Some(b), 0, 3);
            e.setFragmentBuffer_offset_atIndex(Some(b), 0, 3);
            e.setDepthStencilState(Some(&self.p.ds_test));
            e.setRenderPipelineState(&self.p.ghost[2]);
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
            e.setVertexBuffer_offset_atIndex(Some(&m.vertices), 0, 0);
            e.setVertexBuffer_offset_atIndex(Some(&m.skin), 0, 4);
            // Depth first, then colour: only the nearest layer shows, and the arms do not show through the
            // jacket.
            for (i, ds) in [&self.p.ds_write, &self.p.ds_test].into_iter().enumerate() {
                e.setDepthStencilState(Some(ds));
                e.setRenderPipelineState(&self.p.ghost[i]);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, m.solid.count, MTLIndexType::UInt32, &m.indices, m.solid.first * 4);
            }
        }
        info.draws += 3;
        info.triangles += m.solid.count / 3 * 2;
    }
    fn bind_scene(&self, e: &RenderEncoder, lv: &LevelScene, fb: &Buffer, scene_at: usize, trail: [&Texture; 2]) {
        let t = &lv.terrain;
        let v: [&Texture; 21] = [
            &t.near_h, &t.far_h, &self.shadow, &self.tiles.detail, &self.tiles.noise, &t.near_grad, &t.surface, &t.sun_h, &lv.tree_h, trail[0], trail[1], &t.lamp_map, &t.lamp_dir, &t.far_grad, &t.far_sun, &t.cover, &self.atlas,
            &self.impostors.color, &self.impostors.normal, &self.tiles.mount, &self.tiles.blue,
        ];
        unsafe {
            for (i, x) in v.iter().enumerate() {
                if i == 1 {
                    // In fragments this slot is taken by the ray volume.
                    e.setFragmentTexture_atIndex(Some(&self.volume[0]), 1);
                } else {
                    e.setFragmentTexture_atIndex(Some(x), i);
                }
                if VERTEX_TEX.contains(&i) {
                    e.setVertexTexture_atIndex(Some(x), i);
                }
            }
            e.setVertexBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setFragmentBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setVertexBuffer_offset_atIndex(Some(fb), scene_at, 2);
            e.setFragmentBuffer_offset_atIndex(Some(fb), scene_at, 2);
            e.setFragmentBuffer_offset_atIndex(Some(&t.groom), 0, 5);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_opaque(&self, e: &RenderEncoder, lv: &LevelScene, slot: usize, light: usize, sb: &Buffer, ids: &Buffer, nodes: &Buffer, bulbs: (usize, usize), state: &FrameState, info: &mut Stats) {
        let p = &self.p;
        let (tri, u32_) = (MTLPrimitiveType::Triangle, MTLIndexType::UInt32);
        e.setDepthStencilState(Some(&p.ds_write));
        // The rider is closest and hides the rest.
        let skinned = |m: &Skinned, x: Span, pso: &RenderPso, (bones, at): (&Buffer, usize), info: &mut Stats| {
            if x.count == 0 {
                return;
            }
            e.setRenderPipelineState(pso);
            unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&m.vertices), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(bones), at, 3);
                e.setVertexBuffer_offset_atIndex(Some(&m.skin), 0, 4);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(tri, x.count, u32_, &m.indices, x.first * 4);
            }
            info.draws += 1;
            info.triangles += x.count / 3;
        };
        let hero = &self.hero()[0];
        skinned(hero, Span { first: 0, count: hero.solid.count + hero.alpha.count }, &p.rider[light], (sb, 0), info);
        for (m, bones, at) in self.crew.drawn(&self.riders, slot) {
            skinned(m, Span { first: 0, count: m.solid.count + m.alpha.count }, &p.rider[light], (bones, at), info);
        }
        let bear = self.cast.bear.is_some().then(|| (&self.bear[0], &self.bear_ring.buffers[slot]));
        if let Some((m, bones)) = bear {
            skinned(m, m.solid, &p.bear[0][light], (bones, 0), info);
        }
        let b = |x: Bone| state.pose.pos(x);
        let feet = (b(Bone::FootF) + b(Bone::FootB)) * 0.5;
        let body = [feet.extend(0.17), b(Bone::Pelvis).extend(0.0), b(Bone::Pelvis).extend(0.19), b(Bone::Neck).extend(0.0), b(Bone::Neck).extend(0.12), (b(Bone::Head) + Vec3::Y * 0.10).extend(0.0)];
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
            e.setVertexBuffer_offset_atIndex(Some(&lv.inst), 0, 3);
        }
        let groups = &self.builder.kit.groups;
        // Order for TBDR: everything without discard, then the terrain, then alpha test.
        let draw = |x: &Batch, alpha: bool, info: &mut Stats| {
            let m = &groups[x.group as usize].lods[x.lod as usize];
            let s = if alpha { m.alpha } else { m.solid };
            if s.count == 0 {
                return;
            }
            instances(e, s, &self.bank.1, x.first as usize, x.count as usize);
            info.draws += 1;
            info.triangles += s.count / 3 * x.count as usize;
        };
        unsafe { e.setVertexBuffer_offset_atIndex(Some(ids), 0, 4) };
        for (alpha, dither) in [(false, false), (true, false), (false, true), (true, true)] {
            e.setRenderPipelineState(&p.mesh[alpha as usize][dither as usize][light]);
            for x in self.batches.iter().filter(|x| x.lod < 3 && x.dither == dither) {
                draw(x, alpha, info);
            }
            if !alpha && !dither {
                if bulbs.1 > 0 {
                    e.setRenderPipelineState(&p.bulb);
                    unsafe { e.setVertexBuffer_offset_atIndex(Some(&lv.bulbs.0), 0, 3) };
                    instances(e, self.bulb.solid, &self.bank.1, bulbs.0, bulbs.1);
                    info.triangles += self.bulb.triangles() * bulbs.1;
                }
                self.draw_cast(e, lv, slot, light, false, info);
                let t = &lv.terrain;
                set_fragment_bytes(e, &self.crew.bodies(body), 4);
                unsafe { e.setVertexBuffer_offset_atIndex(Some(nodes), 0, 3) };
                let parts = [(&p.near[t.ice as usize][light], 0, t.near_count), (&p.far[(light >= 2) as usize], t.near_count, t.nodes.len() - t.near_count)];
                for (pso, first, count) in parts {
                    if count == 0 {
                        continue;
                    }
                    e.setRenderPipelineState(pso);
                    if t.ice {
                        // The near terrain does not need the mountain relief; the ice tile takes its place.
                        unsafe { e.setFragmentTexture_atIndex(Some(if first == 0 { &self.tiles.ice } else { &self.tiles.mount }), 19) };
                    }
                    unsafe {
                        e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(tri, t.index_count, MTLIndexType::UInt16, &t.indices, 0, count, 0, first);
                    }
                    info.draws += 1;
                    info.triangles += t.index_count / 3 * count;
                }
                unsafe {
                    e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
                    e.setVertexBuffer_offset_atIndex(Some(&lv.inst), 0, 3);
                    e.setVertexBuffer_offset_atIndex(Some(ids), 0, 4);
                }
            }
        }
        // Impostors and the far forest.
        unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.boxes), 0, 5) };
        for dither in [false, true] {
            e.setRenderPipelineState(&p.impostor[dither as usize][light]);
            for x in self.batches.iter().filter(|x| x.lod == 3 && x.dither == dither) {
                set_vertex_bytes(e, &(groups[x.group as usize].impostor.unwrap_or(0)), 6);
                unsafe { e.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(MTLPrimitiveType::TriangleStrip, 0, 4, x.count as usize, x.first as usize) };
                info.draws += 1;
                info.triangles += 2 * x.count as usize;
            }
        }
        if !self.far_runs.is_empty() && !self.impostors.boxes.is_empty() {
            e.setRenderPipelineState(&p.fartree[(light >= 2) as usize]);
            unsafe { e.setVertexBuffer_offset_atIndex(Some(&lv.terrain.forest.buffer), 0, 3) };
            for (first, count) in &self.far_runs {
                unsafe { e.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(MTLPrimitiveType::TriangleStrip, 0, 4, *count as usize, *first as usize) };
                info.draws += 1;
                info.triangles += 2 * *count as usize;
            }
        }
        // Alpha-tested cards after everything without alpha test.
        self.draw_cast(e, lv, slot, light, true, info);
        if let Some((m, bones)) = bear {
            skinned(m, m.alpha, &p.bear[1][light], (bones, 0), info);
        }
    }

    /// Rails and moving props: a separate call each, there are dozens rather than thousands.
    fn draw_cast(&self, e: &RenderEncoder, lv: &LevelScene, slot: usize, light: usize, alpha: bool, info: &mut Stats) {
        let (tri, u32_) = (MTLPrimitiveType::Triangle, MTLIndexType::UInt32);
        if !alpha && !lv.rails.list.is_empty() {
            let r = &lv.rails;
            e.setRenderPipelineState(&self.p.rail[light]);
            unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&r.vertices), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(&r.inst), 0, 3);
            }
            let fr = Frustum::new(self.view_now);
            for (i, (c, rad, x)) in r.list.iter().enumerate() {
                if fr.sphere(*c, *rad) {
                    unsafe { e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(tri, x.count, u32_, &r.indices, x.first * 4, 1, 0, i) };
                    info.draws += 1;
                    info.triangles += x.count / 3;
                }
            }
        }
        if self.cast.draws.iter().any(|d| d.seen) {
            e.setRenderPipelineState(&self.p.actor[alpha as usize][light]);
            unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(&self.actor_ring.buffers[slot]), 0, 3);
            }
            for (i, d) in self.cast.draws.iter().enumerate().filter(|(_, d)| d.seen) {
                let x = if alpha { d.mesh.alpha } else { d.mesh.solid };
                if x.count > 0 {
                    unsafe { e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(tri, x.count, u32_, &self.bank.1, x.first * 4, 1, 0, i) };
                    info.draws += 1;
                    info.triangles += x.count / 3;
                }
            }
        }
    }

    /// Transparent glass up close. None in the frame, no calls.
    fn draw_glass(&self, e: &RenderEncoder, lv: &LevelScene, slot: usize, ids: &Buffer, info: &mut Stats) {
        let groups = &self.builder.kit.groups;
        let still = |x: &Batch| if x.lod < 2 { groups[x.group as usize].lods[x.lod as usize].glass } else { Span::default() };
        let moving = |d: &actors::Draw| if d.seen { d.mesh.glass } else { Span::default() };
        let any = [self.batches.iter().any(|x| still(x).count > 0), self.cast.draws.iter().any(|d| moving(d).count > 0)];
        if any == [false; 2] {
            return;
        }
        let mut draw = |s: Span, count: usize, first: usize| {
            instances(e, s, &self.bank.1, first, count);
            info.draws += 1;
            info.triangles += s.count / 3 * count;
        };
        unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0) };
        if any[0] {
            e.setRenderPipelineState(&self.p.glass[0]);
            unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&lv.inst), 0, 3);
                e.setVertexBuffer_offset_atIndex(Some(ids), 0, 4);
            }
            for x in self.batches.iter().filter(|x| still(x).count > 0) {
                draw(still(x), x.count as usize, x.first as usize);
            }
        }
        if any[1] {
            e.setRenderPipelineState(&self.p.glass[1]);
            unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.actor_ring.buffers[slot]), 0, 3) };
            for (i, d) in self.cast.draws.iter().enumerate().filter(|(_, d)| moving(d).count > 0) {
                draw(moving(d), 1, i);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shadow(&self, cb: &CommandBuffer, n: usize, i: usize, lv: &LevelScene, fb: &Buffer, sb: &Buffer, ids: &Buffer, info: &mut Stats) {
        let rp = MTLRenderPassDescriptor::new();
        let d = rp.depthAttachment();
        d.setTexture(Some(&self.shadow));
        d.setSlice(i);
        d.setLoadAction(MTLLoadAction::Clear);
        d.setClearDepth(1.0);
        d.setStoreAction(MTLStoreAction::Store);
        self.timing.render(&rp, n, [Pass::Shadow0, Pass::Shadow1, Pass::Shadow2][i]);
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        e.setDepthStencilState(Some(&self.p.ds_shadow));
        // Blockers in front of the volume are clamped to the near plane rather than clipped.
        e.setDepthClipMode(MTLDepthClipMode::Clamp);
        e.setDepthBias_slopeScale_clamp(1.0, 1.5, 0.01);
        let (tri, u32_) = (MTLPrimitiveType::Triangle, MTLIndexType::UInt32);
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(fb), 0, 1);
            set_vertex_bytes(&e, &(i as u32), 5);
            e.setFragmentTexture_atIndex(Some(&self.atlas), 16);
            let skinned = |r: &Skinned, x: Span, pso: &RenderPso, (bones, at): (&Buffer, usize)| {
                if x.count > 0 {
                    e.setRenderPipelineState(pso);
                    e.setVertexBuffer_offset_atIndex(Some(&r.vertices), 0, 0);
                    e.setVertexBuffer_offset_atIndex(Some(bones), at, 3);
                    e.setVertexBuffer_offset_atIndex(Some(&r.skin), 0, 4);
                    e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(tri, x.count, u32_, &r.indices, x.first * 4);
                }
            };
            if i == 0 {
                let r = &self.hero()[1];
                skinned(r, Span { first: 0, count: r.solid.count + r.alpha.count }, &self.p.shadow_rider, (sb, 0));
                let c = &self.cascades.c[0];
                for (m, bones, at) in self.crew.shadows(&self.riders, n, |p, r| scatter::in_cascade(c.m, p, r, c.size, c.depth, 200.0)) {
                    skinned(m, Span { first: 0, count: m.solid.count + m.alpha.count }, &self.p.shadow_rider, (bones, at));
                }
            }
            if i < 2 && self.cast.bear.is_some() {
                let (b, bones) = (&self.bear[1], &self.bear_ring.buffers[n % FRAMES_IN_FLIGHT]);
                skinned(b, b.solid, &self.p.shadow_bear[0], (bones, 0));
                // Tufts of fur show only in the nearest shadow.
                if i == 0 {
                    skinned(b, b.alpha, &self.p.shadow_bear[1], (bones, 0));
                }
            }
            let c = &self.cascades.c[i];
            let near = |p: Vec3, r: f32| scatter::in_cascade(c.m, p, r, c.size, c.depth, 200.0);
            if !lv.rails.list.is_empty() && i < 2 {
                let r = &lv.rails;
                e.setRenderPipelineState(&self.p.shadow_rail);
                e.setVertexBuffer_offset_atIndex(Some(&r.vertices), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(&r.inst), 0, 3);
                for (k, (_, _, x)) in r.list.iter().enumerate().filter(|(_, l)| near(l.0, l.1)) {
                    e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(tri, x.count, u32_, &r.indices, x.first * 4, 1, 0, k);
                    info.draws += 1;
                }
            }
            if !self.cast.draws.is_empty() {
                e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(&self.actor_ring.buffers[n % FRAMES_IN_FLIGHT]), 0, 3);
                for alpha in [false, true] {
                    e.setRenderPipelineState(&self.p.shadow_actor[alpha as usize]);
                    for (k, d) in self.cast.draws.iter().enumerate() {
                        let x = if alpha { d.shadow.alpha } else { d.shadow.solid };
                        if x.count > 0 && near(d.c, d.r) {
                            e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(tri, x.count, u32_, &self.bank.1, x.first * 4, 1, 0, k);
                            info.draws += 1;
                            info.triangles += x.count / 3;
                        }
                    }
                }
            }
            e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
            e.setVertexBuffer_offset_atIndex(Some(&lv.inst), 0, 3);
            e.setVertexBuffer_offset_atIndex(Some(ids), 0, 4);
        }
        for alpha in [false, true] {
            e.setRenderPipelineState(if alpha { &self.p.shadow_alpha } else { &self.p.shadow });
            for x in &self.shadow_batches[i] {
                let m = &self.builder.kit.groups[x.group as usize].lods[x.lod as usize];
                let s = if alpha { m.alpha } else { m.solid };
                if s.count > 0 {
                    instances(&e, s, &self.bank.1, x.first as usize, x.count as usize);
                    info.draws += 1;
                    info.triangles += s.count / 3 * x.count as usize;
                }
            }
        }
        e.endEncoding();
    }

    /// Bloom: a pyramid down from a quarter of the size and back, with the blur weights from render.html.
    fn draw_bloom(&self, cb: &CommandBuffer, n: usize, full: &Texture, rays: Option<&upscale::RayU>) {
        let d = MTLComputePassDescriptor::new();
        self.timing.compute(&d, n, Pass::Bloom);
        let e = cb.computeCommandEncoderWithDescriptor(&d).unwrap();
        if let Some(u) = rays {
            let t = &self.t.rays;
            upscale::set_compute_bytes(&e, u, 0);
            for (p, a, b) in [(0, &self.t.depth, &t[0]), (1, &t[0], &t[1])] {
                e.setComputePipelineState(&self.p.rays[p]);
                unsafe {
                    e.setTexture_atIndex(Some(a), 0);
                    e.setTexture_atIndex(Some(b), 1);
                }
                e.dispatchThreads_threadsPerThreadgroup(size(b.width(), b.height(), 1), size(8, 8, 1));
            }
        }
        let run = |k: Vec4, a: &Texture, b: &Texture, c: Option<&Texture>| {
            upscale::set_compute_bytes(&e, &k, 0);
            unsafe {
                e.setTexture_atIndex(Some(a), 0);
                e.setTexture_atIndex(Some(b), 1);
                if let Some(c) = c {
                    e.setTexture_atIndex(Some(c), 2);
                }
            }
            e.dispatchThreads_threadsPerThreadgroup(size(b.width(), b.height(), 1), size(8, 8, 1));
        };
        let (dn, up) = (&self.t.bloom, &self.t.bloom_up);
        e.setComputePipelineState(&self.p.bloom_down[!self.t.upscaler.is_metalfx() as usize]);
        run(vec4(1.0, 1.0, 0.0, 0.0), full, &dn[0], None);
        for i in 1..dn.len() {
            run(vec4(1.0, 0.0, 0.0, 0.0), &dn[i - 1], &dn[i], None);
        }
        // Level weights: 0.42 0.23 0.16 0.11 0.08, folded into a chain.
        const W: [f32; 5] = [0.42, 0.23, 0.16, 0.11, 0.08];
        e.setComputePipelineState(&self.p.bloom_up);
        let last = dn.len() - 1;
        for i in (0..last).rev() {
            let (low, k) = if i + 1 == last { (&dn[last], W[last]) } else { (&up[i + 1], 1.0) };
            run(vec4(W[i], k, 0.0, 0.0), low, &up[i], Some(&dn[i]));
        }
        e.endEncoding();
    }
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}
