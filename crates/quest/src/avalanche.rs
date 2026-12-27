//! The avalanche. First a slab ahead, on the wall of the couloir, cracks and slides down in plain view; the
//! rider slips past below it, and the front turns after them. From there it runs along the route, keeps the
//! rider's pace and now and then surges almost up to their back. The surge is staged: only the real front
//! ever catches the rider.
use crate::chase::{Hunger, MERCY, Prey};
use crate::ground::Route;
use crate::lane::side;
use crate::math::*;
use core3d::actors;
use core3d::glam::{Vec2, Vec3};
use core3d::scene::World;

const TOP_SPEED: f32 = 27.0;
/// How many metres it covers past the shelter while settling.
const SPILL: f32 = 90.0;
/// The slab cracks when it is this many metres away along the course: it is still in the frame.
const SIGHT: f32 = 118.0;
/// The crack is visible for this many seconds before the slab starts moving.
const CRACK: [f32; 2] = [0.9, 2.6];
/// There is no need to come down faster than this on average: until then the slab waits and the crack grows.
const RUSH: f32 = 10.0;
/// The front reaches the bottom this many seconds after the rider.
const AFTER: f32 = 1.05;
/// A surge: it builds up, holds and falls back, s; and the gap it closes to.
const SURGE: [f32; 3] = [1.7, 1.7, 2.6];
const CLOSE: f32 = 15.0;

/// A slab on the wall: where it comes down from and which way it reaches the course.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    path: [Vec2; 3],
    len: f32,
    /// Metres of the route: where it cracks and where it reaches the bottom.
    pub s: f32,
    foot: f32,
}
impl Slab {
    /// The best place ahead of the event: a tall snowy wall open to view from the course.
    pub fn find(w: &World, route: &Route, start: f32) -> Option<Self> {
        let h = |p: Vec2| w.height(p.x, p.y);
        let mut best: Option<(f32, Self)> = None;
        for i in 0..9 {
            let s = start + 78.0 + i as f32 * 4.5;
            if s + 80.0 > route.length() {
                break;
            }
            let (mid, n) = (route.at(s), side(route.dir(s, 14.0)));
            let from = route.at(s - SIGHT * 0.8);
            let eye = from.extend(h(from) + 2.2);
            for k in [1.0f32, -1.0] {
                for j in 0..8 {
                    let u = 42.0 + j as f32 * 5.0;
                    let top = mid + n * (k * u);
                    let rise = h(top) - h(mid);
                    if rise < 0.38 * u {
                        continue;
                    }
                    let foot = s + 44.0;
                    let path = [top, route.at(s + 10.0) + n * (k * u * 0.22), route.at(foot)];
                    let rock = (0..8).map(|m| bezier(&path, m as f32 / 10.0)).map(|p| w.surface_at(p.x, p.y).rock as f32 / 255.0).sum::<f32>() / 8.0;
                    let bare = w.surface_at(top.x, top.y).rock as f32 / 255.0;
                    let hidden = (1..24).filter(|m| {
                        let q = eye.lerp(top.extend(h(top) + 1.0), *m as f32 / 24.0);
                        h(q.truncate()) > q.z
                    }).count() as f32;
                    // While the rider approaches, the camera looks along the course: the slab and the front
                    // have to stay in the frame.
                    let aside = [(112.0, 0.0), (92.0, 0.0), (72.0, 0.12), (52.0, 0.4), (34.0, 0.7)].map(|(back, u)| {
                        let to = bezier(&path, u) - route.at(s - back);
                        (route.dir(s - back, 10.0).angle_to(to).abs() - 0.50).max(0.0)
                    }).iter().sum::<f32>();
                    let score = rise.min(42.0) - 40.0 * aside - 14.0 * rock - 10.0 * bare - 6.0 * hidden - 0.25 * (u - 56.0).abs();
                    if best.is_none_or(|b| score > b.0) {
                        let len = (0..32).map(|m| bezier(&path, m as f32 / 32.0).distance(bezier(&path, (m + 1) as f32 / 32.0))).sum();
                        best = Some((score, Self { path, len, s, foot }));
                    }
                }
            }
        }
        best.filter(|b| b.0 > -25.0).map(|b| b.1)
    }
}
fn bezier(p: &[Vec2; 3], t: f32) -> Vec2 {
    p[0].lerp(p[1], t).lerp(p[1].lerp(p[2], t), t)
}

