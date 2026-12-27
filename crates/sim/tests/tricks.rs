//! Tricks and rails on the real levels.
mod common;
use common::{DT, TRICKS, levels, mine, rail, stunt};
use core3d::frame::FrameState;
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BONES, Bone};

/// Watches that the pose does not break: angular velocity and acceleration of the joints, jumps of
/// the pelvis.
struct Smooth {
    q: [Quat; BONES],
    w: [Vec3; BONES],
    p: Vec3,
    seen: usize,
    spin: f32,
    jerk: f32,
    worst: String,
}
impl Smooth {
    fn new(f: &FrameState) -> Self {
        Self { q: rot(f), w: [Vec3::ZERO; BONES], p: f.pose.pos(Bone::Pelvis), seen: 0, spin: 0.0, jerk: 0.0, worst: String::new() }
    }
    fn step(&mut self, f: &FrameState, dt: f32, what: &str) {
        let q = rot(f);
        assert!(f.pose.bones.iter().all(|b| b.is_finite()) && f.camera.eye.is_finite() && f.camera.dir.is_finite(), "{what}: not a number");
        let p = f.pose.pos(Bone::Pelvis);
        assert!((p - self.p).length() < (f.velocity.length() + 9.0) * dt + 0.02, "{what}: the pelvis jumped by {:?} m in a frame, speed {:?}, frame {}, tumble {}", p - self.p, f.velocity, self.seen, f.tumbling);
        self.p = p;
        for &b in Bone::ALL {
            let i = b as usize;
            let mut d = q[i] * self.q[i].inverse();
            if d.w < 0.0 {
                d = -d;
            }
            let w = d.to_scaled_axis() / dt;
            // The cloth, scarf and straps live by their own limits.
            let cloth = ["Scarf", "Hem", "Strop", "Lantern", "Pom", "HoodTip", "PackLid", "BackHem"].iter().any(|n| format!("{b:?}").starts_with(n));
            if !cloth && !f.tumbling && self.seen > 2 {
                self.spin = self.spin.max(w.length());
                let a = (w - self.w[i]).length() / dt;
                if a > self.jerk {
                    self.jerk = a;
                    self.worst = format!("{b:?} {what}");
                }
            }
            self.w[i] = w;
        }
        self.q = q;
        self.seen += 1;
    }
}
fn rot(f: &FrameState) -> [Quat; BONES] {
    f.pose.bones.map(|b| b.to_scale_rotation_translation().1)
}

#[test]
fn flips_and_barrels_land_clean_on_every_kicker() {
    let (mut done, mut fell, mut short) = (0, 0, 0);
    let mut smooth: Option<Smooth> = None;
    let mut bad = vec![];
    for l in levels() {
        let w = &l.world;
        for j in world::level_jumps(l.data.id, w).into_iter().filter(|j| j.on_route && j.height >= 1.2) {
            let mut airs = String::new();
            for t in TRICKS {
                let (mut turns, mut air, mut down) = ((0.0, 0.0, 0.0), 0.0f32, false);
                let mut check: Option<Smooth> = None;
                stunt(&l, &j, t, |s, f| {
                    check.get_or_insert_with(|| Smooth::new(f)).step(f, DT, t.name);
                    if s.air_time() > air {
                        air = s.air_time();
                        turns = s.turns();
                    }
                    if s.down() {
                        // A tree in the way: in this jump the landing is not to blame.
                        down = f.contact.crash < 2.0;
                    }
                });
                let check = check.unwrap();
                let full = (turns.1.abs() / 6.28).max(turns.2.abs() / 6.28);
                if full < 0.8 && !down {
                    short += 1;
                } else {
                    done += 1;
                }
                airs += &format!(" {}{:.0}/{:.0}/{:.0}{}", if t.name.contains("back") && !t.hold { format!("({air:.2} s) ") } else { String::new() }, turns.0.to_degrees(), turns.1.to_degrees(), turns.2.to_degrees(), if down { "!" } else { "" });
                if down {
                    fell += 1;
                    bad.push(format!("{:?} {:.0} m, {}: {air:.2} s", l.data.id, j.height, t.name));
                }
                if smooth.as_ref().is_none_or(|s| s.jerk < check.jerk) {
                    smooth = Some(check);
                }
            }
            println!("{:?} height {:.1}:{airs}", l.data.id, j.height);
        }
    }
    let s = smooth.unwrap();
    println!("tricks {done}, without a rotation {short}, falls {fell}; the sharpest joint {:.0} rad/s² ({}), {:.1} rad/s", s.jerk, s.worst, s.spin);
    bad.iter().for_each(|b| println!("  fell: {b}"));
    assert_eq!(fell, 0);
}

