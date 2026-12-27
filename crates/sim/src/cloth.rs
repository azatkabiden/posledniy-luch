//! Secondary motion: scarf, pompom, lantern, backpack with its lid and webbing, the skirts of the
//! jacket, the flex of the board.
use crate::math::*;
use crate::poles::{Aim, Poles};
use crate::ride::G;
use crate::shapes::{Near, Room, Shapes, Sides};
use crate::skel::Skel;
use core3d::glam::{Quat, Vec3};
use core3d::rig::{BIND, Bone, SKIS};
use core3d::scene::World;

/// A weight on a spring that lags behind the accelerations of its anchor.
#[derive(Clone, Copy, Default)]
struct Lag {
    at: Vec3,
    v: Vec3,
    off: S3,
}
impl Lag {
    fn new(at: Vec3) -> Self {
        Self { at, v: Vec3::ZERO, off: S3::default() }
    }
    fn accel(&mut self, at: Vec3, dt: f32) -> Vec3 {
        let v = (at - self.at) / dt;
        let a = (v - self.v) / dt;
        self.at = at;
        self.v = v;
        a.clamp_length_max(120.0)
    }
    fn step(&mut self, at: Vec3, omega: f32, zeta: f32, dt: f32) -> Vec3 {
        let a = self.accel(at, dt);
        self.off.v -= a * dt;
        self.off.step(Vec3::ZERO, omega, zeta, dt)
    }
}

/// A pendant: a weight at the end of a thread.
#[derive(Clone, Copy)]
struct Swing {
    lag: Lag,
    dir: Vec3,
    v: Vec3,
}
impl Swing {
    fn new(at: Vec3) -> Self {
        Self { lag: Lag::new(at), dir: -Vec3::Y, v: Vec3::ZERO }
    }
    /// `len` is the length of the pendulum, `damp` the damping, `air` the acceleration from the flow;
    /// `keep` holds the weight out of its neighbours.
    fn step(&mut self, at: Vec3, len: f32, damp: f32, air: Vec3, dt: f32, keep: impl Fn(Vec3) -> Vec3) -> Vec3 {
        let a = self.lag.accel(at, dt);
        self.v += ((air - Vec3::Y * G - a) / len - self.v * damp) * dt;
        self.v = self.v.clamp_length_max(14.0);
        let was = self.dir;
        let free = (self.dir + self.v * dt).normalize();
        self.dir = norm_or(keep(free), free);
        if self.dir != free {
            self.v = (self.dir - was) / dt * 0.9;
        }
        self.v -= self.dir * self.v.dot(self.dir);
        self.dir
    }
}