#[derive(Clone, Copy, Debug)]
struct Front {
    s: f32,
    speed: f32,
    /// 0 no cloud .. 1 at full height.
    size: f32,
    /// How far it has come down the wall before reaching the bottom.
    down: f32,
    /// Surge: how many metres nearer than the real front the avalanche is now.
    push: f32,
}

#[derive(Clone)]
pub struct Slide {
    now: Front,
    prev: Front,
    hunger: Hunger,
    t: f32,
    gap: f32,
    /// Still coming down the wall.
    slab: Option<Slab>,
    /// Reached the bottom before the rider and is settling.
    spent: bool,
    /// Time to the next surge and how long the current one has been going.
    wait: f32,
    surge: Option<f32>,
    /// The first surge: the one the rider looks back at.
    first: bool,
    /// Metres of the route where the stop is announced.
    stop: Option<f32>,
    pub threat: f32,
    pub caught: bool,
    pub closest: f32,
    /// From what time the gap counts: the slab coming down close by is staged on purpose and does not spoil
    /// the goal.
    fair: f32,
    over: bool,
}

impl Slide {
    pub fn new(gap: f32, prey: &Prey, again: bool) -> Self {
        let f = Front { s: prey.s - if again { gap.max(45.0) } else { gap.max(20.0) }, speed: if again { 8.0 } else { 2.0 }, size: if again { 0.6 } else { 0.05 }, down: 0.0, push: 0.0 };
        Self {
            now: f, prev: f, hunger: Hunger(if again { MERCY } else { -0.6 }), t: 0.0, gap, slab: None, spent: false, wait: if again { 9.0 } else { 3.5 }, surge: None, first: !again, stop: None, threat: 0.0,
            caught: false, closest: f32::MAX, fair: 3.0, over: false,
        }
    }
    /// A slab on the wall ahead.
    pub fn from_slab(gap: f32, slab: Slab, prey: &Prey) -> Self {
        let mut out = Self::new(gap, prey, false);
        out.slab = Some(slab);
        (out.now.speed, out.now.size) = (0.0, 0.05);
        out.prev = out.now;
        out
    }
    /// Whether it is time for the slab to crack.
    pub fn due(slab: &Slab, prey: &Prey) -> bool {
        (slab.s - SIGHT..slab.s - 40.0).contains(&prey.s)
    }
    pub fn halt(&mut self, prey: &Prey) {
        self.stop.get_or_insert(prey.s);
    }
    pub fn hunting(&self) -> bool {
        self.stop.is_none() && !self.over && self.slab.is_none()
    }
    pub fn gone(&self) -> bool {
        self.stop.is_some() && self.now.size < 0.02
    }
    /// The first surge at full height: worth looking back at.
    pub fn looms(&self) -> bool {
        self.first && self.surge.is_some_and(|t| (0.75..2.0).contains(&t))
    }

