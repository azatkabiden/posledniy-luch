//! The portable engine: Windows, Linux and Intel Macs. wgpu (Vulkan, DirectX 12, Metal) runs the same calls
//! as Metal, and the shaders come from the same .metal files (tools/shaders.py).
//!
//! Differences from Metal that are hidden here:
//! - colour and depth cannot be read from a tile: the pass is split, and the attachment in question is read
//!   as a texture;
//! - bindings are gathered into groups and cached, small frame data lives in shared chunks of buffers;
//! - depth state and primitive type are part of the pipeline, so variants are created on first demand.
#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc, clippy::too_many_arguments)]
mod bind;
mod blit;
mod core;
mod desc;
mod encoder;
mod format;
mod pipeline;
mod screen;
mod shaders;
mod variants;

/// Metal names: `use gpu::mtl::*` works on all systems.
pub mod mtl {
    pub use super::{desc::*, format::*};
    /// In Metal these are traits of objects whose methods are ordinary here; only the `use` lines need the
    /// names.
    pub use super::{DeviceObj as MTLDevice, TextureObj as MTLTexture};
}
pub use self::core::*;
pub use encoder::*;
pub use pipeline::*;
pub use screen::*;
use format::*;

use std::{ops::Deref, ops::Range, sync::Arc};

/// An owning reference to a GPU object.
pub struct Retained<T: ?Sized>(Arc<T>);
impl<T> Retained<T> {
    pub(crate) fn new(v: T) -> Self {
        Self(Arc::new(v))
    }
}
impl<T: ?Sized> Clone for Retained<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: ?Sized> Deref for Retained<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

pub struct NSString;
impl NSString {
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> String {
        s.into()
    }
}

pub fn region(w: usize, h: usize) -> MTLRegion {
    MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } }
}
pub fn size(w: usize, h: usize, d: usize) -> MTLSize {
    MTLSize { width: w, height: h, depth: d }
}
pub fn range(a: usize, n: usize) -> Range<usize> {
    a..a + n
}
pub fn upload(t: &Texture, w: usize, h: usize, texel: usize, data: &[u8]) {
    t.put(region(w, h), 0, texel, data);
}
/// Write data into a buffer at an offset (in bytes).
pub fn write<T: bytemuck::NoUninit>(b: &Buffer, offset: usize, data: &[T]) {
    b.put(offset, bytemuck::cast_slice(data));
}
pub fn pool<R>(f: impl FnOnce() -> R) -> R {
    f()
}
/// Copy `rows` rows of level `level`, starting at `y`, into an identical texture.
pub fn copy_rows(e: &BlitEncoder, from: &Texture, to: &Texture, level: usize, y: usize, rows: usize) {
    e.rows(from, to, level, y, rows);
}
/// Here the driver allocates nothing extra, and a background thread draws as usual.
pub fn set_aside() {}
pub fn is_aside() -> bool {
    false
}
pub fn errands(_: &CommandBuffer) {}
impl Gpu {
    pub fn run(&self, work: impl FnOnce(&CommandBuffer) + 'static) {
        let cb = self.queue.commandBuffer().unwrap();
        work(&cb);
        cb.commit();
    }
    pub fn mips(&self, t: &Texture) {
        let cb = self.queue.commandBuffer().unwrap();
        let e = cb.blitCommandEncoder().unwrap();
        e.generateMipmapsForTexture(t);
        e.endEncoding();
        cb.commit();
    }
}
/// Called when the GPU finishes the frame. Argument: how many milliseconds it took. Set it before `commit`.
pub fn on_done(cb: &CommandBuffer, f: impl Fn(f32) + Send + 'static) {
    cb.on_done(Box::new(f));
}
/// Submit the frame and wait for it.
pub fn finish(cb: &CommandBuffer) {
    cb.commit();
    cb.waitUntilCompleted();
}
