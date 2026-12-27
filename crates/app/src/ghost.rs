//! The ghost: this rider's best run of this level goes alongside.
//!
//! Eight times a second the pose goes into the recording: the place of the board and the rotations of the
//! main bones at their joints, about a hundred bytes. The skeleton restores the rest, and between recordings
//! the pose moves smoothly. A minute of riding takes about fifty kilobytes.
//!
//! The ghost runs on the same clock records are set by (`Quest::time`). Rewinding does not turn it back, but
//! the clock stands still meanwhile. So the ghost goes nowhere, and at the finish it is ahead by exactly as
//! much as its time is better.
use core3d::{
    atmosphere::smooth,
    frame::FrameState,
    glam::{Mat4, Quat, Vec3, Vec4},
    level::{Character, LevelId},
    mesh::DYES,
    outfits::{Look, OUTFITS, Outfit, dyes},
    rig::{BIND, BONES, Bone, PARENT, RiderPose, SKIS},
    scene::World,
};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, TryRecvError, channel},
};

const EVERY: f32 = 0.125;
/// Twenty minutes of a run. Anyone who takes longer leaves no ghost.
const MOST: usize = 9600;
/// A move: the ghost is hidden for this many seconds before and after it.
const JUMP: f32 = 0.3;

const MAGIC: &[u8; 8] = b"LUCHGHST";
const VERSION: u8 = 1;

/// The bones whose rotations are recorded. The rest hold on to their parent as in the bind pose: on a glow
/// this cannot be seen.
const TURNS: [Bone; 22] = [
    Bone::Pelvis, Bone::Spine, Bone::Chest, Bone::Neck, Bone::Head, Bone::ThighF, Bone::ShinF, Bone::ThighB, Bone::ShinB, Bone::ShoulderF, Bone::UpperArmF, Bone::ForeArmF, Bone::HandF, Bone::ShoulderB, Bone::UpperArmB, Bone::ForeArmB,
    Bone::HandB, Bone::Scarf0, Bone::Scarf3, Bone::Scarf6, Bone::ScarfB0, Bone::ScarfB2,
];
const SKI_TURNS: [Bone; 4] = [Bone::SkiL, Bone::SkiR, Bone::PoleL, Bone::PoleR];
fn turns(who: Character) -> impl Iterator<Item = Bone> {
    TURNS.into_iter().chain(SKI_TURNS.into_iter().filter(move |_| who == Character::Skier))
}
/// Bytes in one recording: time, flags, place and rotation of the board, pelvis, rotations; for a skier also
/// the places of the skis.
fn stride(who: Character) -> usize {
    2 + 12 + 3 + 6 + turns(who).count() * 3 + if who == Character::Skier { 12 } else { 0 }
}

/// A rotation in three bytes: the largest component is dropped, the rest take seven bits each. The error is
/// about a degree.
const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
fn pack(q: Quat) -> [u8; 3] {
    let v = q.normalize().to_array();
    let top = (0..4).max_by(|a, b| v[*a].abs().total_cmp(&v[*b].abs())).unwrap_or(3);
    let sign = if v[top] < 0.0 { -1.0 } else { 1.0 };
    let mut bits = top as u32;
    for (_, x) in v.iter().enumerate().filter(|(i, _)| *i != top) {
        bits = bits << 7 | (x * sign / HALF * 63.0 + 63.0).round().clamp(0.0, 126.0) as u32;
    }
    [bits as u8, (bits >> 8) as u8, (bits >> 16) as u8]
}
fn unpack(b: [u8; 3]) -> Quat {
    let bits = b[0] as u32 | (b[1] as u32) << 8 | (b[2] as u32) << 16;
    let top = (bits >> 21 & 3) as usize;
    let mut v = [0.0f32; 4];
    let mut at = 14;
    for (_, x) in v.iter_mut().enumerate().filter(|(i, _)| *i != top) {
        *x = ((bits >> at & 127) as f32 - 63.0) / 63.0 * HALF;
        at -= 7;
    }
    v[top] = (1.0 - v.iter().map(|x| x * x).sum::<f32>()).max(0.0).sqrt();
    Quat::from_array(v).normalize()
}

