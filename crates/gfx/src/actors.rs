//! Everything alive and moving: the bear, falling pines, moving props, lights, the avalanche. `Actors`
//! arrives from `quest` every frame and is turned here into instances, lamps and shader parameters.
use crate::{
    assets::MeshRef,
    crew::{self, Crew},
    cull::Frustum,
    level::{Kit, LevelScene, mesh_center, upright},
    scatter::GpuPoint,
    uniforms::Scene,
};
use bytemuck::{Pod, Zeroable};
use core3d::{
    actors::*,
    crew::MAX_MATES,
    level::StageProp,
    scene::Lamp,
};
use glam::{Mat4, Vec3, Vec4, vec3};
use gpu::{Frame, GpuLamp, NEAR_LAMPS};

/// Layout = `struct ActorInst` in mesh.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ActorInst {
    pub cur: Mat4,
    pub prev: Mat4,
    /// x is the snow load of a tree or a tag from `scatter`, y angular velocity, z model height in metres, w
    /// glow.
    pub p: Vec4,
}

pub struct Draw {
    pub mesh: MeshRef,
    pub shadow: MeshRef,
    pub c: Vec3,
    pub r: f32,
    pub seen: bool,
}

/// The bear's matrices: this frame and the previous one.
pub type BearSkin = [[Mat4; BEAR_BONES]; 2];

pub const MAX_LIGHTS: usize = 64;
pub const MAX_INST: usize = MAX_FALLING + MAX_MOVING + MAX_LIGHTS + MAX_MATES;
/// How many moving lights can shine on the snow at once.
const LIT: usize = 3;
/// And how many on the torchlight run, where there is almost no other light.
const TORCHES: usize = 8;
/// A light is not visible beyond this.
const LIGHT_RANGE: f32 = 260.0;
/// Light power of one torch.
const TORCH_POWER: f32 = 9.0;
const LIGHT_COLOR: Vec3 = vec3(1.0, 0.52, 0.16);
/// A collected light flies into the lantern on the backpack: how many seconds, how high the arc, how many
/// sparks trail behind.
const FLIGHT: f32 = 0.35;
const ARC: f32 = 0.45;
const TAIL: usize = 3;
/// The share collected at which the lantern shines as in Free Ride, where there is nothing to collect.
const LIT_SHARE: f32 = 0.5;
/// Lights, their tails (with the last pickup two or three fly at once) and the lantern's halo.
pub const MAX_ORBS: usize = MAX_LIGHTS + 4 * TAIL + 1 + MAX_MATES;

pub struct Cast {
    pub now: Box<Actors>,
    pub inst: Vec<ActorInst>,
    pub draws: Vec<Draw>,
    pub orbs: Vec<GpuPoint>,
    pub bear: Option<BearSkin>,
    /// How intense the chase is, smoothed: motion blur depends on it.
    pub threat: f32,
    /// The cached shadows are out of date: something moved or stopped.
    pub stirred: bool,
    trees: [Option<Mat4>; MAX_FALLING],
    moving: [Option<(StageProp, Mat4)>; MAX_MOVING],
    prev_bear: Option<[Mat4; BEAR_BONES]>,
    /// A light: 1 burns in place, 0 is already in the lantern, in between it is flying.
    glow: [f32; MAX_LIGHTS],
    /// The lantern warms up with every light and settles down; its steady glow grows with the share
    /// collected.
    warm: f32,
    share: f32,
    /// "Reduce motion": lights do not fly but fade out in place.
    pub still: bool,
    slide: Option<Avalanche>,
    slide_k: f32,
    busy: bool,
}
impl Cast {
    pub fn new() -> Self {
        Self {
            now: Default::default(),
            inst: Vec::with_capacity(MAX_INST),
            draws: Vec::with_capacity(MAX_INST),
            orbs: Vec::with_capacity(MAX_ORBS),
            bear: None,
            threat: 0.0,
            stirred: false,
            trees: [None; MAX_FALLING],
            moving: [None; MAX_MOVING],
            prev_bear: None,
            glow: [1.0; MAX_LIGHTS],
            warm: 0.0,
            share: LIT_SHARE,
            still: false,
            slide: None,
            slide_k: 0.0,
            busy: false,
        }
    }

