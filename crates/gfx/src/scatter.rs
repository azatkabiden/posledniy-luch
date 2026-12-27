//! Trees and props: a shared instance buffer, culling by cells, levels of detail with dissolving.
use crate::{
    assets::MeshRef,
    cull::Frustum,
};
use bytemuck::{Pod, Zeroable};
use core3d::{level::*, scene::*};
use glam::{Mat4, Vec3, Vec3Swizzles, vec3};

/// Layout = `struct Inst` in mesh.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GpuInst {
    pub pos: [f32; 3],
    pub scale: f32,
    pub rot: [f32; 2],
    pub snow: f32,
    pub on_at: f32,
    pub lamp_dir: [f32; 3],
    pub lamp: f32,
}

/// A group: a tree variant or a kind of prop.
pub struct Group {
    pub lods: Vec<MeshRef>,
    /// Level boundaries in "sizes": distance / model scale.
    pub steps: [f32; 3],
    /// Whether there is an impostor after the last level.
    pub impostor: Option<u32>,
    /// Crown radius at height 1; 0 for anything that is not a tree.
    pub crown: f32,
    /// Visibility limit in the same units.
    pub limit: f32,
}

struct Item {
    c: Vec3,
    r: f32,
    scale: f32,
    group: u16,
    /// The tree is falling or has fallen: it is drawn among the moving things.
    hidden: bool,
}
struct Cell {
    lo: Vec3,
    hi: Vec3,
    first: u32,
    count: u32,
}

/// One draw call: which model and which piece of the instance list.
#[derive(Clone, Copy, Debug)]
pub struct Batch {
    pub group: u16,
    /// 0..3 meshes, 3 impostor.
    pub lod: u8,
    pub dither: bool,
    pub first: u32,
    pub count: u32,
}

/// Tags in `GpuInst::snow` for things that are not trees.
pub const PLAIN: f32 = -1.0;
/// Take lamp light from the map at the vertex: the prop is long, and one value for all of it will not do.
pub const BY_LAMP_MAP: f32 = -2.0;
pub const ICE: f32 = -3.0;
/// Glacier mass: bluer and cloudier than a separate block.
pub const GLACIER: f32 = -4.0;

pub struct Scatter {
    pub inst: Vec<GpuInst>,
    items: Vec<Item>,
    cells: Vec<Cell>,
    /// [group * 8 + level * 2 + transition]
    lists: Vec<Vec<u32>>,
}

const CELL: f32 = 40.0;
/// Share of the distance over which two levels are visible at once.
const FADE: f32 = 0.10;

impl Scatter {
    /// Instances are sorted by cell, so neighbours are also adjacent in GPU memory. The second result: where
    /// each one ended up.
    pub fn new(groups: &[Group], raw: Vec<(u16, GpuInst)>) -> (Self, Vec<u32>) {
        let key = |i: &GpuInst| ((i.pos[2] / CELL).floor() as i32, (i.pos[0] / CELL).floor() as i32);
        let mut order: Vec<u32> = (0..raw.len() as u32).collect();
        order.sort_by_key(|&n| (key(&raw[n as usize].1), raw[n as usize].0));
        let mut place = vec![0; raw.len()];
        order.iter().enumerate().for_each(|(at, &n)| place[n as usize] = at as u32);
        let raw: Vec<(u16, GpuInst)> = order.iter().map(|&n| raw[n as usize]).collect();
        let mut cells: Vec<Cell> = vec![];
        let mut items = vec![];
        let mut last = None;
        for (n, (g, i)) in raw.iter().enumerate() {
            let m = &groups[*g as usize].lods[0];
            let c = Vec3::from(i.pos) + Vec3::Y * m.mid * i.scale;
            let r = m.radius * i.scale;
            if last != Some(key(i)) {
                last = Some(key(i));
                cells.push(Cell { lo: Vec3::MAX, hi: Vec3::MIN, first: n as u32, count: 0 });
            }
            let q = cells.last_mut().unwrap();
            q.count += 1;
            q.lo = q.lo.min(c - r);
            q.hi = q.hi.max(c + r);
            items.push(Item { c, r, scale: i.scale, group: *g, hidden: false });
        }
        // Room for dense forest right away: in fog the first frames are short, and the lists would grow on
        // the move.
        let of = |g: usize| items.iter().filter(|i| i.group as usize == g).count().clamp(16, 2048);
        let lists = (0..groups.len()).flat_map(|g| [of(g); 8]).map(Vec::with_capacity).collect();
        (Self { inst: raw.into_iter().map(|(_, i)| i).collect(), items, cells, lists }, place)
    }
    /// Take a tree out of the forest or put it back. True if anything changed.
    pub fn hide(&mut self, item: u32, hidden: bool) -> bool {
        std::mem::replace(&mut self.items[item as usize].hidden, hidden) != hidden
    }

