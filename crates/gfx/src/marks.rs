//! GPU time per pass: marks at stage boundaries, read after the frame completes.
use super::*;
use block2::RcBlock;
use gpu::{mtl::*, *};
use objc2::{rc::Retained, runtime::ProtocolObject};
use std::{
    ptr::NonNull,
    sync::{Arc, Mutex},
};

/// Marks per pass: vertex start/end, fragment start/end.
const MARKS: usize = 4;

type Counters = Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>;

struct Slot(Counters);
unsafe impl Send for Slot {}
unsafe impl Sync for Slot {}

pub struct Timing {
    buffers: Vec<Arc<Slot>>,
    /// A per-frame log line to stderr (GFX_TRACE=1): it shows where the spike was and which pass caused it.
    trace: bool,
    pub shared: Arc<Mutex<Stats>>,
}

impl Timing {
    pub fn new(gpu: &Gpu) -> Self {
        let mut buffers = vec![];
        if gpu.device.supportsCounterSampling(MTLCounterSamplingPoint::AtStageBoundary)
            && let Some(sets) = gpu.device.counterSets()
            && let Some(set) = sets.iter().find(|s| s.name().to_string() == "timestamp")
        {
            for _ in 0..FRAMES_IN_FLIGHT {
                let d = MTLCounterSampleBufferDescriptor::new();
                d.setCounterSet(Some(&set));
                unsafe { d.setSampleCount(PASSES * MARKS) };
                d.setStorageMode(MTLStorageMode::Shared);
                if let Ok(b) = gpu.device.newCounterSampleBufferWithDescriptor_error(&d) {
                    buffers.push(Arc::new(Slot(b)));
                }
            }
        }
        if buffers.len() < FRAMES_IN_FLIGHT {
            buffers.clear();
        }
        Self { buffers, trace: std::env::var_os("GFX_TRACE").is_some(), shared: Default::default() }
    }

    pub fn render(&self, d: &MTLRenderPassDescriptor, frame: usize, p: Pass) {
        let Some(b) = self.buffers.get(frame % FRAMES_IN_FLIGHT) else { return };
        let i = p as usize * MARKS;
        unsafe {
            let a = d.sampleBufferAttachments().objectAtIndexedSubscript(0);
            a.setSampleBuffer(Some(&b.0));
            a.setStartOfVertexSampleIndex(i);
            a.setEndOfVertexSampleIndex(i + 1);
            a.setStartOfFragmentSampleIndex(i + 2);
            a.setEndOfFragmentSampleIndex(i + 3);
        }
    }
    pub fn compute(&self, d: &MTLComputePassDescriptor, frame: usize, p: Pass) {
        let Some(b) = self.buffers.get(frame % FRAMES_IN_FLIGHT) else { return };
        let i = p as usize * MARKS;
        unsafe {
            let a = d.sampleBufferAttachments().objectAtIndexedSubscript(0);
            a.setSampleBuffer(Some(&b.0));
            a.setStartOfEncoderSampleIndex(i);
            a.setEndOfEncoderSampleIndex(i + 3);
        }
    }

    /// Read the marks once the command buffer finishes. `used` are the passes of this frame.
    pub fn finish(&self, cb: &CommandBuffer, frame: usize, used: [bool; PASSES], info: Stats, z: f32) {
        let trace = self.trace;
        let shared = self.shared.clone();
        let slot = self.buffers.get(frame % FRAMES_IN_FLIGHT).cloned();
        let block = RcBlock::new(move |cb: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
            let cb = unsafe { cb.as_ref() };
            let mut s = info;
            s.gpu_ms = ((cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0) as f32;
            if let Some(slot) = &slot
                && let Some(data) = unsafe { slot.0.resolveCounterRange(range(0, PASSES * MARKS)) }
            {
                let bytes = unsafe { data.as_bytes_unchecked() };
                let t: [u64; PASSES * MARKS] = std::array::from_fn(|i| bytes.get(i * 8..i * 8 + 8).map_or(0, |b| u64::from_le_bytes(b.try_into().unwrap())));
                let ms = |a: u64, b: u64| if a == u64::MAX || b == u64::MAX || a == 0 || b < a { 0.0 } else { ((b - a) as f64 * 1e-6) as f32 };
                for p in 0..PASSES {
                    if used[p] {
                        // Compute passes have only a common start and end; for raster passes the fragments
                        // matter.
                        let (v0, f0, f1) = (t[p * MARKS], t[p * MARKS + 2], t[p * MARKS + 3]);
                        let raster = !matches!(p, 3 | 5 | 6);
                        s.passes[p] = if raster && f0 != 0 && f0 != u64::MAX { ms(f0, f1) + if p < 3 { ms(v0, t[p * MARKS + 1]) } else { 0.0 } } else { ms(v0, f1) };
                    }
                }
                let m = Pass::Main as usize * MARKS;
                s.main_vertex_ms = ms(t[m], t[m + 1]);
                // MetalFX opens encoders itself: its time is the gap before bloom.
                let bl = Pass::Bloom as usize * MARKS;
                if used[Pass::Taa as usize] && t[bl] != 0 {
                    s.passes[Pass::Taa as usize] = ms(t[m + 3], t[bl]);
                }
            }
            if trace {
                let p: Vec<String> = s.passes.iter().map(|v| format!("{v:.2}")).collect();
                eprintln!("T {frame} z {z:.0} gpu {:.2} v {:.2} tri {} draws {} | {}", s.gpu_ms, s.main_vertex_ms, s.triangles, s.draws, p.join(" "));
            }
            if let Ok(mut g) = shared.lock() {
                s.frames = g.frames + 1;
                *g = s;
            }
        });
        unsafe { cb.addCompletedHandler(RcBlock::as_ptr(&block)) };
    }
}
