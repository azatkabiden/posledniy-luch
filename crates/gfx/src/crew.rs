//! Torchbearers on screen: the companions' skeletons, the torch in the hand, its fire and light.
//!
//! The models are the heroes' own, and a colour table changes the outfit. Up close the full model, farther
//! away the simplified one: in the dark no face shows by a small light anyway. Poses come from recorded loops
//! (`core3d::crew`), so the companions cost almost nothing.
use crate::{assets::{MeshRef, Skinned}, cull::Frustum, uniforms::ClothU};
use core3d::{
    actors::List,
    crew::{MAX_MATES, Mate, Moves, TORCH, flame, torch},
    glam::{Mat4, Quat, Vec3, Vec4, vec3},
    mesh::{DYES, Material, MeshData, Vertex},
    outfits::{self, Look},
    rig::{BONES, Bone},
};
use gpu::{Buffer, FRAMES_IN_FLIGHT, Gpu, Ring, write};
use std::sync::Arc;

pub const FIRE_COLOR: Vec3 = vec3(1.0, 0.50, 0.17);
/// Beyond this the full model can no longer be told from the simplified one, m.
const FULL: f32 = 15.0;
const RANGE: f32 = 420.0;
/// Bodies for the shadows on the snow: six points of the rider first, then two per companion. The number of
/// the first lies in the lamp's `color.w`.
pub const BODY: usize = 6;
const GIRTH: f32 = 0.19;
/// How many times smaller a torch flame is than a campfire.
const FLAME: f32 = 0.30;
/// Skeleton, cloth and colours of one companion: the `SkinU` layout in mesh.metal.
const SKIN: usize = BONES * 128 + 2 * size_of::<ClothU>() + DYES * 16;
const CELL: usize = SKIN.next_multiple_of(256);

struct Last {
    skin: [Mat4; BONES],
    cloth: ClothU,
    torch: Mat4,
}
#[derive(Clone, Copy)]
struct Seen {
    slot: usize,
    who: usize,
    full: bool,
    /// Whether it is in the frame: a shadow can show even from someone outside it.
    on: bool,
    at: Vec3,
}

/// A torch in this frame.
#[derive(Clone, Copy)]
pub struct Torch {
    pub cur: Mat4,
    pub prev: Mat4,
    pub fire: Vec3,
    /// Flicker, around one.
    pub live: f32,
    /// Who carries it: feet and neck, for the shadow on the snow.
    pub body: [Vec3; 2],
}

pub struct Crew {
    moves: Option<Arc<Moves>>,
    ring: Ring,
    last: Vec<Option<Last>>,
    seen: Vec<Seen>,
    pub torches: Vec<Torch>,
    /// Fires for the effects: place and flame size.
    pub fires: Vec<Vec4>,
}
impl Crew {
    pub fn new(gpu: &Gpu) -> Self {
        Self { moves: None, ring: Ring::new(gpu, CELL * MAX_MATES), last: (0..MAX_MATES).map(|_| None).collect(), seen: Vec::with_capacity(MAX_MATES), torches: Vec::with_capacity(MAX_MATES), fires: Vec::with_capacity(MAX_MATES) }
    }
    pub fn set_moves(&mut self, m: Option<Arc<Moves>>) {
        self.moves = m;
        self.last.fill_with(|| None);
    }