/// A pose as it is recorded: places of the free bones and rotations at the joints.
#[derive(Clone, Copy)]
struct Key {
    board: Vec3,
    /// Relative to the board, in its axes: pelvis and skis.
    loose: [Vec3; 3],
    turn: [Quat; BONES],
}
impl Key {
    fn of(pose: &RiderPose) -> Self {
        let rot = |b: Bone| Quat::from_mat4(&pose.bones[b as usize]);
        let (board, back) = (pose.pos(Bone::Board), rot(Bone::Board).inverse());
        let mut turn = [Quat::IDENTITY; BONES];
        turn[Bone::Board as usize] = rot(Bone::Board);
        for b in TURNS.into_iter().chain(SKI_TURNS) {
            turn[b as usize] = rot(up(b)).inverse() * rot(b);
        }
        Self { board, loose: [Bone::Pelvis, Bone::SkiL, Bone::SkiR].map(|b| back * (pose.pos(b) - board)), turn }
    }
    fn mix(&self, o: &Self, t: f32) -> Self {
        let near = |a: Quat, b: Quat| a.lerp(b, t);
        Self { board: self.board.lerp(o.board, t), loose: std::array::from_fn(|i| self.loose[i].lerp(o.loose[i], t)), turn: std::array::from_fn(|i| near(self.turn[i], o.turn[i])) }
    }
    fn pose(&self, who: Character) -> RiderPose {
        let (mut p, mut q) = (BIND, [Quat::IDENTITY; BONES]);
        for (i, &b) in Bone::ALL.iter().enumerate() {
            let u = up(b) as usize;
            if b == Bone::Board {
                (p[i], q[i]) = (self.board, self.turn[i]);
                continue;
            }
            q[i] = q[u] * self.turn[i];
            p[i] = match b {
                Bone::Pelvis => self.board + q[u] * self.loose[0],
                Bone::SkiL => self.board + q[u] * self.loose[1],
                Bone::SkiR => self.board + q[u] * self.loose[2],
                _ => p[u] + q[u] * (BIND[i] - BIND[u]),
            };
        }
        if who == Character::Skier {
            // The boots stand on their own skis, not on the board between them.
            for (foot, (ski, ..)) in [Bone::FootF, Bone::FootB].into_iter().zip(SKIS) {
                let s = ski as usize;
                (p[foot as usize], q[foot as usize]) = (p[s] + q[s] * (BIND[foot as usize] - BIND[s]), q[s]);
            }
        }
        RiderPose { bones: std::array::from_fn(|i| Mat4::from_rotation_translation(q[i], p[i])) }
    }
}
/// What a rotation is recorded relative to. The pelvis holds on to nothing, so it is counted from the board.
fn up(b: Bone) -> Bone {
    if b == Bone::Pelvis { Bone::Board } else { PARENT[b as usize] }
}

fn write_near(out: &mut Vec<u8>, v: Vec3) {
    v.to_array().iter().for_each(|x| out.extend_from_slice(&((x * 1000.0).round().clamp(-32767.0, 32767.0) as i16).to_le_bytes()));
}
struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_first_chunk::<N>()?;
        self.0 = b;
        Some(*a)
    }
    fn near(&mut self) -> Option<Vec3> {
        let mut v = [0.0; 3];
        for x in &mut v {
            *x = i16::from_le_bytes(self.take()?) as f32 * 0.001;
        }
        Some(Vec3::from(v))
    }
    fn word(&mut self) -> Option<&'a str> {
        let n = self.take::<1>()?[0] as usize;
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        std::str::from_utf8(a).ok()
    }
}
fn sum(b: &[u8]) -> u32 {
    b.iter().fold(0x811c_9dc5, |h, x| (h ^ *x as u32).wrapping_mul(0x0100_0193))
}
/// The features of the mountain: on a rebuilt level an old ghost would ride through the snow.
pub fn place(w: &World) -> u32 {
    let step = (w.near.data.len() / 997).max(1);
    let rough = |x: f32| ((x * 4.0).round() as i32).to_le_bytes();
    let ends = w.spawn.to_array().into_iter().chain(w.finish.to_array());
    ends.chain(w.near.data.iter().step_by(step).copied()).flat_map(rough).fold(0x811c_9dc5, |h, x| (h ^ x as u32).wrapping_mul(0x0100_0193))
}

