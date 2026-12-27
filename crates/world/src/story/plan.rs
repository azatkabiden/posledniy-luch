//! The plan of the mountain: one descent from the summit to the village, in sections of two
//! kilometres. All places are given as (level number, metres from its start, offset from the axis; +
//! is screen −right).
use crate::curve::{Table, bell, mix, smooth};
use crate::dims::*;
use crate::layout::{Kicker, Layout, PISTE_HALF, Street, Trail};
use crate::relief::vn;
use core3d::level::{LevelId, RailKind, StageProp};
use glam::{Vec2, vec2};

/// Sections of the mountain from top to bottom. This is geography, not the order of the story: that is
/// set by the level table in `core`.
pub const SITES: [LevelId; 5] = [LevelId::Summit, LevelId::BearForest, LevelId::Avalanche, LevelId::Sawmill, LevelId::Village];
/// The lowest section, with the village.
pub const LAST: usize = SITES.len() - 1;
/// Z of the summit and the length of a level. The village stays where it is in Free Ride.
pub const TOP: f32 = -6400.0;
pub const LEN: f32 = 2000.0;
pub const END: f32 = TOP + SITES.len() as f32 * LEN;
/// Gates stand on both sides of a border: first the finish of one level, then the start of the
/// next.
pub const GATE: f32 = 13.0;

pub fn start(k: usize) -> f32 {
    TOP + LEN * k as f32
}
pub fn number(id: LevelId) -> Option<usize> {
    SITES.iter().position(|l| *l == id)
}
/// The rectangle of a level's grid, a multiple of the far grid's step.
pub fn window(k: usize) -> (Vec2, Vec2) {
    (vec2(-448.0, start(k) - 160.0), vec2(448.0, start(k) + 2384.0))
}

