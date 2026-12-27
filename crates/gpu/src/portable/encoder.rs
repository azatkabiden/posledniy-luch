//! Command buffer and encoders. Bindings are remembered as in Metal and turn into a wgpu group when drawing.
//! A pass is recorded as a list and executed in `endEncoding`: only then is it clear which parts to split it
//! into.
use super::{
    Buffer, ComputePso, Core, DepthState, RenderPso, Retained, Texture,
    bind::{FRAGMENT, Kind, Slot},
    core::Timer,
    desc::*,
    format::*,
    pipeline::{Layout, State},
};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    ops::Range,
    ptr::NonNull,
    sync::Arc,
    time::Instant,
};

const CHUNK: usize = 1 << 20;
const ALIGN: usize = 256;

type Done = Box<dyn Fn(f32) + Send>;

/// A chunk on the GPU and its draft in memory: reused together.
pub(super) type Chunk = (wgpu::Buffer, Vec<u8>);

/// Small frame data: gathered in memory and sent to the GPU as one chunk before submission.
struct Arena {
    full: Vec<Chunk>,
    buf: Option<wgpu::Buffer>,
    data: Vec<u8>,
}

pub struct CommandBuffer {
    core: Arc<Core>,
    enc: RefCell<Option<wgpu::CommandEncoder>>,
    arena: RefCell<Arena>,
    done: RefCell<Vec<Done>>,
    timer: RefCell<Option<Timer>>,
    /// The start of the frame is already marked by the first pass.
    begun: Cell<bool>,
    sent: RefCell<Option<wgpu::SubmissionIndex>>,
}
impl CommandBuffer {
    pub(super) fn new(core: Arc<Core>) -> Self {
        let enc = core.device.create_command_encoder(&Default::default());
        let core_timer = core.pass_marks().then(|| core.timer());
        Self { core, enc: RefCell::new(Some(enc)), arena: RefCell::new(Arena { full: vec![], buf: None, data: vec![] }), done: Default::default(), timer: RefCell::new(core_timer), begun: Default::default(), sent: Default::default() }
    }
    fn with<R>(&self, f: impl FnOnce(&mut wgpu::CommandEncoder) -> R) -> R {
        f(self.enc.borrow_mut().as_mut().expect("the command buffer has already been submitted"))
    }
    pub(super) fn on_done(&self, f: Done) {
        let mut done = self.done.borrow_mut();
        if done.is_empty() && self.core.features.contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            let (d, t) = (&self.core.device, self.core.timer());
            // The handler is set after the frame is recorded, so its start is measured by a separate short
            // buffer in front of it.
            let mut e = d.create_command_encoder(&Default::default());
            e.write_timestamp(&t.set, 0);
            self.core.queue.submit([e.finish()]);
            *self.timer.borrow_mut() = Some(t);
        }
        done.push(f);
    }
    /// Mark numbers of the next pass: only the first writes the start, each one writes the end, and the last
    /// one stays.
    fn mark(&self) -> Option<(wgpu::QuerySet, Option<u32>)> {
        if !self.core.pass_marks() {
            return None;
        }
        let set = self.timer.borrow().as_ref()?.set.clone();
        Some((set, (!self.begun.replace(true)).then_some(0)))
    }
    /// Put data into a chunk. Returns the offset in the current buffer.
    fn bytes(&self, b: &[u8]) -> (wgpu::Buffer, u64) {
        let mut a = self.arena.borrow_mut();
        let need = b.len().max(1).next_multiple_of(ALIGN);
        assert!(need <= CHUNK, "too much data for setBytes");
        if a.buf.is_none() || a.data.len() + need > CHUNK {
            if let Some(old) = a.buf.take() {
                let data = std::mem::take(&mut a.data);
                a.full.push((old, data));
            }
            let (fresh, data) = self.core.chunks.lock().unwrap().pop().unwrap_or_else(|| {
                let b = self.core.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("frame data"),
                    size: CHUNK as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                (b, vec![])
            });
            (a.buf, a.data) = (Some(fresh), data);
        }
        let at = a.data.len();
        a.data.extend_from_slice(b);
        a.data.resize(at + need, 0);
        (a.buf.clone().unwrap(), at as u64)
    }

    pub fn commit(&self) {
        let core = &self.core;
        let mut enc = self.enc.borrow_mut().take().expect("the command buffer has already been submitted");
        let mut timer = self.timer.borrow_mut().take();
        let passes = core.pass_marks();
        if passes && (!self.begun.get() || self.done.borrow().is_empty()) {
            // There were no passes, or nobody needs the time.
            core.timers.lock().unwrap().extend(timer.take());
        }
        if let Some(t) = &timer {
            if !passes {
                enc.write_timestamp(&t.set, 1);
            }
            enc.resolve_query_set(&t.set, 0..2, &t.resolve, 0);
            enc.copy_buffer_to_buffer(&t.resolve, 0, &t.read, 0, 16);
        }
        {
            let mut a = self.arena.borrow_mut();
            let last = a.buf.take().map(|b| (b, std::mem::take(&mut a.data)));
            a.full.extend(last);
            for (b, data) in &mut a.full {
                core.queue.write_buffer(b, 0, data);
                data.clear();
            }
            *self.sent.borrow_mut() = core.queue.submit([enc.finish()]);
            // A buffer write joins the same queue, so the chunk is free right after submission.
            core.chunks.lock().unwrap().append(&mut a.full);
        }
        let done = std::mem::take(&mut *self.done.borrow_mut());
        if done.is_empty() {
            return;
        }
        let ends = core.groups.lock().map(|mut g| g.sweep()).is_ok();
        debug_assert!(ends);
        if let Some(t) = timer {
            let (c, period) = (core.clone(), core.queue.get_timestamp_period());
            // If the GPU fails, the answer comes straight from here, so no locks.
            let read = t.read.clone();
            read.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let mut ms = 0.0;
                if r.is_ok() {
                    if let Ok(v) = t.read.slice(..).get_mapped_range() {
                        let at = |i: usize| u64::from_le_bytes(v[i..i + 8].try_into().unwrap());
                        ms = at(8).saturating_sub(at(0)) as f32 * period * 1e-6;
                    }
                    t.read.unmap();
                    c.timers.lock().unwrap().push(t);
                }
                done.iter().for_each(|f| f(ms));
            });
        } else {
            let began = Instant::now();
            core.queue.on_submitted_work_done(move || {
                let ms = began.elapsed().as_secs_f32() * 1e3;
                done.iter().for_each(|f| f(ms));
            });
        }
        let _ = core.device.poll(wgpu::PollType::Poll);
    }
    pub(super) fn copy_to_screen(&self, from: &Texture, to: &wgpu::TextureView, f: wgpu::TextureFormat) {
        self.with(|e| self.core.blit.copy(&self.core.device, e, &from.view, to, f));
    }
    pub fn waitUntilCompleted(&self) {
        let i = self.sent.borrow_mut().take();
        self.core.device.poll(wgpu::PollType::Wait { submission_index: i, timeout: None }).expect("the GPU did not respond");
    }

    pub fn renderCommandEncoderWithDescriptor(&self, d: &MTLRenderPassDescriptor) -> Option<RenderEncoder<'_>> {
        let part = |a: &Attachment| {
            a.texture.borrow().clone().map(|t| Part {
                view: t.target(a.slice.get()),
                resolve: a.resolve.borrow().as_ref().map(|r| r.target(a.resolve_slice.get())),
                clear: a.load.get() != MTLLoadAction::Load,
                color: a.color.get(),
                depth: a.depth.get(),
                texture: t,
            })
        };
        let colors: Vec<Part> = d.colors.0.iter().map_while(|a| part(a)).collect();
        let depth = part(&d.depth);
        let first = colors.first().or(depth.as_ref()).expect("a pass without attachments");
        let (w, h) = (first.texture.width(), first.texture.height());
        Some(RenderEncoder {
            cb: self,
            colors,
            depth,
            table: Default::default(),
            state: Cell::new(State::default()),
            pso: Default::default(),
            view: Cell::new(MTLViewport { originX: 0.0, originY: 0.0, width: w as f64, height: h as f64, znear: 0.0, zfar: 1.0 }),
            scissor: Cell::new(None),
            draws: RefCell::new(self.core.draws.lock().unwrap().pop().unwrap_or_default()),
        })
    }
    pub fn computeCommandEncoder(&self) -> Option<ComputeEncoder<'_>> {
        Some(ComputeEncoder { cb: self, table: Default::default(), pso: Default::default(), ops: Default::default(), old: Default::default() })
    }
    pub fn computeCommandEncoderWithDescriptor(&self, _: &MTLComputePassDescriptor) -> Option<ComputeEncoder<'_>> {
        self.computeCommandEncoder()
    }
    pub fn blitCommandEncoder(&self) -> Option<BlitEncoder<'_>> {
        Some(BlitEncoder(self))
    }
}
impl super::core::Groups {
    /// Forget groups that have not been used for a long time: they hold the textures of past levels.
    fn sweep(&mut self) {
        self.frame += 1;
        if self.frame % 64 == 0 {
            let now = self.frame;
            self.map.retain(|_, v| now - v.1 < 128);
        }
    }
}

