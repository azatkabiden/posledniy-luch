//! The set of all models and its binary cache.
use crate::{Atlas, PROP_KINDS, bear, bear_lod1, bulb, light_orb, needle_atlas, prop, rider, rider_lod1, skier, skier_lod1, stage_prop, tree};
use bytemuck::{Pod, cast_slice};
use core3d::{
    level::{STAGE_PROPS, StageProp},
    mesh::{MeshData, SkinnedMesh},
    scene::{PropKind, TREE_VARIANTS},
};
use rayon::prelude::*;
use std::{fs, path::Path};

pub const TREE_LODS: usize = 3;
pub const PROP_LODS: usize = 2;

/// Everything the renderer draws.
pub struct Models {
    pub rider: SkinnedMesh,
    /// A simplified rider for shadow maps.
    pub rider_shadow: SkinnedMesh,
    pub skier: SkinnedMesh,
    pub skier_shadow: SkinnedMesh,
    /// [variant][level]
    pub trees: Vec<Vec<MeshData>>,
    pub needles: Atlas,
    /// [kind][level], in the order of `PROP_KINDS`.
    pub props: Vec<(PropKind, Vec<MeshData>)>,
    pub bulb: MeshData,
    /// `BearBone` bones; the alpha cards of the fur use the same atlas as the needles.
    pub bear: SkinnedMesh,
    pub bear_shadow: SkinnedMesh,
    /// [prop][level], in the order of `STAGE_PROPS`.
    pub stage: Vec<(StageProp, Vec<MeshData>)>,
    /// A light to gather: it always glows, whatever the lamps do.
    pub light_orb: MeshData,
}

enum Part {
    Skinned(SkinnedMesh),
    Mesh(MeshData),
    Atlas(Atlas),
}

/// Builds all models on all cores.
pub fn generate() -> Models {
    let (nt, np, ns) = (TREE_VARIANTS * TREE_LODS, PROP_KINDS.len() * PROP_LODS, STAGE_PROPS.len() * PROP_LODS);
    let mut parts = (0..9 + nt + np + ns)
        .into_par_iter()
        .with_max_len(1)
        .map(|i| match i {
            0 => Part::Skinned(rider()),
            1 => Part::Skinned(rider_lod1()),
            2 => Part::Skinned(bear()),
            3 => Part::Skinned(bear_lod1()),
            4 => Part::Skinned(skier()),
            5 => Part::Skinned(skier_lod1()),
            6 => Part::Atlas(needle_atlas()),
            7 => Part::Mesh(bulb()),
            8 => Part::Mesh(light_orb()),
            _ if i < 9 + nt => Part::Mesh(tree(((i - 9) / TREE_LODS) as u8, ((i - 9) % TREE_LODS) as u8)),
            _ if i < 9 + nt + np => Part::Mesh(prop(PROP_KINDS[(i - 9 - nt) / PROP_LODS], ((i - 9 - nt) % PROP_LODS) as u8)),
            _ => Part::Mesh(stage_prop(STAGE_PROPS[(i - 9 - nt - np) / PROP_LODS], ((i - 9 - nt - np) % PROP_LODS) as u8)),
        })
        .collect::<Vec<_>>()
        .into_iter();
    let mut skinned = || if let Some(Part::Skinned(m)) = parts.next() { m } else { unreachable!() };
    let [rider, rider_shadow, bear, bear_shadow, skier, skier_shadow] = std::array::from_fn(|_| skinned());
    let Some(Part::Atlas(needles)) = parts.next() else { unreachable!() };
    let mut mesh = || if let Some(Part::Mesh(m)) = parts.next() { m } else { unreachable!() };
    Models {
        rider,
        rider_shadow,
        bear,
        bear_shadow,
        skier,
        skier_shadow,
        needles,
        bulb: mesh(),
        light_orb: mesh(),
        trees: (0..TREE_VARIANTS).map(|_| (0..TREE_LODS).map(|_| mesh()).collect()).collect(),
        props: PROP_KINDS.map(|k| (k, (0..PROP_LODS).map(|_| mesh()).collect())).into(),
        stage: STAGE_PROPS.map(|k| (k, (0..PROP_LODS).map(|_| mesh()).collect())).into(),
    }
}

