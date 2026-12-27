//! Device, buffers, textures.
use super::{CommandBuffer, ComputePso, DepthState, Function, Library, RenderPso, Retained, bind, blit::Blitter, desc::*, encoder::{Chunk, Draw}, format::*, pipeline::Shaders};
use crate::COMMON_METAL;
use core3d::{both, lang::tr};
use std::{
    collections::HashMap,
    ffi::c_void,
    ptr::NonNull,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};
use wgpu::Features as Ft;

pub type Device = Retained<DeviceObj>;
pub type Queue = Retained<QueueObj>;
pub type Buffer = Retained<BufferObj>;
pub type Texture = Retained<TextureObj>;

static PACKED: OnceLock<bool> = OnceLock::new();
/// Whether the GPU can render to packed HDR (half the size of the usual one).
pub(super) fn packed_hdr() -> bool {
    *PACKED.get().unwrap_or(&false)
}
static SMALL: OnceLock<Small> = OnceLock::new();
/// Economical formats that not every GPU has. Without them the picture is the same but takes twice the
/// memory.
#[derive(Clone, Copy, Default)]
pub(super) struct Small {
    /// The shader writes to RGB10A2.
    pub packed: bool,
    /// 16-bit normalised integers.
    pub norm: bool,
}
pub(super) fn small() -> Small {
    SMALL.get().copied().unwrap_or_default()
}
static NEXT: AtomicU64 = AtomicU64::new(1);
pub(super) fn id() -> u64 {
    NEXT.fetch_add(1, Relaxed)
}

/// Bind groups live as long as they are used: frames are almost identical, and building them anew is
/// expensive.
#[derive(Default)]
pub(super) struct Groups {
    pub map: HashMap<Box<[u64]>, (wgpu::BindGroup, u64)>,
    pub frame: u64,
    /// A scratch buffer for the group's key.
    pub key: Vec<u64>,
}

pub struct Core {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub features: Ft,
    pub(super) samplers: (wgpu::BindGroupLayout, wgpu::BindGroup),
    pub(super) shaders: Shaders,
    pub(super) blit: Blitter,
    pub(super) groups: Mutex<Groups>,
    /// Chunks for small frame data.
    pub(super) chunks: Mutex<Vec<Chunk>>,
    /// Draw lists of past passes: their memory is already allocated.
    pub(super) draws: Mutex<Vec<Vec<Draw>>>,
    pub(super) timers: Mutex<Vec<Timer>>,
    /// Snapshots of attachments for the shaders that read them.
    pub(super) copies: Mutex<HashMap<(wgpu::TextureFormat, u32, u32), Texture>>,
    /// Stands in where no texture is set: the shader does not read it on this path.
    pub(super) blank: OnceLock<[Texture; 3]>,
}

/// Marks of the start and end of a frame.
pub(super) struct Timer {
    pub set: wgpu::QuerySet,
    pub resolve: wgpu::Buffer,
    pub read: wgpu::Buffer,
}

#[derive(Clone)]
pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
}
pub struct DeviceObj(pub(super) Arc<Core>);
pub struct QueueObj(pub(super) Arc<Core>);