    /// The poses of this frame and all that follows from them. The matrices go straight into the frame's
    /// buffer.
    #[allow(clippy::too_many_arguments)]
    pub fn gather(&mut self, mates: &List<Mate, MAX_MATES>, frame: usize, fr: &Frustum, eye: Vec3, lod: f32, wind: Vec3, time: f32, dt: f32, cut: bool) {
        self.seen.clear();
        self.torches.clear();
        self.fires.clear();
        let Some(moves) = &self.moves else { return };
        let buf = &self.ring.buffers[frame % FRAMES_IN_FLIGHT];
        for (slot, m) in mates.iter().enumerate() {
            let pose = moves.pose(m);
            let stick = torch(m, &pose);
            let body = pose.pos(Bone::Pelvis);
            let mut skin = pose.skin_matrices();
            // The front pole stayed at home: this hand holds the torch.
            skin[Bone::PoleL as usize] = Mat4::from_scale_rotation_translation(Vec3::ZERO, Quat::IDENTITY, stick.w_axis.truncate());
            let old = self.last[slot].take().filter(|l| !cut && l.torch.w_axis.distance(stick.w_axis) < 3.0);
            let speed = old.as_ref().map_or(Vec3::ZERO, |l| if dt > 1e-4 { (stick.w_axis - l.torch.w_axis).truncate() / dt } else { Vec3::ZERO });
            let cloth = ClothU::next(old.as_ref().map(|l| &l.cloth), wind - speed, body, dt);
            let prev = old.as_ref().map_or((skin, cloth, stick), |l| (l.skin, l.cloth, l.torch));

            let s = slot as f32 * 2.39;
            let live = 0.90 + 0.06 * (time * 9.7 + s).sin() + 0.05 * (time * 15.1 + s * 2.3).sin() + 0.05 * (time * 3.1 + s * 1.3).sin();
            let fire = flame(&stick);
            self.torches.push(Torch { cur: stick, prev: prev.2, fire, live, body: [(pose.pos(Bone::FootF) + pose.pos(Bone::FootB)) * 0.5, pose.pos(Bone::Neck)] });
            // Movement blows the flame back: it stands slightly behind the wrapping.
            self.fires.push((fire - speed * 0.004 - Vec3::Y * 0.05).extend(FLAME * live));

            let d = body.distance(eye);
            if d < RANGE {
                let at = slot * CELL;
                write(buf, at, &skin);
                write(buf, at + BONES * 64, &prev.0);
                write(buf, at + BONES * 128, &[cloth, prev.1]);
                write(buf, at + BONES * 128 + 2 * size_of::<ClothU>(), &outfits::dyes(m.who, Look { outfit: m.outfit, shut: false }));
                self.seen.push(Seen { slot, who: m.who as usize, full: d < FULL * lod, on: fr.sphere(body, 1.4), at: body });
            }
            self.last[slot] = Some(Last { skin, cloth, torch: stick });
        }
    }
    /// Body points for the snow shader: the rider and everyone with a torch.
    pub fn bodies(&self, rider: [Vec4; BODY]) -> [Vec4; BODY + 2 * MAX_MATES] {
        let mut out = [Vec4::ZERO; BODY + 2 * MAX_MATES];
        out[..BODY].copy_from_slice(&rider);
        for (o, t) in out[BODY..].chunks_exact_mut(2).zip(&self.torches) {
            o.copy_from_slice(&[t.body[0].extend(GIRTH), t.body[1].extend(0.0)]);
        }
        out
    }
    /// Whom to draw: the model, the skeleton buffer and the offset in it.
    pub fn drawn<'a>(&'a self, riders: &'a [[Skinned; 2]; 2], frame: usize) -> impl Iterator<Item = (&'a Skinned, &'a Buffer, usize)> {
        self.seen.iter().filter(|s| s.on).map(move |s| self.one(riders, frame, s, !s.full as usize))
    }
    /// Whose shadows fall into the cascade.
    pub fn shadows<'a>(&'a self, riders: &'a [[Skinned; 2]; 2], frame: usize, near: impl Fn(Vec3, f32) -> bool + 'a) -> impl Iterator<Item = (&'a Skinned, &'a Buffer, usize)> {
        self.seen.iter().filter(move |s| near(s.at, 1.4)).map(move |s| self.one(riders, frame, s, 1))
    }
    fn one<'a>(&'a self, riders: &'a [[Skinned; 2]; 2], frame: usize, s: &Seen, lod: usize) -> (&'a Skinned, &'a Buffer, usize) {
        let r = &riders[s.who];
        let r = if r[0].is_empty() { &riders[0] } else { r };
        (&r[lod], &self.ring.buffers[frame % FRAMES_IN_FLIGHT], s.slot * CELL)
    }
}

/// A torch: a handle going up and down from the grip, with a charred, smouldering wrapping at the end. Origin
/// at the grip, +Y towards the fire.
pub fn stick() -> MeshData {
    const SIDES: usize = 10;
    let wood = Material::new(0.20, 0.115, 0.055, 0.85);
    let cloth = Material::new(0.10, 0.065, 0.045, 0.95);
    let char = Material { emissive: 1.6, ..Material::new(0.42, 0.10, 0.02, 1.0) };
    // Height, radius, material of the ring. Where materials meet the ring is doubled, so the border is sharp.
    let rings = [
        (-0.20, 0.0, wood), (-0.20, 0.013, wood), (TORCH - 0.17, 0.017, wood),
        (TORCH - 0.17, 0.027, cloth), (TORCH - 0.13, 0.036, cloth), (TORCH - 0.09, 0.033, cloth), (TORCH - 0.06, 0.038, cloth),
        (TORCH - 0.06, 0.038, char), (TORCH - 0.01, 0.034, char), (TORCH + 0.01, 0.0, char),
    ];
    let mut m = MeshData::default();
    for (y, r, mat) in &rings {
        for i in 0..SIDES {
            let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let n = if *r > 0.0 { vec3(c, 0.0, s) } else { Vec3::Y * y.signum() };
            m.vertices.push(Vertex::new(vec3(c * r, *y, s * r), n, mat, 1.0));
        }
    }
    for k in 0..rings.len() as u32 - 1 {
        for i in 0..SIDES as u32 {
            let (a, b) = (k * SIDES as u32 + i, k * SIDES as u32 + (i + 1) % SIDES as u32);
            let (c, d) = (a + SIDES as u32, b + SIDES as u32);
            m.indices.extend([a, c, b, b, c, d]);
        }
    }
    m
}

/// The torch model in the shared buffer and its extent for culling.
pub fn reach(t: &Torch, m: &MeshRef) -> (Vec3, f32) {
    (t.cur.transform_point3(Vec3::Y * m.mid), m.radius)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn torch_faces_outward() {
        let m = stick();
        for t in m.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(m.vertices[t[i] as usize].pos));
            let n = (b - a).cross(c - a);
            let out = ((a + b + c) / 3.0).with_y(0.0);
            // The end caps face along the stick, which is enough for them to show from either side.
            assert!(n.length() < 1e-9 || n.y.abs() > n.with_y(0.0).length() || n.dot(out) > 0.0);
        }
    }
}