/// The ribbon of the scarf: two edges made of points with cloth between them. Width and thickness
/// are real, so the ribbon lies flat, twists and does not cut into what it touches with a corner.
#[derive(Clone)]
struct Ribbon<const N: usize> {
    first: usize,
    /// The width axis in the bind pose, the half-width at the knot and at the end.
    wide: Vec3,
    half: (f32, f32),
    p: [[Vec3; 2]; N],
    v: [[Vec3; 2]; N],
    rot: [Quat; N],
    phase: f32,
    sides: [Sides; N],
}
impl<const N: usize> Ribbon<N> {
    fn new(s: &Skel, first: Bone, wide: Vec3, half: (f32, f32)) -> Self {
        let mut o = Self { first: first as usize, wide, half, p: [[Vec3::ZERO; 2]; N], v: [[Vec3::ZERO; 2]; N], rot: [s.q(Bone::Neck); N], phase: 0.0, sides: [Sides::default(); N] };
        for i in 0..N {
            o.p[i] = o.rest(s, i);
        }
        o
    }
    fn link(&self) -> Vec3 {
        BIND[self.first + 1] - BIND[self.first]
    }
    fn half(&self, i: usize) -> f32 {
        lerp(self.half.0, self.half.1, smooth(i as f32 / (N - 1) as f32 / 0.7))
    }
    /// Row `i` where it is in the bind pose relative to the neck.
    fn rest(&self, s: &Skel, i: usize) -> [Vec3; 2] {
        let c = BIND[self.first] + self.link() * i as f32;
        [-1.0, 1.0].map(|k| s.point(Bone::Neck, c + self.wide * (k * self.half(i))))
    }
    fn mid(&self, i: usize) -> Vec3 {
        (self.p[i][0] + self.p[i][1]) * 0.5
    }

    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, world: &World, s: &Skel, body: &Shapes, carry: Vec3, vel: Vec3, wind: Vec3, gust: Vec3, dt: f32) {
        let old = self.p;
        let len = self.link().length();
        let speed = (wind - vel).length();
        self.phase += dt * (3.5 + 0.85 * speed.min(24.0));
        // --- forces ---
        for i in 1..N {
            // Near the body the air is carried along by the rider: the nearer links feel the flow
            // less.
            let k = i as f32 / (N - 1) as f32;
            let open = lerp(0.45, 0.95, k);
            let flow = vel * (1.0 - open) + (wind + gust * (0.35 + 0.07 * speed)) * open;
            let along = norm_or(self.mid(i) - self.mid(i - 1), Vec3::Y);
            let face = ortho(self.p[i][1] - self.p[i][0], along).cross(along);
            // A wave runs from the knot to the end across the ribbon, the edges slightly out of step, so the
            // cloth also twists.
            let ph = self.phase - i as f32 * 0.95;
            let swell = (0.05 + 0.42 * k) * speed;
            for (e, j) in [(0, -1.0f32), (1, 1.0)] {
                let wave = face * (swell * (ph.sin() + 0.45 * (ph * 1.71 + 0.7 * j).sin()));
                let rel = flow + wave - self.v[i][e];
                // In a light wind the scarf hangs, on the move it stretches out: the drag grows with
                // speed.
                self.v[i][e] += (rel * (1.4 + 0.5 * rel.length()).min(8.0) - Vec3::Y * G) * dt;
                // The cloth does not move faster than 9 m/s relative to the body, so in one step it cannot slip through
                // an arm or a strap.
                let own = (self.v[i][e] * dt - carry).clamp_length_max(9.0 * dt);
                self.p[i][e] += carry + own;
            }
        }
        // The knot holds the start of the ribbon, and the nearest link itself is drawn to where it
        // is tied.
        self.p[0] = self.rest(s, 0);
        let lead = self.rest(s, 1);
        for e in 0..2 {
            self.p[1][e] = self.p[1][e].lerp(lead[e], ease(9.0, dt));
        }

        // --- constraints and contacts ---
        let near: [Near; N] = std::array::from_fn(|i| {
            let mid = self.mid(i);
            let mut near = body.near(mid, 0.12, false);
            body.side(&mut near, mid, &mut self.sides[i]);
            near
        });
        // Rows flying free skip the contact check: in one step the cloth moves less than 4 cm.
        let mut gap = [0.0f32; N];
        for i in 0..N {
            gap[i] = body.touch(&near[i], self.mid(i)).d - self.half(i);
        }
        let loose: [bool; N] = std::array::from_fn(|i| gap[i] > 0.05 && gap[i.max(1) - 1] > 0.035);
        let thick = |i: usize| 0.0105 + 0.0035 * i as f32 / (N - 1) as f32;
        let mut hit = [[None; 2]; N];
        let mut last = f32::MAX;
        for pass in 0..14 {
            let mut deep = 0.0f32;
            for i in 0..N - 1 {
                let give = if i == 0 { 0.0 } else { 0.5 };
                for e in 0..2 {
                    let mut pull = |a: (usize, usize), b: (usize, usize), rest: f32, k: f32| {
                        let d = self.p[b.0][b.1] - self.p[a.0][a.1];
                        let l = d.length().max(1e-5);
                        let c = d * ((l - rest) / l * k);
                        self.p[a.0][a.1] += c * give;
                        self.p[b.0][b.1] -= c * (1.0 - give);
                    };
                    pull((i, e), (i + 1, e), len, 1.0);
                }
                let (a, b) = (self.half(i), self.half(i + 1));
                let cross = (len * len + (a + b) * (a + b)).sqrt();
                for e in 0..2 {
                    let d = self.p[i + 1][1 - e] - self.p[i][e];
                    let l = d.length().max(1e-5);
                    let c = d * ((l - cross) / l * 0.6);
                    self.p[i][e] += c * give;
                    self.p[i + 1][1 - e] -= c * (1.0 - give);
                }
                let d = self.p[i + 1][1] - self.p[i + 1][0];
                let l = d.length().max(1e-5);
                let c = d * ((l - 2.0 * b) / l * 0.5);
                self.p[i + 1][0] += c;
                self.p[i + 1][1] -= c;
                // The cloth does not fold at a sharp angle.
                if i + 2 < N {
                    let d = self.mid(i + 2) - self.mid(i);
                    let l = d.length().max(1e-5);
                    let min = len * 1.55;
                    if l < min {
                        let c = d * ((min - l) / l * 0.5);
                        self.p[i + 2].iter_mut().for_each(|p| *p += c);
                    }
                }
            }
            // First the ribbon straightens out, the last passes settle the contacts.
            if pass < 2 {
                continue;
            }
            // Not only the corners are checked: the middles of rows and links too, otherwise an elbow
            // would poke through the ribbon.
            for i in (1..N).filter(|&i| !loose[i]) {
                let r = thick(i);
                for e in 0..2 {
                    let t = body.touch(&near[i], self.p[i][e]);
                    deep = deep.max(r - t.d);
                    if t.d < r {
                        self.p[i][e] += t.n * ((r - t.d) * t.gain);
                        hit[i][e] = Some((t.n, t.shift, r - t.d));
                    }
                }
                // Corners matter more: checking the middles every other pass is enough.
                if pass == 2 {
                    continue;
                }
                for (back, w) in [(0.0f32, 0.0f32), (0.5, 0.0), (0.5, -1.0), (0.5, 1.0)] {
                    if i == 1 && back > 0.0 {
                        continue;
                    }
                    let (a, b) = (self.p[i], self.p[i - 1]);
                    let k = [(1.0 - w) * 0.5, (1.0 + w) * 0.5];
                    let q = (a[0] * k[0] + a[1] * k[1]) * (1.0 - back) + (b[0] * k[0] + b[1] * k[1]) * back;
                    let t = body.touch(&near[i], q);
                    if t.d < r {
                        // The shift is shared among the points by their contribution, so that the checked point
                        // itself comes out onto the surface.
                        let sum = (k[0] * k[0] + k[1] * k[1]) * ((1.0 - back) * (1.0 - back) + if i > 1 { back * back } else { 0.0 });
                        let c = t.n * ((r - t.d) * t.gain / sum);
                        for e in 0..2 {
                            self.p[i][e] += c * (k[e] * (1.0 - back));
                            if back > 0.0 {
                                self.p[i - 1][e] += c * (k[e] * back);
                            }
                            if pass > 2 && k[e] > 0.0 && hit[i][e].is_none() {
                                hit[i][e] = Some((t.n, t.shift, r - t.d));
                            }
                        }
                    }
                }
            }
            // Five passes are usually enough; a ribbon caught between arm and side needs more, as long as it
            // helps.
            if pass >= 4 && (deep < 0.008 || pass > 6 && deep > last * 0.97) {
                break;
            }
            last = deep;
        }
        // A pole may press the ribbon against the backpack: the body has the last word, not the
        // pole.
        for i in (1..N).filter(|&i| !loose[i]) {
            let Some(firm) = body.firm(&near[i]) else { continue };
            for e in 0..2 {
                let t = body.touch(&firm, self.p[i][e]);
                if t.d < thick(i) {
                    self.p[i][e] += t.n * ((thick(i) - t.d) * t.gain);
                }
            }
        }
        // A caught ribbon is squeezed out over several steps, not in one jerk.
        for i in 1..N {
            for e in 0..2 {
                self.p[i][e] = old[i][e] + carry + (self.p[i][e] - old[i][e] - carry).clamp_length_max(20.0 * dt);
                let p = &mut self.p[i][e];
                p.y = p.y.max(world.height(p.x, p.z) + 0.015);
            }
            // However it is caught, the cloth hardly stretches.
            let d = self.mid(i) - self.mid(i - 1);
            let back = d - d.clamp_length_max(len * 1.3);
            self.p[i].iter_mut().for_each(|p| *p -= back);
        }
        // --- velocities: friction against the jacket ---
        for i in 1..N {
            for e in 0..2 {
                let mut v = (self.p[i][e] - old[i][e]) / dt;
                if let Some((n, shift, depth)) = hit[i][e] {
                    let base = shift / dt;
                    let rel = v - base;
                    let up = rel.dot(n);
                    let slide = rel - n * up;
                    let grip = (0.5 * depth / dt / slide.length().max(1e-3) + 5.0 * dt).min(1.0);
                    // Contact does not throw the cloth off, it stays lying there.
                    v = base + slide * (1.0 - grip) + n * up.min(0.15);
                }
                self.v[i][e] = v.clamp_length_max(60.0);
            }
        }
    }

    /// The bones of the ribbon: origin in the middle of a row, axis along the link, width by the
    /// edges.
    fn pose(&mut self, s: &mut Skel, dt: f32) {
        let bind = basis(self.link().normalize(), self.wide).transpose();
        let mut dir = norm_or(self.mid(1) - self.mid(0), Vec3::Y);
        for i in 0..N - 1 {
            dir = norm_or(self.mid(i + 1) - self.mid(i), dir);
            let wide = self.p[i][1] - self.p[i][0] + self.p[i + 1][1] - self.p[i + 1][0];
            s.pos[self.first + i] = self.mid(i);
            // The cloth cannot twist faster than 80 rad/s: in a caught ribbon the rows flip over in a
            // jerk.
            let now = Quat::from_mat3(&(basis(dir, wide) * bind)).normalize();
            let q = self.rot[i];
            let turn = shortest(now * q.inverse()).to_scaled_axis().clamp_length_max(80.0 * dt);
            self.rot[i] = (Quat::from_scaled_axis(turn) * q).normalize();
            s.rot[self.first + i] = self.rot[i];
        }
    }
}

