//! The rider's body for the cloth: capsules and rounded boxes on bones merged into one smooth
//! field. The sizes are taken from the model and are slightly larger so that the folds of the
//! jacket stay inside.
use crate::math::*;
use crate::skel::Skel;
use core3d::glam::{Quat, Vec3};
use core3d::rig::Bone;
use core3d::scene::World;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
#[derive(Clone, Copy)]
enum Kind {
    /// The ends (bone, bind pose point, radius).
    Cap([(Bone, Vec3, f32); 2]),
    Box { bone: Bone, center: Vec3, half: Vec3, round: f32 },
    /// A web between a link of the arm and the side. Without it the ribbon would thread itself
    /// between the arm and the torso. `open` is how much of it remains when the arm is moved away.
    Web { arm: [Bone; 2], side: (Bone, Vec3), open: f32, round: f32 },
}
const fn cap(a: Bone, pa: Vec3, ra: f32, b: Bone, pb: Vec3, rb: f32) -> Kind {
    Kind::Cap([(a, pa, ra), (b, pb, rb)])
}
/// A capsule and its mirrored pair.
const fn strap(z: f32, a: (f32, f32, f32), b: (f32, f32, f32)) -> Kind {
    cap(Bone::Chest, v(a.0, a.1, a.2 * z), 0.035, Bone::Chest, v(b.0, b.1, b.2 * z), 0.035)
}
const S1: (f32, f32, f32) = (0.130, 1.330, 0.112);
const S2: (f32, f32, f32) = (0.030, 1.372, 0.126);
const S3: (f32, f32, f32) = (-0.056, 1.322, 0.119);
const S4: (f32, f32, f32) = (-0.092, 1.230, 0.110);
const S5: (f32, f32, f32) = (-0.078, 1.060, 0.122);