    pub fn step(&mut self, prey: &Prey, lips: &[f32], dt: f32) {
        self.prev = self.now;
        self.caught = false;
        self.t += dt;
        if self.slab.is_some() {
            self.descend(prey, dt);
            return;
        }
        self.roll(prey, lips, dt);
        let f = &mut self.now;
        let gap = prey.s - f.s;
        if let Some(stop) = self.stop {
            // It rushes past the shelter still at speed and settles: the speed drops together with the cloud.
            let left = ((stop + SPILL - f.s) / SPILL).clamp(0.0, 1.0);
            let want = 24.0 * left.sqrt();
            f.speed += (want - f.speed).clamp(-14.0 * dt, 9.0 * dt);
            let calm = smooth(left * 1.6);
            f.size += (calm - f.size) * ease(if calm < f.size { 0.8 } else { 1.0 }, dt);
        } else {
            if !self.over {
                self.hunger.step(prey, dt);
            }
            let urge = if self.over { 1.0 } else { self.hunger.urge() };
            let keep = (23.0 + (prey.along - 9.0) * 2.3).clamp(20.0, 42.0) + 3.0 * wobble(self.t * 0.45, 5.0);
            let mut want = prey.along + 0.55 * (gap - lerp(keep, -20.0, urge));
            want = want.max(lerp(6.0, 17.0, urge)).min(TOP_SPEED);
            // The slide gathers speed over the first seconds: first a crack, then a wall.
            want = want.min(3.0 + self.t * 7.0);
            f.speed += (want - f.speed).clamp(-9.0 * dt, 7.5 * dt);
            f.size += (1.0 - f.size) * ease(0.55, dt);
            self.closest = self.closest.min(if self.t > self.fair { gap } else { f32::MAX });
            if gap < 0.8 && !self.over {
                self.caught = true;
                self.over = true;
            }
        }
        f.s += f.speed * dt;
        let near = 1.0 - smooth((prey.s - f.s - f.push - 6.0) / 60.0);
        let aim = if self.stop.is_some() { 0.0 } else { (0.2 + 0.8 * near).max(self.hunger.urge() * near) };
        self.threat += (aim * self.now.size.sqrt() - self.threat) * ease(1.8, dt);
    }

    /// Coming down the wall. The speed is chosen to reach the bottom right behind the rider, not in front.
    fn descend(&mut self, prey: &Prey, dt: f32) {
        let Some(slab) = self.slab else { return };
        let f = &mut self.now;
        let left = slab.len - f.down;
        let eta = (slab.foot - prey.s) / prey.along.max(prey.pace * 0.7).max(2.0) + AFTER;
        let go = f.speed > 0.0 || self.t > CRACK[0] && left > RUSH * eta || self.t > CRACK[1];
        if go && !self.spent {
            let want = (left / eta.max(0.25)).clamp(5.0, 34.0);
            // It does not break away at once: it creeps first.
            let push = 5.0 + 9.0 * smooth(f.speed / 4.0);
            f.speed += (want - f.speed).clamp(-10.0 * dt, push * dt);
        }
        f.down = (f.down + f.speed * dt).min(slab.len);
        let grown = 0.05 + 0.20 * smooth(self.t / 0.7) + 0.60 * smooth(f.down / (0.42 * slab.len));
        f.size = if self.spent { f.size - 0.45 * dt } else { grown };
        // While it is on the wall, the "gap" is simply the distance.
        let p = bezier(&slab.path, f.down / slab.len);
        f.s = prey.s - xz(prey.pos).distance(p).max(12.0);
        let aim = 0.30 + 0.35 * smooth(f.down / slab.len);
        self.threat += (aim - self.threat) * ease(2.5, dt);
        if self.stop.is_some() {
            self.spent = true;
        }
        if self.spent {
            f.speed *= (-3.0 * dt).exp();
            if f.size <= 0.02 {
                // The rider fell behind their own avalanche: the next one comes from behind their back.
                *self = Self { stop: self.stop, now: Front { size: 0.0, ..Self::new(self.gap, prey, false).now }, ..Self::new(self.gap, prey, false) };
                self.prev = self.now;
            }
        } else if f.down >= slab.len {
            if prey.s > slab.foot + 6.0 {
                f.s = slab.foot;
                (self.slab, self.t, self.wait, self.fair) = (None, 4.0, 2.2, 13.0);
                self.prev = self.now;
            } else {
                self.spent = true;
            }
        }
    }

