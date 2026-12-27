//! Cameras the physics does not handle: the start on the ridge, the fire in the village, free flight in photo
//! mode. Between them and the riding camera there is always a smooth transition, not a cut.
use crate::input::Drive;
use core3d::{
    atmosphere::smooth,
    frame::Camera,
    glam::{Quat, Vec3},
    level::LevelId,
    scene::World,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    /// The rider waits on the ridge, the camera drifts slowly.
    Top,
    /// "Who's riding?": the camera circles the standing rider.
    Hero,
    Ride,
    Fire,
    Photo,
}

pub struct Director {
    shot: Shot,
    /// The camera the transition started from and its progress 0..1.
    from: Option<Camera>,
    blend: f32,
    time: f32,
    pub still: bool,
    /// How far to shift the rider from the menu: 1 in a wide window, less in a narrow one, or they would go
    /// over the edge.
    pub side: f32,
    photo: (Vec3, f32, f32),
    speed: Vec3,
    last: Option<Camera>,
}

fn raise(world: &World, mut p: Vec3, over: f32) -> Vec3 {
    p.y = p.y.max(world.height(p.x, p.z) + over);
    p
}
fn look(eye: Vec3, target: Vec3, fov: f32) -> Camera {
    Camera { eye, dir: (target - eye).normalize(), up: Vec3::Y, fov_y: fov, cut: false }
}

impl Director {
    pub fn new() -> Self {
        Self { shot: Shot::Top, from: None, blend: 1.0, time: 0.0, still: false, side: 1.0, photo: (Vec3::ZERO, 0.0, 0.0), speed: Vec3::ZERO, last: None }
    }
    pub fn shot(&self) -> Shot {
        self.shot
    }
    /// Changes the shot. `soft` = false does it at once, without a transition (the screen is dark at that
    /// moment).
    pub fn cut_to(&mut self, shot: Shot, soft: bool) {
        if shot == Shot::Photo
            && let Some(c) = self.last
        {
            self.photo = (c.eye, c.dir.x.atan2(c.dir.z), c.dir.y.asin());
            self.speed = Vec3::ZERO;
        }
        self.from = if soft { self.last } else { None };
        self.time = 0.0;
        (self.shot, self.blend) = (shot, if soft { 0.0 } else { 1.0 });
    }

