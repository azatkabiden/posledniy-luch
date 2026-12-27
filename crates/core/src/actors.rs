//! Всё живое и подвижное в уровне, кроме райдера. Ведёт `quest`, рисуют `gfx` и `fx`, слышит `audio`.
//! Массивы фиксированы: в кадре ничего не выделяется.
use crate::crew::{MAX_MATES, Mate};
use crate::level::StageProp;
use crate::scene::Collider;
use glam::{Mat4, Vec3};

macro_rules! bear { ($($n:ident $p:expr, $par:ident;)*) => {
    #[repr(u8)] #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum BearBone { $($n),* }
    impl BearBone { pub const ALL: &'static [BearBone] = &[$(BearBone::$n),*]; }
    /// Суставы bind-позы: медведь стоит, морда в +Z, начало координат на снегу под грудью, повороты единичные.
    pub const BEAR_BIND: [Vec3; BEAR_BONES] = [$(Vec3::new($p.0 * BEAR_SCALE, $p.1 * BEAR_SCALE, $p.2 * BEAR_SCALE)),*];
    pub const BEAR_PARENT: [BearBone; BEAR_BONES] = [$(BearBone::$par),*];
}}
pub const BEAR_BONES: usize = 24;
/// Крупный самец: холка около 1.4 м. Суставы ниже записаны для зверя с холкой 1.15 м и умножаются на этот рост.
pub const BEAR_SCALE: f32 = 1.2;
// L это +X.
bear! {
    Hips     (0.0, 0.90, -0.52), Hips;
    Spine    (0.0, 0.95, -0.20), Hips;
    Chest    (0.0, 0.97, 0.12), Spine;
    Neck     (0.0, 1.04, 0.40), Chest;
    Head     (0.0, 1.125, 0.62), Neck;
    Jaw      (0.0, 1.040, 0.705), Head;
    EarL     (0.142, 1.250, 0.615), Head;
    EarR     (-0.142, 1.250, 0.615), Head;
    ShoulderL(0.20, 0.90, 0.26), Chest;
    ElbowL   (0.225, 0.55, 0.19), ShoulderL;
    WristL   (0.225, 0.20, 0.27), ElbowL;
    PawL     (0.225, 0.06, 0.33), WristL;
    ShoulderR(-0.20, 0.90, 0.26), Chest;
    ElbowR   (-0.225, 0.55, 0.19), ShoulderR;
    WristR   (-0.225, 0.20, 0.27), ElbowR;
    PawR     (-0.225, 0.06, 0.33), WristR;
    ThighL   (0.17, 0.80, -0.54), Hips;
    KneeL    (0.20, 0.47, -0.45), ThighL;
    HockL    (0.20, 0.17, -0.64), KneeL;
    FootL    (0.20, 0.06, -0.53), HockL;
    ThighR   (-0.17, 0.80, -0.54), Hips;
    KneeR    (-0.20, 0.47, -0.45), ThighR;
    HockR    (-0.20, 0.17, -0.64), KneeR;
    FootR    (-0.20, 0.06, -0.53), HockR;
}

#[derive(Clone, Copy, Debug)]
pub struct Bear {
    /// Мировые матрицы костей: `world = bones[i] * (v - BEAR_BIND[i])`.
    pub bones: [Mat4; BEAR_BONES],
    pub pos: Vec3,
    pub vel: Vec3,
    /// Расстояние до райдера по маршруту, м.
    pub gap: f32,
    /// 0 спокоен .. 1 вот-вот схватит (для музыки, звука, камеры).
    pub threat: f32,
    /// Лапа коснулась снега в этом кадре (биты: перед Л, П, зад Л, П).
    pub steps: u8,
    pub roar: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FallingTree {
    /// Индекс в `LevelData::loose_trees`.
    pub index: u16,
    /// Положение ствола: модель высотой 1 умножается на это (масштаб = рост дерева).
    pub transform: Mat4,
    /// Угловая скорость, рад/с (для тряски веток и звука).
    pub spin: f32,
    /// Удар о снег в этом кадре, м/с, и точка удара.
    pub impact: f32,
    pub at: Vec3,
    /// Треск в начале падения в этом кадре.
    pub crack: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Avalanche {
    /// Середина фронта на снегу и направление хода.
    pub front: Vec3,
    pub dir: Vec3,
    pub half_width: f32,
    /// Высота снежного облака, м.
    pub height: f32,
    pub speed: f32,
    pub gap: f32,
    pub threat: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MovingProp {
    pub prop: StageProp,
    pub transform: Mat4,
    pub vel: Vec3,
}

pub const MAX_FALLING: usize = 48;
pub const MAX_MOVING: usize = 32;
pub const MAX_DYNAMIC: usize = 96;

/// Массив с длиной, живёт на стеке.
#[derive(Clone, Copy, Debug)]
pub struct List<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}
impl<T: Copy, const N: usize> Default for List<T, N> {
    fn default() -> Self {
        Self { items: [None; N], len: 0 }
    }
}
impl<T: Copy, const N: usize> List<T, N> {
    /// Лишнее молча отбрасывается: переполнение не повод падать посреди спуска.
    pub fn push(&mut self, v: T) {
        if self.len < N {
            self.items[self.len] = Some(v);
            self.len += 1;
        }
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items[..self.len].iter().flatten()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Clone, Default)]
pub struct Actors {
    pub bear: Option<Bear>,
    /// Все `loose_trees`: стоящие, падающие и упавшие.
    pub trees: List<FallingTree, MAX_FALLING>,
    pub avalanche: Option<Avalanche>,
    pub moving: List<MovingProp, MAX_MOVING>,
    /// Спутники с факелами. Препятствиями не бывают: они сами расступаются.
    pub mates: List<Mate, MAX_MATES>,
    /// Препятствия этого кадра для физики.
    pub colliders: List<Collider, MAX_DYNAMIC>,
    /// Бит i: огонёк i уже собран.
    pub lights_taken: u64,
    /// Огонёк собран в этом кадре.
    pub light_picked: Option<Vec3>,
    /// Залп фейерверка: место и сколько секунд идёт.
    pub fireworks: Option<(Vec3, f32)>,
    /// Тряска земли 0..1 (лавина, падение сосны, медведь): камера и геймпад.
    pub rumble: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_keeps_order_and_ignores_overflow() {
        let mut l = List::<u8, 2>::default();
        (1..=3).for_each(|v| l.push(v));
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), [1, 2]);
        assert_eq!(BearBone::ALL.len(), BEAR_BONES);
    }
}
