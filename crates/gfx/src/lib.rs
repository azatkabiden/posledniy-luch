//! Рендер сцены: рельеф, снег, лес, деревня, небо, воздух и постобработка.
//!
//! Кадр (всё в одном командном буфере): тени солнца -> объём лучей -> основной проход в тайловой памяти
//! (непрозрачное, небо, дымка, ореолы, эффекты) -> временной апскейл -> блум -> вывод с интерфейсом.
mod assets;
mod bake;
mod config;
mod cull;
mod light;
mod pipelines;
mod scatter;
mod terrain;
mod timing;
mod uniforms;
mod upscale;

pub use assets::{Image, RendererAssets};
pub use config::{Quality, RenderConfig};
pub use timing::{PASS_NAMES, PASSES, Pass, Stats};

use assets::{BankBuilder, MeshRef};
use core3d::{atmosphere::Atmosphere, frame::FrameState, rig::{BONES, Bone}, scene::*};
use cull::Frustum;
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec4};
use gpu::{mtl::*, *};
use light::Cascades;
use pipelines::Pipelines;
use scatter::{Batch, GpuPoint, Group, Scatter};
use std::{ffi::c_void, ptr::NonNull, time::Instant};
use terrain::{FOREST_RANGE, Terrain, grid_u};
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

/// Объекты Metal можно передавать между потоками; objc2 просто не объявляет этого для ресурсов.
struct Ready<T>(T);
unsafe impl<T> Send for Ready<T> {}

/// Текстуры, зависящие от размера кадра.
struct Targets {
    out: (usize, usize),
    /// Наибольший размер рендера; фактический меняется в каждом кадре.
    max: (usize, usize),
    color: Texture,
    motion: Texture,
    linear: Texture,
    depth: Texture,
    bloom: Vec<Texture>,
    bloom_up: Vec<Texture>,
    upscaler: Upscaler,
}

struct RiderMesh {
    vertices: Buffer,
    skin: Buffer,
    indices: Buffer,
    count: usize,
}

pub struct Renderer {
    gpu: Gpu,
    pub config: RenderConfig,
    p: Pipelines,
    terrain: Terrain,
    tiles: bake::Tiles,
    impostors: bake::Impostors,
    tree_h: Texture,
    scatter: Scatter,
    bank: (Buffer, Buffer),
    inst: Buffer,
    atlas: Texture,
    rider: RiderMesh,
    rider_shadow: RiderMesh,
    bulb: MeshRef,
    bulbs: (Buffer, Vec<GpuPoint>),
    halos: (Buffer, Vec<GpuPoint>),
    cables: (Buffer, Vec<scatter::GpuCable>),
    lamps: Vec<Lamp>,
    near: core3d::grid::Grid<f32>,
    boxes: Buffer,
    no_trail: Texture,
    base: Scene,
    // динамика
    t: Targets,
    shadow: Texture,
    volume: [Texture; 3],
    vol_on: bool,
    frames: Ring,
    skins: Ring,
    ids_ring: Ring,
    nodes_ring: Ring,
    cascades: Cascades,
    timing: Timing,
    index: u32,
    scale: f32,
    seen: u64,
    slow: u32,
    prev_vp: Option<Mat4>,
    prev_skin: Option<[Mat4; BONES]>,
    prev_time: f32,
    frame: Frame,
    // переиспользуемые списки: в кадре память не выделяется
    ids: Vec<u32>,
    batches: Vec<Batch>,
    shadow_batches: [Vec<Batch>; 3],
    far_runs: Vec<(u32, u32)>,
}

const VERTEX_TEX: [usize; 8] = [0, 1, 7, 8, 9, 10, 14, 19];
const IDS_CAP: usize = 1 << 18;

