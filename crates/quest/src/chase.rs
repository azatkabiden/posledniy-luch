//! Честная погоня: насколько близко подпускать и когда хватать. Одно правило для медведя и лавины.
use crate::math::*;

/// Что погоня знает о райдере.
#[derive(Clone, Copy, Debug, Default)]
pub struct Prey {
    pub pos: core3d::glam::Vec3,
    pub vel: core3d::glam::Vec3,
    /// Скорость, сглаженная за ~1 с, и то же вдоль маршрута.
    pub pace: f32,
    pub along: f32,
    /// Метры по маршруту.
    pub s: f32,
    /// Смещение вбок от оси трассы и сглаженное направление хода: так смотрит камера, если её не трогать.
    pub off: f32,
    pub axis: core3d::glam::Vec2,
    /// Упал и ещё не на доске.
    pub down: bool,
}

/// Голод растёт, пока райдер стоит, лежит или еле едет, и спадает на нормальном ходу.
/// Только он разрешает схватить, поэтому хорошая езда уходит от погони всегда, а стоящий попадается за 2-3 с.
#[derive(Clone, Copy, Debug)]
pub struct Hunger(pub f32);
/// Ниже этой скорости голод растёт, выше второй спадает.
const SLOW: f32 = 8.0;
const FAST: f32 = 9.5;
/// С таким запасом начинается погоня после возврата: этого хватает разогнаться с места.
pub const MERCY: f32 = -1.6;

impl Hunger {
    pub fn step(&mut self, prey: &Prey, dt: f32) {
        let v = prey.pace.min(prey.vel.length() + 3.0);
        let rate = if prey.down {
            0.52
        } else if v < SLOW {
            0.60 * (1.0 - v / SLOW).powf(0.7)
        } else if v > FAST {
            -0.6
        } else {
            0.0
        };
        let floor = self.0.min(0.0);
        self.0 = (self.0 + rate * dt).clamp(floor, 1.0);
    }
    /// 0 держит дистанцию .. 1 идёт хватать.
    pub fn urge(&self) -> f32 {
        smooth(self.0)
    }
    pub fn ready(&self) -> bool {
        self.0 > 0.85
    }
}
