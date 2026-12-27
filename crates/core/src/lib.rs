//! Общие типы и контракты. Правила координат: метры, Y вверх, склон спускается в +Z,
//! правая система координат (если смотреть вниз по склону, экранное «вправо» = -X).
pub mod actors;
pub mod atmosphere;
pub mod crew;
pub mod daily;
pub mod frame;
pub mod grid;
pub mod ice;
pub mod image;
pub mod lang;
pub mod level;
pub mod levels;
pub mod mesh;
pub mod noise;
pub mod outfits;
pub mod places;
pub mod ride;
pub mod rig;
pub mod scene;

pub use glam;
