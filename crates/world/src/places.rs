//! Names of places by number. The words themselves live in `core3d::places`, next to what the journal
//! writes about each place. This file is not part of the generator's fingerprint: editing words does not
//! rebuild the mountain.
use core3d::{lang::Text, places::PLACES};

pub const NAMES: [Text; PLACES.len()] = {
    let mut out = [PLACES[0].name; PLACES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = PLACES[i].name;
        i += 1;
    }
    out
};