fn adapter(instance: &wgpu::Instance) -> wgpu::Adapter {
    let all = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let want = std::env::var("LUCH_GPU").unwrap_or_default().to_lowercase();
    // A discrete GPU is better than an integrated one, and a software renderer is used only if there is
    // nothing else. Vulkan builds shaders faster than DirectX.
    let rank = |a: &wgpu::Adapter| {
        let i = a.get_info();
        let named = !want.is_empty() && format!("{} {:?}", i.name, i.backend).to_lowercase().contains(&want);
        let kind = match i.device_type {
            wgpu::DeviceType::DiscreteGpu => 0,
            wgpu::DeviceType::IntegratedGpu => 1,
            wgpu::DeviceType::Cpu => 3,
            _ => 2,
        };
        (!named, !supported(a), kind, i.backend != wgpu::Backend::Vulkan)
    };
    let Some(best) = all.iter().min_by_key(|a| rank(a)) else {
        fail(tr("Не нашлось видеокарты с Vulkan или DirectX 12. Обновите драйвер видеокарты и попробуйте ещё раз.", "No graphics card with Vulkan or DirectX 12 was found. Update your graphics driver and try again."))
    };
    if !supported(best) {
        fail(&both!(format!, "Видеокарта «{}» слишком старая для этой игры, либо у неё устаревший драйвер.", "Your graphics card, {}, is too old for this game, or its driver is out of date.", best.get_info().name));
    }
    best.clone()
}
fn supported(a: &wgpu::Adapter) -> bool {
    a.features().contains(NEEDED) && a.limits().max_sampled_textures_per_shader_stage >= 24
}
/// The picture cannot be put together without this. Every GPU since about 2013 has it.
const NEEDED: Ft = Ft::FLOAT32_FILTERABLE;

/// Explain why the game will not start, and exit.
pub fn fail(text: &str) -> ! {
    eprintln!("{text}");
    // On a server there is nobody to close the message window.
    #[cfg(windows)]
    if std::env::var_os("CI").is_none() {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBoxW(owner: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
        }
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        // SAFETY: the strings live until the end of the call and end with a zero.
        unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide(core3d::lang::GAME.get()).as_ptr(), 0x10) };
    }
    std::process::exit(1)
}

impl Default for Gpu {
    fn default() -> Self {
        Self::new()
    }
}
impl Gpu {
    pub fn new() -> Self {
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
        d.backends = wgpu::Backends::VULKAN | wgpu::Backends::DX12 | wgpu::Backends::METAL;
        d.flags = if std::env::var_os("LUCH_DEBUG").is_some() { wgpu::InstanceFlags::debugging() } else { wgpu::InstanceFlags::empty() };
        let instance = wgpu::Instance::new(d);
        let adapter = adapter(&instance);
        let like = Ft::RG11B10UFLOAT_RENDERABLE | Ft::DEPTH_CLIP_CONTROL | Ft::TIMESTAMP_QUERY | Ft::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        let mut features = NEEDED | (adapter.features() & like);
        let can = |f, usage| {
            let has = adapter.get_texture_format_features(f);
            has.allowed_usages.contains(usage) && has.flags.contains(wgpu::TextureFormatFeatureFlags::FILTERABLE)
        };
        let own = Ft::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
        let read = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC;
        let packed = adapter.features().contains(own) && can(wgpu::TextureFormat::Rgb10a2Unorm, read | wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT);
        let norm = adapter.features().contains(Ft::TEXTURE_FORMAT_16BIT_NORM) && can(wgpu::TextureFormat::R16Unorm, read);
        features.set(own, packed);
        features.set(Ft::TEXTURE_FORMAT_16BIT_NORM, norm);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("Last Light"),
            required_features: features,
            required_limits: adapter.limits(),
            // Memory is taken from the driver in blocks. Large ones of 128 and 256 MB suit games that stream levels;
            // here everything is allocated while loading, and much of such a block would stay empty.
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .unwrap_or_else(|e| fail(&both!(format!, "Видеокарта не ответила: {e}", "The graphics card did not respond: {e}")));
        device.set_device_lost_callback(|why, text| {
            // Closing the game arrives here too, and it is not an error.
            if why != wgpu::DeviceLostReason::Destroyed {
                fail(&both!(format!, "Видеокарта перестала отвечать. Обновите её драйвер и запустите игру снова.\n{text}", "The graphics card stopped responding. Update its driver and start the game again.\n{text}"));
            }
        });
        let _ = SMALL.set(Small { packed, norm });
        let _ = PACKED.set(features.contains(Ft::RG11B10UFLOAT_RENDERABLE));
        let core = Arc::new(Core {
            samplers: bind::samplers(&device),
            shaders: Shaders::default(),
            blit: Blitter::new(&device),
            groups: Default::default(),
            chunks: Default::default(),
            draws: Default::default(),
            timers: Default::default(),
            copies: Default::default(),
            blank: OnceLock::new(),
            instance,
            adapter,
            device,
            queue,
            features,
        });
        let gpu = Self { device: Retained::new(DeviceObj(core.clone())), queue: Retained::new(QueueObj(core.clone())) };
        let blank = |kind| {
            let d = MTLTextureDescriptor::new();
            d.setTextureType(kind);
            gpu.device.newTextureWithDescriptor(&d).unwrap()
        };
        let _ = core.blank.set([blank(MTLTextureType::Type2D), blank(MTLTextureType::Type2DArray), blank(MTLTextureType::Type3D)]);
        gpu
    }
    pub fn core(&self) -> &Core {
        &self.device.0.0
    }
    pub fn describe(&self) -> String {
        let i = self.core().adapter.get_info();
        format!("{} ({:?}, {})", i.name, i.backend, i.driver_info)
    }
    /// An integrated GPU, or none at all.
    pub fn weak(&self) -> bool {
        !matches!(self.core().adapter.get_info().device_type, wgpu::DeviceType::DiscreteGpu) && cfg!(not(target_arch = "aarch64"))
    }
    /// Deliver the messages about finished frames.
    pub fn poll(&self) {
        let _ = self.core().device.poll(wgpu::PollType::Poll);
    }

