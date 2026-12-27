//! Rider outfits: dyes of the clothes and the design of the board or skis. An outfit has no models of its
//! own.
//!
//! The dye of a vertex is written in the model (`mesh::Dye`), and here is what each one is dyed into. The
//! shader multiplies the vertex colour by the ratio of the new colour to the old one, so folds, wear and
//! knitting stay in place, and the usual outfit is a one, that is, exactly what the model has.
//!
//! The names (`key`) are in the saves and do not change after a release. A new outfit is a row in `OUTFITS`.
use crate::{
    lang::{Text, t},
    level::Character,
    mesh::{DYES, Dye},
};
use glam::{Vec3, Vec4};

/// What opens an outfit. The number is fixed, not a share: new levels and journal entries will not lock what
/// is already open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Nothing,
    /// This many goals over all levels together.
    Goals(u8),
    /// This many places and tricks in the journal.
    Places(u8),
    Tricks(u8),
    /// An evening by the fire in the village.
    Campfire,
}

type Rgb = [f32; 3];
/// Dyes in the order of `Dye`: eleven for the clothes, thirteen for the board. Linear RGB, as in the model
/// materials.
type Cloth = [Rgb; 11];
type Board = [Rgb; 13];
const _: () = assert!(1 + 11 + 13 == Dye::Base as usize + 1 && DYES > Dye::Base as usize);

#[derive(Debug)]
pub struct Outfit {
    pub key: &'static str,
    pub name: Text,
    pub need: Need,
    /// One per rider, in the order of `Character::ALL`.
    cloth: [Cloth; 2],
    board: Board,
}

/// The outfit on a rider. `shut`: still locked and seen only as a silhouette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Look {
    pub outfit: u8,
    pub shut: bool,
}

/// The colours the models really have: the same numbers as in `models::rider` and `models::ski`.
const PLAIN: [Cloth; 2] = [
    [[0.60, 0.145, 0.045], [0.34, 0.075, 0.026], [0.72, 0.42, 0.13], [0.75, 0.66, 0.50], [0.072, 0.083, 0.115], [0.68, 0.55, 0.36], [0.50, 0.09, 0.05], [0.62, 0.07, 0.045], [0.62, 0.07, 0.045], [0.80, 0.62, 0.40], [0.16, 0.19, 0.12]],
    [[0.075, 0.235, 0.275], [0.0425, 0.133, 0.156], [0.72, 0.42, 0.13], [0.75, 0.66, 0.50], [0.072, 0.083, 0.115], [0.62, 0.17, 0.045], [0.80, 0.66, 0.45], [0.86, 0.46, 0.11], [0.62, 0.07, 0.045], [0.80, 0.62, 0.40], [0.16, 0.19, 0.12]],
];
const SUNSET: Board = [
    [0.86, 0.46, 0.11], [0.80, 0.66, 0.45], [0.80, 0.66, 0.45], [0.085, 0.215, 0.255], [0.72, 0.72, 0.68], [0.045, 0.13, 0.16], [0.78, 0.40, 0.10], [0.70, 0.30, 0.09], [0.032, 0.085, 0.115],
    [0.62, 0.25, 0.07], [0.82, 0.70, 0.50], [0.78, 0.40, 0.12], [0.60, 0.22, 0.06],
];