    fn flush(&mut self, ids: &mut Vec<u32>, out: &mut Vec<Batch>) {
        for (k, l) in self.lists.iter_mut().enumerate() {
            if l.is_empty() {
                continue;
            }
            out.push(Batch { group: (k / 8) as u16, lod: (k % 8 / 2) as u8, dither: k % 2 == 1, first: ids.len() as u32, count: l.len() as u32 });
            ids.append(l);
        }
    }

    /// What the camera sees. `lod` is a distance multiplier (field of view included). Trees close to the
    /// segment from the eye to the rider go into calls with dissolving: there the shader removes the branches
    /// that block the view.
    #[allow(clippy::too_many_arguments)]
    pub fn view(&mut self, groups: &[Group], fr: &Frustum, eye: Vec3, rider: Vec3, lod: f32, reach: f32, ids: &mut Vec<u32>, out: &mut Vec<Batch>) {
        for c in &self.cells {
            if !fr.aabb(c.lo, c.hi) || eye.clamp(c.lo, c.hi).distance(eye) > reach {
                continue;
            }
            for n in c.first..c.first + c.count {
                let t = &self.items[n as usize];
                let g = &groups[t.group as usize];
                let d = t.c.distance(eye) / (t.scale * lod);
                if d > g.limit || t.hidden || !fr.sphere(t.c, t.r) {
                    continue;
                }
                let steps = g.lods.len() - 1 + g.impostor.is_some() as usize;
                let slot = |l: usize| t.group as usize * 8 + if l < g.lods.len() { l } else { 3 } * 2;
                let mut l = 0;
                while l < steps && d > g.steps[l] {
                    l += 1;
                }
                // Dissolving: the new level appears and the old one vanishes in the same pattern.
                if l > 0 && d < g.steps[l - 1] * (1.0 + FADE) {
                    // Equal boundaries mean that the level is skipped (only shadows need a tree's third
                    // mesh).
                    let mut prev = l - 1;
                    while prev > 0 && g.steps[prev - 1] == g.steps[l - 1] {
                        prev -= 1;
                    }
                    let f = (((d / g.steps[l - 1] - 1.0) / FADE * 127.0) as u32).clamp(1, 126);
                    self.lists[slot(l) + 1].push(n | f << 24);
                    self.lists[slot(prev) + 1].push(n | (f | 128) << 24);
                } else {
                    let melts = g.crown > 0.0 && l < g.lods.len() && off_line(eye, rider, t.c) < g.crown * t.scale + NEAR_FADE;
                    self.lists[slot(l) + melts as usize].push(n | 127 << 24);
                }
            }
        }
        self.flush(ids, out);
    }

    #[allow(clippy::too_many_arguments)]
    /// Shadows of one cascade: a square in light space, blockers up along the ray no farther than `reach`
    /// metres.
    pub fn shadow(&mut self, groups: &[Group], m: Mat4, size: f32, depth: f32, reach: f32, eye: Vec3, lod: f32, min_lod: usize, ids: &mut Vec<u32>, out: &mut Vec<Batch>) {
        for c in &self.cells {
            let (mid, r) = ((c.lo + c.hi) * 0.5, (c.hi - c.lo).length() * 0.5);
            if !in_cascade(m, mid, r, size, depth, reach) {
                continue;
            }
            for n in c.first..c.first + c.count {
                let t = &self.items[n as usize];
                if t.hidden || !in_cascade(m, t.c, t.r, size, depth, reach) {
                    continue;
                }
                let g = &groups[t.group as usize];
                let d = t.c.distance(eye) / (t.scale * lod);
                let mut l = min_lod.min(g.lods.len() - 1);
                while l < g.lods.len() - 1 && d > g.steps[l] {
                    l += 1;
                }
                self.lists[t.group as usize * 8 + l * 2].push(n);
            }
        }
        self.flush(ids, out);
    }
}