    /// Sort `Actors` into lists. A tree that still stands stays in the forest.
    #[allow(clippy::too_many_arguments)]
    pub fn gather(&mut self, lv: &mut LevelScene, kit: &Kit, orb: &MeshRef, fr: &Frustum, lantern: Vec3, eye: Vec3, lod: f32, time: f32, dt: f32, cut: bool) {
        self.inst.clear();
        self.draws.clear();
        self.orbs.clear();
        let a = &*self.now;
        let (mut busy, mut changed) = (false, false);

        for t in a.trees.iter() {
            let i = t.index as usize;
            let Some(l) = lv.loose.get(i) else { continue };
            let still = upright(&t.transform) && t.spin.abs() < 1e-3;
            changed |= lv.scatter.hide(l.item, !still);
            if still {
                continue;
            }
            busy |= t.spin.abs() > 1e-3;
            let g = &kit.groups[l.group as usize];
            let (c, r) = mesh_center(&g.lods[0], &t.transform);
            let d = c.distance(eye) / (l.height.max(1.0) * lod);
            if d > g.limit {
                continue;
            }
            let last = g.lods.len() - 1;
            // A fallen tree cannot be replaced by an impostor: far away the third, simplest mesh stands in.
            let k = if d < g.steps[0] { 0 } else if d < g.steps[1] { 1 } else { 2 };
            let slot = self.trees.get_mut(i);
            let prev = slot.map_or(t.transform, |s| s.replace(t.transform).filter(|_| !cut).unwrap_or(t.transform));
            self.inst.push(ActorInst { cur: t.transform, prev, p: Vec4::new(l.snow, t.spin, l.height, 1.0) });
            self.draws.push(Draw { mesh: g.lods[k.min(last)], shadow: g.lods[1.min(last)], c, r, seen: fr.sphere(c, r) });
        }
        for (i, m) in a.moving.iter().enumerate() {
            let slot = &mut self.moving[i];
            let old = slot.replace((m.prop, m.transform));
            let Some(g) = kit.stage(m.prop) else { continue };
            let g = &kit.groups[g as usize];
            let at = m.transform.w_axis.truncate();
            // The list may have shifted, with another prop in this slot now: then the motion vector comes
            // from the velocity.
            let same = old.filter(|(p, o)| *p == m.prop && !cut && o.w_axis.truncate().distance(at) < 1.0 + m.vel.length() * dt * 3.0);
            let prev = same.map_or(Mat4::from_translation(-m.vel * if cut { 0.0 } else { dt }) * m.transform, |(_, o)| o);
            busy |= m.vel.length_squared() > 0.01;
            let (c, r) = mesh_center(&g.lods[0], &m.transform);
            let d = c.distance(eye) / lod;
            let last = g.lods.len() - 1;
            let k = if d < g.steps[0] { 0 } else { 1.min(last) };
            self.inst.push(ActorInst { cur: m.transform, prev, p: Vec4::new(if m.prop == StageProp::IceBlock { crate::scatter::ICE } else { crate::scatter::PLAIN }, 0.0, 1.0, 1.0) });
            self.draws.push(Draw { mesh: g.lods[k], shadow: g.lods[1.min(last)], c, r, seen: fr.sphere(c, r) });
        }
        self.moving[a.moving.len()..].fill(None);

        self.warm = if cut { 0.0 } else { self.warm * (-dt * 3.2).exp() };
        if !lv.lights.is_empty() {
            let share = (a.lights_taken.count_ones() as f32 / lv.lights.len() as f32).min(1.0);
            self.share = if cut { share } else { self.share + (share - self.share) * (1.0 - (-dt * 2.0).exp()) };
        }
        for (i, p) in lv.lights.iter().enumerate() {
            let on = &mut self.glow[i];
            let taken = a.lights_taken >> i & 1 == 1;
            // It has arrived: from here its light lives in the lantern.
            if taken && *on > 0.0 {
                *on = if cut { 0.0 } else { (*on - dt / FLIGHT).max(0.0) };
                if *on == 0.0 && !cut {
                    self.warm = 1.0;
                }
            } else if !taken {
                *on = if cut { 1.0 } else { (*on + dt * 1.5).min(1.0) };
            }
            if *on <= 0.0 {
                continue;
            }
            let (s, d) = (i as f32 * 2.39, p.distance(eye));
            let mut at = *p + vec3((time * 0.61 + s).sin() * 0.16, (time * 1.13 + s * 1.7).sin() * 0.13, (time * 0.47 + s * 0.6).cos() * 0.14);
            // A low arc from its place to the lantern, which keeps riding on meanwhile.
            let home = at;
            let along = |left: f32| {
                let k = 1.0 - left;
                home.lerp(lantern, k * k * (3.0 - 2.0 * k)) + Vec3::Y * (ARC * 4.0 * k * left)
            };
            let flies = taken && !self.still;
            if flies {
                at = along(*on);
            }
            if d > LIGHT_RANGE || !fr.sphere(at, 4.0) {
                continue;
            }
            let breath = 0.86 + 0.14 * (time * 2.1 + s * 3.0).sin();
            // In flight a light is visible right up to the glass, but dims near the back so as not to flood
            // the hero.
            let power = if flies { 0.45 + 0.55 * *on } else { *on };
            self.orbs.push(GpuPoint { pos: at.to_array(), on_at: s, color: (LIGHT_COLOR * breath * (1.0 - d / LIGHT_RANGE).min(0.25) * 4.0).to_array(), power });
            if flies {
                for j in 1..=TAIL {
                    let left = *on + 0.09 * j as f32;
                    if left < 1.0 && self.orbs.len() + 1 < MAX_ORBS {
                        self.orbs.push(GpuPoint { pos: along(left).to_array(), on_at: s, color: (LIGHT_COLOR * breath).to_array(), power: 0.35 * (1.0 - j as f32 / (TAIL + 1) as f32) });
                    }
                }
            }
            if d < 45.0 && orb.solid.count > 0 {
                let m = Mat4::from_scale_rotation_translation(Vec3::splat(0.3 + 0.7 * *on), glam::Quat::from_rotation_y(time * 0.8 + s), at);
                self.inst.push(ActorInst { cur: m, prev: m, p: Vec4::new(crate::scatter::PLAIN, 0.0, 1.0, breath * *on) });
                self.draws.push(Draw { mesh: *orb, shadow: MeshRef::default(), c: at, r: 0.4, seen: true });
            }
        }

        self.bear = a.bear.as_ref().map(|b| {
            let cur: [Mat4; BEAR_BONES] = std::array::from_fn(|i| b.bones[i] * Mat4::from_translation(-BEAR_BIND[i]));
            let near = |p: &[Mat4; BEAR_BONES]| p[0].w_axis.distance(cur[0].w_axis) < 3.0;
            [cur, self.prev_bear.filter(|p| !cut && near(p)).unwrap_or(cur)]
        });
        self.prev_bear = self.bear.map(|b| b[0]);
        busy |= a.bear.is_some();

        let threat = a.bear.map_or(0.0, |b| b.threat).max(a.avalanche.map_or(0.0, |v| v.threat));
        self.threat += (threat - self.threat) * (1.0 - (-dt * 3.0).exp());
        self.slide_k = if let Some(v) = a.avalanche {
            self.slide = Some(v);
            (self.slide_k + dt * 0.7).min(1.0)
        } else {
            (self.slide_k - dt * 0.35).max(0.0)
        };
        // The last frame of movement must reach the cached cascades too.
        self.stirred = changed || self.busy && !busy;
        self.busy = busy;
    }
    /// Companions' torches: sticks in their hands, and far away a halo instead of the flame.
    pub fn torches(&mut self, crew: &Crew, mesh: &MeshRef, fr: &Frustum, eye: Vec3) {
        for (i, t) in crew.torches.iter().enumerate() {
            let d = t.fire.distance(eye);
            let (c, r) = crew::reach(t, mesh);
            if d < 90.0 && fr.sphere(c, r) {
                self.inst.push(ActorInst { cur: t.cur, prev: t.prev, p: Vec4::new(crate::scatter::PLAIN, 0.0, 1.0, t.live) });
                self.draws.push(Draw { mesh: *mesh, shadow: MeshRef::default(), c, r, seen: true });
            }
            if fr.sphere(t.fire, 7.0) && self.orbs.len() + 1 < MAX_ORBS {
                // Up close the flame itself burns, and the halo around it is weak.
                let power = 0.16 + 0.42 * ((d - 12.0) / 50.0).clamp(0.0, 1.0);
                self.orbs.push(GpuPoint { pos: (t.fire + Vec3::Y * 0.12).to_array(), on_at: i as f32 * 1.7, color: (crew::FIRE_COLOR * t.live).to_array(), power });
            }
        }
    }
    /// Something is moving right now: the nearest cached cascade must be updated more often.
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// The avalanche and the bear for the snow and haze shaders.
    pub fn shade(&self, s: &mut Scene) {
        if let Some(b) = &self.now.bear {
            s.bear = b.pos.extend(1.0);
        }
        if let Some(a) = self.slide.filter(|_| self.slide_k > 0.0) {
            s.slide = [a.front.extend(a.half_width), a.dir.extend(a.height.max(1.0)), Vec4::new(self.slide_k, 0.0, 0.0, 0.0)];
        }
    }

