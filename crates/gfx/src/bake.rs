//! Одноразовая работа видеокарты при старте: тайлы шума, импостеры, тени отдельных деревьев.
use crate::{
    assets::MeshRef,
    pipelines::{self, BAKE, Libraries, Pass},
    terrain::grid_u,
};
use core3d::scene::World;
use glam::{Vec4, vec4};
use gpu::{mtl::*, *};

const RW: MTLTextureUsage = MTLTextureUsage(MTLTextureUsage::ShaderRead.0 | MTLTextureUsage::ShaderWrite.0);

pub struct Tiles {
    pub detail: Texture,
    pub mount: Texture,
    pub noise: Texture,
    /// Трещины, пузыри и муть внутри льда.
    pub ice: Texture,
    pub blue: Texture,
}

fn kernel(e: &ComputeEncoder, p: &ComputePso, tex: &[&Texture], n: usize) {
    e.setComputePipelineState(p);
    for (i, t) in tex.iter().enumerate() {
        unsafe { e.setTexture_atIndex(Some(t), i) };
    }
    e.dispatchThreads_threadsPerThreadgroup(size(n, n, 1), size(8, 8, 1));
}

pub fn tiles(gpu: &Gpu, libs: &Libraries) -> Tiles {
    let cb = gpu.queue.commandBuffer().unwrap();
    // Наклоны лежат в RGB10A2: у этого формата анизотропная выборка вдвое дешевле, чем у RGBA16F.
    let tile = |name: &str, n: usize, k: f32, range: f32| {
        let raw = gpu.texture(MTLPixelFormat::RG32Float, n, n, RW, MTLStorageMode::Private, false);
        let out = gpu.texture(MTLPixelFormat::RGB10A2Unorm, n, n, RW, MTLStorageMode::Private, true);
        let e = cb.computeCommandEncoder().unwrap();
        kernel(&e, &gpu.compute(&libs.0[BAKE], name), &[&raw], n);
        crate::upscale::set_compute_bytes(&e, &glam::vec2(k, 0.5 / range), 0);
        kernel(&e, &gpu.compute(&libs.0[BAKE], "tile_grad"), &[&raw, &out], n);
        e.endEncoding();
        out
    };
    let detail = tile("tile_detail", 1024, 1.0 / 12.5, 2.0);
    let mount = tile("tile_mount", 1024, 1.0, 32.0);
    let noise = gpu.texture(MTLPixelFormat::RGB10A2Unorm, 512, 512, RW, MTLStorageMode::Private, true);
    let e = cb.computeCommandEncoder().unwrap();
    kernel(&e, &gpu.compute(&libs.0[BAKE], "tile_noise"), &[&noise], 512);
    let ice = gpu.texture(MTLPixelFormat::RGBA8Unorm, 1024, 1024, RW, MTLStorageMode::Private, true);
    kernel(&e, &gpu.compute(&libs.0[BAKE], "tile_ice"), &[&ice], 1024);
    e.endEncoding();
    let b = cb.blitCommandEncoder().unwrap();
    for t in [&detail, &mount, &noise, &ice] {
        b.generateMipmapsForTexture(t);
    }
    b.endEncoding();
    cb.commit();
    Tiles { detail, mount, noise, ice, blue: gpu.texture_from(MTLPixelFormat::R16Unorm, BLUE, BLUE, 2, bytemuck::cast_slice(&blue_noise()), false) }
}

