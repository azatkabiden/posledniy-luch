//! Trees, props, lamps and everything you can crash into.
use crate::curve::{bell, mix, smooth};
use crate::dims::*;
use crate::layout::Layout;
use crate::relief::{vn, zones};
use core3d::atmosphere::sun_azimuth;
use core3d::grid::Grid;
use core3d::noise::{Rng, hu};
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub struct Scatter {
    pub trees: Vec<TreeInstance>,
    pub props: Vec<PropInstance>,
    pub lamps: Vec<Lamp>,
    pub garlands: Vec<Garland>,
    pub cables: Vec<Cable>,
    pub smoke: Vec<Vec3>,
    pub colliders: Vec<Collider>,
}

pub fn rotate(yaw: f32, q: Vec3) -> Vec3 {
    let (s, c) = yaw.sin_cos();
    vec3(c * q.x + s * q.z, q.y, -s * q.x + c * q.z)
}

/// Forest rules for one mountain.
pub trait Woods: Sync {
    /// Metres from the edge of the nearest clearing, below zero inside.
    fn corridor(&self, p: Vec2) -> f32;
    fn density(&self, p: Vec2, c: f32) -> f32;
    /// The height of a tree, or a refusal of the place.
    fn height(&self, near: &Grid<f32>, p: Vec2, c: f32, r: &mut Rng) -> Option<f32>;
    fn snow(&self, z: f32) -> f32;
    fn tree(&self, pos: Vec3, tall: f32, r: &mut Rng) -> TreeInstance {
        let p = vec2(pos.x, pos.z);
        let snow = self.snow(p.y) + 0.22 * (vn(p, 45.0, 241) - 0.5) + 0.16 * (r.f() - 0.5);
        let variant = ((vn(p, 21.0, 251) * 1.2 - 0.1 + 0.55 * (r.f() - 0.5)).clamp(0.0, 0.999) * TREE_VARIANTS as f32) as u8;
        TreeInstance { pos: pos - Vec3::Y * 0.02, yaw: r.f() * TAU, height: tall, variant, snow: snow.clamp(0.0, 1.0), lamp_dir: Vec3::Y, lamp: 0.0 }
    }
}

/// Windows in the forest wall along the sun's azimuth. The sun is low and shines along the course: where
/// shade falls on the trail, the gaps let bands of light onto the snow. Returns a density multiplier.
pub fn sun_lanes(p: Vec2, c: f32, corridor: impl Fn(Vec2) -> f32) -> f32 {
    if c < 46.0 {
        let az = sun_azimuth();
        let az = vec2(az.x, az.z);
        if [9.0, 18.0, 27.0, 36.0].iter().any(|d| corridor(p - az * *d) < 0.0) {
            let q = p.perp_dot(az) / 27.0 + 0.8 * vn(p, 70.0, 226);
            let lane = (q - q.floor() - 0.5).abs() * 2.0;
            return mix(0.10, 1.0, smooth(0.26, 0.40, lane));
        }
    }
    1.0
}

impl Woods for Layout {
    fn corridor(&self, p: Vec2) -> f32 {
        Layout::corridor(self, p)
    }
    /// Probability of a tree per seeding cell. `c` is metres from the edge of the nearest clearing.
    fn density(&self, p: Vec2, c: f32) -> f32 {
        let l = self;
        let z = p.y;
        let u = (p.x - l.route.x.at(z)).abs();
        let zn = zones(z);
        let grove = 0.62 * vn(p, 34.0, 221) + 0.38 * vn(p, 92.0, 222);
        // The upper boundary: loners along the crest, then groves, and a wall towards the edge of
        // the forest.
        let up = z + 70.0 * (vn(p, 120.0, 223) - 0.5);
        let t = mix(0.62, 0.38, smooth(800.0, 1060.0, up));
        let lone = 0.022 * smooth(780.0, 870.0, up) + 0.55 * smooth(t, t + 0.10, grove) * smooth(790.0, 930.0, up);
        // The wall along the clearing: dense groups and narrow gaps between them.
        let clump = 0.62 * vn(p, 17.0, 224) + 0.38 * vn(p, 44.0, 225);
        let mut wall = 0.92 * mix(0.12, 1.0, smooth(0.30, 0.40, clump));
        wall *= sun_lanes(p, c, |q| self.corridor(q));
        // Deeper forest cannot be seen from the courses: it is sparser there, while separate groves
        // remain by the banks.
        let deep = mix(0.08, 0.40, smooth(0.40, 0.54, grove)) * mix(1.0, 0.50, smooth(55.0, 130.0, c)) * mix(1.0, 0.45, smooth(230.0, 390.0, p.x.abs()));
        let forest = mix(wall, deep, smooth(15.0, 34.0, c));
        let out = smooth(140.0, 390.0, p.x.abs());
        let t = mix(0.52, mix(0.30, 0.57, out), smooth(48.0, 120.0, u));
        let village = 0.42 * smooth(t, t + 0.17, grove);
        let wood = smooth(960.0, 1130.0, up);
        mix(mix(lone, forest, wood), village, zn.village)
    }

