//! Переносимый движок: Windows, Linux и Mac с Intel. Те же вызовы, что у Metal, исполняет wgpu
//! (Vulkan, DirectX 12, Metal), а шейдеры получены из тех же .metal (tools/shaders.py).
//!
//! Отличия от Metal, которые здесь спрятаны:
//! - цвет и глубину из тайла читать нельзя: проход разбивается, а нужное вложение читается как текстура;
//! - привязки собираются в группы и кешируются, мелкие данные кадра лежат в общих кусках буферов;
//! - состояние глубины и вид примитива входят в конвейер, поэтому варианты создаются по первому требованию.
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

/// Имена Metal: `use gpu::mtl::*` работает на всех системах.
pub mod mtl {
    pub use super::{desc::*, format::*};
    /// В Metal это трейты объектов, методы которых здесь обычные; имена нужны только строкам `use`.
    pub use super::{DeviceObj as MTLDevice, TextureObj as MTLTexture};
}
pub use self::core::*;
pub use encoder::*;
pub use pipeline::*;
pub use screen::*;
use format::*;

use std::{ops::Deref, ops::Range, sync::Arc};

/// Владеющая ссылка на объект видеокарты.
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
/// Записать данные в буфер по смещению (в байтах).
pub fn write<T: bytemuck::NoUninit>(b: &Buffer, offset: usize, data: &[T]) {
    b.put(offset, bytemuck::cast_slice(data));
}
pub fn pool<R>(f: impl FnOnce() -> R) -> R {
    f()
}
/// Скопировать `rows` строк уровня `level` начиная с `y` в такую же текстуру.
pub fn copy_rows(e: &BlitEncoder, from: &Texture, to: &Texture, level: usize, y: usize, rows: usize) {
    e.rows(from, to, level, y, rows);
}
/// Здесь драйвер лишнего не заводит, и фоновый поток рисует как обычно.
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
/// Позвать, когда видеокарта закончит кадр. Аргумент: сколько миллисекунд он занял. Звать до `commit`.
pub fn on_done(cb: &CommandBuffer, f: impl Fn(f32) + Send + 'static) {
    cb.on_done(Box::new(f));
}
/// Отправить кадр и дождаться его.
pub fn finish(cb: &CommandBuffer) {
    cb.commit();
    cb.waitUntilCompleted();
}
