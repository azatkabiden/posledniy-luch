//! Камера: пружинная, сзади и чуть выше, смотрит туда, куда райдер едет.
use crate::math::*;
use crate::obstacles::{Obstacles, contact};
use core3d::frame::Camera;
use core3d::glam::{Quat, Vec2, Vec3};
use core3d::scene::World;

/// Что камера знает о райдере.
pub struct Subject {
    /// Точка внимания (низ груди).
    pub at: Vec3,
    pub vel: Vec3,
    /// Направление вниз по маршруту и направление движения (единичные, горизонтальные).
    pub route: Vec3,
    pub travel: Vec3,
    pub path_rate: f32,
    pub lean: f32,
    pub airborne: bool,
    /// Стоит или сидит: камера ближе и ниже.
    pub calm: f32,
}

#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub dir: Vec3,
    pub up: Vec3,
    pub fov: f32,
}
impl View {
    pub fn blend(&self, o: &View, t: f32, cut: bool) -> Camera {
        Camera {
            eye: self.eye.lerp(o.eye, t),
            dir: self.dir.lerp(o.dir, t).normalize(),
            up: self.up.lerp(o.up, t).normalize(),
            fov_y: lerp(self.fov, o.fov, t),
            cut,
        }
    }
}

#[derive(Clone)]
pub struct Chase {
    /// Горизонтальное направление от камеры к райдеру.
    dir: S3,
    /// Отставание точки внимания от райдера.
    focus: S3,
    dist: S1,
    /// Подъём над желаемой высотой, если мешает рельеф.
    lift: S1,
    dodge: S3,
    pitch: S1,
    fov: S1,
    roll: S1,
    height: S1,
    orbit: [S1; 2],
    look: Vec2,
    look_idle: f32,
    prev_v: Vec3,
}

impl Chase {
    pub fn new(s: &Subject) -> Self {
        Self {
            dir: S3::at(norm_or(s.travel + s.route, s.route)),
            focus: S3::default(),
            dist: S1::at(5.8),
            lift: S1::at(0.0),
            dodge: S3::default(),
            pitch: S1::at(-0.17),
            fov: S1::at(0.90),
            roll: S1::default(),
            height: S1::at(1.5),
            orbit: [S1::default(); 2],
            look: Vec2::ZERO,
            look_idle: 10.0,
            prev_v: s.vel,
        }
    }

    /// Приращение ручного обзора за кадр, рад.
    pub fn turn(&mut self, look: Vec2) {
        if look.length_squared() > 1e-9 {
            self.look += look.clamp_length_max(0.6);
            self.look.x = self.look.x.clamp(-2.9, 2.9);
            self.look.y = self.look.y.clamp(-0.45, 0.75);
            self.look_idle = 0.0;
        }
    }