    fn height(&self, near: &Grid<f32>, p: Vec2, c: f32, r: &mut Rng) -> Option<f32> {
        let house = self.houses.iter().map(|h| h.distance(p)).fold(f32::MAX, f32::min);
        if p.y < 60.0 || house < 3.2 || self.lift_distance(p) < 6.5 || (p - self.finish()).length() < 31.0 || near.bspline(p).1.length() > 0.95 {
            return None;
        }
        // Grown firs of 9–16 m stand by the clearing with saplings under them; deep inside and near
        // houses the forest is lower.
        let zn = zones(p.y);
        let age = 0.45 * vn(p, 26.0, 231) + 0.55 * r.f();
        let wall = (1.0 - smooth(10.0, 40.0, c)) * (1.0 - zn.village);
        let edge = smooth(0.0, 24.0, c.min(house * 1.5));
        let mut tall = mix(mix(3.6, 6.6, edge) + mix(5.0, 8.5, edge) * age * age.sqrt(), 8.6 + 8.2 * age * age.sqrt(), wall);
        if r.f() < 0.16 {
            tall *= r.range(0.22, 0.5);
        }
        // At the upper boundary the wind keeps the trees low.
        tall *= mix(0.50, 1.0, smooth(820.0, 1130.0, p.y));
        Some(tall.clamp(1.6, 15.9))
    }
    fn snow(&self, z: f32) -> f32 {
        mix(0.95, 0.62, smooth(900.0, 3000.0, z))
    }
}

pub struct Build<'a> {
    pub l: &'a Layout,
    pub near: &'a Grid<f32>,
    pub out: Scatter,
    pub r: Rng,
}

pub fn build(l: &Layout, near: &Grid<f32>) -> Scatter {
    let mut b = Build { l, near, out: Scatter::default(), r: Rng(0x5eed) };
    b.street();
    b.houses();
    b.plaza();
    b.lift();
    b.stream();
    b.signs();
    b.rocks();
    b.trees(l, near.origin);
    b.logs();
    b.out
}

