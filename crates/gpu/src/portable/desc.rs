//! Описания, которые в Metal заполняют по одному полю. Здесь это обычные структуры с ячейками.
use super::{Function, Retained, Texture, TextureObj, format::*};
use std::cell::{Cell, RefCell};

macro_rules! desc {
    ($($(#[$m:meta])* $n:ident { $($set:ident $f:ident: $t:ty = $d:expr),* $(,)? })*) => { $(
        $(#[$m])*
        pub struct $n { $(pub(super) $f: Cell<$t>),* }
        impl $n {
            #[allow(clippy::new_ret_no_self)]
            pub fn new() -> Retained<Self> { Retained::new(Self::plain()) }
            fn plain() -> Self { Self { $($f: Cell::new($d)),* } }
            $(pub fn $set(&self, v: $t) { self.$f.set(v) })*
        }
    )* };
}
desc! {
    MTLTextureDescriptor {
        setTextureType kind: MTLTextureType = MTLTextureType::Type2D,
        setPixelFormat format: MTLPixelFormat = MTLPixelFormat::RGBA8Unorm,
        setWidth width: usize = 1,
        setHeight height: usize = 1,
        setDepth depth: usize = 1,
        setArrayLength layers: usize = 1,
        setMipmapLevelCount mips: usize = 1,
        setSampleCount samples: usize = 1,
        setUsage usage: MTLTextureUsage = MTLTextureUsage::ShaderRead,
        setStorageMode mode: MTLStorageMode = MTLStorageMode::Private,
        setCompressionType compression: MTLTextureCompressionType = MTLTextureCompressionType::Lossless,
    }
    MTLDepthStencilDescriptor {
        setDepthCompareFunction compare: MTLCompareFunction = MTLCompareFunction::Always,
        setDepthWriteEnabled write: bool = false,
    }
    MTLRenderPipelineColorAttachmentDescriptor {
        setPixelFormat format: MTLPixelFormat = MTLPixelFormat::Invalid,
        setWriteMask mask: MTLColorWriteMask = MTLColorWriteMask::All,
        setBlendingEnabled blend: bool = false,
        setRgbBlendOperation op: MTLBlendOperation = MTLBlendOperation::Add,
        setSourceRGBBlendFactor src: MTLBlendFactor = MTLBlendFactor::One,
        setDestinationRGBBlendFactor dst: MTLBlendFactor = MTLBlendFactor::Zero,
        setSourceAlphaBlendFactor src_a: MTLBlendFactor = MTLBlendFactor::One,
        setDestinationAlphaBlendFactor dst_a: MTLBlendFactor = MTLBlendFactor::Zero,
    }
}
impl MTLTextureDescriptor {
    /// # Safety
    /// Опасного здесь ничего нет: пометка повторяет Metal.
    pub unsafe fn texture2DDescriptorWithPixelFormat_width_height_mipmapped(f: MTLPixelFormat, w: usize, h: usize, mips: bool) -> Retained<Self> {
        let d = Self::new();
        d.format.set(f);
        d.width.set(w);
        d.height.set(h);
        d.mips.set(if mips { w.max(h).ilog2() as usize + 1 } else { 1 });
        d
    }
}

/// Нумерованные вложения.
pub struct Slots<T>(pub(super) Vec<Retained<T>>);
impl<T> Slots<T> {
    /// # Safety
    /// Опасного здесь ничего нет: пометка повторяет Metal.
    pub unsafe fn objectAtIndexedSubscript(&self, i: usize) -> Retained<T> {
        self.0[i].clone()
    }
}

pub struct MTLRenderPipelineDescriptor {
    pub(super) label: RefCell<String>,
    pub(super) vs: RefCell<Option<Function>>,
    pub(super) fs: RefCell<Option<Function>>,
    pub(super) colors: Slots<MTLRenderPipelineColorAttachmentDescriptor>,
    pub(super) depth: Cell<MTLPixelFormat>,
    pub(super) samples: Cell<usize>,
}
impl MTLRenderPipelineDescriptor {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Retained<Self> {
        Retained::new(Self {
            label: Default::default(),
            vs: Default::default(),
            fs: Default::default(),
            colors: Slots((0..3).map(|_| MTLRenderPipelineColorAttachmentDescriptor::new()).collect()),
            depth: Cell::new(MTLPixelFormat::Invalid),
            samples: Cell::new(1),
        })
    }
    pub fn setLabel(&self, s: Option<&str>) {
        *self.label.borrow_mut() = s.unwrap_or_default().into();
    }
    pub fn setVertexFunction(&self, f: Option<&Function>) {
        *self.vs.borrow_mut() = f.cloned();
    }
    pub fn setFragmentFunction(&self, f: Option<&Function>) {
        *self.fs.borrow_mut() = f.cloned();
    }
    pub fn setDepthAttachmentPixelFormat(&self, f: MTLPixelFormat) {
        self.depth.set(f);
    }
    pub fn setRasterSampleCount(&self, n: usize) {
        self.samples.set(n);
    }
    pub fn colorAttachments(&self) -> &Slots<MTLRenderPipelineColorAttachmentDescriptor> {
        &self.colors
    }
}

/// Вложение прохода, цветное или глубина.
pub struct Attachment {
    pub(super) texture: RefCell<Option<Texture>>,
    pub(super) resolve: RefCell<Option<Texture>>,
    pub(super) slice: Cell<usize>,
    pub(super) resolve_slice: Cell<usize>,
    pub(super) load: Cell<MTLLoadAction>,
    pub(super) color: Cell<MTLClearColor>,
    pub(super) depth: Cell<f64>,
}
impl Attachment {
    fn new() -> Retained<Self> {
        Retained::new(Self {
            texture: Default::default(),
            resolve: Default::default(),
            slice: Cell::new(0),
            resolve_slice: Cell::new(0),
            load: Cell::new(MTLLoadAction::DontCare),
            color: Cell::new(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 1.0 }),
            depth: Cell::new(1.0),
        })
    }
    pub fn setTexture(&self, t: Option<&Texture>) {
        *self.texture.borrow_mut() = t.cloned();
    }
    pub fn setResolveTexture(&self, t: Option<&Texture>) {
        *self.resolve.borrow_mut() = t.cloned();
    }
    pub fn setSlice(&self, i: usize) {
        self.slice.set(i);
    }
    pub fn setResolveSlice(&self, i: usize) {
        self.resolve_slice.set(i);
    }
    pub fn setLoadAction(&self, a: MTLLoadAction) {
        self.load.set(a);
    }
    /// Содержимое сохраняется всегда: проход может разбиться на части, и следующей оно нужно.
    pub fn setStoreAction(&self, _: MTLStoreAction) {}
    pub fn setClearColor(&self, c: MTLClearColor) {
        self.color.set(c);
    }
    pub fn setClearDepth(&self, d: f64) {
        self.depth.set(d);
    }
}
pub struct MTLRenderPassDescriptor {
    pub(super) colors: Slots<Attachment>,
    pub(super) depth: Retained<Attachment>,
}
impl MTLRenderPassDescriptor {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Retained<Self> {
        Retained::new(Self { colors: Slots((0..3).map(|_| Attachment::new()).collect()), depth: Attachment::new() })
    }
    pub fn colorAttachments(&self) -> &Slots<Attachment> {
        &self.colors
    }
    pub fn depthAttachment(&self) -> &Attachment {
        &self.depth
    }
}
pub struct MTLComputePassDescriptor;
impl MTLComputePassDescriptor {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Retained<Self> {
        Retained::new(Self)
    }
}
impl TextureObj {
    pub(super) fn full(&self) -> wgpu::Extent3d {
        self.tex.size()
    }
}
