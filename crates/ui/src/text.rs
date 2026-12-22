//! Текст: набор строк через CoreText (кернинг, кириллица, подмена шрифтов) и атлас глифов.
//!
//! Глиф рисуется в атлас ровно в том размере и с тем субпиксельным сдвигом, с каким попадёт на экран,
//! поэтому текст резкий без MSDF и без пересчёта размеров.
use gpu::{Gpu, Texture, mtl::*};
use objc2::rc::Retained;
use objc2_app_kit::{NSFont, NSFontDescriptorSystemDesignSerif, NSFontWeightLight, NSFontWeightMedium, NSFontWeightRegular};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use objc2_foundation::NSString;
use std::{collections::HashMap, ptr::NonNull};

/// Начертания интерфейса. Антиква для названий, гротеск для всего, что нажимают и читают мельком.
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
    /// Кегль в пикселях экрана.
    pub px: f32,
    /// Разрядка в долях кегля.
    pub tracking: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Placed {
    font: u16,
    glyph: u16,
    /// От начала строки, пиксели, Y вниз от базовой линии.
    pub x: f32,
    pub y: f32,
}
pub struct Shaped {
    pub glyphs: Vec<Placed>,
    pub width: f32,
}

/// Место глифа в атласе и сдвиг его левого верхнего угла от точки на базовой линии.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub uv: [u16; 4],
    pub dx: f32,
    pub dy: f32,
}

pub const ATLAS: usize = 2048;
/// Крупным буквам доли пикселя не видны, а место в атласе они съедают.
const SUBPIXEL_LIMIT: f32 = 60.0;