    /// The camera of the frame. `ride` is the physics camera, `rider` the point of the rider's pelvis.
    pub fn camera(&mut self, dt: f32, ride: Camera, rider: Vec3, world: &World, d: &Drive) -> Camera {
        self.time += dt;
        // "Reduce motion": the camera stands still instead of drifting.
        let t = if self.still { 0.0 } else { self.time };
        let mut c = match self.shot {
            Shot::Ride => ride,
            Shot::Top => {
                // The title is on the left, so the rider keeps to the right third, with the sun to the right
                // of them.
                let yaw = world.spawn_yaw + 0.16 + 0.05 * (t * 0.11).sin();
                let (f, r) = (Vec3::new(yaw.sin(), 0.0, yaw.cos()), Vec3::new(-yaw.cos(), 0.0, yaw.sin()));
                let dist = 5.6 + 0.5 * (t * 0.083).sin();
                let eye = raise(world, rider - f * dist - r * 1.35 * self.side + Vec3::Y * 0.75, 0.9);
                look(eye, eye + f * 10.0 + Vec3::Y * (-0.55 + 0.12 * (t * 0.07).sin()), 0.80)
            }
            Shot::Hero => {
                // A full circle in about a minute. It starts from the front and side: the face is the first
                // thing you see.
                let yaw = world.spawn_yaw + 2.6 + t * 0.11;
                let (f, r) = (Vec3::new(yaw.sin(), 0.0, yaw.cos()), Vec3::new(-yaw.cos(), 0.0, yaw.sin()));
                let away = 3.7 / self.side.sqrt();
                let eye = raise(world, rider - f * away + Vec3::Y * 0.35, 0.7);
                // The rider stands in the right half, the names are on the left.
                look(eye, rider + Vec3::Y * 0.05 - r * (0.85 * self.side), 0.62)
            }
            Shot::Fire => {
                // The rider is large on the right, the fire farther away and nearer the middle, the menu on
                // the left. The angle is counted from where the rider stopped, so the composition is the same
                // wherever they came from.
                let to = world.finish - rider;
                let (gap, yaw) = (to.x.hypot(to.z), if to.x.hypot(to.z) > 0.5 { to.x.atan2(to.z) } else { world.spawn_yaw });
                let away = 6.0 / self.side.sqrt();
                let apart = 0.29 + 0.05 * (t * 0.09).sin();
                let yaw = yaw - apart - (away * apart.sin() / gap.max(0.5)).min(1.0).asin();
                let eye = raise(world, rider - Vec3::new(yaw.sin(), 0.0, yaw.cos()) * away + Vec3::Y * 1.2, 1.0);
                let yaw = yaw + (0.38 * self.side).atan();
                let down = (rider.y - 0.1 - eye.y) / away;
                look(eye, eye + Vec3::new(yaw.sin(), down, yaw.cos()), 0.72)
            }
            Shot::Photo => {
                let (eye, yaw, pitch) = &mut self.photo;
                *yaw -= d.look.x;
                *pitch = (*pitch + d.look.y).clamp(-1.35, 1.35);
                let q = Quat::from_rotation_y(*yaw) * Quat::from_rotation_x(-*pitch);
                let (f, r) = (q * Vec3::Z, q * -Vec3::X);
                let wish = (f * d.fly.x + r * d.steer + Vec3::Y * d.fly.y) * 7.0;
                self.speed += (wish - self.speed) * (1.0 - (-dt * 7.0).exp());
                *eye += self.speed * dt;
                // No farther than a hundred metres from the rider: beyond that the world is not made to be
                // looked at closely.
                *eye = rider + (*eye - rider).clamp_length_max(100.0);
                *eye = raise(world, *eye, 0.35);
                Camera { eye: *eye, dir: f, up: Vec3::Y, fov_y: ride.fov_y, cut: false }
            }
        };
        if let Some(a) = self.from {
            let long = match self.shot {
                Shot::Fire => 3.5,
                Shot::Top => 1.4,
                Shot::Hero => 1.6,
                Shot::Ride => 1.7,
                Shot::Photo => 0.0,
            };
            self.blend += if long > 0.0 { dt / long } else { 1.0 };
            let k = smooth(self.blend);
            if self.blend >= 1.0 {
                self.from = None;
            } else {
                let eye = raise(world, a.eye.lerp(c.eye, k), 0.6);
                c = Camera { eye, dir: a.dir.lerp(c.dir, k).normalize(), up: a.up.lerp(c.up, k).normalize(), fov_y: a.fov_y + (c.fov_y - a.fov_y) * k, cut: false };
            }
        }
        self.last = Some(c);
        c
    }
}

/// The menu camera over the ride: it turns exactly far enough for the rider to come out from under the list
/// to the right. `k` from 0 to 1.
pub fn aside(c: Camera, rider: Vec3, aspect: f32, k: f32) -> Camera {
    let to = rider - c.eye;
    let half = (c.fov_y * 0.5).tan() * aspect;
    let mut now = to.x.atan2(to.z) - c.dir.x.atan2(c.dir.z);
    now -= (now / std::f32::consts::TAU).round() * std::f32::consts::TAU;
    // A growing angle is a turn to the left, so a rider to the right of the middle has a negative angle.
    let turn = (now + (0.5 * half).atan()).max(0.0) * k;
    let q = Quat::from_rotation_y(turn);
    Camera { dir: q * c.dir, up: q * c.up, ..c }
}