impl Build<'_> {
    pub fn ground(&self, p: Vec2) -> Vec3 {
        vec3(p.x, self.near.bspline(p).0, p.y)
    }
    pub fn prop(&mut self, kind: PropKind, p: Vec2, yaw: f32, scale: f32) -> Vec3 {
        let pos = self.ground(p);
        self.out.props.push(PropInstance { kind, pos, yaw, scale, lamp_dir: Vec3::Y, lamp: 0.0 });
        pos
    }
    pub fn cylinder(&mut self, base: Vec3, radius: f32, height: f32) {
        self.out.colliders.push(Collider::Cylinder { base, radius, height });
    }
    pub fn lamp(&mut self, pos: Vec3, color: Vec3, intensity: f32) {
        // A lamp comes on when it is still about a hundred metres away: you see the light run down
        // the street.
        let s = &self.l.street;
        let t = ((pos.z - s.lamps.0) / (s.finish + 60.0 - s.lamps.0)).clamp(0.0, 1.0);
        self.out.lamps.push(Lamp { pos, color, intensity, on_at: mix(s.on_at.0, s.on_at.1, t) });
    }
    /// Whether a place is free for a small prop: not on the corduroy, not in a house, not on
    /// another prop.
    pub fn free(&self, p: Vec2, rad: f32) -> bool {
        let s = &self.l.street;
        let side = if p.y > s.yard.0 && p.y < s.yard.1 { s.side + 1.2 } else { 4.0 };
        self.l.route.project(p.x, p.y).0.abs() > side + rad
            && self.l.houses.iter().all(|h| h.distance(p) > rad + 0.2)
            && self.out.props.iter().all(|o| (vec2(o.pos.x, o.pos.z) - p).length() > rad + 0.6)
    }

    pub fn street(&mut self) {
        let l = self.l;
        let road = l.street;
        for side in [1.0f32, -1.0] {
            let mut last: Option<Vec3> = None;
            let mut z = road.lamps.0 + if side < 0.0 { road.step * 0.5 } else { 0.0 };
            while z < road.lamps.1 {
                let s = l.route.x.slope(z);
                let k = 1.0 / (1.0 + s * s).sqrt();
                // The outward normal to the axis; the post is outside, the glass hangs over the
                // edge of the corduroy.
                let n = vec2(k, -s * k) * side;
                let yaw = (-n.y).atan2(n.x);
                let pole = vec2(l.route.x.at(z), z) + n * road.side;
                let glass = pole - n * LAMP_POLE_OFFSET;
                let base = self.prop(PropKind::LampPost, glass, yaw, 1.0);
                let g = base + Vec3::Y * LAMP_GLASS_HEIGHT;
                self.lamp(g, vec3(1.0, 0.50, 0.17), 17.0);
                let foot = self.ground(pole);
                self.cylinder(foot, POST_RADIUS + 0.02, 3.2);
                let hook = g + rotate(yaw, GARLAND_ANCHOR);
                if let Some(a) = last {
                    self.out.garlands.push(Garland { a, b: hook, sag: 1.05, bulbs: (13.0 * road.step / 11.0) as u16 });
                }
                last = Some(hook);
                z += road.step * k;
            }
        }
    }

    pub fn houses(&mut self) {
        for h in self.l.houses.clone() {
            let pos = self.prop(h.kind, h.pos, h.yaw, 1.0);
            let (half, chimney) = match h.kind {
                PropKind::CabinSmall => (CABIN_SMALL, Some(CHIMNEY_SMALL)),
                PropKind::CabinLarge => (CABIN_LARGE, Some(CHIMNEY_LARGE)),
                _ => (CHAPEL, None),
            };
            let tall = if h.kind == PropKind::Chapel { 5.5 } else { half.y - 0.6 };
            self.out.colliders.push(Collider::Box { center: pos + Vec3::Y * tall * 0.5, half: vec3(half.x, tall * 0.5, half.z), yaw: h.yaw });
            // Light from the windows and the porch: one source in front of the facade, as in the
            // reference frame.
            let porch = rotate(h.yaw, vec3(0.0, 0.0, -half.z - 1.7));
            let at = self.ground(vec2(pos.x + porch.x, pos.z + porch.z));
            let power = match h.kind {
                PropKind::CabinSmall => 26.0,
                PropKind::CabinLarge => 34.0,
                _ => 22.0,
            };
            self.lamp(at + Vec3::Y * 1.95, vec3(1.0, 0.52, 0.20), power);
            if let Some(c) = chimney {
                if self.r.f() < 0.6 {
                    self.out.smoke.push(pos + rotate(h.yaw, c));
                }
            }
            if h.kind == PropKind::Chapel {
                continue;
            }
            // The yard: a woodpile by the side wall, a barrel, a bench, skis by the door, a piece
            // of fence.
            let put = |b: &mut Self, kind: PropKind, q: Vec2, turn: f32, rad: f32| {
                let p = h.world(q);
                if b.free(p, rad) {
                    let at = b.prop(kind, p, h.yaw + turn, 1.0);
                    let half = match kind {
                        PropKind::WoodPile => vec3(1.0, 0.55, 0.45),
                        PropKind::Bench => vec3(0.8, 0.40, 0.25),
                        PropKind::SkiRack => vec3(0.9, 0.60, 0.25),
                        _ => vec3(0.3, 0.45, 0.3),
                    };
                    if kind == PropKind::Barrel || kind == PropKind::Snowman {
                        b.cylinder(at, if kind == PropKind::Barrel { 0.32 } else { 0.50 }, if kind == PropKind::Barrel { 0.9 } else { 1.6 });
                    } else {
                        b.out.colliders.push(Collider::Box { center: at + Vec3::Y * half.y, half, yaw: h.yaw + turn });
                    }
                }
            };
            let wall = if self.r.f() < 0.5 { 1.0 } else { -1.0 };
            put(self, PropKind::WoodPile, vec2(wall * (h.half.x + 0.75), 0.6), PI * 0.5, 0.45);
            if self.r.f() < 0.5 {
                put(self, PropKind::Barrel, vec2(-wall * (h.half.x + 0.55), -h.half.y + 0.7), 0.0, 0.3);
            }
            if self.r.f() < 0.45 {
                put(self, PropKind::Bench, vec2(wall * 1.9, -h.half.y - 0.7), 0.0, 0.4);
            }
            if self.r.f() < 0.45 {
                put(self, PropKind::SkiRack, vec2(-wall * 2.6, -h.half.y - 1.9), 0.4 * wall, 0.7);
            }
            if self.r.f() < 0.30 {
                put(self, PropKind::Snowman, vec2(wall * (h.half.x + 2.6), -h.half.y - 2.4), 0.3, 0.6);
            }
            if self.r.f() < 0.6 {
                // An L-shaped fence around the back corner of the yard, a post every 2.2 m.
                let (cx, cz) = (-wall * (h.half.x + 3.6), h.half.y + 1.5);
                for k in 0..9 {
                    let q = if k < 5 { vec2(cx, cz - k as f32 * 2.2) } else { vec2(cx + wall * (k - 4) as f32 * 2.2, cz) };
                    let p = h.world(q);
                    if self.free(p, 0.1) && self.r.f() < 0.93 {
                        let at = self.prop(PropKind::FencePost, p, h.yaw + if k < 5 { PI * 0.5 } else { 0.0 }, 1.0);
                        self.cylinder(at, 0.07, 1.0);
                    }
                }
            }
        }
    }

    pub fn plaza(&mut self) {
        let fin = self.l.finish();
        let fire = fin + vec2(-8.0, 10.0);
        let at = self.prop(PropKind::FirePit, fire, 0.0, 1.0);
        self.cylinder(at, 0.75, 0.45);
        self.lamp(at + Vec3::Y * 0.75, vec3(1.0, 0.42, 0.12), 42.0);
        for k in 0..5 {
            let a = 0.5 + k as f32 * TAU / 5.0;
            let p = fire + vec2(a.sin(), a.cos()) * 3.4;
            if self.free(p, 0.3) {
                // Benches facing the fire: the front of the model looks towards −Z.
                let at = self.prop(PropKind::Bench, p, a, 1.0);
                self.out.colliders.push(Collider::Box { center: at + Vec3::Y * 0.4, half: vec3(0.8, 0.4, 0.25), yaw: a });
            }
        }
        for (q, yaw) in [(vec2(13.0, 13.0), 0.5), (vec2(16.0, 9.0), 0.8), (vec2(-20.0, 2.0), -0.9)] {
            if self.free(fin + q, 0.8) {
                let at = self.prop(PropKind::SkiRack, fin + q, yaw, 1.0);
                self.out.colliders.push(Collider::Box { center: at + Vec3::Y * 0.6, half: vec3(0.9, 0.6, 0.25), yaw });
            }
        }
        let at = self.prop(PropKind::Snowman, fin + vec2(9.5, 19.0), 0.35, 1.15);
        self.cylinder(at, 0.55, 1.8);
        // Lamps in a ring, the glass facing into the square, fairy lights around the circle with a
        // gap for the entrance.
        let mut last: Option<Vec3> = None;
        for k in 0..11 {
            let a = -2.55 + k as f32 * 0.51;
            let n = vec2(a.sin(), a.cos());
            let pole = fin + vec2(0.0, 6.0) + n * 22.0;
            if self.l.houses.iter().any(|h| h.distance(pole) < 1.2) {
                last = None;
                continue;
            }
            let yaw = (-n.y).atan2(n.x);
            let base = self.prop(PropKind::LampPost, pole - n * LAMP_POLE_OFFSET, yaw, 1.0);
            let g = base + Vec3::Y * LAMP_GLASS_HEIGHT;
            self.lamp(g, vec3(1.0, 0.50, 0.17), 17.0);
            let foot = self.ground(pole);
            self.cylinder(foot, POST_RADIUS + 0.02, 3.2);
            let hook = g + rotate(yaw, GARLAND_ANCHOR);
            if let Some(a) = last {
                self.out.garlands.push(Garland { a, b: hook, sag: 1.0, bulbs: 13 });
            }
            last = Some(hook);
        }
    }

    pub fn lift(&mut self) {
        let (a, b) = self.l.lift;
        let dir = (b - a).normalize();
        // Stations at the ends: the lower one faces the square, the upper one faces down the line.
        let yaw = dir.x.atan2(dir.y);
        for (p, turn) in [(a - dir * 1.0, 0.0), (b + dir * 1.0, PI)] {
            let at = self.prop(PropKind::LiftStation, p, yaw + turn, 1.0);
            self.out.colliders.push(Collider::Box { center: at + Vec3::Y * STATION.y * 0.5, half: vec3(STATION.x, STATION.y * 0.5, STATION.z), yaw: yaw + turn });
        }
        let low = self.ground(a - dir * 8.0);
        self.lamp(low + Vec3::Y * 2.6, vec3(1.0, 0.55, 0.24), 24.0);

        let len = (b - a).length();
        let spans = (len / 72.0).round() as usize;
        let side = vec2(dir.y, -dir.x);
        let mut tops: Vec<Vec3> = vec![self.ground(a) + Vec3::Y * 4.2];
        for k in 1..spans {
            let p = a + dir * len * k as f32 / spans as f32;
            let at = self.prop(PropKind::LiftPylon, p, yaw, 1.0);
            self.cylinder(at, 0.35, PYLON_TOP);
            tops.push(at + Vec3::Y * PYLON_TOP);
        }
        tops.push(self.ground(b) + Vec3::Y * 4.2);
        for s in [1.0f32, -1.0] {
            let off = vec3(side.x, 0.0, side.y) * s * PYLON_HALF_GAUGE;
            let mut along = if s > 0.0 { 6.0 } else { 17.0 };
            for w in tops.windows(2) {
                let (p, q) = (w[0] + off, w[1] + off);
                let sag = 0.9;
                self.out.cables.push(Cable { a: p, b: q, sag, radius: 0.022 });
                let span = (q - p).length();
                while along < span {
                    let u = along / span;
                    let grip = p.lerp(q, u) - Vec3::Y * 4.0 * sag * u * (1.0 - u);
                    self.out.props.push(PropInstance {
                        kind: PropKind::LiftChair,
                        pos: grip - Vec3::Y * CHAIR_HANG,
                        // The two strands move in opposite directions.
                        yaw: if s > 0.0 { yaw } else { yaw + PI },
                        scale: 1.0,
                        lamp_dir: Vec3::Y,
                        lamp: 0.0,
                    });
                    along += 23.0;
                }
                along -= span;
            }
        }
    }

    fn stream(&mut self) {
        let z = self.l.bridge_z;
        let c = vec2(self.l.stream.x.at(z), z);
        let s = self.l.stream.x.slope(z);
        let across = vec2(1.0, -s).normalize();
        let half = BRIDGE_LEN * 0.5;
        // The deck lies on the banks and leaves a passage along the gully under it.
        let (l, r) = (self.ground(c - across * half).y, self.ground(c + across * half).y);
        let yaw = (-across.y).atan2(across.x);
        let pos = vec3(c.x, l.min(r) - 0.05, c.y);
        self.out.props.push(PropInstance { kind: PropKind::Bridge, pos, yaw, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 });
        self.out.colliders.push(Collider::Box { center: pos + Vec3::Y * 0.10, half: vec3(half, 0.16, BRIDGE_HALF_WIDTH), yaw });
    }

    fn signs(&mut self) {
        let l = self.l;
        for (z, side) in [(1112.0, 1.0f32), (1172.0, -1.0), (1806.0, -1.0), (1926.0, 1.0), (2512.0, 1.0), (3536.0, -1.0)] {
            let half = if z < 2500.0 { 7.5 } else { 9.5 };
            let p = vec2(l.route.x.at(z) + side * half, z);
            let at = self.prop(PropKind::TrailSign, p, side * 0.35, 1.0);
            self.cylinder(at, 0.09, 2.0);
        }
        for (z, side) in [(1640.0, 1.0f32), (2330.0, 1.0), (2965.0, -1.0), (3240.0, 1.0)] {
            // A bench with a view: its back to the forest, facing down to the valley.
            let p = vec2(l.route.x.at(z) + side * 11.6, z);
            let at = self.prop(PropKind::Bench, p, PI - side * 0.4, 1.0);
            self.out.colliders.push(Collider::Box { center: at + Vec3::Y * 0.4, half: vec3(0.8, 0.4, 0.25), yaw: PI - side * 0.4 });
        }
    }

    pub fn rock(&mut self, p: Vec2, size: f32) {
        let which = (self.r.f() * 3.0) as usize % 3;
        let kind = [PropKind::RockA, PropKind::RockB, PropKind::RockC][which];
        let yaw = self.r.f() * TAU;
        let mut at = self.prop(kind, p, yaw, size);
        // A rock is half buried in snow, so its sphere collider sits below the surface.
        at.y -= size * 0.25;
        self.out.colliders.push(Collider::Sphere { center: at, radius: size * ROCK_RADIUS[which] * 0.85 });
    }

    fn rocks(&mut self) {
        let l = self.l;
        let mut placed: Vec<(Vec2, f32)> = vec![];
        let mut tries = 0;
        while placed.len() < 330 && tries < 14000 {
            tries += 1;
            let z = self.r.range(30.0, 2500.0);
            let u = self.r.range(-420.0, 420.0);
            let p = vec2(l.route.x.at(z) + u, z);
            let zn = zones(z);
            let g = self.near.bspline(p).1.length();
            // On the ridge rocks keep to the ribs and the cornice, in the forest they lie in rare
            // clusters.
            let rim = smooth(215.0, 290.0, u.abs()) + 0.8 * bell((u - 92.0) / 16.0) + smooth(0.6, 0.85, g);
            let w = zn.ridge * (0.05 + 0.75 * rim) + zn.forest * 0.22 * smooth(0.56, 0.75, vn(p, 60.0, 201));
            let size = 0.5 + 2.7 * self.r.f().powi(3) * (0.4 + 0.6 * zn.ridge);
            if self.r.f() > w || l.corridor(p) < size + 1.5 || l.lift_distance(p) < 5.0 {
                continue;
            }
            if placed.iter().any(|(q, s)| (*q - p).length() < (s + size) * 1.1) {
                continue;
            }
            self.rock(p, size);
            placed.push((p, size));
            // Fragments usually lie next to a big rock.
            if size > 1.3 {
                for _ in 0..2 {
                    let a = self.r.f() * TAU;
                    let q = p + vec2(a.sin(), a.cos()) * (size * 1.25 + 0.7);
                    if l.corridor(q) > 1.5 {
                        let s = size * self.r.range(0.25, 0.45);
                        self.rock(q, s);
                        placed.push((q, s));
                    }
                }
            }
        }
    }

    fn logs(&mut self) {
        let l = self.l;
        let mut n = 0;
        let mut tries = 0;
        while n < 110 && tries < 9000 {
            tries += 1;
            let z = self.r.range(1180.0, 2540.0);
            let p = vec2(l.route.x.at(z) + self.r.range(-210.0, 210.0), z);
            let c = l.corridor(p);
            let log = n % 5 < 2;
            if c < if log { 2.8 } else { 1.0 } || c > 26.0 || l.lift_distance(p) < 5.0 || !self.free(p, 2.0) {
                continue;
            }
            let near_tree = self.out.trees.iter().any(|t| (vec2(t.pos.x, t.pos.z) - p).length() < if log { 2.9 } else { 1.2 });
            if near_tree {
                continue;
            }
            if log {
                // The trunk lies across the slope along local X.
                let yaw = self.r.range(-0.6, 0.6);
                let at = self.prop(PropKind::FallenLog, p, yaw, 1.0);
                self.out.colliders.push(Collider::Box { center: at + Vec3::Y * LOG_RADIUS, half: vec3(LOG_HALF_LEN, LOG_RADIUS, LOG_RADIUS), yaw });
            } else {
                let s = self.r.range(0.8, 1.3);
                let yaw = self.r.f() * TAU;
                let at = self.prop(PropKind::Stump, p, yaw, s);
                self.cylinder(at, 0.24 * s, 0.42 * s);
            }
            n += 1;
        }
    }

    /// Seeds the forest. Cells are numbered from `base`, shared by the whole mountain, so neighbouring windows see the
    /// same trees.
    pub fn trees(&mut self, wood: &dyn Woods, base: Vec2) {
        const STEP: f32 = 4.4;
        let near = self.near;
        let (w, h) = ((near.size().x / STEP) as i32, (near.size().y / STEP) as i32);
        let first = ((near.origin - base) / STEP).round();
        let (i0, j0) = (first.x as i32, first.y as i32);
        // Choosing a place does not depend on neighbours, so it runs in parallel; crowding is checked
        // afterwards, in order.
        let seeds: Vec<(i32, i32, Vec2, f32, Rng)> = (0..w * h)
            .into_par_iter()
            .filter_map(|k| {
                let (i, j) = (k % w, k / w);
                let mut r = Rng(hu(((i + i0) as u32).wrapping_mul(0x9e37_79b1) ^ hu((j + j0) as u32 + 0x7157)));
                let p = base + (vec2((i + i0) as f32, (j + j0) as f32) + vec2(r.range(0.04, 0.96), r.range(0.04, 0.96))) * STEP;
                let pick = r.f();
                if pick > 0.93 || !near.contains(p) {
                    return None;
                }
                let c = wood.corridor(p);
                if c < 0.0 || pick > wood.density(p, c) {
                    return None;
                }
                let tall = wood.height(near, p, c, &mut r)?;
                // A large crown must not hang over the track.
                (c > 0.075 * tall - 0.3).then_some((i, j, p, tall, r))
            })
            .collect();
        let mut cells: Vec<Option<(Vec2, f32)>> = vec![None; (w * h) as usize];
        for (i, j, p, tall, mut r) in seeds {
            let rad = 0.115 * tall;
            let mut ok = true;
            for (a, b) in (-2..=0).flat_map(|b| (-2..=2).map(move |a| (a, b))) {
                let (x, y) = (i + a, j + b);
                if x < 0 || y < 0 || x >= w || (b == 0 && a >= 0) {
                    continue;
                }
                if let Some((q, s)) = cells[(y * w + x) as usize] {
                    // Crowns reach into each other, as in a living group.
                    ok &= (q - p).length() > rad + s + 0.5;
                }
            }
            if !ok || self.blocked(p, rad) {
                continue;
            }
            cells[(j * w + i) as usize] = Some((p, rad));
            let pos = self.ground(p);
            let t = wood.tree(pos, tall, &mut r);
            self.cylinder(pos, (0.021 * tall).max(0.07), tall * 0.8);
            self.out.trees.push(t);
        }
    }
    fn blocked(&self, p: Vec2, rad: f32) -> bool {
        self.out.props.iter().any(|o| {
            let d = vec2(o.pos.x, o.pos.z) - p;
            d.x.abs() < 9.0 && d.y.abs() < 9.0 && {
                let own = match o.kind {
                    PropKind::RockA | PropKind::RockB | PropKind::RockC => o.scale,
                    PropKind::LiftChair => return false,
                    PropKind::Bridge => 8.0,
                    PropKind::LampPost => 1.5,
                    _ => 0.8,
                };
                d.length() < own + rad * 0.8 + 0.3
            }
        })
    }
}