/// Reads the models from `cache_dir`; if there is no cache or it comes from another version of the
/// code, builds them again and saves.
pub fn load(cache_dir: impl AsRef<Path>) -> Models {
    let path = cache_dir.as_ref().join("models.bin");
    if let Some(m) = fs::read(&path).ok().and_then(|b| decode(&b)) {
        return m;
    }
    let m = generate();
    // Through a temporary file: an interrupted write leaves no half-written cache. Without a cache the game
    // simply builds the models itself.
    let tmp = cache_dir.as_ref().join(format!("models.{}.tmp", std::process::id()));
    let saved = fs::create_dir_all(&cache_dir).and_then(|_| fs::write(&tmp, encode(&m))).and_then(|_| fs::rename(&tmp, &path));
    if let Err(e) = saved {
        let _ = fs::remove_file(&tmp);
        eprintln!("model cache not saved to {}: {e}", path.display());
    }
    m
}

const fn fnv(mut h: u64, s: &str) -> u64 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        h = (h ^ b[i] as u64).wrapping_mul(0x100000001b3);
        i += 1;
    }
    h
}
/// The cache key: any edit to the generators or to the shared sizes and format invalidates the old
/// file.
fn key() -> u64 {
    [
        include_str!("bear.rs"),
        include_str!("cache.rs"),
        include_str!("geo.rs"),
        include_str!("groomer.rs"),
        include_str!("house.rs"),
        include_str!("kit.rs"),
        include_str!("mesher.rs"),
        include_str!("piece.rs"),
        include_str!("props.rs"),
        include_str!("rider.rs"),
        include_str!("sdf.rs"),
        include_str!("ski.rs"),
        include_str!("stage.rs"),
        include_str!("tree.rs"),
        include_str!("works.rs"),
        include_str!("../../core/src/actors.rs"),
        include_str!("../../core/src/level.rs"),
        include_str!("../../core/src/noise.rs"),
        include_str!("../../core/src/lib.rs"),
        include_str!("../../core/src/mesh.rs"),
        include_str!("../../core/src/rig.rs"),
        include_str!("../../core/src/scene.rs"),
    ]
    .iter()
    .fold(0xcbf29ce484222325, |h, s| fnv(h, s))
}
/// A checksum of the contents, eight bytes per step.
fn sum(b: &[u8]) -> u64 {
    b.chunks(8).fold(b.len() as u64, |h, c| {
        let mut w = [0; 8];
        w[..c.len()].copy_from_slice(c);
        (h ^ u64::from_le_bytes(w)).wrapping_mul(0x9e3779b97f4a7c15).rotate_left(29)
    })
}

struct Out(Vec<u8>);
impl Out {
    fn list<T: Pod>(&mut self, v: &[T]) {
        self.0.extend((v.len() as u64).to_le_bytes());
        self.0.extend_from_slice(cast_slice(v));
    }
    fn mesh(&mut self, m: &MeshData) {
        self.list(&m.vertices);
        self.list(&m.indices);
    }
    fn skinned(&mut self, m: &SkinnedMesh) {
        self.mesh(&m.mesh);
        self.list(&m.skin);
    }
}
struct In<'a>(&'a [u8]);
impl In<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn word(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn list<T: Pod>(&mut self) -> Option<Vec<T>> {
        let n = self.word()? as usize;
        let src = self.take(n.checked_mul(size_of::<T>())?)?;
        let mut v = vec![T::zeroed(); n];
        bytemuck::cast_slice_mut(&mut v).copy_from_slice(src);
        Some(v)
    }
    fn mesh(&mut self) -> Option<MeshData> {
        Some(MeshData { vertices: self.list()?, indices: self.list()? })
    }
    fn skinned(&mut self) -> Option<SkinnedMesh> {
        Some(SkinnedMesh { mesh: self.mesh()?, skin: self.list()? })
    }
}

