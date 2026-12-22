//! Снежные эффекты: след доски, брызги, снегопад, позёмка, дым труб, костёр.
//!
//! Всё движение считает GPU. Процессор раз в кадр решает, сколько и откуда летит снега, и помнит только номера
//! живых частиц, поэтому кадр не выделяет память и ничего не читает обратно.
mod pool;
mod spray;
mod trail;

use bytemuck::{Pod, Zeroable};
use core3d::{
    atmosphere::smooth,
    frame::FrameState,
    grid::Grid,
    rig::Bone,
    scene::{PropKind, World},
};
use glam::{IVec4, Vec3, Vec4};
use gpu::{Buffer, CommandBuffer, ComputeEncoder, ComputePso, DepthState, Frame, Gpu, RenderEncoder, RenderPso, SceneEffects, Texture, mtl::*, slots, targets};
use objc2::runtime::ProtocolObject;
use pool::Pool;
use spray::{Bursts, Spray};
use std::{ffi::c_void, ptr::NonNull};
use trail::Trail;

const GRAINS: u32 = 1 << 15;
const DUST: u32 = 1 << 12;
/// Решётка плотности: совпадает с `GRID` в particles.metal.
const GRID: [usize; 3] = [64, 20, 64];
const GRID_CELL: f32 = 0.30;
const PARTICLE: usize = 64;
const SMOKE_PUFFS: usize = 26;
const FLAMES: usize = 10;
const SPARKS: usize = 36;
const RIBBONS: u32 = 90;
/// Слои снегопада: размер коробки, хлопьев при полной силе, размах порхания.
const FLAKES: [(f32, f32, f32); 3] = [(5.0, 330.0, 0.05), (15.0, 1900.0, 0.12), (42.0, 5200.0, 0.25)];
const HOPPERS: (f32, f32) = (24.0, 2600.0);

/// Раскладка = `FxU` в particles.metal.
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
    breath: Vec4,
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
    _pad: [f32; 2],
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

/// Сколько чего живёт сейчас (для отладки и замеров).
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub dust: u32,
    pub grains: u32,
}

struct Pipes {
    emit: ComputePso,
    dust: ComputePso,
    grain: ComputePso,
    draw_dust: RenderPso,
    draw_grain: RenderPso,
    draw_flake: RenderPso,
    draw_ribbon: RenderPso,
    draw_smoke: RenderPso,
    draw_fire: RenderPso,
    draw_spark: RenderPso,
    depth: DepthState,
}

pub struct Fx {
    /// Доля частиц: 1 полная картина, 0.5 экономно. Можно менять на ходу.
    pub quality: f32,
    /// Множитель силы снегопада (настройка вкуса, 0 выключает).
    pub snowfall: f32,
    /// Биты: 1 дым, 2 позёмка, 4 пыль, 8 крупинки, 16 костёр, 32 снегопад. Только для замеров.
    #[doc(hidden)]
    pub parts: u32,
    pipes: Pipes,
    trail: Trail,
    spray: Spray,
    bursts: Bursts,
    dust: Pool,
    grains: Pool,
    dust_buf: Buffer,
    grain_buf: Buffer,
    /// Две решётки плотности: в одну пишем, прошлую читаем.
    grids: [Buffer; 2],
    grid_org: Vec4,
    flip: usize,
    quads: Buffer,
    height: Grid<f32>,
    height_tex: Texture,
    horizon_tex: Texture,
    puff: [Texture; 2],
    noise: Texture,
    curl: Texture,
    smoke: Vec<Vec4>,
    fires: Vec<Vec4>,
    near_smoke: Vec<Vec4>,
    near_fires: Vec<Vec4>,
    u: FxU,
    clock: f32,
    wind: Option<Vec3>,
    drift: Vec3,
    ground: Vec3,
    /// Дробные остатки счётчиков рождения, чтобы поток не зависел от частоты кадров.
    carry: [f32; spray::MAX_BURSTS],
    back_first: bool,
}

const SHADERS: &str = concat!(include_str!("../shaders/trail.metal"), "\n", include_str!("../shaders/bake.metal"), "\n", include_str!("../shaders/particles.metal"), "\n", include_str!("../shaders/air.metal"));