const BLUE: usize = 64;
/// Синий шум методом void-and-cluster: соседние пиксели получают максимально разные пороги.
fn blue_noise() -> Vec<u16> {
    const N: usize = BLUE * BLUE;
    let mut lut = vec![0.0f32; N];
    for (i, v) in lut.iter_mut().enumerate() {
        let d = |a: usize| (a.min(BLUE - a) as f32).powi(2);
        *v = (-(d(i % BLUE) + d(i / BLUE)) / (2.0 * 1.6 * 1.6)).exp();
    }
    let add = |e: &mut [f32], p: usize, s: f32| {
        let (px, py) = (p % BLUE, p / BLUE);
        for (i, v) in e.iter_mut().enumerate() {
            *v += s * lut[(i / BLUE + BLUE - py) % BLUE * BLUE + (i % BLUE + BLUE - px) % BLUE];
        }
    };
    // Самая плотная точка среди занятых и самая пустая среди свободных.
    let peak = |e: &[f32], on: &[bool]| (0..N).filter(|&i| on[i]).max_by(|&a, &b| e[a].total_cmp(&e[b])).unwrap();
    let hole = |e: &[f32], on: &[bool]| (0..N).filter(|&i| !on[i]).min_by(|&a, &b| e[a].total_cmp(&e[b])).unwrap();
    let mut rng = core3d::noise::Rng(7);
    let (mut on, mut e) = (vec![false; N], vec![0.0f32; N]);
    let start = N / 10;
    let mut n = 0;
    while n < start {
        let p = rng.next_u32() as usize % N;
        if !on[p] {
            on[p] = true;
            add(&mut e, p, 1.0);
            n += 1;
        }
    }
    loop {
        let a = peak(&e, &on);
        on[a] = false;
        add(&mut e, a, -1.0);
        let b = hole(&e, &on);
        on[b] = true;
        add(&mut e, b, 1.0);
        if a == b {
            break;
        }
    }
    let mut rank = vec![0u16; N];
    let k = |r: usize| (r * 65535 / (N - 1)) as u16;
    let (mut on2, mut e2) = (on.clone(), e.clone());
    for r in (0..start).rev() {
        let p = peak(&e2, &on2);
        on2[p] = false;
        add(&mut e2, p, -1.0);
        rank[p] = k(r);
    }
    for r in start..N {
        let p = hole(&e, &on);
        on[p] = true;
        add(&mut e, p, 1.0);
        rank[p] = k(r);
    }
    rank
}

pub struct Impostors {
    pub color: Texture,
    pub normal: Texture,
    /// (половина ширины, низ, верх, -) при высоте 1.
    pub boxes: Vec<Vec4>,
}

pub const VIEWS: usize = 16;
const CELL: (usize, usize) = (128, 256);

pub fn impostors(gpu: &Gpu, libs: &Libraries, vb: &Buffer, ib: &Buffer, atlas: &Texture, noise: &Texture, trees: &[(MeshRef, Vec4)]) -> Impostors {
    let (w, h) = (CELL.0 * VIEWS, CELL.1);
    let layers = trees.len().max(1);
    let array = |usage| {
        let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::RGBA8Unorm, w, h, true) };
        d.setTextureType(MTLTextureType::Type2DArray);
        unsafe {
            d.setArrayLength(layers);
            d.setMipmapLevelCount(6);
        }
        d.setUsage(usage);
        d.setStorageMode(MTLStorageMode::Private);
        // Аппаратное сжатие вдвое: снимки деревьев видны издалека и мелко. На M1 его нет, там останется полный размер.
        if gpu.device.supportsFamily(MTLGPUFamily::Apple8) {
            d.setCompressionType(MTLTextureCompressionType::Lossy);
        }
        gpu.device.newTextureWithDescriptor(&d).unwrap()
    };
    let usage = MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget;
    let (color, normal) = (array(usage), array(usage));
    let ms = |f| {
        let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, w, h, false) };
        d.setTextureType(MTLTextureType::Type2DMultisample);
        unsafe { d.setSampleCount(4) };
        d.setUsage(MTLTextureUsage::RenderTarget);
        d.setStorageMode(MTLStorageMode::Memoryless);
        gpu.device.newTextureWithDescriptor(&d).unwrap()
    };
    let (mc, mn, md) = (ms(MTLPixelFormat::RGBA8Unorm), ms(MTLPixelFormat::RGBA8Unorm), ms(MTLPixelFormat::Depth32Float));
    let pso = [false, true].map(|a| pipelines::render(gpu, libs, 1, "bake_vs", Some("bake_fs"), &[a, false, false, false, false], Pass::Impostor));
    let ds = {
        let d = MTLDepthStencilDescriptor::new();
        d.setDepthCompareFunction(MTLCompareFunction::Greater);
        d.setDepthWriteEnabled(true);
        gpu.device.newDepthStencilStateWithDescriptor(&d).unwrap()
    };
    let cb = gpu.queue.commandBuffer().unwrap();
    for (layer, (m, bx)) in trees.iter().enumerate() {
        let rp = MTLRenderPassDescriptor::new();
        for (i, (ms, out)) in [(&mc, &color), (&mn, &normal)].into_iter().enumerate() {
            let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(i) };
            a.setTexture(Some(ms));
            a.setResolveTexture(Some(out));
            a.setResolveSlice(layer);
            a.setLoadAction(MTLLoadAction::Clear);
            a.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
            a.setStoreAction(MTLStoreAction::MultisampleResolve);
        }
        let da = rp.depthAttachment();
        da.setTexture(Some(&md));
        da.setClearDepth(0.0);
        da.setLoadAction(MTLLoadAction::Clear);
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        e.setDepthStencilState(Some(&ds));
        e.setFrontFacingWinding(MTLWinding::CounterClockwise);
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(vb), 0, 0);
            e.setFragmentTexture_atIndex(Some(atlas), 16);
            e.setFragmentTexture_atIndex(Some(noise), 4);
        }
        for v in 0..VIEWS {
            e.setViewport(MTLViewport { originX: (v * CELL.0) as f64, originY: 0.0, width: CELL.0 as f64, height: CELL.1 as f64, znear: 0.0, zfar: 1.0 });
            e.setScissorRect(MTLScissorRect { x: v * CELL.0, y: 0, width: CELL.0, height: CELL.1 });
            let a = v as f32 / VIEWS as f32 * std::f32::consts::TAU;
            crate::set_vertex_bytes(&e, &[vec4(a.cos(), a.sin(), 0.0, 0.0), *bx], 2);
            for (span, p) in [(m.solid, &pso[0]), (m.alpha, &pso[1])] {
                if span.count > 0 {
                    e.setRenderPipelineState(p);
                    unsafe { e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, span.count, MTLIndexType::UInt32, ib, span.first * 4) };
                }
            }
        }
        e.endEncoding();
    }
    let b = cb.blitCommandEncoder().unwrap();
    b.generateMipmapsForTexture(&color);
    b.generateMipmapsForTexture(&normal);
    b.endEncoding();
    cb.commit();
    Impostors { color, normal, boxes: trees.iter().map(|t| t.1).collect() }
}

