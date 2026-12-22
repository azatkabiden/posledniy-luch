//! Меши, которые рендеру дают снаружи, и их общий буфер на видеокарте.
use core3d::{
    mesh::{FLAG_ALPHA_TEST, MeshData, SkinnedMesh, Vertex},
    scene::PropKind,
};
use gpu::{Buffer, Gpu, Texture, mtl::*, region};
use std::{ffi::c_void, ptr::NonNull};

/// Картинка RGBA8 (атлас хвои: rgb множитель цвета вершины, a покрытие с порогом 0.5).
#[derive(Clone, Default)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    /// Число уровней в `rgba`; 1 = мипы построит видеокарта.
    pub mips: usize,
    /// Все уровни подряд, начиная с полного.
    pub rgba: Vec<u8>,
}
impl Image {
    pub(crate) fn upload(&self, gpu: &Gpu) -> Texture {
        let f = MTLPixelFormat::RGBA8Unorm;
        if self.w == 0 {
            return gpu.texture_from(f, 1, 1, 4, &[255; 4], false);
        }
        if self.mips <= 1 {
            return gpu.texture_from(f, self.w, self.h, 4, &self.rgba, true);
        }
        let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, self.w, self.h, true) };
        unsafe { d.setMipmapLevelCount(self.mips) };
        d.setUsage(MTLTextureUsage::ShaderRead);
        d.setStorageMode(MTLStorageMode::Shared);
        let t = gpu.device.newTextureWithDescriptor(&d).expect("атлас");
        let mut at = 0;
        for l in 0..self.mips {
            let (w, h) = ((self.w >> l).max(1), (self.h >> l).max(1));
            let data = &self.rgba[at..at + w * h * 4];
            at += data.len();
            unsafe { t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region(w, h), l, NonNull::new(data.as_ptr() as *mut c_void).unwrap(), w * 4) };
        }
        t
    }
}

/// Всё, что рендер рисует, но не умеет создавать сам. Провода гирлянд и кабели строятся в шейдере из `World`.
#[derive(Default)]
pub struct RendererAssets {
    pub rider: SkinnedMesh,
    /// Упрощённый райдер для карты теней.
    pub rider_shadow: SkinnedMesh,
    /// [вариант][уровень], высота модели 1 м.
    pub trees: Vec<Vec<MeshData>>,
    pub needles: Image,
    /// [вид][уровень]
    pub props: Vec<(PropKind, Vec<MeshData>)>,
    /// Лампочка гирлянды, начало координат в центре стекла.
    pub bulb: MeshData,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Span {
    pub first: usize,
    pub count: usize,
}

/// Одна модель в общем буфере: непрозрачные треугольники и карточки с альфа-тестом отдельно.
#[derive(Clone, Copy, Default, Debug)]
pub struct MeshRef {
    pub solid: Span,
    pub alpha: Span,
    pub radius: f32,
    /// Центр по высоте.
    pub mid: f32,
}
impl MeshRef {
    pub fn triangles(&self) -> usize {
        (self.solid.count + self.alpha.count) / 3
    }
}

#[derive(Default)]
pub struct BankBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl BankBuilder {
    pub fn add(&mut self, m: &MeshData) -> MeshRef {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&m.vertices);
        let mut spans = [Span::default(); 2];
        for (k, span) in spans.iter_mut().enumerate() {
            span.first = self.indices.len();
            for t in m.indices.chunks_exact(3) {
                let alpha = t.iter().any(|&i| m.vertices[i as usize].wind[3] & FLAG_ALPHA_TEST != 0);
                if alpha == (k == 1) {
                    self.indices.extend(t.iter().map(|i| i + base));
                }
            }
            span.count = self.indices.len() - span.first;
        }
        let (a, b) = if m.vertices.is_empty() { Default::default() } else { m.bounds() };
        let mid = (a.y + b.y) * 0.5;
        let radius = m.vertices.iter().map(|v| (v.pos[0] * v.pos[0] + (v.pos[1] - mid).powi(2) + v.pos[2] * v.pos[2]).sqrt()).fold(0.0, f32::max);
        MeshRef { solid: spans[0], alpha: spans[1], radius, mid }
    }
    pub fn finish(self, gpu: &Gpu) -> (Buffer, Buffer) {
        (gpu.buffer(&self.vertices), gpu.buffer(&self.indices))
    }
}