impl Fx {
    pub fn new(gpu: &Gpu, world: &World) -> Self {
        let lib = gpu.library("fx", SHADERS);
        let (puff, noise, curl) = bake(gpu, &lib);
        let h = &world.near;
        let height_tex = gpu.texture_from(MTLPixelFormat::R32Float, h.w, h.h, 4, bytemuck::cast_slice(&h.data), false);
        let hz = &world.sun_horizon;
        let half: Vec<u16> = hz.data.iter().map(|v| core3d::mesh::f16(*v)).collect();
        let horizon_tex = if half.is_empty() {
            gpu.texture_from(MTLPixelFormat::R16Float, 1, 1, 2, bytemuck::cast_slice(&[core3d::mesh::f16(-1.0)]), false)
        } else {
            gpu.texture_from(MTLPixelFormat::R16Float, hz.w, hz.h, 2, bytemuck::cast_slice(&half), false)
        };
        let mut quads = Vec::with_capacity(GRAINS as usize * 6);
        for i in 0..GRAINS {
            quads.extend([0, 1, 2, 2, 1, 3].map(|k| i * 4 + k));
        }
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
        Self {
            quality: 1.0,
            snowfall: 1.0,
            parts: !0,
            pipes: Pipes::new(gpu, &lib),
            trail: Trail::new(gpu, &lib),
            spray: Spray::new(world),
            bursts: Bursts::new(),
            dust: Pool::new(DUST),
            grains: Pool::new(GRAINS),
            dust_buf: gpu.private_buffer(DUST as usize * PARTICLE),
            grain_buf: gpu.private_buffer(GRAINS as usize * PARTICLE),
            grids: std::array::from_fn(|_| zero(gpu.private_buffer(grid_bytes))),
            grid_org: Vec4::new(0.0, 0.0, 0.0, GRID_CELL),
            flip: 0,
            quads: gpu.buffer(&quads),
            height: h.clone(),
            height_tex,
            horizon_tex,
            puff,
            noise,
            curl,
            near_smoke: Vec::with_capacity(smoke.len()),
            near_fires: Vec::with_capacity(fires.len()),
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
            carry: [0.0; spray::MAX_BURSTS],
            back_first: true,
        }
    }

    /// Респаун: стереть след и всё, что летит.
    pub fn reset(&mut self) {
        self.trail.reset();
        self.spray.reset();
        self.dust.clear();
        self.grains.clear();
        self.carry = [0.0; spray::MAX_BURSTS];
    }

    /// Атлас клубов: посмотреть глазами в примере.
    #[doc(hidden)]
    pub fn atlas(&self) -> [&Texture; 2] {
        [&self.puff[0], &self.puff[1]]
    }

    pub fn stats(&self) -> Stats {
        Stats { dust: self.dust.live(), grains: self.grains.live() }
    }

    fn update_uniforms(&mut self, s: &FrameState, dt: f32) {
        self.clock += dt;
        // Порывы сглаживаем: столб дыма и снегопад не должны дёргаться вместе с ветром.
        let k = 1.0 - (-dt / 2.5).exp();
        let wind = self.wind.map_or(s.wind, |w| w.lerp(s.wind, k));
        self.wind = Some(wind);
        let prev = self.drift;
        self.drift += (wind * 0.75 + Vec3::NEG_Y * 0.85) * dt;
        self.ground += wind * 2.2 * dt;
        // Хребет сухой и ветреный, к деревне снегопад густеет.
        let fall = if s.tod < 0.36 { 0.24 + 0.06 * s.tod / 0.36 } else { 0.30 + 0.32 * smooth((s.tod - 0.36) / 0.5) };
        let ridge = (1.0 - smooth((s.tod - 0.12) / 0.16)) * (wind.length() / 3.5).clamp(0.0, 1.2);
        let back = s.pose.pos(Bone::Board) - s.velocity.normalize_or_zero() * 4.0;
        let org = (back - Vec3::new(GRID[0] as f32 * 0.5, 6.0, GRID[2] as f32 * 0.5) * GRID_CELL) / GRID_CELL;
        let old = self.grid_org;
        self.grid_org = (org.floor() * GRID_CELL).extend(GRID_CELL);
        let u = &mut self.u;
        u.grid_prev = old;
        u.grid_cur = self.grid_org;
        u.wind = wind.extend(self.clock);
        u.drift = self.drift.extend(fall * self.snowfall);
        u.drift_prev = prev.extend(dt);
        u.ground = self.ground.extend(ridge);
        self.back_first = s.camera.dir.dot(s.velocity) >= 0.0;
        let eye = s.camera.eye;
        self.near_smoke.clear();
        self.near_smoke.extend(self.smoke.iter().filter(|p| p.truncate().distance(eye) < 420.0));
        // Дальние столбы рисуем первыми.
        self.near_smoke.sort_unstable_by(|a, b| b.truncate().distance_squared(eye).total_cmp(&a.truncate().distance_squared(eye)));
        self.near_smoke.truncate(48);
        self.near_fires.clear();
        self.near_fires.extend(self.fires.iter().filter(|p| p.truncate().distance(eye) < 260.0).take(8));
    }

