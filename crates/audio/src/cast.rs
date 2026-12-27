//! The game thread: who is on the scene now. Reduces `Actors` and the level's props to sources and
//! events.
use crate::dsp::{Rng, step};
use crate::link::*;
use crate::tracker::ok;
use core3d::actors::Actors;
use core3d::level::{LevelData, StageProp};
use glam::Vec3;

/// The listener's head.
#[derive(Clone, Copy)]
pub struct Head {
    pub eye: Vec3,
    pub right: Vec3,
    pub ahead: Vec3,
}
impl Head {
    /// Full loudness at distance `near`, no sound beyond `far`.
    pub fn hear(&self, p: Vec3, near: f32, far: f32) -> Source {
        let rel = p - self.eye;
        let d = rel.length().max(0.01);
        let front = rel.dot(self.ahead) / d;
        Source {
            gain: ok(near / d.max(near) * (1.0 - step(far * 0.6, far, d)), 0.0, 1.0),
            pan: ok(rel.dot(self.right) / d * step(0.0, near, d).max(0.2), -1.0, 1.0),
            dist: ok(d, 0.0, 5000.0),
            rear: ok(-front, 0.0, 1.0),
        }
    }
}

/// Whether the rider is sliding along a rail. The game fills it in from the physics.
#[derive(Clone, Copy, Debug)]
pub struct Grind {
    pub kind: core3d::level::RailKind,
    /// Speed along the rail, m/s.
    pub speed: f32,
    /// Length of the rail, m, and the share of it covered, 0..1.
    pub length: f32,
    pub at: f32,
    /// 0 is the board along the rail .. 1 is sideways.
    pub side: f32,
}

/// Firework rockets follow the same schedule as in `fx` (`Events::salvo`): the bang has to match the flash. Both
/// sides compute it from the rocket's number, so there is nothing to agree on within a frame.
struct Shell {
    start: f32,
    flight: f32,
    from: Vec3,
    to: Vec3,
    kind: u32,
}
const SHOT_EVERY: f32 = 0.46;
fn salvo(i: u32) -> Shell {
    let mut r = core3d::noise::Rng(0x9e37 ^ i.wrapping_mul(0x2f0b_1a35));
    let _ = (r.f(), r.f());
    let start = i as f32 * SHOT_EVERY + r.f() * 0.3;
    let flight = r.range(0.95, 1.25);
    let kind = [0u32, 1, 3, 2, 4, 0, 5, 2][(r.next_u32() >> 9) as usize % 8];
    if kind != 2 {
        r.f(); // lifetime of the sparks: sound does not need it, but the random sequence is shared
    }
    let a = r.range(0.0, std::f32::consts::TAU);
    let from = Vec3::new(a.cos(), 0.0, a.sin()) * r.range(3.0, 13.0);
    let to = from + Vec3::new(r.range(-20.0, 20.0), r.range(30.0, 54.0), r.range(-14.0, 14.0));
    Shell { start, flight, from, to, kind }
}

const LOGS_MAX: usize = 24;

pub struct Cast {
    /// The level's parked machines: a snowcat at rest rumbles at idle.
    parked: Vec<(StageProp, Vec3)>,
    /// Which pines can be heard now.
    pines: [Option<u16>; 2],
    roaring: f32,
    /// The bear's usual speed and how long it has not snarled: a lunge is heard as going above it.
    pace: f32,
    snarled: f32,
    since_paw: [f32; 4],
    had_slide: bool,
    log_vel: [Vec3; LOGS_MAX],
    since_log: f32,
    show: f32,
    grind: bool,
    since_rail: f32,
    /// The slide the game told us about.
    pub rail: Option<Grind>,
    pub skier: bool,
    side: f32,
    since_pole: f32,
    rng: Rng,
}
fn far(c: &mut Controls, slot: usize) {
    c.src[slot].gain = 0.0;
}

impl Cast {
    pub fn new(data: Option<&LevelData>) -> Self {
        let parked = data.map_or(vec![], |d| d.stage.iter().filter(|s| matches!(s.kind, StageProp::Groomer)).map(|s| (s.kind, s.pos + Vec3::Y * 1.5)).collect());
        Self {
            parked, pines: [None; 2], roaring: 9.0, pace: 0.0, snarled: 9.0, since_paw: [9.0; 4], had_slide: false, log_vel: [Vec3::ZERO; LOGS_MAX], since_log: 9.0, show: -1.0, grind: false, since_rail: 9.0,
            rail: None, skier: false, side: 0.0, since_pole: 9.0, rng: Rng::new(77),
        }
    }

    /// `edge` is the signed edge angle. Called after the tracker has filled `ctl` for the rider.
    pub fn update(&mut self, a: &Actors, head: &Head, edge: f32, dt: f32, fresh: bool, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        self.bear(a, head, dt, c, emit);
        self.avalanche(a, head, fresh, c, emit);
        self.trees(a, head, c, emit);
        self.moving(a, head, dt, fresh, c, emit);
        self.fireworks(a, head, c, emit);
        self.ride(edge, dt, fresh, c, emit);
        if let Some(p) = a.light_picked
            && p.is_finite()
        {
            emit(Event::Cue(Cue::Light));
        }
    }