    /// Surges: the front closes in almost completely, runs alongside and falls back. It keeps off before
    /// jumps.
    fn roll(&mut self, prey: &Prey, lips: &[f32], dt: f32) {
        let gap = prey.s - self.now.s;
        let calm = self.stop.is_none() && !self.over && self.hunger.urge() < 0.2;
        self.wait -= dt;
        if self.surge.is_none() && self.wait <= 0.0 && calm && self.now.size > 0.7 && prey.pace > 9.0 && !prey.down {
            let far = prey.s + prey.pace * 4.2;
            if !lips.iter().any(|l| (prey.s - 30.0..far).contains(l)) {
                self.surge = Some(0.0);
            }
        }
        let mut k = 0.0;
        if let Some(t) = &mut self.surge {
            *t += dt;
            let [a, b, c] = SURGE;
            k = smooth(*t / a) * (1.0 - smooth((*t - a - b) / c));
            if *t >= a + b + c {
                (self.surge, self.first) = (None, false);
                self.wait = 6.5 + 2.0 * wobble(self.t, 1.0);
            }
        }
        // The rider's braking must not jerk the front.
        let want = k * (gap - CLOSE).max(0.0) * if calm { 1.0 } else { 0.0 };
        self.now.push += (want - self.now.push).clamp(-14.0 * dt, 22.0 * dt);
    }

    pub fn view(&self, world: &World, route: &Route, prey: &Prey, k: f32) -> actors::Avalanche {
        let size = lerp(self.prev.size, self.now.size, k);
        let push = lerp(self.prev.push, self.now.push, k);
        let t = self.t;
        if let Some(slab) = &self.slab {
            let u = lerp(self.prev.down, self.now.down, k) / slab.len;
            let p = bezier(&slab.path, u);
            let d = (bezier(&slab.path, (u + 0.06).min(1.0)) - bezier(&slab.path, (u - 0.06).max(0.0))).normalize_or(Vec2::Y);
            let h = |q: Vec2| world.height(q.x, q.y);
            let dir = Vec3::new(d.x, (h(p + d * 5.0) - h(p - d * 5.0)) / 10.0, d.y).normalize_or(Vec3::Z);
            return actors::Avalanche {
                front: Vec3::new(p.x, h(p), p.y),
                dir,
                half_width: lerp(15.0, 34.0, smooth((u - 0.1) / 0.8)),
                height: (14.0 + 0.12 * self.now.speed + 3.0 * wobble(t * 1.1, 7.0) * smooth(u * 2.0 - 1.0)) * size,
                speed: self.now.speed,
                gap: prey.s - lerp(self.prev.s, self.now.s, k),
                threat: self.threat,
            };
        }
        let s = lerp(self.prev.s, self.now.s, k) + push;
        let p = route.at(s);
        let d = route.dir(s, 14.0);
        let h = |s: f32| {
            let q = route.at(s);
            world.height(q.x, q.y)
        };
        let dir = Vec3::new(d.x, (h(s + 7.0) - h(s - 7.0)) / 14.0, d.y).normalize_or(Vec3::Z);
        actors::Avalanche {
            front: Vec3::new(p.x, world.height(p.x, p.y), p.y),
            dir,
            half_width: (40.0 + 5.0 * wobble(t * 0.8, 2.0)) * (0.45 + 0.55 * size),
            height: (14.0 + 3.0 * wobble(t * 1.1, 7.0) + 0.12 * self.now.speed) * size,
            speed: self.now.speed + ((self.now.push - self.prev.push) / crate::STEP).max(-0.6 * self.now.speed),
            gap: prey.s - s,
            threat: self.threat,
        }
    }
    /// The blast of air in front of the avalanche, m/s: noticeable from thirty metres.
    pub fn gust(&self, prey: &Prey) -> f32 {
        let gap = prey.s - self.now.s - self.now.push;
        self.now.speed * 0.75 * self.now.size * (1.0 - smooth((gap - 4.0) / 28.0)) * smooth((gap + 30.0) / 30.0)
    }
}
