//! Состояния, с которыми игра рисует каждым шейдером: по ним конвейеры собираются при загрузке.
//! Таблицу собирает `tools/variants.py`, недостающие строки печатает `LUCH_VARIANTS=1 luch …`.
use super::format::{MTLCompareFunction as C, MTLCullMode as M, MTLPrimitiveType as P};
use super::pipeline::{DepthStateObj, State};

const fn s(compare: C, write: bool, primitive: P, cull: M, ccw: bool, clamp: bool, bias: [u32; 3]) -> State {
    State { depth: DepthStateObj { compare, write }, primitive, cull, ccw, clamp, bias }
}
#[rustfmt::skip]
pub(super) const USED: &[(&str, State)] = &[
    ("actor_shadow_vs ", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("actor_shadow_vs shadow_alpha_fs", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("actor_vs glass_fs", s(C::GreaterEqual, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("actor_vs mesh_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("avalanche_vs avalanche_fs", s(C::Always, false, P::Triangle, M::None, false, false, [0, 0, 0])),
    ("bake_vs bake_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("bear_shadow_vs ", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("bear_vs mesh_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("bulb_vs bulb_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("cable_vs cable_fs", s(C::GreaterEqual, false, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("clod_vs clod_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("dust_vs dust_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("fartree_vs impostor_fs", s(C::Greater, true, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("fire_vs fire_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("flake_vs grain_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("full_vs final_fs", s(C::Always, false, P::Triangle, M::None, false, false, [0, 0, 0])),
    ("full_vs fog_fs", s(C::Less, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("full_vs sky_fs", s(C::GreaterEqual, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("ghost_glow_vs ghost_glow_fs", s(C::GreaterEqual, false, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("ghost_vs ghost_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("ghost_vs ghost_fs", s(C::GreaterEqual, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("grain_vs grain_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("halo_vs halo_fs", s(C::GreaterEqual, false, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("impostor_vs impostor_fs", s(C::Greater, true, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("mesh_shadow_vs ", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("mesh_shadow_vs shadow_alpha_fs", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("mesh_vs mesh_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("orb_vs orb_fs", s(C::GreaterEqual, false, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("over_vs over_fs", s(C::Always, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("rail_shadow_vs ", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("rail_vs mesh_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("ribbon_vs ribbon_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("rider_shadow_vs ", s(C::LessEqual, true, P::Triangle, M::None, false, true, [1065353216, 1069547520, 1008981770])),
    ("rider_vs mesh_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("rush_vs grain_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("shade_vs shade_fs", s(C::Always, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("shell_vs dust_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("smoke_vs dust_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("spark_vs grain_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("spark_vs spark_fs", s(C::GreaterEqual, false, P::TriangleStrip, M::None, true, false, [0, 0, 0])),
    ("star_vs grain_fs", s(C::Greater, false, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("terrain_vs terrain_fs", s(C::Greater, true, P::Triangle, M::None, true, false, [0, 0, 0])),
    ("treeshadow_vs treeshadow_fs", s(C::Always, false, P::TriangleStrip, M::None, false, false, [0, 0, 0])),
    ("ui_vs ui_glow_fs", s(C::Always, false, P::TriangleStrip, M::None, false, false, [0, 0, 0])),
    ("ui_vs ui_scrim_fs", s(C::Always, false, P::TriangleStrip, M::None, false, false, [0, 0, 0])),
    ("ui_vs ui_shape_fs", s(C::Always, false, P::TriangleStrip, M::None, false, false, [0, 0, 0])),
];