    fn bear(&mut self, a: &Actors, head: &Head, dt: f32, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        self.roaring += dt;
        self.since_paw.iter_mut().for_each(|t| *t += dt);
        let Some(b) = a.bear.as_ref().filter(|b| b.pos.is_finite() && b.vel.is_finite()) else {
            (c.bear, c.bear_threat, self.pace) = (false, 0.0, 0.0);
            return far(c, BEAR);
        };
        let at = head.hear(b.pos + Vec3::Y * 0.9, 9.0, 150.0);
        c.bear = true;
        c.bear_threat = ok(b.threat, 0.0, 1.0);
        c.bear_speed = ok(b.vel.length(), 0.0, 30.0);
        c.src[BEAR] = at;
        self.snarled += dt;
        if self.pace == 0.0 {
            self.pace = c.bear_speed;
        }
        self.pace += (c.bear_speed - self.pace) * (1.0 - (-dt / 0.9).exp());
        if c.bear_speed > self.pace + 1.6 && self.snarled > 5.0 && self.roaring > 3.0 {
            self.snarled = 0.0;
            emit(Event::Snarl { s: 0.6 + 0.4 * c.bear_threat });
        }
        for paw in 0..4u8 {
            let t = &mut self.since_paw[paw as usize];
            if b.steps >> paw & 1 == 1 && *t > 0.09 {
                *t = 0.0;
                emit(Event::Step { paw, s: 0.35 + 0.65 * step(1.0, 12.0, c.bear_speed), at });
            }
        }
        if b.roar && self.roaring > 2.8 {
            self.roaring = 0.0;
            emit(Event::Roar { s: 0.75 + 0.25 * c.bear_threat, at });
        }
    }

    fn avalanche(&mut self, a: &Actors, head: &Head, fresh: bool, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        let Some(v) = a.avalanche.as_ref().filter(|v| v.front.is_finite()) else {
            (c.slide, c.slide_threat, self.had_slide) = (0.0, 0.0, false);
            return;
        };
        // The front is wide: you hear its nearest edge, not its middle.
        let wide = ok(v.half_width, 0.0, 200.0) * 0.6;
        let across = Vec3::new(v.dir.z, 0.0, -v.dir.x).normalize_or(Vec3::X);
        let slip = (head.eye - v.front).dot(across).clamp(-wide, wide);
        let height = ok(v.height, 0.0, 60.0);
        let at = head.hear(v.front + across * slip + Vec3::Y * height * 0.3, 16.0, 420.0);
        c.src[SLIDE] = at;
        c.slide = (height / 12.0).clamp(0.02, 1.0);
        c.slide_threat = ok(v.threat, 0.0, 1.0);
        c.slide_speed = ok(v.speed, 0.0, 60.0);
        // The release is heard as a crack. After a return to a checkpoint the avalanche is already moving, and the
        // slope does not crack a second time.
        if !self.had_slide && !fresh && height < 5.0 {
            emit(Event::Slab { at });
        }
        self.had_slide = true;
    }

    fn trees(&mut self, a: &Actors, head: &Head, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        c.tip = [0.0; 2];
        for t in a.trees.iter() {
            let (base, up) = (t.transform.w_axis.truncate(), t.transform.y_axis.truncate());
            if !(base.is_finite() && up.is_finite()) {
                continue;
            }
            if t.crack {
                emit(Event::Crack { at: head.hear(base + up * 0.1, 26.0, 420.0) });
            }
            let force = ok(t.impact, 0.0, 40.0);
            if force > 0.5 && t.at.is_finite() {
                emit(Event::Timber { s: (force / 14.0).clamp(0.2, 1.0).powf(0.7), at: head.hear(t.at, 26.0, 480.0) });
            }
            let height = ok(up.length(), 0.0, 60.0);
            let tip = ok(t.spin.abs(), 0.0, 8.0) * height;
            let slot = self.pines.iter().position(|p| *p == Some(t.index));
            if tip < 0.02 {
                if let Some(k) = slot {
                    self.pines[k] = None;
                }
                continue;
            }
            // No more than two are heard at once: a third waits for a slot.
            if let Some(k) = slot.or_else(|| self.pines.iter().position(|p| p.is_none())) {
                self.pines[k] = Some(t.index);
                c.src[PINE_A + k] = head.hear(base + up * 0.55, 18.0, 300.0);
                c.tip[k] = tip;
                c.lean_over[k] = ok(1.0 - up.y / height.max(0.1), 0.0, 1.0);
            }
        }
    }

