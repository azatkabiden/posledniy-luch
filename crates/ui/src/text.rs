//! Text: line setting (kerning, Cyrillic, tracking) and the glyph atlas. On a Mac the system
//! provides the letters, other computers use bundled fonts so that the game looks the same
//! everywhere.
//!
//! A glyph is drawn into the atlas at exactly the size and subpixel shift it will have on the screen,
//! so the text is sharp without MSDF and without rescaling.
use gpu::{Gpu, Texture, mtl::*};
use std::{collections::HashMap, ptr::NonNull};

#[cfg(metal)]
#[path = "text/coretext.rs"]
mod engine;
#[cfg(not(metal))]
#[path = "text/files.rs"]
mod engine;
use engine::Engine;

/// The faces of the interface. A serif for names, a sans for everything that is clicked or read at
/// a glance.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    Title,
    Serif,
    Text,
    Strong,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    pub face: Face,
    /// The font size in screen pixels.
    pub px: f32,
    /// Tracking in shares of the font size.
    pub tracking: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Placed {
    font: u16,
    glyph: u16,
    /// From the start of the line, pixels, Y down from the baseline.
    pub x: f32,
    pub y: f32,
}
pub struct Shaped {
    pub glyphs: Vec<Placed>,
    pub width: f32,
}

/// The glyph's place in the atlas and the shift of its top left corner from the point on the
/// baseline.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub uv: [u16; 4],
    pub dx: f32,
    pub dy: f32,
}

pub const ATLAS: usize = 2048;
/// Fractions of a pixel are not visible on large letters, but they eat room in the atlas.
const SUBPIXEL_LIMIT: f32 = 60.0;

pub struct Text {
    device: Gpu,
    pub atlas: Texture,
    shelf: Shelf,
    engine: Engine,
    lines: HashMap<u64, Shaped>,
    slots: HashMap<(u16, u16, u8), Option<Slot>>,
    scratch: Vec<u8>,
    /// Grows when the atlas is started again: glyphs gathered before that point into the old one.
    pub generation: u32,
}

#[derive(Default)]
struct Shelf {
    x: usize,
    y: usize,
    h: usize,
}
impl Shelf {
    fn place(&mut self, w: usize, h: usize) -> Option<(usize, usize)> {
        if self.x + w > ATLAS {
            (self.x, self.y, self.h) = (0, self.y + self.h, 0);
        }
        if w > ATLAS || self.y + h > ATLAS {
            return None;
        }
        let at = (self.x, self.y);
        self.x += w;
        self.h = self.h.max(h);
        Some(at)
    }
}

fn atlas(gpu: &Gpu) -> Texture {
    gpu.texture(MTLPixelFormat::R8Unorm, ATLAS, ATLAS, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false)
}

impl Text {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            device: gpu.clone(),
            atlas: atlas(gpu),
            shelf: Shelf::default(),
            engine: Engine::default(),
            lines: HashMap::with_capacity(256),
            slots: HashMap::with_capacity(1024),
            scratch: Vec::new(),
            generation: 0,
        }
    }

    /// Forgets everything drawn: the window size has changed and the old font sizes are no longer
    /// needed. The atlas is created anew because frames in flight may still be reading the previous
    /// one.
    pub fn reset(&mut self) {
        self.atlas = atlas(&self.device);
        self.shelf = Shelf::default();
        self.engine.reset();
        self.lines.clear();
        self.slots.clear();
    }

    /// To be called between runs: the cache has room for the whole next one and will neither grow nor clear in the
    /// middle of it.
    pub fn tidy(&mut self) {
        if self.lines.len() > 500 {
            self.lines.clear();
        }
        self.lines.reserve(500);
        self.slots.reserve(1000);
    }

    /// Sets a line (from the cache if it has come up before).
    pub fn shape(&mut self, text: &str, style: Style) -> &Shaped {
        let key = key(text, style);
        if !self.lines.contains_key(&key) {
            // Lines with changing content are rare, but they must not pile up forever.
            if self.lines.len() > 1000 {
                self.lines.clear();
            }
            let line = self.engine.shape(text, style);
            self.lines.insert(key, line);
        }
        &self.lines[&key]
    }
    pub fn width(&mut self, text: &str, style: Style) -> f32 {
        self.shape(text, style).width
    }

    /// Draws all glyphs of a line in advance, in all subpixel positions.
    pub fn warm(&mut self, text: &str, style: Style) {
        for i in 0..self.shape(text, style).glyphs.len() {
            let g = self.shape(text, style).glyphs[i];
            for k in 0..4 {
                self.slot(g, k as f32 * 0.25);
            }
        }
    }

    /// The glyph's place in the atlas; `None` for spaces. The second value is the whole pixel the glyph
    /// is snapped to.
    pub fn slot(&mut self, g: Placed, x: f32) -> (Option<Slot>, f32) {
        let size = self.engine.size(g.font);
        let steps = if size > SUBPIXEL_LIMIT { 1.0 } else { 4.0 };
        let q = (x * steps).round() / steps;
        let sub = ((q - q.floor()) * 4.0) as u8;
        if let Some(s) = self.slots.get(&(g.font, g.glyph, sub)) {
            return (*s, q.floor());
        }
        let s = self.rasterize(g, sub);
        self.slots.insert((g.font, g.glyph, sub), s);
        (s, q.floor())
    }

    fn rasterize(&mut self, g: Placed, sub: u8) -> Option<Slot> {
        let ([dx, dy], [w, h]) = self.engine.draw(g, sub, &mut self.scratch)?;
        let Some((ax, ay)) = self.shelf.place(w + 1, h + 1) else {
            // The atlas is full (many different font sizes): start again, the lines will be redrawn by a
            // second pass.
            self.atlas = atlas(&self.device);
            self.shelf = Shelf::default();
            self.slots.clear();
            self.generation += 1;
            return None;
        };
        let region = MTLRegion { origin: MTLOrigin { x: ax, y: ay, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } };
        unsafe {
            self.atlas.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region, 0, NonNull::new(self.scratch.as_mut_ptr().cast()).unwrap(), w);
        }
        Some(Slot { uv: [ax as u16, ay as u16, w as u16, h as u16], dx, dy })
    }
}

/// FNV-1a: a cache key without allocating memory.
fn key(text: &str, s: Style) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |b: u8| h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    text.bytes().for_each(&mut eat);
    eat(0xff);
    eat(s.face as u8);
    s.px.to_le_bytes().into_iter().chain(s.tracking.to_le_bytes()).for_each(&mut eat);
    h
}