#[derive(Clone)]
enum Bound {
    Buffer(Buffer, u64),
    /// A chunk of frame data and the offset in it.
    Bytes(wgpu::Buffer, u64, u64),
}
/// Current bindings: [vertices or compute, fragments].
#[derive(Default)]
struct Table {
    buffers: [[Option<Bound>; 16]; 2],
    textures: [[Option<Texture>; 32]; 2],
}
struct Extra<'a> {
    fetch: &'a [Option<Texture>; 3],
    old: Option<&'a Texture>,
    grid: Option<(wgpu::Buffer, u64)>,
}

/// Uniform buffer offsets right in the call: a frame has hundreds of them, and the heap is no use here.
#[derive(Clone, Copy, PartialEq, Default)]
struct Offsets {
    all: [u32; 12],
    n: usize,
}
impl Offsets {
    fn push(&mut self, v: u64) {
        self.all[self.n] = v as u32;
        self.n += 1;
    }
}
impl std::ops::Deref for Offsets {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.all[..self.n]
    }
}

fn group(core: &Core, l: &Layout, t: &Table, x: &Extra) -> (wgpu::BindGroup, Offsets) {
    let mut g = core.groups.lock().unwrap();
    let super::core::Groups { map, frame, key } = &mut *g;
    let mut offsets = Offsets::default();
    key.clear();
    key.push(l.id);
    let bound = |i: usize, stage: usize| t.buffers[stage][i].as_ref().unwrap_or_else(|| panic!("buffer {i} is not set (stage {stage})"));
    let texture = |s: &Slot| {
        let own = match s.kind {
            Kind::Texture(i) => t.textures[s.fragment as usize][i].as_ref(),
            Kind::Fetch(i) => x.fetch[i].as_ref(),
            _ => x.old,
        };
        own.unwrap_or_else(|| {
            let b = core.blank.get().unwrap();
            match s.entry.ty {
                wgpu::BindingType::Texture { view_dimension: wgpu::TextureViewDimension::D3, .. } => &b[2],
                wgpu::BindingType::Texture { view_dimension: wgpu::TextureViewDimension::D2Array, .. } => &b[1],
                _ => &b[0],
            }
        })
    };
    let whole = |n: u64| std::num::NonZeroU64::new(n.next_multiple_of(16));
    for s in &l.slots {
        match s.kind {
            Kind::Buffer(i, uniform) => {
                let (at, name, size) = match bound(i, s.fragment as usize) {
                    Bound::Buffer(b, at) => (*at, b.id, None),
                    // Chunks are reused, but the buffer object stays the same: its address is the key.
                    Bound::Bytes(b, at, n) => (*at, chunk_id(b), whole(*n)),
                };
                key.push(name);
                if uniform.is_some() {
                    offsets.push(at);
                } else {
                    key.extend([at, size.map_or(0, |n| n.get())]);
                }
            }
            Kind::Grid => {
                let (b, at) = x.grid.as_ref().expect("grid size");
                key.push(chunk_id(b));
                offsets.push(*at);
            }
            Kind::Texture(_) | Kind::Old(_) | Kind::Fetch(_) => key.push(texture(s).id),
        }
    }
    let now = *frame;
    if let Some(v) = map.get_mut(&key[..]) {
        v.1 = now;
        return (v.0.clone(), offsets);
    }
    let buffer = |buffer, offset, size| wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset, size });
    let entries: Vec<_> = l
        .slots
        .iter()
        .map(|s| wgpu::BindGroupEntry {
            binding: s.entry.binding,
            resource: match s.kind {
                Kind::Buffer(i, uniform) => match (bound(i, s.fragment as usize), uniform) {
                    (Bound::Buffer(b, _), Some(_)) => buffer(&b.buf, 0, uniform),
                    (Bound::Bytes(b, ..), Some(_)) => buffer(b, 0, uniform),
                    (Bound::Buffer(b, at), None) => buffer(&b.buf, *at, None),
                    (Bound::Bytes(b, at, n), None) => buffer(b, *at, whole(*n)),
                },
                Kind::Grid => buffer(&x.grid.as_ref().expect("grid size").0, 0, std::num::NonZeroU64::new(16)),
                _ => {
                    let t = texture(s);
                    let store = matches!(s.entry.ty, wgpu::BindingType::StorageTexture { .. });
                    wgpu::BindingResource::TextureView(if store { t.store.as_ref().expect("the texture is not writable") } else { &t.view })
                }
            },
        })
        .collect();
    let b = core.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &l.group, entries: &entries });
    map.insert(key.as_slice().into(), (b.clone(), now));
    (b, offsets)
}
fn chunk_id(b: &wgpu::Buffer) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(b) | 1 << 63
}