/// A short look back when the avalanche comes down: the camera goes around the rider and returns. The rider
/// is still under control meanwhile, and moving the mouse brings the camera back at once.
#[derive(Default)]
pub struct Glance {
    /// Time of the glance and how far the camera has gone around the rider, 0..1.
    t: Option<f32>,
    turn: f32,
    /// What was looked back at: its last known place, so that the return is smooth.
    at: Vec3,
}
impl Glance {
    const THERE: f32 = 0.45;
    const HOLD: f32 = 0.6;
    const BACK: f32 = 0.45;
    pub fn start(&mut self, at: Vec3) {
        (self.t, self.at) = (Some(0.0), at);
    }
    /// What we are looking at moves.
    pub fn follow(&mut self, at: Vec3) {
        self.at = at;
    }
    pub fn stop(&mut self) {
        *self = Self::default();
    }
    pub fn apply(&mut self, c: Camera, rider: Vec3, world: &World, look: f32, dt: f32) -> Camera {
        if look > 0.004 {
            self.t = None;
        }
        let want = self.t.map_or(0.0, |t| if t < Self::THERE + Self::HOLD { 1.0 } else { 0.0 });
        self.t = self.t.map(|t| t + dt).filter(|t| *t < Self::THERE + Self::HOLD + Self::BACK);
        let rate = dt / if want > 0.0 { Self::THERE } else { Self::BACK };
        self.turn += (want - self.turn).clamp(-rate, rate);
        if self.turn <= 0.0 {
            return c;
        }
        // Not exactly half a turn: the rider stays to the side and does not hide what is behind them.
        let k = smooth(self.turn);
        let q = Quat::from_rotation_y(2.85 * k);
        let mut eye = rider + q * (c.eye - rider);
        // The pursuer runs along the trail: a step aside, so that the rider does not cover it.
        let away = rider - self.at;
        eye += Vec3::new(away.z, 0.0, -away.x).normalize_or_zero() * 1.5 * k;
        // Lower down the slope the camera sinks towards the snow: the avalanche rises above the rider instead
        // of hiding behind the break of the slope.
        eye.y += (world.height(eye.x, eye.z) + 1.5 - eye.y) * k;
        let eye = raise(world, eye, 0.7);
        let to = (self.at - eye).normalize_or(q * c.dir) * 0.7 + (rider - eye).normalize_or(q * c.dir) * 0.3;
        // The view leaves the rider only at the end of the turn, or they would drop out of the frame.
        let dir = (q * c.dir).lerp(to, k * k * k).normalize_or(c.dir);
        Camera { eye, dir, up: (q * c.up).lerp(Vec3::Y, k), ..c }
    }
}

/// Shaking of the ground: an avalanche, a fallen pine, the bear close by. `k` from 0 to 1.
pub fn shake(c: Camera, k: f32, time: f32) -> Camera {
    if k < 0.002 {
        return c;
    }
    // Two incommensurate frequencies per axis: the shaking does not read as a swing.
    let n = |a: f32, b: f32| 0.6 * (time * a).sin() + 0.4 * (time * b + 1.7).sin();
    let k = k.min(1.0) * 0.009;
    let right = c.dir.cross(c.up).normalize();
    let q = Quat::from_axis_angle(right, k * n(71.0, 43.0)) * Quat::from_axis_angle(c.up, k * 0.8 * n(59.0, 37.0)) * Quat::from_axis_angle(c.dir, k * 0.7 * n(47.0, 29.0));
    Camera { dir: (q * c.dir).normalize(), up: (q * c.up).normalize(), ..c }
}

