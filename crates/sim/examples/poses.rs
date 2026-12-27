//! A storyboard of the movements: a capsule rider from behind and from the side, PNG into
//! shots/sim/. Run: `poses [name]` from the project root.
#[path = "../tests/common/mod.rs"]
mod common;
use core3d::frame::FrameState;
use core3d::glam::{Vec2, Vec3};
use core3d::rig::{BIND, Bone, RiderPose};
use core3d::scene::World;
use sim::{Input, Sim};

const TILE: usize = 300;
const SCALE: f32 = 128.0;

struct Canvas {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
    z: Vec<f32>,
}
/// A view: origin, right, up, towards the viewer; the offset of the tile.
struct Eye {
    o: Vec3,
    r: Vec3,
    u: Vec3,
    b: Vec3,
    at: (usize, usize),
}
impl Canvas {
    fn new(cols: usize, rows: usize) -> Self {
        let (w, h) = (cols * TILE, rows * TILE);
        Self { w, h, rgb: vec![236; w * h * 3], z: vec![f32::MIN; w * h] }
    }
    fn ball(&mut self, e: &Eye, p: Vec3, r: f32, c: Vec3) {
        let q = p - e.o;
        let (x, y, z) = (q.dot(e.r) * SCALE + TILE as f32 * 0.5, TILE as f32 * 0.66 - q.dot(e.u) * SCALE, q.dot(e.b));
        let n = r * SCALE;
        let light = Vec3::new(-0.4, 0.8, 0.5).normalize();
        for j in (y - n).floor() as i32..=(y + n).ceil() as i32 {
            for i in (x - n).floor() as i32..=(x + n).ceil() as i32 {
                if i < 1 || j < 1 || i >= TILE as i32 - 1 || j >= TILE as i32 - 1 {
                    continue;
                }
                let (dx, dy) = ((i as f32 - x) / n, (y - j as f32) / n);
                let d = dx * dx + dy * dy;
                if d > 1.0 {
                    continue;
                }
                let h = (1.0 - d).sqrt();
                let k = (e.at.1 * TILE + j as usize) * self.w + e.at.0 * TILE + i as usize;
                if z + h * r > self.z[k] {
                    self.z[k] = z + h * r;
                    let l = 0.45 + 0.55 * Vec3::new(dx, dy, h).dot(light).max(0.0);
                    for (a, v) in (c * l * 255.0).to_array().into_iter().enumerate() {
                        self.rgb[k * 3 + a] = v as u8;
                    }
                }
            }
        }
    }
    fn rod(&mut self, e: &Eye, a: Vec3, b: Vec3, ra: f32, rb: f32, c: Vec3) {
        let n = ((b - a).length() * SCALE / 2.0).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.ball(e, a.lerp(b, t), ra + (rb - ra) * t, c);
        }
    }
    fn save(&self, name: &str) {
        std::fs::create_dir_all("shots/sim").unwrap();
        let f = std::fs::File::create(format!("shots/sim/{name}.png")).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&self.rgb).unwrap();
        println!("shots/sim/{name}.png");
    }
}

