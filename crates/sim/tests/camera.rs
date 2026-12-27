//! The camera keeps the rider within bounds whatever is done with the mouse.
mod common;
use common::*;
use core3d::frame::{Camera, FrameState};
use core3d::glam::{Vec2, Vec3};
use core3d::rig::{Bone, RiderPose};
use core3d::scene::{Collider, World};
use sim::{Autopilot, Framing, Input};

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}
/// The rider's centre: between the pelvis and the chest.
fn center(p: &RiderPose) -> Vec3 {
    p.pos(Bone::Pelvis).lerp(p.pos(Bone::Chest), 0.4)
}
/// Shares of the frame from the centre: x right, y up (±0.5 are the edges).
fn on(c: &Camera, aspect: f32, p: Vec3) -> Vec2 {
    let r = c.dir.cross(c.up).normalize();
    let u = r.cross(c.dir);
    let q = p - c.eye;
    let k = 2.0 * q.dot(c.dir).max(1e-3) * (c.fov_y * 0.5).tan();
    Vec2::new(q.dot(r) / k / aspect, q.dot(u) / k)
}
/// The outermost points that must be in the frame: the top of the head with the pompom and the ends
/// of the board or skis.
fn ends(p: &RiderPose) -> [Vec3; 3] {
    if SKI {
        // The tips spread apart, so at each end the one farther from the middle is taken.
        let far = |a: Vec3, b: Vec3| if a.distance(center(p)) > b.distance(center(p)) { a } else { b };
        let at = |i: Bone, x: f32| p.bones[i as usize].transform_point3(Vec3::new(x, 0.0, 0.0));
        return [p.pos(Bone::Head) + Vec3::Y * 0.25, far(at(Bone::SkiL, -0.78), at(Bone::SkiR, -0.78)), far(at(Bone::SkiL, 0.78), at(Bone::SkiR, 0.78))];
    }
    let b = p.bones[Bone::Board as usize];
    [p.pos(Bone::Pom) + Vec3::Y * 0.05, b.transform_point3(Vec3::new(0.0, 0.0, 0.78)), b.transform_point3(Vec3::new(0.0, 0.0, -0.78))]
}
/// How far a point is inside a trunk or a house.
fn inside(w: &World, p: Vec3) -> f32 {
    w.colliders.iter().fold(0.0f32, |m, c| match *c {
        Collider::Cylinder { base, radius, height } if p.y < base.y + height && p.y > base.y - 1.0 => m.max(radius - Vec2::new(p.x - base.x, p.z - base.z).length()),
        Collider::Box { center, half, yaw } => {
            let (s, c) = yaw.sin_cos();
            let d = p - center;
            m.max((half - Vec3::new(c * d.x - s * d.z, d.y, s * d.x + c * d.z).abs()).min_element())
        }
        _ => m,
    })
}

const WIDE: f32 = 16.0 / 9.0;
/// A narrow window (1:1), the smallest window of the game (4:3), an ordinary screen, an ultrawide
/// one.
const ASPECTS: [f32; 4] = [1.0, 4.0 / 3.0, WIDE, 21.0 / 9.0];