    /// The shaders are already translated and embedded in the program, so the source is not needed here.
    pub fn library(&self, name: &str, _source: &str) -> Library {
        debug_assert!(!COMMON_METAL.is_empty());
        // The board trail, built separately, is part of the common effects library.
        Retained::new(super::LibraryObj { name: if name == "trail" { "fx".into() } else { name.into() } })
    }
    pub fn function(&self, lib: &Library, name: &str) -> Function {
        self.specialized(lib, name, &[])
    }
    /// A function with the given constants, in the order of their numbers.
    pub fn specialized(&self, lib: &Library, name: &str, consts: &[bool]) -> Function {
        Retained::new(super::FunctionObj { shader: self.core().shaders.get(self.core(), &lib.name, name), consts: consts.to_vec() })
    }
    pub fn compute(&self, lib: &Library, name: &str) -> ComputePso {
        self.compute_with(&self.function(lib, name))
    }
    pub fn compute_with(&self, f: &Function) -> ComputePso {
        super::ComputePsoObj::new(self.core(), f)
    }
    pub fn render_pipeline(&self, d: &MTLRenderPipelineDescriptor) -> RenderPso {
        super::RenderPsoObj::new(self.core(), d)
    }

    pub fn buffer<T: bytemuck::NoUninit>(&self, data: &[T]) -> Buffer {
        let b: &[u8] = bytemuck::cast_slice(data);
        let out = self.empty_buffer(b.len());
        out.put(0, b);
        out
    }
    pub fn empty_buffer(&self, bytes: usize) -> Buffer {
        use wgpu::BufferUsages as U;
        let len = bytes.max(16).next_multiple_of(16);
        let buf = self.core().device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: len as u64,
            usage: U::STORAGE | U::UNIFORM | U::INDEX | U::COPY_DST | U::COPY_SRC,
            mapped_at_creation: false,
        });
        Retained::new(BufferObj { core: self.device.0.0.clone(), id: id(), buf, len: bytes.max(16) })
    }
    pub fn private_buffer(&self, bytes: usize) -> Buffer {
        self.empty_buffer(bytes)
    }

    pub fn texture(&self, format: MTLPixelFormat, w: usize, h: usize, usage: MTLTextureUsage, storage: MTLStorageMode, mips: bool) -> Texture {
        let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(format, w, h, mips) };
        d.setUsage(usage);
        d.setStorageMode(storage);
        self.device.newTextureWithDescriptor(&d).expect("texture")
    }
    /// A texture from CPU data. `texel` is the pixel size in bytes.
    pub fn texture_from(&self, format: MTLPixelFormat, w: usize, h: usize, texel: usize, data: &[u8], mips: bool) -> Texture {
        assert_eq!(data.len(), w * h * texel);
        let t = self.texture(format, w, h, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, mips);
        super::upload(&t, w, h, texel, data);
        if mips {
            self.mips(&t);
        }
        t
    }

    /// Read a BGRA8/RGBA8 texture as RGBA.
    pub fn read_rgba8(&self, t: &Texture) -> Vec<u8> {
        let c = self.core();
        let (w, h) = (t.width(), t.height());
        let row = (w * 4).next_multiple_of(256);
        let buf = c.device.create_buffer(&wgpu::BufferDescriptor { label: Some("readback"), size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = c.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: None } },
            wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        );
        c.queue.submit([e.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("reading the frame"));
        c.device.poll(wgpu::PollType::wait_indefinitely()).expect("waiting for the GPU");
        let mut out = Vec::with_capacity(w * h * 4);
        let data = buf.slice(..).get_mapped_range().expect("reading the frame");
        data.chunks(row).for_each(|r| out.extend_from_slice(&r[..w * 4]));
        if matches!(t.pixelFormat(), MTLPixelFormat::BGRA8Unorm | MTLPixelFormat::BGRA8Unorm_sRGB) {
            out.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
        }
        out
    }
}

