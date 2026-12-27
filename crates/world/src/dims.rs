//! Model sizes that placement and colliders depend on. All in metres at scale = 1.
use glam::Vec3;

/// Half extents of the log walls (without the eaves) and the height of the ridge.
pub const CABIN_SMALL: Vec3 = Vec3::new(2.5, 4.9, 3.0);
pub const CABIN_LARGE: Vec3 = Vec3::new(4.0, 6.8, 5.0);
pub const CHAPEL: Vec3 = Vec3::new(3.0, 12.0, 5.0);
pub const STATION: Vec3 = Vec3::new(3.0, 4.5, 5.0);
/// The chimney top relative to the centre of the house (local).
pub const CHIMNEY_SMALL: Vec3 = Vec3::new(1.1, 6.1, 0.9);
pub const CHIMNEY_LARGE: Vec3 = Vec3::new(1.7, 8.2, 1.5);

/// A lift pylon: height of the rollers and half the distance between the cables. The cable runs along
/// local Z.
pub const PYLON_TOP: f32 = 9.0;
pub const PYLON_HALF_GAUGE: f32 = 2.0;
/// A chair hangs rather than stands: `pos` is the underside of the seat, and the clamp on the cable
/// is this far straight above it.
pub const CHAIR_HANG: f32 = 2.6;
/// The bridge: its deck runs along local X, `pos` is at snow level on the banks, not at the bottom
/// of the gully.
pub const BRIDGE_LEN: f32 = 14.0;
pub const BRIDGE_HALF_WIDTH: f32 = 1.2;
/// Radius of rocks A, B, C.
pub const ROCK_RADIUS: [f32; 3] = [1.0, 1.0, 1.0];
pub const LOG_HALF_LEN: f32 = 2.5;
pub const LOG_RADIUS: f32 = 0.24;
pub const POST_RADIUS: f32 = 0.055;

// --- Props of the story levels, measured from the finished models. The origin is on the snow, the face towards
// −Z, +Z downhill. ---

/// The gate: posts with stone footings at x = ±4.78, lanterns inside the span.
pub const GATE_HALF: f32 = 4.78;
pub const GATE_POST: f32 = 0.45;
pub const GATE_LAMP: Vec3 = Vec3::new(3.3, 3.32, 0.0);
/// The hall: log walls 10 × 18 m, an 8 m ridge along Z, a passage of 5.2 × 4.15 m right through. You
/// ride inside, not over the roof.
pub const HALL: Vec3 = Vec3::new(5.0, 8.0, 9.0);
pub const HALL_PASS: f32 = 2.6;
pub const HALL_LINTEL: f32 = 4.15;
/// Lamps under the tie beams, along the edges of the passage.
pub const HALL_LAMP: Vec3 = Vec3::new(2.9, 3.80, 6.8);
/// Slope of the snow under the hall: the building stands level, so the hillside is flattened into a
/// terrace.
pub const HALL_SLOPE: f32 = 0.10;
/// A shed on posts: x, ridge top, half the ridge along z. There are stacks under it, so you cannot
/// ride through.
pub const SHED: Vec3 = Vec3::new(2.75, 4.2, 4.8);
pub const SHED_EAVE: f32 = 2.5;
pub const SHED_LAMP: f32 = 2.4;
/// A shed with a ramp onto its ridge is dug into the slope: otherwise the drift in front of it
/// would be a hill.
pub const SHED_SUNK: f32 = 1.0;
/// A stack: logs along X.
pub const STACK: Vec3 = Vec3::new(2.6, 1.03, 1.6);
/// A block of ice at scale = 1: half extents.
pub const ICE: Vec3 = Vec3::new(1.0, 0.72, 0.95);
/// A serac: radius and height of the ice tower at scale = 1.
pub const SERAC: Vec3 = Vec3::new(1.5, 5.4, 1.5);
/// A section of the grotto: length along Z, half width of the passage and its height. The model is
/// sheared to the slope `ARCH_SLOPE`, so the sections stand on a straight stretch of exactly that
/// slope and meet without steps.
pub const ARCH_LEN: f32 = 12.0;
pub const ARCH_PASS: f32 = 5.6;
pub const ARCH_TOP: f32 = 6.2;
pub const ARCH_SLOPE: f32 = 0.24;
/// A fishing hole: the lantern on a peg, the position of its flame relative to the hole.
pub const HOLE_LAMP: Vec3 = Vec3::new(0.95, 1.15, 0.30);
/// A checkpoint fire: the flame is at this height.
pub const BEACON_FIRE: f32 = 1.25;
pub const BEACON_RADIUS: f32 = 0.5;
/// The den: a pile of boulders, half extents and the middle of the pile; the opening faces −Z.
pub const DEN: Vec3 = Vec3::new(3.1, 1.15, 2.4);
pub const DEN_BACK: f32 = 0.8;
pub const SNOWGUN_RADIUS: f32 = 0.6;
/// The snowcat and the sleigh: half extents of the body, moving towards +Z.
pub const GROOMER: Vec3 = Vec3::new(2.1, 1.45, 3.4);
pub const SLEIGH: Vec3 = Vec3::new(0.8, 0.8, 1.7);
/// The rope bridge: origin in the middle, deck along Z, ends at y = 0, the middle sags. The posts on
/// the banks are at x = ±1.1.
pub const ROPE_HALF: f32 = 8.0;
pub const ROPE_SAG: f32 = 0.45;
pub const ROPE_WIDTH: f32 = 1.6;
pub const ROPE_POST: Vec3 = Vec3::new(1.1, 1.42, 8.22);