/// One recorded run.
#[derive(Clone, PartialEq, Debug)]
struct Run {
    level: LevelId,
    who: Character,
    place: u32,
    outfit: usize,
    time: f32,
    data: Vec<u8>,
    /// When each recording was made, ms.
    at: Vec<u32>,
}
impl Run {
    fn new(level: LevelId, who: Character, place: u32) -> Self {
        Self { level, who, place, outfit: 0, time: 0.0, data: Vec::new(), at: Vec::new() }
    }
    fn push(&mut self, pose: &RiderPose, ms: u32, cut: bool) {
        let k = Key::of(pose);
        // The clock never idles for more than a quarter of a second: then it stands still by itself.
        let step = (ms - self.at.last().copied().unwrap_or(0)).min(255);
        self.at.push(self.at.last().copied().unwrap_or(0) + step);
        self.data.extend_from_slice(&[step as u8, cut as u8]);
        k.board.to_array().iter().for_each(|x| self.data.extend_from_slice(&x.to_le_bytes()));
        self.data.extend_from_slice(&pack(k.turn[Bone::Board as usize]));
        write_near(&mut self.data, k.loose[0]);
        turns(self.who).for_each(|b| self.data.extend_from_slice(&pack(k.turn[b as usize])));
        if self.who == Character::Skier {
            write_near(&mut self.data, k.loose[1]);
            write_near(&mut self.data, k.loose[2]);
        }
    }
    fn key(&self, i: usize) -> Option<Key> {
        let n = stride(self.who);
        let mut b = Bytes(self.data.get(i * n + 2..(i + 1) * n)?);
        let mut k = Key { board: Vec3::ZERO, loose: [Vec3::ZERO; 3], turn: [Quat::IDENTITY; BONES] };
        for x in 0..3 {
            k.board[x] = f32::from_le_bytes(b.take()?);
        }
        k.turn[Bone::Board as usize] = unpack(b.take()?);
        k.loose[0] = b.near()?;
        for t in turns(self.who) {
            k.turn[t as usize] = unpack(b.take()?);
        }
        if self.who == Character::Skier {
            (k.loose[1], k.loose[2]) = (b.near()?, b.near()?);
        }
        Some(k)
    }
    fn cut(&self, i: usize) -> bool {
        self.data.get(i * stride(self.who) + 1).is_some_and(|f| f & 1 == 1)
    }
    /// The pose at the second `t` and how visible it is: at moves and at the end the ghost fades.
    fn show(&self, t: f32) -> Option<(RiderPose, f32)> {
        let ms = (t.max(0.0) * 1000.0).min(1e9);
        let i = self.at.partition_point(|a| *a as f32 <= ms).checked_sub(1)?;
        let last = self.at.len() - 1;
        if i >= last {
            return None;
        }
        let when = |i: usize| self.at[i] as f32 * 0.001;
        let k = ((ms * 0.001 - when(i)) / (when(i + 1) - when(i)).max(1e-3)).clamp(0.0, 1.0);
        let (a, b) = (self.key(i)?, self.key(i + 1)?);
        // Neighbours across a move are not neighbours.
        let k = if self.cut(i + 1) { 0.0 } else { k };
        let mut m = a.mix(&b, k);
        // The path goes as an arc through four recordings: by straight segments it would break at every turn.
        let before = if i > 0 && !self.cut(i) { self.key(i - 1)?.board } else { a.board * 2.0 - b.board };
        let after = if i + 2 <= last && !self.cut(i + 2) { self.key(i + 2)?.board } else { b.board * 2.0 - a.board };
        if k > 0.0 {
            let (p, q) = ((b.board - before) * 0.5, (after - a.board) * 0.5);
            let (k2, k3) = (k * k, k * k * k);
            m.board = a.board * (2.0 * k3 - 3.0 * k2 + 1.0) + p * (k3 - 2.0 * k2 + k) + b.board * (3.0 * k2 - 2.0 * k3) + q * (k3 - k2);
        }
        let mut seen = smooth((when(last) - t) / 0.8);
        for j in i.saturating_sub(4)..=(i + 4).min(last) {
            if self.cut(j) {
                seen *= smooth((t - when(j)).abs() / JUMP);
            }
        }
        Some((m.pose(self.who), seen))
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.data.len() + 96);
        out.extend_from_slice(MAGIC);
        out.push(VERSION);
        for w in [self.level.info().key, self.who.key(), OUTFITS[self.outfit].key] {
            out.push(w.len() as u8);
            out.extend_from_slice(w.as_bytes());
        }
        out.extend_from_slice(&self.place.to_le_bytes());
        out.extend_from_slice(&self.time.to_le_bytes());
        out.extend_from_slice(&self.data);
        out.extend_from_slice(&sum(&out).to_le_bytes());
        out
    }
    /// Foreign, old and damaged: `None`, there is simply no ghost.
    fn parse(all: &[u8]) -> Option<Self> {
        let (body, tail) = all.split_last_chunk::<4>()?;
        if sum(body) != u32::from_le_bytes(*tail) {
            return None;
        }
        let mut b = Bytes(body);
        if b.take::<8>()? != *MAGIC || b.take::<1>()?[0] != VERSION {
            return None;
        }
        let (level, who) = (LevelId::from_key(b.word()?)?, Character::from_key(b.word()?)?);
        // An outfit from a newer version: the run itself is none the worse for it.
        let outfit = Outfit::find(b.word()?).unwrap_or(0);
        let mut out = Self { outfit, ..Self::new(level, who, u32::from_le_bytes(b.take()?)) };
        out.time = f32::from_le_bytes(b.take()?);
        let n = stride(who);
        if !(out.time.is_finite() && out.time > 0.0) || b.0.len() % n != 0 || !(2..=MOST).contains(&(b.0.len() / n)) {
            return None;
        }
        out.data = b.0.to_vec();
        let mut ms = 0;
        for r in b.0.chunks_exact(n) {
            ms += r[0] as u32;
            out.at.push(ms);
        }
        let near = |k: Key| k.board.is_finite() && k.board.abs().max_element() < 1e5;
        (0..out.at.len()).all(|i| out.key(i).is_some_and(near)).then_some(out)
    }
    fn read(path: &Path) -> Option<Self> {
        // A real file is never larger than a megabyte: a huge foreign one is not read.
        std::fs::metadata(path).ok().filter(|m| m.len() < 4 << 20)?;
        Self::parse(&std::fs::read(path).ok()?)
    }
    fn is_for(&self, o: &Self) -> bool {
        (self.level, self.who, self.place) == (o.level, o.who, o.place)
    }
    fn write(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, self.bytes())?;
        std::fs::rename(&tmp, path)
    }
}
fn file(home: &Path, r: &Run) -> PathBuf {
    home.join(format!("ghost-{}-{}.bin", r.level.info().key, r.who.key()))
}

