//! Тонкая обёртка над Metal: устройство, сборка шейдеров, буферы, текстуры, чтение кадра обратно.
pub mod uniforms;
pub mod viewer;

use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSRange, NSString};
use objc2_metal::*;
use std::{ffi::c_void, ptr::NonNull};

pub use objc2_metal as mtl;
pub use uniforms::*;

pub type Device = Retained<ProtocolObject<dyn MTLDevice>>;
pub type Queue = Retained<ProtocolObject<dyn MTLCommandQueue>>;
pub type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;
pub type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
pub type Library = Retained<ProtocolObject<dyn MTLLibrary>>;
pub type Function = Retained<ProtocolObject<dyn MTLFunction>>;
pub type RenderPso = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;
pub type ComputePso = Retained<ProtocolObject<dyn MTLComputePipelineState>>;
pub type DepthState = Retained<ProtocolObject<dyn MTLDepthStencilState>>;
pub type Sampler = Retained<ProtocolObject<dyn MTLSamplerState>>;
pub type CommandBuffer = ProtocolObject<dyn MTLCommandBuffer>;
pub type RenderEncoder = ProtocolObject<dyn MTLRenderCommandEncoder>;
pub type ComputeEncoder = ProtocolObject<dyn MTLComputeCommandEncoder>;

/// Сколько кадров может быть в полёте. Динамические буферы держат столько копий.
pub const FRAMES_IN_FLIGHT: usize = 3;

/// Общий заголовок всех шейдеров: структуры, шум, небо, дымка, тонмаппинг.
pub const COMMON_METAL: &str = include_str!("../shaders/common.metal");

#[derive(Clone)]
pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
}

impl Gpu {
    pub fn new() -> Self {
        let device = MTLCreateSystemDefaultDevice().expect("нужен Mac с Metal");
        let queue = device.newCommandQueue().expect("очередь команд");
        Self { device, queue }
    }

    /// Собрать шейдеры: к исходнику автоматически добавляется `common.metal`.
    /// При ошибке печатает лог компилятора и завершает программу.
    pub fn library(&self, name: &str, source: &str) -> Library {
        let o = MTLCompileOptions::new();
        o.setLanguageVersion(MTLLanguageVersion::Version3_1);
        o.setMathMode(MTLMathMode::Fast);
        let src = format!("{COMMON_METAL}\n#line 1 \"{name}\"\n{source}");
        match self.device.newLibraryWithSource_options_error(&NSString::from_str(&src), Some(&o)) {
            Ok(l) => l,
            Err(e) => panic!("шейдер {name}: {}", e.localizedDescription()),
        }
    }

    pub fn function(&self, lib: &Library, name: &str) -> Function {
        lib.newFunctionWithName(&NSString::from_str(name)).unwrap_or_else(|| panic!("нет функции {name}"))
    }

    pub fn compute(&self, lib: &Library, name: &str) -> ComputePso {
        let f = self.function(lib, name);
        self.device.newComputePipelineStateWithFunction_error(&f).unwrap_or_else(|e| panic!("{name}: {}", e.localizedDescription()))
    }

    pub fn render_pipeline(&self, d: &MTLRenderPipelineDescriptor) -> RenderPso {
        self.device
            .newRenderPipelineStateWithDescriptor_error(d)
            .unwrap_or_else(|e| panic!("конвейер {:?}: {}", d.label(), e.localizedDescription()))
    }

