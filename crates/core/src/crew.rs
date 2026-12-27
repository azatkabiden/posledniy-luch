//! Факельщики: спутники, которые спускаются вместе с игроком цепочкой огней.
//!
//! Где каждый едет, решает `quest`. Как он при этом движется, снято с настоящей физики один раз при загрузке уровня
//! (`sim::crew`): круг из `FRAMES` поз на одну змейку и такой же круг стойки. Поэтому десять живых лыжников стоят
//! кадру микросекунды, а в снимке перемотки каждый занимает несколько чисел.
use crate::{
    level::Character,
    rig::{BONES, Bone, RiderPose},
};
use glam::{Mat3, Mat4, Quat, Vec3};
use std::f32::consts::TAU;

pub const MAX_MATES: usize = 12;
/// Змейка: размах в стороны от линии и длина одного полного изгиба, м. По ней и едут, и снимают позы.
pub const SWING: f32 = 2.6;
pub const WAVE: f32 = 46.0;
/// Поз в круге.
pub const FRAMES: usize = 48;
/// Длина круга стойки, с.
pub const IDLE: f32 = 6.0;
/// Длина факела от хвата до огня, м.
pub const TORCH: f32 = 0.46;

/// Спутник в этом кадре.
#[derive(Clone, Copy, Debug)]
pub struct Mate {
    pub who: Character,
    pub outfit: u8,
    /// Точка на снегу под доской, нормаль снега и рысканье хода (0 = +Z).
    pub pos: Vec3,
    pub up: Vec3,
    pub yaw: f32,
    /// Место в змейке, в полных изгибах. Растёт, целая часть не важна.
    pub beat: f32,
    /// 0 едет, 1 стоит.
    pub rest: f32,
    /// Место в круге стойки, тоже в полных кругах.
    pub idle: f32,
}
impl Mate {
    /// +Z по ходу, +Y от снега.
    fn root(&self) -> (Quat, Vec3) {
        let ahead = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
        let up = self.up.normalize_or(Vec3::Y);
        let side = up.cross(ahead).normalize_or(Vec3::X);
        (Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up))), self.pos)
    }
}

/// Поза относительно точки на снегу: поворот и место каждой кости.
pub type Frame = [(Quat, Vec3); BONES];

/// Круг поз.
#[derive(Clone)]
pub struct Clip(Vec<Frame>);
impl Clip {
    /// Два круга подряд: первый плавно переходит во второй, поэтому на стыке нет скачка.
    pub fn new(a: &[Frame], b: &[Frame]) -> Self {
        assert_eq!((a.len(), b.len()), (FRAMES, FRAMES));
        Self((0..FRAMES).map(|i| mix(&b[i], &a[i], i as f32 / FRAMES as f32)).collect())
    }
    fn at(&self, turn: f32) -> Frame {
        let at = turn.rem_euclid(1.0) * FRAMES as f32;
        let i = at as usize % FRAMES;
        mix(&self.0[i], &self.0[(i + 1) % FRAMES], at.fract())
    }
}
fn mix(a: &Frame, b: &Frame, t: f32) -> Frame {
    if t <= 0.0 {
        return *a;
    }
    std::array::from_fn(|i| {
        let ((p, x), (q, y)) = (a[i], b[i]);
        (p.lerp(q, t), x.lerp(y, t))
    })
}

/// Движения обоих героев: змейка и стойка.
#[derive(Clone)]
pub struct Moves {
    pub ride: [Clip; 2],
    pub idle: [Clip; 2],
}
impl Moves {
    pub fn pose(&self, m: &Mate) -> RiderPose {
        let (k, who) = (m.rest.clamp(0.0, 1.0), m.who as usize);
        let f = if k <= 0.0 {
            self.ride[who].at(m.beat)
        } else if k >= 1.0 {
            self.idle[who].at(m.idle)
        } else {
            mix(&self.ride[who].at(m.beat), &self.idle[who].at(m.idle), k)
        };
        let (q, p) = m.root();
        RiderPose { bones: std::array::from_fn(|i| Mat4::from_rotation_translation(q * f[i].0, p + q * f[i].1)) }
    }
}

/// Факел в передней руке: место хвата и поворот, +Y к огню.
pub fn torch(m: &Mate, pose: &RiderPose) -> Mat4 {
    let grip = pose.pos(Bone::HandF).lerp(pose.pos(Bone::FingersF), 0.45);
    let (q, _) = m.root();
    // Держат почти отвесно и чуть от себя; рука дышит вместе с дугой.
    let lean = q * Vec3::new(0.05 * (m.beat * TAU).sin(), 0.0, 0.16);
    Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + lean).normalize()), grip)
}
/// Где горит огонь этого факела.
pub fn flame(torch: &Mat4) -> Vec3 {
    torch.transform_point3(Vec3::Y * TORCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(v: f32) -> Frame {
        [(Quat::from_rotation_y(v), Vec3::splat(v)); BONES]
    }
    #[test]
    fn circle_has_no_seam() {
        // Запись медленно уходит в сторону, как в настоящей записи.
        let turn = |k: usize| (0..FRAMES).map(|i| frame((i as f32 / FRAMES as f32 * TAU).sin() * 0.2 + 0.05 * (k as f32 + i as f32 / FRAMES as f32))).collect::<Vec<_>>();
        let c = Clip::new(&turn(0), &turn(1));
        let step = |a: f32, b: f32| (c.at(a)[3].1 - c.at(b)[3].1).length();
        for i in 0..200 {
            let t = i as f32 / 200.0;
            assert!(step(t, t + 0.005) < 0.02, "{t}: {}", step(t, t + 0.005));
        }
        assert_eq!(c.at(-0.25)[0].1, c.at(3.75)[0].1);
    }
}