/// What to draw in this frame.
pub struct Shade {
    pub pose: RiderPose,
    pub who: Character,
    pub dyes: [Vec4; DYES],
    /// How visible it is, 0..1.
    pub seen: f32,
}

pub struct Ghost {
    /// The player asked for the ghost.
    pub on: bool,
    /// Where to write. Empty in measurements and shots: they do not touch anyone's folder.
    pub home: Option<PathBuf>,
    /// How many seconds the ghost is ahead of its own time: only for checking.
    pub lead: f32,
    /// The run being recorded now and the clock of its last recording.
    own: Run,
    writing: bool,
    since: f32,
    jumped: bool,
    best: Option<Run>,
    dyes: [Vec4; DYES],
    /// The best one is still being read or has just been written by another thread.
    coming: Option<Receiver<Option<Run>>>,
    /// What we hold is not what lies on disk.
    stale: bool,
    now: f32,
    seen: f32,
}
impl Ghost {
    pub fn new(level: LevelId, who: Character) -> Self {
        Self { on: false, home: None, lead: 0.0, own: Run::new(level, who, 0), writing: false, since: 0.0, jumped: false, best: None, dyes: [Vec4::ONE; DYES], coming: None, stale: false, now: 0.0, seen: 0.0 }
    }
    /// A run from the beginning. `counts`: it has a time and records.
    pub fn start(&mut self, place: u32, level: LevelId, who: Character, counts: bool) {
        // An answer about another level or rider is no longer needed: the thread will finish writing to disk
        // without us.
        if (level, who, place) != (self.own.level, self.own.who, self.own.place) {
            self.coming = None;
        }
        self.own = Run { data: std::mem::take(&mut self.own.data), at: std::mem::take(&mut self.own.at), ..Run::new(level, who, place) };
        (self.own.data.clear(), self.own.at.clear());
        // Room for the longest run at once: on the way the recording asks for no memory.
        self.own.data.reserve(MOST * stride(Character::Skier));
        self.own.at.reserve(MOST);
        (self.writing, self.since, self.jumped, self.now, self.seen) = (counts, EVERY, false, 0.0, 0.0);
        let own = |r: &Run| r.is_for(&self.own);
        if self.stale || !self.best.as_ref().is_some_and(own) {
            self.best = None;
        }
        if !self.on || !counts {
            return;
        }
        if self.best.is_none() && self.coming.is_none()
            && let Some(home) = &self.home
        {
            let (path, (tx, rx)) = (file(home, &self.own), channel());
            job(move || _ = tx.send(Run::read(&path)));
            self.coming = Some(rx);
        }
        self.stale = false;
    }
    /// A rewind or a return: this recording is not a neighbour of the previous one.
    pub fn jump(&mut self) {
        self.jumped = true;
    }
    /// A frame of the ride. `time` is the ride time.
    pub fn step(&mut self, s: &FrameState, time: f32, over: bool, dt: f32) {
        if self.writing && !over {
            self.since += dt;
            self.jumped |= s.camera.cut;
            // Until the time starts running, one recording is enough.
            if self.jumped || self.since >= EVERY - 1e-3 && (time > 0.0 || self.own.at.is_empty()) {
                if self.own.at.len() < MOST {
                    self.own.push(&s.pose, ((time * 1000.0) as u32).max(self.own.at.last().copied().unwrap_or(0)), std::mem::take(&mut self.jumped) && !self.own.at.is_empty());
                    self.since = 0.0;
                } else {
                    self.writing = false;
                }
            }
        }
        // The ride clock goes in physics steps, while the ghost has to move evenly.
        self.now = if time > 0.0 { self.now + dt } else { 0.0 };
        self.now += (time - self.now) * if (time - self.now).abs() > 0.05 { 1.0 } else { 0.08 };
        if self.best.is_none() && let Some(rx) = &self.coming {
            match rx.try_recv() {
                Ok(r) => {
                    self.adopt(r);
                    self.coming = None;
                }
                Err(TryRecvError::Disconnected) => self.coming = None,
                Err(TryRecvError::Empty) => {}
            }
        }
    }
    fn adopt(&mut self, r: Option<Run>) {
        self.best = r.filter(|r| r.is_for(&self.own));
        if let Some(r) = &self.best {
            self.dyes = dyes(r.who, Look { outfit: r.outfit as u8, shut: false });
        }
    }
    /// Finished. The better of this run and the file stays on disk; a separate thread writes it.
    pub fn finish(&mut self, time: f32, outfit: usize) {
        if !std::mem::take(&mut self.writing) || self.own.at.len() < 2 || !(time.is_finite() && time > 0.0) {
            return;
        }
        (self.own.time, self.own.outfit) = (time, outfit.min(OUTFITS.len() - 1));
        let Some(home) = &self.home else { return };
        let (path, own, (tx, rx)) = (file(home, &self.own), self.own.clone(), channel());
        job(move || {
            let old = Run::read(&path).filter(|r| r.is_for(&own) && r.time <= own.time);
            let best = old.unwrap_or_else(|| {
                if let Err(e) = own.write(&path) {
                    core3d::both!(eprintln!, "призрак не сохранился: {e}", "the ghost was not saved: {e}");
                }
                own
            });
            let _ = tx.send(Some(best));
        });
        (self.coming, self.stale) = (Some(rx), true);
    }
    /// Ride alongside the run just recorded, bypassing the disk: for checking. It is shifted sideways, or it
    /// would go in the very same track.
    pub fn echo(&mut self) {
        self.own.time = self.now.max(0.1);
        let mut run = self.own.clone();
        for r in run.data.chunks_exact_mut(stride(run.who)) {
            let x = f32::from_le_bytes([r[2], r[3], r[4], r[5]]) + 2.4;
            r[2..6].copy_from_slice(&x.to_le_bytes());
        }
        self.adopt(Some(run));
    }
    /// The ghost of this frame. `hero` and `eye`: near them it fades and does not cover the way. `back`: a
    /// rewind is in progress.
    pub fn shade(&mut self, hero: Vec3, eye: Vec3, back: bool, dt: f32) -> Option<Shade> {
        let r = self.best.as_ref().filter(|_| self.on && !self.stale)?;
        let (pose, seen) = r.show(self.now + self.lead)?;
        let p = pose.pos(Bone::Pelvis);
        // The distance to the segment from the camera to the rider: anything standing on it would cover the
        // rider.
        let (a, d) = (eye, hero - eye);
        let off = p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0));
        let want = if back { 0.0 } else { smooth((off - 0.9) / 1.1) };
        self.seen += (want - self.seen) * (1.0 - (-dt.max(0.0) / 0.25).exp());
        let seen = seen * self.seen.min(smooth((off - 0.6) / 1.0)) * smooth((p.distance(eye) - 2.0) / 2.5);
        (seen > 0.004).then_some(Shade { pose, who: r.who, dyes: self.dyes, seen })
    }
}
fn job(f: impl FnOnce() + Send + 'static) {
    // The thread could not be started: there will be no ghost, and the game goes on.
    let _ = std::thread::Builder::new().name("ghost".into()).spawn(f);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::Paths;
    use core3d::{level::Level, ride::Ride};
    use quest::{Order, Quest, RideFacts};
    use sim::{Autopilot, Input, Sim};

    const DT: f32 = 1.0 / 60.0;
    fn drive(id: LevelId, who: Character, secs: f32, mut see: impl FnMut(&Level, &FrameState, f32, bool)) {
        let level = world::load_level(&Paths::find().cache(), id);
        let mut sim = Sim::with(&level.world, who);
        sim.set_level(&level.data);
        let (mut auto, mut quest) = (Autopilot::new(&level.world), Quest::with(&level, &Ride::new(id, who)));
        let mut s = sim.update(&level.world, &Input::default(), DT);
        for _ in 0..(secs / DT) as usize {
            auto.watch(&level.world, quest.actors());
            sim.set_actors(quest.actors());
            s = sim.update(&level.world, &auto.input(&level.world, &s), DT);
            quest.update(&level, &s, &RideFacts { progress: sim.progress(&level.world), down: sim.down(), ..Default::default() }, DT);
            see(&level, &s, quest.time(), quest.finished());
            while let Some(o) = quest.take_order() {
                if let Order::ReturnTo(c, _) = o {
                    sim.teleport(&level.world, c.progress, 5.0);
                }
            }
        }
    }

    #[test]
    fn turns_fit_three_bytes() {
        let mut r = core3d::noise::Rng(7);
        for _ in 0..2000 {
            let q = Quat::from_xyzw(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)).normalize();
            assert!(q.angle_between(unpack(pack(q))) < 0.04, "{q}");
        }
        assert!(Quat::IDENTITY.angle_between(unpack(pack(Quat::IDENTITY))) < 1e-3);
    }

    /// A recorded run is like the real one: the rider is on the course, the pose matches, and the file is
    /// small.
    #[test]
    #[ignore = "half a minute of riding in a ready world: ./x test --release -- --include-ignored"]
    fn replay_follows_the_run() {
        for who in Character::ALL {
            let mut g = Ghost::new(LevelId::Summit, who);
            let mut seen: Vec<(f32, RiderPose)> = vec![];
            let mut hold = None;
            drive(LevelId::Summit, who, 40.0, |l, s, t, over| {
                if hold.is_none() {
                    g.start(place(&l.world), l.data.id, who, true);
                    hold = Some(g.own.data.capacity());
                }
                g.step(s, t, over, DT);
                seen.push((t, s.pose));
            });
            assert_eq!(hold, Some(g.own.data.capacity()), "no memory is allocated on the way");
            let mut run = g.own.clone();
            run.time = 40.0;
            assert_eq!(run.bytes().len(), 8 + 1 + 3 + "summit".len() + who.key().len() + "sunset".len() + 8 + 4 + run.data.len());
            assert!(run.bytes().len() < 45_000, "{} bytes for 40 s", run.bytes().len());
            let back = Run::parse(&run.bytes()).expect("our own file can be read");
            assert_eq!(back, run);
            let (mut n, mut path, mut joint) = (0, 0.0f32, vec![]);
            for (t, pose) in seen.iter().filter(|s| s.0 > 0.5) {
                let Some((p, k)) = back.show(*t) else { continue };
                if k < 0.99 {
                    continue;
                }
                n += 1;
                path = path.max(p.pos(Bone::Board).distance(pose.pos(Bone::Board)));
                for b in [Bone::Head, Bone::HandF, Bone::HandB, Bone::FootF, Bone::FootB, Bone::Pelvis] {
                    joint.push(p.pos(b).distance(pose.pos(b)));
                }
            }
            joint.sort_by(f32::total_cmp);
            let at = |q: f32| joint[(joint.len() as f32 * q) as usize];
            println!("{who:?}: {} bytes, board {path:.3} m, joints {:.3} / {:.3} m", run.bytes().len(), at(0.5), at(0.99));
            assert!(n > 1500 && path < 0.25 && at(0.5) < 0.04 && at(0.99) < 0.3);
        }
    }

    fn pose(x: f32) -> RiderPose {
        RiderPose::bind(Mat4::from_translation(Vec3::new(x, 1.0, 2.0)))
    }
    fn state(x: f32) -> FrameState {
        let camera = core3d::frame::Camera { eye: Vec3::ZERO, dir: Vec3::Z, up: Vec3::Y, fov_y: 1.0, cut: false };
        FrameState { time: 0.0, dt: DT, tod: 0.0, camera, pose: pose(x), velocity: Vec3::ZERO, contact: Default::default(), tumbling: false, wind: Vec3::ZERO, storm: 0.0 }
    }
    fn short(who: Character, time: f32) -> Run {
        let mut r = Run { time, outfit: 2, ..Run::new(LevelId::Village, who, 77) };
        (0..40).for_each(|i| r.push(&pose(i as f32), i * 125, i == 20));
        r
    }

    #[test]
    fn broken_and_foreign_files_are_not_shown() {
        for who in Character::ALL {
            let r = short(who, 5.0);
            let good = r.bytes();
            assert_eq!(Run::parse(&good), Some(r.clone()));
            (0..good.len()).for_each(|n| assert_eq!(Run::parse(&good[..n]), None, "cut off at {n}"));
            for i in 0..good.len() {
                let mut bad = good.clone();
                bad[i] ^= 0x41;
                assert_eq!(Run::parse(&bad), None, "byte {i}");
            }
            // A correct checksum over bad contents: another version, an unknown level, a NaN for a place.
            let sealed = |f: &dyn Fn(&mut Vec<u8>)| {
                let mut b = good[..good.len() - 4].to_vec();
                f(&mut b);
                b.extend_from_slice(&sum(&b).to_le_bytes());
                Run::parse(&b)
            };
            assert!(sealed(&|_| ()).is_some());
            assert_eq!(sealed(&|b| b[8] = VERSION + 1), None);
            assert_eq!(sealed(&|b| b[10] = b'x'), None);
            assert_eq!(sealed(&|b| b.truncate(b.len() - 1)), None);
            let first = good.len() - 4 - r.data.len();
            assert_eq!(sealed(&|b| b[first + 2..first + 6].copy_from_slice(&f32::NAN.to_le_bytes())), None);
        }
        assert_eq!(Run::parse(b"luch-progress 2\n"), None);
    }

    #[test]
    fn jumps_are_hidden_and_the_way_is_smooth() {
        let r = short(Character::Snowboarder, 5.0);
        let at = |t: f32| r.show(t).unwrap();
        assert!((at(1.0625).0.pos(Bone::Board).x - 8.5).abs() < 1e-3 && at(1.0625).1 == 1.0);
        assert!(at(2.49).1 < 0.01 && at(2.51).1 < 0.01, "a move");
        assert!(r.show(4.875).is_none() && at(4.8).1 < 0.1, "finished and faded");
        assert!(r.show(1e9).is_none() && r.show(f32::NAN).is_none_or(|p| p.0.pos(Bone::Board).is_finite()));
    }

    /// The file keeps the best run, a slow one does not erase it, and another mountain or an empty folder
    /// gives no ghost.
    #[test]
    fn best_run_stays_on_disk() {
        let home = std::env::temp_dir().join(format!("luch-ghost-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let who = Character::Skier;
        let mut g = Ghost { on: true, home: Some(home.clone()), ..Ghost::new(LevelId::Village, who) };
        let wait = |g: &mut Ghost, at: u32| {
            g.start(at, LevelId::Village, who, true);
            for _ in 0..400 {
                if g.coming.is_none() {
                    break;
                }
                g.step(&state(0.0), 0.0, false, 0.0);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            g.best.as_ref().map(|r| r.time)
        };
        assert_eq!(wait(&mut g, 7), None);
        for (time, best) in [(50.0, 50.0), (60.0, 50.0), (40.0, 40.0)] {
            g.start(7, LevelId::Village, who, true);
            (1..200).for_each(|i| g.step(&state(i as f32 * 0.1), i as f32 * DT, false, DT));
            g.finish(time, 3);
            assert!(g.shade(Vec3::ZERO, Vec3::ONE, false, 1.0).is_none(), "after the finish the old one is gone");
            assert_eq!(wait(&mut g, 7), Some(best));
        }
        // A new launch reads the same thing, outfit included.
        let mut n = Ghost { on: true, home: Some(home.clone()), ..Ghost::new(LevelId::Village, who) };
        assert_eq!((wait(&mut n, 7), n.best.as_ref().unwrap().outfit), (Some(40.0), 3));
        assert!(std::fs::read_dir(&home).unwrap().flatten().all(|f| f.file_name() == "ghost-village-skier.bin"));
        // From the finish straight to another rider: the answer about the previous run does not take the
        // place of the new one.
        n.start(7, LevelId::Village, Character::Snowboarder, true);
        (1..200).for_each(|i| n.step(&state(i as f32 * 0.1), i as f32 * DT, false, DT));
        n.finish(9.0, 0);
        assert_eq!(wait(&mut n, 7), Some(40.0));
        assert_eq!(wait(&mut n, 8), None, "the mountain was rebuilt");
        // In zen there is neither a recording nor a ghost.
        g.start(7, LevelId::Village, who, false);
        g.best = None;
        (1..200).for_each(|i| g.step(&state(i as f32), i as f32 * DT, false, DT));
        assert!(g.own.at.is_empty() && g.coming.is_none());
        std::fs::write(file(&home, &g.own), b"oops").unwrap();
        g.stale = true;
        assert_eq!(wait(&mut g, 7), None);
        std::fs::remove_dir_all(&home).unwrap();
    }

    /// During a rewind the clock stands still and the ghost goes nowhere; near the rider and in front of the
    /// camera it cannot be seen.
    #[test]
    fn waits_and_steps_aside() {
        let mut g = Ghost { on: true, ..Ghost::new(LevelId::Village, Character::Snowboarder) };
        g.best = Some(short(Character::Snowboarder, 5.0));
        g.step(&state(0.0), 1.0, true, DT);
        let far = Vec3::new(8.0, 1.0, 30.0);
        let at = |g: &mut Ghost, hero, eye, back| g.shade(hero, eye, back, 10.0).map(|s| (s.seen, s.pose.pos(Bone::Board).x));
        let (seen, x) = at(&mut g, far, far + Vec3::Z * 5.0, false).unwrap();
        assert!(seen > 0.99 && (x - 8.0).abs() < 0.05);
        let aside = Vec3::new(5.6, 1.0, 2.0);
        assert!(at(&mut g, aside, aside - Vec3::Z * 6.0, false).unwrap().0 > 0.95, "2.4 m to the side it is fully visible");
        assert!(at(&mut g, far, far + Vec3::Z * 5.0, true).is_none(), "faded during a rewind");
        assert_eq!(g.now, 1.0, "and did not move");
        assert!(at(&mut g, Vec3::new(8.0, 1.5, 2.3), far, false).is_none(), "next to the rider");
        assert!(at(&mut g, Vec3::new(8.0, 1.8, -5.0), Vec3::new(8.0, 1.8, 9.0), false).is_none(), "between the camera and the rider");
        g.on = false;
        assert!(at(&mut g, far, far, false).is_none());
    }
}
