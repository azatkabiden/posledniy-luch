//! Камеры, которыми не занимается физика: старт на хребте, костёр в деревне, свободный полёт в режиме фото.
//! Между ними и камерой езды всегда плавный переход, а не склейка.
use crate::input::Drive;
use core3d::{
    atmosphere::smooth,
    frame::Camera,
    glam::{Quat, Vec3},
    scene::World,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    /// Райдер ждёт на хребте, камера медленно плывёт.
    Top,
    Ride,
    Fire,
    Photo,
}

pub struct Director {
    shot: Shot,
    /// Камера, с которой начался переход, и его ход 0..1.
    from: Option<Camera>,
    blend: f32,
    time: f32,
    pub still: bool,
    /// Насколько сдвигать райдера от меню: 1 в широком окне, меньше в узком, иначе он уходит за край.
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
    /// Сменить план. `soft` = false сразу, без перехода (экран в этот момент тёмный).
    pub fn cut_to(&mut self, shot: Shot, soft: bool) {
        if shot == Shot::Photo
            && let Some(c) = self.last
        {
            self.photo = (c.eye, c.dir.x.atan2(c.dir.z), c.dir.y.asin());
            self.speed = Vec3::ZERO;
        }
        self.from = if soft { self.last } else { None };
        (self.shot, self.blend) = (shot, if soft { 0.0 } else { 1.0 });
    }

    /// Камера кадра. `ride` это камера физики, `rider` точка таза райдера.
    pub fn camera(&mut self, dt: f32, ride: Camera, rider: Vec3, world: &World, d: &Drive) -> Camera {
        self.time += dt;
        // «Уменьшить движение»: камера стоит на месте, а не плывёт.
        let t = if self.still { 0.0 } else { self.time };
        let mut c = match self.shot {
            Shot::Ride => ride,
            Shot::Top => {
                // Название слева, поэтому райдер держится в правой трети, солнце правее него.
                let yaw = world.spawn_yaw + 0.16 + 0.05 * (t * 0.11).sin();
                let (f, r) = (Vec3::new(yaw.sin(), 0.0, yaw.cos()), Vec3::new(-yaw.cos(), 0.0, yaw.sin()));
                let dist = 5.6 + 0.5 * (t * 0.083).sin();
                let eye = raise(world, rider - f * dist - r * 1.35 * self.side + Vec3::Y * 0.75, 0.9);
                look(eye, eye + f * 10.0 + Vec3::Y * (-0.55 + 0.12 * (t * 0.07).sin()), 0.80)
            }
            Shot::Fire => {
                let mid = rider.lerp(world.finish + Vec3::Y * 0.5, 0.45 * self.side);
                let a = world.spawn_yaw + 2.5 + t * 0.022;
                let eye = raise(world, mid + Vec3::new(a.sin(), 0.0, a.cos()) * 7.2 / self.side.sqrt() + Vec3::Y * 1.5, 1.0);
                let view = (mid - eye).normalize();
                // Меню слева: точка интереса сдвинута вправо от центра.
                look(eye, mid - view.cross(Vec3::Y).normalize() * 1.6 * self.side, 0.72)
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
                // Не дальше сотни метров от райдера: там мир уже не рассчитан на разглядывание.
                *eye = rider + (*eye - rider).clamp_length_max(100.0);
                *eye = raise(world, *eye, 0.35);
                Camera { eye: *eye, dir: f, up: Vec3::Y, fov_y: ride.fov_y, cut: false }
            }
        };
        if let Some(a) = self.from {
            let long = match self.shot {
                Shot::Fire => 3.5,
                Shot::Top => 1.0,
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

/// Затемнение, под которым мир подменяется: тёмнеет, меняется, светлеет.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Swap {
    Respawn,
    ToTop,
}
#[derive(Default)]
pub struct Veil {
    swap: Option<Swap>,
    t: f32,
    level: f32,
}
impl Veil {
    const OUT: f32 = 0.18;
    const HOLD: f32 = 0.06;
    const IN: f32 = 0.36;
    pub fn start(&mut self, s: Swap) {
        if self.swap.is_none() {
            (self.swap, self.t) = (Some(s), self.level * Self::OUT);
        }
    }
    pub fn busy(&self) -> bool {
        self.level > 0.0 || self.swap.is_some()
    }
    /// Возвращает (темнота, что подменить ровно в этом кадре).
    pub fn update(&mut self, dt: f32) -> (f32, Option<Swap>) {
        self.t += dt;
        let mut now = None;
        if self.swap.is_some() {
            self.level = (self.t / Self::OUT).min(1.0);
            if self.level >= 1.0 {
                now = self.swap.take();
                self.t = -Self::HOLD;
            }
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
    fn veil_swaps_once_in_full_dark() {
        let mut v = Veil::default();
        v.start(Swap::Respawn);
        v.start(Swap::ToTop);
        let mut swaps = 0;
        let mut secs = 0.0;
        while v.busy() && secs < 3.0 {
            let (dark, s) = v.update(1.0 / 120.0);
            if let Some(s) = s {
                assert_eq!((s, dark), (Swap::Respawn, 1.0));
                swaps += 1;
            }
            secs += 1.0 / 120.0;
        }
        assert_eq!(swaps, 1);
        assert!((0.5..0.75).contains(&secs), "{secs}");
        assert_eq!(v.update(0.01), (0.0, None));
    }
}
