//! Whether players see where they are going: the share of the last second and a half when rails, the landing spot
//! and the exit of a sharp turn are in the frame. Camera jerks are shown alongside. The autopilot rides all the
//! levels with both heroes. `sight [spikes [n]]`: with the word `spikes` also the sharpest places over many speeds.
use core3d::frame::{Camera, FrameState};
use core3d::glam::{Vec2, Vec3};
use core3d::level::{Character, LEVELS, Level, Rail};
use core3d::rig::{Bone, RiderPose};
use core3d::scene::{Collider, World};
use sim::{Autopilot, Input, Sim};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const DT: f32 = 1.0 / 60.0;
/// How many seconds ahead we look and how many of the last moments do not count: by then it is too
/// late to decide.
const EARLY: f32 = 1.5;
const LATE: f32 = 0.2;
const WIDE: f32 = 16.0 / 9.0;

struct Shot {
    camera: Camera,
    pose: RiderPose,
    pos: Vec3,
    air: f32,
    grind: bool,
    tumbling: bool,
    z: f32,
}
fn shot(s: &Sim, f: &FrameState) -> Shot {
    let pos = f.pose.pos(Bone::Board);
    Shot { camera: f.camera, pose: f.pose, pos, air: s.air_time(), grind: s.grind().is_some(), tumbling: f.tumbling, z: pos.z }
}

fn gap(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> f32 {
    (0..=8).map(|i| {
        let p = c.lerp(d, i as f32 / 8.0);
        let k = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        p.distance(a.lerp(b, k))
    }).fold(9.0, f32::min)
}
#[derive(PartialEq)]
enum See {
    Clear,
    Outside,
    Rider,
    Ground,
    Tree,
}
fn see(w: &World, s: &Shot, p: Vec3) -> See {
    let c = &s.camera;
    let r = c.dir.cross(c.up).normalize();
    let (q, u) = (p - c.eye, r.cross(c.dir));
    let k = 2.0 * q.dot(c.dir) * (c.fov_y * 0.5).tan();
    if k <= 0.1 || (q.dot(u) / k).abs() > 0.48 || (q.dot(r) / k / WIDE).abs() > 0.48 {
        return See::Outside;
    }
    let b = |b: Bone| s.pose.pos(b);
    let body = [(Bone::Pelvis, Bone::Neck, 0.23), (Bone::Neck, Bone::Head, 0.17), (Bone::Pelvis, Bone::ShinF, 0.13), (Bone::Pelvis, Bone::ShinB, 0.13), (Bone::ShinF, Bone::FootF, 0.10), (Bone::ShinB, Bone::FootB, 0.10)];
    if q.length() > c.eye.distance(s.pos) && body.iter().any(|(m, n, r)| gap(c.eye, p, b(*m), b(*n)) < *r) {
        return See::Rider;
    }
    let n = (q.length() / 0.5) as usize;
    let on = |i: usize| c.eye + q * (i as f32 / n as f32);
    if (1..n).any(|i| w.height(on(i).x, on(i).z) > on(i).y + 0.03) {
        return See::Ground;
    }
    let flat = Vec2::new(q.x, q.z);
    let hide = w.trees.iter().any(|t| {
        let d = Vec2::new(t.pos.x - c.eye.x, t.pos.z - c.eye.z);
        let k = d.dot(flat) / flat.length_squared();
        if !(0.02..0.98).contains(&k) {
            return false;
        }
        let up = ((c.eye.y + q.y * k - t.pos.y) / t.height).clamp(0.0, 2.0);
        (d - flat * k).length() < 0.13 * t.height * (1.0 - up).max(0.0)
    });
    if hide { See::Tree } else { See::Clear }
}

#[derive(Default, Clone, Copy)]
struct Tally {
    n: f32,
    clear: f32,
    rider: f32,
    ground: f32,
    outside: f32,
    /// Exactly a second and a half before.
    events: f32,
    early: f32,
}
impl Tally {
    /// The frames before event `t` and the points that have to be seen.
    fn look(&mut self, w: &World, run: &[Shot], t: usize, points: &[Vec3]) {
        let first = t.saturating_sub((EARLY / DT) as usize);
        for i in first..t.saturating_sub((LATE / DT) as usize) {
            if run[i].tumbling {
                continue;
            }
            let v: Vec<See> = points.iter().map(|p| see(w, &run[i], *p)).collect();
            let part = |k: See| v.iter().filter(|s| **s == k).count() as f32 / v.len() as f32;
            let clear = part(See::Clear);
            self.n += 1.0;
            self.clear += clear;
            self.rider += part(See::Rider);
            self.ground += part(See::Ground);
            self.outside += part(See::Outside);
            if i == first {
                self.events += 1.0;
                self.early += (clear > 0.5) as u32 as f32;
            }
        }
    }
    fn add(&mut self, o: &Self) {
        for (a, b) in [(&mut self.n, o.n), (&mut self.clear, o.clear), (&mut self.rider, o.rider), (&mut self.ground, o.ground), (&mut self.outside, o.outside), (&mut self.events, o.events), (&mut self.early, o.early)] {
            *a += b;
        }
    }
    fn show(&self) -> String {
        if self.n == 0.0 {
            return format!("{:>31}", "-");
        }
        let p = |v: f32| 100.0 * v / self.n;
        format!("{:3.0}% h{:2.0} s{:2.0} f{:2.0} | {:3.0}% of {:<3}", p(self.clear), p(self.rider), p(self.ground), p(self.outside), 100.0 * self.early / self.events.max(1.0), self.events)
    }
}
#[derive(Default)]
struct Out {
    rail: Tally,
    ride: Tally,
    land: Tally,
    turn: Tally,
    /// The turning of the view, rad/s, and its jerks, rad/s².
    rate: Vec<f32>,
    jerk: Vec<(f32, f32)>,
    /// The speed of the camera itself relative to the hero, m/s.
    slide: Vec<f32>,
}
impl Out {
    fn motion(&mut self, run: &[Shot]) {
        let mut last = None;
        for w in run.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if a.camera.cut || b.camera.cut {
                last = None;
                continue;
            }
            let rate = a.camera.dir.angle_between(b.camera.dir) / DT;
            self.rate.push(rate);
            self.slide.push(((b.camera.eye - b.pos) - (a.camera.eye - a.pos)).length() / DT);
            if let Some(l) = last.replace(rate) {
                self.jerk.push(((rate - l).abs() / DT, b.z));
            }
        }
    }
}

