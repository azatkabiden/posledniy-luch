//! Metal: Mac с Apple Silicon.
use crate::COMMON_METAL;
use block2::RcBlock;
use objc2::Message;
pub use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSRange;
pub use objc2_foundation::NSString;
use objc2_metal::*;
use std::{
    cell::Cell,
    ffi::c_void,
    ptr::NonNull,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
        mpsc::{SyncSender, sync_channel},
    },
    time::Duration,
};

pub use objc2_metal as mtl;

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

    /// Функция с заданными константами по порядку их номеров.
    pub fn specialized(&self, lib: &Library, name: &str, consts: &[bool]) -> Function {
        let v = MTLFunctionConstantValues::new();
        for (i, c) in consts.iter().enumerate() {
            let b = *c as u8;
            unsafe { v.setConstantValue_type_atIndex(NonNull::from(&b).cast::<c_void>(), MTLDataType::Bool, i) };
        }
        lib.newFunctionWithName_constantValues_error(&NSString::from_str(name), &v).unwrap_or_else(|e| panic!("функция {name}: {}", e.localizedDescription()))
    }

    pub fn compute(&self, lib: &Library, name: &str) -> ComputePso {
        self.compute_with(&self.function(lib, name))
    }
    pub fn compute_with(&self, f: &Function) -> ComputePso {
        crate::built();
        self.device.newComputePipelineStateWithFunction_error(f).unwrap_or_else(|e| panic!("{}: {}", f.name(), e.localizedDescription()))
    }

    pub fn render_pipeline(&self, d: &MTLRenderPipelineDescriptor) -> RenderPso {
        crate::built();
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
            self.mips(&t);
        }
        t
    }

    /// Мипы по нулевому уровню.
    pub fn mips(&self, t: &Texture) {
        if is_aside() {
            return crate::mips::fill(t);
        }
        let cb = self.queue.commandBuffer().unwrap();
        let e = cb.blitCommandEncoder().unwrap();
        e.generateMipmapsForTexture(t);
        e.endEncoding();
        cb.commit();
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
/// Скопировать `rows` строк уровня `level` начиная с `y` в такую же текстуру.
pub fn copy_rows(e: &ProtocolObject<dyn MTLBlitCommandEncoder>, from: &Texture, to: &Texture, level: usize, y: usize, rows: usize) {
    let (at, all) = (MTLOrigin { x: 0, y, z: 0 }, size((from.width() >> level).max(1), rows, 1));
    unsafe { e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(from, 0, level, at, all, to, 0, level, at) };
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

/// Временные объекты системы, созданные внутри, освобождаются сразу после кадра.
pub fn pool<R>(f: impl FnOnce() -> R) -> R {
    objc2::rc::autoreleasepool(|_| f())
}
/// Позвать, когда видеокарта закончит кадр. Аргумент: сколько миллисекунд он занял. Звать до `commit`.
pub fn on_done(cb: &CommandBuffer, f: impl Fn(f32) + Send + 'static) {
    let block = RcBlock::new(move |cb: NonNull<CommandBuffer>| {
        let cb = unsafe { cb.as_ref() };
        f(((cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0) as f32);
    });
    unsafe { cb.addCompletedHandler(RcBlock::as_ptr(&block).cast()) };
}
/// Поручение кадру: что дописать в его команды и кому сказать, что это сделано.
struct Errand {
    id: usize,
    work: Box<dyn FnOnce(&CommandBuffer)>,
    done: SyncSender<Taken>,
}
struct Taken(Retained<CommandBuffer>);
// Объекты Metal можно передавать между потоками; objc2 просто не объявляет этого для ресурсов.
unsafe impl Send for Errand {}
unsafe impl Send for Taken {}
static ERRANDS: Mutex<Vec<Errand>> = Mutex::new(Vec::new());
thread_local! {
    static ASIDE: Cell<bool> = const { Cell::new(false) };
}
/// Этот поток готовит что-то впрок, пока идёт игра. Проходов рисования и мипов он видеокарте не поручает, они считаются
/// на процессоре: драйвер завёл бы под них ещё восемьдесят мегабайт и держал бы их несколько секунд. Остаются
/// маленькие копирования, их дописывает к себе кадр (`run`).
pub fn set_aside() {
    ASIDE.set(true);
}
pub fn is_aside() -> bool {
    ASIDE.get()
}
/// Одно поручение в этот кадр. Звать, пока в нём ещё ничего нет.
pub fn errands(cb: &CommandBuffer) {
    let Some(e) = ERRANDS.try_lock().ok().and_then(|mut l| if l.is_empty() { None } else { Some(l.remove(0)) }) else { return };
    (e.work)(cb);
    let _ = e.done.try_send(Taken(cb.retain()));
}
impl Gpu {
    /// Маленькая работа не из кадра. Фоновый поток отдаёт её ближайшему кадру и ждёт, а если кадров нет, делает сам.
    pub fn run(&self, work: impl FnOnce(&CommandBuffer) + 'static) {
        pool(|| {
            let alone = |work: Box<dyn FnOnce(&CommandBuffer)>| {
                let cb = self.queue.commandBuffer().unwrap();
                work(&cb);
                cb.commit();
            };
            if !is_aside() {
                return alone(Box::new(work));
            }
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let (id, (tx, rx)) = (NEXT.fetch_add(1, Relaxed), sync_channel(1));
            ERRANDS.lock().unwrap().push(Errand { id, work: Box::new(work), done: tx });
            let taken = rx.recv_timeout(Duration::from_millis(100)).ok().or_else(|| {
                let mut l = ERRANDS.lock().unwrap();
                match l.iter().position(|e| e.id == id) {
                    Some(at) => {
                        let e = l.remove(at);
                        drop(l);
                        alone(e.work);
                        None
                    }
                    None => {
                        drop(l);
                        rx.recv().ok()
                    }
                }
            });
            if let Some(Taken(cb)) = taken {
                cb.waitUntilCompleted();
            }
        })
    }
}
/// Дождаться кадра и упасть с понятным текстом, если видеокарта его не осилила.
pub fn finish(cb: &CommandBuffer) {
    cb.commit();
    cb.waitUntilCompleted();
    if let Some(e) = cb.error() {
        panic!("GPU: {}", e.localizedDescription());
    }
}
impl Gpu {
    /// Раздать сообщения о готовых кадрах. Metal делает это сам.
    pub fn poll(&self) {}
    /// Встроенная видеокарта прошлых лет. У Apple Silicon таких нет.
    pub fn weak(&self) -> bool {
        false
    }
    pub fn describe(&self) -> String {
        format!("{} (Metal)", self.device.name())
    }
}