pub const COUNT: usize = 42;
/// The first shapes are the backpack with its load, then the body; the last one of the snowboarder is the
/// lantern itself, with the skier's poles after it.
const PACK: usize = 6;
const LAMP: usize = COUNT - 1;
const MOST: usize = COUNT + 2;
const SHAPES: [Kind; COUNT] = {
    use Bone::*;
    [
        Kind::Box { bone: Pack, center: v(0.236, 1.147, 0.0), half: v(0.086, 0.202, 0.152), round: 0.045 },
        Kind::Box { bone: Pack, center: v(0.249, 1.294, 0.0), half: v(0.097, 0.062, 0.159), round: 0.040 },
        Kind::Box { bone: Pack, center: v(0.328, 1.090, 0.0), half: v(0.050, 0.100, 0.108), round: 0.030 },
        Kind::Box { bone: Pack, center: v(0.266, 1.394, 0.0), half: v(0.063, 0.063, 0.179), round: 0.030 },
        cap(Pack, v(0.240, 1.010, 0.132), 0.040, Pack, v(0.240, 1.160, 0.134), 0.036),
        cap(Pack, v(0.240, 1.010, -0.130), 0.040, Pack, v(0.240, 1.090, -0.130), 0.040),
        // Torso, hem, shoulder girdle, hood.
        cap(Pelvis, v(0.046, 0.860, 0.0), 0.170, Chest, v(0.040, 1.080, 0.0), 0.166),
        cap(Chest, v(0.040, 1.080, 0.0), 0.166, Chest, v(0.038, 1.200, 0.0), 0.164),
        cap(Pelvis, v(0.048, 0.815, -0.072), 0.166, Pelvis, v(0.048, 0.815, 0.072), 0.166),
        cap(Chest, v(0.038, 1.283, -0.150), 0.110, Chest, v(0.038, 1.283, 0.150), 0.110),
        cap(Chest, v(0.098, 1.335, -0.040), 0.064, Chest, v(0.098, 1.335, 0.040), 0.064),
        // The neck in the loop of the scarf, the head in its hat, the pompom.
        cap(Neck, v(0.018, 1.385, 0.0), 0.128, Neck, v(0.016, 1.440, 0.0), 0.120),
        cap(Head, v(-0.002, 1.500, 0.0), 0.134, Head, v(0.022, 1.600, 0.0), 0.130),
        cap(Pom, v(0.036, 1.697, 0.0), 0.062, Pom, v(0.036, 1.690, 0.0), 0.062),
        cap(UpperArmF, v(0.030, 1.310, 0.185), 0.094, ForeArmF, v(0.0, 1.080, 0.330), 0.088),
        cap(UpperArmB, v(0.030, 1.310, -0.185), 0.094, ForeArmB, v(0.0, 1.080, -0.330), 0.088),
        cap(ForeArmF, v(0.0, 1.080, 0.330), 0.088, HandF, v(-0.072, 0.935, 0.426), 0.074),
        cap(ForeArmB, v(0.0, 1.080, -0.330), 0.088, HandB, v(-0.072, 0.935, -0.426), 0.074),
        cap(HandF, v(-0.085, 0.910, 0.443), 0.088, FingersF, v(-0.130, 0.830, 0.490), 0.070),
        cap(HandB, v(-0.085, 0.910, -0.443), 0.088, FingersB, v(-0.130, 0.830, -0.490), 0.070),
        cap(ThighF, v(0.050, 0.820, 0.100), 0.140, ShinF, v(-0.060, 0.460, 0.220), 0.108),
        cap(ThighB, v(0.050, 0.820, -0.100), 0.140, ShinB, v(-0.060, 0.460, -0.220), 0.108),
        strap(1.0, S1, S2),
        strap(1.0, S2, S3),
        strap(1.0, S3, S4),
        strap(1.0, S4, S5),
        strap(-1.0, S1, S2),
        strap(-1.0, S2, S3),
        strap(-1.0, S3, S4),
        strap(-1.0, S4, S5),
        cap(ShinF, v(-0.060, 0.460, 0.220), 0.108, FootF, v(0.020, 0.150, 0.270), 0.100),
        cap(ShinB, v(-0.060, 0.460, -0.220), 0.108, FootB, v(0.020, 0.150, -0.270), 0.100),
        // The front skirts: in a crouch they lie on the thighs right by the chest.
        cap(HemF, v(-0.002, 0.822, 0.010), 0.128, HemF, v(0.010, 0.815, 0.108), 0.138),
        cap(HemF, v(-0.002, 0.822, 0.040), 0.128, HemF, v(-0.004, 0.900, 0.045), 0.126),
        cap(HemB, v(-0.002, 0.822, -0.010), 0.128, HemB, v(0.010, 0.815, -0.108), 0.138),
        cap(HemB, v(-0.002, 0.822, -0.040), 0.128, HemB, v(-0.004, 0.900, -0.045), 0.126),
        cap(Chest, v(0.014, 1.272, -0.030), 0.126, Chest, v(0.014, 1.272, 0.030), 0.126),
        Kind::Web { arm: [UpperArmF, ForeArmF], side: (Chest, v(0.035, 1.040, 0.110)), open: 0.9, round: 0.055 },
        Kind::Web { arm: [UpperArmB, ForeArmB], side: (Chest, v(0.035, 1.040, -0.110)), open: 0.9, round: 0.055 },
        Kind::Web { arm: [ForeArmF, HandF], side: (Pelvis, v(0.040, 0.950, 0.110)), open: 0.0, round: 0.055 },
        Kind::Web { arm: [ForeArmB, HandB], side: (Pelvis, v(0.040, 0.950, -0.110)), open: 0.0, round: 0.055 },
        cap(Lantern, v(0.355, 0.925, -0.100), 0.052, Lantern, v(0.355, 0.830, -0.100), 0.052),
    ]
};
/// The skier: the helmet is wider than the hat, there is no pompom, the trousers go over the boots,
/// poles in the hands.
const SKIER: [Kind; MOST] = {
    use Bone::*;
    let mut t = [SHAPES[0]; MOST];
    let mut i = 0;
    while i < COUNT {
        t[i] = SHAPES[i];
        i += 1;
    }
    t[12] = cap(Head, v(-0.002, 1.500, 0.0), 0.150, Head, v(0.004, 1.545, 0.0), 0.156);
    t[13] = cap(Head, v(0.020, 1.530, -0.030), 0.140, Head, v(0.020, 1.530, 0.030), 0.140);
    t[18] = cap(HandF, v(-0.060, 0.940, 0.410), 0.082, HandF, v(-0.130, 0.834, 0.447), 0.066);
    t[19] = cap(HandB, v(-0.060, 0.940, -0.410), 0.082, HandB, v(-0.130, 0.834, -0.447), 0.066);
    t[30] = cap(ShinF, v(-0.060, 0.460, 0.220), 0.110, FootF, v(0.020, 0.170, 0.270), 0.112);
    t[31] = cap(ShinB, v(-0.060, 0.460, -0.220), 0.110, FootB, v(0.020, 0.170, -0.270), 0.112);
    t[COUNT] = cap(PoleL, v(-0.180, 0.866, 0.443), 0.022, PoleL, v(0.755, 0.294, 0.522), 0.016);
    t[COUNT + 1] = cap(PoleR, v(-0.180, 0.866, -0.443), 0.022, PoleR, v(0.755, 0.294, -0.522), 0.016);
    t
};
/// The cloth is not drawn into gaps: the joints of the shapes are rounded, and the gap between the
/// arm and the torso is closed until the ribbon passes into it freely.
const BLEND: f32 = 0.045;
const PIT: f32 = 0.070;
const ARMS: std::ops::Range<u8> = 14..18;

