//! Всё, что рендеру, эффектам и звуку нужно знать о текущем кадре.
use crate::rig::RiderPose;
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    /// Единичный вектор взгляда.
    pub dir: Vec3,
    pub up: Vec3,
    /// Вертикальный угол обзора, радианы.
    pub fov_y: f32,
    /// Камера прыгнула: сбросить временную историю.
    pub cut: bool,
}
impl Camera {
    pub const NEAR: f32 = 0.08;
    pub fn view(&self) -> Mat4 {
        glam::camera::rh::view::look_to_mat4(self.eye, self.dir, self.up)
    }
}

/// Контакт доски со снегом за кадр: из него получаются след, брызги и звук.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoardContact {
    pub grounded: bool,
    /// Концы рабочего канта в мире (хвост, нос) и та же пара в прошлом кадре.
    pub tail: Vec3,
    pub nose: Vec3,
    /// Угол закантовки, рад: >0 носки, <0 пятки.
    pub edge: f32,
    /// Скорость соскальзывания поперёк доски, м/с (знак: + в сторону носков).
    pub skid: f32,
    pub speed: f32,
    /// Глубина погружения в снег, м.
    pub depth: f32,
    /// Прижимная сила / вес (1 = спокойная езда).
    pub load: f32,
    /// Импульс приземления в этом кадре, м/с (0, если приземления не было).
    pub impact: f32,
    /// Удар о препятствие в этом кадре, м/с (0, если удара не было).
    pub crash: f32,
    pub groomed: f32,
    pub powder: f32,
    /// Лёд под доской, 0..1.
    pub ice: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FrameState {
    pub time: f32,
    pub dt: f32,
    /// Время суток: 0 закат на хребте .. 1 вечер в деревне.
    pub tod: f32,
    pub camera: Camera,
    pub pose: RiderPose,
    pub velocity: Vec3,
    pub contact: BoardContact,
    /// Райдер упал и кувыркается.
    pub tumbling: bool,
    pub wind: Vec3,
    /// Сила своей метели уровня, 0..1. Там, где погоду выбирает игрок, ноль.
    pub storm: f32,
}

/// Снимок изменчивой части структуры для перемотки: `save` и `load` копируют поля в уже выделенную память.
/// Разбор структуры полный, поэтому новое поле не забыть: пока оно не попало ни в один список, код не собирается.
#[macro_export]
macro_rules! moment {
    ($(#[$m:meta])* $name:ident of $own:ident { $($f:ident: $t:ty,)* } but { $($rest:ident,)* }) => {
        $(#[$m])*
        #[derive(Clone)]
        pub struct $name { $($f: $t,)* }
        impl $own {
            fn copy_of(&self) -> $name {
                let Self { $($f,)* $($rest: _,)* } = self;
                $name { $($f: $f.clone(),)* }
            }
            fn copy_to(&self, m: &mut $name) {
                $(m.$f.clone_from(&self.$f);)*
            }
            fn copy_from(&mut self, m: &$name) {
                $(self.$f.clone_from(&m.$f);)*
            }
        }
    };
}
