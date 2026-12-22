//! Все модели игры, построенные кодом.
#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]
mod cache;
mod geo;
mod house;
mod kit;
mod mesher;
mod piece;
mod props;
mod rider;
mod sdf;
mod tree;

pub use cache::{Models, PROP_LODS, TREE_LODS, generate, load};
pub use props::{PROP_KINDS, bulb, cable, garland, hang, prop};
pub use rider::{rider, rider_lod1};
pub use tree::{Atlas, NEEDLE, needle_atlas, tree};