/// Clothes: jacket, its hem and cuffs, yoke, band, trousers, hat, its pattern, pompom (the sun on the
/// helmet), scarf, its stripes, backpack. Board: sun, ring, stripes at the tail, rocks, snow, two waves,
/// tail, sky, sidewall, letters, rays, base. The design is also changed by painting what is not needed in the
/// colour of its neighbour: that is how the sun, the mountains or the waves leave the board.
pub const OUTFITS: [Outfit; 6] = [
    Outfit { key: "sunset", name: t("Как всегда", "As always"), need: Need::Nothing, cloth: PLAIN, board: SUNSET },
    // Knitted stripes on pale birch.
    Outfit {
        key: "wool",
        name: t("Шерсть", "Wool"),
        need: Need::Goals(3),
        cloth: [
            [[0.40, 0.21, 0.085], [0.20, 0.09, 0.038], [0.72, 0.57, 0.36], [0.50, 0.095, 0.05], [0.090, 0.050, 0.034], [0.52, 0.095, 0.05], [0.76, 0.62, 0.42], [0.78, 0.66, 0.46], [0.70, 0.54, 0.32], [0.30, 0.11, 0.05], [0.20, 0.10, 0.05]],
            [[0.48, 0.29, 0.135], [0.26, 0.13, 0.055], [0.19, 0.080, 0.036], [0.78, 0.64, 0.43], [0.105, 0.058, 0.040], [0.70, 0.55, 0.34], [0.52, 0.095, 0.05], [0.52, 0.095, 0.05], [0.55, 0.095, 0.05], [0.80, 0.64, 0.42], [0.22, 0.11, 0.055]],
        ],
        board: [
            [0.70, 0.52, 0.31], [0.70, 0.52, 0.31], [0.24, 0.09, 0.040], [0.52, 0.10, 0.05], [0.70, 0.52, 0.31], [0.70, 0.52, 0.31], [0.52, 0.10, 0.05], [0.24, 0.09, 0.040], [0.70, 0.52, 0.31],
            [0.34, 0.16, 0.065], [0.80, 0.66, 0.45], [0.60, 0.40, 0.20], [0.46, 0.10, 0.05],
        ],
    },
    // Wooded hills under a pale moon, no waves.
    Outfit {
        key: "pine",
        name: t("Хвоя", "Pine"),
        need: Need::Places(6),
        cloth: [
            [[0.050, 0.185, 0.080], [0.026, 0.090, 0.044], [0.50, 0.37, 0.095], [0.75, 0.66, 0.50], [0.120, 0.068, 0.040], [0.70, 0.57, 0.38], [0.055, 0.20, 0.090], [0.55, 0.085, 0.05], [0.56, 0.085, 0.05], [0.78, 0.63, 0.42], [0.24, 0.125, 0.060]],
            [[0.130, 0.255, 0.070], [0.065, 0.130, 0.040], [0.70, 0.59, 0.40], [0.55, 0.095, 0.05], [0.120, 0.068, 0.040], [0.055, 0.19, 0.085], [0.78, 0.66, 0.46], [0.86, 0.46, 0.11], [0.78, 0.42, 0.10], [0.060, 0.17, 0.080], [0.24, 0.125, 0.060]],
        ],
        board: [
            [0.80, 0.68, 0.46], [0.12, 0.26, 0.10], [0.80, 0.68, 0.46], [0.045, 0.16, 0.070], [0.24, 0.38, 0.13], [0.025, 0.085, 0.045], [0.025, 0.085, 0.045], [0.34, 0.17, 0.070], [0.12, 0.26, 0.10],
            [0.34, 0.17, 0.070], [0.80, 0.68, 0.46], [0.24, 0.38, 0.13], [0.055, 0.19, 0.085],
        ],
    },
    // A single warm light on dark wood.
    Outfit {
        key: "lantern",
        name: t("Фонарь", "Lantern"),
        need: Need::Goals(10),
        cloth: [
            [[0.80, 0.42, 0.070], [0.45, 0.18, 0.034], [0.22, 0.080, 0.034], [0.85, 0.72, 0.48], [0.110, 0.055, 0.040], [0.26, 0.095, 0.038], [0.84, 0.48, 0.10], [0.84, 0.48, 0.10], [0.80, 0.66, 0.42], [0.30, 0.10, 0.040], [0.17, 0.085, 0.050]],
            [[0.74, 0.35, 0.052], [0.40, 0.15, 0.030], [0.80, 0.67, 0.44], [0.26, 0.090, 0.036], [0.150, 0.062, 0.034], [0.80, 0.42, 0.070], [0.26, 0.090, 0.036], [0.90, 0.76, 0.50], [0.24, 0.050, 0.080], [0.84, 0.48, 0.10], [0.17, 0.085, 0.050]],
        ],
        board: [
            [0.90, 0.56, 0.13], [0.90, 0.72, 0.40], [0.90, 0.72, 0.40], [0.15, 0.058, 0.026], [0.15, 0.058, 0.026], [0.15, 0.058, 0.026], [0.21, 0.085, 0.036], [0.82, 0.44, 0.080], [0.15, 0.058, 0.026],
            [0.70, 0.36, 0.070], [0.90, 0.72, 0.40], [0.82, 0.44, 0.080], [0.20, 0.078, 0.034],
        ],
    },
    // The last light: a pink sky, pale peaks, lilac waves.
    Outfit {
        key: "afterglow",
        name: t("Зарево", "Afterglow"),
        need: Need::Tricks(5),
        cloth: [
            [[0.44, 0.050, 0.105], [0.23, 0.028, 0.065], [0.80, 0.42, 0.25], [0.85, 0.67, 0.54], [0.120, 0.055, 0.110], [0.78, 0.57, 0.42], [0.46, 0.055, 0.105], [0.46, 0.055, 0.105], [0.80, 0.34, 0.11], [0.84, 0.66, 0.50], [0.17, 0.075, 0.120]],
            [[0.25, 0.085, 0.215], [0.130, 0.045, 0.115], [0.70, 0.21, 0.19], [0.86, 0.54, 0.27], [0.115, 0.060, 0.100], [0.48, 0.055, 0.105], [0.84, 0.66, 0.50], [0.86, 0.50, 0.18], [0.80, 0.42, 0.25], [0.44, 0.050, 0.105], [0.17, 0.075, 0.120]],
        ],
        board: [
            [0.88, 0.50, 0.17], [0.62, 0.135, 0.150], [0.86, 0.62, 0.44], [0.27, 0.080, 0.190], [0.86, 0.62, 0.52], [0.115, 0.045, 0.115], [0.27, 0.080, 0.190], [0.46, 0.055, 0.105], [0.62, 0.135, 0.150],
            [0.80, 0.34, 0.11], [0.86, 0.66, 0.50], [0.62, 0.135, 0.150], [0.27, 0.070, 0.150],
        ],
    },
    // Embers in the ash: no sun, no mountains, only heat in the waves.
    Outfit {
        key: "embers",
        name: t("Угли", "Embers"),
        need: Need::Campfire,
        cloth: [
            [[0.29, 0.135, 0.075], [0.160, 0.070, 0.042], [0.78, 0.21, 0.040], [0.88, 0.52, 0.14], [0.27, 0.075, 0.034], [0.72, 0.17, 0.040], [0.88, 0.52, 0.14], [0.88, 0.52, 0.14], [0.78, 0.21, 0.040], [0.13, 0.080, 0.070], [0.36, 0.12, 0.048]],
            [[0.31, 0.145, 0.080], [0.170, 0.075, 0.045], [0.84, 0.47, 0.11], [0.74, 0.18, 0.040], [0.30, 0.078, 0.034], [0.80, 0.42, 0.090], [0.16, 0.095, 0.080], [0.74, 0.18, 0.040], [0.84, 0.47, 0.11], [0.62, 0.13, 0.040], [0.36, 0.12, 0.048]],
        ],
        board: [
            [0.075, 0.050, 0.048], [0.075, 0.050, 0.048], [0.88, 0.52, 0.14], [0.36, 0.070, 0.030], [0.075, 0.050, 0.048], [0.075, 0.050, 0.048], [0.80, 0.24, 0.042], [0.36, 0.070, 0.030], [0.075, 0.050, 0.048],
            [0.62, 0.17, 0.040], [0.88, 0.52, 0.14], [0.36, 0.070, 0.030], [0.100, 0.062, 0.056],
        ],
    },
];