fn descend(l: &Level, who: Character, cruise: f32) -> Vec<Shot> {
    let w = &l.world;
    let (mut s, mut a) = (Sim::with(w, who), Autopilot::new(w));
    s.set_level(&l.data);
    a.cruise = cruise;
    let mut f = s.update(w, &Input::default(), DT);
    let mut run = vec![];
    while !s.finished() && run.len() < 25_000 {
        let i = a.input(w, &f);
        f = s.update(w, &i, DT);
        run.push(shot(&s, &f));
    }
    run
}
/// Entering a rail from afar along its axis, as a person who chose it would ride.
fn board(l: &Level, r: &Rail, who: Character, speed: f32) -> Vec<Shot> {
    let w = &l.world;
    let t = r.points[1] - r.points[0];
    let flat = Vec3::new(t.x, 0.0, t.z).normalize();
    let right = flat.cross(Vec3::Y);
    let mut s = Sim::with(w, who);
    s.set_level(&l.data);
    s.place_at(w, r.points[0] - flat * (speed * 2.6), flat, speed);
    let mut f = s.update(w, &Input::default(), DT);
    let mut run = vec![];
    let mut on = false;
    while run.len() < 600 {
        let g = s.grind();
        on |= g.is_some();
        let steer = match g {
            Some(g) => (-g.lean * 4.0).clamp(-1.0, 1.0),
            None if on => break,
            None => {
                let v = f.velocity;
                ((r.points[0] - f.pose.pos(Bone::Board)).dot(right) * 0.25 - v.dot(right) * 0.25).clamp(-0.6, 0.6)
            }
        };
        f = s.update(w, &Input { steer, ..Default::default() }, DT);
        run.push(shot(&s, &f));
        if s.down() {
            break;
        }
    }
    run
}
fn length(r: &Rail, d: f32) -> Vec3 {
    let mut d = d;
    for w in r.points.windows(2) {
        let l = w[0].distance(w[1]);
        if d < l {
            return w[0].lerp(w[1], d / l);
        }
        d -= l;
    }
    *r.points.last().unwrap()
}