fn draw(c: &mut Canvas, e: &Eye, w: &World, p: &RiderPose) {
    use Bone::*;
    let at = |b: Bone, v: Vec3| p.bones[b as usize].transform_point3(v - BIND[b as usize]);
    let o = Vec3::new(0.95, 0.42, 0.12);
    let (pants, front, back) = (Vec3::new(0.22, 0.24, 0.34), Vec3::new(1.0, 0.62, 0.2), Vec3::new(0.80, 0.28, 0.10));
    let dark = Vec3::splat(0.13);
    for (a, b, s, t) in [(Board, Board, -0.42, 0.42), (BoardNose, BoardNose, 0.42, 0.78), (BoardTail, BoardTail, -0.42, -0.78)] {
        for x in [-0.12, -0.06, 0.0, 0.06, 0.12f32] {
            let up = |z: f32| 0.35 * (z.abs() - 0.60).max(0.0);
            let col = if x < -0.1 { Vec3::new(0.1, 0.75, 0.75) } else if s > 0.2 { Vec3::new(0.95, 0.75, 0.2) } else { Vec3::new(0.2, 0.42, 0.45) };
            let m = (s + t) * 0.5;
            c.rod(e, at(a, Vec3::new(x, up(s), s)), at(a, Vec3::new(x, up(m), m)), 0.013, 0.013, col);
            c.rod(e, at(a, Vec3::new(x, up(m), m)), at(b, Vec3::new(x, up(t), t)), 0.013, 0.013, col);
        }
    }
    let j = |b: Bone| p.pos(b);
    for (f, s, t, up, fo, h, fi, sh, leg, arm) in [
        (FootF, ShinF, ThighF, UpperArmF, ForeArmF, HandF, FingersF, ShoulderF, pants * 1.7, front),
        (FootB, ShinB, ThighB, UpperArmB, ForeArmB, HandB, FingersB, ShoulderB, pants, back),
    ] {
        let z = BIND[f as usize].z;
        c.rod(e, at(f, Vec3::new(-0.10, 0.06, z)), at(f, Vec3::new(0.08, 0.06, z)), 0.055, 0.055, dark);
        c.rod(e, at(f, Vec3::new(0.03, 0.08, z)), at(s, BIND[f as usize] + Vec3::Y * 0.12), 0.07, 0.075, dark);
        c.rod(e, at(s, BIND[f as usize] + Vec3::Y * 0.12), j(s), 0.078, 0.085, leg);
        c.rod(e, j(s), j(t), 0.085, 0.105, leg);
        c.rod(e, j(sh), j(up), 0.09, 0.075, o);
        c.rod(e, j(up), j(fo), 0.072, 0.06, arm);
        c.rod(e, j(fo), j(h), 0.06, 0.05, arm);
        c.rod(e, j(h), j(fi), 0.055, 0.045, dark);
    }
    c.rod(e, j(Pelvis), j(Spine), 0.14, 0.14, o * 0.9);
    c.rod(e, j(Spine), j(Chest), 0.14, 0.15, o);
    c.rod(e, j(Chest), at(Chest, Vec3::new(0.04, 1.28, 0.0)), 0.15, 0.13, o);
    c.rod(e, j(Neck), j(Head), 0.06, 0.06, Vec3::new(0.9, 0.7, 0.6));
    c.ball(e, at(Head, Vec3::new(0.02, 1.56, 0.0)), 0.12, Vec3::new(0.95, 0.75, 0.62));
    c.ball(e, at(Head, Vec3::new(0.035, 1.59, 0.0)), 0.122, Vec3::new(0.85, 0.8, 0.7));
    c.rod(e, at(Head, Vec3::new(-0.085, 1.55, -0.04)), at(Head, Vec3::new(-0.085, 1.55, 0.04)), 0.035, 0.035, dark);
    c.ball(e, at(Pom, BIND[Pom as usize] + Vec3::Y * 0.03), 0.045, Vec3::new(0.9, 0.1, 0.12));
    c.rod(e, at(Pack, Vec3::new(0.21, 1.04, 0.0)), at(Pack, Vec3::new(0.21, 1.26, 0.0)), 0.10, 0.10, Vec3::new(0.35, 0.38, 0.25));
    let l = BIND[Lantern as usize];
    c.rod(e, at(Lantern, l), at(Lantern, l - Vec3::Y * 0.12), 0.012, 0.035, Vec3::new(1.0, 0.9, 0.3));
    let red = Vec3::new(0.85, 0.08, 0.10);
    for (a, b) in [(Scarf0, Scarf1), (Scarf1, Scarf2), (Scarf2, Scarf3), (Scarf3, Scarf4), (Scarf4, Scarf5), (Scarf5, Scarf6)] {
        c.rod(e, j(a), j(b), 0.03, 0.03, red);
    }
    // Snow: sparse points over the surface.
    for a in -14..=14 {
        for b in -14..=14 {
            let q = Vec2::new((e.o.x / 0.15).round() * 0.15 + a as f32 * 0.15, (e.o.z / 0.15).round() * 0.15 + b as f32 * 0.15);
            c.ball(e, Vec3::new(q.x, w.height(q.x, q.y), q.y), 0.010, Vec3::new(0.62, 0.70, 0.85));
        }
    }
}

/// Runs a scenario: frames at the moments `times`, rows: from behind, from the side (front), three
/// quarters.
fn strip(name: &str, w: &World, start: f32, speed: f32, times: &[f32], mut drive: impl FnMut(f32, &FrameState) -> Input) {
    let mut s = Sim::new(w);
    if speed > 0.0 {
        s.teleport(w, start, speed);
    }
    let mut c = Canvas::new(times.len(), 3);
    let dt = 1.0 / 120.0;
    let mut f = s.update(w, &Input::default(), 0.0);
    let mut k = 0;
    let mut i = 0;
    while k < times.len() {
        let t = i as f32 * dt;
        f = s.update(w, &drive(t, &f), dt);
        i += 1;
        if t + 1e-4 >= times[k] {
            let v = Vec3::new(f.velocity.x, 0.0, f.velocity.z);
            let d = if v.length() > 1.0 { v.normalize() } else { Vec3::Z };
            let r = d.cross(Vec3::Y);
            let o = f.pose.pos(Bone::Board).lerp(f.pose.pos(Bone::Pelvis), 0.5) - Vec3::Y * 0.1;
            let q = (d * -0.8 + r * 0.6).normalize();
            let q = (q + Vec3::Y * 0.35).normalize();
            let qr = Vec3::Y.cross(q).normalize();
            for (row, (r, b)) in [(r, -d), (d, r), (qr, q)].into_iter().enumerate() {
                let e = Eye { o, r, u: b.cross(r), b, at: (k, row) };
                draw(&mut c, &e, w, &f.pose);
            }
            println!(
                "{name} t{t:.2} v{:.1} edge{:.0} load{:.2} air{:.2} trick{:.0}/{:.0} grab{:.2} tumble{}",
                f.contact.speed, f.contact.edge.to_degrees(), f.contact.load, s.air_time(), s.trick().0.to_degrees(), s.trick().1.to_degrees(), s.grab(), f.tumbling
            );
            k += 1;
        }
    }
    c.save(name);
}

