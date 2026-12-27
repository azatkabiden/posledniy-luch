//! Shared types and contracts. Coordinate rules: metres, Y up, the slope descends towards +Z, right-handed
//! (looking down the slope, "right" on the screen is -X).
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
