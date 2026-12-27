//! Meshes given to the renderer from outside, and their shared buffer on the GPU.
use core3d::{
    level::{Rail, StageProp},
    mesh::{FLAG_ALPHA_TEST, FLAG_GLASS, MeshData, SkinnedMesh, Vertex},
    scene::PropKind,
};
use gpu::{Buffer, Gpu, Texture, mtl::*, region};
use std::{ffi::c_void, ptr::NonNull};

/// An RGBA8 image (needle atlas: rgb multiplies the vertex colour, a is coverage with a threshold of 0.5).
#[derive(Clone, Default)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    /// Number of levels in `rgba`; 1 = the GPU builds the mips.
    pub mips: usize,
    /// All levels in a row, starting with the full one.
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
        let t = gpu.device.newTextureWithDescriptor(&d).expect("atlas");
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

/// Everything the renderer draws but cannot create itself. Fairy light wires and cables are built in a shader
/// from `World`.
#[derive(Default)]
pub struct RendererAssets {
    pub rider: SkinnedMesh,
    /// A simplified rider for the shadow map.
    pub rider_shadow: SkinnedMesh,
    /// [variant][level], model height 1 m.
    pub trees: Vec<Vec<MeshData>>,
    pub needles: Image,
    /// [kind][level]
    pub props: Vec<(PropKind, Vec<MeshData>)>,
    /// A fairy light bulb, origin at the centre of the glass.
    pub bulb: MeshData,
}

impl RendererAssets {
    /// Add the story models: `RendererAssets { .. }.with(StoryAssets { .. })`.
    pub fn with(self, story: StoryAssets) -> Assets {
        Assets { base: self, story }
    }
}

/// Models of the story levels. Whatever is missing is simply not drawn.
#[derive(Default)]
pub struct StoryAssets {
    pub skier: SkinnedMesh,
    pub skier_shadow: SkinnedMesh,
    /// `BEAR_BIND` skeleton; fur cards with `FLAG_ALPHA_TEST` take their shape from the needle atlas.
    pub bear: SkinnedMesh,
    pub bear_shadow: SkinnedMesh,
    /// [kind][level], origin on the snow.
    pub stage: Vec<(StageProp, Vec<MeshData>)>,
    /// A light to collect, origin at the centre. The renderer draws the halo itself.
    pub light_orb: MeshData,
    /// Rail mesh in world coordinates: the renderer calls this itself when loading a level. `RailKind::Edge`
    /// must return an empty one.
    pub rail: Option<fn(&Rail) -> MeshData>,
}

/// The full set. `RendererAssets` is enough for Free Ride.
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

/// A skinned mesh on the GPU.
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

/// One model in the shared buffer: opaque triangles, alpha-tested cards and glass, separately.
#[derive(Clone, Copy, Default, Debug)]
pub struct MeshRef {
    pub solid: Span,
    pub alpha: Span,
    /// Transparent glass: drawn last, left out of shadows and impostors.
    pub glass: Span,
    pub radius: f32,
    /// Centre by height.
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
