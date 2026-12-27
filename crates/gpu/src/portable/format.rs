//! Formats and states: Metal names, wgpu inside.
use super::core;
use wgpu::TextureFormat as F;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MTLPixelFormat {
    Invalid,
    R8Unorm,
    R16Unorm,
    R16Float,
    RG16Float,
    R32Float,
    RG32Float,
    RGBA8Unorm,
    BGRA8Unorm,
    BGRA8Unorm_sRGB,
    RGB10A2Unorm,
    RG11B10Float,
    RGBA16Float,
    Depth16Unorm,
    Depth32Float,
}
impl MTLPixelFormat {
    /// `write`: a compute shader writes to the texture. Packed formats do not support that everywhere, so the
    /// closest one that always does is used. The same formats are written into the shaders: tools/shaders.py.
    pub(super) fn wgpu(self, write: bool) -> F {
        match (self, write) {
            (Self::RGB10A2Unorm, true) if core::small().packed => F::Rgb10a2Unorm,
            (Self::R16Unorm, false) if core::small().norm => F::R16Unorm,
            (Self::RGB10A2Unorm | Self::RG11B10Float | Self::R16Float | Self::RGBA16Float, true) => F::Rgba16Float,
            (Self::R8Unorm | Self::RGBA8Unorm, true) => F::Rgba8Unorm,
            (Self::RG32Float, _) => F::Rg32Float,
            (Self::RG11B10Float, false) if core::packed_hdr() => F::Rg11b10Ufloat,
            (Self::RG11B10Float | Self::RGBA16Float, _) => F::Rgba16Float,
            (Self::R8Unorm, false) => F::R8Unorm,
            (Self::RGBA8Unorm, false) => F::Rgba8Unorm,
            (Self::RGB10A2Unorm, false) => F::Rgb10a2Unorm,
            (Self::R16Float, false) => F::R16Float,
            // Not every GPU has 16-bit normalised integers: without them the maps are stored in R32Float.
            (Self::R16Unorm | Self::R32Float, _) => F::R32Float,
            (Self::RG16Float, _) => F::Rg16Float,
            (Self::BGRA8Unorm, _) => F::Bgra8Unorm,
            (Self::BGRA8Unorm_sRGB, _) => F::Bgra8UnormSrgb,
            (Self::Depth16Unorm, _) => F::Depth16Unorm,
            (Self::Depth32Float, _) => F::Depth32Float,
            (Self::Invalid, _) => unreachable!("no format is set"),
        }
    }
}

macro_rules! plain {
    ($($n:ident { $($v:ident),* })*) => { $(
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum $n { $($v),* }
    )* };
}
plain! {
    MTLStorageMode { Shared, Private, Memoryless }
    MTLTextureType { Type2D, Type2DArray, Type2DMultisample, Type3D }
    MTLLoadAction { DontCare, Load, Clear }
    MTLStoreAction { DontCare, Store, MultisampleResolve, StoreAndMultisampleResolve }
    MTLPrimitiveType { Triangle, TriangleStrip }
    MTLIndexType { UInt16, UInt32 }
    MTLWinding { Clockwise, CounterClockwise }
    MTLCullMode { None, Front, Back }
    MTLDepthClipMode { Clip, Clamp }
    MTLCompareFunction { Never, Less, Equal, LessEqual, Greater, NotEqual, GreaterEqual, Always }
    MTLBlendFactor { Zero, One, SourceColor, OneMinusSourceColor, SourceAlpha, OneMinusSourceAlpha }
    MTLBlendOperation { Add, Max }
    MTLGPUFamily { Apple8 }
    MTLTextureCompressionType { Lossless, Lossy }
}
impl MTLCompareFunction {
    pub(super) fn wgpu(self) -> wgpu::CompareFunction {
        use wgpu::CompareFunction as C;
        match self {
            Self::Never => C::Never,
            Self::Less => C::Less,
            Self::Equal => C::Equal,
            Self::LessEqual => C::LessEqual,
            Self::Greater => C::Greater,
            Self::NotEqual => C::NotEqual,
            Self::GreaterEqual => C::GreaterEqual,
            Self::Always => C::Always,
        }
    }
}
impl MTLBlendFactor {
    pub(super) fn wgpu(self) -> wgpu::BlendFactor {
        use wgpu::BlendFactor as B;
        match self {
            Self::Zero => B::Zero,
            Self::One => B::One,
            Self::SourceColor => B::Src,
            Self::OneMinusSourceColor => B::OneMinusSrc,
            Self::SourceAlpha => B::SrcAlpha,
            Self::OneMinusSourceAlpha => B::OneMinusSrcAlpha,
        }
    }
}

macro_rules! flags {
    ($($n:ident { $($v:ident = $x:expr),* })*) => { $(
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
        pub struct $n(pub usize);
        #[allow(non_upper_case_globals)]
        impl $n {
            $(pub const $v: Self = Self($x);)*
            pub const fn empty() -> Self { Self(0) }
            pub const fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
        }
        impl std::ops::BitOr for $n {
            type Output = Self;
            fn bitor(self, o: Self) -> Self { Self(self.0 | o.0) }
        }
    )* };
}
flags! {
    MTLTextureUsage { ShaderRead = 1, ShaderWrite = 2, RenderTarget = 4 }
    MTLColorWriteMask { None = 0, All = 15 }
}

#[derive(Clone, Copy, Debug)]
pub struct MTLOrigin {
    pub x: usize,
    pub y: usize,
    pub z: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct MTLSize {
    pub width: usize,
    pub height: usize,
    pub depth: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct MTLRegion {
    pub origin: MTLOrigin,
    pub size: MTLSize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(non_snake_case)]
pub struct MTLViewport {
    pub originX: f64,
    pub originY: f64,
    pub width: f64,
    pub height: f64,
    pub znear: f64,
    pub zfar: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLScissorRect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTLClearColor {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}