    /// Lights, headlights and torches near the camera shine on the snow: they are appended to the frame's
    /// nearby lamps.
    pub fn light(&mut self, f: &mut Frame, eye: Vec3, crew: &[crew::Torch]) -> usize {
        let room = if crew.is_empty() { LIT } else { TORCHES };
        let mut best = [(f32::MAX, GpuLamp { pos: Vec4::ZERO, color: Vec4::ZERO }); TORCHES];
        let mut add = |d: f32, l: GpuLamp| {
            let at = best[..room].partition_point(|b| b.0 <= d);
            if at < room {
                best[at..room].rotate_right(1);
                best[at] = (d, l);
            }
        };
        if !crew.is_empty() {
            // Light ahead matters more. The last one left without a slot sets the limit: the others fade
            // smoothly towards it, so when overtaking no patch of light on the snow flares up or vanishes at
            // once.
            let from = eye + f.fwd.truncate().with_y(0.0).normalize_or_zero() * 16.0;
            let mut far = [f32::MAX; MAX_MATES];
            crew.iter().zip(&mut far).for_each(|(t, d)| *d = t.fire.distance(from));
            far.sort_unstable_by(f32::total_cmp);
            let limit = far[room].min(95.0);
            for (i, t) in crew.iter().enumerate() {
                let d = t.fire.distance(from);
                if d < limit {
                    add(d, GpuLamp { pos: (t.fire + Vec3::Y * 0.16).extend(TORCH_POWER * t.live * ((limit - d) / 14.0).min(1.0)), color: crew::FIRE_COLOR.extend((crew::BODY + 2 * i) as f32) });
                }
            }
        }
        for o in self.orbs.iter().filter(|o| o.power > 0.38) {
            let p = Vec3::from(o.pos);
            let d = p.distance(eye);
            if d < 34.0 {
                add(d, GpuLamp { pos: p.extend(3.2 * o.power * o.power * ((34.0 - d) / 10.0).min(1.0)), color: LIGHT_COLOR.extend(0.0) });
            }
        }
        for m in self.now.moving.iter() {
            let (d, t) = (m.transform.w_axis.truncate().distance(eye), &m.transform);
            let (at, power, color) = match m.prop {
                StageProp::Groomer => (vec3(0.0, 2.4, 4.6), 26.0, vec3(1.0, 0.84, 0.60)),
                StageProp::Sleigh => (vec3(0.0, 1.6, 1.4), 5.0, vec3(1.0, 0.55, 0.20)),
                _ => continue,
            };
            if d < 60.0 {
                add(d, GpuLamp { pos: t.transform_point3(at).extend(power * ((60.0 - d) / 15.0).min(1.0)), color: color.extend(0.0) });
            }
        }
        let n = best.iter().filter(|b| b.0 < f32::MAX).count();
        let have = (f.wind.w as usize).min(NEAR_LAMPS - n);
        for (k, (_, l)) in best.iter().take(n).enumerate() {
            f.near_lamps[have + k] = *l;
        }
        f.wind.w = (have + n) as f32;

        // The lantern comes first in the list: from three quarters of its former light with empty hands to a
        // quarter above it with all the lights.
        let lamp = &mut f.near_lamps[0].pos;
        lamp.w *= (0.7 + 0.6 * self.share) * (1.0 + 0.35 * self.warm);
        if self.warm > 0.02 && self.orbs.len() < MAX_ORBS {
            // By day light on the snow is not visible; the lantern itself grows warmer.
            self.orbs.push(GpuPoint { pos: lamp.truncate().to_array(), on_at: 0.0, color: LIGHT_COLOR.to_array(), power: 0.55 * self.warm });
        }
        n
    }
    pub fn reset(&mut self) {
        let (now, still) = (std::mem::take(&mut self.now), self.still);
        *self = Self { still, ..Self::new() };
        // The box already exists, no need to allocate it again.
        self.now = now;
        *self.now = Actors::default();
    }
}

/// Whether at least one ordinary lamp is on.
pub fn any_lit(lamps: &[Lamp], tod: f32) -> bool {
    lamps.iter().any(|l| tod > l.on_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_lights_never_push_out_the_lantern() {
        let mut c = Cast::new();
        for i in 0..6 {
            c.orbs.push(GpuPoint { pos: [i as f32, 0.0, 0.0], on_at: 0.0, color: [1.0; 3], power: 1.0 });
        }
        let mut f: Frame = Zeroable::zeroed();
        f.near_lamps[0].pos.w = 7.0;
        f.wind.w = NEAR_LAMPS as f32;
        assert_eq!(c.light(&mut f, Vec3::ZERO, &[]), LIT);
        assert_eq!(f.wind.w as usize, NEAR_LAMPS);
        assert_eq!(f.near_lamps[0].pos.w, 7.0);
        assert_eq!(f.near_lamps[NEAR_LAMPS - LIT].pos.x, 0.0, "nearest first");
    }
}