struct Part {
    texture: Texture,
    view: wgpu::TextureView,
    resolve: Option<wgpu::TextureView>,
    clear: bool,
    color: MTLClearColor,
    depth: f64,
}
pub(super) struct Draw {
    pso: RenderPso,
    pipeline: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
    offsets: Offsets,
    view: MTLViewport,
    scissor: Option<MTLScissorRect>,
    index: Option<(Buffer, wgpu::IndexFormat)>,
    range: Range<u32>,
    instances: Range<u32>,
}

pub struct RenderEncoder<'a> {
    cb: &'a CommandBuffer,
    colors: Vec<Part>,
    depth: Option<Part>,
    table: RefCell<Table>,
    state: Cell<State>,
    pso: RefCell<Option<RenderPso>>,
    view: Cell<MTLViewport>,
    scissor: Cell<Option<MTLScissorRect>>,
    draws: RefCell<Vec<Draw>>,
}
impl RenderEncoder<'_> {
    pub fn setLabel(&self, _: Option<&str>) {}
    pub fn setViewport(&self, v: MTLViewport) {
        self.view.set(v);
    }
    pub fn setScissorRect(&self, r: MTLScissorRect) {
        self.scissor.set(Some(r));
    }
    fn change(&self, f: impl FnOnce(&mut State)) {
        let mut s = self.state.get();
        f(&mut s);
        self.state.set(s);
    }
    pub fn setFrontFacingWinding(&self, w: MTLWinding) {
        self.change(|s| s.ccw = w == MTLWinding::CounterClockwise);
    }
    pub fn setCullMode(&self, c: MTLCullMode) {
        self.change(|s| s.cull = c);
    }
    pub fn setDepthClipMode(&self, m: MTLDepthClipMode) {
        self.change(|s| s.clamp = m == MTLDepthClipMode::Clamp);
    }
    pub fn setDepthBias_slopeScale_clamp(&self, a: f32, b: f32, c: f32) {
        self.change(|s| s.bias = [a, b, c].map(f32::to_bits));
    }
    pub fn setDepthStencilState(&self, d: Option<&DepthState>) {
        self.change(|s| s.depth = d.map_or(State::default().depth, |d| **d));
    }
    pub fn setRenderPipelineState(&self, p: &RenderPso) {
        *self.pso.borrow_mut() = Some(p.clone());
    }
    fn buffer(&self, stage: usize, b: Option<&Buffer>, offset: usize, i: usize) {
        self.table.borrow_mut().buffers[stage][i] = b.map(|b| Bound::Buffer(b.clone(), offset as u64));
    }
    unsafe fn bytes(&self, stage: usize, p: NonNull<c_void>, n: usize, i: usize) {
        let (b, at) = self.cb.bytes(unsafe { std::slice::from_raw_parts(p.as_ptr() as *const u8, n) });
        self.table.borrow_mut().buffers[stage][i] = Some(Bound::Bytes(b, at, n as u64));
    }
    pub unsafe fn setVertexBuffer_offset_atIndex(&self, b: Option<&Buffer>, offset: usize, i: usize) {
        self.buffer(0, b, offset, i);
    }
    pub unsafe fn setFragmentBuffer_offset_atIndex(&self, b: Option<&Buffer>, offset: usize, i: usize) {
        self.buffer(1, b, offset, i);
    }
    /// # Safety
    /// The pointer must refer to `n` bytes.
    pub unsafe fn setVertexBytes_length_atIndex(&self, p: NonNull<c_void>, n: usize, i: usize) {
        unsafe { self.bytes(0, p, n, i) };
    }
    /// # Safety
    /// The pointer must refer to `n` bytes.
    pub unsafe fn setFragmentBytes_length_atIndex(&self, p: NonNull<c_void>, n: usize, i: usize) {
        unsafe { self.bytes(1, p, n, i) };
    }
    pub unsafe fn setVertexTexture_atIndex(&self, t: Option<&Texture>, i: usize) {
        self.table.borrow_mut().textures[0][i] = t.cloned();
    }
    pub unsafe fn setFragmentTexture_atIndex(&self, t: Option<&Texture>, i: usize) {
        self.table.borrow_mut().textures[1][i] = t.cloned();
    }

    pub unsafe fn drawPrimitives_vertexStart_vertexCount(&self, p: MTLPrimitiveType, first: usize, n: usize) {
        self.push(p, None, first..first + n, 0..1);
    }
    pub unsafe fn drawPrimitives_vertexStart_vertexCount_instanceCount(&self, p: MTLPrimitiveType, first: usize, n: usize, count: usize) {
        self.push(p, None, first..first + n, 0..count);
    }
    pub unsafe fn drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(&self, p: MTLPrimitiveType, first: usize, n: usize, count: usize, base: usize) {
        self.push(p, None, first..first + n, base..base + count);
    }
    pub unsafe fn drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(&self, p: MTLPrimitiveType, n: usize, t: MTLIndexType, b: &Buffer, offset: usize) {
        self.indexed(p, n, t, b, offset, 0..1);
    }
    pub unsafe fn drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(&self, p: MTLPrimitiveType, n: usize, t: MTLIndexType, b: &Buffer, offset: usize, count: usize) {
        self.indexed(p, n, t, b, offset, 0..count);
    }
    pub unsafe fn drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(
        &self,
        p: MTLPrimitiveType,
        n: usize,
        t: MTLIndexType,
        b: &Buffer,
        offset: usize,
        count: usize,
        vertex: isize,
        base: usize,
    ) {
        debug_assert_eq!(vertex, 0);
        self.indexed(p, n, t, b, offset, base..base + count);
    }
    fn indexed(&self, p: MTLPrimitiveType, n: usize, t: MTLIndexType, b: &Buffer, offset: usize, inst: Range<usize>) {
        let (f, size) = if t == MTLIndexType::UInt16 { (wgpu::IndexFormat::Uint16, 2) } else { (wgpu::IndexFormat::Uint32, 4) };
        self.push(p, Some((b.clone(), f)), offset / size..offset / size + n, inst);
    }
    fn push(&self, primitive: MTLPrimitiveType, index: Option<(Buffer, wgpu::IndexFormat)>, r: Range<usize>, i: Range<usize>) {
        if r.is_empty() || i.is_empty() {
            return;
        }
        let pso = self.pso.borrow().clone().expect("no pipeline is set");
        let core = &self.cb.core;
        // The shader reads the colour below it from a snapshot, but depth straight from the attachment:
        // nobody writes it later in the pass.
        let fetch = [pso.under.then(|| core.copy_of(&self.colors[0].texture)), None, self.colors.get(2).map(|c| c.texture.clone())];
        let (group, offsets) = group(core, &pso.layout, &self.table.borrow(), &Extra { fetch: &fetch, old: None, grid: None });
        self.draws.borrow_mut().push(Draw {
            pipeline: pso.variant(core, State { primitive, ..self.state.get() }),
            pso,
            group,
            offsets,
            view: self.view.get(),
            scissor: self.scissor.get(),
            index,
            range: r.start as u32..r.end as u32,
            instances: i.start as u32..i.end as u32,
        });
    }

    pub fn endEncoding(&self) {
        let mut draws = std::mem::take(&mut *self.draws.borrow_mut());
        self.cb.with(|e| {
            let mut i = 0;
            let mut first = true;
            while first || i < draws.len() {
                let late = draws.get(i).is_some_and(|d| d.pso.late);
                // A snapshot is needed if something was drawn on top since the last time.
                if let Some(d) = draws.get(i)
                    && d.pso.under
                {
                    if first {
                        self.pass(e, &[], false, true);
                        first = false;
                    }
                    let t = &self.colors[0].texture;
                    e.copy_texture_to_texture(t.tex.as_image_copy(), self.cb.core.copy_of(t).tex.as_image_copy(), t.full());
                }
                let mut j = i;
                while let Some(d) = draws.get(j) {
                    let same = d.pso.late == late;
                    let fresh = !d.pso.under || j == i || d.pso.loose && draws[j - 1].pso.loose;
                    if !same || !fresh {
                        break;
                    }
                    j += 1;
                }
                self.pass(e, &draws[i..j], late, first);
                (i, first) = (j, false);
            }
        });
        draws.clear();
        self.cb.core.draws.lock().unwrap().push(draws);
    }
    fn pass(&self, e: &mut wgpu::CommandEncoder, draws: &[Draw], late: bool, first: bool) {
        let keep = wgpu::StoreOp::Store;
        let n = if late { 2 } else { 3 };
        let colors: Vec<_> = self
            .colors
            .iter()
            .take(n)
            .map(|c| {
                let k = c.color;
                let load = if first && c.clear { wgpu::LoadOp::Clear(wgpu::Color { r: k.red, g: k.green, b: k.blue, a: k.alpha }) } else { wgpu::LoadOp::Load };
                Some(wgpu::RenderPassColorAttachment { view: &c.view, depth_slice: None, resolve_target: c.resolve.as_ref(), ops: wgpu::Operations { load, store: keep } })
            })
            .collect();
        let depth = self.depth.as_ref().map(|d| wgpu::RenderPassDepthStencilAttachment {
            view: &d.view,
            depth_ops: Some(wgpu::Operations { load: if first && d.clear { wgpu::LoadOp::Clear(d.depth as f32) } else { wgpu::LoadOp::Load }, store: keep }),
            stencil_ops: None,
        });
        let mark = self.cb.mark();
        let timestamp_writes = mark.as_ref().map(|(query_set, first)| wgpu::RenderPassTimestampWrites { query_set, beginning_of_pass_write_index: *first, end_of_pass_write_index: Some(1) });
        let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &colors, depth_stencil_attachment: depth, timestamp_writes, ..Default::default() });
        p.set_bind_group(1, &self.cb.core.samplers.1, &[]);
        let mut last: Option<&Draw> = None;
        for d in draws {
            if last.is_none_or(|l| l.pipeline != d.pipeline) {
                p.set_pipeline(&d.pipeline);
            }
            if last.is_none_or(|l| l.view != d.view) {
                let v = d.view;
                p.set_viewport(v.originX as f32, v.originY as f32, v.width as f32, v.height as f32, v.znear as f32, v.zfar as f32);
            }
            if last.is_none_or(|l| l.scissor != d.scissor)
                && let Some(s) = d.scissor
            {
                p.set_scissor_rect(s.x as u32, s.y as u32, s.width as u32, s.height as u32);
            }
            if last.is_none_or(|l| l.group != d.group || l.offsets != d.offsets) {
                p.set_bind_group(0, &d.group, &d.offsets);
            }
            if let Some((b, f)) = &d.index {
                if last.is_none_or(|l| l.index.as_ref().is_none_or(|l| l.0.id != b.id || l.1 != *f)) {
                    p.set_index_buffer(b.buf.slice(..), *f);
                }
                p.draw_indexed(d.range.clone(), 0, d.instances.clone());
            } else {
                p.draw(d.range.clone(), d.instances.clone());
            }
            last = Some(d);
        }
    }
}
impl Core {
    /// Timestamps only at pass boundaries: that is how Apple GPUs work.
    fn pass_marks(&self) -> bool {
        self.features.contains(wgpu::Features::TIMESTAMP_QUERY) && !self.features.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
    }
    fn timer(&self) -> Timer {
        let d = &self.device;
        let buffer = |usage| d.create_buffer(&wgpu::BufferDescriptor { label: Some("time"), size: 16, usage, mapped_at_creation: false });
        self.timers.lock().unwrap().pop().unwrap_or_else(|| Timer {
            set: d.create_query_set(&wgpu::QuerySetDescriptor { label: Some("time"), ty: wgpu::QueryType::Timestamp, count: 2 }),
            resolve: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
        })
    }
    /// Room for a snapshot of an attachment of the same size.
    fn copy_of(self: &Arc<Self>, t: &Texture) -> Texture {
        let (f, w, h) = (t.tex.format(), t.tex.width(), t.tex.height());
        let mut all = self.copies.lock().unwrap();
        if all.len() > 6 {
            all.clear();
        }
        all.entry((f, w, h))
            .or_insert_with(|| {
                let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("attachment snapshot"),
                    size: t.full(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: f,
                    usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                });
                Retained::new(super::TextureObj::new(self.clone(), tex, t.pixelFormat(), MTLTextureType::Type2D))
            })
            .clone()
    }
}

