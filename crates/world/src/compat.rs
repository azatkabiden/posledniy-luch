//! Earlier worlds that an edit to the sources did not change.
//!
//! The cache fingerprint changes with any edit to the generator, even a new comment line. If the worlds still
//! come out the same bit for bit (`cargo test -p world --release -- --ignored twins`), a "new fingerprint, old
//! one" pair here spares the player a minute of building the mountain. This file itself is not part of the
//! fingerprint. After a real change to the terrain the list is cleared.
pub const TWINS: &[(u64, u64)] = &[(0x7ccaa431619bffee, 0x124546125ee5a49a), (0x7ccaa431619bffee, 0xabfbe32688e658d4), (0x7ccaa431619bffee, 0x3dff6ea1afb58c65), (0xabfbe32688e658d4, 0x124546125ee5a49a), (0xabfbe32688e658d4, 0x3dff6ea1afb58c65), (0x3dff6ea1afb58c65, 0x124546125ee5a49a)];

/// The oldest equivalent fingerprint: the fingerprints of levels with their own generator are computed from it, so the
/// pair above preserves those too.
pub fn oldest(now: u64) -> u64 {
    TWINS.iter().find(|t| t.0 == now).map_or(now, |t| t.1)
}
pub fn same(now: u64, old: u64) -> bool {
    now == old || TWINS.contains(&(now, old))
}
