//! Уровни со своим генератором, каждый в своём модуле. Участки одной горы строит `story`, вольную гору `generate`.
//!
//! Новый уровень: строка в таблице `core3d::level::LEVELS`, модуль здесь (`mod night;`, файл `levels/night.rs`) и строка
//! в `OWN`. Общая часть таких гор (ось, профиль, трамплины, ворота, свет, сборка) в `levels/course.rs`, образец `levels/glacier.rs`. У такого уровня свой файл кеша и свой отпечаток, поэтому миры остальных он не сбрасывает: ни этот список,
//! ни модули уровней в общий отпечаток не входят.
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
    /// Исходники, от которых зависит этот мир: `&[include_str!("levels/night.rs")]`. Общие части генератора уже учтены.
    pub sources: &'static [&'static str],
    /// Построить целиком: мир с запечённым светом и предметы. Дальние горы уже опущены под ближний рельеф (`sink`).
    pub build: fn() -> Level,
    /// Предметы и события заново по готовому миру: в кеше их нет, поэтому тексты и события правят, не пересобирая гору.
    /// Свет ламп на подвижных предметах и соснах подставится сам, если их столько же и в том же порядке.
    pub data: fn(&World) -> LevelData,
    /// Трамплины по готовому миру.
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
            eprintln!("world: кеш не записан ({}): {e}", wide.display());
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

    /// Иначе новая строка таблицы молча открыла бы чужую гору.
    #[test]
    fn every_level_has_a_generator() {
        // Долгий спуск сложен из чужих участков, своего мира у него нет.
        for l in LEVELS.iter().filter(|l| !l.id.is_trip()) {
            let ways = [l.id == LevelId::Free, story::on_mountain(l.id), find(l.id).is_some()];
            assert_eq!(ways.iter().filter(|w| **w).count(), 1, "{:?}: генераторов {ways:?}", l.id);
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
        let own = Own { id: LevelId::Free, sources: &["первая версия"], build, data, jumps: |_| vec![] };
        assert!(!own.cached(&dir));
        for turn in 0..2 {
            let l = own.load(&dir);
            assert_eq!((BUILT.load(Relaxed), l.world.far.data[0], l.world.far_sun_horizon.data[0]), (1, 4.0, 0.1), "проход {turn}");
            assert_eq!((l.data.stage[0].lamp_dir, l.data.stage[0].lamp), (Vec3::X, 0.75), "свет ламп пережил кеш");
        }
        assert!(own.cached(&dir) && dir.join("free.bin").exists());
        // Правка модуля сбрасывает только этот уровень.
        let next = Own { sources: &["вторая версия"], ..own };
        assert!(!next.cached(&dir));
        next.load(&dir);
        assert_eq!(BUILT.load(Relaxed), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