impl DeviceObj {
    pub fn newTextureWithDescriptor(&self, d: &MTLTextureDescriptor) -> Option<Texture> {
        use wgpu::TextureUsages as U;
        let (kind, format, usage) = (d.kind.get(), d.format.get(), d.usage.get());
        let write = usage.contains(MTLTextureUsage::ShaderWrite);
        let f = format.wgpu(write);
        let ms = kind == MTLTextureType::Type2DMultisample;
        let mips = d.mips.get();
        let mut u = U::TEXTURE_BINDING;
        if !ms {
            u |= U::COPY_DST | U::COPY_SRC;
        }
        if write {
            u |= U::STORAGE_BINDING;
        }
        // Mips are drawn, so a texture with mips is a render target too.
        if usage.contains(MTLTextureUsage::RenderTarget) || mips > 1 {
            u |= U::RENDER_ATTACHMENT;
        }
        let (dim, layers) = match kind {
            MTLTextureType::Type3D => (wgpu::TextureDimension::D3, d.depth.get()),
            MTLTextureType::Type2DArray => (wgpu::TextureDimension::D2, d.layers.get()),
            _ => (wgpu::TextureDimension::D2, 1),
        };
        let tex = self.0.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: d.width.get() as u32, height: d.height.get() as u32, depth_or_array_layers: layers as u32 },
            mip_level_count: mips as u32,
            sample_count: d.samples.get() as u32,
            dimension: dim,
            format: f,
            usage: u,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Some(Retained::new(TextureObj::new(self.0.clone(), tex, format, kind)))
    }
    pub fn newDepthStencilStateWithDescriptor(&self, d: &MTLDepthStencilDescriptor) -> Option<DepthState> {
        Some(Retained::new(super::DepthStateObj { compare: d.compare.get(), write: d.write.get() }))
    }
    /// Only Apple compresses textures on the fly.
    pub fn supportsFamily(&self, _: MTLGPUFamily) -> bool {
        false
    }
    pub fn currentAllocatedSize(&self) -> usize {
        self.0.device.generate_allocator_report().map_or(0, |r| r.total_allocated_bytes as usize)
    }
}
impl QueueObj {
    pub fn commandBuffer(&self) -> Option<Retained<CommandBuffer>> {
        Some(Retained::new(CommandBuffer::new(self.0.clone())))
    }
}

pub struct BufferObj {
    core: Arc<Core>,
    pub(super) id: u64,
    pub(super) buf: wgpu::Buffer,
    len: usize,
}
impl BufferObj {
    pub fn length(&self) -> usize {
        self.len
    }
    pub(super) fn put(&self, offset: usize, data: &[u8]) {
        assert!(offset + data.len() <= self.buf.size() as usize, "out of the buffer's bounds");
        if data.is_empty() {
            return;
        }
        // Only whole words can be written.
        let whole = data.len() & !3;
        self.core.queue.write_buffer(&self.buf, offset as u64, &data[..whole]);
        if whole < data.len() {
            let mut tail = [0u8; 4];
            tail[..data.len() - whole].copy_from_slice(&data[whole..]);
            self.core.queue.write_buffer(&self.buf, (offset + whole) as u64, &tail);
        }
    }
}