    fn quads(&self, e: &RenderEncoder, n: u32) {
        unsafe {
            e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, n.min(GRAINS) as usize * 6, MTLIndexType::UInt32, &self.quads, 0);
        }
    }
}

impl SceneEffects for Fx {
    fn compute(&mut self, cb: &CommandBuffer, s: &FrameState, _frame: &Frame, frame_buffer: &Buffer) {
        let dt = s.dt.clamp(0.0, 0.05);
        self.update_uniforms(s, dt);
        let e = cb.computeCommandEncoder().expect("энкодер");
        e.setLabel(Some(&objc2_foundation::NSString::from_str("fx")));
        self.trail.encode(&e, s, &self.height);

        self.dust.expire(self.clock);
        self.grains.expire(self.clock);
        self.bursts.n = 0;
        self.spray.emit(s, &self.height, &mut self.bursts);
        let (prev, cur) = (&self.grids[self.flip ^ 1], &self.grids[self.flip]);
        unsafe {
            e.setBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setBuffer_offset_atIndex(Some(prev), 0, 5);
            e.setBuffer_offset_atIndex(Some(cur), 0, 6);
            e.setTexture_atIndex(Some(&self.height_tex), 0);
            e.setTexture_atIndex(Some(&self.curl), 1);
        }
        bytes(&e, 3, &self.u);
        let group = gpu::size(64, 1, 1);
        if self.bursts.n > 0 {
            e.setComputePipelineState(&self.pipes.emit);
        }
        for i in 0..self.bursts.n {
            let b = &mut self.bursts.list[i];
            // Пыль прореживаем осторожнее: клубов мало, и каждый заметен.
            let q = if b.dust { 0.35 + 0.65 * self.quality } else { self.quality };
            let want = b.count * q + self.carry[i];
            let (pool, buf) = if b.dust { (&mut self.dust, &self.dust_buf) } else { (&mut self.grains, &self.grain_buf) };
            let whole = want.max(0.0) as u32;
            self.carry[i] = want - whole as f32;
            let (first, n) = pool.alloc(whole, self.clock, b.e.life.y);
            if n == 0 {
                continue;
            }
            (b.e.first, b.e.mask) = (first, pool.mask());
            bytes(&e, 2, &b.e);
            unsafe { e.setBuffer_offset_atIndex(Some(buf), 0, 4) };
            e.dispatchThreads_threadsPerThreadgroup(gpu::size(n as usize, 1, 1), group);
        }
        e.endEncoding();

        let b = cb.blitCommandEncoder().expect("энкодер");
        b.fillBuffer_range_value(cur, gpu::range(0, cur.length()), 0);
        b.endEncoding();

        if self.dust.live() + self.grains.live() > 0 {
            let e = cb.computeCommandEncoder().expect("энкодер");
            unsafe {
                e.setBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
                e.setBuffer_offset_atIndex(Some(prev), 0, 5);
                e.setBuffer_offset_atIndex(Some(cur), 0, 6);
                e.setTexture_atIndex(Some(&self.height_tex), 0);
                e.setTexture_atIndex(Some(&self.curl), 1);
            }
            bytes(&e, 3, &self.u);
            for (pool, buf, pso) in [(&self.dust, &self.dust_buf, &self.pipes.dust), (&self.grains, &self.grain_buf, &self.pipes.grain)] {
                if pool.live() == 0 {
                    continue;
                }
                e.setComputePipelineState(pso);
                bytes(&e, 2, &[pool.tail(), pool.mask()]);
                unsafe { e.setBuffer_offset_atIndex(Some(buf), 0, 4) };
                e.dispatchThreads_threadsPerThreadgroup(gpu::size(pool.live() as usize, 1, 1), group);
            }
            e.endEncoding();
        }
        self.flip ^= 1;
    }

