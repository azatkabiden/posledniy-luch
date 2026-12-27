//! Bundled fonts: Source Serif 4 and Inter (SIL OFL licence, unmodified files in
//! `crates/ui/fonts`).
use super::{Face, Placed, Shaped, Style};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    shape::ShapeContext,
    text::Script,
    zeno::{Format, Vector},
};

static SERIF: &[u8] = include_bytes!("../../fonts/SourceSerif4.ttf");
static SANS: &[u8] = include_bytes!("../../fonts/Inter.ttf");

#[derive(Default)]
pub struct Engine {
    fonts: Vec<(Face, f32)>,
    shaper: ShapeContext,
    scaler: ScaleContext,
}

/// The file and the point on the weight and optical size axes.
fn font(face: Face, px: f32) -> (FontRef<'static>, [(&'static str, f32); 2]) {
    let (data, weight, sizes) = match face {
        Face::Title => (SERIF, 400.0, (8.0, 60.0)),
        Face::Serif => (SERIF, 470.0, (8.0, 60.0)),
        Face::Text => (SANS, 400.0, (14.0, 32.0)),
        Face::Strong => (SANS, 500.0, (14.0, 32.0)),
    };
    (FontRef::from_index(data, 0).expect("font"), [("wght", weight), ("opsz", px.clamp(sizes.0, sizes.1))])
}

impl Engine {
    pub fn reset(&mut self) {
        self.fonts.clear();
    }
    pub fn size(&self, font: u16) -> f32 {
        self.fonts[font as usize].1
    }
    pub fn shape(&mut self, text: &str, style: Style) -> Shaped {
        let me = (style.face, style.px);
        let index = self.fonts.iter().position(|f| *f == me).unwrap_or_else(|| {
            self.fonts.push(me);
            self.fonts.len() - 1
        }) as u16;
        let (font, axes) = font(style.face, style.px);
        let tracking = style.tracking * style.px;
        let mut shaper = self.shaper.builder(font).script(Script::Cyrillic).size(style.px).variations(axes).build();
        shaper.add_str(text);
        let mut glyphs = Vec::with_capacity(text.len());
        let mut width = 0.0;
        shaper.shape_with(|c| {
            for g in c.glyphs {
                glyphs.push(Placed { font: index, glyph: g.id, x: width + g.x, y: -g.y });
                width += g.advance;
            }
            width += tracking;
        });
        // Tracking is added after the last letter too: it is unwanted for alignment.
        Shaped { glyphs, width: width - tracking }
    }

    /// Draws a glyph into `out` (grey, a byte per pixel). Returns the shift of the corner from the point on the
    /// baseline and the size.
    pub fn draw(&mut self, g: Placed, sub: u8, out: &mut Vec<u8>) -> Option<([f32; 2], [usize; 2])> {
        let (face, px) = self.fonts[g.font as usize];
        let (font, axes) = font(face, px);
        let mut scaler = self.scaler.builder(font).size(px).variations(axes).build();
        let image = Render::new(&[Source::Outline]).format(Format::Alpha).offset(Vector::new(sub as f32 / 4.0, 0.0)).render(&mut scaler, g.glyph)?;
        let p = image.placement;
        if p.width == 0 || p.height == 0 {
            return None;
        }
        out.clear();
        out.extend_from_slice(&image.data);
        Some(([p.left as f32, -p.top as f32], [p.width as usize, p.height as usize]))
    }
}
