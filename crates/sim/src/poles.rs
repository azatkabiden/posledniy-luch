//! Poles: the hand holds the grip while the tip lags, swings, sticks into the snow and goes around
//! the legs.
use crate::math::*;
use crate::skel::{ARMS, LEGS, Skel};
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, Bone, POLE_DOWN, POLE_REACH};
use core3d::scene::World;

pub const REACH: f32 = POLE_REACH;
/// How far the forearm with the hand can twist, the hand bend sideways and the grip move in the fist,
/// rad.
const TWIST: f32 = 1.45;
const WRIST: f32 = 0.70;
const GRIP: f32 = 0.62;
/// A pole does not turn faster than this, rad/s.
const QUICK: f32 = 14.0;

/// What the pose wants from a pole. A zero direction: the arm is relaxed.
#[derive(Clone, Copy, Default)]
pub struct Aim {
    /// From the hand to the tip.
    pub dir: Vec3,
    /// The tip stands in the snow.
    pub tip: Option<Vec3>,
}

#[derive(Clone, Copy)]
struct Pole {
    dir: S3,
    twist: S1,
    /// The bend of the hand in the axes of the twisted forearm and how far the grip has yielded to
    /// the snow.
    wrist: S3,
    lift: S3,
    /// Where the pole pointed in the previous step.
    last: Vec3,
    grip: Vec3,
    v: Vec3,
}
#[derive(Clone)]
pub struct Poles([Pole; 2]);

const BONES_OF: [Bone; 2] = [Bone::PoleL, Bone::PoleR];
fn down(i: usize) -> Vec3 {
    if i == 0 { POLE_DOWN } else { POLE_DOWN * Vec3::new(1.0, 1.0, -1.0) }
}

impl Poles {
    pub fn new(s: &Skel) -> Self {
        Self(std::array::from_fn(|i| {
            let hand = ARMS[i].hand;
            Pole { dir: S3::at(s.q(hand) * down(i)), twist: S1::default(), wrist: S3::default(), lift: S3::default(), last: s.q(hand) * down(i), grip: s.point(hand, BIND[BONES_OF[i] as usize]), v: Vec3::ZERO }
        }))
    }

    pub fn fall(&mut self) {
        for p in &mut self.0 {
            (p.twist, p.wrist, p.lift) = Default::default();
        }
    }

    pub fn step(&mut self, world: &World, s: &mut Skel, aims: &[Aim; 2], dt: f32) {
        for (i, pole) in self.0.iter_mut().enumerate() {
            let (arm, bone) = (&ARMS[i], BONES_OF[i]);
            let base = s.q(arm.hand);
            let rest = base * down(i);
            let hold = s.point(arm.hand, BIND[bone as usize]);
            let v = (hold - pole.grip) / dt;
            let pull = ((v - pole.v) / dt).clamp_length_max(60.0);
            (pole.grip, pole.v) = (hold, v);
            let aim = &aims[i];
            let loose = aim.dir == Vec3::ZERO;
            let (want, omega, zeta) = match aim.tip {
                Some(p) => (norm_or(p - hold, aim.dir), 44.0, 1.0),
                None if loose => (rest, 9.0, 0.35),
                None => (aim.dir, 15.0, 0.62),
            };
            if aim.tip.is_none() {
                // The mass of the pole lags behind the jerks of the hand.
                let lag = pull - pole.dir.x * pull.dot(pole.dir.x);
                pole.dir.v -= lag * (0.45 * dt);
            }
            // Through the opposite direction it goes around, not through zero.
            let to = if want.dot(pole.dir.x) < -0.5 { norm_or(want + ortho(want, pole.dir.x) * 1.5, want) } else { want };
            pole.dir.step(to, omega, zeta, dt);
            pole.dir.v = pole.dir.v.clamp_length_max(26.0);
            let free = norm_or(pole.dir.x, want);
            let d = keep_out(world, s, i, hold, free, aim.tip.is_some());
            // Going around the leg on the other side takes time, the pole does not jump across it.
            let d = swing(pole.last, d, if d == free { QUICK } else { 1.2 * QUICK } * dt);
            pole.last = d;
            if d != free {
                let n = norm_or(d - free, d);
                pole.dir.v -= n * pole.dir.v.dot(n).min(0.0);
            }
            pole.dir.x = d;

            // --- how the hand reaches this ---
            let axis = norm_or(s.p(arm.hand) - s.p(arm.fore), -Vec3::Y);
            let (a, b) = (rest - axis * rest.dot(axis), d - axis * d.dot(axis));
            // A pole along the forearm cannot be aimed by twisting.
            let sure = smooth((b.length() - 0.12) / 0.35);
            let turn = axis.dot(a.cross(b)).atan2(a.dot(b));
            let now = pole.twist.x;
            // At the limit it does not jump from one side to the other.
            let turn = if turn * now < 0.0 && turn.abs() > 2.3 { TWIST * now.signum() } else { turn };
            let twist = pole.twist.step(turn.clamp(-TWIST, TWIST) * sure, 20.0, 1.0, dt);
            pole.twist.v = pole.twist.v.clamp(-12.0, 12.0);
            let rolled = Quat::from_axis_angle(axis, twist) * base;
            // The hand cannot bend almost backwards, and the side to bend it to changes abruptly there: the arm
            // lets go.
            let bend = |q: Quat, most: f32| {
                let v = shortest(Quat::from_rotation_arc(q * down(i), d)).to_scaled_axis();
                let l = v.length().max(1e-5);
                v / l * soft_cap(l, most * 0.6, most) * smooth((2.95 - l) / 0.9)
            };
            let want = rolled.inverse() * bend(rolled, WRIST);
            pole.wrist.step(want, 34.0, 1.0, dt);
            pole.wrist.v = pole.wrist.v.clamp_length_max(12.0);
            let hand = (rolled * Quat::from_scaled_axis(pole.wrist.x)).normalize();
            let grip = Quat::from_scaled_axis(bend(hand, GRIP));
            s.rot[arm.fore as usize] = (Quat::from_axis_angle(axis, twist * 0.5) * s.q(arm.fore)).normalize();
            s.rot[arm.hand as usize] = hand;
            s.place(arm.fingers);
            s.rot[arm.fingers as usize] = hand;
            s.place(bone);
            s.rot[bone as usize] = (grip * hand).normalize();
            // Could not reach and points into the snow: the grip yields in the fist.
            let at = s.p(bone);
            let have = s.q(bone) * down(i);
            let end = at + have * REACH;
            let deep = world.height(end.x, end.z) + if aim.tip.is_some() { -0.05 } else { 0.005 } - end.y;
            let up = have.cross(Vec3::Y);
            let lift = norm_or(up, Vec3::X) * (deep.max(0.0) / REACH / up.length().max(0.25)).min(0.9);
            // And if a leg or the jacket is in the way: the grip turns in the fist by whatever the
            // hand was short of.
            let clear = keep_out(world, s, i, at, have, true);
            let lift = (lift + shortest(Quat::from_rotation_arc(have, clear)).to_scaled_axis()).clamp_length_max(0.9);
            // A pole standing upright can yield to any side, and the choice must not jump.
            pole.lift.step(lift, 40.0, 1.0, dt);
            pole.lift.v = pole.lift.v.clamp_length_max(6.0);
            s.rot[bone as usize] = (Quat::from_scaled_axis(pole.lift.x) * s.q(bone)).normalize();
        }
    }
}