    /// Буфер в общей памяти с начальными данными.
    pub fn buffer<T: bytemuck::NoUninit>(&self, data: &[T]) -> Buffer {
        let b: &[u8] = bytemuck::cast_slice(data);
        if b.is_empty() {
            return self.empty_buffer(16);
        }
        unsafe {
            self.device
                .newBufferWithBytes_length_options(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), MTLResourceOptions::StorageModeShared)
                .expect("буфер")
        }
    }
    pub fn empty_buffer(&self, bytes: usize) -> Buffer {
        self.device.newBufferWithLength_options(bytes.max(16), MTLResourceOptions::StorageModeShared).expect("буфер")
    }
    pub fn private_buffer(&self, bytes: usize) -> Buffer {
        self.device.newBufferWithLength_options(bytes.max(16), MTLResourceOptions::StorageModePrivate).expect("буфер")
    }

    pub fn texture(&self, format: MTLPixelFormat, w: usize, h: usize, usage: MTLTextureUsage, storage: MTLStorageMode, mips: bool) -> Texture {
        let d = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(format, w, h, mips) };
        d.setUsage(usage);
        d.setStorageMode(storage);
        self.device.newTextureWithDescriptor(&d).expect("текстура")
    }

    /// Текстура из данных процессора. `texel` это размер пикселя в байтах.
    pub fn texture_from(&self, format: MTLPixelFormat, w: usize, h: usize, texel: usize, data: &[u8], mips: bool) -> Texture {
        assert_eq!(data.len(), w * h * texel);
        let t = self.texture(format, w, h, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, mips);
        upload(&t, w, h, texel, data);
        if mips {
            let cb = self.queue.commandBuffer().unwrap();
            let e = cb.blitCommandEncoder().unwrap();
            e.generateMipmapsForTexture(&t);
            e.endEncoding();
            cb.commit();
        }
        t
    }

    /// Прочитать BGRA8/RGBA8 текстуру (Shared) в RGBA.
    pub fn read_rgba8(&self, t: &Texture) -> Vec<u8> {
        let (w, h) = (t.width(), t.height());
        let mut out = vec![0u8; w * h * 4];
        unsafe {
            t.getBytes_bytesPerRow_fromRegion_mipmapLevel(NonNull::new(out.as_mut_ptr() as *mut c_void).unwrap(), w * 4, region(w, h), 0);
        }
        if matches!(t.pixelFormat(), MTLPixelFormat::BGRA8Unorm | MTLPixelFormat::BGRA8Unorm_sRGB) {
            out.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
        }
        out
    }
}

pub fn region(w: usize, h: usize) -> MTLRegion {
    MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } }
}
pub fn upload(t: &Texture, w: usize, h: usize, texel: usize, data: &[u8]) {
    unsafe {
        t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region(w, h), 0, NonNull::new(data.as_ptr() as *mut c_void).unwrap(), w * texel);
    }
}
pub fn size(w: usize, h: usize, d: usize) -> MTLSize {
    MTLSize { width: w, height: h, depth: d }
}
pub fn range(a: usize, n: usize) -> NSRange {
    NSRange::new(a, n)
}
/// Записать данные в буфер общей памяти по смещению (в байтах).
pub fn write<T: bytemuck::NoUninit>(b: &Buffer, offset: usize, data: &[T]) {
    let s: &[u8] = bytemuck::cast_slice(data);
    assert!(offset + s.len() <= b.length(), "выход за границы буфера");
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), b.contents().as_ptr().cast::<u8>().add(offset), s.len()) }
}

/// Буфер с копией на каждый кадр в полёте.
pub struct Ring {
    pub buffers: [Buffer; FRAMES_IN_FLIGHT],
}
impl Ring {
    pub fn new(gpu: &Gpu, bytes: usize) -> Self {
        Self { buffers: std::array::from_fn(|_| gpu.empty_buffer(bytes)) }
    }
    pub fn write<T: bytemuck::NoUninit>(&self, frame: usize, data: &[T]) -> &Buffer {
        let b = &self.buffers[frame % FRAMES_IN_FLIGHT];
        write(b, 0, data);
        b
    }
}

/// Эффекты, которые рендер вызывает внутри кадра. Реализует `fx`, вызывает `gfx`.
pub trait SceneEffects {
    /// Всё живое в уровне. Вызывается перед `compute` каждый кадр.
    fn actors(&mut self, _: &core3d::actors::Actors) {}
    /// До основного прохода: симуляция частиц, обновление следа. Энкодеры создаёт сам.
    fn compute(&mut self, cb: &CommandBuffer, state: &core3d::frame::FrameState, frame: &Frame, frame_buffer: &Buffer);
    /// Внутри основного прохода, после всей непрозрачной геометрии и неба.
    /// Вложения: `targets::*`; глубина только на чтение, движение пишется нулевым, если не важно.
    fn draw(&mut self, enc: &RenderEncoder, frame_buffer: &Buffer);
    /// Карты следа доски: ближняя и дальняя.
    fn trail(&self) -> [&Texture; 2];
}

/// Размер в метрах, который накрывает карта следа `i` (тороидальная: uv = fract(p.xz / размер)).
/// Формат RGBA8Unorm: r глубина колеи (255 = 0.35 м), g валик по краям (255 = 0.20 м),
/// b рыхлость/комки, a свежесть (0 = следа нет). Дальше половины размера от райдера данные недействительны.
pub const TRAIL_EXTENT: [f32; 2] = [40.96, 327.68];
pub const TRAIL_SIZE: [usize; 2] = [1024, 2048];
