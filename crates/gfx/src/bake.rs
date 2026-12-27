//! One-off GPU work at startup: noise tiles, impostors, shadows of individual trees.
use crate::{
    assets::MeshRef,
    pipelines::{self, BAKE, Libraries, Pass},
    terrain::grid_u,
};
use core3d::{grid::Grid, scene::TreeInstance};
use glam::{Vec4, vec2, vec4};
use gpu::{mtl::*, *};
use rayon::prelude::*;

const RW: MTLTextureUsage = MTLTextureUsage(MTLTextureUsage::ShaderRead.0 | MTLTextureUsage::ShaderWrite.0);

pub struct Tiles {
    pub detail: Texture,
    pub mount: Texture,
    pub noise: Texture,
    /// Cracks, bubbles and cloudiness inside the ice.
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
    // Slopes are stored in RGB10A2: anisotropic sampling costs half as much with it as with RGBA16F.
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
/// Blue noise by the void-and-cluster method: neighbouring pixels get thresholds as different as possible.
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
    // The densest point among the taken ones and the emptiest among the free ones.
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
    /// (half-width, bottom, top, -) at height 1.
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
        // Hardware compression to half the size: tree snapshots are seen from afar and small. The M1 lacks it
        // and keeps the full size.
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
/// Tree shadow map for the snow beyond the cascades: tan of the crowns' elevation towards the sun. The sun's
/// azimuth is constant in the game, so one map holds for the whole sunset.
pub fn tree_horizon(gpu: &Gpu, pso: &RenderPso, g: &Grid<f32>, trees: &[TreeInstance], near_h: &Texture) -> (Texture, Vec4, Vec4) {
    if gpu::is_aside() {
        let map: Vec<u16> = tree_shadows(g, trees).into_par_iter().map(core3d::mesh::f16).collect();
        let (gu, su) = grid_u(g);
        return (gpu.texture_from(MTLPixelFormat::R16Float, g.w, g.h, 2, bytemuck::cast_slice(&map), false), gu, su);
    }
    let (tw, th) = (g.w, g.h);
    let t = gpu.texture(MTLPixelFormat::R16Float, tw, th, MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget, MTLStorageMode::Private, false);
    let trees: Vec<Vec4> = trees.iter().map(|t| t.pos.extend(t.height)).collect();
    let (gu, su) = grid_u(g);
    let az = core3d::atmosphere::sun_azimuth();
    let u = [vec4(gu.x, gu.y, gu.z, su.z), vec4(az.x, az.z, tw as f32 / th as f32, 0.0)];
    let rp = MTLRenderPassDescriptor::new();
    let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
    a.setTexture(Some(&t));
    a.setLoadAction(MTLLoadAction::Clear);
    a.setClearColor(MTLClearColor { red: -1.0, green: 0.0, blue: 0.0, alpha: 0.0 });
    a.setStoreAction(MTLStoreAction::Store);
    let cb = gpu.queue.commandBuffer().unwrap();
    let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
    if !trees.is_empty() {
        let tb = gpu.buffer(&trees);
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
    cb.commit();
    (t, gu, su)
}

/// The same on the CPU, for a section built on the move. Formulas from `treeshadow_vs` and `treeshadow_fs`.
fn tree_shadows(g: &Grid<f32>, trees: &[TreeInstance]) -> Vec<f32> {
    /// Rows per job.
    const BAND: usize = 32;
    let az = core3d::atmosphere::sun_azimuth();
    let (az, side) = (vec2(az.x, az.z), vec2(-az.z, az.x));
    let mut out = vec![-1.0f32; g.w * g.h];
    out.par_chunks_mut(g.w * BAND).enumerate().for_each(|(band, map)| {
        let (top, rows) = (band * BAND, map.len() / g.w);
        for t in trees {
            let (high, wide) = (t.height, t.height * 0.20);
            let long = (high / 0.05).min(170.0);
            // A shadow is a rectangle from the crown away from the sun. Place of a node: `x` across it, `y`
            // along it.
            let base = (vec2(t.pos.x, t.pos.z) - g.origin) / g.cell;
            let (reach, far) = ((side.y.abs() * wide) / g.cell, -az.y * long / g.cell);
            let (a, b) = (base.y + far.min(0.0) - reach - wide / g.cell, base.y + far.max(0.0) + reach + wide / g.cell);
            for j in (a.ceil().max(top as f32) as usize)..(b.floor().min((top + rows) as f32 - 1.0) + 1.0).max(0.0) as usize {
                let y = (j as f32 - base.y) * g.cell;
                // On a row: |x * side.x + y * side.y| <= wide and -wide <= -(x * az.x + y * az.y) <= long.
                let cut = |k: f32, lo: f32, hi: f32| if k > 0.0 { (lo / k, hi / k) } else { (hi / k, lo / k) };
                let (p, q) = (cut(side.x, -wide - y * side.y, wide - y * side.y), cut(-az.x, -wide + y * az.y, long + y * az.y));
                let (from, to) = (base.x + p.0.max(q.0) / g.cell, base.x + p.1.min(q.1) / g.cell);
                let row = &mut map[(j - top) * g.w..][..g.w];
                for i in from.ceil().max(0.0) as usize..(to.floor() + 1.0).clamp(0.0, g.w as f32) as usize {
                    let d = vec2((i as f32 - base.x) * g.cell, y);
                    let crown = t.pos.y + high * (1.0 - d.dot(side).abs() / wide) * 0.97;
                    let v = (crown - g.data[j * g.w + i]) / (-d.dot(az)).max(wide * 0.35);
                    row[i] = row[i].max(v);
                }
            }
        }
    });
    out
}

#[cfg(all(test, metal))]
mod tests {
    use super::*;
    use glam::{Vec3, vec3};

    /// A section built on the move must not differ from one built by the GPU: at the gate they are seen one
    /// after the other.
    #[test]
    fn shadows_baked_on_the_processor_are_the_same() {
        let gpu = Gpu::new();
        let g = Grid { origin: vec2(-150.0, 40.0), cell: 1.0, w: 300, h: 500, data: (0..300 * 500).map(|k| (k / 300) as f32 * -0.3 + ((k % 300) as f32 * 0.07).sin() * 3.0).collect() };
        let mut trees = vec![];
        for n in 0..400u32 {
            let h = |k: u32| core3d::noise::hash2i(n as i32, 7, k);
            let p = vec2(-150.0 + 300.0 * h(1), 40.0 + 500.0 * h(2));
            trees.push(TreeInstance { pos: vec3(p.x, g.bilinear(p), p.y), yaw: 0.0, height: 3.0 + 12.0 * h(3), variant: 0, snow: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 });
        }
        let libs = pipelines::libraries(&gpu);
        let near_h = gpu.texture_from(MTLPixelFormat::R32Float, 300, 500, 4, bytemuck::cast_slice(&g.data), false);
        let (t, ..) = tree_horizon(&gpu, &horizon_pso(&gpu, &libs), &g, &trees, &near_h);
        let own = tree_shadows(&g, &trees);
        let copy = gpu.texture(MTLPixelFormat::R16Float, 300, 500, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
        let cb = gpu.queue.commandBuffer().unwrap();
        let e = cb.blitCommandEncoder().unwrap();
        unsafe { e.copyFromTexture_toTexture(&t, &copy) };
        e.endEncoding();
        gpu::finish(&cb);
        let mut seen = vec![0u16; 300 * 500];
        let all = MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: size(300, 500, 1) };
        unsafe { copy.getBytes_bytesPerRow_fromRegion_mipmapLevel(std::ptr::NonNull::new(seen.as_mut_ptr().cast()).unwrap(), 600, all, 0) };
        let number = |h: u16| (1.0 + (h & 1023) as f32 / 1024.0) * 2f32.powi((h >> 10 & 31) as i32 - 15) * if h >> 15 == 1 { -1.0 } else { 1.0 };
        // The shadow is blurred by 0.018; a hundredth does not show.
        let off = own.iter().zip(&seen).filter(|(a, b)| (*a - number(**b)).abs() > 0.01 * a.abs().max(1.0)).count();
        // The shadow's edge passes between nodes: there the GPU and the CPU may decide differently.
        assert!(off < own.len() / 1000, "{off} of {} differ", own.len());
        let shade = own.iter().filter(|v| **v > 0.0).count();
        assert!(shade > own.len() / 20, "only {shade} in shadow");
    }
}