/// Closer than this to a branch it starts to melt, m. The upper bound of `near_fade` in mesh.metal.
const NEAR_FADE: f32 = 3.2;
/// Distance in plan from a point to a segment.
fn off_line(a: Vec3, b: Vec3, p: Vec3) -> f32 {
    let (d, q) = ((b - a).xz(), (p - a).xz());
    (q - d * (q.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)).length()
}

pub fn in_cascade(m: Mat4, c: Vec3, r: f32, size: f32, depth: f32, reach: f32) -> bool {
    let q = m.transform_point3(c);
    let k = r / size;
    q.x > -k && q.x < 1.0 + k && q.y > -k && q.y < 1.0 + k && q.z * depth > -reach - r && q.z * depth < depth + r
}

/// The moment when the most influential lamp comes on.
pub fn on_at(w: &World, p: Vec3) -> f32 {
    let (mut s, mut t) = (0.0f32, 0.0f32);
    // The lamps are sorted by z in the world, but the contract does not promise it: just a short scan.
    for l in &w.lamps {
        let d2 = l.pos.distance_squared(p);
        if d2 < 45.0 * 45.0 {
            let e = l.intensity / d2.max(0.3);
            s += e * e;
            t += e * e * l.on_at;
        }
    }
    if s > 0.0 { t / s } else { 0.70 }
}

pub fn tree_inst(w: &World, t: &TreeInstance) -> GpuInst {
    GpuInst {
        pos: t.pos.to_array(),
        scale: t.height,
        rot: [t.yaw.cos(), t.yaw.sin()],
        snow: t.snow,
        on_at: if t.lamp > 0.0 { on_at(w, t.pos + Vec3::Y * t.height * 0.4) } else { 2.0 },
        lamp_dir: t.lamp_dir.to_array(),
        lamp: t.lamp,
    }
}
pub fn prop_inst(w: &World, p: &PropInstance) -> GpuInst {
    let up = if p.kind == PropKind::LampPost { LAMP_GLASS_HEIGHT } else { 1.5 };
    let (mut dir, mut lamp) = (p.lamp_dir, p.lamp);
    if p.kind == PropKind::LampPost {
        // Its own lamp hangs to the side of the post: without it the post under a lit lamp would stay black.
        dir = vec3(-0.75 * p.yaw.cos(), 0.55, 0.75 * p.yaw.sin());
        lamp = lamp.max(4.0);
    }
    GpuInst { pos: p.pos.to_array(), scale: p.scale, rot: [p.yaw.cos(), p.yaw.sin()], snow: 1.0, on_at: on_at(w, p.pos + Vec3::Y * up), lamp_dir: dir.to_array(), lamp }
}
pub fn stage_inst(w: &World, p: &StageInstance) -> GpuInst {
    let snow = match p.kind {
        StageProp::IceBlock => ICE,
        StageProp::Serac | StageProp::IceArch => GLACIER,
        // A long prop is lit unevenly by the lamps.
        StageProp::RopeBridge => BY_LAMP_MAP,
        _ => PLAIN,
    };
    // In the hall the light is on all day: otherwise it is dark inside, and the lamps nearby come on exactly
    // as the rider enters.
    let on_at = if matches!(p.kind, StageProp::SawmillHall) { 0.58 } else { on_at(w, p.pos + Vec3::Y * 2.0) };
    GpuInst { pos: p.pos.to_array(), scale: p.scale, rot: [p.yaw.cos(), p.yaw.sin()], snow, on_at, lamp_dir: p.lamp_dir.to_array(), lamp: p.lamp }
}

/// A wire sagging as a parabola. Layout = `GpuCable` in sky.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GpuCable {
    pub a: [f32; 3],
    pub sag: f32,
    pub b: [f32; 3],
    pub radius: f32,
}
/// Layout = `Bulb` and `GpuHalo`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GpuPoint {
    pub pos: [f32; 3],
    pub on_at: f32,
    pub color: [f32; 3],
    pub power: f32,
}