/// The fade under which the world is replaced: it darkens, changes, lightens.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Swap {
    /// Near the same place.
    Respawn,
    /// To a checkpoint: a share of the route.
    Return(f32),
    /// The same run from the beginning.
    Restart,
    /// To the start, under the main menu.
    Home,
    Load(LevelId),
    /// Another rider in the same place.
    Hero,
}
impl Swap {
    /// A change of run matters more than a move within the same run.
    fn weight(self) -> u8 {
        matches!(self, Swap::Restart | Swap::Home | Swap::Load(_)) as u8
    }
}
#[derive(Default)]
pub struct Veil {
    swap: Option<Swap>,
    t: f32,
    level: f32,
    /// A repeat of the run: there is nothing to wait for, so everything is twice as short.
    brisk: bool,
    /// Keep the dark: the level is still being assembled.
    pub hold: bool,
}
impl Veil {
    const OUT: f32 = 0.18;
    const HOLD: f32 = 0.06;
    const IN: f32 = 0.36;
    /// The whole repeat together: 0.25 s.
    const BRISK: f32 = 0.42;
    pub fn start(&mut self, s: Swap) {
        match self.swap {
            None => (self.swap, self.t) = (Some(s), self.level * Self::OUT),
            // "Start over" while a new level has not opened yet: that is the new level itself.
            Some(Swap::Load(_)) if s == Swap::Restart => {}
            // The player changed their mind while it was getting dark: the last decision is the right one.
            Some(_) if s.weight() == 1 => self.swap = Some(s),
            _ => {}
        }
    }
    /// The return to the checkpoint is no longer needed: the light comes back from wherever the fade had got
    /// to.
    pub fn cancel(&mut self) {
        if self.swap.is_some_and(|s| s.weight() == 0) {
            self.swap = None;
            self.t = (1.0 - self.level) * Self::IN;
        }
    }
    /// A new run is ahead, not a return within the same one.
    pub fn starting(&self) -> bool {
        self.hold || self.swap.is_some_and(|s| s.weight() == 1)
    }
    pub fn busy(&self) -> bool {
        self.level > 0.0 || self.swap.is_some()
    }
    /// Returns (darkness, what to replace in exactly this frame).
    pub fn update(&mut self, dt: f32) -> (f32, Option<Swap>) {
        if let Some(s) = self.swap {
            self.brisk = s == Swap::Restart;
        }
        self.t += if self.brisk { dt / Self::BRISK } else { dt };
        let mut now = None;
        if self.swap.is_some() {
            self.level = (self.t / Self::OUT).min(1.0);
            if self.level >= 1.0 {
                now = self.swap.take();
                self.t = -Self::HOLD;
            }
        } else if self.hold {
            self.t = -Self::HOLD;
        } else if self.level > 0.0 {
            self.level = 1.0 - (self.t / Self::IN).clamp(0.0, 1.0);
        }
        (smooth(self.level), now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn veil_stays_dark_until_level_is_ready() {
        let mut v = Veil::default();
        v.start(Swap::Load(LevelId::Avalanche));
        while v.update(0.01).1.is_none() {}
        v.hold = true;
        assert!((0..900).all(|_| v.update(0.01).0 == 1.0));
        v.hold = false;
        (0..60).for_each(|_| _ = v.update(0.01));
        assert!(!v.busy());
    }
    #[test]
    fn last_decision_wins_while_it_darkens() {
        let after = |list: &[Swap]| {
            let mut v = Veil::default();
            list.iter().for_each(|s| v.start(*s));
            (0..99).find_map(|_| v.update(0.01).1)
        };
        assert_eq!(after(&[Swap::Home, Swap::Restart]), Some(Swap::Restart), "from pause to the menu and straight to 'Continue'");
        assert_eq!(after(&[Swap::Restart, Swap::Home]), Some(Swap::Home));
        let load = Swap::Load(LevelId::Village);
        assert_eq!(after(&[load, Swap::Restart]), Some(load));
        assert_eq!(after(&[Swap::Return(0.5), Swap::Hero]), Some(Swap::Return(0.5)));
    }
    #[test]
    fn restart_is_dark_for_less_than_a_third_of_a_second() {
        let mut v = Veil::default();
        v.start(Swap::Restart);
        let mut n = 0;
        while v.busy() && n < 999 {
            v.update(1.0 / 240.0);
            n += 1;
        }
        assert!(n as f32 / 240.0 <= 0.30, "{n}");
        v.start(Swap::Return(0.5));
        (0..10).for_each(|_| _ = v.update(0.01));
        v.cancel();
        assert!((0..60).all(|_| v.update(0.01).1.is_none()) && !v.busy(), "rewinding cancels the return");
    }
    #[test]
    fn veil_swaps_once_in_full_dark() {
        let mut v = Veil::default();
        v.start(Swap::Home);
        v.start(Swap::Respawn);
        let mut swaps = 0;
        let mut secs = 0.0;
        while v.busy() && secs < 3.0 {
            let (dark, s) = v.update(1.0 / 120.0);
            if let Some(s) = s {
                assert_eq!((s, dark), (Swap::Home, 1.0), "leaving for the menu matters more than returning to the course");
                swaps += 1;
            }
            secs += 1.0 / 120.0;
        }
        assert_eq!(swaps, 1);
        assert!((0.5..0.75).contains(&secs), "{secs}");
        assert_eq!(v.update(0.01), (0.0, None));
    }
}

#[cfg(test)]
mod menu_camera {
    use super::*;
    #[test]
    fn glance_looks_back_and_returns() {
        let world = world_flat();
        let ahead = look(Vec3::new(0.0, 2.0, -5.0), Vec3::Y, 0.9);
        let mut g = Glance::default();
        g.start(Vec3::new(4.0, 6.0, -60.0));
        let (mut back, mut secs) = (0.0, 0.0);
        while g.t.is_some() || g.turn > 0.0 {
            let c = g.apply(ahead, Vec3::Y, &world, 0.0, 0.01);
            back += if c.dir.z < -0.7 { 0.01 } else { 0.0 };
            secs += 0.01;
        }
        assert!((0.6..1.2).contains(&back) && (1.0..1.6).contains(&secs), "back {back}, in all {secs}");
        g.start(Vec3::new(4.0, 6.0, -60.0));
        (0..50).for_each(|_| _ = g.apply(ahead, Vec3::Y, &world, 0.0, 0.01));
        (0..50).for_each(|_| _ = g.apply(ahead, Vec3::Y, &world, 0.02, 0.01));
        assert_eq!(g.apply(ahead, Vec3::Y, &world, 0.0, 0.01).dir, ahead.dir, "the mouse interrupts");
        assert_eq!(shake(ahead, 0.0, 3.0).dir, ahead.dir);
        assert!((0..100).all(|i| shake(ahead, 1.0, i as f32 * 0.03).dir.angle_between(ahead.dir) < 0.02));
    }
    fn world_flat() -> World {
        let grid = core3d::grid::Grid { w: 64, h: 64, cell: 1.0, origin: core3d::glam::Vec2::splat(-32.0), data: vec![0.0; 64 * 64] };
        World {
            near: grid,
            surface: Default::default(),
            far: Default::default(),
            sun_horizon: Default::default(),
            far_sun_horizon: Default::default(),
            lamp_map: Default::default(),
            trees: vec![],
            props: vec![],
            lamps: vec![],
            garlands: vec![],
            cables: vec![],
            smoke: vec![],
            colliders: vec![],
            route: vec![],
            landmarks: vec![],
            spawn: Vec3::ZERO,
            spawn_yaw: 0.0,
            finish: Vec3::ZERO,
        }
    }
    #[test]
    fn rider_steps_out_from_under_the_menu() {
        let ndc = |c: Camera, p: Vec3, aspect: f32| {
            let (d, right) = (p - c.eye, c.dir.cross(c.up).normalize());
            d.dot(right) / d.dot(c.dir) / ((c.fov_y * 0.5).tan() * aspect)
        };
        for yaw in [0.0f32, 1.4, 3.1, -2.9] {
            let c = look(Vec3::ZERO, Vec3::new(yaw.sin(), 0.0, yaw.cos()), 0.9);
            for off in [-0.3f32, 0.0, 0.2] {
                let p = Vec3::new((yaw + off).sin(), 0.0, (yaw + off).cos()) * 5.0;
                assert!((ndc(aside(c, p, 1.6, 1.0), p, 1.6) - 0.5).abs() < 1e-3, "{yaw} {off}");
                assert!((ndc(aside(c, p, 1.6, 0.0), p, 1.6) - ndc(c, p, 1.6)).abs() < 1e-5);
            }
            // Already on the right: leave it alone.
            let p = Vec3::new((yaw - 0.55).sin(), 0.0, (yaw - 0.55).cos()) * 5.0;
            assert!((aside(c, p, 1.6, 1.0).dir - c.dir).length() < 1e-5);
        }
    }
}
