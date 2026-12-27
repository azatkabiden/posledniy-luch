//! Metal: a Mac with Apple Silicon.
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
        let device = MTLCreateSystemDefaultDevice().expect("a Mac with Metal is required");
        let queue = device.newCommandQueue().expect("command queue");
        Self { device, queue }
    }

    /// Build shaders: `common.metal` is prepended to the source automatically. On an error prints the
    /// compiler log and exits.
    pub fn library(&self, name: &str, source: &str) -> Library {
        let o = MTLCompileOptions::new();
        o.setLanguageVersion(MTLLanguageVersion::Version3_1);
        o.setMathMode(MTLMathMode::Fast);
        let src = format!("{COMMON_METAL}\n#line 1 \"{name}\"\n{source}");
        match self.device.newLibraryWithSource_options_error(&NSString::from_str(&src), Some(&o)) {
            Ok(l) => l,
            Err(e) => panic!("shader {name}: {}", e.localizedDescription()),
        }
    }

    pub fn function(&self, lib: &Library, name: &str) -> Function {
        lib.newFunctionWithName(&NSString::from_str(name)).unwrap_or_else(|| panic!("no function {name}"))
    }

    /// A function with the given constants, in the order of their numbers.
    pub fn specialized(&self, lib: &Library, name: &str, consts: &[bool]) -> Function {
        let v = MTLFunctionConstantValues::new();
        for (i, c) in consts.iter().enumerate() {
            let b = *c as u8;
            unsafe { v.setConstantValue_type_atIndex(NonNull::from(&b).cast::<c_void>(), MTLDataType::Bool, i) };
        }
        lib.newFunctionWithName_constantValues_error(&NSString::from_str(name), &v).unwrap_or_else(|e| panic!("function {name}: {}", e.localizedDescription()))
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
            .unwrap_or_else(|e| panic!("pipeline {:?}: {}", d.label(), e.localizedDescription()))
    }

    /// A buffer in shared memory with initial data.
    pub fn buffer<T: bytemuck::NoUninit>(&self, data: &[T]) -> Buffer {
        let b: &[u8] = bytemuck::cast_slice(data);
        if b.is_empty() {
            return self.empty_buffer(16);
        }
        unsafe {
            self.device
                .newBufferWithBytes_length_options(NonNull::new(b.as_ptr() as *mut c_void).unwrap(), b.len(), MTLResourceOptions::StorageModeShared)
                .expect("buffer")
        }
    }
    pub fn empty_buffer(&self, bytes: usize) -> Buffer {
        self.device.newBufferWithLength_options(bytes.max(16), MTLResourceOptions::StorageModeShared).expect("buffer")
    }
    pub fn private_buffer(&self, bytes: usize) -> Buffer {
        self.device.newBufferWithLength_options(bytes.max(16), MTLResourceOptions::StorageModePrivate).expect("buffer")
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
        upload(&t, w, h, texel, data);
        if mips {
            self.mips(&t);
        }
        t
    }

    /// Mips from level zero.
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

    /// Read a BGRA8/RGBA8 texture (Shared) as RGBA.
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
/// Copy `rows` rows of level `level`, starting at `y`, into an identical texture.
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
/// Write data into a shared-memory buffer at an offset (in bytes).
pub fn write<T: bytemuck::NoUninit>(b: &Buffer, offset: usize, data: &[T]) {
    let s: &[u8] = bytemuck::cast_slice(data);
    assert!(offset + s.len() <= b.length(), "out of the buffer's bounds");
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), b.contents().as_ptr().cast::<u8>().add(offset), s.len()) }
}

/// Temporary system objects created inside are released right after the frame.
pub fn pool<R>(f: impl FnOnce() -> R) -> R {
    objc2::rc::autoreleasepool(|_| f())
}
/// Called when the GPU finishes the frame. Argument: how many milliseconds it took. Set it before `commit`.
pub fn on_done(cb: &CommandBuffer, f: impl Fn(f32) + Send + 'static) {
    let block = RcBlock::new(move |cb: NonNull<CommandBuffer>| {
        let cb = unsafe { cb.as_ref() };
        f(((cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0) as f32);
    });
    unsafe { cb.addCompletedHandler(RcBlock::as_ptr(&block).cast()) };
}
/// An errand for a frame: what to append to its commands and whom to tell that it is done.
struct Errand {
    id: usize,
    work: Box<dyn FnOnce(&CommandBuffer)>,
    done: SyncSender<Taken>,
}
struct Taken(Retained<CommandBuffer>);
// Metal objects may be moved between threads; objc2 just does not declare it for resources.
unsafe impl Send for Errand {}
unsafe impl Send for Taken {}
static ERRANDS: Mutex<Vec<Errand>> = Mutex::new(Vec::new());
thread_local! {
    static ASIDE: Cell<bool> = const { Cell::new(false) };
}
/// This thread prepares something ahead while the game runs. It gives the GPU no draw passes or mips, they
/// are computed on the CPU: the driver would allocate another eighty megabytes for them and hold on to it for
/// several seconds. Small copies remain, and a frame appends them to its own commands (`run`).
pub fn set_aside() {
    ASIDE.set(true);
}
pub fn is_aside() -> bool {
    ASIDE.get()
}
/// One errand into this frame. Call it while the frame is still empty.
pub fn errands(cb: &CommandBuffer) {
    let Some(e) = ERRANDS.try_lock().ok().and_then(|mut l| if l.is_empty() { None } else { Some(l.remove(0)) }) else { return };
    (e.work)(cb);
    let _ = e.done.try_send(Taken(cb.retain()));
}
impl Gpu {
    /// Small work from outside a frame. A background thread hands it to the nearest frame and waits; if there
    /// are no frames, it does the work itself.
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
/// Wait for the frame and fail with a clear message if the GPU could not handle it.
pub fn finish(cb: &CommandBuffer) {
    cb.commit();
    cb.waitUntilCompleted();
    if let Some(e) = cb.error() {
        panic!("GPU: {}", e.localizedDescription());
    }
}
impl Gpu {
    /// Deliver the messages about finished frames. Metal does this itself.
    pub fn poll(&self) {}
    /// An integrated GPU of past years. Apple Silicon has none of those.
    pub fn weak(&self) -> bool {
        false
    }
    pub fn describe(&self) -> String {
        format!("{} (Metal)", self.device.name())
    }
}