fn job(l: &Level, who: Character) -> Out {
    let w = &l.world;
    let mut o = Out::default();
    let run = descend(l, who, 15.5);
    o.motion(&run);
    // Landings after real flights.
    for i in 1..run.len() {
        if run[i].air == 0.0 && run[i - 1].air > 0.4 && !run[i].grind && !run[i].tumbling {
            let p = run[i].pos;
            let d = (run[i].pos - run[i - 3].pos).normalize();
            let on = |p: Vec3| Vec3::new(p.x, w.height(p.x, p.z) + 0.15, p.z);
            o.land.look(w, &run, i, &[on(p), on(p + d * 2.0), on(p + d * 4.0)]);
        }
    }
    // A sharp turn: within a second and a half the heading will change by more than 20°. Is the place where the
    // hero will then be in view?
    let ahead = (EARLY / DT) as usize;
    for i in (10..run.len().saturating_sub(ahead + 10)).step_by(3) {
        let way = |k: usize| Vec2::new(run[k + 6].pos.x - run[k - 6].pos.x, run[k + 6].pos.z - run[k - 6].pos.z);
        let (a, b) = (way(i), way(i + ahead));
        if a.length() < 0.8 || b.length() < 0.8 || a.angle_to(b).abs() < 0.35 || run[i..i + ahead].iter().any(|s| s.tumbling || s.camera.cut) {
            continue;
        }
        let p = run[i + ahead].pos;
        let k = see(w, &run[i], Vec3::new(p.x, w.height(p.x, p.z) + 0.2, p.z));
        let one = |v: bool| v as u32 as f32;
        o.turn.add(&Tally { n: 1.0, clear: one(k == See::Clear), rider: one(k == See::Rider), ground: one(k == See::Ground), outside: one(k == See::Outside), events: 1.0, early: one(k == See::Clear) });
    }
    for r in l.data.rails.iter().filter(|r| (0.02..0.985).contains(&w.progress(r.points[0]))) {
        for speed in [10.0, 14.0] {
            let run = board(l, r, who, speed);
            o.motion(&run[30.min(run.len())..]);
            let all: f32 = r.points.windows(2).map(|w| w[0].distance(w[1])).sum();
            let Some(t) = run.iter().position(|s| s.grind) else { continue };
            let points: Vec<Vec3> = (0..6).map(|k| length(r, all.min(8.0) * k as f32 / 5.0)).collect();
            o.rail.look(w, &run, t, &points);
            // On the rail itself: is a second and a half of the way ahead in view?
            for i in t..run.len() {
                let on = r.points[0].distance(run[i].pos);
                let ahead: Vec<Vec3> = (1..=6).map(|k| on + speed * 0.25 * k as f32).filter(|d| *d < all).map(|d| length(r, d)).collect();
                if run[i].grind && ahead.len() > 1 {
                    let one = std::slice::from_ref(&run[i]);
                    let v: Vec<See> = ahead.iter().map(|p| see(w, &one[0], *p)).collect();
                    let part = |k: See| v.iter().filter(|s| **s == k).count() as f32 / v.len() as f32;
                    o.ride.add(&Tally { n: 1.0, clear: part(See::Clear), rider: part(See::Rider), ground: part(See::Ground), outside: part(See::Outside), ..Default::default() });
                }
            }
        }
    }
    o
}

/// Spreads the work over four threads.
fn spread<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let mut out: Vec<(usize, T)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4).map(|_| s.spawn(|| {
            let mut v = vec![];
            loop {
                let i = next.fetch_add(1, Relaxed);
                if i >= n {
                    return v;
                }
                v.push((i, f(i)));
            }
        })).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    out.sort_by_key(|o| o.0);
    out.into_iter().map(|o| o.1).collect()
}

fn inside(w: &World, p: Vec3) -> bool {
    w.colliders.iter().any(|c| matches!(*c, Collider::Cylinder { base, radius, height } if p.y < base.y + height && (Vec2::new(p.x - base.x, p.z - base.z)).length() < radius))
}