struct Stat {
    frames: u32,
    out: [u32; 4],
    cropped: u32,
    side: f32,
    high: (f32, f32),
    margin: f32,
    rate: Vec<f32>,
    /// The fastest turn on the move, rad/s.
    ride: f32,
    accel: Vec<f32>,
    snow: f32,
    wood: f32,
    dist: (f32, f32),
    last: Option<(Vec3, f32)>,
}
impl Stat {
    fn new() -> Self {
        Self { frames: 0, out: [0; 4], cropped: 0, side: 0.0, high: (1.0, -1.0), margin: 1.0, rate: vec![], ride: 0.0, accel: vec![], snow: 9.0, wood: 0.0, dist: (99.0, 0.0), last: None }
    }
    /// `side` is the width tolerance: 0.10 when looking around, 0.08 without it.
    fn add(&mut self, w: &World, f: &FrameState, side: f32) {
        let c = &f.camera;
        let p = center(&f.pose);
        self.frames += 1;
        for (i, a) in ASPECTS.into_iter().enumerate() {
            let q = on(c, a, p);
            self.out[i] += (q.x.abs() > side || q.y > -0.04 || q.y < -0.16) as u32;
            let m = ends(&f.pose).map(|e| on(c, a, e)).iter().fold(1.0f32, |m, e| m.min(0.5 - e.x.abs().max(e.y.abs())));
            if a == WIDE {
                self.side = self.side.max(q.x.abs());
                self.high = (self.high.0.min(q.y), self.high.1.max(q.y));
                self.margin = self.margin.min(m);
                self.cropped += (m < 0.04) as u32;
            }
        }
        if let Some((d, r)) = self.last.filter(|_| !c.cut && f.dt > 0.0) {
            let rate = d.angle_between(c.dir) / f.dt;
            self.rate.push(rate);
            if f.velocity.length() > 3.0 {
                self.ride = self.ride.max(rate);
            }
            self.accel.push((rate - r).abs() / f.dt);
            self.last = Some((c.dir, rate));
        } else {
            self.last = Some((c.dir, 0.0));
        }
        self.snow = self.snow.min(c.eye.y - w.height(c.eye.x, c.eye.z));
        self.wood = self.wood.max(inside(w, c.eye));
        let d = c.eye.distance(p);
        self.dist = (self.dist.0.min(d), self.dist.1.max(d));
    }
    fn show(&mut self, name: &str) -> bool {
        let q = |v: &mut Vec<f32>, k: f32| {
            v.sort_by(f32::total_cmp);
            v[((v.len() - 1) as f32 * k) as usize]
        };
        let pct = |n: u32| 100.0 * n as f32 / self.frames as f32;
        println!(
            "{name}: out of bounds 1:1 {:.2}%, 4:3 {:.2}%, 16:9 {:.2}%, 21:9 {:.2}%; |x| up to {:.1}%, y {:.1}..{:.1}%, to the edge {:.1}% (cropped {:.2}%); turn up to {:.2} (99% {:.2}) rad/s, acceleration 99% {:.0}, max {:.0} rad/s²; above the snow {:.2} m, in a trunk {:.2} m, distance {:.1}..{:.1}",
            pct(self.out[0]),
            pct(self.out[1]),
            pct(self.out[2]),
            pct(self.out[3]),
            self.side * 100.0,
            self.high.0 * 100.0,
            self.high.1 * 100.0,
            self.margin * 100.0,
            pct(self.cropped),
            q(&mut self.rate, 1.0),
            q(&mut self.rate, 0.99),
            q(&mut self.accel, 0.99),
            q(&mut self.accel, 1.0),
            self.snow,
            self.wood,
            self.dist.0,
            self.dist.1
        );
        // The board's tip right at the edge: at most three frames in ten thousand. The camera flies around a rider
        // stuck by the trees faster than around a moving one.
        self.out == [0; 4] && self.cropped * 10_000 <= self.frames * 3 && self.snow > 0.5 && self.wood <= 0.0 && self.ride < 6.0 && self.rate.last().unwrap() < &15.0
    }
}

/// A run of the autopilot with looking around `look(time, dt)`.
fn descend(w: &World, time: f32, dt: f32, look: impl FnMut(f32) -> Vec2, side: f32) -> Stat {
    framed(w, Framing::default(), time, dt, look, side)
}
fn framed(w: &World, taste: Framing, time: f32, dt: f32, mut look: impl FnMut(f32) -> Vec2, side: f32) -> Stat {
    let (mut s, mut a) = (common::hero(w), Autopilot::new(w));
    s.set_framing(taste);
    let mut st = Stat::new();
    let mut f = s.update(w, &Input::default(), dt);
    let mut t = 0.0;
    while t < time {
        let mut i = a.input(w, &f);
        i.look = look(t);
        f = s.update(w, &i, dt);
        t += dt;
        st.add(w, &f, side);
        if s.finished() {
            s.respawn(w);
        }
    }
    st
}

fn mountain() -> World {
    world::load(&cache())
}