/// Enter from a ramp and ride to the end: first with no input at all, then with simple balancing.
#[test]
fn every_rail_is_ridden_from_start_to_end() {
    let mut stats = [(0, 0, 0); 2];
    let mut bad = vec![];
    let (mut gap, mut wide, mut spin, mut jerk, mut worst) = (0.0f32, String::new(), 0.0f32, 0.0f32, String::new());
    for l in levels() {
        let w = &l.world;
        for (n, r) in l.data.rails.iter().enumerate().filter(|r| mine(w, r.1)) {
            let len: f32 = r.points.windows(2).map(|p| p[0].distance(p[1])).sum();
            for mode in 0..2 {
                for (side, speed) in [(0.0, 11.0), (0.5, 13.0), (-0.6, 15.0), (0.3, 8.5)] {
                    let (mut ridden, mut last, mut ended, mut on, mut fell) = (0.0f32, 0.0f32, false, 0.0, false);
                    let mut check: Option<Smooth> = None;
                    rail(&l, r, (side, speed), mode == 1, |s, f| {
                        check.get_or_insert_with(|| Smooth::new(f)).step(f, DT, &format!("{:?} {:?} #{n}", l.data.id, r.kind));
                        // In the park a rail leads straight to the next one by air: only its own is
                        // counted.
                        let own = |g: &sim::Grind| line(r, g.pos).distance(g.pos) < 1.0;
                        if let Some(g) = s.grind().filter(own) {
                            ridden += g.speed * DT;
                            last = g.at;
                            on += DT;
                            if on > 0.2 && g.at > 0.02 && g.at < 0.98 {
                                let d = touch(f, line(r, f.pose.pos(Bone::Board)), g.tangent);
                                if d > gap {
                                    (gap, wide) = (d, format!("{:?} {:?} #{n} at {:.2}", l.data.id, r.kind, g.at));
                                }
                            }
                        }
                        ended |= last > 0.0 && s.grind().is_none() && s.air_time() == 0.0;
                        fell = s.down();
                    });
                    let check = check.unwrap();
                    let fine = last > 0.97 && !fell && ended;
                    let st = &mut stats[mode];
                    st.0 += 1;
                    st.1 += fine as i32;
                    st.2 += fell as i32;
                    if !fine {
                        bad.push(format!("{} {:?} #{n} {:?} {len:.0} m, offset {side}, {speed} m/s: rode {ridden:.1} m, to {last:.2}, fell {}", ["hands off", "balance"][mode], l.data.id, r.kind, fell));
                    }
                    spin = spin.max(check.spin);
                    if check.jerk > jerk {
                        (jerk, worst) = (check.jerk, check.worst.clone());
                    }
                }
            }
        }
    }
    bad.iter().for_each(|b| println!("  {b}"));
    println!("hands off {:?}, with balance {:?} (entries, to the end, falls); gap under the board {:.1} mm ({wide}); joints {spin:.1} rad/s, {jerk:.0} rad/s² ({worst})", stats[0], stats[1], gap * 1e3);
    assert!(stats[1].1 == stats[1].0 && gap < 0.012);
}

/// The nearest point of a polyline.
fn line(r: &core3d::level::Rail, p: Vec3) -> Vec3 {
    r.points
        .windows(2)
        .map(|w| w[0] + (w[1] - w[0]) * ((p - w[0]).dot(w[1] - w[0]) / (w[1] - w[0]).length_squared()).clamp(0.0, 1.0))
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        .unwrap()
}

/// The gap between the sliding surface and the line of the rail: along the normal under the middle
/// of the board.
fn touch(f: &FrameState, p: Vec3, t: Vec3) -> f32 {
    let b = f.pose.bones[Bone::Board as usize];
    let (o, up) = (b.w_axis.truncate(), b.y_axis.truncate());
    let n = (up - t * up.dot(t)).normalize();
    ((o - p).dot(n) - 0.016).abs()
}
