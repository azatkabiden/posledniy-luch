//! The draw list: shapes and glyphs are put into one buffer and drawn in one call.
use crate::text::{Style, Text};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, vec2};
use gpu::{Buffer, FRAMES_IN_FLIGHT, Gpu, NSString, RenderEncoder, RenderPso, mtl::*};

/// Straight alpha, screen gamma.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub [u8; 4]);
impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 255])
    }
    pub fn alpha(self, a: f32) -> Self {
        let [r, g, b, a0] = self.0;
        Self([r, g, b, (a0 as f32 * a.clamp(0.0, 1.0) + 0.5) as u8])
    }
    pub fn mix(self, o: Self, k: f32) -> Self {
        Self(std::array::from_fn(|i| (self.0[i] as f32 + (o.0[i] as f32 - self.0[i] as f32) * k.clamp(0.0, 1.0) + 0.5) as u8))
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
    pub fn grow(&self, d: f32) -> Self {
        Self::new(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Inst {
    rect: [f32; 4],
    a: [f32; 4],
    c0: [u8; 4],
    c1: [u8; 4],
    kind: u32,
    extra: f32,
}
const GLYPH: u32 = 0;
const BOX: u32 = 1;
const SCRIM: u32 = 2;
const GLOW: u32 = 3;
const LINE: u32 = 4;
const SIDE: u32 = 5;
const MAX: usize = 4096;

/// A warm dark indigo: backings and fades lean towards it.
pub const NIGHT: Color = Color::rgb(24, 17, 34);
/// The tint of the backings and their maximum brightness (alpha, linear). At 0.11 cream text over any
/// snow gives more than 5:1, muted and amber more than 4.5:1.
const PLUM: Color = Color([74, 46, 76, 28]);
const TINT: f32 = 0.42;

pub struct Paint {
    pub text: Text,
    list: Vec<Inst>,
    /// The overall opacity and the shift of the current group.
    pub alpha: f32,
    pub offset: Vec2,
    /// Draw only the backings: this way the contrast test sees the background the text lies on.
    pub backing_only: bool,
}

impl Paint {
    pub fn new(gpu: &Gpu) -> Self {
        Self { text: Text::new(gpu), list: Vec::with_capacity(MAX), alpha: 1.0, offset: Vec2::ZERO, backing_only: false }
    }
    pub fn clear(&mut self) {
        self.list.clear();
        (self.alpha, self.offset) = (1.0, Vec2::ZERO);
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    fn push(&mut self, r: Rect, a: [f32; 4], c0: Color, c1: Color, kind: u32, extra: f32) {
        if self.list.len() < MAX && (c0.0[3] > 0 || c1.0[3] > 0) && (matches!(kind, SCRIM | SIDE) || !self.backing_only) {
            self.list.push(Inst { rect: [r.x + self.offset.x, r.y + self.offset.y, r.w, r.h], a, c0: c0.0, c1: c1.0, kind, extra });
        }
    }

    pub fn rect(&mut self, r: Rect, radius: f32, c: Color) {
        self.gradient(r, radius, c, c);
    }
    pub fn gradient(&mut self, r: Rect, radius: f32, top: Color, bottom: Color) {
        let pad = if radius > 0.0 { 1.0 } else { 0.0 };
        self.push(r.grow(pad), [radius, 0.0, pad, 0.0], top.alpha(self.alpha), bottom.alpha(self.alpha), BOX, 0.0);
    }
    pub fn border(&mut self, r: Rect, radius: f32, width: f32, c: Color) {
        let c = c.alpha(self.alpha);
        self.push(r.grow(1.0), [radius, 0.0, 1.0, width], c, c, BOX, 0.0);
    }
    pub fn shadow(&mut self, r: Rect, radius: f32, blur: f32, c: Color) {
        let c = c.alpha(self.alpha);
        self.push(r.grow(blur), [radius + blur * 0.5, blur, blur, 0.0], c, c, BOX, 0.0);
    }
    /// A soft backing: inside `r` the brightness of the background is limited, past the edge it fades
    /// out over the distance `soft`.
    pub fn scrim(&mut self, r: Rect, radius: f32, soft: f32, strength: f32) {
        let k = strength * self.alpha;
        if k > 0.002 {
            self.push(r.grow(soft), [radius, soft, soft, k], PLUM, PLUM, SCRIM, TINT);
        }
    }
    /// The same backing in its own colour: the edge of a chase.
    pub fn shade(&mut self, r: Rect, radius: f32, soft: f32, c: Color, strength: f32) {
        let k = strength * self.alpha;
        if k > 0.002 {
            self.push(r.grow(soft), [radius, soft, soft, k], c, c, SCRIM, TINT);
        }
    }
    /// A penumbra from the left edge at full height: dense up to `solid`, then fading out over
    /// `soft`.
    pub fn side_scrim(&mut self, size: Vec2, solid: f32, soft: f32, strength: f32) {
        let k = strength * self.alpha;
        if k > 0.002 {
            let o = std::mem::take(&mut self.offset);
            self.push(Rect::new(0.0, 0.0, (solid + soft).min(size.x), size.y), [solid, soft, 0.0, k], PLUM, PLUM, SIDE, TINT);
            self.offset = o;
        }
    }
    pub fn glow(&mut self, at: Vec2, radius: f32, c: Color) {
        let c = c.alpha(self.alpha);
        self.push(Rect::new(at.x - radius, at.y - radius, 2.0 * radius, 2.0 * radius), [0.0; 4], c, c, GLOW, 0.0);
    }
    pub fn dot(&mut self, at: Vec2, radius: f32, c: Color) {
        self.rect(Rect::new(at.x - radius, at.y - radius, 2.0 * radius, 2.0 * radius), radius, c);
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, width: f32, c: Color) {
        let (lo, hi, pad) = (a.min(b), a.max(b), width * 0.5 + 1.0);
        let o = self.offset;
        let r = Rect::new(lo.x - pad, lo.y - pad, hi.x - lo.x + 2.0 * pad, hi.y - lo.y + 2.0 * pad);
        let c = c.alpha(self.alpha);
        self.push(r, [a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y], c, c, LINE, width);
    }
    /// A sagging wire of short segments. Returns the point on it at the share `t`.
    pub fn cord(&mut self, a: Vec2, b: Vec2, sag: f32, width: f32, c: Color) {
        let mut p = a;
        const N: usize = 24;
        for i in 1..=N {
            let q = cord_at(a, b, sag, i as f32 / N as f32);
            self.line(p, q, width, c);
            p = q;
        }
    }

    /// A string from a point on the baseline. Returns the width.
    pub fn text(&mut self, s: &str, at: Vec2, style: Style, c: Color) -> f32 {
        let c = c.alpha(self.alpha);
        let n = self.text.shape(s, style).glyphs.len();
        let y = (at.y + self.offset.y).round() - self.offset.y;
        for i in 0..n {
            let g = self.text.shape(s, style).glyphs[i];
            let (slot, px) = self.text.slot(g, at.x + self.offset.x + g.x);
            if let Some(s) = slot {
                let [u, v, w, h] = s.uv.map(|v| v as f32);
                self.push(Rect::new(px - self.offset.x + s.dx, y + g.y.round() + s.dy, w, h), [u, v, 0.0, 0.0], c, c, GLYPH, 0.0);
            }
        }
        self.text.width(s, style)
    }
    /// A string with a thin shadow of its own instead of a backing: the same letters in ink along two
    /// circles around the place. No blur and no separate shader. `v` is the unit of on-the-way captions.
    /// Returns the width.
    pub fn inked(&mut self, s: &str, at: Vec2, style: Style, c: Color, ink: Color, v: f32) -> f32 {
        self.shade_text(s, at, style, ink, v);
        self.text(s, at, style, c)
    }
    /// Only the shadow of this line.
    pub fn shade_text(&mut self, s: &str, at: Vec2, style: Style, ink: Color, v: f32) {
        let y = at.y + self.offset.y;
        // The shadow is the backing of this string: the contrast measurement must see it.
        let backing = std::mem::take(&mut self.backing_only);
        for i in 0..self.text.shape(s, style).glyphs.len() {
            let g = self.text.shape(s, style).glyphs[i];
            for (r, a) in [(2.7 * v, 0.18), (1.1 * v, 0.42)] {
                let ink = ink.alpha(a * self.alpha);
                for k in 0..8 {
                    let d = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * r;
                    let (slot, px) = self.text.slot(g, at.x + self.offset.x + g.x + d.x);
                    if let Some(s) = slot {
                        let [u, v, w, h] = s.uv.map(|v| v as f32);
                        let y = (y + d.y).round() - self.offset.y;
                        self.push(Rect::new(px - self.offset.x + s.dx, y + g.y.round() + s.dy, w, h), [u, v, 0.0, 0.0], ink, ink, GLYPH, 0.0);
                    }
                }
            }
        }
        self.backing_only = backing;
    }
    pub fn text_centered(&mut self, s: &str, center_x: f32, baseline: f32, style: Style, c: Color) {
        let w = self.text.width(s, style);
        self.text(s, vec2(center_x - w * 0.5, baseline), style, c);
    }
}

pub fn cord_at(a: Vec2, b: Vec2, sag: f32, t: f32) -> Vec2 {
    a.lerp(b, t) + vec2(0.0, 4.0 * sag * t * (1.0 - t))
}

/// The pipeline and the buffers. Separate from the list so that the list can be built and checked
/// on its own.
pub struct Pass {
    /// Metal draws everything in one call: the shader itself sees the colour underneath. The other
    /// engines split the list into pieces: shapes, glow, backings.
    pso: Vec<RenderPso>,
    buffers: [Buffer; FRAMES_IN_FLIGHT],
    index: usize,
}
impl Pass {
    pub fn new(gpu: &Gpu) -> Self {
        let lib = gpu.library("ui.metal", include_str!("../shaders/ui.metal"));
        let make = |fs: &str, blend: Option<MTLBlendFactor>| {
            let d = MTLRenderPipelineDescriptor::new();
            d.setLabel(Some(&NSString::from_str("ui")));
            d.setVertexFunction(Some(&gpu.function(&lib, "ui_vs")));
            d.setFragmentFunction(Some(&gpu.function(&lib, fs)));
            let c = unsafe { d.colorAttachments().objectAtIndexedSubscript(0) };
            c.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
            if let Some(under) = blend {
                c.setBlendingEnabled(true);
                c.setSourceRGBBlendFactor(MTLBlendFactor::One);
                c.setDestinationRGBBlendFactor(under);
                c.setSourceAlphaBlendFactor(MTLBlendFactor::Zero);
                c.setDestinationAlphaBlendFactor(MTLBlendFactor::One);
            }
            gpu.render_pipeline(&d)
        };
        let pso = if cfg!(metal) {
            vec![make("ui_fs", None)]
        } else {
            vec![make("ui_shape_fs", Some(MTLBlendFactor::OneMinusSourceAlpha)), make("ui_glow_fs", Some(MTLBlendFactor::OneMinusSourceColor)), make("ui_scrim_fs", None)]
        };
        Self { pso, buffers: std::array::from_fn(|_| gpu.empty_buffer(MAX * size_of::<Inst>())), index: 0 }
    }
    pub fn draw(&mut self, paint: &Paint, enc: &RenderEncoder, size: Vec2) {
        if paint.list.is_empty() {
            return;
        }
        self.index = (self.index + 1) % FRAMES_IN_FLIGHT;
        let b = &self.buffers[self.index];
        gpu::write(b, 0, &paint.list);
        enc.setRenderPipelineState(&self.pso[0]);
        enc.setCullMode(MTLCullMode::None);
        unsafe {
            enc.setVertexBuffer_offset_atIndex(Some(b), 0, 0);
            enc.setVertexBytes_length_atIndex(std::ptr::NonNull::from(&size).cast(), size_of::<Vec2>(), 1);
            enc.setFragmentBuffer_offset_atIndex(Some(b), 0, 0);
            enc.setFragmentTexture_atIndex(Some(&paint.text.atlas), 0);
        }
        let draw = |first: usize, n: usize| unsafe { enc.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(MTLPrimitiveType::TriangleStrip, 0, 4, n, first) };
        if self.pso.len() == 1 {
            return draw(0, paint.list.len());
        }
        let part = |i: &Inst| match i.kind {
            GLOW => 1,
            SCRIM | SIDE => 2,
            _ => 0,
        };
        let mut first = 0;
        // Backings may lie on top of each other, so each goes separately and sees everything below
        // it.
        for run in paint.list.chunk_by(|a, b| part(a) == part(b) && part(a) != 2) {
            enc.setRenderPipelineState(&self.pso[part(&run[0])]);
            draw(first, run.len());
            first += run.len();
        }
    }
}