#[test]
fn rider_never_leaves_the_frame() {
    let w = &mountain();
    let mut ok = true;
    std::thread::scope(|s| {
        let mut jobs = vec![];
        jobs.push(s.spawn(move || ("no looking around".into(), descend(w, 300.0, 1.0 / 60.0, |_| Vec2::ZERO, 0.08))));
        for fps in [30.0, 60.0, 120.0] {
            let mut r = Rng(fps as u64 * 7 + 1);
            jobs.push(s.spawn(move || (format!("shaking {fps:.0} fps"), descend(w, 300.0, 1.0 / fps, |_| Vec2::new(r.s(), r.s()) * 0.6, 0.10))));
        }
        // The mouse is shaken in one-second bursts with pauses.
        let mut r = Rng(99);
        jobs.push(s.spawn(move || ("jerks".into(), descend(w, 300.0, 1.0 / 60.0, |t| if (t * 0.7).fract() < 0.5 { Vec2::new((t * 23.0).sin() * 0.3 + r.s() * 0.1, r.s() * 0.2) } else { Vec2::ZERO }, 0.10))));
        jobs.push(s.spawn(move || ("fly-around".into(), descend(w, 300.0, 1.0 / 60.0, |t| Vec2::new(0.9 * (t * 0.31).sin().signum(), 0.25 * (t * 0.5).sin()) / 60.0, 0.10))));
        jobs.push(s.spawn(move || ("at the limit".into(), descend(w, 300.0, 1.0 / 60.0, |t| Vec2::new(if (t * 0.05).fract() < 0.5 { 0.2 } else { -0.2 }, if (t * 0.08).fract() < 0.5 { 0.1 } else { -0.1 }), 0.10))));
        // Jumps and falls: random keys and shaking.
        for (name, shake) in [("keys", 0.0), ("keys and shaking", 0.6)] {
            jobs.push(s.spawn(move || {
                let mut r = Rng(31);
                let (mut sim, mut st, mut i, mut next, mut t) = (common::hero(w), Stat::new(), Input::default(), 0.0, 0.0);
                while t < 300.0 {
                    if t >= next {
                        next = t + 0.2 + r.f() * 1.4;
                        i = Input { steer: (r.s() * 1.5).round().clamp(-1.0, 1.0), pitch: (r.s() * 1.2).round().clamp(-1.0, 1.0), jump: r.f() < 0.4, grab: r.f() < 0.4, ..Default::default() };
                    }
                    i.look = Vec2::new(r.s(), r.s()) * shake;
                    let f = sim.update(w, &i, 1.0 / 60.0);
                    t += 1.0 / 60.0;
                    st.add(w, &f, if shake > 0.0 { 0.10 } else { 0.08 });
                    if sim.progress(w) > 0.97 {
                        sim.respawn(w);
                    }
                }
                (name.to_string(), st)
            }));
        }
        for j in jobs {
            let (name, mut st) = j.join().unwrap();
            ok &= st.show(&name);
        }
    });
    assert!(ok, "the rider left the bounds or the camera is inside an obstacle");
}

/// The camera settings change the framing but not the rule: the rider near the centre, the camera
/// neither in the snow nor in a trunk.
#[test]
fn every_setting_keeps_the_rider_in_the_frame() {
    let w = &mountain();
    let mut ok = true;
    std::thread::scope(|s| {
        let jobs = [(0.86, -0.1, false), (0.86, 0.14, true), (1.3, -0.1, true), (1.3, 0.14, false)].map(|(distance, fov, still)| {
            s.spawn(move || {
                let mut r = Rng(5);
                let st = framed(w, Framing { distance, fov, still }, 200.0, 1.0 / 60.0, |t| if (t * 0.2).fract() < 0.5 { Vec2::new(r.s(), r.s()) * 0.6 } else { Vec2::ZERO }, 0.10);
                (format!("distance {distance}, angle {fov}, still {still}"), st)
            })
        });
        for j in jobs {
            let (name, mut st) = j.join().unwrap();
            ok &= st.show(&name);
        }
    });
    assert!(ok, "with some setting the rider left the bounds or the camera is inside an obstacle");
}

/// The angle by which the camera is turned from the rider's heading around the vertical.
fn yaw(c: &Camera) -> f32 {
    (-c.dir.x).atan2(c.dir.z)
}

#[test]
fn look_is_quick_and_comes_back_softly() {
    let w = &plane(1500.0, 0.2);
    for fps in [30.0, 60.0, 120.0] {
        let dt = 1.0 / fps;
        let mut s = common::hero(w);
        s.teleport(w, 0.05, 12.0);
        let mut f = s.update(w, &Input::default(), dt);
        let base = yaw(&f.camera);
        // A calm turn of 1 rad/s for a second.
        let (mut t, mut lag, mut aim) = (0.0f32, 0.0f32, 0.0);
        while t < 1.0 {
            aim += dt;
            f = s.update(w, &Input { look: Vec2::new(dt, 0.0), ..Default::default() }, dt);
            t += dt;
            if t > 0.4 {
                lag = lag.max(aim - (yaw(&f.camera) - base));
            }
        }
        // It holds the angle, then moves behind the back by itself.
        let (mut hold, mut back, mut top, mut last) = (0.0, 0.0, 0.0f32, yaw(&f.camera));
        let peak = last;
        for _ in 0..(4.0 * fps) as usize {
            f = s.update(w, &Input::default(), dt);
            let y = yaw(&f.camera);
            top = top.max((y - last).abs() / dt);
            last = y;
            hold += if y - base > 0.9 * (peak - base) { dt } else { 0.0 };
            back += if y - base > 0.1 * (peak - base) { dt } else { 0.0 };
        }
        println!("{fps:.0} fps: lag behind the hand {:.0} ms, holds for {hold:.2} s, behind the back in {back:.2} s, return up to {top:.2} rad/s", lag * 1000.0);
        assert!(lag <= 0.062 && (0.6..1.3).contains(&hold) && (1.2..2.4).contains(&back) && top < 2.0);
    }
}