fn encode(m: &Models) -> Vec<u8> {
    let mut o = Out(vec![0; 16]);
    o.skinned(&m.rider);
    o.skinned(&m.rider_shadow);
    o.skinned(&m.bear);
    o.skinned(&m.bear_shadow);
    o.skinned(&m.skier);
    o.skinned(&m.skier_shadow);
    o.list(&[m.needles.w, m.needles.h, m.needles.mips]);
    o.list(&m.needles.rgba);
    o.mesh(&m.bulb);
    o.mesh(&m.light_orb);
    m.trees.iter().flatten().chain(m.props.iter().flat_map(|p| &p.1)).chain(m.stage.iter().flat_map(|p| &p.1)).for_each(|x| o.mesh(x));
    let mut b = o.0;
    let s = sum(&b[16..]);
    b[..8].copy_from_slice(&key().to_le_bytes());
    b[8..16].copy_from_slice(&s.to_le_bytes());
    b
}
fn decode(b: &[u8]) -> Option<Models> {
    let mut i = In(b);
    if i.word()? != key() || i.word()? != sum(i.0) {
        return None;
    }
    let (rider, rider_shadow, bear, bear_shadow) = (i.skinned()?, i.skinned()?, i.skinned()?, i.skinned()?);
    let (skier, skier_shadow) = (i.skinned()?, i.skinned()?);
    let [w, h, mips] = i.list::<u32>()?.try_into().ok()?;
    let needles = Atlas { w, h, mips, rgba: i.list()? };
    let (bulb, light_orb) = (i.mesh()?, i.mesh()?);
    let trees = (0..TREE_VARIANTS).map(|_| (0..TREE_LODS).map(|_| i.mesh()).collect()).collect::<Option<_>>()?;
    let props = PROP_KINDS.iter().map(|&k| Some((k, (0..PROP_LODS).map(|_| i.mesh()).collect::<Option<_>>()?))).collect::<Option<_>>()?;
    let stage = STAGE_PROPS.iter().map(|&k| Some((k, (0..PROP_LODS).map(|_| i.mesh()).collect::<Option<_>>()?))).collect::<Option<_>>()?;
    Some(Models { rider, rider_shadow, trees, needles, props, bulb, bear, bear_shadow, skier, skier_shadow, stage, light_orb })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Prints where a mesh shows its back faces and returns their area.
    pub fn backs(name: &str, x: &MeshData) -> f32 {
        let open = crate::geo::open_backs(x, name != "orb");
        let mut spots = std::collections::BTreeMap::new();
        for (p, a, f, b, c) in &open {
            let q = (*p * 5.0).round() / 5.0;
            let e = spots.entry(format!("{c:?} ({:.1} {:.1} {:.1})", q.x, q.y, q.z)).or_insert((0.0, 0.0, 0.0, 0));
            *e = (e.0 + a, e.1 + a * f, e.2 + a * b, e.3 + 1);
        }
        let total: f32 = open.iter().map(|o| o.1 * o.3).sum();
        println!("{name}: {} faces, {total:.4} m²", open.len());
        let mut s: Vec<_> = spots.into_iter().collect();
        s.sort_by(|a, b| b.1.2.total_cmp(&a.1.2));
        s.iter().take(10).for_each(|(k, (a, f, b, n))| println!("    {k}: {n} faces, {a:.4} m², front {:.2}, back {:.2}", f / a, b / a));
        total
    }
    /// The backs of opaque faces cannot be seen from outside. Fabric and other thin sheets are marked as
    /// two-sided.
    #[test]
    fn no_open_backs() {
        let m = generate();
        let only = std::env::var("ONLY").unwrap_or_default();
        let props = m.props.iter().flat_map(|(k, l)| l.iter().enumerate().map(move |(i, x)| (format!("{k:?}-{i}"), x)));
        let stage = m.stage.iter().flat_map(|(k, l)| l.iter().enumerate().map(move |(i, x)| (format!("{k:?}-{i}"), x)));
        let bad: Vec<(String, f32)> = props.chain(stage).chain([("orb".into(), &m.light_orb)]).filter(|(n, _)| n.contains(&only)).map(|(n, x)| { let b = backs(&n, x); (n, b) }).filter(|x| x.1 > 0.002).collect();
        assert!(bad.is_empty(), "back faces visible, m²: {bad:?}");
    }
    #[test]
    fn cache_round_trip() {
        let m = generate();
        let b = encode(&m);
        assert!(b == encode(&generate()), "a repeated generation must match byte for byte");
        let q = decode(&b).expect("a fresh cache can be read");
        assert!(encode(&q) == b);
        // A truncated, damaged or foreign cache is rejected.
        assert!(decode(&b[..b.len() - 9]).is_none());
        for at in [3, b.len() / 2] {
            let mut bad = b.clone();
            bad[at] ^= 1;
            assert!(decode(&bad).is_none());
        }
    }
}