/// The shape of a bump along the path, `t` is metres from the lip (positive downhill).
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// A run-up of length `run`, cut off over `face` metres.
    Kick { run: f32, face: f32 },
    /// A ledge: the slope is raised imperceptibly and then breaks off.
    Drop { run: f32, face: f32 },
    /// A crevasse: starts after `from`, `wide` across. Its far wall is nowhere steeper than the slope, so
    /// there is nowhere to get stuck.
    Trench { from: f32, wide: f32 },
    /// A drift behind a house: softens the jump off the roof. It is also the lower bank under the bridge. It grows over
    /// `rise` metres, then fades out.
    Drift { rise: f32, run: f32 },
    /// The terrace under the hall: for `long` metres both ways the slope is gentler by `h`, then it
    /// catches up.
    Terrace { long: f32 },
}
#[derive(Clone, Copy, Debug)]
pub struct Bump {
    pub z: f32,
    pub off: f32,
    pub h: f32,
    pub half: f32,
    /// Width of the smooth edge at the side.
    pub fade: f32,
    pub shape: Shape,
}
impl Bump {
    pub fn at(&self, s: f32, t: f32) -> f32 {
        let side = 1.0 - smooth(self.half, self.half + self.fade, (s - self.off).abs());
        if side <= 0.0 {
            return 0.0;
        }
        side * match self.shape {
            Shape::Kick { run, face } => {
                let up = if t < 0.0 {
                    let r = (t / run + 1.0).max(0.0);
                    r * r * (1.0 + 0.25 * (1.0 - r))
                } else {
                    1.0 - smooth(0.0, face, t)
                };
                // A dip before the run-up hints at the spot; small ramps onto rails do not have it.
                let dip = if self.h > 0.9 { -0.22 * bell((t + run + 5.0) / 7.0) } else { 0.0 };
                self.h * up + dip
            }
            Shape::Drop { run, face } => self.h * smooth(-run, 0.0, t) * (1.0 - smooth(0.0, face, t)),
            Shape::Trench { from, wide } => -self.h * smooth(from, from + 0.35 * wide, t) * (1.0 - smooth(from + 0.40 * wide, from + wide, t)),
            Shape::Terrace { long } => self.h * t * (1.0 - smooth(0.8 * long, long + 34.0, t.abs())),
            Shape::Drift { rise, run } => self.h * smooth(-rise, 0.0, t) * (1.0 - smooth(0.0, run, t)),
        }
    }
    /// The stretch of the path where the profile waves are silent.
    pub fn calm(&self) -> (f32, f32) {
        match self.shape {
            Shape::Kick { run, .. } => (-run - 12.0, if self.h > 0.9 { 34.0 + 14.0 * self.h } else { 4.0 }),
            Shape::Drop { run, .. } => (-0.7 * run, 60.0),
            Shape::Trench { from, wide } => (-20.0, from + wide + 20.0),
            Shape::Drift { run, .. } => (-10.0, run + 10.0),
            Shape::Terrace { long } => (-long - 34.0, long + 34.0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RailSpec {
    pub kind: RailKind,
    pub z: f32,
    pub off: f32,
    pub len: f32,
    pub width: f32,
    /// Height of the top above the snow: at the start, in the middle, at the end.
    pub top: [f32; 3],
}
/// A shed with a ramp onto its ridge.
#[derive(Clone, Copy, Debug)]
pub struct Roof {
    /// The middle of the house.
    pub z: f32,
    pub off: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub kind: StageProp,
    pub z: f32,
    pub off: f32,
    pub turn: f32,
    pub scale: f32,
}
/// A pine that will fall: it stands at the edge of the clearing, its top lands past the axis, but a passage
/// remains by the other edge.
#[derive(Clone, Copy, Debug)]
pub struct Faller {
    pub z: f32,
    pub side: f32,
    pub off: f32,
    pub tall: f32,
    /// How far downhill it falls, as a tangent to the crosswise direction.
    pub lead: f32,
}
/// A rock island in the middle of the couloir.
#[derive(Clone, Copy, Debug)]
pub struct Island {
    pub z: f32,
    pub off: f32,
    pub r: f32,
    pub long: f32,
}

pub struct Plan {
    pub l: Layout,
    pub bumps: Vec<Bump>,
    pub rails: Vec<RailSpec>,
    pub roofs: Vec<Roof>,
    pub items: Vec<Item>,
    pub fallers: Vec<Faller>,
    pub islands: Vec<Island>,
    /// The start of the rope bridge: place and offset. The main line runs beside it, along the
    /// hollow.
    pub bridge: (f32, f32),
    /// Half the clearing, without its bends.
    base: Table,
    /// The even strip by the axis with no mounds.
    pub flat: Table,
    /// Local widenings: (z, side, metres, length).
    rooms: Vec<(f32, f32, f32, f32)>,
}

/// Slope along the path: keys inside the levels. Gentler before jumps, steeper after them.
const SLOPE: [&[(f32, f32)]; SITES.len()] = [
    &[
        (40.0, 0.25), (180.0, 0.31), (310.0, 0.26), (365.0, 0.37), (490.0, 0.32), (608.0, 0.26), (670.0, 0.38), (800.0, 0.33), (910.0, 0.26), (985.0, 0.40), (1120.0, 0.32),
        (1262.0, 0.29), (1335.0, 0.43), (1480.0, 0.30), (1612.0, 0.25), (1690.0, 0.47), (1800.0, 0.34), (1900.0, 0.22),
    ],
    &[
        (90.0, 0.27), (200.0, 0.33), (322.0, 0.26), (390.0, 0.38), (520.0, 0.31), (632.0, 0.26), (700.0, 0.39), (850.0, 0.32), (992.0, 0.26), (1062.0, 0.40), (1220.0, 0.32),
        (1372.0, 0.26), (1440.0, 0.38), (1570.0, 0.31), (1692.0, 0.26), (1770.0, 0.39), (1885.0, 0.24),
    ],
    &[
        (90.0, 0.28), (200.0, 0.42), (300.0, 0.50), (405.0, 0.48), (480.0, 0.61), (600.0, 0.50), (712.0, 0.46), (800.0, 0.63), (905.0, 0.50), (985.0, 0.62), (1100.0, 0.51),
        (1198.0, 0.46), (1290.0, 0.63), (1410.0, 0.50), (1480.0, 0.61), (1543.0, 0.48), (1600.0, 0.60), (1648.0, 0.46), (1712.0, 0.52), (1800.0, 0.27), (1890.0, 0.20),
    ],
    &[
        (80.0, 0.22), (180.0, 0.26), (600.0, 0.25), (690.0, 0.23), (745.0, 0.30), (960.0, 0.27), (1165.0, 0.23), (1225.0, 0.31), (1310.0, 0.27), (1370.0, 0.27), (1460.0, 0.26),
        (1770.0, 0.23), (1830.0, 0.29), (1900.0, 0.20),
    ],
    &[
        (80.0, 0.25), (190.0, 0.21), (260.0, 0.26), (560.0, 0.20), (640.0, 0.26), (978.0, 0.20), (1042.0, 0.25), (1320.0, 0.19), (1390.0, 0.24), (1635.0, 0.185), (1705.0, 0.22),
        (1860.0, 0.165), (1930.0, 0.135), (2010.0, 0.012), (2070.0, 0.0), (2140.0, -0.035), (2200.0, 0.02), (2390.0, 0.20), (3000.0, 0.24), (3300.0, 0.05), (4400.0, 0.0),
    ],
];

const ROUTE: [&[(f32, f32)]; SITES.len()] = [
    &[(0.0, 0.0), (250.0, -26.0), (520.0, 26.0), (800.0, -28.0), (1060.0, 18.0), (1290.0, -4.0), (1500.0, -2.0), (1640.0, 0.0), (1790.0, 2.0)],
    // The snake: jumps stand at the inflections, where the path is straight.
    &[
        (0.0, 0.0), (120.0, -9.0), (270.0, 18.0), (420.0, -20.0), (580.0, 20.0), (730.0, -20.0), (835.0, 9.0), (940.0, -16.0), (1090.0, 20.0), (1205.0, -14.0), (1320.0, 16.0),
        (1470.0, -20.0), (1560.0, 7.0), (1640.0, -12.0), (1790.0, 16.0), (1900.0, 2.0),
    ],
    &[(0.0, 0.0), (200.0, 0.0), (430.0, -26.0), (700.0, 20.0), (1000.0, -24.0), (1300.0, 22.0), (1550.0, -6.0), (1760.0, 26.0), (1900.0, 34.0)],
    &[(0.0, 33.0), (150.0, 17.0), (340.0, -9.0), (560.0, 9.0), (760.0, -7.0), (980.0, 9.0), (1180.0, -9.0), (1345.0, -3.0), (1480.0, 9.0), (1640.0, -10.0), (1820.0, 8.0)],
    &[
        (0.0, 5.0), (250.0, -18.0), (500.0, 20.0), (720.0, -16.0), (920.0, -14.0), (1110.0, 22.0), (1250.0, 9.0), (1410.0, -18.0), (1540.0, -28.0), (1760.0, 6.0), (1960.0, 4.0), (2300.0, 4.0),
    ],
];

pub const STREET: Street = Street { lamps: (END - 1590.0, END - 60.0), step: 14.0, side: 12.2, yard: (END - 1620.0, END - 30.0), finish: END, on_at: (0.805, 0.955) };
/// The story's lamps stand further apart than in Free Ride: rails need room on the corduroy.
pub const PISTE: f32 = PISTE_HALF + STREET.side - crate::layout::LAMP_SIDE;

impl Plan {
    pub fn new() -> Self {
        use RailKind::*;
        use StageProp::*;
        let keys = |set: &[&[(f32, f32)]; SITES.len()]| -> Vec<(f32, f32)> { set.iter().enumerate().flat_map(|(k, v)| v.iter().map(move |(d, x)| (start(k) + d, *x))).collect() };
        let mut x = keys(&ROUTE);
        x.insert(0, (TOP - 1200.0, 0.0));
        let route = Trail { x: Table::spline(&x), half: 11.0 };

        let mut bumps: Vec<Bump> = vec![];
        let kick = |k: usize, d: f32, off: f32, h: f32, half: f32, run: f32| Bump { z: start(k) + d, off, h, half, fade: 5.0, shape: Shape::Kick { run, face: 4.2 + 2.0 * h } };
        let shelf = |k: usize, d: f32, off: f32, h: f32, half: f32| Bump { z: start(k) + d, off, h, half, fade: 9.0, shape: Shape::Drop { run: 62.0, face: 2.6 + 0.6 * h } };
        // 1. The Summit: each one bigger than the last, the main one at the end.
        bumps.extend([kick(0, 335.0, 0.0, 1.0, 8.0, 14.0), kick(0, 635.0, 0.0, 1.5, 8.0, 15.5), kick(0, 940.0, 0.0, 2.1, 8.0, 17.0), kick(0, 645.0, -30.0, 1.1, 6.0, 14.0), kick(0, 1135.0, 34.0, 1.5, 6.0, 15.0)]);
        bumps.extend([shelf(0, 1290.0, 0.0, 3.2, 26.0), kick(0, 1640.0, 0.0, 3.0, 9.0, 20.0)]);
        // 2. Bear Woods.
        for (d, h) in [(345.0, 1.4), (655.0, 1.5), (1015.0, 1.7), (1395.0, 1.4), (1715.0, 1.7)] {
            bumps.push(kick(1, d, 0.0, h, 4.5, 11.0 + 3.0 * h));
        }
        // 3. Avalanche: crevasses, drops.
        for d in [430.0, 930.0, 1432.0] {
            bumps.push(kick(2, d, 0.0, 1.2, 14.0, 14.0));
            bumps.push(Bump { z: start(2) + d, off: 0.0, h: 2.3, half: 22.0, fade: 10.0, shape: Shape::Trench { from: 2.0, wide: 14.0 } });
        }
        bumps.extend([shelf(2, 735.0, 0.0, 2.6, 11.0), shelf(2, 1220.0, 0.0, 3.0, 12.0), shelf(2, 1562.0, 0.0, 2.4, 13.0), kick(2, 1668.0, 0.0, 1.3, 7.0, 14.0)]);
        // 4. The Old Sawmill and 5. the village: jumps between the lines of rails.
        bumps.extend([kick(3, 712.0, 0.0, 1.4, 6.0, 15.0), kick(3, 1190.0, 0.0, 1.5, 6.0, 15.5), kick(3, 1795.0, 0.0, 1.4, 6.0, 15.0)]);
        for (d, h) in [(215.0, 1.2), (590.0, 1.2), (1002.0, 1.2), (1345.0, 1.2), (1665.0, 1.2)] {
            bumps.push(kick(4, d, 0.0, h, 4.0, 14.0));
        }

        // --- rails ---
        let rail = |k: usize, kind: RailKind, d: f32, off: f32, len: f32| RailSpec {
            kind,
            z: start(k) + d,
            off,
            len,
            width: match kind {
                Steel => 0.08,
                Box => 0.60,
                Log => 0.50,
                Edge => 0.30,
            },
            top: match kind {
                Steel => [0.42, 0.62, 0.50],
                Box => [0.40, 0.50, 0.42],
                _ => [0.40, 0.55, 0.45],
            },
        };
        let mut rails = vec![
            // The first meeting, on the summit: a low wide box beside the course.
            rail(0, Box, 1500.0, 12.0, 10.0), rail(0, Log, 1838.0, -9.0, 12.0),
            // Windfall in the forest.
            rail(1, Log, 505.0, 6.2, 12.0), rail(1, Log, 838.0, -6.2, 14.0), rail(1, Log, 1152.0, 6.2, 12.0), rail(1, Log, 1562.0, -6.2, 13.0), rail(1, Log, 1835.0, 5.6, 14.0),
            rail(2, Log, 1870.0, 7.0, 12.0),
        ];
        // The sawmill: left and right lines, 18–24 m between rails. The middle of the yard is always free.
        for (kind, d, off, len) in [
            (Box, 165.0, 6.0, 10.0), (Log, 212.0, -7.0, 12.0),
            (Steel, 285.0, 8.0, 14.0), (Steel, 320.0, 8.0, 16.0), (Box, 357.0, 8.0, 12.0), (Log, 300.0, -8.5, 13.0), (Steel, 335.0, -8.5, 18.0),
            (Steel, 470.0, 7.5, 20.0), (Box, 512.0, 7.5, 14.0), (Log, 482.0, -8.0, 12.0), (Steel, 516.0, -8.0, 18.0),
            (Steel, 985.0, 8.0, 16.0), (Log, 1023.0, 8.0, 18.0), (Box, 1010.0, -8.5, 14.0), (Steel, 1046.0, -8.5, 16.0),
            (Steel, 1555.0, 7.5, 18.0), (Steel, 1595.0, 7.5, 22.0), (Box, 1565.0, -8.0, 14.0), (Box, 860.5, 15.1, 14.0), (Log, 1601.0, -8.0, 16.0), (Steel, 1860.0, 5.5, 14.0),
        ] {
            rails.push(rail(3, kind, d, off, len));
        }
        for (kind, d, off, len) in [
            (Steel, 330.0, 7.2, 14.0), (Steel, 366.0, 7.2, 16.0), (Box, 455.0, -7.2, 12.0), (Steel, 490.0, -7.2, 14.0), (Steel, 700.0, 7.2, 18.0), (Box, 740.0, 7.2, 14.0),
            (Steel, 838.0, -7.2, 22.0), (Box, 1070.0, -7.2, 12.0), (Steel, 1105.0, -7.2, 18.0), (Steel, 1235.0, 7.2, 16.0), (Steel, 1480.0, -7.2, 18.0), (Steel, 1555.0, 7.2, 24.0),
            (Box, 1790.0, -7.0, 14.0),
        ] {
            rails.push(rail(4, kind, d, off, len));
        }
        for r in &rails {
            // A snow ramp level with the top of the rail.
            bumps.push(Bump { z: r.z - 0.3, off: r.off, h: r.top[0] - 0.04, half: 1.2 + 0.5 * r.width, fade: 1.6, shape: Shape::Kick { run: 7.0, face: 1.5 } });
        }

        // --- roofs: snow comes up to the ridge from above, the house is open at the bottom ---
        let mut roofs = vec![];
        let mut ramps = vec![];
        for (k, d, off) in [(3, 590.0, 14.0), (3, 800.0, -14.0), (3, 925.0, -14.0), (4, 868.0, 18.5), (4, 1420.0, -18.5)] {
            let z = start(k) + d;
            roofs.push(Roof { z, off });
            ramps.push(bumps.len());
            bumps.push(Bump { z: z - SHED.z - 0.2, off, h: 1.5, half: 2.6, fade: 3.4, shape: Shape::Kick { run: 19.0, face: 2.0 } });
            bumps.push(Bump { z: z + SHED.z, off, h: 1.9, half: SHED.x + 1.5, fade: 7.0, shape: Shape::Drift { rise: 9.0, run: 34.0 } });
        }
        // Halls to ride through: the snow inside is almost level.
        for (d, off) in HALLS {
            bumps.push(Bump { z: start(3) + d, off, h: 0.0, half: 5.6, fade: 10.0, shape: Shape::Terrace { long: HALL.z } });
        }
        // The rope bridge over the hollow: its deck is level, so the lower bank is built up to its height. The main
        // line runs beside it on even snow.
        let bridge = (start(3) + 1335.0, 16.0);
        bumps.push(Bump { z: bridge.0, off: bridge.1, h: 2.1, half: 4.0, fade: 8.5, shape: Shape::Trench { from: 0.4, wide: 2.0 * ROPE_HALF + 1.0 } });
        let bank = bumps.len();
        bumps.push(Bump { z: bridge.0 + 2.0 * ROPE_HALF + 0.4, off: bridge.1, h: 4.0, half: 2.2, fade: 9.0, shape: Shape::Drift { rise: 5.5, run: 58.0 } });

        let islands = vec![Island { z: start(2) + 605.0, off: 17.0, r: 8.0, long: 42.0 }, Island { z: start(2) + 1105.0, off: -17.5, r: 8.5, long: 44.0 }];

        // Local widenings: by the logs, the den, the islands, clearings for the sun.
        let mut rooms: Vec<(f32, f32, f32, f32)> = vec![];
        for r in &rails {
            if r.z < start(2) || r.z > start(LAST) - 200.0 {
                rooms.push((r.z + 0.4 * r.len, r.off.signum(), 5.0, 26.0));
            }
        }
        for (d, side, wide, len) in [(210.0, -1.0, 9.0, 30.0), (298.0, 1.0, 8.0, 20.0), (770.0, 1.0, 9.0, 26.0), (1280.0, -1.0, 9.0, 28.0)] {
            rooms.push((start(1) + d, side, wide, len));
        }
        // The clearing widens after jumps: riders leave an arc at an angle.
        for d in [345.0, 655.0, 1015.0, 1395.0, 1715.0] {
            rooms.extend([(start(1) + d + 38.0, 1.0, 5.0, 24.0), (start(1) + d + 38.0, -1.0, 5.0, 24.0)]);
        }
        for i in &islands {
            rooms.push((i.z, i.off.signum(), 22.0, 74.0));
        }
        // The sawmill's yards are wider than the road between them.
        for (d, side, wide, len) in [(330.0, 1.0, 13.0, 46.0), (500.0, -1.0, 9.0, 40.0), (870.0, 1.0, 12.0, 52.0), (850.0, -1.0, 8.0, 60.0), (1060.0, -1.0, 13.0, 44.0), (1505.0, -1.0, 17.0, 40.0), (1355.0, 1.0, 9.0, 34.0), (1590.0, 1.0, 11.0, 44.0)] {
            rooms.push((start(3) + d, side, wide, len));
        }
        // Rock gates squeeze the couloir from both sides.
        for d in [335.0, 850.0, 1345.0] {
            rooms.extend([(start(2) + d, 1.0, -14.0, 17.0), (start(2) + d, -1.0, -14.0, 17.0)]);
        }

        let table = |v: &[(f32, f32)]| Table::ease(v);
        let s = start;
        let base = table(&[
            (s(0) - 1300.0, 42.0), (s(0) + 1700.0, 42.0), (s(1) - 60.0, 12.0), (s(1) + 70.0, 7.4), (s(2) - 60.0, 7.4), (s(2) + 60.0, 10.0), (s(2) + 220.0, 23.0), (s(3) - 330.0, 23.0),
            (s(3) - 160.0, 13.0), (s(3) + 60.0, 9.0), (s(3) + 150.0, 20.0), (s(3) + 640.0, 20.0), (s(3) + 700.0, 11.0), (s(3) + 770.0, 24.0), (s(3) + 1120.0, 20.0), (s(3) + 1200.0, 11.0),
            (s(3) + 1300.0, 17.0), (s(3) + 1390.0, 17.0), (s(3) + 1460.0, 20.0), (s(3) + 1690.0, 20.0), (s(3) + 1790.0, 10.5), (s(4) + 150.0, 10.5), (s(4) + 380.0, 16.0), (END + 2400.0, 16.0),
        ]);
        let flat = table(&[
            (s(0) - 1300.0, 9.0), (s(1) - 200.0, 9.0), (s(1), 6.5), (s(2), 6.5), (s(2) + 200.0, 12.0), (s(3) - 200.0, 12.0), (s(3) + 60.0, 8.0), (s(3) + 160.0, 17.0), (s(3) + 1690.0, 17.0),
            (s(3) + 1800.0, 9.0), (s(4) + 200.0, 9.0), (s(4) + 380.0, 12.0), (END + 2400.0, 12.0),
        ]);

        // --- side loops ---
        let side = |k: usize, keys: &[(f32, f32)], half: f32| {
            let du = Table::spline(&keys.iter().map(|(d, u)| (s(k) + d, *u)).collect::<Vec<_>>());
            Trail { x: Table::from_fn(du.z0 as i32, du.z1() as i32, |z| route.x.at(z) + du.at(z)), half }
        };
        let trails = vec![
            side(1, &[(700.0, 0.0), (770.0, 32.0), (850.0, 66.0), (960.0, 72.0), (1060.0, 48.0), (1130.0, 14.0), (1175.0, 0.0)], 5.8),
            side(1, &[(1205.0, 0.0), (1280.0, -34.0), (1370.0, -70.0), (1480.0, -72.0), (1570.0, -40.0), (1640.0, -10.0), (1680.0, 0.0)], 5.8),
        ];
        let stream = Trail { x: Table { z0: 9.0e5, v: vec![0.0; 4] }, half: 0.0 };

        // --- props ---
        let mut items = vec![];
        let mut put = |k: usize, kind: StageProp, d: f32, off: f32, turn: f32, scale: f32| items.push(Item { kind, z: start(k) + d, off, turn, scale });
        for k in 0..5 {
            put(k, Gate, GATE, 0.0, 0.0, 1.0);
            if k > 0 {
                put(k, Gate, -GATE, 0.0, 0.0, 1.0);
                put(k, Beacon, 0.0, 8.0, 0.0, 1.0);
            }
        }
        put(4, Gate, LEN - 48.0, 0.0, 0.0, 1.0);
        put(1, Den, 298.0, 15.5, std::f32::consts::FRAC_PI_2 * 0.8, 1.0);
        for (d, off, scale) in [
            (385.0, 11.0, 1.0), (520.0, -10.0, 1.2), (560.0, 8.5, 0.9), (660.0, -9.5, 1.1), (800.0, 10.5, 1.2), (880.0, -10.0, 0.9), (1010.0, 9.5, 1.2), (1060.0, 8.0, 0.8),
            (1170.0, 11.0, 1.0), (1280.0, -11.0, 1.2), (1390.0, 10.0, 1.0), (1500.0, -9.5, 1.1), (1530.0, 10.5, 0.9), (1625.0, -10.5, 1.2),
        ] {
            put(2, IceBlock, d, off * 1.28, d * 0.7, scale);
        }
        for (d, off, turn) in [(255.0, 14.5, 0.2), (420.0, -15.0, 0.1), (760.0, 21.0, 0.0), (1110.0, 15.5, 0.3), (1470.0, 14.0, 0.0), (1525.0, 14.5, 0.1), (1660.0, -14.5, -0.2), (310.0, 22.5, 0.6), (365.0, 23.0, -0.4), (485.0, -22.0, 0.3), (905.0, 26.0, 0.5), (1045.0, -24.0, 0.2), (1482.0, -23.5, -0.5), (1575.0, 22.0, 0.1)] {
            put(3, LogStack, d, off, turn, 1.0);
        }
        for (kind, d, off, turn) in [
            (SawmillShed, 335.0, 33.0, 0.35), (SawmillShed, 385.0, 30.0, 1.2), (SawmillShed, 505.0, -31.0, -0.4), (SawmillShed, 1068.0, -32.0, -0.3), (SawmillShed, 1020.0, -31.0, 0.9),
            (SawmillShed, 1600.0, 31.0, -0.5), (SawmillShed, 1645.0, 27.0, 0.3),
        ] {
            put(3, kind, d, off, turn, 1.0);
        }
        for (d, off) in HALLS {
            put(3, SawmillHall, d, off, 0.0, 1.0);
        }
        for (d, off) in [(420.0, -15.0), (650.0, 15.5), (1290.0, 15.0)] {
            put(4, Snowgun, d, off, -0.4 * f32::signum(off), 1.0);
        }
        put(4, Groomer, 300.0, 15.5, 0.25, 1.0);
        put(4, Sleigh, 1640.0, -15.5, -0.5, 1.0);
        for (k, d, off) in [(0, 110.0, 10.0), (0, 440.0, 12.0), (0, 1180.0, 13.0), (0, 1560.0, 11.0), (2, 120.0, 6.5), (2, 330.0, 6.5), (2, 1340.0, 6.5), (2, 1740.0, 8.0), (3, 700.0, 7.5), (3, 1180.0, 7.5), (4, 130.0, 8.0)] {
            put(k, Flag, d, off, 0.0, 1.0);
            put(k, Flag, d, -off, 0.0, 1.0);
        }
        for b in &bumps {
            if matches!(b.shape, Shape::Kick { .. }) && b.h > 0.9 && b.half > 3.0 {
                items.push(Item { kind: KickerLip, z: b.z, off: b.off, turn: 0.0, scale: 1.0 });
            }
        }

        // --- profile ---
        let mut keys = keys(&SLOPE);
        for k in 1..5 {
            keys.extend([(start(k) - 38.0, 0.13), (start(k) + 28.0, 0.13)]);
        }
        // Behind the tip the mountain drops back as steeply as it does ahead.
        keys.extend([(TOP - 5200.0, -0.25), (TOP - 1800.0, -0.45), (TOP - 500.0, -0.80), (TOP - 60.0, -1.05), (TOP - 16.0, -0.40), (TOP - 5.0, 0.0), (TOP + 5.0, 0.17)]);
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        let slope = Table::ease(&keys);
        let mut quiet: Vec<(f32, f32)> = bumps.iter().filter(|b| b.half > 3.0).map(|b| (b.z + b.calm().0, b.z + b.calm().1)).collect();
        quiet.extend(rails.iter().map(|r| (r.z - 14.0, r.z + r.len + 10.0)));
        quiet.extend((0..5).map(|k| (start(k) - 70.0, start(k) + 60.0)));
        quiet.push((END - 160.0, END + 500.0));
        let open = |z: f32| quiet.iter().fold(1.0f32, |m, (a, b)| m.min(1.0 - smooth(a - 26.0, *a, z) * (1.0 - smooth(*b, b + 26.0, z))));
        let (z0, z1) = (slope.z0, slope.z1());
        let mut phase = 0.0f32;
        let g: Vec<f32> = (z0 as i32..=z1 as i32)
            .map(|z| {
                let z = z as f32;
                if z < TOP {
                    return slope.at(z);
                }
                phase += std::f32::consts::TAU / (92.0 * (1.0 + 0.27 * (z * 0.0131 + 1.0).sin()));
                let s = slope.at(z) + if z > TOP + 60.0 && z < END { 0.055 * open(z) * phase.sin() } else { 0.0 };
                s * (1.0 + route.x.slope(z).powi(2)).sqrt()
            })
            .collect();
        let mut h = vec![0.0f64; g.len()];
        for i in 1..g.len() {
            h[i] = h[i - 1] - 0.5 * (g[i] + g[i - 1]) as f64;
        }
        let village = Layout::new().profile.at(END);
        let foot = h[(END - z0) as usize];
        let profile = Table { z0, v: h.iter().map(|v| (v - foot) as f32 + village).collect() };

        // --- pines ---
        let mut plan = Self {
            l: Layout {
                route,
                profile,
                trails,
                stream,
                kickers: vec![],
                houses: vec![],
                lift: (vec2(66.0, END - 44.0), vec2(212.0, END - 1530.0)),
                bridge_z: 9.0e5,
                street: STREET,
            },
            bumps,
            rails,
            roofs,
            items,
            fallers: vec![],
            islands,
            bridge,
            base,
            flat,
            rooms,
        };
        for (i, d) in [395.0, 455.0, 575.0, 610.0, 735.0, 785.0, 890.0, 945.0, 965.0, 1080.0, 1115.0, 1220.0, 1255.0, 1330.0, 1465.0, 1510.0, 1610.0, 1650.0].into_iter().enumerate() {
            let z = start(1) + d;
            // The side without log rails and forks.
            let side = match d as i32 {
                735..=1130 => -1.0,
                1200..=1690 => 1.0,
                _ if i % 2 == 0 => 1.0,
                _ => -1.0,
            };
            let off = plan.half(z, side) + 1.3;
            let lead = 0.22 + 0.10 * (i % 3) as f32;
            // The top stops 5.4 m short of the other edge.
            let reach = off + plan.half(z + 5.0, -side) - 5.4;
            let tall = (reach * (1.0f32 + lead * lead).sqrt()).clamp(9.0, 14.5);
            plan.fallers.push(Faller { z, side, off, tall, lead });
        }
        // The height of the ramp depends on the slope under the house: the snow has to end exactly
        // at the ridge.
        for (r, i) in plan.roofs.iter().zip(ramps) {
            // The snow right at the lip is still gaining height: the extra is tuned to the grid.
            plan.bumps[i].h = SHED.y - SHED_SUNK + 0.35 - (plan.l.profile.at(plan.bumps[i].z) - plan.l.profile.at(r.z));
        }
        plan.bumps[bank].h = plan.l.profile.at(bridge.0) - plan.l.profile.at(plan.bumps[bank].z);
        for i in 0..plan.bumps.len() {
            if let Shape::Terrace { .. } = plan.bumps[i].shape {
                plan.bumps[i].h = plan.fall(plan.bumps[i].z) - HALL_SLOPE;
            }
        }
        // Houses do not take up the roofs you ride, the yard's rails or the snowcat's path.
        let mut keep: Vec<(Vec2, f32)> = plan.roofs.iter().filter(|r| r.z > start(LAST)).flat_map(|r| (-2..5).map(|i| (r.z + i as f32 * 11.0, r.off))).map(|(z, off)| (plan.point(z, off), 5.0)).collect();
        keep.extend(plan.items.iter().filter(|i| i.z > start(LAST)).map(|i| (plan.point(i.z, i.off), 4.0)));
        for (z, _) in CROSSINGS {
            keep.extend((-6..=6).map(|i| (plan.point(start(LAST) + z, i as f32 * 7.0), 4.5)));
        }
        plan.l.houses = plan.l.village((START_STREET, START_STREET + 18.0), &keep);
        plan
    }

    /// Lips you take off from: jumps and drops.
    pub fn jumps(&self) -> impl Iterator<Item = Kicker> {
        self.bumps
            .iter()
            .filter(|b| b.half > 3.0 && b.h > 0.9 && matches!(b.shape, Shape::Kick { .. } | Shape::Drop { .. }))
            .map(|b| Kicker { axis: 0, z: b.z, offset: b.off, height: b.h, half_width: b.half })
    }

    /// A point offset from the axis.
    pub fn point(&self, z: f32, off: f32) -> Vec2 {
        let s = self.l.route.x.slope(z);
        vec2(self.l.route.x.at(z), z) + vec2(1.0, -s) * (off / (1.0 + s * s).sqrt())
    }
    /// Direction of the course.
    pub fn yaw(&self, z: f32) -> f32 {
        self.l.route.x.slope(z).atan()
    }
    /// Slope of the main line without bumps, a tangent along the path.
    pub fn fall(&self, z: f32) -> f32 {
        -self.l.profile.slope(z) / (1.0 + self.l.route.x.slope(z).powi(2)).sqrt()
    }

    /// Half the clearing (in the couloir, half the floor) on one side.
    pub fn half(&self, z: f32, side: f32) -> f32 {
        let base = self.base.at(z);
        let couloir = smooth(start(2) + 80.0, start(2) + 260.0, z) * (1.0 - smooth(start(3) - 330.0, start(3) - 180.0, z));
        // The two scales are mixed after they are computed: a varying noise step would give a comb.
        let wave = |step: f32| vn(vec2(z, side * 77.0), step, 401) - 0.5;
        let mut half = base + mix(3.4 * wave(36.0), 13.0 * wave(74.0) + 6.0 * wave(29.0), couloir);
        for &(at, s, wide, len) in &self.rooms {
            if s == side && (z - at).abs() < len * 3.0 {
                half += wide * bell((z - at) / len);
            }
        }
        half
    }
    /// Metres to the edge of the clear snow: below zero inside the course, the loops and the
    /// landing corridors.
    pub fn corridor(&self, p: Vec2) -> f32 {
        let z = p.y;
        let (d, zc, l2) = self.l.route.project(p.x, z);
        let mut m = d.abs() - self.half(zc, d.signum());
        for (i, t) in self.l.trails.iter().enumerate() {
            let past = (t.x.z0 - z).max(z - t.x.z1()).max(0.0);
            if past < 12.0 {
                let q = vec2(t.project(p.x, z).0, past);
                m = m.min(q.length() - t.half - 2.0 * (vn(vec2(z, q.x.signum() * 60.0 + 500.0 * i as f32), 31.0, 402) - 0.5));
            }
        }
        for b in &self.bumps {
            let t = (zc - b.z) * l2;
            if (-40.0..130.0).contains(&t) {
                let (from, to, wide) = match b.shape {
                    Shape::Kick { run, .. } if b.half > 3.0 => (run + 14.0, 48.0 + 16.0 * b.h, b.half + 6.0),
                    Shape::Kick { run, .. } => (run + 6.0, 4.0, b.half + 2.0),
                    Shape::Drop { .. } => (24.0, 60.0, b.half + 2.0),
                    Shape::Trench { from, wide } => (6.0, from + wide + 8.0, b.half),
                    Shape::Drift { run, .. } => (0.0, run + 14.0, b.half + 1.5),
                    Shape::Terrace { long } => (long + 16.0, long + 26.0, b.half - 1.0),
                };
                m = m.min((-from - t).max(t - to).max((d - b.off).abs() - wide));
            }
        }
        for r in &self.rails {
            let t = (zc - r.z) * l2;
            m = m.min((-4.0 - t).max(t - r.len - 26.0).max((d - r.off).abs() - 3.6));
        }
        m
    }
}

/// Halls you ride through: distance from the start of level four and offset.
const HALLS: [(f32, f32); 2] = [(868.0, 14.0), (1500.0, -21.0)];
/// Where the houses of the last level begin.
const START_STREET: f32 = END - 1580.0;
/// The snowcat and the sleigh cross the street: (distance from the start of level five, speed).
pub const CROSSINGS: [(f32, f32); 3] = [(530.0, 3.2), (1180.0, 5.0), (1585.0, 3.4)];