/// A shape in the world at this step: the ends of a capsule, the centre and rotation of a box.
#[derive(Clone, Copy)]
struct Placed {
    a: Vec3,
    b: Vec3,
    /// The third corner of the web.
    c: Vec3,
    q: Quat,
    /// A sphere the shape fits into entirely.
    mid: Vec3,
    reach: f32,
}
#[derive(Clone, Copy)]
pub struct Shapes {
    kinds: &'static [Kind],
    at: [Placed; MOST],
    was: [Placed; MOST],
}

/// A contact: distance to the surface, the normal and the surface's shift in a step.
#[derive(Clone, Copy)]
pub struct Touch {
    pub d: f32,
    pub n: Vec3,
    pub shift: Vec3,
    /// In the gap between shapes the normals disagree and the field grows slowly: this is how many times
    /// farther to move.
    pub gain: f32,
}
/// The list of shapes near a piece of cloth.
#[derive(Clone, Copy)]
pub struct Near {
    ids: [u8; MOST],
    n: usize,
    sides: Sides,
}
/// On which side of each web the piece of cloth lies: +1, -1, or 0 if it is not opposite the web.
pub type Sides = [f32; WEBS];
const WEBS: usize = 4;
const FIRST_WEB: usize = LAMP - WEBS;

impl Shapes {
    pub fn new(s: &Skel, ski: bool) -> Self {
        let kinds: &'static [Kind] = if ski { &SKIER } else { &SHAPES };
        let at = Self::place(kinds, s);
        Self { kinds, at, was: at }
    }
    pub fn step(&mut self, s: &Skel) {
        self.was = self.at;
        self.at = Self::place(self.kinds, s);
    }
    fn place(kinds: &[Kind], s: &Skel) -> [Placed; MOST] {
        std::array::from_fn(|i| match kinds[i.min(kinds.len() - 1)] {
            Kind::Cap([(ba, pa, ra), (bb, pb, rb)]) => {
                let (a, b) = (s.point(ba, pa), s.point(bb, pb));
                Placed { a, b, c: a, q: Quat::IDENTITY, mid: (a + b) * 0.5, reach: a.distance(b) * 0.5 + ra.max(rb) }
            }
            Kind::Box { bone, center, half, .. } => {
                let c = s.point(bone, center);
                Placed { a: c, b: c, c, q: s.q(bone), mid: c, reach: half.length() }
            }
            Kind::Web { arm, side, open, round } => {
                let (a, e, c) = (s.p(arm[0]), s.p(arm[1]), s.point(side.0, side.1));
                // An arm pressed to the side closes the gap entirely, one moved away only right at
                // the armpit.
                let gap = if open > 0.0 { e.distance(c) } else { (a.distance(c) + e.distance(c)) * 0.5 };
                let far = smooth((gap - 0.40) / 0.25);
                let b = a.lerp(e, lerp(1.0, open, far));
                let c = if open > 0.0 { c } else { c.lerp(a, far) };
                let mid = (a + b + c) / 3.0;
                Placed { a, b, c, q: Quat::IDENTITY, mid, reach: a.distance(mid).max(b.distance(mid)).max(c.distance(mid)) + round }
            }
        })
    }
    /// Shapes no farther than `r` from a point. `own`: the lantern is asking; it does not push itself, and a pole
    /// flashing by does not tug at it.
    pub fn near(&self, p: Vec3, r: f32, own: bool) -> Near {
        let mut o = Near { ids: [0; MOST], n: 0, sides: [0.0; WEBS] };
        for (i, s) in self.at.iter().enumerate().take(self.kinds.len()) {
            if own && i >= LAMP {
                continue;
            }
            let b = if ARMS.contains(&(i as u8)) { PIT } else { BLEND };
            // The sphere weeds out distant shapes, the real distance the long capsules lying
            // sideways.
            if p.distance_squared(s.mid) < (s.reach + r + b) * (s.reach + r + b) && self.one(i, p, &[0.0; WEBS]).d < r + b {
                o.ids[o.n] = i as u8;
                o.n += 1;
            }
        }
        o
    }
    /// The same shapes without the poles, if there are poles among them.
    pub fn firm(&self, near: &Near) -> Option<Near> {
        let pole = |i: &&u8| **i as usize >= COUNT;
        near.ids[..near.n].iter().find(pole)?;
        let mut o = Near { ids: [0; MOST], n: 0, sides: near.sides };
        for &i in near.ids[..near.n].iter().filter(|&&i| (i as usize) < COUNT) {
            o.ids[o.n] = i;
            o.n += 1;
        }
        Some(o)
    }
    /// Remembers the sides of the webs. While the cloth is near, the side does not change: both
    /// edges of the ribbon and neighbouring steps are pushed the same way, even if the arm has
    /// passed through it.
    pub fn side(&self, near: &mut Near, p: Vec3, was: &mut Sides) {
        for (i, was) in was.iter_mut().enumerate() {
            let s = &self.at[FIRST_WEB + i];
            let k = on_triangle(p, s.a, s.b, s.c);
            let d = (p - s.a).dot(norm_or((s.b - s.a).cross(s.c - s.a), Vec3::X));
            if k.min_element() <= 0.0 {
                *was = 0.0;
            } else if *was == 0.0 || d.abs() > 0.12 {
                *was = 1.0f32.copysign(d);
            }
        }
        near.sides = *was;
    }
    fn one(&self, i: usize, p: Vec3, sides: &Sides) -> Touch {
        let (s, w) = (&self.at[i], &self.was[i]);
        match self.kinds[i] {
            Kind::Cap([(_, _, ra), (_, _, rb)]) => {
                let ab = s.b - s.a;
                let t = ((p - s.a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0);
                let e = p - s.a - ab * t;
                let l = e.length();
                Touch { d: l - lerp(ra, rb, t), n: if l > 1e-5 { e / l } else { Vec3::Y }, shift: (s.a - w.a).lerp(s.b - w.b, t), gain: 1.0 }
            }
            Kind::Web { round, .. } => {
                let k = on_triangle(p, s.a, s.b, s.c);
                let e = p - (s.a * k.x + s.b * k.y + s.c * k.z);
                let l = e.length();
                let face = norm_or((s.b - s.a).cross(s.c - s.a), Vec3::X);
                let side = sides[i - FIRST_WEB];
                let (d, n) = if side != 0.0 && k.min_element() > 0.0 {
                    (e.dot(face) * side - round, face * side)
                } else {
                    (l - round, if l > 1e-4 { e / l } else { face })
                };
                Touch { d, n, shift: (s.a - w.a) * k.x + (s.b - w.b) * k.y + (s.c - w.c) * k.z, gain: 1.0 }
            }
            Kind::Box { half, round, .. } => {
                let (d, n) = boxed(s.q, p - s.a, half, round);
                let q = s.q.inverse() * (p - s.a);
                Touch { d, n, shift: s.a - w.a + (s.q * q - w.q * q), gain: 1.0 }
            }
        }
    }
    /// A smooth union of the near shapes.
    pub fn touch(&self, near: &Near, p: Vec3) -> Touch {
        let mut o = Touch { d: 1.0, n: Vec3::Y, shift: Vec3::ZERO, gain: 1.0 };
        for &i in &near.ids[..near.n] {
            let b = if ARMS.contains(&i) { PIT } else { BLEND };
            // A shape farther than the surface already found does not affect the field.
            let far = o.d + b + self.at[i as usize].reach;
            if far < 0.0 || p.distance_squared(self.at[i as usize].mid) > far * far {
                continue;
            }
            let t = self.one(i as usize, p, &near.sides);
            let k = (0.5 + 0.5 * (o.d - t.d) / b).clamp(0.0, 1.0);
            if k > 0.0 {
                o = Touch { d: lerp(o.d, t.d, k) - b * k * (1.0 - k), n: o.n.lerp(t.n, k), shift: o.shift.lerp(t.shift, k), gain: 1.0 };
            }
        }
        o.gain = 1.0 / o.n.length().max(0.35);
        o.n = norm_or(o.n, Vec3::Y);
        o
    }
}

/// Gear does not pass through the body: the arms go around the backpack, torso and knees, and the
/// back of the head around the bedroll. The corrections go through springs, so a joint does not
/// twitch when the nearest obstacle changes.
#[derive(Clone, Default)]
pub struct Room {
    arms: [S3; 2],
    nape: S3,
    /// The helmet is larger than the hat.
    ski: bool,
}
impl Room {
    pub fn new(ski: bool) -> Self {
        Self { ski, ..Self::default() }
    }
    /// `hold` is how busy the arms are: holding the board or lying on the knees of a sitting rider.
    pub fn step(&mut self, world: &World, s: &mut Skel, hold: f32, dt: f32) {
        let q = s.q(Bone::Chest);
        for (arm, fix) in ARMS_OF.iter().zip(&mut self.arms) {
            let root = s.p(arm[0]);
            let (elbow, hand) = (s.p(arm[1]) - root, s.p(arm[2]) - root);
            let mut turn = Vec3::ZERO;
            for _ in 0..4 {
                let r = Quat::from_scaled_axis(turn);
                let (e, h) = (r * elbow, r * hand);
                let mut add = Vec3::ZERO;
                for (p, r, all) in [(e * 0.6, 0.078, false), (e, 0.078, true), (e.lerp(h, 0.5), 0.066, true), (h, 0.062, true)] {
                    let (n, d) = room(s, root + p, r, all, 1.0 - hold);
                    add += p.cross(n * d) / p.length_squared().max(0.01);
                }
                if add == Vec3::ZERO {
                    break;
                }
                turn = (turn + add * 0.6).clamp_length_max(0.9);
            }
            // It yields to an obstacle fast and returns gently.
            let to = q.inverse() * turn;
            let fix = fix.step(to, if to.length_squared() > fix.x.length_squared() { 42.0 } else { 16.0 }, 1.0, dt);
            swing(s, arm, q * fix);
            // Going around the backpack, a lying rider rests a palm on the snow instead of sinking
            // into it.
            let (h, reach) = (s.p(arm[2]), s.p(arm[2]) - s.p(arm[0]));
            let deep = world.height(h.x, h.z) - 0.08 - h.y;
            if deep > 0.0 {
                let lift = deep * deep / (deep + 0.03) / Vec3::new(reach.x, 0.0, reach.z).length().max(0.2);
                swing(s, arm, norm_or(reach.cross(Vec3::Y), Vec3::X) * lift.min(0.9));
            }
        }
        let at = s.point(Bone::Head, v(0.020, 1.560, 0.0));
        let (n, d) = room(s, at, if self.ski { 0.146 } else { 0.126 }, false, 0.0);
        let p = at - s.p(Bone::Head);
        let fix = self.nape.step(q.inverse() * (p.cross(n * d) / p.length_squared()), 20.0, 1.0, dt);
        swing(s, &[Bone::Head, Bone::Pom], q * fix);
    }
}
/// The deepest obstacle for a sphere: normal and depth. With `all` also the torso and the legs with
/// the weight `legs`.
fn room(s: &Skel, p: Vec3, r: f32, all: bool, legs: f32) -> (Vec3, f32) {
    let cap = |a: Vec3, b: Vec3, r: f32| {
        let e = p - a - (b - a) * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        (e.length() - r, norm_or(e, Vec3::Y))
    };
    let mut best = (Vec3::Y, 0.0);
    let mut see = |(d, n): (f32, Vec3), w: f32| {
        // A soft start of the contact.
        let x = r - d;
        let deep = 0.5 * (x + (x * x + 0.0002).sqrt()) * w;
        if x > -0.03 && deep > best.1 {
            best = (n, deep);
        }
    };
    for k in &SHAPES[..if all { PACK + 2 } else { PACK }] {
        match *k {
            Kind::Box { bone, center, half, round } => see(boxed(s.q(bone), p - s.point(bone, center), half, round), 1.0),
            Kind::Cap([(a, pa, r), (b, pb, _)]) => see(cap(s.point(a, pa), s.point(b, pb), r), 1.0),
            Kind::Web { .. } => {}
        }
    }
    if all && legs > 0.0 {
        LEGS_OF.iter().for_each(|&(a, b)| see(cap(s.p(a), s.p(b), 0.100), legs));
    }
    best
}
const LEGS_OF: [(Bone, Bone); 4] = [(Bone::ThighF, Bone::ShinF), (Bone::ThighB, Bone::ShinB), (Bone::ShinF, Bone::FootF), (Bone::ShinB, Bone::FootB)];
const ARMS_OF: [[Bone; 4]; 2] = [[Bone::UpperArmF, Bone::ForeArmF, Bone::HandF, Bone::FingersF], [Bone::UpperArmB, Bone::ForeArmB, Bone::HandB, Bone::FingersB]];
/// Turns a chain of bones around its first joint.
fn swing(s: &mut Skel, chain: &[Bone], turn: Vec3) {
    let (root, q) = (s.p(chain[0]), Quat::from_scaled_axis(turn));
    for &b in chain {
        s.pos[b as usize] = root + q * (s.p(b) - root);
        s.rot[b as usize] = (q * s.q(b)).normalize();
    }
}
/// The distance to a rounded box and the normal; `p` is from its centre.
fn boxed(turn: Quat, p: Vec3, half: Vec3, round: f32) -> (f32, Vec3) {
    let q = turn.inverse() * p;
    let e = q.abs() - (half - round);
    let out = e.max(Vec3::ZERO);
    let l = out.length();
    let sign = Vec3::ONE.copysign(q);
    if l > 1e-5 {
        return (l - round, turn * (out / l * sign));
    }
    let m = e.max_element();
    let axis = if e.x == m { Vec3::X } else if e.y == m { Vec3::Y } else { Vec3::Z };
    (m - round, turn * (axis * sign))
}
/// The weights of a triangle's corners at its point nearest to `p`.
fn on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return Vec3::X;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return Vec3::Y;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return v(1.0 - t, t, 0.0);
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return Vec3::Z;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return v(1.0 - t, 0.0, t);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return v(0.0, 1.0 - t, t);
    }
    v(va, vb, vc) / (va + vb + vc)
}