/// Turns `a` towards `b` by no more than `most`.
fn swing(a: Vec3, b: Vec3, most: f32) -> Vec3 {
    let angle = a.dot(b).clamp(-1.0, 1.0).acos();
    if angle <= most { b } else { Quat::from_axis_angle(norm_or(a.cross(b), a.any_orthonormal_vector()), most) * a }
}

/// Moves a pole away from the legs, torso, backpack and snow.
fn keep_out(world: &World, s: &Skel, hand: usize, at: Vec3, mut d: Vec3, planted: bool) -> Vec3 {
    let point = |b: Bone, x: f32, y: f32, z: f32| s.point(b, Vec3::new(x, y, z));
    let body = [
        (point(Bone::Pelvis, 0.048, 0.82, 0.0), point(Bone::Chest, 0.04, 1.24, 0.0), 0.205),
        (point(Bone::Pelvis, 0.048, 0.81, -0.075), point(Bone::Pelvis, 0.048, 0.81, 0.075), 0.185),
        (point(Bone::Pack, 0.25, 1.03, -0.07), point(Bone::Pack, 0.25, 1.38, -0.07), 0.125),
        (point(Bone::Pack, 0.25, 1.03, 0.07), point(Bone::Pack, 0.25, 1.38, 0.07), 0.125),
        // The upper arms of both sides: a pole tipped back does not pass through a sleeve.
        (s.p(ARMS[0].upper), s.p(ARMS[0].fore), 0.085),
        (s.p(ARMS[1].upper), s.p(ARMS[1].fore), 0.085),
    ];
    let legs: [[(Vec3, Vec3, f32); 2]; 2] = std::array::from_fn(|i| {
        let (thigh, shin, foot) = LEGS[i];
        let low = s.p(foot) - s.q(foot) * Vec3::Y * 0.05;
        [(s.p(thigh), s.p(shin), 0.150), (s.p(shin), low, 0.125)]
    });
    // From the torso a pole goes outwards, to the side of its own hand: going up it would cross the
    // backpack and the head.
    let (tall, out) = (s.q(Bone::Chest) * Vec3::Y, s.q(Bone::Chest) * Vec3::Z * if hand == 0 { 1.0 } else { -1.0 });
    for _ in 0..4 {
        let mut push = Vec3::ZERO;
        for (k, &(a, b, r)) in body.iter().chain(legs.iter().flatten()).enumerate() {
            let (p, q) = nearest(at + d * 0.10, at + d * REACH, a, b);
            let e = p - q;
            let deep = r - e.length();
            if deep > 0.0 {
                let n = norm_or(if k < 4 { e - tall * e.dot(tall).max(0.0) + out * (0.6 * deep) } else { e + out * deep }, out);
                push += (n - d * n.dot(d)) * (deep / (p - at).length().max(0.25));
            }
        }
        if !planted {
            let end = at + d * REACH;
            let deep = world.height(end.x, end.z) + 0.025 - end.y;
            if deep > 0.0 {
                push += Vec3::Y * (deep / REACH);
            }
        }
        if push == Vec3::ZERO {
            break;
        }
        d = norm_or(d + push, d);
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skel::bind_vec;
    /// The grip sits in the fist.
    #[test]
    fn grip_is_inside_the_fist() {
        for (arm, bone) in ARMS.iter().zip(BONES_OF) {
            let d = bind_vec(arm.hand, bone).length();
            assert!((0.05..0.10).contains(&d), "{d}");
        }
    }
}