fn main() {
    let cache = std::path::PathBuf::from(std::env::var_os("LUCH_ROOT").unwrap_or(".".into())).join("cache");
    let levels: Vec<Level> = LEVELS.iter().map(|l| world::load_level(&cache, l.id)).collect();
    let q = |v: &mut Vec<f32>, k: f32| {
        v.sort_by(f32::total_cmp);
        v[((v.len() - 1) as f32 * k) as usize]
    };
    if std::env::args().any(|a| a == "spikes") {
        // `spikes 4`: fewer speeds, for a quick estimate.
        let each: usize = std::env::args().filter_map(|a| a.parse().ok()).next().unwrap_or(14);
        let runs = spread(levels.len() * each * 2, |i| {
            let (l, who) = (&levels[i / (each * 2)], Character::ALL[i % 2]);
            let cruise = 11.0 + 0.61 * (14.0 / each as f32).round() * (i / 2 % each) as f32;
            let run = descend(l, who, cruise);
            let wood = run.iter().step_by(12).filter(|s| inside(&l.world, s.camera.eye)).count();
            let mut o = Out::default();
            o.motion(&run);
            o.jerk.sort_by(|a, b| b.0.total_cmp(&a.0));
            (i, cruise, wood, o)
        });
        let mut worst: Vec<_> = runs.iter().flat_map(|(i, c, _, o)| o.jerk.iter().take(3).map(move |j| (j.0, j.1, *c, i / (each * 2), i % 2))).collect();
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (j, z, c, l, h) in worst.iter().take(24) {
            println!("jerk {j:5.1} at z {z:6.0}, cruise {c:.2}, {} {:?}", LEVELS[*l].key, Character::ALL[*h]);
        }
        for l in 0..levels.len() {
            let mut v: Vec<f32> = runs.iter().filter(|r| r.0 / (each * 2) == l).map(|r| r.3.jerk[0].0).collect();
            println!("{:<14} jerk of a run: median {:.1}, worst {:.1}, above 45: {} of {}", LEVELS[l].key, q(&mut v, 0.5), q(&mut v, 1.0), v.iter().filter(|j| **j >= 45.0).count(), v.len());
        }
        println!("camera inside a trunk: {} frames", runs.iter().map(|r| r.2).sum::<usize>());
        return;
    }
    println!("seen 1.5..0.2 s before (h hidden by the hero, s by the slope, f out of frame) | seen exactly 1.5 s before\n{:<27}{:^32}{:^18}{:^32}{:^32} jerk max/99.9%  turn max  shift 99%", "", "rail ahead", "on a rail", "landing", "turn");
    let outs = spread(levels.len() * 2, |i| job(&levels[i / 2], Character::ALL[i % 2]));
    let mut sum = Out::default();
    let line = |name: String, o: &mut Out| {
        let mut j: Vec<f32> = o.jerk.iter().map(|j| j.0).collect();
        let on = if o.ride.n > 0.0 { format!("{:3.0}% h{:2.0} f{:2.0}", 100.0 * o.ride.clear / o.ride.n, 100.0 * o.ride.rider / o.ride.n, 100.0 * o.ride.outside / o.ride.n) } else { "-".into() };
        println!("{name:<27}{} {on:>16}  {} {}  {:5.1} / {:4.1}  {:.2}  {:.2}", o.rail.show(), o.land.show(), o.turn.show(), q(&mut j, 1.0), q(&mut j, 0.999), q(&mut o.rate, 1.0), q(&mut o.slide, 0.99));
    };
    for (i, mut o) in outs.into_iter().enumerate() {
        line(format!("{} {}", LEVELS[i / 2].key, if i % 2 == 0 { "board" } else { "skis" }), &mut o);
        for (a, b) in [(&mut sum.rail, &o.rail), (&mut sum.ride, &o.ride), (&mut sum.land, &o.land), (&mut sum.turn, &o.turn)] {
            a.add(b);
        }
        sum.rate.append(&mut o.rate);
        sum.jerk.append(&mut o.jerk);
        sum.slide.append(&mut o.slide);
    }
    line("all together".into(), &mut sum);
}