pub struct TextureObj {
    core: Arc<Core>,
    pub(super) id: u64,
    pub(super) tex: wgpu::Texture,
    /// For reading: all mips and layers.
    pub(super) view: wgpu::TextureView,
    /// For writing from a shader: mip zero only.
    pub(super) store: Option<wgpu::TextureView>,
    /// Layers of mip zero as render targets: the same ones every frame.
    targets: Box<[OnceLock<wgpu::TextureView>]>,
    format: MTLPixelFormat,
}
impl TextureObj {
    pub(super) fn new(core: Arc<Core>, tex: wgpu::Texture, format: MTLPixelFormat, kind: MTLTextureType) -> Self {
        let dim = match kind {
            MTLTextureType::Type3D => wgpu::TextureViewDimension::D3,
            MTLTextureType::Type2DArray => wgpu::TextureViewDimension::D2Array,
            _ => wgpu::TextureViewDimension::D2,
        };
        let view = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dim), ..Default::default() });
        let store = tex.usage().contains(wgpu::TextureUsages::STORAGE_BINDING).then(|| tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dim), mip_level_count: Some(1), ..Default::default() }));
        let layers = if kind == MTLTextureType::Type3D { 0 } else { tex.depth_or_array_layers() };
        Self { core, id: id(), tex, view, store, targets: (0..layers).map(|_| OnceLock::new()).collect(), format }
    }
    /// One layer of mip zero as a render target.
    pub(super) fn target(&self, slice: usize) -> wgpu::TextureView {
        let make = || {
            self.tex.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: slice as u32,
                array_layer_count: Some(1),
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        self.targets[slice].get_or_init(make).clone()
    }
    pub fn width(&self) -> usize {
        self.tex.width() as usize
    }
    pub fn height(&self) -> usize {
        self.tex.height() as usize
    }
    pub fn pixelFormat(&self) -> MTLPixelFormat {
        self.format
    }
    pub fn mipmapLevelCount(&self) -> usize {
        self.tex.mip_level_count() as usize
    }
    pub(super) fn put(&self, r: MTLRegion, level: usize, texel: usize, data: &[u8]) {
        let (w, h) = (r.size.width, r.size.height);
        let wide: Vec<u8>;
        let (texel, data) = if self.format == MTLPixelFormat::R16Unorm && self.tex.format() == wgpu::TextureFormat::R32Float {
            wide = data.as_chunks::<2>().0.iter().flat_map(|b| (u16::from_le_bytes(*b) as f32 / 65535.0).to_le_bytes()).collect();
            (4, &wide[..])
        } else {
            (texel, data)
        };
        self.core.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.tex,
                mip_level: level as u32,
                origin: wgpu::Origin3d { x: r.origin.x as u32, y: r.origin.y as u32, z: r.origin.z as u32 },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some((w * texel) as u32), rows_per_image: Some(h as u32) },
            wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        );
    }
    /// # Safety
    /// The pointer must refer to at least `height * row` bytes.
    pub unsafe fn replaceRegion_mipmapLevel_withBytes_bytesPerRow(&self, r: MTLRegion, level: usize, data: NonNull<c_void>, row: usize) {
        let data = unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, row * r.size.height) };
        self.put(r, level, row / r.size.width, data);
    }
}

impl Gpu {
    /// A window's frame as an ordinary render target.
    pub fn wrap(&self, t: wgpu::Texture) -> Texture {
        Retained::new(TextureObj::new(self.device.0.0.clone(), t, MTLPixelFormat::BGRA8Unorm, MTLTextureType::Type2D))
    }
}