    fn moving(&mut self, a: &Actors, head: &Head, dt: f32, fresh: bool, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        self.since_log += dt;
        let mut best = [f32::MAX; 3];
        let (mut n, mut speed) = (0usize, 0.0f32);
        let mut seen = 0;
        (c.groomer_speed, c.sleigh_speed) = (0.0, 0.0);
        for (kind, p) in self.parked.iter().copied() {
            let d = p.distance(head.eye);
            if kind == StageProp::Groomer && d < best[0] {
                best[0] = d;
                c.src[GROOMER] = head.hear(p, 9.0, 170.0);
            }
        }
        for m in a.moving.iter() {
            let p = m.transform.w_axis.truncate();
            if !(p.is_finite() && m.vel.is_finite()) {
                continue;
            }
            let (d, v) = (p.distance(head.eye), ok(m.vel.length(), 0.0, 40.0));
            match m.prop {
                StageProp::Groomer if d < best[0] => {
                    (best[0], c.groomer_speed) = (d, v);
                    c.src[GROOMER] = head.hear(p + Vec3::Y * 1.5, 9.0, 170.0);
                }
                StageProp::Sleigh if d < best[1] => {
                    (best[1], c.sleigh_speed) = (d, v);
                    c.src[SLEIGH] = head.hear(p + Vec3::Y, 8.0, 160.0);
                }
                StageProp::RollingLog => {
                    if seen < LOGS_MAX {
                        // A log hit something: its speed broke within one frame.
                        let jolt = (m.vel - self.log_vel[seen]).length();
                        self.log_vel[seen] = m.vel;
                        if !fresh && jolt > 1.1 && jolt < 25.0 && self.since_log > 0.07 {
                            self.since_log = 0.0;
                            emit(Event::Log { s: (jolt / 6.0).clamp(0.25, 1.0), at: head.hear(p, 10.0, 220.0) });
                        }
                        seen += 1;
                    }
                    if v > 0.4 {
                        n += 1;
                        speed += v;
                    }
                    if d < best[2] {
                        best[2] = d;
                        c.src[LOGS] = head.hear(p, 12.0, 220.0);
                    }
                }
                _ => {}
            }
        }
        self.log_vel[seen..].fill(Vec3::ZERO);
        c.logs = n as f32;
        c.log_speed = if n > 0 { speed / n as f32 } else { 0.0 };
        for (b, slot) in best.into_iter().zip([GROOMER, SLEIGH, LOGS]) {
            if b == f32::MAX {
                far(c, slot);
            }
        }
    }

    fn fireworks(&mut self, a: &Actors, head: &Head, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        let Some((at, t)) = a.fireworks.filter(|(p, t)| p.is_finite() && t.is_finite()) else {
            (c.show, self.show) = (false, -1.0);
            return;
        };
        c.show = true;
        // Counting from the start or after a jump in time: missed salvos do not catch up in a
        // crowd.
        let was = if self.show < 0.0 || t < self.show || t - self.show > 0.5 { t - 1e-3 } else { self.show };
        self.show = t;
        let last = (t.clamp(0.0, 600.0) / SHOT_EVERY) as u32;
        for n in last.saturating_sub(4)..=last {
            let s = salvo(n);
            let hit = |x: f32| was < x && x <= t;
            // A big burst every third rocket: even firing quickly turns into knocking.
            let kind = if s.kind == 2 { 1 } else if n % 3 == 0 { 2 } else { 0 };
            if hit(s.start) {
                emit(Event::Shell { up: true, kind, at: head.hear(at + s.from, 34.0, 900.0) });
            }
            if hit(s.start + s.flight) {
                emit(Event::Shell { up: false, kind, at: head.hear(at + s.to, 60.0, 2500.0) });
            }
        }
    }

    /// Rails and poles.
    fn ride(&mut self, edge: f32, dt: f32, fresh: bool, c: &mut Controls, emit: &mut impl FnMut(Event)) {
        self.since_rail += dt;
        let on = self.rail.is_some();
        if let Some(g) = self.rail {
            c.rail = g.kind as u8;
            c.rail_speed = ok(g.speed.abs(), 0.0, 40.0);
            c.rail_len = ok(g.length, 1.0, 200.0).max(1.0);
            c.rail_at = ok(g.at, 0.0, 1.0);
            c.rail_side = ok(g.side.abs(), 0.0, 1.0);
            // There is metal under the board rather than snow, and this is not a flight.
            (c.ground, c.height, c.flight) = (0.0, 0.0, 0.0);
        }
        c.grind = on;
        if on != self.grind {
            // Contact chatter: touching again right after leaving is heard, but no more than eight times a
            // second.
            if !fresh && self.since_rail > 0.12 {
                self.since_rail = 0.0;
                emit(Event::Rail { on, kind: c.rail, s: (c.rail_speed / 12.0).clamp(0.3, 1.0) });
            }
            self.grind = on;
        }
        c.ski = self.skier;
        self.since_pole += dt;
        if !self.skier || !edge.is_finite() {
            return;
        }
        // A pole is planted at the edge change, on the side of the new turn.
        let side = if edge > 0.10 { 1.0 } else if edge < -0.10 { -1.0 } else { self.side };
        if side != self.side {
            self.side = side;
            if !fresh && c.ground > 0.5 && c.tumble < 0.5 && c.speed > 3.0 && self.since_pole > 0.38 {
                self.since_pole = 0.0;
                emit(Event::Pole { s: self.rng.range(0.65, 1.0) * (1.0 - 0.4 * step(18.0, 30.0, c.speed)), pan: 0.55 * if c.lean.abs() > 0.05 { c.lean.signum() } else { side } });
            }
        }
    }
}
