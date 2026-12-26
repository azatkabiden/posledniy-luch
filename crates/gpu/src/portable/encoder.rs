//! Командный буфер и энкодеры. Привязки запоминаются как в Metal, а при рисовании превращаются в группу wgpu.
//! Проход записывается списком и исполняется в `endEncoding`: только тогда видно, на какие части его делить.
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
    sync::{Arc, Mutex},
    time::Instant,
};

const CHUNK: usize = 1 << 20;
const ALIGN: usize = 256;

type Done = Box<dyn Fn(f32) + Send>;

/// Мелкие данные кадра: копятся в памяти и уходят на видеокарту одним куском перед отправкой.
struct Arena {
    full: Vec<(wgpu::Buffer, Vec<u8>)>,
    buf: Option<wgpu::Buffer>,
    data: Vec<u8>,
}

pub struct CommandBuffer {
    core: Arc<Core>,
    enc: RefCell<Option<wgpu::CommandEncoder>>,
    arena: RefCell<Arena>,
    done: RefCell<Vec<Done>>,
    timer: RefCell<Option<Timer>>,
    sent: RefCell<Option<wgpu::SubmissionIndex>>,
}
impl CommandBuffer {
    pub(super) fn new(core: Arc<Core>) -> Self {
        let enc = core.device.create_command_encoder(&Default::default());
        Self { core, enc: RefCell::new(Some(enc)), arena: RefCell::new(Arena { full: vec![], buf: None, data: vec![] }), done: Default::default(), timer: Default::default(), sent: Default::default() }
    }
    fn with<R>(&self, f: impl FnOnce(&mut wgpu::CommandEncoder) -> R) -> R {
        f(self.enc.borrow_mut().as_mut().expect("командный буфер уже отправлен"))
    }
    pub(super) fn on_done(&self, f: Done) {
        let mut done = self.done.borrow_mut();
        if done.is_empty() && self.core.features.contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            let d = &self.core.device;
            let buffer = |usage| d.create_buffer(&wgpu::BufferDescriptor { label: Some("время"), size: 16, usage, mapped_at_creation: false });
            let t = self.core.timers.lock().unwrap().pop().unwrap_or_else(|| Timer {
                set: d.create_query_set(&wgpu::QuerySetDescriptor { label: Some("время"), ty: wgpu::QueryType::Timestamp, count: 2 }),
                resolve: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
                read: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
            });
            // Обработчик ставят после записи кадра, поэтому начало меряется отдельным коротким буфером перед ним.
            let mut e = d.create_command_encoder(&Default::default());
            e.write_timestamp(&t.set, 0);
            self.core.queue.submit([e.finish()]);
            *self.timer.borrow_mut() = Some(t);
        }
        done.push(f);
    }
    /// Положить данные в кусок. Возвращает смещение в текущем буфере.
    fn bytes(&self, b: &[u8]) -> (wgpu::Buffer, u64) {
        let mut a = self.arena.borrow_mut();
        let need = b.len().max(1).next_multiple_of(ALIGN);
        assert!(need <= CHUNK, "слишком много данных для setBytes");
        if a.buf.is_none() || a.data.len() + need > CHUNK {
            if let Some(old) = a.buf.take() {
                let data = std::mem::take(&mut a.data);
                a.full.push((old, data));
            }
            let fresh = self.core.chunks.lock().unwrap().pop().unwrap_or_else(|| {
                self.core.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("данные кадра"),
                    size: CHUNK as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            });
            a.buf = Some(fresh);
        }
        let at = a.data.len();
        a.data.extend_from_slice(b);
        a.data.resize(at + need, 0);
        (a.buf.clone().unwrap(), at as u64)
    }

    pub fn commit(&self) {
        let core = &self.core;
        let mut enc = self.enc.borrow_mut().take().expect("командный буфер уже отправлен");
        let timer = self.timer.borrow_mut().take();
        if let Some(t) = &timer {
            enc.write_timestamp(&t.set, 1);
            enc.resolve_query_set(&t.set, 0..2, &t.resolve, 0);
            enc.copy_buffer_to_buffer(&t.resolve, 0, &t.read, 0, 16);
        }
        {
            let mut a = self.arena.borrow_mut();
            let last = a.buf.take().map(|b| (b, std::mem::take(&mut a.data)));
            let all: Vec<_> = a.full.drain(..).chain(last).collect();
            for (b, data) in &all {
                core.queue.write_buffer(b, 0, data);
            }
            *self.sent.borrow_mut() = core.queue.submit([enc.finish()]);
            // Запись в буфер встаёт в ту же очередь, поэтому кусок свободен сразу после отправки.
            core.chunks.lock().unwrap().extend(all.into_iter().map(|a| a.0));
        }
        let done = std::mem::take(&mut *self.done.borrow_mut());
        if done.is_empty() {
            return;
        }
        let ends = core.groups.lock().map(|mut g| g.sweep()).is_ok();
        debug_assert!(ends);
        if let Some(t) = timer {
            let (c, period) = (core.clone(), core.queue.get_timestamp_period());
            let slot = Arc::new(Mutex::new(Some(t)));
            let keep = slot.clone();
            let g = slot.lock().unwrap();
            g.as_ref().unwrap().read.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let t = keep.lock().unwrap().take().unwrap();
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
        self.core.device.poll(wgpu::PollType::Wait { submission_index: i, timeout: None }).expect("видеокарта не ответила");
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
        let first = colors.first().or(depth.as_ref()).expect("проход без вложений");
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
            draws: Default::default(),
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
    /// Забыть группы, которыми давно не пользовались: они держат текстуры прошлых уровней.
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
    /// Кусок данных кадра и смещение в нём.
    Bytes(wgpu::Buffer, u64, u64),
}
/// Текущие привязки: [вершины или вычисления, фрагменты].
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

fn group(core: &Core, l: &Layout, t: &Table, x: &Extra) -> (wgpu::BindGroup, Vec<u32>) {
    let mut key = Vec::with_capacity(l.slots.len() * 2 + 1);
    let mut offsets = vec![];
    key.push(l.id);
    let blank = |s: &Slot| {
        let b = core.blank.get().unwrap();
        match s.entry.ty {
            wgpu::BindingType::Texture { view_dimension: wgpu::TextureViewDimension::D3, .. } => b[2].clone(),
            wgpu::BindingType::Texture { view_dimension: wgpu::TextureViewDimension::D2Array, .. } => b[1].clone(),
            _ => b[0].clone(),
        }
    };
    enum Res {
        Buf(wgpu::Buffer, u64, Option<std::num::NonZeroU64>),
        Tex(Texture, bool),
    }
    let mut res = Vec::with_capacity(l.slots.len());
    for s in &l.slots {
        let stage = s.fragment as usize;
        res.push(match s.kind {
            Kind::Buffer(i, uniform) => {
                let b = t.buffers[stage][i].as_ref().unwrap_or_else(|| panic!("не задан буфер {i} (этап {stage})"));
                let (buf, at, name, size) = match b {
                    Bound::Buffer(b, at) => (b.buf.clone(), *at, b.id, None),
                    // Куски переиспользуются, но сам объект буфера один и тот же: его адрес и есть имя.
                    Bound::Bytes(b, at, n) => (b.clone(), *at, chunk_id(b), std::num::NonZeroU64::new(n.next_multiple_of(16))),
                };
                key.push(name);
                if let Some(n) = uniform {
                    offsets.push(at as u32);
                    Res::Buf(buf, 0, Some(n))
                } else {
                    key.extend([at, size.map_or(0, |n| n.get())]);
                    Res::Buf(buf, at, size)
                }
            }
            Kind::Grid => {
                let (b, at) = x.grid.clone().expect("размер сетки");
                key.push(chunk_id(&b));
                offsets.push(at as u32);
                Res::Buf(b, 0, std::num::NonZeroU64::new(16))
            }
            Kind::Texture(_) | Kind::Old(_) | Kind::Fetch(_) => {
                let tex = match s.kind {
                    Kind::Texture(i) => t.textures[stage][i].clone(),
                    Kind::Fetch(i) => x.fetch[i].clone(),
                    _ => x.old.cloned(),
                };
                let tex = tex.unwrap_or_else(|| blank(s));
                let store = matches!(s.entry.ty, wgpu::BindingType::StorageTexture { .. });
                key.push(tex.id);
                Res::Tex(tex, store)
            }
        });
    }
    let mut g = core.groups.lock().unwrap();
    let now = g.frame;
    if let Some(v) = g.map.get_mut(&key[..]) {
        v.1 = now;
        return (v.0.clone(), offsets);
    }
    let entries: Vec<_> = l
        .slots
        .iter()
        .zip(&res)
        .map(|(s, r)| wgpu::BindGroupEntry {
            binding: s.entry.binding,
            resource: match r {
                Res::Buf(b, offset, size) => wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: b, offset: *offset, size: *size }),
                Res::Tex(t, true) => wgpu::BindingResource::TextureView(t.store.as_ref().expect("в текстуру нельзя писать")),
                Res::Tex(t, false) => wgpu::BindingResource::TextureView(&t.view),
            },
        })
        .collect();
    let b = core.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &l.group, entries: &entries });
    g.map.insert(key.into(), (b.clone(), now));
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
struct Draw {
    pso: RenderPso,
    pipeline: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
    offsets: Vec<u32>,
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
    /// По указателю лежит `n` байт.
    pub unsafe fn setVertexBytes_length_atIndex(&self, p: NonNull<c_void>, n: usize, i: usize) {
        unsafe { self.bytes(0, p, n, i) };
    }
    /// # Safety
    /// По указателю лежит `n` байт.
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
        let pso = self.pso.borrow().clone().expect("не задан конвейер");
        let core = &self.cb.core;
        // Под собой шейдер читает снимок цвета, а глубину прямо из вложения: дальше в проходе её никто не пишет.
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
        let draws = std::mem::take(&mut *self.draws.borrow_mut());
        self.cb.with(|e| {
            let mut i = 0;
            let mut first = true;
            while first || i < draws.len() {
                let late = draws.get(i).is_some_and(|d| d.pso.late);
                // Снимок нужен, если с прошлого раза поверх что-то нарисовали.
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
        let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &colors, depth_stencil_attachment: depth, ..Default::default() });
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
    /// Место под снимок вложения такого же размера.
    fn copy_of(self: &Arc<Self>, t: &Texture) -> Texture {
        let (f, w, h) = (t.tex.format(), t.tex.width(), t.tex.height());
        let mut all = self.copies.lock().unwrap();
        if all.len() > 6 {
            all.clear();
        }
        all.entry((f, w, h))
            .or_insert_with(|| {
                let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("снимок вложения"),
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
    Run { pso: ComputePso, group: wgpu::BindGroup, offsets: Vec<u32>, count: [u32; 3] },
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
    /// По указателю лежит `n` байт.
    pub unsafe fn setBytes_length_atIndex(&self, p: NonNull<c_void>, n: usize, i: usize) {
        let (b, at) = self.cb.bytes(unsafe { std::slice::from_raw_parts(p.as_ptr() as *const u8, n) });
        self.table.borrow_mut().buffers[0][i] = Some(Bound::Bytes(b, at, n as u64));
    }
    pub unsafe fn setTexture_atIndex(&self, t: Option<&Texture>, i: usize) {
        self.table.borrow_mut().textures[0][i] = t.cloned();
    }
    /// Снять участок текстуры, которую следующий шейдер и читает, и переписывает. Участок задан в клетках тора:
    /// начало, размер, сторона текстуры.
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
        let pso = self.pso.borrow().clone().expect("не задан конвейер");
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
                let mut p = e.begin_compute_pass(&Default::default());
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
    pub unsafe fn copyFromTexture_toTexture(&self, a: &Texture, b: &Texture) {
        self.0.with(|e| e.copy_texture_to_texture(a.tex.as_image_copy(), b.tex.as_image_copy(), a.full()));
    }
    pub fn endEncoding(&self) {}
}
const _: () = assert!(FRAGMENT == 64);
