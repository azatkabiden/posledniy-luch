//! Temporal upscaling: MetalFX or, where it is missing, our own version in post.metal.
use crate::{pipelines::Pipelines, uniforms::TaaU};
use glam::{Mat4, Vec2, vec2};
use gpu::{mtl::*, *};

#[cfg(metal)]
use crate::metalfx::Scaler;
/// MetalFX exists only on the Mac; everywhere else our own upscaler runs.
#[cfg(not(metal))]
enum Scaler {}
#[cfg(not(metal))]
impl Scaler {
    fn new(_: &Gpu, _: (usize, usize), _: (usize, usize), _: (usize, usize)) -> Option<Self> {
        None
    }
    fn encode(&self, _: &CommandBuffer, _: &Input, _: &Texture, _: &Texture) {
        match *self {}
    }
}

pub struct Upscaler {
    fx: Option<Scaler>,
    exposure: Texture,
    /// Upscaler output; the fallback has two, so that it can read the history.
    pub out: [Texture; 2],
    pub cur: usize,
}

pub struct Input<'a> {
    pub color: &'a Texture,
    pub depth: &'a Texture,
    pub motion: &'a Texture,
    pub size: (usize, usize),
    pub jitter: Vec2,
    pub reset: bool,
    pub exposure: f32,
    pub frame: f32,
    pub blue: &'a Texture,
    /// This frame's clip coordinates -> the previous frame's, for the static world.
    pub back: Mat4,
}

/// Layout = RayU in post.metal.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct RayU {
    pub sun: Vec2,
    pub uv_scale: Vec2,
    pub aspect: f32,
    pub reach: f32,
    pub pad: [f32; 2],
}

impl Upscaler {
    /// `max` is the largest render size, `min` the smallest.
    pub fn new(gpu: &Gpu, max: (usize, usize), min: (usize, usize), out: (usize, usize), allow_fx: bool) -> Self {
        let fx = if allow_fx { Scaler::new(gpu, max, min, out) } else { None };
        let usage = MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite | MTLTextureUsage::RenderTarget;
        let format = if fx.is_some() { MTLPixelFormat::RGBA16Float } else { MTLPixelFormat::RGB10A2Unorm };
        let tex = |w, h| gpu.texture(format, w, h, usage, MTLStorageMode::Private, false);
        let a = tex(out.0, out.1);
        let b = if fx.is_some() { a.clone() } else { tex(out.0, out.1) };
        let exposure = gpu.texture(MTLPixelFormat::R16Float, 1, 1, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
        Self { fx, exposure, out: [a, b], cur: 0 }
    }
    pub fn is_metalfx(&self) -> bool {
        self.fx.is_some()
    }

    /// Returns a full-size texture.
    pub fn encode(&mut self, cb: &CommandBuffer, p: &Pipelines, i: &Input) -> &Texture {
        if let Some(fx) = &self.fx {
            write_r16(&self.exposure, i.exposure);
            fx.encode(cb, i, &self.out[0], &self.exposure);
            return &self.out[0];
        }
        let (h, c) = (self.cur, 1 - self.cur);
        self.cur = c;
        let (w, ht) = (self.out[0].width(), self.out[0].height());
        let u = TaaU {
            in_size: vec2(i.size.0 as f32, i.size.1 as f32),
            out_size: vec2(w as f32, ht as f32),
            jitter: i.jitter,
            uv_scale: Vec2::ONE,
            reset: i.reset as u32 as f32,
            frame: i.frame,
            pad: [0.0; 2],
            back: i.back,
        };
        let e = cb.computeCommandEncoder().unwrap();
        e.setComputePipelineState(&p.taa);
        unsafe {
            set_compute_bytes(&e, &u, 0);
            e.setTexture_atIndex(Some(i.color), 0);
            e.setTexture_atIndex(Some(i.motion), 1);
            e.setTexture_atIndex(Some(&self.out[h]), 2);
            e.setTexture_atIndex(Some(i.depth), 3);
            e.setTexture_atIndex(Some(&self.out[c]), 4);
            e.setTexture_atIndex(Some(i.blue), 5);
        }
        e.dispatchThreads_threadsPerThreadgroup(size(w, ht, 1), size(8, 8, 1));
        e.endEncoding();
        &self.out[c]
    }
}

fn write_r16(t: &Texture, v: f32) {
    upload(t, 1, 1, 2, &core3d::mesh::f16(v).to_le_bytes());
}

pub fn set_compute_bytes<T: bytemuck::NoUninit>(e: &ComputeEncoder, v: &T, i: usize) {
    let b = bytemuck::bytes_of(v);
    unsafe { e.setBytes_length_atIndex(std::ptr::NonNull::new(b.as_ptr() as *mut std::ffi::c_void).unwrap(), b.len(), i) };
}