enum Op {
    Run { pso: ComputePso, group: wgpu::BindGroup, offsets: Offsets, count: [u32; 3] },
    Copy(Texture, Texture, Vec<[u32; 4]>),
}
pub struct ComputeEncoder<'a> {
    cb: &'a CommandBuffer,
    table: RefCell<Table>,
    pso: RefCell<Option<ComputePso>>,
    ops: RefCell<Vec<Op>>,
    old: RefCell<Option<Texture>>,
}
impl ComputeEncoder<'_> {
    pub fn setLabel(&self, _: Option<&str>) {}
    pub fn setComputePipelineState(&self, p: &ComputePso) {
        *self.pso.borrow_mut() = Some(p.clone());
    }
    pub unsafe fn setBuffer_offset_atIndex(&self, b: Option<&Buffer>, offset: usize, i: usize) {
        self.table.borrow_mut().buffers[0][i] = b.map(|b| Bound::Buffer(b.clone(), offset as u64));
    }
    /// # Safety
    /// The pointer must refer to `n` bytes.
    pub unsafe fn setBytes_length_atIndex(&self, p: NonNull<c_void>, n: usize, i: usize) {
        let (b, at) = self.cb.bytes(unsafe { std::slice::from_raw_parts(p.as_ptr() as *const u8, n) });
        self.table.borrow_mut().buffers[0][i] = Some(Bound::Bytes(b, at, n as u64));
    }
    pub unsafe fn setTexture_atIndex(&self, t: Option<&Texture>, i: usize) {
        self.table.borrow_mut().textures[0][i] = t.cloned();
    }
    /// Take a snapshot of the texture area that the next shader both reads and overwrites. The area is given
    /// in cells of the torus: start, size, side of the texture.
    pub fn snapshot(&self, t: &Texture, org: [i32; 2], size: [i32; 2], side: i32) {
        let c = self.cb.core.copy_of(t);
        let split = |a: i32, n: i32| {
            let a = a.rem_euclid(side);
            let one = n.min(side - a);
            [(a, one), (0, n - one)]
        };
        let mut rects = vec![];
        for (x, w) in split(org[0], size[0]) {
            for (y, h) in split(org[1], size[1]) {
                if w > 0 && h > 0 {
                    rects.push([x, y, w, h].map(|v| v as u32));
                }
            }
        }
        *self.old.borrow_mut() = Some(c.clone());
        self.ops.borrow_mut().push(Op::Copy(t.clone(), c, rects));
    }
    pub fn dispatchThreads_threadsPerThreadgroup(&self, n: MTLSize, _: MTLSize) {
        if n.width * n.height * n.depth == 0 {
            return;
        }
        let pso = self.pso.borrow().clone().expect("no pipeline is set");
        let n = [n.width as u32, n.height as u32, n.depth as u32];
        let grid = self.cb.bytes(bytemuck::bytes_of(&[n[0], n[1], n[2], 0]));
        let old = self.old.borrow().clone();
        let (group, offsets) = group(&self.cb.core, &pso.layout, &self.table.borrow(), &Extra { fetch: &[None, None, None], old: old.as_ref(), grid: Some(grid) });
        let count = std::array::from_fn(|i| n[i].div_ceil(pso.group[i]));
        self.ops.borrow_mut().push(Op::Run { pso, group, offsets, count });
    }
    pub fn endEncoding(&self) {
        let ops = std::mem::take(&mut *self.ops.borrow_mut());
        self.cb.with(|e| {
            let mut i = 0;
            while i < ops.len() {
                if let Op::Copy(a, b, rects) = &ops[i] {
                    for [x, y, w, h] in rects {
                        let at = |t: &'_ wgpu::Texture| wgpu::TexelCopyTextureInfo { texture: &t.clone(), mip_level: 0, origin: wgpu::Origin3d { x: *x, y: *y, z: 0 }, aspect: wgpu::TextureAspect::All }.origin;
                        let info = |t| wgpu::TexelCopyTextureInfo { texture: t, mip_level: 0, origin: at(&a.tex), aspect: wgpu::TextureAspect::All };
                        e.copy_texture_to_texture(info(&a.tex), info(&b.tex), wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 });
                    }
                    i += 1;
                    continue;
                }
                let mark = self.cb.mark();
                let timestamp_writes = mark.as_ref().map(|(query_set, first)| wgpu::ComputePassTimestampWrites { query_set, beginning_of_pass_write_index: *first, end_of_pass_write_index: Some(1) });
                let mut p = e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes });
                p.set_bind_group(1, &self.cb.core.samplers.1, &[]);
                while let Some(Op::Run { pso, group, offsets, count }) = ops.get(i) {
                    p.set_pipeline(&pso.pipeline);
                    p.set_bind_group(0, group, offsets);
                    p.dispatch_workgroups(count[0], count[1], count[2]);
                    i += 1;
                }
            }
        });
    }
}