    fn draw(&mut self, e: &RenderEncoder, frame_buffer: &Buffer) {
        let p = &self.pipes;
        e.setDepthStencilState(Some(&p.depth));
        e.setCullMode(MTLCullMode::None);
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setFragmentBuffer_offset_atIndex(Some(frame_buffer), 0, slots::FRAME);
            e.setVertexTexture_atIndex(Some(&self.horizon_tex), 0);
            e.setVertexTexture_atIndex(Some(&self.height_tex), 1);
            e.setFragmentTexture_atIndex(Some(&self.puff[0]), 0);
            e.setFragmentTexture_atIndex(Some(&self.puff[1]), 1);
            e.setFragmentTexture_atIndex(Some(&self.noise), 2);
        }
        vbytes(e, 3, &[self.u]);
        let air = |size: f32, amount: f32, sway: f32, salt: u32, count: u32, kind: u32| AirU { size, amount, sway, salt, count, kind, _pad: [0.0; 2] };

        if self.parts & 1 != 0 && !self.near_smoke.is_empty() {
            e.setRenderPipelineState(&p.draw_smoke);
            vbytes(e, 2, &self.near_smoke);
            self.quads(e, (self.near_smoke.len() * SMOKE_PUFFS) as u32);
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
            // Кольцо упорядочено по времени рождения: этого хватает вместо сортировки, старое ближе к камере, если она едет следом.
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
        if self.parts & 32 == 0 {
            return;
        }
        e.setRenderPipelineState(&p.draw_flake);
        if ridge > 0.02 {
            let n = (HOPPERS.1 * ridge.min(1.0) * self.quality) as u32;
            vbytes(e, 2, &[air(HOPPERS.0, ridge.min(1.0), 0.0, 53, n, 1)]);
            self.quads(e, n);
        }
        let fall = self.u.drift.w / 0.62;
        for (i, (size, count, sway)) in FLAKES.into_iter().enumerate() {
            let n = (count * fall * (0.3 + 0.7 * self.quality)) as u32;
            if n > 0 {
                vbytes(e, 2, &[air(size, 1.0, sway, 11 + 13 * i as u32, n, 0)]);
                self.quads(e, n);
            }
        }
    }

    fn trail(&self) -> [&Texture; 2] {
        [&self.trail.maps[0], &self.trail.maps[1]]
    }
}

impl Pipes {
    fn new(gpu: &Gpu, lib: &gpu::Library) -> Self {
        let draw = |vs: &str, fs: &str| {
            let d = MTLRenderPipelineDescriptor::new();
            d.setLabel(Some(&objc2_foundation::NSString::from_str(vs)));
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
                // Предумноженная альфа и для цвета, и для движения: полупрозрачное смешивает вектор с тем, что за ним.
                a.setBlendingEnabled(true);
                a.setSourceRGBBlendFactor(MTLBlendFactor::One);
                a.setSourceAlphaBlendFactor(MTLBlendFactor::One);
                a.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
                a.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
            }
            gpu.render_pipeline(&d)
        };
        let ds = MTLDepthStencilDescriptor::new();
        ds.setDepthCompareFunction(MTLCompareFunction::Greater);
        ds.setDepthWriteEnabled(false);
        Self {
            emit: gpu.compute(lib, "fx_emit"),
            dust: gpu.compute(lib, "fx_dust"),
            grain: gpu.compute(lib, "fx_grain"),
            draw_dust: draw("dust_vs", "dust_fs"),
            draw_grain: draw("grain_vs", "grain_fs"),
            draw_flake: draw("flake_vs", "grain_fs"),
            draw_ribbon: draw("ribbon_vs", "ribbon_fs"),
            draw_smoke: draw("smoke_vs", "dust_fs"),
            draw_fire: draw("fire_vs", "fire_fs"),
            draw_spark: draw("spark_vs", "grain_fs"),
            depth: gpu.device.newDepthStencilStateWithDescriptor(&ds).expect("глубина"),
        }
    }
}

/// Клубы, шум и завихрения считаются один раз на GPU: быстрее, чем хранить их файлами.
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
        gpu.device.newTextureWithDescriptor(&t).expect("объёмная текстура")
    };
    let density = volume(MTLPixelFormat::R8Unorm, 64, 1024);
    let curl = volume(MTLPixelFormat::RGBA16Float, 32, 32);
    let puff: [Texture; 2] = std::array::from_fn(|_| gpu.texture(MTLPixelFormat::RGBA8Unorm, 512, 512, rw, MTLStorageMode::Private, true));
    let noise = gpu.texture(MTLPixelFormat::RGBA8Unorm, 256, 256, rw, MTLStorageMode::Private, true);
    let cb = gpu.queue.commandBuffer().unwrap();
    let e = cb.computeCommandEncoder().unwrap();
    let run = |name: &str, t: &[&ProtocolObject<dyn MTLTexture>], size: MTLSize, group: MTLSize| {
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
