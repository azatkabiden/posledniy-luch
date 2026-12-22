//! Скелет райдера: общий для физики/анимации (sim) и модели (models).
//!
//! Локальная система доски: +Z нос доски, +Y вверх, -X носки (toe side), +X пятки.
//! Стойка regular: передняя (F) нога и рука ближе к носу, грудь смотрит в -X.
//! В bind-позе у всех костей поворот единичный, а `BIND[i]` это точка сустава.
//!
//! Лыжник пользуется теми же костями: F это левая сторона, B правая, грудь по-прежнему смотрит в -X, то есть
//! носки лыж в bind-позе тоже. `Board` у него лежит посередине между лыжами, +Z по ходу; настоящие лыжи это `SkiL` и `SkiR`.
//! Скиннинг: `world = Σ w_i * bones[i] * (v - BIND[i])`, где `bones[i]` мировая матрица кости.
use glam::{Mat4, Vec3};

macro_rules! bones { ($($n:ident $p:expr, $par:ident;)*) => {
    #[repr(u8)] #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Bone { $($n),* }
    impl Bone { pub const ALL: &'static [Bone] = &[$(Bone::$n),*]; }
    /// Суставы bind-позы, метры, начало координат в центре верхней плоскости доски.
    pub const BIND: [Vec3; BONES] = [$(Vec3::new($p.0, $p.1, $p.2)),*];
    /// Родитель кости; у корней родитель это сама кость.
    pub const PARENT: [Bone; BONES] = [$(Bone::$par),*];
}}
pub const BONES: usize = 56;
bones! {
    Board     (0.0, 0.0, 0.0), Board;
    BoardNose (0.0, 0.0, 0.42), Board;
    BoardTail (0.0, 0.0, -0.42), Board;
    FootF     (0.03, 0.115, 0.27), Board;
    FootB     (0.03, 0.115, -0.27), Board;
    Pelvis    (0.05, 0.84, 0.0), Pelvis;
    Spine     (0.045, 0.98, 0.0), Pelvis;
    Chest     (0.03, 1.14, 0.0), Spine;
    Neck      (0.03, 1.39, 0.0), Chest;
    Head      (0.02, 1.47, 0.0), Neck;
    ThighF    (0.05, 0.82, 0.10), Pelvis;
    ShinF     (-0.06, 0.46, 0.22), ThighF;
    ThighB    (0.05, 0.82, -0.10), Pelvis;
    ShinB     (-0.06, 0.46, -0.22), ThighB;
    ShoulderF (0.03, 1.31, 0.09), Chest;
    UpperArmF (0.03, 1.31, 0.185), ShoulderF;
    ForeArmF  (0.0, 1.08, 0.33), UpperArmF;
    HandF     (-0.09, 0.90, 0.45), ForeArmF;
    ShoulderB (0.03, 1.31, -0.09), Chest;
    UpperArmB (0.03, 1.31, -0.185), ShoulderB;
    ForeArmB  (0.0, 1.08, -0.33), UpperArmB;
    HandB     (-0.09, 0.90, -0.45), ForeArmB;
    Pack      (0.17, 1.16, 0.0), Chest;
    Lantern   (0.355, 0.990, -0.10), Pack;
    Pom       (0.03, 1.69, 0.0), Head;
    Scarf0    (-0.012, 1.415, -0.118), Neck;
    Scarf1    (-0.012, 1.411, -0.196), Scarf0;
    Scarf2    (-0.012, 1.407, -0.274), Scarf1;
    Scarf3    (-0.012, 1.403, -0.352), Scarf2;
    Scarf4    (-0.012, 1.399, -0.430), Scarf3;
    Scarf5    (-0.012, 1.395, -0.508), Scarf4;
    Scarf6    (-0.012, 1.391, -0.586), Scarf5;
    Scarf7    (-0.012, 1.387, -0.664), Scarf6;
    Scarf8    (-0.012, 1.383, -0.742), Scarf7;
    ScarfB0   (-0.082, 1.375, -0.082), Neck;
    ScarfB1   (-0.112, 1.312, -0.089), ScarfB0;
    ScarfB2   (-0.142, 1.249, -0.096), ScarfB1;
    ScarfB3   (-0.172, 1.186, -0.103), ScarfB2;
    ScarfB4   (-0.202, 1.123, -0.110), ScarfB3;
    BackHem   (0.12, 0.90, 0.0), Pelvis;
    HoodTip   (0.14, 1.40, 0.0), Chest;
    FingersF  (-0.13, 0.84, 0.49), HandF;
    FingersB  (-0.13, 0.84, -0.49), HandB;
    PackLid   (0.19, 1.325, 0.0), Pack;
    StropF    (-0.0855, 1.072, 0.128), Chest;
    StropB    (-0.0855, 1.072, -0.128), Chest;
    HemF      (-0.055, 0.945, 0.075), Pelvis;
    HemB      (-0.055, 0.945, -0.075), Pelvis;
    // Снаряжение лыжника. У сноубордиста этих костей нет в модели, они просто едут за доской и кистями.
    SkiL      (-0.015, -0.02, 0.27), Board;
    SkiTipL   (-0.375, -0.02, 0.27), SkiL;
    SkiTailL  (0.305, -0.02, 0.27), SkiL;
    SkiR      (-0.015, -0.02, -0.27), Board;
    SkiTipR   (-0.375, -0.02, -0.27), SkiR;
    SkiTailR  (0.305, -0.02, -0.27), SkiR;
    PoleL     (-0.1300, 0.8341, 0.4471), HandF;
    PoleR     (-0.1300, 0.8341, -0.4471), HandB;
}
/// Габариты доски: длина 1.56 м, талия 0.252 м, крепления на z = ±0.27.
pub const BOARD_LENGTH: f32 = 1.56;
pub const BOARD_WAIST: f32 = 0.252;
pub const BOARD_TIP_WIDTH: f32 = 0.296;
pub const BOARD_SIDECUT_RADIUS: f32 = 7.6;

/// Левая и правая лыжи (середина, носок, пятка): повороты костей `Ski*` единичные, когда лыжа смотрит в -X.
pub const SKIS: [(Bone, Bone, Bone); 2] = [(Bone::SkiL, Bone::SkiTipL, Bone::SkiTailL), (Bone::SkiR, Bone::SkiTipR, Bone::SkiTailR)];
/// Длина палки от хвата до острия и направление от хвата к острию в bind-позе (левая; правая зеркальна по Z).
pub const POLE_REACH: f32 = 1.10;
pub const POLE_DOWN: Vec3 = Vec3::new(0.8515, -0.5193, 0.0725);

#[derive(Clone, Copy, Debug)]
pub struct RiderPose {
    /// Мировые матрицы костей (жёсткие, без масштаба).
    pub bones: [Mat4; BONES],
}
impl RiderPose {
    /// Bind-поза, поставленная матрицей `root` (система доски -> мир).
    pub fn bind(root: Mat4) -> Self {
        Self { bones: std::array::from_fn(|i| root * Mat4::from_translation(BIND[i])) }
    }
    pub fn pos(&self, b: Bone) -> Vec3 {
        self.bones[b as usize].w_axis.truncate()
    }
    /// Матрицы для шейдера: `skin[i] * v_bind`.
    pub fn skin_matrices(&self) -> [Mat4; BONES] {
        std::array::from_fn(|i| self.bones[i] * Mat4::from_translation(-BIND[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bind_pose_skins_to_identity() {
        assert_eq!(Bone::ALL.len(), BONES);
        for m in RiderPose::bind(Mat4::IDENTITY).skin_matrices() {
            assert!((m.transform_point3(Vec3::ONE) - Vec3::ONE).length() < 1e-5);
        }
    }
}
