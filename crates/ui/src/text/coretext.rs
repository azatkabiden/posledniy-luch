//! System fonts through CoreText.
use super::{Face, Placed, Shaped, Style};
use objc2::rc::Retained;
use objc2_app_kit::{NSFont, NSFontDescriptorSystemDesignSerif, NSFontWeightLight, NSFontWeightMedium, NSFontWeightRegular};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use objc2_foundation::NSString;
use std::{collections::HashMap, ptr::NonNull};

/// NSFont and CTFont are one and the same object (toll-free bridging).
fn bridge(f: Retained<NSFont>) -> CFRetained<CTFont> {
    let p = Retained::into_raw(f).cast::<CTFont>();
    // Ownership passes over entirely: the reference count is shared.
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

#[derive(Default)]
pub struct Engine {
    fonts: Vec<CFRetained<CTFont>>,
    faces: HashMap<(Face, u32), CFRetained<CTFont>>,
}
impl Engine {
    pub fn reset(&mut self) {
        self.fonts.clear();
        self.faces.clear();
    }
    pub fn size(&self, font: u16) -> f32 {
        unsafe { self.fonts[font as usize].size() as f32 }
    }
    pub fn shape(&mut self, text: &str, style: Style) -> Shaped {
        let font = self.faces.entry((style.face, style.px.to_bits())).or_insert_with(|| make_font(style.face, style.px)).clone();
        let tracking = CFNumber::new_f64((style.tracking * style.px) as f64);
        let mut glyphs = Vec::with_capacity(text.len());
        let mut width = 0.0;
        unsafe {
            let attrs = CFDictionary::<CFString, CFType>::from_slices(&[kCTFontAttributeName, kCTTrackingAttributeName], &[font.as_ref(), tracking.as_ref()]);
            let s = CFAttributedString::new(None, Some(&CFString::from_str(text)), Some(attrs.as_opaque())).expect("a line");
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
        // Tracking is added after the last letter too: it is unwanted for alignment.
        Shaped { glyphs, width: width - style.tracking * style.px }
    }

    fn font_index(&mut self, f: &CTFont) -> u16 {
        let i = self.fonts.iter().position(|x| **x == *f).unwrap_or_else(|| {
            self.fonts.push(f.retain());
            self.fonts.len() - 1
        });
        i as u16
    }

    /// Draws a glyph into `out` (grey, a byte per pixel). Returns the shift of the corner from the point on the
    /// baseline and the size.
    pub fn draw(&mut self, g: Placed, sub: u8, out: &mut Vec<u8>) -> Option<([f32; 2], [usize; 2])> {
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
        out.clear();
        out.resize(w * h, 0);
        unsafe {
            let c = CGBitmapContextCreate(out.as_mut_ptr().cast(), w, h, 8, w, None, CGImageAlphaInfo::Only.0).expect("glyph context");
            let c = Some(&*c);
            // The system "smoothing" thickens the strokes: unwanted on a dark backing.
            CGContext::set_allows_font_smoothing(c, false);
            CGContext::set_allows_font_subpixel_positioning(c, true);
            CGContext::set_should_subpixel_position_fonts(c, true);
            CGContext::set_allows_font_subpixel_quantization(c, false);
            CGContext::set_should_subpixel_quantize_fonts(c, false);
            CGContext::set_gray_fill_color(c, 1.0, 1.0);
            let at = CGPoint { x: shift - x0, y: -y0 };
            font.draw_glyphs(id, NonNull::from(&at), 1, c.unwrap());
        }
        Some(([x0 as f32, -(y0 as f32) - h as f32], [w, h]))
    }
}