pub fn cables(w: &World) -> Vec<GpuCable> {
    let g = w.garlands.iter().map(|g| GpuCable { a: g.a.to_array(), sag: g.sag, b: g.b.to_array(), radius: 0.009 });
    g.chain(w.cables.iter().map(|c| GpuCable { a: c.a.to_array(), sag: c.sag, b: c.b.to_array(), radius: c.radius })).collect()
}
pub fn bulbs(w: &World) -> Vec<GpuPoint> {
    let mut v = vec![];
    for g in &w.garlands {
        let on = on_at(w, (g.a + g.b) * 0.5);
        for i in 0..g.bulbs {
            let u = (i as f32 + 0.5) / g.bulbs as f32;
            let mut p = g.a.lerp(g.b, u);
            p.y -= g.sag * 4.0 * u * (1.0 - u) + 0.075;
            let k = core3d::noise::hash2i(p.x as i32 * 31 + i as i32, p.z as i32, 3);
            v.push(GpuPoint { pos: p.to_array(), on_at: on, color: vec3(1.0, 0.46, 0.12).lerp(vec3(1.0, 0.62, 0.28), k).to_array(), power: k });
        }
    }
    v
}
pub fn halos(w: &World) -> Vec<GpuPoint> {
    w.lamps.iter().map(|l| GpuPoint { pos: l.pos.to_array(), on_at: l.on_at, color: l.color.to_array(), power: l.intensity }).collect()
}

/// Lights that burn only under the aurora: spirals of bulbs on the spruces near the village houses. They wake
/// up as the rider approaches. The first list is for bulbs, the second for halos.
pub fn festive(w: &World) -> [Vec<GpuPoint>; 2] {
    let (mut bulbs, mut halos) = (vec![], vec![]);
    // There are dozens of houses and thousands of props: going through all of them for every spruce is wasteful.
    let homes: Vec<Vec3> = w.props.iter().filter(|p| matches!(p.kind, PropKind::CabinSmall | PropKind::CabinLarge | PropKind::Chapel)).map(|p| p.pos).collect();
    // Of the spruces near the houses the ones closer to the way are taken: those will be seen. Decorated ones
    // do not stand right next to each other.
    let aside = |p: Vec3| w.route.iter().map(|r| r.xz().distance(p.xz())).fold(f32::MAX, f32::min);
    let by_home = |p: Vec3| homes.iter().any(|h| h.distance(p) < 34.0);
    let mut near: Vec<(f32, &TreeInstance)> = w.trees.iter().filter(|t| (4.0..15.0).contains(&t.height) && by_home(t.pos)).map(|t| (aside(t.pos), t)).collect();
    near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut lit: Vec<&TreeInstance> = Vec::with_capacity(TREES_LIT);
    for (_, t) in near {
        if lit.len() < TREES_LIT && lit.iter().all(|o| o.pos.distance(t.pos) > 13.0) {
            lit.push(t);
        }
    }
    for (k, t) in lit.iter().enumerate() {
        const N: usize = 26;
        // Each spruce has its own tone: amber, pink, the green glow of the sky.
        let tone = [vec3(1.0, 0.56, 0.20), vec3(1.0, 0.36, 0.34), vec3(0.42, 0.95, 0.50), vec3(0.66, 0.46, 1.0)][k % 4];
        let wake = -(70.0 + 60.0 * core3d::noise::hash2i(k as i32, 5, 9));
        for i in 0..N {
            let u = (i as f32 + 0.5) / N as f32;
            let a = t.yaw + u * 5.0 * std::f32::consts::TAU;
            let r = t.height * 0.205 * (1.0 - u) + 0.10;
            let p = t.pos + vec3(a.cos() * r, t.height * (0.16 + 0.80 * u), a.sin() * r);
            let h = core3d::noise::hash2i(i as i32, k as i32, 4);
            bulbs.push(GpuPoint { pos: p.to_array(), on_at: wake, color: tone.lerp(vec3(1.0, 0.70, 0.36), h * 0.45).to_array(), power: h });
        }
        halos.push(GpuPoint { pos: (t.pos + Vec3::Y * t.height * 0.42).to_array(), on_at: wake, color: tone.lerp(vec3(1.0, 0.62, 0.30), 0.35).to_array(), power: 13.0 });
    }
    [bulbs, halos]
}
/// How many spruces the aurora decorates.
const TREES_LIT: usize = 64;

/// Points grouped by z, so that only nearby ones are tested in a frame. `low`: below this height the lights
/// are hidden by clouds.
#[allow(clippy::too_many_arguments)]
pub fn visible_points(all: &[GpuPoint], fr: &Frustum, eye: Vec3, r: f32, range: f32, tod: f32, low: f32, ids: &mut Vec<u32>) {
    for (i, p) in all.iter().enumerate() {
        let c = Vec3::from(p.pos);
        if tod > p.on_at && c.y > low && c.distance_squared(eye) < range * range && fr.sphere(c, r) {
            ids.push(i as u32);
        }
    }
}
