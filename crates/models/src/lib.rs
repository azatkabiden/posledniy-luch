//! All the models of the game, built by code.
#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]
mod bear;
mod cache;
mod geo;
mod groomer;
mod house;
mod icy;
mod kit;
mod mesher;
mod piece;
mod props;
mod rider;
mod sdf;
mod ski;
mod stage;
mod tree;
mod works;

pub use bear::{bear, bear_lod1};
pub use cache::{Models, PROP_LODS, TREE_LODS, generate, load};
pub use props::{PROP_KINDS, bulb, cable, garland, hang, prop};
pub use rider::{Layer, rider, rider_lod1, rider_parts, skier, skier_lod1, skier_parts};
pub use ski::{BOOT_ANKLE, BOOT_TOP, POLE_LENGTH, SKI_LENGTH, SKI_PAIR, SKI_PARTS, SKI_TAIL, SKI_TIP, SKI_WAIST, SkiGear, SkiPart, rigid, ski_flex, ski_gear, ski_part};
pub use stage::{bridge_sag, light_orb, rail, stage_prop};
pub use tree::{Atlas, NEEDLE, needle_atlas, tree};