fn main() {
    let only = std::env::args().nth(1);
    let go = |n: &str| only.as_deref().is_none_or(|o| o == n);
    let slope = common::plane(900.0, 0.25);
    let none = Input::default();
    if go("carve") {
        strip("carve", &slope, 0.1, 13.0, &[0.5, 0.75, 1.0, 1.6, 2.2, 2.45, 2.7, 3.2], |t, _| Input {
            steer: if t < 0.55 { 0.0 } else if t < 2.1 { 1.0 } else { -1.0 },
            ..none
        });
    }
    if go("soft") {
        strip("soft", &slope, 0.1, 9.0, &[0.6, 0.9, 1.2, 1.6, 2.0, 2.4, 2.8, 3.2], |t, _| Input { steer: (t * 2.0).sin() * 0.45, ..none });
    }
    if go("idle") {
        strip("idle", &slope, 0.0, 0.0, &[0.1, 2.0, 4.0, 5.2, 5.6, 6.0, 6.6, 7.5], |t, _| Input { pitch: if t > 5.0 { 1.0 } else { 0.0 }, ..none });
    }
    if go("tuck") {
        strip("tuck", &slope, 0.1, 14.0, &[0.2, 0.6, 1.2, 2.0, 2.3, 2.6, 3.2, 5.0], |t, _| Input { pitch: if t < 2.0 { 1.0 } else { -1.0 }, ..none });
    }
    let kick = common::kicker(120.0, 2.6);
    let near = |f: &FrameState| f.pose.pos(Bone::Board).z;
    let jump = |f: &FrameState| near(f) > 108.0 && near(f) < 118.6;
    if go("jump") {
        strip("jump", &kick, 0.115, 13.0, &[2.0, 2.7, 2.9, 3.05, 3.3, 3.7, 3.95, 4.1, 4.2, 4.3, 4.45, 4.8], |_, f| Input { jump: jump(f), ..none });
    }
    if go("grab") {
        strip("grab", &kick, 0.115, 13.0, &[2.0, 2.2, 2.4, 2.6, 2.8, 3.0, 3.2, 3.4], |_, f| Input { jump: jump(f), grab: true, ..none });
    }
    if go("spin") {
        strip("spin", &kick, 0.115, 13.0, &[2.4, 2.7, 2.9, 3.1, 3.3, 3.5, 3.7, 3.9, 4.1, 4.25, 4.4, 4.7], |t, f| Input {
            jump: jump(f),
            steer: if near(f) > 112.0 && t < 2.9 { 1.0 } else { 0.0 },
            ..none
        });
    }
    if go("flip") {
        strip("flip", &kick, 0.115, 13.0, &[2.7, 2.9, 3.1, 3.3, 3.5, 3.7, 3.9, 4.05, 4.2, 4.35, 4.5, 4.8], |_, f| Input {
            jump: jump(f),
            pitch: if near(f) > 112.0 && near(f) < 126.0 { -1.0 } else { 0.0 },
            ..none
        });
    }
    if go("crash") {
        let mut wood = common::plane(900.0, 0.25);
        common::tree(&mut wood, 0.0, 110.0, 0.35);
        // A hit against a tree, then a wipeout at speed after a crooked landing.
        strip("crash", &wood, 0.1, 13.0, &[1.3, 1.45, 1.6, 1.8, 2.1, 2.5, 3.0, 3.3, 3.6, 4.0, 4.4, 5.0], |_, _| none);
    }
    if go("wipeout") {
        // A clipped corner of a tree at full speed: a long tumble down the slope.
        let mut wood = common::plane(900.0, 0.30);
        common::tree(&mut wood, 0.22, 110.0, 0.30);
        strip("wipeout", &wood, 0.1, 21.0, &[0.85, 1.0, 1.1, 1.2, 1.35, 1.5, 1.7, 1.9, 2.1, 2.4, 2.7, 3.0, 3.3, 3.6], |_, _| none);
    }
    if go("finish") {
        let flat = common::world(200.0, 1.0, 0.0, |_, z| -z * 0.02);
        strip("finish", &flat, 0.8, 8.0, &[0.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0], |_, _| none);
    }
}