pub struct BlitEncoder<'a>(&'a CommandBuffer);
impl BlitEncoder<'_> {
    pub fn fillBuffer_range_value(&self, b: &Buffer, r: Range<usize>, v: u8) {
        assert_eq!(v, 0);
        self.0.with(|e| e.clear_buffer(&b.buf, r.start as u64, Some((r.end - r.start) as u64)));
    }
    pub fn generateMipmapsForTexture(&self, t: &Texture) {
        self.0.with(|e| self.0.core.blit.mips(&self.0.core.device, e, t));
    }
    pub(super) fn rows(&self, a: &Texture, b: &Texture, level: usize, y: usize, rows: usize) {
        let size = wgpu::Extent3d { width: (a.width() >> level).max(1) as u32, height: rows as u32, depth_or_array_layers: 1 };
        let (mut from, mut to) = (a.tex.as_image_copy(), b.tex.as_image_copy());
        for c in [&mut from, &mut to] {
            (c.mip_level, c.origin.y) = (level as u32, y as u32);
        }
        self.0.with(|e| e.copy_texture_to_texture(from, to, size));
    }
    pub unsafe fn copyFromTexture_toTexture(&self, a: &Texture, b: &Texture) {
        self.0.with(|e| e.copy_texture_to_texture(a.tex.as_image_copy(), b.tex.as_image_copy(), a.full()));
    }
    pub fn endEncoding(&self) {}
}
const _: () = assert!(FRAGMENT == 64);
