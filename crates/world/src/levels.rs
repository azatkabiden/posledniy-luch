//! Levels with their own generator, each in its own module. Sections of the shared mountain are built by `story`,
//! the open mountain by `generate`.
//!
//! A new level is a row in the `core3d::level::LEVELS` table, a module here (`mod night;`, file `levels/night.rs`) and
//! a row in `OWN`. What such mountains share (axis, profile, jumps, gates, light, assembly) is in `levels/course.rs`;
//! for an example see `levels/glacier.rs`. Such a level has its own cache file and its own fingerprint, so it does not
//! invalidate the other worlds: neither this list nor the level modules are part of the shared fingerprint.
mod course;
mod glacier;
mod park;
mod pass;
mod torchlight;

use crate::{Jump, cache, story};
use core3d::level::{Level, LevelData, LevelId};
use core3d::scene::World;
use std::path::{Path, PathBuf};

pub struct Own {
    pub id: LevelId,
    /// The sources this world depends on: `&[include_str!("levels/night.rs")]`. The shared parts of the generator are
    /// already counted.
    pub sources: &'static [&'static str],
    /// Builds everything: the world with baked light and the props. The distant mountains are already lowered under
    /// the near terrain (`sink`).
    pub build: fn() -> Level,
    /// Props and events made again from a finished world: they are not in the cache, so texts and events can be edited
    /// without rebuilding the mountain. Lamp light on moving props and pines is filled in automatically if their number
    /// and order are the same.
    pub data: fn(&World) -> LevelData,
    /// Jumps from a finished world.
    pub jumps: fn(&World) -> Vec<Jump>,
}

pub const OWN: &[Own] = &[
    Own {
        id: LevelId::Glacier,
        sources: &[include_str!("levels/course.rs"), include_str!("levels/glacier.rs"), include_str!("../../core/src/ice.rs")],
        build: glacier::build,
        data: glacier::data,
        jumps: glacier::jumps,
    },
    Own { id: LevelId::Pass, sources: &[include_str!("levels/course.rs"), include_str!("levels/pass.rs")], build: pass::build, data: pass::data, jumps: pass::jumps },
    Own { id: LevelId::Park, sources: &[include_str!("levels/course.rs"), include_str!("levels/park.rs")], build: park::build, data: park::data, jumps: park::jumps },
    Own {
        id: LevelId::Torchlight,
        sources: &[include_str!("levels/course.rs"), include_str!("levels/torchlight.rs")],
        build: torchlight::build,
        data: torchlight::data,
        jumps: torchlight::jumps,
    },
];

pub fn find(id: LevelId) -> Option<&'static Own> {
    OWN.iter().find(|o| o.id == id)
}

impl Own {
    fn files(&self, dir: &Path) -> [PathBuf; 2] {
        let key = self.id.info().key;
        [dir.join(format!("{key}-far.bin")), dir.join(format!("{key}.bin"))]
    }
    fn stamp(&self) -> u64 {
        cache::with(self.sources)
    }
    pub fn cached(&self, dir: &Path) -> bool {
        self.files(dir).iter().all(|p| cache::current(p, self.stamp()))
    }
    pub fn load(&self, dir: &Path) -> Level {
        let ([wide, own], stamp) = (self.files(dir), self.stamp());
        if let (Ok(far), Ok((w, glow))) = (cache::load_far(&wide, stamp), cache::load_level(&own, stamp)) {
            let data = (self.data)(&w);
            if let Some(level) = story::relight(w, data, &glow, far) {
                return level;
            }
        }
        let level = (self.build)();
        if let Err(e) = cache::save_far(&level.world.far, &level.world.far_sun_horizon, &wide, stamp) {
            eprintln!("world: cache not written ({}): {e}", wide.display());
        }
        story::keep(level, &own, stamp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core3d::{
        glam::{Vec2, Vec3},
        grid::Grid,
        level::{LEVELS, StageInstance, StageProp},
        scene::Surface,
    };
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    /// Otherwise a new row in the table would silently open someone else's mountain.
    #[test]
    fn every_level_has_a_generator() {
        // The Long Way Down is put together from other levels' sections and has no world of its
        // own.
        for l in LEVELS.iter().filter(|l| !l.id.is_trip()) {
            let ways = [l.id == LevelId::Free, story::on_mountain(l.id), find(l.id).is_some()];
            assert_eq!(ways.iter().filter(|w| **w).count(), 1, "{:?}: generators {ways:?}", l.id);
        }
    }

    static BUILT: AtomicU32 = AtomicU32::new(0);
    fn data(w: &World) -> LevelData {
        let stage = vec![StageInstance { kind: StageProp::Gate, pos: w.spawn, yaw: 0.0, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 }];
        LevelData { id: LevelId::Free, stage, ..Default::default() }
    }
    fn build() -> Level {
        BUILT.fetch_add(1, Relaxed);
        let g = |v: f32| Grid::filled(Vec2::ZERO, 1.0, 8, 8, v);
        let (spawn, finish) = (Vec3::new(1.0, 5.0, 1.0), Vec3::new(1.0, 2.0, 7.0));
        let world = World {
            near: g(5.0), far: g(4.0), sun_horizon: g(0.0), far_sun_horizon: g(0.1), lamp_map: g(0.0), surface: Grid::filled(Vec2::ZERO, 1.0, 8, 8, Surface { groomed: 1, powder: 2, rock: 3, sky: 4 }),
            trees: vec![], props: vec![], lamps: vec![], garlands: vec![], cables: vec![], smoke: vec![], colliders: vec![], landmarks: vec![], route: vec![spawn, finish], spawn, spawn_yaw: 0.0, finish,
        };
        let mut data = data(&world);
        (data.stage[0].lamp_dir, data.stage[0].lamp) = (Vec3::X, 0.75);
        Level { world, data }
    }

    #[test]
    fn own_level_keeps_its_own_cache() {
        let dir = std::env::temp_dir().join("luch-test-own");
        let _ = std::fs::remove_dir_all(&dir);
        let own = Own { id: LevelId::Free, sources: &["first version"], build, data, jumps: |_| vec![] };
        assert!(!own.cached(&dir));
        for turn in 0..2 {
            let l = own.load(&dir);
            assert_eq!((BUILT.load(Relaxed), l.world.far.data[0], l.world.far_sun_horizon.data[0]), (1, 4.0, 0.1), "pass {turn}");
            assert_eq!((l.data.stage[0].lamp_dir, l.data.stage[0].lamp), (Vec3::X, 0.75), "lamp light survived the cache");
        }
        assert!(own.cached(&dir) && dir.join("free.bin").exists());
        // Editing the module invalidates only this level.
        let next = Own { sources: &["second version"], ..own };
        assert!(!next.cached(&dir));
        next.load(&dir);
        assert_eq!(BUILT.load(Relaxed), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