pub fn horizon_pso(gpu: &Gpu, libs: &Libraries) -> RenderPso {
    pipelines::render(gpu, libs, BAKE, "treeshadow_vs", Some("treeshadow_fs"), &[], Pass::Horizon)
}
/// Карта теней деревьев для снега за каскадами: tan угла места крон в сторону солнца.
/// Азимут солнца в игре постоянен, поэтому карта верна для всего заката сразу.
pub fn tree_horizon(gpu: &Gpu, pso: &RenderPso, w: &World, near_h: &Texture) -> (Texture, Vec4, Vec4) {
    let g = &w.near;
    let (tw, th) = (g.w, g.h);
    let t = gpu.texture(MTLPixelFormat::R16Float, tw, th, MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget, MTLStorageMode::Private, false);
    let trees: Vec<Vec4> = w.trees.iter().map(|t| t.pos.extend(t.height)).collect();
    let (gu, su) = grid_u(g);
    let az = core3d::atmosphere::sun_azimuth();
    let u = [vec4(gu.x, gu.y, gu.z, su.z), vec4(az.x, az.z, tw as f32 / th as f32, 0.0)];
    // По частям: весь лес одним проходом заставляет драйвер держать под длинные тени десятки мегабайт ещё несколько
    // секунд. Берётся наибольшее, поэтому от разбиения картинка не меняется.
    let parts = trees.chunks(2048).map(Some).chain(trees.is_empty().then_some(None));
    for (k, trees) in parts.enumerate() {
        let rp = MTLRenderPassDescriptor::new();
        let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
        a.setTexture(Some(&t));
        a.setLoadAction(if k == 0 { MTLLoadAction::Clear } else { MTLLoadAction::Load });
        a.setClearColor(MTLClearColor { red: -1.0, green: 0.0, blue: 0.0, alpha: 0.0 });
        a.setStoreAction(MTLStoreAction::Store);
        let cb = gpu.queue.commandBuffer().unwrap();
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        if let Some(trees) = trees {
            let tb = gpu.buffer(trees);
            e.setRenderPipelineState(pso);
            crate::set_vertex_bytes(&e, &u, 1);
            crate::set_vertex_bytes(&e, &0.20f32, 2);
            crate::set_fragment_bytes(&e, &u, 1);
            crate::set_fragment_bytes(&e, &gu, 2);
            unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&tb), 0, 0);
                e.setFragmentTexture_atIndex(Some(near_h), 0);
                e.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::TriangleStrip, 0, 4, trees.len());
            }
        }
        e.endEncoding();
        gpu::send(&cb);
    }
    (t, gu, su)
}