#[derive(Clone)]
pub struct Cloth {
    time: f32,
    room: Room,
    body: Shapes,
    /// The skier's poles.
    poles: Option<Poles>,
    /// The long tail over the back shoulder and the short one on the chest.
    long: Ribbon<10>,
    short: Ribbon<6>,
    chest: Vec3,
    pom: Lag,
    pack: Lag,
    hood: Lag,
    lid: Lag,
    lamp: Swing,
    strops: [Swing; 2],
    hem: S1,
    hem_side: S1,
    lap: [S1; 2],
    hip: Lag,
}

impl Cloth {
    pub fn new(s: &Skel, ski: bool) -> Self {
        Self {
            time: 0.0,
            room: Room::new(ski),
            body: Shapes::new(s, ski),
            poles: ski.then(|| Poles::new(s)),
            long: Ribbon::new(s, Bone::Scarf0, Vec3::X, (0.042, 0.064)),
            short: Ribbon::new(s, Bone::ScarfB0, Vec3::Z, (0.036, 0.054)),
            chest: s.p(Bone::Chest),
            pom: Lag::new(s.p(Bone::Pom)),
            pack: Lag::new(s.p(Bone::Pack)),
            hood: Lag::new(s.p(Bone::HoodTip)),
            lid: Lag::new(s.p(Bone::PackLid)),
            lamp: Swing::new(s.p(Bone::Lantern)),
            strops: [Bone::StropF, Bone::StropB].map(|b| Swing::new(s.p(b))),
            hem: S1::default(),
            hem_side: S1::default(),
            lap: [S1::default(); 2],
            hip: Lag::new(s.p(Bone::Pelvis)),
        }
    }

