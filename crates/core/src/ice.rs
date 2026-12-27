//! Ice in the properties of the snow. The four bytes of `Surface` are taken, and a fifth would add hundreds
//! of megabytes over the whole grid, so ice is written as a combination snow never has: solid rock with loose
//! snow on it. The depth of the snow then means the strength of the ice.
//!
//! It lives apart from `scene.rs`, which is part of the world cache fingerprint.
use crate::scene::Surface;

const SOLID: u8 = 255;

impl Surface {
    /// Ice of strength `k` 0..1 instead of snow; below half a step the snow stays as it was.
    pub fn iced(self, k: f32) -> Self {
        let k = (k.clamp(0.0, 1.0) * 255.0).round() as u8;
        if k == 0 { self } else { Self { groomed: 0, powder: k, rock: SOLID, sky: self.sky } }
    }
    fn is_ice(&self) -> bool {
        self.rock == SOLID && self.powder > 0
    }
    /// How much ice there is here, 0..1.
    pub fn ice(&self) -> f32 {
        if self.is_ice() { self.powder as f32 / 255.0 } else { 0.0 }
    }
    /// The same without the encoding: (snow, ice). `rock` and `powder` may be read directly only where there
    /// is never any ice.
    pub fn split(&self) -> (Self, u8) {
        if self.is_ice() { (Self { powder: 0, rock: 0, ..*self }, self.powder) } else { (*self, 0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ice_hides_in_snow_and_comes_back() {
        let snow = Surface { groomed: 40, powder: 120, rock: 255, sky: 200 };
        let bare = Surface { powder: 0, ..snow };
        assert_eq!((bare.ice(), bare.split()), (0.0, (bare, 0)), "bare rock stays rock");
        assert_eq!(bare.iced(0.001), bare);
        for k in [0.01f32, 0.3, 1.0] {
            let i = bare.iced(k);
            assert!((i.ice() - k).abs() < 0.003 && i.sky == 200);
            assert_eq!(i.split().0, Surface { sky: 200, ..Default::default() });
        }
    }
}
