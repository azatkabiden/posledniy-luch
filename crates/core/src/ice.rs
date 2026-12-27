//! Лёд в свойствах снега. Четыре байта `Surface` заняты, а пятый добавил бы сотни мегабайт на всю сетку, поэтому лёд
//! записан сочетанием, которого у снега не бывает: сплошная скала и на ней рыхлый снег. Глубина снега тогда значит силу льда.
//!
//! Лежит отдельно от `scene.rs`: тот входит в отпечаток кеша миров.
use crate::scene::Surface;

const SOLID: u8 = 255;

impl Surface {
    /// Лёд силой `k` 0..1 вместо снега; ниже половины шага остаётся прежний снег.
    pub fn iced(self, k: f32) -> Self {
        let k = (k.clamp(0.0, 1.0) * 255.0).round() as u8;
        if k == 0 { self } else { Self { groomed: 0, powder: k, rock: SOLID, sky: self.sky } }
    }
    fn is_ice(&self) -> bool {
        self.rock == SOLID && self.powder > 0
    }
    /// Сколько здесь льда, 0..1.
    pub fn ice(&self) -> f32 {
        if self.is_ice() { self.powder as f32 / 255.0 } else { 0.0 }
    }
    /// То же без кода: (снег, лёд). Читать `rock` и `powder` напрямую можно только там, где льда не бывает.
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
        assert_eq!((bare.ice(), bare.split()), (0.0, (bare, 0)), "голая скала остаётся скалой");
        assert_eq!(bare.iced(0.001), bare);
        for k in [0.01f32, 0.3, 1.0] {
            let i = bare.iced(k);
            assert!((i.ice() - k).abs() < 0.003 && i.sky == 200);
            assert_eq!(i.split().0, Surface { sky: 200, ..Default::default() });
        }
    }
}