    /// A tumble has begun: it took over the pose together with the detour around the backpack and the turn of the
    /// hands, so do not add them a second time.
    pub fn fall(&mut self) {
        if let Some(p) = &mut self.poles {
            p.fall();
            self.room = Room::new(true);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, world: &World, s: &mut Skel, bend: f32, hold: f32, aims: &[Aim; 2], vel: Vec3, wind: Vec3, dt: f32) {
        self.time += dt;
        let t = self.time;
        let air = wind - vel;
        let blow = smooth(air.length() / 18.0);

        self.room.step(world, s, hold, dt);
        // The detour around the backpack has moved the hands: the grips follow them.
        for (hand, pole) in [(Bone::HandF, Bone::PoleL), (Bone::HandB, Bone::PoleR)] {
            s.place(pole);
            s.rot[pole as usize] = s.q(hand);
        }
        if let Some(poles) = &mut self.poles {
            poles.step(world, s, aims, dt);
            // The ends of the skis.
            for (ski, tip, tail) in SKIS {
                let q = s.q(ski);
                s.rot[tip as usize] = q * Quat::from_rotation_z(-bend);
                s.rot[tail as usize] = q * Quat::from_rotation_z(bend);
            }
        }
        // The ends of the board.
        let qb = s.q(Bone::Board);
        s.rot[Bone::BoardNose as usize] = qb * Quat::from_rotation_x(-bend);
        s.rot[Bone::BoardTail as usize] = qb * Quat::from_rotation_x(bend);

        // The backpack lags slightly behind the chest, the lid flaps after it, the pompom dangles, the hood
        // sways.
        let qc = s.q(Bone::Chest);
        let off = qc.inverse() * self.pack.step(s.p(Bone::Pack), 19.0, 0.35, dt);
        let qk = qc * Quat::from_rotation_z(tilt(-off.y * 1.6, 0.055)) * Quat::from_rotation_y(tilt(off.z * 1.6, 0.045)) * Quat::from_rotation_x(tilt(-off.z * 1.2, 0.04));
        s.rot[Bone::Pack as usize] = qk;
        s.place(Bone::Lantern);
        s.place(Bone::PackLid);
        let off = qk.inverse() * self.lid.step(s.p(Bone::PackLid), 31.0, 0.22, dt);
        s.rot[Bone::PackLid as usize] = qk * Quat::from_rotation_z((tilt(-off.y * 9.0, 0.16) + 0.012 * blow * wobble(t * 23.0, 5.0)).max(-0.03));
        let qh = s.q(Bone::Head);
        let off = qh.inverse() * self.pom.step(s.p(Bone::Pom), 24.0, 0.16, dt);
        s.rot[Bone::Pom as usize] = qh * Quat::from_rotation_z(tilt(-off.x * 9.0, 0.5)) * Quat::from_rotation_x(tilt(off.z * 9.0, 0.5));
        let off = qc.inverse() * self.hood.step(s.p(Bone::HoodTip), 20.0, 0.3, dt);
        s.rot[Bone::HoodTip as usize] = qc * Quat::from_rotation_z(tilt(-off.y * 2.0, 0.07) + 0.02 * blow * wobble(t * 17.0, 3.0));

        // The oncoming air blows the skirts of the jacket back, and the hips swing them sideways in
        // turns.
        let qp = s.q(Bone::Pelvis);
        let local = qp.inverse() * air;
        let off = qp.inverse() * self.hip.step(s.p(Bone::Pelvis), 15.0, 0.25, dt);
        let flap = 0.09 * blow * wobble(t * 21.0, 7.0);
        let out = self.hem.step(local.x.clamp(-10.0, 20.0) * 0.016 + 0.06 + flap - off.y * 1.5, 16.0, 0.4, dt).clamp(0.0, 0.5);
        let side = self.hem_side.step(tilt(-local.z * 0.006 - off.z * 2.0, 0.10) + 0.03 * blow * wobble(t * 13.0, 2.0), 13.0, 0.35, dt).clamp(-0.12, 0.12);
        s.rot[Bone::BackHem as usize] = qp * Quat::from_rotation_z(out) * Quat::from_rotation_x(side);

        // The front halves of the hem hang from the waist and lie on the thighs in a crouch.
        for (i, b) in [Bone::HemF, Bone::HemB].into_iter().enumerate() {
            let (thigh, lift) = over_legs(s, b);
            // Wind and jolts: the edge is now pressed down, now lifted.
            let puff = 0.05 * blow * (1.0 + wobble(t * 19.0, 3.0 + i as f32)) + tilt(-off.y * 1.5, 0.12).max(0.0);
            let r = self.lap[i].step(lift, 45.0, 1.0, dt);
            s.rot[b as usize] = (qp * Quat::from_rotation_z(-puff) * Quat::from_scaled_axis(thigh * r)).normalize();
        }

        // The free ends of the webbing hang on the chest and flutter.
        for (w, (b, side)) in self.strops.iter_mut().zip([(Bone::StropF, 1.0f32), (Bone::StropB, -1.0)]) {
            let face = qc * Vec3::new(-0.72, 0.0, 0.69 * side);
            let hang = qc * -Vec3::Y;
            let flick = face.cross(Vec3::Y) * (wobble(t * 31.0, side) * 0.5 * air.length());
            let d = w.step(s.p(b), 0.06, 3.5, air * 0.9 + flick, dt, |free| {
                let d = free;
                // The chest under the strap: it lies on it and does not go through.
                let k = d.dot(face);
                let d = if k < 0.04 { d + face * (0.04 - k) } else { d };
                // And it does not ride up to the collarbone: short webbing is stiff.
                let k = d.dot(hang);
                let d = if k < 0.1 { d + hang * (0.1 - k) } else { d };
                // It settles in two or three steps: the strap is soft and does not snap.
                norm_or(free.lerp(d, 0.5), free)
            });
            s.rot[b as usize] = (Quat::from_rotation_arc(qc * -Vec3::Y, d) * qc).normalize();
        }

        self.body.step(s);
        // The lantern: a pendulum under the backpack that bumps into it, the jacket and the thighs.
        let at = s.p(Bone::Lantern);
        let near = self.body.near(at - Vec3::Y * 0.1, 0.25, true);
        let body = &self.body;
        let d = self.lamp.step(at, 0.12, 1.7, air * 0.25, dt, |mut d| {
            for _ in 0..3 {
                for (far, r) in [(0.075, 0.046), (0.165, 0.050)] {
                    let q = body.touch(&near, at + d * far);
                    if q.d < r {
                        d = norm_or(d + q.n * ((r - q.d) / far), d);
                    }
                }
            }
            d
        });
        s.rot[Bone::Lantern as usize] = (Quat::from_rotation_arc(qk * -Vec3::Y, d) * qk).normalize();

        let gust = Vec3::new(wobble(t * 9.0, 1.0), wobble(t * 11.0, 2.0), wobble(t * 7.0, 3.0));
        let chest = s.p(Bone::Chest);
        let carry = chest - self.chest;
        self.chest = chest;
        // In a grab the knee comes up under the armpit: the flow from below the body carries the tail behind
        // the back, otherwise the arm would pin it.
        let lift = qc * Vec3::new(0.7, 0.7, 0.0) * (22.0 * hold * blow);
        self.long.step(world, s, &self.body, carry, vel, wind + lift, gust, dt);
        self.short.step(world, s, &self.body, carry, vel, wind, gust, dt);
        self.long.pose(s, dt);
        self.short.pose(s, dt);
    }
}

/// The skirt turns with the thigh around the waist just enough for its edge to lie over both legs.
/// Returns the rotation of the thigh relative to the pelvis and the share of it needed.
fn over_legs(s: &Skel, hem: Bone) -> (Vec3, f32) {
    let front = hem == Bone::HemF;
    let (at, inv) = (s.p(hem), s.q(Bone::Pelvis).inverse());
    let legs = [(Bone::ThighF, Bone::ShinF), (Bone::ThighB, Bone::ShinB)].map(|(a, b)| (inv * (s.p(a) - at), inv * (s.p(b) - at)));
    let own = legs[!front as usize];
    let bind = if front { BIND[Bone::ShinF as usize] - BIND[Bone::ThighF as usize] } else { BIND[Bone::ShinB as usize] - BIND[Bone::ThighB as usize] };
    let swing = Quat::from_rotation_arc(bind.normalize(), norm_or(own.1 - own.0, -Vec3::Y)).to_scaled_axis();
    let side = if front { 1.0 } else { -1.0 };
    let deep = |f: f32| {
        let q = Quat::from_scaled_axis(swing * f);
        let mut deep = f32::MIN;
        for (x, y, z) in [(-0.118, 0.875, 0.02), (-0.112, 0.800, 0.0), (-0.112, 0.800, 0.05), (-0.105, 0.790, 0.10), (-0.075, 0.785, 0.15), (-0.108, 0.860, 0.12), (-0.060, 0.830, 0.18)] {
            let p = q * (Vec3::new(x, y, z * side) - BIND[hem as usize]);
            for (a, b) in legs {
                let u = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                deep = deep.max(lerp(HEM_LEG.0, HEM_LEG.1, u) - p.distance(a.lerp(b, u)));
            }
        }
        deep
    };
    let (mut a, mut b) = (0.0, 1.0 + 0.6 / swing.length().max(0.5));
    if deep(a) <= 0.0 {
        return (swing, 0.0);
    }
    for _ in 0..6 {
        let m = (a + b) * 0.5;
        if deep(m) > 0.0 { a = m } else { b = m }
    }
    (swing, b)
}
/// The thickness of a trouser leg at the pelvis and at the knee, with a margin for the lining.
const HEM_LEG: (f32, f32) = (0.138, 0.122);
/// A soft limit of an angle.
fn tilt(x: f32, max: f32) -> f32 {
    max * (x / max).tanh()
}
