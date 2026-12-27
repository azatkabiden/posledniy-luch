//! Scripted rides: they give a plausible `FrameState` without physics.
use core3d::{
    frame::{BoardContact, Camera, FrameState},
    glam::{Mat3, Mat4, Quat, Vec3},
    rig::RiderPose,
    scene::World,
};

pub const ALL: [&str; 9] = ["plaza", "carve", "skid", "brake", "land", "village", "groomed", "fall", "powder"];

pub struct Ride {
    name: &'static str,
    t: f32,
    pos: Vec3,
    heading: f32,
    speed: f32,
    vy: f32,
    air: bool,
    cam: Option<Vec3>,
}
fn ss(a: f32, b: f32, x: f32) -> f32 {
    core3d::atmosphere::smooth((x - a) / (b - a))
}

impl Ride {
    pub fn new(name: &'static str, w: &World) -> Self {
        let (x, z) = match name {
            "village" => (0.0, 560.0),
            "groomed" => (1.0, 480.0),
            "plaza" => (0.0, 591.0),
            "avalanche" | "chase" | "buried" => (0.0, 140.0),
            "salvo" => (0.0, 578.0),
            "lights" => (0.0, 464.0),
            _ => (0.0, 40.0),
        };
        Self { name, t: 0.0, pos: Vec3::new(x, w.height(x, z), z), heading: 0.0, speed: if matches!(name, "plaza" | "salvo" | "lights") { 0.6 } else { crate::events::speed(name).unwrap_or(13.5) }, vy: 0.0, air: false, cam: None }
    }
    pub fn length(&self) -> f32 {
        if self.name == "brake" { 4.2 } else { 4.6 }
    }
    pub fn shots(&self) -> Vec<f32> {
        if let Some(v) = crate::events::shots(self.name) {
            return v;
        }
        match self.name {
            "brake" => vec![2.6, 3.0, 3.6],
            "land" => vec![2.62, 2.75, 3.1],
            "village" => vec![2.4, 3.4, 4.4],
            "fall" => vec![2.4, 3.0, 3.8],
            "powder" => vec![2.0, 3.0, 4.0],
            _ => vec![2.35, 2.7, 4.2],
        }
    }
    pub fn step(&mut self, w: &World, dt: f32) -> FrameState {
        self.t += dt;
        let t = self.t;
        let tod = match self.name {
            "skid" | "powder" => 0.36,
            "village" | "groomed" | "plaza" | "salvo" | "lights" => 1.0,
            "avalanche" | "chase" | "wall" | "buried" => 0.52,
            "bear" | "pine" => 0.3,
            "rail" | "lograil" | "logs" => 0.7,
            _ => 0.0,
        };
        let sweep = |k: f32, f: f32| k * (t * f + 0.6).cos();
        // The turn (1/m) and the angle of the board to the velocity.
        let (curve, yaw) = match self.name {
            "carve" | "skiturn" => (sweep(0.085, 2.1), sweep(0.10, 2.1)),
            "rush" | "rushair" => (sweep(0.012, 1.4), 0.05),
            "skid" => (sweep(0.075, 1.9), sweep(0.62, 1.9)),
            "groomed" => (sweep(0.085, 2.0), sweep(0.05, 2.0)),
            "village" => (sweep(0.060, 1.7), sweep(0.30, 1.7)),
            "brake" => (0.0, 1.35 * ss(2.1, 2.45, t)),
            "fall" | "plaza" => (0.0, 0.1),
            _ => (sweep(0.02, 1.4), 0.03),
        };
        if self.name == "brake" && t > 2.2 {
            self.speed = (self.speed - 9.0 * dt).max(0.0);
        }
        let tumbling = self.name == "fall" && t > 2.0;
        if tumbling {
            self.speed = (self.speed - 5.0 * dt).max(0.0);
        }
        self.heading += curve * self.speed * dt;
        let dir = Vec3::new(self.heading.sin(), 0.0, self.heading.cos());
        let old = self.pos;
        self.pos += dir * self.speed * dt;
        let ground = w.height(self.pos.x, self.pos.z);
        let mut impact = 0.0;
        if self.name == "land" && t > 1.4 && !self.air && t < 2.0 {
            self.air = true;
            self.vy = 1.6;
        }
        if self.air {
            self.vy -= 9.81 * dt;
            self.pos.y += self.vy * dt;
            if self.pos.y < ground {
                self.air = false;
                impact = 5.5;
                self.pos.y = ground;
            }
        } else {
            self.pos.y = ground;
        }
        let velocity = (self.pos - old) / dt.max(1e-4);
        let groomed = if self.pos.z > 460.0 && self.pos.x.abs() < 40.0 { 1.0 } else { 0.0 };
        let powder = 0.45 * (1.0 - groomed);
        let up = w.normal(self.pos.x, self.pos.z);
        let a = self.heading + yaw;
        let axis = Vec3::new(a.sin(), 0.0, a.cos());
        let axis = (axis - up * axis.dot(up)).normalize();
        let heel = up.cross(axis);
        let skid = -velocity.dot(heel);
        let g = curve * self.speed * self.speed / 9.81;
        let mut edge = -(g.atan()) * 0.85;
        if self.name == "brake" {
            // The board is sideways: it rides on the edge opposite to the motion.
            edge = -0.5 * ss(2.1, 2.4, t) * skid.signum();
        }
        let depth = if groomed > 0.5 { 0.012 } else { 0.11 };
        let lift = 0.126 * edge.abs().sin() - depth * 0.6;
        let root_pos = self.pos + up * lift;
        let mut rot = Quat::from_axis_angle(axis, edge) * Quat::from_mat3(&Mat3::from_cols(heel, up, axis));
        let mut root = root_pos;
        if tumbling {
            rot = Quat::from_axis_angle(Vec3::X, (t - 2.0) * 7.0) * Quat::from_axis_angle(Vec3::Z, (t - 2.0) * 3.0) * rot;
            root += Vec3::Y * 0.55 - rot * Vec3::Y * 0.75;
        }
        let toe = -heel * edge.signum() * 0.126;
        let c = BoardContact {
            grounded: !self.air && !tumbling,
            tail: self.pos + toe - axis * 0.62,
            nose: self.pos + toe + axis * 0.62,
            edge,
            skid,
            speed: self.speed,
            depth,
            load: (1.0 + g * g).sqrt() + if self.name == "brake" { ss(2.1, 2.4, t) * 0.9 * (self.speed / 8.0).min(1.0) } else { 0.0 },
            impact,
            groomed,
            powder,
            ice: 0.0,
            crash: 0.0,
        };
        let focus = self.pos;
        let cam = self.cam.map_or(focus, |c| c.lerp(focus, 1.0 - (-dt * 14.0f32).exp()));
        self.cam = Some(cam);
        // The viewpoint of the references: x is mirrored because their coordinate system is left-handed.
        let (eye, at, f) = if tod > 0.5 { (Vec3::new(1.05, 2.3, -6.7), Vec3::new(-0.45, 1.12, 0.0), 1.92) } else { (Vec3::new(1.5, 2.25, -6.3), Vec3::new(-0.5, 1.12, 0.0), 2.1f32) };
        let mut eye = cam + eye;
        let floor = w.height(eye.x, eye.z);
        eye.y = eye.y.max(floor + 0.9);
        let d = (cam + at - eye).normalize();
        FrameState {
            time: t,
            dt,
            tod,
            camera: Camera { eye, dir: d, up: Vec3::Y, fov_y: 2.0 * (1.0 / f).atan(), cut: false },
            pose: RiderPose::bind(Mat4::from_rotation_translation(rot, root)),
            velocity,
            contact: c,
            tumbling,
            wind: Vec3::new(-2.6, 0.0, 1.4) * if tod < 0.2 { 1.3 } else { 0.55 },
            storm: 0.0,
        }
    }
}
