//! Меши, которые рендеру дают снаружи, и их общий буфер на видеокарте.
use core3d::{
    level::{Rail, StageProp},
    mesh::{FLAG_ALPHA_TEST, FLAG_GLASS, MeshData, SkinnedMesh, Vertex},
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

impl RendererAssets {
    /// Добавить модели истории: `RendererAssets { .. }.with(StoryAssets { .. })`.
    pub fn with(self, story: StoryAssets) -> Assets {
        Assets { base: self, story }
    }
}

/// Модели уровней истории. Чего нет, то просто не рисуется.
#[derive(Default)]
pub struct StoryAssets {
    pub skier: SkinnedMesh,
    pub skier_shadow: SkinnedMesh,
    /// Скелет `BEAR_BIND`; карточки ворсинок с `FLAG_ALPHA_TEST` берут форму из атласа хвои.
    pub bear: SkinnedMesh,
    pub bear_shadow: SkinnedMesh,
    /// [вид][уровень], начало координат на снегу.
    pub stage: Vec<(StageProp, Vec<MeshData>)>,
    /// Огонёк для сбора, начало координат в центре. Ореол рисует сам рендер.
    pub light_orb: MeshData,
    /// Меш перил в мировых координатах: рендер вызывает это сам при загрузке уровня. `RailKind::Edge` должен вернуть пустой.
    pub rail: Option<fn(&Rail) -> MeshData>,
}

/// Полный набор. Свободному спуску хватает `RendererAssets`.
#[derive(Default)]
pub struct Assets {
    pub base: RendererAssets,
    pub story: StoryAssets,
}
impl From<RendererAssets> for Assets {
    fn from(base: RendererAssets) -> Self {
        base.with(StoryAssets::default())
    }
}

/// Меш со скелетом на видеокарте.
pub struct Skinned {
    pub vertices: Buffer,
    pub skin: Buffer,
    pub indices: Buffer,
    pub solid: Span,
    pub alpha: Span,
}
impl Skinned {
    pub fn new(gpu: &Gpu, m: &SkinnedMesh) -> Self {
        let mut b = BankBuilder::default();
        let r = b.add(&m.mesh);
        Self { vertices: gpu.buffer(&b.vertices), skin: gpu.buffer(&m.skin), indices: gpu.buffer(&b.indices), solid: r.solid, alpha: r.alpha }
    }
    pub fn is_empty(&self) -> bool {
        self.solid.count + self.alpha.count == 0
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Span {
    pub first: usize,
    pub count: usize,
}

/// Одна модель в общем буфере: непрозрачные треугольники, карточки с альфа-тестом и стекло отдельно.
#[derive(Clone, Copy, Default, Debug)]
pub struct MeshRef {
    pub solid: Span,
    pub alpha: Span,
    /// Прозрачное стекло: рисуется последним, в тени и импостеры не попадает.
    pub glass: Span,
    pub radius: f32,
    /// Центр по высоте.
    pub mid: f32,
}
impl MeshRef {
    pub fn triangles(&self) -> usize {
        (self.solid.count + self.alpha.count + self.glass.count) / 3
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
        let mut spans = [Span::default(); 3];
        for (k, span) in spans.iter_mut().enumerate() {
            span.first = self.indices.len();
            for t in m.indices.chunks_exact(3) {
                let flags = t.iter().fold(0, |a, &i| a | m.vertices[i as usize].wind[3]);
                let class = if flags & FLAG_GLASS != 0 { 2 } else { (flags & FLAG_ALPHA_TEST != 0) as usize };
                if class == k {
                    self.indices.extend(t.iter().map(|i| i + base));
                }
            }
            span.count = self.indices.len() - span.first;
        }
        let (a, b) = if m.vertices.is_empty() { Default::default() } else { m.bounds() };
        let mid = (a.y + b.y) * 0.5;
        let radius = m.vertices.iter().map(|v| (v.pos[0] * v.pos[0] + (v.pos[1] - mid).powi(2) + v.pos[2] * v.pos[2]).sqrt()).fold(0.0, f32::max);
        MeshRef { solid: spans[0], alpha: spans[1], glass: spans[2], radius, mid }
    }
    pub fn finish(self, gpu: &Gpu) -> (Buffer, Buffer) {
        (gpu.buffer(&self.vertices), gpu.buffer(&self.indices))
    }
}