pub struct Text {
    device: Gpu,
    pub atlas: Texture,
    shelf: Shelf,
    fonts: Vec<CFRetained<CTFont>>,
    faces: HashMap<(Face, u32), CFRetained<CTFont>>,
    lines: HashMap<u64, Shaped>,
    slots: HashMap<(u16, u16, u8), Option<Slot>>,
    scratch: Vec<u8>,
    /// Растёт, когда атлас начат заново: собранные до этого глифы указывают в старый.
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

/// NSFont и CTFont это один и тот же объект (toll-free bridging).
fn bridge(f: Retained<NSFont>) -> CFRetained<CTFont> {
    let p = Retained::into_raw(f).cast::<CTFont>();
    // Владение переходит целиком: счётчик ссылок общий.
    unsafe { CFRetained::from_raw(NonNull::new(p).unwrap()) }
}

fn make_font(face: Face, px: f32) -> CFRetained<CTFont> {
    let s = px as f64;
    let (light, regular, medium) = unsafe { (NSFontWeightLight, NSFontWeightRegular, NSFontWeightMedium) };
    let serif = |weight| {
        let design = NSFont::systemFontOfSize_weight(s, weight).fontDescriptor().fontDescriptorWithDesign(unsafe { NSFontDescriptorSystemDesignSerif });
        design
            .and_then(|d| NSFont::fontWithDescriptor_size(&d, s))
            .or_else(|| ["Charter-Roman", "IowanOldStyle-Roman", "Georgia"].iter().find_map(|n| NSFont::fontWithName_size(&NSString::from_str(n), s)))
            .unwrap_or_else(|| NSFont::systemFontOfSize_weight(s, weight))
    };
    bridge(match face {
        Face::Title => serif(light),
        Face::Serif => serif(regular),
        Face::Text => NSFont::systemFontOfSize_weight(s, regular),
        Face::Strong => NSFont::systemFontOfSize_weight(s, medium),
    })
}

impl Text {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            device: gpu.clone(),
            atlas: atlas(gpu),
            shelf: Shelf::default(),
            fonts: Vec::new(),
            faces: HashMap::new(),
            lines: HashMap::with_capacity(256),
            slots: HashMap::with_capacity(1024),
            scratch: Vec::new(),
            generation: 0,
        }
    }

    /// Забыть всё нарисованное: размер окна сменился, старые кегли больше не нужны.
    /// Атлас создаётся заново, потому что прежний ещё могут читать кадры в полёте.
    pub fn reset(&mut self) {
        self.atlas = atlas(&self.device);
        self.shelf = Shelf::default();
        self.fonts.clear();
        self.faces.clear();
        self.lines.clear();
        self.slots.clear();
    }

    /// Набрать строку (из кеша, если она уже встречалась).
    pub fn shape(&mut self, text: &str, style: Style) -> &Shaped {
        let key = key(text, style);
        if !self.lines.contains_key(&key) {
            // Строки с меняющимся содержимым редки, но бесконечно копить их нельзя.
            if self.lines.len() > 1000 {
                self.lines.clear();
            }
            let line = self.shape_new(text, style);
            self.lines.insert(key, line);
        }
        &self.lines[&key]
    }
    pub fn width(&mut self, text: &str, style: Style) -> f32 {
        self.shape(text, style).width
    }

    /// Нарисовать все глифы строки заранее, во всех субпиксельных положениях.
    pub fn warm(&mut self, text: &str, style: Style) {
        for i in 0..self.shape(text, style).glyphs.len() {
            let g = self.shape(text, style).glyphs[i];
            for k in 0..4 {
                self.slot(g, k as f32 * 0.25);
            }
        }
    }

    fn shape_new(&mut self, text: &str, style: Style) -> Shaped {
        let font = self.faces.entry((style.face, style.px.to_bits())).or_insert_with(|| make_font(style.face, style.px)).clone();
        let tracking = CFNumber::new_f64((style.tracking * style.px) as f64);
        let mut glyphs = Vec::with_capacity(text.len());
        let mut width = 0.0;
        unsafe {
            let attrs = CFDictionary::<CFString, CFType>::from_slices(&[kCTFontAttributeName, kCTTrackingAttributeName], &[font.as_ref(), tracking.as_ref()]);
            let s = CFAttributedString::new(None, Some(&CFString::from_str(text)), Some(attrs.as_opaque())).expect("строка");
            let line = CTLine::with_attributed_string(&s);
            let runs = line.glyph_runs();
            for i in 0..runs.count() {
                let run = &*runs.value_at_index(i).cast::<CTRun>();
                let n = run.glyph_count() as usize;
                if n == 0 {
                    continue;
                }
                let used = &*run.attributes().value(std::ptr::from_ref(kCTFontAttributeName).cast()).cast::<CTFont>();
                let font = self.font_index(used);
                let (mut ids, mut pos) = (vec![0u16; n], vec![CGPoint::ZERO; n]);
                let all = CFRange { location: 0, length: 0 };
                run.glyphs(all, NonNull::new(ids.as_mut_ptr()).unwrap());
                run.positions(all, NonNull::new(pos.as_mut_ptr()).unwrap());
                glyphs.extend(ids.iter().zip(&pos).map(|(&glyph, p)| Placed { font, glyph, x: p.x as f32, y: -p.y as f32 }));
            }
            width += line.typographic_bounds(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) as f32;
        }
        // Разрядка добавляется и после последней буквы: для выравнивания она лишняя.
        Shaped { glyphs, width: width - style.tracking * style.px }
    }

    fn font_index(&mut self, f: &CTFont) -> u16 {
        let i = self.fonts.iter().position(|x| **x == *f).unwrap_or_else(|| {
            self.fonts.push(f.retain());
            self.fonts.len() - 1
        });
        i as u16
    }

    /// Место глифа в атласе; `None` у пробелов. Второе значение: целый пиксель, к которому прижат глиф.
    pub fn slot(&mut self, g: Placed, x: f32) -> (Option<Slot>, f32) {
        let size = unsafe { self.fonts[g.font as usize].size() } as f32;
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
        let font = self.fonts[g.font as usize].clone();
        let id = NonNull::from(&g.glyph);
        let b = unsafe { font.bounding_rects_for_glyphs(CTFontOrientation::Default, id, std::ptr::null_mut(), 1) };
        if b.size.width <= 0.0 || b.size.height <= 0.0 {
            return None;
        }
        let shift = sub as f64 / 4.0;
        let (x0, y0) = ((b.origin.x + shift).floor() - 1.0, b.origin.y.floor() - 1.0);
        let w = ((b.origin.x + shift + b.size.width).ceil() + 1.0 - x0) as usize;
        let h = ((b.origin.y + b.size.height).ceil() + 1.0 - y0) as usize;
        self.scratch.clear();
        self.scratch.resize(w * h, 0);
        unsafe {
            let c = CGBitmapContextCreate(self.scratch.as_mut_ptr().cast(), w, h, 8, w, None, CGImageAlphaInfo::Only.0).expect("контекст глифа");
            let c = Some(&*c);
            // Системное «сглаживание» утолщает штрихи: на тёмной подложке это лишнее.
            CGContext::set_allows_font_smoothing(c, false);
            CGContext::set_allows_font_subpixel_positioning(c, true);
            CGContext::set_should_subpixel_position_fonts(c, true);
            CGContext::set_allows_font_subpixel_quantization(c, false);
            CGContext::set_should_subpixel_quantize_fonts(c, false);
            CGContext::set_gray_fill_color(c, 1.0, 1.0);
            let at = CGPoint { x: shift - x0, y: -y0 };
            font.draw_glyphs(id, NonNull::from(&at), 1, c.unwrap());
        }
        let Some((ax, ay)) = self.shelf.place(w + 1, h + 1) else {
            // Атлас переполнен (много разных кеглей): начать заново, строки перерисуются повторным проходом.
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
        Some(Slot { uv: [ax as u16, ay as u16, w as u16, h as u16], dx: x0 as f32, dy: -(y0 as f32) - h as f32 })
    }
}

/// FNV-1a: ключ кеша без выделений памяти.
fn key(text: &str, s: Style) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |b: u8| h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    text.bytes().for_each(&mut eat);
    eat(0xff);
    eat(s.face as u8);
    s.px.to_le_bytes().into_iter().chain(s.tracking.to_le_bytes()).for_each(&mut eat);
    h
}
