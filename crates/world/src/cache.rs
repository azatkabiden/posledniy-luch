//! Бинарный кеш мира. Ключ это версия формата плюс отпечаток исходников генератора,
//! поэтому после правки рельефа старый файл сам становится недействительным.
use core3d::grid::Grid;
use core3d::scene::*;
use glam::{Vec2, Vec3};
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::Path;

const MAGIC: u64 = 0x314c_524f_575f_4c55;
const VERSION: u64 = 1;

const SOURCES: &[&str] = &[
    include_str!("lib.rs"), include_str!("curve.rs"), include_str!("layout.rs"), include_str!("relief.rs"), include_str!("far.rs"), include_str!("scatter.rs"),
    include_str!("bake.rs"), include_str!("dims.rs"), include_str!("cache.rs"),
    include_str!("../../core/src/noise.rs"), include_str!("../../core/src/scene.rs"), include_str!("../../core/src/grid.rs"),
];

fn stamp() -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325 ^ VERSION;
    for s in SOURCES {
        for b in s.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    h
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

struct In<'a>(&'a [u8]);
impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        if self.0.len() < n {
            return Err(bad("файл мира обрезан"));
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn n(&mut self) -> io::Result<usize> {
        let n = self.u()?;
        if n > 100_000_000 { Err(bad("неправдоподобная длина")) } else { Ok(n as usize) }
    }
    fn fs<const N: usize>(&mut self) -> io::Result<[f32; N]> {
        let mut o = [0.0; N];
        bytemuck::cast_slice_mut(&mut o).copy_from_slice(self.take(N * 4)?);
        Ok(o)
    }
    fn f(&mut self) -> io::Result<f32> {
        Ok(self.fs::<1>()?[0])
    }
    fn v3(&mut self) -> io::Result<Vec3> {
        Ok(Vec3::from_array(self.fs()?))
    }
    fn list<T>(&mut self, f: impl Fn(&mut Self) -> io::Result<T>) -> io::Result<Vec<T>> {
        (0..self.n()?).map(|_| f(self)).collect()
    }
    fn head(&mut self) -> io::Result<(Vec2, f32, usize, usize)> {
        let h = self.fs::<4>()?;
        Ok((Vec2::new(h[0], h[1]), h[2], self.n()?, self.n()?))
    }
    fn grid(&mut self) -> io::Result<Grid<f32>> {
        let (origin, cell, w, h) = self.head()?;
        let mut data = vec![0.0f32; w * h];
        bytemuck::cast_slice_mut(&mut data).copy_from_slice(self.take(w * h * 4)?);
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

pub fn save(w: &World, path: &Path) -> io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    // Пишем рядом и переименовываем: прерванная запись не оставит битый кеш.
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let mut o = Out(BufWriter::with_capacity(1 << 20, File::create(&tmp)?));
    o.u(MAGIC)?;
    o.u(stamp())?;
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
    o.u(MAGIC)?;
    o.0.flush()?;
    drop(o);
    std::fs::rename(&tmp, path)
}

pub fn load(path: &Path) -> io::Result<World> {
    let mut bytes = vec![];
    File::open(path)?.read_to_end(&mut bytes)?;
    let mut i = In(&bytes);
    if i.u()? != MAGIC || i.u()? != stamp() {
        return Err(bad("другая версия мира"));
    }
    let (near, far, sun_horizon, far_sun_horizon, lamp_map) = (i.grid()?, i.grid()?, i.grid()?, i.grid()?, i.grid()?);
    let (origin, cell, w, h) = i.head()?;
    let data = i.take(w * h * 4)?.chunks_exact(4).map(|s| Surface { groomed: s[0], powder: s[1], rock: s[2], sky: s[3] }).collect();
    let surface = Grid { origin, cell, w, h, data };
    let trees = i.list(|i| {
        let v = i.fs::<11>()?;
        Ok(TreeInstance { pos: Vec3::new(v[0], v[1], v[2]), yaw: v[3], height: v[4], variant: v[5] as u8, snow: v[6], lamp_dir: Vec3::new(v[7], v[8], v[9]), lamp: v[10] })
    })?;
    let props = i.list(|i| {
        let v = i.fs::<10>()?;
        let kind = *PROPS.get(v[0] as usize).ok_or(bad("неизвестный предмет"))?;
        Ok(PropInstance { kind, pos: Vec3::new(v[1], v[2], v[3]), yaw: v[4], scale: v[5], lamp_dir: Vec3::new(v[6], v[7], v[8]), lamp: v[9] })
    })?;
    let lamps = i.list(|i| Ok(Lamp { pos: i.v3()?, color: i.v3()?, intensity: i.f()?, on_at: i.f()? }))?;
    let garlands = i.list(|i| Ok(Garland { a: i.v3()?, b: i.v3()?, sag: i.f()?, bulbs: i.f()? as u16 }))?;
    let cables = i.list(|i| Ok(Cable { a: i.v3()?, b: i.v3()?, sag: i.f()?, radius: i.f()? }))?;
    let (smoke, route) = (i.list(In::v3)?, i.list(In::v3)?);
    let colliders = i.list(|i| {
        let v = i.fs::<8>()?;
        let p = Vec3::new(v[1], v[2], v[3]);
        Ok(match v[0] as u8 {
            0 => Collider::Cylinder { base: p, radius: v[4], height: v[5] },
            1 => Collider::Box { center: p, half: Vec3::new(v[4], v[5], v[6]), yaw: v[7] },
            2 => Collider::Sphere { center: p, radius: v[4] },
            _ => return Err(bad("неизвестный коллайдер")),
        })
    })?;
    let landmarks = i.list(|i| {
        let (pos, radius) = (i.v3()?, i.f()?);
        Ok(Landmark { pos, radius, name: crate::NAMES.get(i.u()? as usize).ok_or(bad("неизвестное место"))? })
    })?;
    let (spawn, spawn_yaw, finish) = (i.v3()?, i.f()?, i.v3()?);
    if i.u()? != MAGIC {
        return Err(bad("файл мира повреждён"));
    }
    Ok(World {
        near, surface, far, sun_horizon, far_sun_horizon, lamp_map, trees, props, lamps, garlands, cables, smoke, colliders, route, landmarks, spawn, spawn_yaw, finish,
    })
}
