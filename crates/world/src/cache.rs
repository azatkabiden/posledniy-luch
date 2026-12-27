//! The binary world cache. The key is the format version plus a fingerprint of the generator's
//! sources, so after a terrain edit the old file becomes invalid by itself.
use core3d::grid::Grid;
use core3d::scene::*;
use glam::{Vec2, Vec3};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

const MAGIC: u64 = 0x314c_524f_575f_4c55;
const VERSION: u64 = 2;

const SOURCES: &[&str] = &[
    include_str!("lib.rs"), include_str!("curve.rs"), include_str!("layout.rs"), include_str!("relief.rs"), include_str!("far.rs"), include_str!("scatter.rs"),
    include_str!("bake.rs"), include_str!("story/mod.rs"), include_str!("story/plan.rs"), include_str!("story/relief.rs"), include_str!("story/place.rs"), include_str!("story/stage.rs"), include_str!("dims.rs"), include_str!("cache.rs"),
    include_str!("../../core/src/noise.rs"), include_str!("../../core/src/scene.rs"), include_str!("../../core/src/grid.rs"),
];

fn hash(from: u64, sources: &[&str]) -> u64 {
    sources.iter().flat_map(|s| s.bytes()).fold(from, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
/// The fingerprint of the shared generator.
pub fn stamp() -> u64 {
    hash(0xcbf2_9ce4_8422_2325 ^ VERSION, SOURCES)
}
/// The fingerprint of a level that has sources of its own.
pub fn with(sources: &[&str]) -> u64 {
    hash(crate::compat::oldest(stamp()), sources)
}

fn bad(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

struct Out<W: Write>(W);
impl<W: Write> Out<W> {
    fn u(&mut self, v: u64) -> io::Result<()> {
        self.0.write_all(&v.to_le_bytes())
    }
    fn f(&mut self, v: &[f32]) -> io::Result<()> {
        self.0.write_all(bytemuck::cast_slice(v))
    }
    fn v3(&mut self, v: Vec3) -> io::Result<()> {
        self.f(&v.to_array())
    }
    fn grid<T: Copy>(&mut self, g: &Grid<T>, bytes: &[u8]) -> io::Result<()> {
        self.f(&[g.origin.x, g.origin.y, g.cell, 0.0])?;
        self.u(g.w as u64)?;
        self.u(g.h as u64)?;
        self.0.write_all(bytes)
    }
}

/// Reads straight into the final arrays: an extra copy of the file would cost 60 MB at the launch
/// peak.
struct In<R: Read>(R);
impl<R: Read> In<R> {
    fn u(&mut self) -> io::Result<u64> {
        let mut b = [0; 8];
        self.0.read_exact(&mut b)?;
        Ok(u64::from_le_bytes(b))
    }
    fn n(&mut self) -> io::Result<usize> {
        let n = self.u()?;
        if n > 10_000_000 { Err(bad("implausible length")) } else { Ok(n as usize) }
    }
    fn fs<const N: usize>(&mut self) -> io::Result<[f32; N]> {
        let mut o = [0.0; N];
        self.0.read_exact(bytemuck::cast_slice_mut(&mut o))?;
        Ok(o)
    }
    fn f(&mut self) -> io::Result<f32> {
        Ok(self.fs::<1>()?[0])
    }
    fn v3(&mut self) -> io::Result<Vec3> {
        Ok(Vec3::from_array(self.fs()?))
    }
    fn list<T>(&mut self, f: impl Fn(&mut Self) -> io::Result<T>) -> io::Result<Vec<T>> {
        // The size is known in advance: no slack is left over, as it would be after a vector grows.
        let n = self.n()?;
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(f(self)?);
        }
        Ok(v)
    }
    fn head(&mut self) -> io::Result<(Vec2, f32, usize, usize)> {
        let h = self.fs::<4>()?;
        let (w, n) = (self.n()?, self.n()?);
        if w.saturating_mul(n) > 100_000_000 {
            return Err(bad("implausible grid"));
        }
        Ok((Vec2::new(h[0], h[1]), h[2], w, n))
    }
    fn grid(&mut self) -> io::Result<Grid<f32>> {
        let (origin, cell, w, h) = self.head()?;
        let mut data = vec![0.0f32; w * h];
        self.0.read_exact(bytemuck::cast_slice_mut(&mut data))?;
        Ok(Grid { origin, cell, w, h, data })
    }
}

const PROPS: [PropKind; 21] = {
    use PropKind::*;
    [
        CabinSmall, CabinLarge, Chapel, LampPost, LiftPylon, LiftChair, LiftStation, RockA, RockB, RockC, FallenLog, Stump, FencePost, TrailSign, Bench, WoodPile, FirePit,
        SkiRack, Snowman, Barrel, Bridge,
    ]
};

/// Baked light of a level's moving props: direction to the lamps and illuminance.
pub type Glow = [f32; 4];

pub fn save(w: &World, path: &Path) -> io::Result<()> {
    write(path, stamp(), |o| world(o, w))
}
/// A level's world. The distant mountains are shared by the story and live in a file of their own.
pub fn save_level(w: &World, glow: &[Glow], path: &Path, stamp: u64) -> io::Result<()> {
    write(path, stamp, |o| {
        world(o, w)?;
        o.u(glow.len() as u64)?;
        o.f(bytemuck::cast_slice(glow))
    })
}
pub fn save_far(far: &Grid<f32>, sun: &Grid<f32>, path: &Path, stamp: u64) -> io::Result<()> {
    write(path, stamp, |o| {
        o.grid(far, bytemuck::cast_slice(&far.data))?;
        o.grid(sun, bytemuck::cast_slice(&sun.data))
    })
}

fn write(path: &Path, stamp: u64, body: impl FnOnce(&mut Out<BufWriter<File>>) -> io::Result<()>) -> io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    // Written alongside and renamed: an interrupted write leaves no broken cache. Every write has
    // its own name, because loading and the background spare may build the same level at once.
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let tmp = path.with_extension(format!("tmp{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed)));
    sweep(path);
    let done = fill(&tmp, stamp, body).and_then(|()| std::fs::rename(&tmp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}
fn fill(tmp: &Path, stamp: u64, body: impl FnOnce(&mut Out<BufWriter<File>>) -> io::Result<()>) -> io::Result<()> {
    let mut o = Out(BufWriter::with_capacity(1 << 20, File::create(tmp)?));
    o.u(MAGIC)?;
    o.u(stamp)?;
    body(&mut o)?;
    o.u(MAGIC)?;
    o.0.flush()
}
/// Removes what earlier launches left unfinished. Recent files are left alone: another running copy
/// of the game may be writing them.
fn sweep(path: &Path) {
    let (Some(dir), Some(stem)) = (path.parent(), path.file_stem()) else { return };
    let old = |p: &PathBuf| {
        p.file_stem() == Some(stem)
            && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.starts_with("tmp"))
            && p.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a > Duration::from_secs(600)))
    };
    let Ok(files) = std::fs::read_dir(dir) else { return };
    files.flatten().map(|f| f.path()).filter(old).for_each(|p| _ = std::fs::remove_file(p));
}

fn world<W: Write>(o: &mut Out<W>, w: &World) -> io::Result<()> {
    for g in [&w.near, &w.far, &w.sun_horizon, &w.far_sun_horizon, &w.lamp_map] {
        o.grid(g, bytemuck::cast_slice(&g.data))?;
    }
    let packed: Vec<[u8; 4]> = w.surface.data.iter().map(|s| [s.groomed, s.powder, s.rock, s.sky]).collect();
    o.grid(&w.surface, bytemuck::cast_slice(&packed))?;
    o.u(w.trees.len() as u64)?;
    for t in &w.trees {
        o.f(&[t.pos.x, t.pos.y, t.pos.z, t.yaw, t.height, t.variant as f32, t.snow, t.lamp_dir.x, t.lamp_dir.y, t.lamp_dir.z, t.lamp])?;
    }
    o.u(w.props.len() as u64)?;
    for p in &w.props {
        o.f(&[p.kind as u8 as f32, p.pos.x, p.pos.y, p.pos.z, p.yaw, p.scale, p.lamp_dir.x, p.lamp_dir.y, p.lamp_dir.z, p.lamp])?;
    }
    o.u(w.lamps.len() as u64)?;
    for l in &w.lamps {
        o.v3(l.pos)?;
        o.v3(l.color)?;
        o.f(&[l.intensity, l.on_at])?;
    }
    o.u(w.garlands.len() as u64)?;
    for g in &w.garlands {
        o.v3(g.a)?;
        o.v3(g.b)?;
        o.f(&[g.sag, g.bulbs as f32])?;
    }
    o.u(w.cables.len() as u64)?;
    for c in &w.cables {
        o.v3(c.a)?;
        o.v3(c.b)?;
        o.f(&[c.sag, c.radius])?;
    }
    for list in [&w.smoke, &w.route] {
        o.u(list.len() as u64)?;
        for p in list {
            o.v3(*p)?;
        }
    }
    o.u(w.colliders.len() as u64)?;
    for c in &w.colliders {
        let r: [f32; 8] = match *c {
            Collider::Cylinder { base, radius, height } => [0.0, base.x, base.y, base.z, radius, height, 0.0, 0.0],
            Collider::Box { center, half, yaw } => [1.0, center.x, center.y, center.z, half.x, half.y, half.z, yaw],
            Collider::Sphere { center, radius } => [2.0, center.x, center.y, center.z, radius, 0.0, 0.0, 0.0],
        };
        o.f(&r)?;
    }
    o.u(w.landmarks.len() as u64)?;
    for l in &w.landmarks {
        o.v3(l.pos)?;
        o.f(&[l.radius])?;
        o.u(crate::NAMES.iter().position(|n| *n == l.name).unwrap_or(0) as u64)?;
    }
    o.v3(w.spawn)?;
    o.f(&[w.spawn_yaw])?;
    o.v3(w.finish)?;
    Ok(())
}

fn read<T>(path: &Path, stamp: u64, body: impl FnOnce(&mut In<BufReader<File>>) -> io::Result<T>) -> io::Result<T> {
    let mut i = read_head(path, stamp)?;
    let v = body(&mut i)?;
    if i.u()? != MAGIC {
        return Err(bad("world file is damaged"));
    }
    Ok(v)
}

/// Whether the file is of this version. Only the header is read: loading itself will find a damaged
/// middle.
pub fn current(path: &Path, stamp: u64) -> bool {
    read_head(path, stamp).is_ok()
}
fn read_head(path: &Path, stamp: u64) -> io::Result<In<BufReader<File>>> {
    let mut i = In(BufReader::with_capacity(1 << 18, File::open(path)?));
    if i.u()? != MAGIC || !crate::compat::same(stamp, i.u()?) {
        return Err(bad("different world version"));
    }
    Ok(i)
}

pub fn load(path: &Path) -> io::Result<World> {
    read(path, stamp(), parse)
}
pub fn load_level(path: &Path, stamp: u64) -> io::Result<(World, Vec<Glow>)> {
    read(path, stamp, |i| Ok((parse(i)?, i.list(|i| i.fs::<4>())?)))
}
pub fn load_far(path: &Path, stamp: u64) -> io::Result<(Grid<f32>, Grid<f32>)> {
    read(path, stamp, |i| Ok((i.grid()?, i.grid()?)))
}

fn parse<R: Read>(i: &mut In<R>) -> io::Result<World> {
    let (near, far, sun_horizon, far_sun_horizon, lamp_map) = (i.grid()?, i.grid()?, i.grid()?, i.grid()?, i.grid()?);
    let (origin, cell, w, h) = i.head()?;
    let mut data = Vec::with_capacity(w * h);
    let mut row = vec![0u8; w * 4];
    for _ in 0..h {
        i.0.read_exact(&mut row)?;
        data.extend(row.as_chunks::<4>().0.iter().map(|s| Surface { groomed: s[0], powder: s[1], rock: s[2], sky: s[3] }));
    }
    let surface = Grid { origin, cell, w, h, data };
    let trees = i.list(|i| {
        let v = i.fs::<11>()?;
        Ok(TreeInstance { pos: Vec3::new(v[0], v[1], v[2]), yaw: v[3], height: v[4], variant: v[5] as u8, snow: v[6], lamp_dir: Vec3::new(v[7], v[8], v[9]), lamp: v[10] })
    })?;
    let props = i.list(|i| {
        let v = i.fs::<10>()?;
        let kind = *PROPS.get(v[0] as usize).ok_or(bad("unknown prop"))?;
        Ok(PropInstance { kind, pos: Vec3::new(v[1], v[2], v[3]), yaw: v[4], scale: v[5], lamp_dir: Vec3::new(v[6], v[7], v[8]), lamp: v[9] })
    })?;
    let lamps = i.list(|i| Ok(Lamp { pos: i.v3()?, color: i.v3()?, intensity: i.f()?, on_at: i.f()? }))?;
    let garlands = i.list(|i| Ok(Garland { a: i.v3()?, b: i.v3()?, sag: i.f()?, bulbs: i.f()? as u16 }))?;
    let cables = i.list(|i| Ok(Cable { a: i.v3()?, b: i.v3()?, sag: i.f()?, radius: i.f()? }))?;
    let (smoke, route) = (i.list(|i| i.v3())?, i.list(|i| i.v3())?);
    let colliders = i.list(|i| {
        let v = i.fs::<8>()?;
        let p = Vec3::new(v[1], v[2], v[3]);
        Ok(match v[0] as u8 {
            0 => Collider::Cylinder { base: p, radius: v[4], height: v[5] },
            1 => Collider::Box { center: p, half: Vec3::new(v[4], v[5], v[6]), yaw: v[7] },
            2 => Collider::Sphere { center: p, radius: v[4] },
            _ => return Err(bad("unknown collider")),
        })
    })?;
    let landmarks = i.list(|i| {
        let (pos, radius) = (i.v3()?, i.f()?);
        Ok(Landmark { pos, radius, name: *crate::NAMES.get(i.u()? as usize).ok_or(bad("unknown place"))? })
    })?;
    let (spawn, spawn_yaw, finish) = (i.v3()?, i.f()?, i.v3()?);
    Ok(World {
        near, surface, far, sun_horizon, far_sun_horizon, lamp_map, trees, props, lamps, garlands, cables, smoke, colliders, route, landmarks, spawn, spawn_yaw, finish,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The number for `compat::TWINS`.
    #[test]
    fn stamp_is_shown() {
        println!("fingerprint {:#018x}", stamp());
    }

    /// Builds everything again and compares it with the existing cache: this is how a pair for
    /// `compat::TWINS` is checked.
    #[test]
    #[ignore = "builds every world, takes minutes"]
    fn twins() {
        let old = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cache");
        let new = std::env::temp_dir().join("luch-test-twins");
        let _ = std::fs::remove_dir_all(&new);
        for l in core3d::level::LEVELS {
            drop(crate::load_level(&new, l.id));
        }
        for f in std::fs::read_dir(&new).unwrap().flatten() {
            let (a, b) = (std::fs::read(f.path()).unwrap(), std::fs::read(old.join(f.file_name())).unwrap());
            // Only the fingerprint itself may differ: the eight bytes after the tag.
            assert!(a[..8] == b[..8] && a[16..] == b[16..], "{:?} came out different", f.file_name());
            println!("{:?}: same world, previous fingerprint {:#018x}", f.file_name(), u64::from_le_bytes(b[8..16].try_into().unwrap()));
        }
        let _ = std::fs::remove_dir_all(&new);
    }

    #[test]
    fn parallel_writers_leave_a_whole_file() {
        let dir = std::env::temp_dir().join("luch-test-cache");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("story-far.bin");
        assert!(!current(&path, stamp()));
        let stale = dir.join("story-far.tmp1");
        std::fs::write(&stale, b"half").unwrap();
        File::options().write(true).open(&stale).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(3600)).unwrap();
        let g = Grid::filled(Vec2::ZERO, 1.0, 700, 700, 3.5f32);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| (0..5).for_each(|_| save_far(&g, &g, &path, stamp()).unwrap()));
            }
        });
        assert!(current(&path, stamp()));
        assert!(load_far(&path, stamp()).unwrap().1.data == g.data);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no leftovers, old or our own");
        std::fs::write(&path, b"other version of the world").unwrap();
        assert!(!current(&path, stamp()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