    pub fn step(&mut self, world: &World, obstacles: &Obstacles, s: &Subject, dt: f32) -> View {
        let speed = s.vel.length();
        self.look_idle += dt;
        // Мягкий возврат, когда игрок перестал крутить обзор.
        let back = smooth((self.look_idle - 1.4) / 1.6) * smooth((speed - 1.0) / 4.0).max(0.25);
        self.look *= 1.0 - ease(2.2 * back, dt);
        let yaw = self.orbit[0].step(self.look.x, 14.0, 1.0, dt);
        let tilt = self.orbit[1].step(self.look.y, 14.0, 1.0, dt);

        // Между линией склона и траекторией: дуги читаются, а горизонт не мечется.
        let ahead = Quat::from_rotation_y(-(s.path_rate * 0.55).clamp(-0.5, 0.5)) * s.travel;
        let along = lerp(0.0, 0.52, smooth(speed / 5.0));
        let want = norm_or(s.route * (1.0 - along) + ahead * along, s.route);
        let rate = if s.airborne { 1.2 } else { 1.9 };
        self.dir.step(want, rate, 1.0, dt);
        let dir = norm_or(Vec3::new(self.dir.x.x, 0.0, self.dir.x.z), s.route);

        // Точка внимания держит скорость райдера, но смягчает толчки; в прыжке отстаёт по высоте.
        // Вбок тоже: в дуге райдер чуть уходит из центра кадра внутрь поворота.
        let dv = (s.vel - self.prev_v).clamp_length_max(1.5);
        self.prev_v = s.vel;
        self.focus.v -= dv * Vec3::new(0.55, if s.airborne { 0.55 } else { 0.75 }, 0.35);
        self.focus.step(Vec3::ZERO, if s.airborne { 2.6 } else { 4.2 }, 1.0, dt);
        self.focus.x = self.focus.x.clamp_length_max(1.3);
        let focus = s.at + self.focus.x;

        let dist = self.dist.step(lerp(5.4 + 0.115 * speed.min(24.0), 4.9, s.calm) + if s.airborne { 0.7 } else { 0.0 }, 1.6, 1.0, dt);
        let height = self.height.step(lerp(1.45 + 0.012 * speed, 1.05, s.calm), 1.6, 1.0, dt);
        let back = Quat::from_rotation_y(-yaw) * -dir;
        let flat = dist * (tilt * 0.9).cos();
        let mut eye = focus + back * flat + Vec3::Y * (height + dist * (tilt * 0.9).sin());

        // Препятствия: плавно огибаем заранее, вплотную выталкиваем жёстко.
        let mut push = Vec3::ZERO;
        let p = eye + self.dodge.x;
        for o in obstacles.near(p) {
            if let Some((n, d)) = contact(o, p, 1.5) {
                push += Vec3::new(n.x, n.y.max(0.0) * 0.5, n.z) * d;
            }
        }
        let goal = (self.dodge.x + push.clamp_length_max(2.0)) * if push == Vec3::ZERO { 0.0 } else { 1.0 };
        self.dodge.step(goal.clamp_length_max(3.0), if push == Vec3::ZERO { 1.8 } else { 6.5 }, 1.0, dt);
        eye += self.dodge.x;

        // Рельеф: под камерой и между ней и райдером.
        let mut need: f32 = 0.0;
        for (k, clear) in [(0.0, 1.0), (0.25, 0.85), (0.5, 0.55)] {
            let q = eye.lerp(focus, k);
            let gap = q.y - world.height(q.x, q.z);
            need = need.max((clear - gap) / (1.0 - k));
        }
        let near = eye - back * -1.2;
        need = need.max(world.height(near.x, near.z) + 0.8 - eye.y);
        let up = self.lift.x < need;
        self.lift.step(need, if up { 9.0 } else { 2.2 }, 1.0, dt);
        eye.y += self.lift.x.max(0.0);
        for o in obstacles.near(eye) {
            if let Some((n, d)) = contact(o, eye, 0.35) {
                eye += n * d;
            }
        }
        eye.y = eye.y.max(world.height(eye.x, eye.z) + 0.55);

        // Райдер чуть ниже центра кадра, над ним горизонт и панорама.
        let to = focus + dir * (0.6 + 0.05 * speed) - eye;
        let to = norm_or(to, dir);
        let pitch = self.pitch.step(to.y.clamp(-0.99, 0.99).asin() + lerp(0.055, 0.085, s.calm), 7.0, 1.0, dt).clamp(-0.98, 0.7);
        let side = Vec3::new(to.x, 0.0, to.z).normalize_or(dir);
        let look = side * pitch.cos() + Vec3::Y * pitch.sin();
        // Крен едва заметен: сильнее уже укачивает.
        let roll = self.roll.step((s.lean * 0.05).clamp(-0.045, 0.045), 2.5, 1.0, dt);
        let up = Quat::from_axis_angle(look, roll) * Vec3::Y;
        let fov = self.fov.step(0.88 + 0.07 * smooth((speed - 6.0) / 16.0), 1.5, 1.0, dt);
        View { eye, dir: look, up, fov }
    }
}
