//! Файл прогресса: запись, чтение, порча.
use core3d::level::{Character, LevelId, STORY};
use quest::Progress;
use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("luch-quest-{}-{name}", std::process::id())).join("progress.txt")
}

#[test]
fn survives_round_trip_and_garbage() {
    let p = path("trip");
    let text = "luch-progress 1\ncharacter skier\nsummit time=91.250 lights=9 goals=5\nbear-forest time=120.5 lights=3 goals=0\n";
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    let a = Progress::load(&p);
    assert_eq!(a.character, Character::Skier);
    assert_eq!(a.best(LevelId::Summit).time, Some(91.25));
    assert_eq!(a.current(), LevelId::Avalanche);
    a.save(&p).unwrap();
    assert_eq!(Progress::load(&p), a);
    assert!(!p.with_extension("tmp").exists());

    // Испорченная строка не стирает остальное, мусор вместо файла даёт чистый лист.
    std::fs::write(&p, "summit time=nan lights=999 goals=x\n\u{0}\u{1}\navalanche time=80 lights=4 goals=1\nbear-fo").unwrap();
    let b = Progress::load(&p);
    assert!(b.is_open(LevelId::Sawmill) && !b.is_open(LevelId::Village));
    assert_eq!(b.best(LevelId::Summit).time, None);
    std::fs::write(&p, [0xffu8, 0xfe, 0, 1, 2, 0xc3]).unwrap();
    assert_eq!(Progress::load(&p), Progress::default());
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    let c = Progress::load(&p);
    assert_eq!(c, Progress::default());
    assert!(c.is_open(LevelId::Free) && c.is_open(LevelId::Summit));
    assert!(STORY[1..].iter().all(|l| !c.is_open(*l)));
}