impl Renderer {
    pub fn new(gpu: &Gpu, world: &World, a: RendererAssets, config: RenderConfig) -> Self {
        let clock = Instant::now();
        let lap = |s: &str| {
            if std::env::var_os("GFX_TIMING").is_some() {
                eprintln!("gfx {s}: {:.0} мс, память видеокарты {} МБ", clock.elapsed().as_secs_f32() * 1000.0, gpu.device.currentAllocatedSize() >> 20);
            }
        };
        let ((libs, p), terrain) = rayon::join(
            || {
                let l = pipelines::libraries(gpu);
                let p = Pipelines::new(gpu, &l);
                (l, p)
            },
            || Ready(Terrain::new(gpu, world)),
        );
        let Ready(terrain) = terrain;
        lap("конвейеры и рельеф");
        let mut bank = BankBuilder::default();
        let mut groups = vec![];
        let mut raw = vec![];
        let mut imp = vec![];
        for (v, lods) in a.trees.iter().enumerate() {
            let refs: Vec<MeshRef> = lods.iter().map(|m| bank.add(m)).collect();
            let m = &lods[0];
            let half = m.vertices.iter().map(|v| v.pos[0].hypot(v.pos[2])).fold(0.05, f32::max) * 1.02;
            let (lo, hi) = m.bounds();
            imp.push((refs[0], vec4(half, lo.y.max(-0.03), hi.y * 1.01, 0.0)));
            // Импостер снят с подробной модели и вблизи точнее третьего меша, поэтому сменяет сразу второй.
            groups.push(Group { lods: refs, steps: [1.9, 5.2, 5.2], impostor: Some(v as u32), limit: 400.0 });
        }
        let first_prop = groups.len();
        for (_, lods) in &a.props {
            let refs: Vec<MeshRef> = lods.iter().map(|m| bank.add(m)).collect();
            let r = refs[0].radius;
            groups.push(Group { lods: refs, steps: [r * 9.0, r * 26.0, f32::MAX], impostor: None, limit: r * 900.0 });
        }
        let bulb = bank.add(&a.bulb);
        if first_prop > 0 {
            raw.extend(world.trees.iter().map(|t| ((t.variant as usize % first_prop) as u16, scatter::tree_inst(world, t))));
        }
        for i in &world.props {
            if let Some(k) = a.props.iter().position(|(k, _)| *k == i.kind) {
                raw.push(((first_prop + k) as u16, scatter::prop_inst(world, i)));
            }
        }
        let scatter = Scatter::new(groups, raw);
        let bank = bank.finish(gpu);
        lap("модели");
        let atlas = a.needles.upload(gpu);
        let tiles = bake::tiles(gpu, &libs);
        let impostors = bake::impostors(gpu, &libs, &bank.0, &bank.1, &atlas, &tiles.noise, &imp);
        let (tree_h, tg, ts) = bake::tree_horizon(gpu, &libs, world, &terrain.near_h);
        lap("запекание");

        let rider = |m: &core3d::mesh::SkinnedMesh| RiderMesh { vertices: gpu.buffer(&m.mesh.vertices), skin: gpu.buffer(&m.skin), indices: gpu.buffer(&m.mesh.indices), count: m.mesh.indices.len() };
        let (cables, bulbs, halos) = (scatter::cables(world), scatter::bulbs(world), scatter::halos(world));
        let mut base: Scene = bytemuck::Zeroable::zeroed();
        (base.near_grid, base.near_size) = grid_u(&world.near);
        (base.far_grid, base.far_size) = grid_u(&world.far);
        (base.sunh_grid, base.sunh_size) = grid_u(&world.sun_horizon);
        (base.fsun_grid, base.fsun_size) = grid_u(&world.far_sun_horizon);
        (base.lamp_grid, base.lamp_size) = grid_u(&world.lamp_map);
        (base.tree_grid, base.tree_size) = (tg, ts);
        base.lamp_color = terrain.lamp_color;
        base.valley = vec4(terrain.valley_y, 260.0, 0.95, FOREST_RANGE);
        base.groom = terrain.groom_u;
        base.extra.y = 1.0;
        base.extra.z = 0.022;

        let cell = std::mem::size_of::<Frame>().next_multiple_of(256) + std::mem::size_of::<Scene>();
        let out = Self {
            t: Self::targets(gpu, &config, 64, 64),
            shadow: Self::shadow_map(gpu, config.shadow_size),
            volume: Self::volumes(gpu, config.volume),
            vol_on: false,
            inst: gpu.buffer(&scatter.inst),
            boxes: gpu.buffer(&impostors.boxes),
            rider: rider(&a.rider),
            rider_shadow: if a.rider_shadow.mesh.indices.is_empty() { rider(&a.rider) } else { rider(&a.rider_shadow) },
            bulbs: (gpu.buffer(&bulbs), bulbs),
            halos: (gpu.buffer(&halos), halos),
            cables: (gpu.buffer(&cables), cables),
            lamps: world.lamps.clone(),
            near: world.near.clone(),
            no_trail: gpu.texture_from(MTLPixelFormat::RGBA8Unorm, 1, 1, 4, &[0; 4], false),
            frames: Ring::new(gpu, cell),
            skins: Ring::new(gpu, BONES * 128),
            ids_ring: Ring::new(gpu, IDS_CAP * 4),
            nodes_ring: Ring::new(gpu, 8192 * 16),
            cascades: Cascades::new(),
            timing: Timing::new(gpu),
            index: 0,
            scale: config.scale,
            seen: 0,
            slow: 0,
            prev_vp: None,
            prev_skin: None,
            prev_time: 0.0,
            frame: bytemuck::Zeroable::zeroed(),
            ids: Vec::with_capacity(IDS_CAP),
            batches: Vec::with_capacity(1024),
            shadow_batches: std::array::from_fn(|_| Vec::with_capacity(512)),
            far_runs: Vec::with_capacity(1024),
            gpu: gpu.clone(),
            config,
            p,
            terrain,
            tiles,
            impostors,
            tree_h,
            scatter,
            bank,
            atlas,
            bulb,
            base,
        };
        lap("готово");
        out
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
            upscaler: Upscaler::new(gpu, max, min, (w, h), c.metalfx),
        }
    }

    /// Размер вывода в пикселях.
    pub fn resize(&mut self, out_w: usize, out_h: usize) {
        if self.t.out != (out_w, out_h) {
            self.t = Self::targets(&self.gpu, &self.config, out_w.max(16), out_h.max(16));
            self.prev_vp = None;
        }
    }
    /// Сменить настройки качества на ходу.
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
    /// Данные последнего кадра (матрицы, лампы, свет): нужны интерфейсу и отладке.
    pub fn frame(&self) -> &Frame {
        &self.frame
    }
    pub fn uses_metalfx(&self) -> bool {
        self.t.upscaler.is_metalfx()
    }

    /// Динамическое разрешение: быстро вниз при перегрузке, медленно вверх, крупными шагами.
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
        self.adapt();
        let cfg = self.config;
        let n = self.index as usize;
        let slot = n % FRAMES_IN_FLIGHT;
        let out = self.t.out;
        let rs = (((out.0 as f32 * self.scale).round() as usize).clamp(16, self.t.max.0), ((out.1 as f32 * self.scale).round() as usize).clamp(16, self.t.max.1));
        let cut = state.camera.cut || self.prev_vp.is_none();

        // --- данные кадра ---
        let phases = (8.0 / (self.scale * self.scale)).ceil() as u32;
        let jitter = vec2(halton(self.index % phases + 1, 2) - 0.5, halton(self.index % phases + 1, 3) - 0.5);
        let mut f = Frame::new(state, vec2(rs.0 as f32, rs.1 as f32), jitter, self.index, if cut { None } else { self.prev_vp }, &self.lamps);
        let atm = Atmosphere::at(state.tod);
        let sun = atm.sun_dir();
        let (eye, dir) = (state.camera.eye, state.camera.dir);
        let rider = state.pose.pos(Bone::Pelvis);
        let has_sun = atm.sun_color.x > 0.004;
        let has_lamps = self.lamps.iter().any(|l| state.tod > l.on_at);
        let redraw = if has_sun { self.cascades.update(eye, dir, rider, sun, cfg.shadow_size) } else { [false; 3] };
        for i in 0..CASCADES {
            f.shadow[i] = self.cascades.c[i].m;
            f.splits[i] = self.cascades.c[i].size;
        }

        let mut s = self.base;
        s.sh = sky_sh(&atm, state.tod);
        s.alpen = alpenglow(state.tod).extend(0.00056);
        let ground = self.near.bilinear(vec2(eye.x, eye.z));
        let inside = self.near.contains(vec2(eye.x, eye.z));
        let eye_h = if inside { (eye.y - ground).abs() } else { 0.0 };
        s.focus = rider.extend(eye_h);
        // Радиусы уровней растут с длиной фокуса: на экране треугольники остаются одного размера.
        let zoom = 0.4766 / (state.camera.fov_y * 0.5).tan();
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

        // --- отсечение ---
        let vp = f.view_proj_nj;
        let fr = Frustum::new(vp);
        self.ids.clear();
        self.batches.clear();
        self.scatter.view(&fr, eye, cfg.lod * zoom, &mut self.ids, &mut self.batches);
        for i in 0..CASCADES {
            self.shadow_batches[i].clear();
            if redraw[i] {
                let c = &self.cascades.c[i];
                let (reach, min_lod) = [(60.0, 1), (170.0, 2), (260.0, 2)][i];
                self.scatter.shadow(c.m, c.size, c.depth, reach, eye, cfg.lod, min_lod, &mut self.ids, &mut self.shadow_batches[i]);
            }
        }
        let mut points = |all: &[GpuPoint], r: f32, range: f32| {
            let a = self.ids.len();
            if has_lamps {
                scatter::visible_points(all, &fr, eye, r, range, state.tod, &mut self.ids);
            }
            (a, self.ids.len() - a)
        };
        let bulbs = {
            let a = points(&self.bulbs.1, 0.2, 320.0);
            (a.0, a.1)
        };
        let halos = points(&self.halos.1, 9.0, 420.0);
        let cables = {
            let a = self.ids.len();
            for (i, c) in self.cables.1.iter().enumerate() {
                let (p, q) = (Vec3::from(c.a), Vec3::from(c.b));
                if fr.aabb(p.min(q) - Vec3::Y * c.sag * 1.1 - 0.1, p.max(q) + 0.1) && eye.distance((p + q) * 0.5) < 700.0 + p.distance(q) {
                    self.ids.push(i as u32);
                }
            }
            (a, self.ids.len() - a)
        };
        self.ids.truncate(IDS_CAP);
        self.terrain.select(&fr, eye, rider, eye_h, nr, fr_);
        self.terrain.nodes.truncate(8192);
        self.terrain.forest.visible(&mut self.far_runs, &fr, eye, FOREST_RANGE);

        // --- кольцевые буферы ---
        let scene_at = std::mem::size_of::<Frame>().next_multiple_of(256);
        let fb = self.frames.write(slot, std::slice::from_ref(&f)).clone();
        write(&fb, scene_at, std::slice::from_ref(&s));
        let cur = state.pose.skin_matrices();
        let sb = self.skins.write(slot, &cur).clone();
        write(&sb, BONES * 64, if cut { &cur } else { self.prev_skin.as_ref().unwrap_or(&cur) });
        let ids = self.ids_ring.write(slot, &self.ids).clone();
        let nodes = self.nodes_ring.write(slot, &self.terrain.nodes).clone();

        if let Some(fx) = effects.as_deref_mut() {
            fx.compute(cb, state, &f, &fb);
        }
        let mut used = [false; PASSES];
        let mut info = Stats { render_size: rs, ..Default::default() };

        // --- тени ---
        for i in 0..CASCADES {
            if redraw[i] {
                used[i] = true;
                self.draw_shadow(cb, n, i, &fb, &sb, &ids, &mut info);
            }
        }

        // --- объём ---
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
                for (i, t) in [&self.volume[hist], &self.volume[3 - hist], &self.shadow, &self.terrain.hollow, &self.tiles.noise, &self.tiles.blue].into_iter().enumerate() {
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

        // --- основной проход ---
        let light = match (has_sun, has_lamps) {
            (true, false) => 0,
            (true, true) => 1,
            _ => 2,
        };
        let rp = MTLRenderPassDescriptor::new();
        for (i, t) in [&self.t.color, &self.t.motion, &self.t.linear].into_iter().enumerate() {
            let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(i) };
            a.setTexture(Some(t));
            // Небо закрывает весь фон, поэтому чистить нужно только глубину.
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
        self.bind_scene(e, &fb, scene_at, effects.as_ref().map_or(none, |f| f.trail()));
        self.draw_opaque(e, light, &sb, &ids, &nodes, bulbs, state, &mut info);

        // Небо только там, где ничего нет; дымка только там, где что-то есть.
        let vol = volume as usize;
        e.setDepthStencilState(Some(&self.p.ds_sky));
        e.setRenderPipelineState(&self.p.sky[vol]);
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
                    e.setVertexBuffer_offset_atIndex(Some(&ids), list.0 * 4, 4);
                    e.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, verts, list.1);
                }
            }
        };
        strips(&self.p.cable, &self.cables.0, cables, 50);
        if state.tod > 0.58 && self.terrain.spark_count > 0 {
            strips(&self.p.spark, &self.terrain.sparks, (0, self.terrain.spark_count), 4);
        }
        strips(&self.p.halo, &self.halos.0, halos, 4);
        if let Some(fx) = effects {
            fx.draw(e, &fb);
        }
        e.endEncoding();

        // --- апскейл ---
        used[Pass::Taa as usize] = true;
        let input = upscale::Input { color: &self.t.color, depth: &self.t.depth, motion: &self.t.motion, size: rs, jitter, reset: cut, exposure: atm.exposure };
        let full = self.t.upscaler.encode(cb, &self.p, &input).clone();
        self.draw_bloom(cb, n, &full);
        used[Pass::Bloom as usize] = true;

        let own = !self.t.upscaler.is_metalfx() as usize;

        // --- вывод ---
        let rp = MTLRenderPassDescriptor::new();
        let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
        a.setTexture(Some(target));
        a.setLoadAction(MTLLoadAction::DontCare);
        a.setStoreAction(MTLStoreAction::Store);
        self.timing.render(&rp, n, Pass::Output);
        used[Pass::Output as usize] = true;
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        e.setRenderPipelineState(&self.p.output[own]);
        let post = PostU { exposure: atm.exposure * cfg.exposure, bloom: cfg.bloom, vignette: 0.55, grain: cfg.grain, size: vec2(out.0 as f32, out.1 as f32), uv_scale: Vec2::ONE, frame: (self.index % 4096) as f32, pad: [0.0; 3] };
        set_fragment_bytes(&e, &post, 0);
        unsafe {
            e.setFragmentTexture_atIndex(Some(&full), 0);
            e.setFragmentTexture_atIndex(Some(&self.t.bloom_up[0]), 1);
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        if let Some(o) = overlay {
            o(&e);
        }
        e.endEncoding();

        self.prev_vp = Some(vp);
        self.prev_skin = Some(cur);
        self.prev_time = state.time;
        self.frame = f;
        self.index = self.index.wrapping_add(1);
        info.cpu_ms = clock.elapsed().as_secs_f32() * 1000.0;
        self.timing.finish(cb, n, used, info);
    }

    /// Один набор текстур на весь проход: между вызовами меняются только буферы.
    fn bind_scene(&self, e: &RenderEncoder, fb: &Buffer, scene_at: usize, trail: [&Texture; 2]) {
        let t = &self.terrain;
        let v: [&Texture; 21] = [
            &t.near_h, &t.far_h, &self.shadow, &self.tiles.detail, &self.tiles.noise, &t.near_grad, &t.surface, &t.sun_h, &self.tree_h, trail[0], trail[1], &t.lamp_map, &t.lamp_dir, &t.far_grad, &t.far_sun, &t.cover, &self.atlas,
            &self.impostors.color, &self.impostors.normal, &self.tiles.mount, &self.tiles.blue,
        ];
        unsafe {
            for (i, x) in v.iter().enumerate() {
                if i == 1 {
                    // Во фрагментах этот слот занят объёмом лучей.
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
    fn draw_opaque(&self, e: &RenderEncoder, light: usize, sb: &Buffer, ids: &Buffer, nodes: &Buffer, bulbs: (usize, usize), state: &FrameState, info: &mut Stats) {
        let p = &self.p;
        let (tri, u32_) = (MTLPrimitiveType::Triangle, MTLIndexType::UInt32);
        e.setDepthStencilState(Some(&p.ds_write));
        // Райдер ближе всех и закрывает остальное.
        if self.rider.count > 0 {
            e.setRenderPipelineState(&p.rider[light]);
            unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&self.rider.vertices), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(sb), 0, 3);
                e.setVertexBuffer_offset_atIndex(Some(&self.rider.skin), 0, 4);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(tri, self.rider.count, u32_, &self.rider.indices, 0);
            }
            info.draws += 1;
            info.triangles += self.rider.count / 3;
        }
        let b = |x: Bone| state.pose.pos(x);
        let feet = (b(Bone::FootF) + b(Bone::FootB)) * 0.5;
        let body = [feet.extend(0.17), b(Bone::Pelvis).extend(0.0), b(Bone::Pelvis).extend(0.19), b(Bone::Neck).extend(0.0), b(Bone::Neck).extend(0.12), (b(Bone::Head) + Vec3::Y * 0.10).extend(0.0)];
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
            e.setVertexBuffer_offset_atIndex(Some(&self.inst), 0, 3);
        }
        // Порядок под TBDR: всё без discard, затем рельеф, затем альфа-тест.
        let draw = |x: &Batch, alpha: bool, info: &mut Stats| {
            let m = &self.scatter.groups[x.group as usize].lods[x.lod as usize];
            let s = if alpha { m.alpha } else { m.solid };
            if s.count == 0 {
                return;
            }
            unsafe {
                e.setVertexBufferOffset_atIndex(x.first as usize * 4, 4);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(tri, s.count, u32_, &self.bank.1, s.first * 4, x.count as usize);
            }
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
                    unsafe {
                        e.setVertexBuffer_offset_atIndex(Some(&self.bulbs.0), 0, 3);
                        e.setVertexBufferOffset_atIndex(bulbs.0 * 4, 4);
                        e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(tri, self.bulb.solid.count, u32_, &self.bank.1, self.bulb.solid.first * 4, bulbs.1);
                    }
                    info.triangles += self.bulb.triangles() * bulbs.1;
                }
                let t = &self.terrain;
                set_fragment_bytes(e, &body, 4);
                unsafe { e.setVertexBuffer_offset_atIndex(Some(nodes), 0, 3) };
                let parts = [(&p.near[light], 0, t.near_count), (&p.far[(light == 2) as usize], t.near_count, t.nodes.len() - t.near_count)];
                for (pso, first, count) in parts {
                    if count == 0 {
                        continue;
                    }
                    e.setRenderPipelineState(pso);
                    unsafe {
                        e.setVertexBufferOffset_atIndex(first * 16, 3);
                        e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(tri, t.index_count, MTLIndexType::UInt16, &t.indices, 0, count);
                    }
                    info.draws += 1;
                    info.triangles += t.index_count / 3 * count;
                }
                unsafe {
                    e.setVertexBuffer_offset_atIndex(Some(&self.inst), 0, 3);
                    e.setVertexBuffer_offset_atIndex(Some(ids), 0, 4);
                }
            }
        }
        // Импостеры и дальний лес.
        unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.boxes), 0, 5) };
        for dither in [false, true] {
            e.setRenderPipelineState(&p.impostor[dither as usize][light]);
            for x in self.batches.iter().filter(|x| x.lod == 3 && x.dither == dither) {
                set_vertex_bytes(e, &(self.scatter.groups[x.group as usize].impostor.unwrap_or(0)), 6);
                unsafe {
                    e.setVertexBufferOffset_atIndex(x.first as usize * 4, 4);
                    e.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, 4, x.count as usize);
                }
                info.draws += 1;
                info.triangles += 2 * x.count as usize;
            }
        }
        if !self.far_runs.is_empty() && !self.impostors.boxes.is_empty() {
            e.setRenderPipelineState(&p.fartree[(light == 2) as usize]);
            unsafe { e.setVertexBuffer_offset_atIndex(Some(&self.terrain.forest.buffer), 0, 3) };
            for (first, count) in &self.far_runs {
                unsafe {
                    e.setVertexBufferOffset_atIndex(*first as usize * 16, 3);
                    e.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, 4, *count as usize);
                }
                info.draws += 1;
                info.triangles += 2 * *count as usize;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shadow(&self, cb: &CommandBuffer, n: usize, i: usize, fb: &Buffer, sb: &Buffer, ids: &Buffer, info: &mut Stats) {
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
        // Заслоны перед объёмом прижимаются к ближней плоскости, а не отсекаются.
        e.setDepthClipMode(MTLDepthClipMode::Clamp);
        e.setDepthBias_slopeScale_clamp(1.0, 1.5, 0.01);
        let (tri, u32_) = (MTLPrimitiveType::Triangle, MTLIndexType::UInt32);
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(fb), 0, 1);
            set_vertex_bytes(&e, &(i as u32), 5);
            e.setFragmentTexture_atIndex(Some(&self.atlas), 16);
            if i == 0 && self.rider_shadow.count > 0 {
                let r = &self.rider_shadow;
                e.setRenderPipelineState(&self.p.shadow_rider);
                e.setVertexBuffer_offset_atIndex(Some(&r.vertices), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(sb), 0, 3);
                e.setVertexBuffer_offset_atIndex(Some(&r.skin), 0, 4);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(tri, r.count, u32_, &r.indices, 0);
            }
            e.setVertexBuffer_offset_atIndex(Some(&self.bank.0), 0, 0);
            e.setVertexBuffer_offset_atIndex(Some(&self.inst), 0, 3);
            e.setVertexBuffer_offset_atIndex(Some(ids), 0, 4);
        }
        for alpha in [false, true] {
            e.setRenderPipelineState(if alpha { &self.p.shadow_alpha } else { &self.p.shadow });
            for x in &self.shadow_batches[i] {
                let m = &self.scatter.groups[x.group as usize].lods[x.lod as usize];
                let s = if alpha { m.alpha } else { m.solid };
                if s.count > 0 {
                    unsafe {
                        e.setVertexBufferOffset_atIndex(x.first as usize * 4, 4);
                        e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(tri, s.count, u32_, &self.bank.1, s.first * 4, x.count as usize);
                    }
                    info.draws += 1;
                    info.triangles += s.count / 3 * x.count as usize;
                }
            }
        }
        e.endEncoding();
    }

    /// Блум: пирамида вниз с четверти размера и обратно с весами размытий из render.html.
    fn draw_bloom(&self, cb: &CommandBuffer, n: usize, full: &Texture) {
        let d = MTLComputePassDescriptor::new();
        self.timing.compute(&d, n, Pass::Bloom);
        let e = cb.computeCommandEncoderWithDescriptor(&d).unwrap();
        let run = |k: Vec4, a: &Texture, b: &Texture, c: Option<&Texture>| {
            upscale::set_compute_bytes(&e, &k, 0);
            unsafe {
                e.setTexture_atIndex(Some(a), 0);
                e.setTexture_atIndex(Some(b), 1);
                if c.is_some() {
                    e.setTexture_atIndex(c.map(|v| &**v), 2);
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
        // Веса уровней: 0.42 0.23 0.16 0.11 0.08, свёрнутые в цепочку.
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