impl Outfit {
    /// The number in `OUTFITS`. An unknown name gives none: a newer release may have written it.
    pub fn find(key: &str) -> Option<usize> {
        OUTFITS.iter().position(|o| o.key == key)
    }
    /// The two colours an outfit is known by: jacket and yoke.
    pub fn swatch(&self, who: Character) -> [Vec3; 2] {
        let c = &self.cloth[who as usize];
        [c[Dye::Jacket as usize - 1].into(), c[Dye::Yoke as usize - 1].into()]
    }
    fn colors(&self, who: Character) -> impl Iterator<Item = Vec3> {
        self.cloth[who as usize].iter().chain(&self.board).map(|c| Vec3::from(*c))
    }
}

/// The silhouette of a locked outfit: the colour has almost gone into the dusk.
const SHADE: Vec3 = Vec3::new(0.026, 0.023, 0.046);
const SHADED: f32 = 0.93;
/// What the outfit does not dye (gloves, boots, face) just darkens in the silhouette.
const UNDYED: f32 = 0.12;

/// Dye multipliers for the shader, by the number of the `Dye`. For the usual outfit they are exactly ones.
pub fn dyes(who: Character, look: Look) -> [Vec4; DYES] {
    let mut out = [Vec4::ONE; DYES];
    let outfit = OUTFITS.get(look.outfit as usize).unwrap_or(&OUTFITS[0]);
    if look.shut {
        out[0] = Vec3::splat(UNDYED).extend(1.0);
    }
    for ((k, old), new) in out[1..].iter_mut().zip(OUTFITS[0].colors(who)).zip(outfit.colors(who)) {
        *k = (if look.shut { new.lerp(SHADE, SHADED) } else { new } / old).extend(1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usual_look_is_untouched() {
        for who in Character::ALL {
            assert_eq!(dyes(who, Look::default()), [Vec4::ONE; DYES], "the old look, bit for bit");
            assert_eq!(dyes(who, Look { outfit: 200, shut: false }), [Vec4::ONE; DYES]);
        }
    }

    /// On snow, at dusk and in a blizzard a rider is recognised by patches of different lightness.
    #[test]
    fn every_look_can_be_seen() {
        let lum = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
        for (i, o) in OUTFITS.iter().enumerate() {
            assert!(OUTFITS[..i].iter().all(|p| p.key != o.key && p.name != o.name));
            assert!(o.key.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
            assert_eq!(o.need == Need::Nothing, i == 0, "only the usual one is open from the start");
            for who in Character::ALL {
                let c: Vec<Vec3> = o.colors(who).collect();
                assert!(c.iter().all(|c| c.min_element() >= 0.02 && c.max_element() <= 0.95), "{}", o.key);
                let at = |d: Dye| lum(c[d as usize - 1]);
                assert!(at(Dye::Jacket) < 0.55 && at(Dye::Pants) < 0.25, "{}: blends into the snow", o.key);
                let body = [Dye::Jacket, Dye::Yoke, Dye::Band, Dye::Hat, Dye::Scarf].map(at);
                let (lo, hi) = body.iter().fold((9.0f32, 0.0f32), |(a, b), l| (a.min(*l), b.max(*l)));
                assert!(hi > 0.25 && hi / lo > 2.5, "{}: cannot be seen at night, {body:?}", o.key);
                // A warm palette: blue dominates nowhere.
                assert!(i == 0 || c.iter().all(|c| c.z <= c.x.max(c.y) * 1.05), "{}: a cold colour", o.key);
            }
        }
    }
}
