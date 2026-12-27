//! The progress file: writing, reading, damage.
use core3d::daily::{Daily, Day};
use core3d::level::{Character, LevelId, STORY};
use core3d::outfits::{Need, OUTFITS};
use core3d::ride::Mode;
use quest::journal::ENTRIES;
use quest::{Progress, Record, Report};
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

    // A damaged line does not erase the rest, and garbage in place of the file gives a clean sheet.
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

fn report(level: LevelId, character: Character, mode: Mode, time: f32, lights: u8) -> Report {
    Report { level, character, mode, time, lights, lights_total: 12, goals: Default::default(), today: None, falls: 0, returns: 0, air: 0.0, rail: 0.0, combo: 0, best_time: None, pace: None, fresh: Default::default() }
}

#[test]
fn old_file_loses_nothing() {
    let p = path("old");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, "luch-progress 1\ncharacter skier\nsummit time=91.250 lights=9 goals=5\nbear-forest time=0.000 lights=3 goals=0\n").unwrap();
    let a = Progress::load(&p);
    a.save(&p).unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "luch-progress 2\ncharacter skier\nsummit time=91.250 lights=9 goals=5\nbear-forest time=0.000 lights=3 goals=0\n");
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

#[test]
fn unknown_keys_survive() {
    let p = path("new");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    // A file from the future: a foreign version, level, field, rider and a whole line.
    let text = "luch-progress 7\ncharacter skier\nsummit time=80.000 lights=4 goals=1 medal=gold\nrecord summit skier time=80.000 lights=4 wind=3\nfind thermos\nfind red-kite\noutfit skier yellow-parka\n\
                moonwalk time=50.000 lights=1 goals=0\nrecord moonwalk skier time=50.000 lights=1\noutfit sledger blue\nghost summit 1,2,3\n";
    std::fs::write(&p, text).unwrap();
    let mut a = Progress::load(&p);
    assert_eq!(a.record_of(LevelId::Summit, Character::Skier), Record { time: Some(80.0), lights: 4, ..Default::default() });
    assert_eq!(a.record_of(LevelId::Summit, Character::Snowboarder), Record::default());
    assert_eq!(a.found().collect::<Vec<_>>(), ["thermos", "red-kite"]);
    assert_eq!((a.outfit(Character::Skier), a.outfit(Character::Snowboarder)), (Some("yellow-parka"), None));
    a.save(&p).unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), text);

    assert!(!a.find("thermos") && a.find("letter-1"));
    a.wear(Character::Skier, None);
    a.save(&p).unwrap();
    let b = Progress::load(&p);
    assert!(b == a && b.has_found("letter-1") && b.outfit(Character::Skier).is_none());
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

#[test]
fn records_are_per_hero_and_zen_only_opens_the_way() {
    let (board, ski) = (Character::Snowboarder, Character::Skier);
    let mut a = Progress::default();
    assert!(!a.record(&mut report(LevelId::Summit, board, Mode::Zen, 10.0, 12)));
    assert!(a.is_open(LevelId::BearForest) && a.best(LevelId::Summit).time.is_none() && a.best(LevelId::Summit).lights == 0);
    assert!(a.record(&mut report(LevelId::Summit, board, Mode::Usual, 90.0, 5)));
    // The skier is here for the first time: there is nothing to compare with but the shared best. After that
    // they have a tally of their own.
    let mut slow = report(LevelId::Summit, ski, Mode::Usual, 95.0, 7);
    assert!(!a.record(&mut slow) && slow.best_time == Some(90.0) && slow.pace == Some(5.0));
    assert_eq!(a.record_of(LevelId::Summit, board), Record { time: Some(90.0), lights: 5, ..Default::default() });
    assert_eq!(a.record_of(LevelId::Summit, ski), Record { time: Some(95.0), lights: 7, ..Default::default() });
    let mut own = report(LevelId::Summit, ski, Mode::Usual, 93.0, 1);
    assert!(a.record(&mut own) && own.best_time == Some(93.0) && own.pace == Some(-2.0) && a.best(LevelId::Summit).time == Some(90.0));
    // A later level is finished: everything before it is open, even if the lines about it are gone.
    let mut b = Progress::default();
    b.record(&mut report(LevelId::Avalanche, board, Mode::Usual, 90.0, 5));
    assert!(b.is_open(LevelId::BearForest) && b.current() == LevelId::Pass && !b.is_open(LevelId::Village));
}

/// A first-version file as players have it: the shared record is intact, and "Continue" leads to where the
/// goals are closest.
#[test]
fn finished_story_leads_to_what_is_left() {
    let p = path("left");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let text = "luch-progress 1\ncharacter skier\nsummit time=137.330 lights=4 goals=6\nglacier time=141.000 lights=5 goals=1\nbear-forest time=117.843 lights=8 goals=0\navalanche time=97.690 lights=6 goals=2\npass time=126.400 lights=9 goals=1\n\
                sawmill time=130.365 lights=14 goals=3\nvillage time=114.319 lights=8 goals=4\n";
    std::fs::write(&p, text).unwrap();
    let mut a = Progress::load(&p);
    assert_eq!(a.current(), LevelId::Torchlight, "the torchlight descent appeared later and invites first");
    assert_eq!(a.rival(LevelId::Village, Character::Snowboarder), Some(114.319));
    a.save(&p).unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), text.replace("progress 1", "progress 2"));
    a.record(&mut report(LevelId::Torchlight, Character::Skier, Mode::Usual, 150.0, 0));
    assert_eq!(a.current(), LevelId::Sawmill, "one goal is left");

    let all = |level: LevelId| {
        let mut r = report(level, Character::Skier, Mode::Usual, 200.0, 1);
        level.info().goals.iter().for_each(|g| r.goals.push(quest::Aim { goal: *g, have: 1.0, of: 1.0, done: true }));
        r
    };
    STORY.iter().for_each(|l| assert!(!a.record(&mut all(*l)), "the old shared record is better"));
    assert_eq!(a.current(), LevelId::Summit, "the goals are done, the journal is still empty");
    ENTRIES.iter().filter(|e| e.level() == Some(LevelId::Summit)).for_each(|e| assert!(a.find(e.key)));
    assert_eq!(a.current(), LevelId::Glacier);
    ENTRIES.iter().for_each(|e| _ = a.find(e.key));
    assert_eq!(a.current(), LevelId::Free);
    assert!(quest::Page::ALL.iter().all(|p| a.unseen(*p) == 0 && a.page(*p).count() >= 8));
    a.save(&p).unwrap();
    assert_eq!(Progress::load(&p), a);
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

#[test]
fn free_ride_keeps_its_own_records() {
    let p = path("free");
    let ride = |time, air, rail, combo| Report { air, rail, combo, ..report(LevelId::Free, Character::Skier, Mode::Usual, time, 0) };
    let mut a = Progress::default();
    let mut r = ride(300.0, 2.0, 0.0, 3);
    assert!(a.record(&mut r) && r.pace.is_none() && !a.best(LevelId::Free).done);
    let mut r = ride(320.0, 1.5, 24.0, 4);
    assert!(!a.record(&mut r) && r.pace == Some(20.0) && !r.fresh.air && r.fresh.rail && r.fresh.combo);
    a.save(&p).unwrap();
    assert!(std::fs::read_to_string(&p).unwrap().contains("record free skier time=300.000 lights=0 air=2.00 rail=24.00 combo=4\n"));
    let b = Progress::load(&p);
    assert!(b == a && b.record_of(LevelId::Free, Character::Snowboarder) == Record::default());
    // Zen writes no records.
    assert!(!a.record(&mut Report { mode: Mode::Zen, ..ride(10.0, 9.0, 9.0, 9) }) && a == b);
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

/// The glacier was inserted in the middle of the story: old saves go on as before, and a newcomer is offered
/// it in order.
#[test]
fn a_level_in_the_middle_locks_nobody() {
    let mut a = Progress::default();
    a.record(&mut report(LevelId::Summit, Character::Snowboarder, Mode::Usual, 90.0, 5));
    assert!(a.is_open(LevelId::Glacier) && a.is_open(LevelId::BearForest) && a.current() == LevelId::Glacier);
    a.record(&mut report(LevelId::Glacier, Character::Snowboarder, Mode::Usual, 120.0, 5));
    assert_eq!(a.current(), LevelId::BearForest);
    // A save from the previous build: the forest is finished, not a word about the glacier.
    let mut old = Progress::default();
    old.record(&mut report(LevelId::Summit, Character::Skier, Mode::Usual, 90.0, 5));
    old.record(&mut report(LevelId::BearForest, Character::Skier, Mode::Usual, 90.0, 5));
    assert!(old.current() == LevelId::Avalanche && old.is_open(LevelId::Glacier) && !old.is_open(LevelId::Sawmill));
    // The story was finished before the glacier appeared: we invite to it.
    [LevelId::Avalanche, LevelId::Sawmill, LevelId::Village].iter().for_each(|l| _ = old.record(&mut report(*l, Character::Skier, Mode::Usual, 90.0, 5)));
    assert_eq!(old.current(), LevelId::Torchlight, "first onwards, then to the skipped one");
    old.record(&mut report(LevelId::Torchlight, Character::Skier, Mode::Usual, 150.0, 0));
    assert_eq!(old.current(), LevelId::Glacier);
    // The same with the pass: the avalanche opens the sawmill by itself, and the pass waits for its turn.
    old.record(&mut report(LevelId::Glacier, Character::Skier, Mode::Usual, 90.0, 5));
    assert!(old.current() == LevelId::Pass && old.is_open(LevelId::Pass) && !old.best(LevelId::Pass).done);
    let mut old = Progress::default();
    [LevelId::Summit, LevelId::Glacier, LevelId::BearForest, LevelId::Avalanche].iter().for_each(|l| _ = old.record(&mut report(*l, Character::Skier, Mode::Usual, 90.0, 5)));
    assert!(old.is_open(LevelId::Pass) && old.is_open(LevelId::Sawmill) && !old.is_open(LevelId::Village));
}

/// Outfits are worked out from what has already been found: an old file opens them at once, without a
/// separate line.
#[test]
fn outfits_open_by_finds_and_goals() {
    let p = Progress::default();
    assert_eq!((p.closet(), p.dressed(Character::Skier)), (1, 0));
    for (i, o) in OUTFITS.iter().enumerate() {
        let (have, of) = p.toward(o.need);
        assert!(have <= of && p.has_outfit(i) == (i == 0), "{}", o.key);
        // Any outfit can be reached, and it does not take finding everything.
        let all = |page| ENTRIES.iter().filter(|e| e.page == page).count();
        match o.need {
            Need::Places(n) => assert!((n as usize) < all(quest::Page::Places)),
            Need::Tricks(n) => assert!((n as usize) < all(quest::Page::Tricks)),
            Need::Goals(n) => assert!((n as usize) < core3d::level::LEVELS.iter().map(|l| l.goals.len()).sum()),
            Need::Campfire => assert!(ENTRIES.iter().any(|e| e.key == "meet-campfire")),
            Need::Nothing => {}
        }
    }
    let file = path("outfits");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "luch-progress 1\nsummit time=91.250 lights=9 goals=5\nbear-forest time=120.5 lights=3 goals=2\nfind meet-campfire\noutfit skier embers\noutfit snowboarder yellow-parka\n").unwrap();
    let a = Progress::load(&file);
    assert_eq!(a.closet(), 1 | 1 << 1 | 1 << 5);
    assert_eq!((a.dressed(Character::Skier), a.dressed(Character::Snowboarder)), (5, 0));
    assert_eq!(a.outfit(Character::Snowboarder), Some("yellow-parka"), "an unknown outfit stays in the file");
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn broken_off_trip_is_kept_for_each_rider() {
    let path = std::env::temp_dir().join("luch-test-trip.txt");
    let mut p = Progress::default();
    let c = quest::Carry { time: 251.5, lights: 9, lights_total: 22, falls: 1, returns: 2, air: 1.75, rail: 12.0, combo: 3 };
    p.set_trip(Character::Skier, Some((LevelId::Avalanche, c)));
    p.save(&path).unwrap();
    let mut q = Progress::load(&path);
    assert_eq!((q.trip(Character::Skier), q.trip(Character::Snowboarder)), (Some((LevelId::Avalanche, c)), None));
    q.set_trip(Character::Skier, None);
    q.save(&path).unwrap();
    assert!(!std::fs::read_to_string(&path).unwrap().contains("trip"));
    // A section this build does not know stays in the file.
    std::fs::write(&path, "luch-progress 2\ntrip ski moon time=5\n").unwrap();
    Progress::load(&path).save(&path).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("trip ski moon time=5"));
    let _ = std::fs::remove_file(path);
}

/// A finished day remembers its level and sky, earlier files are read, and a line from a newer version waits
/// for it.
#[test]
fn ridden_days() {
    let p = path("days");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let day = |s: &str| Day::parse(s).unwrap();
    std::fs::write(&p, "luch-progress 2\ncharacter board\nsummit time=80.000 lights=4 goals=1\n").unwrap();
    let mut a = Progress::load(&p);
    let d = a.daily(day("2026-12-24"));
    assert!(!a.has_ridden(d.day) && a.is_open(d.level) && !d.conditions().is_night());
    a.ridden(&d);
    a.ridden(&d);
    a.save(&p).unwrap();
    // The whole mountain and the night have opened: other days could change, this one does not.
    STORY.iter().for_each(|id| _ = a.record(&mut report(*id, Character::Skier, Mode::Zen, 90.0, 1)));
    assert_eq!((a.daily(d.day), a.has_ridden(d.day)), (d, true));
    let line = format!("day 2026-12-24 {} {}\n", d.level.info().key, d.sky.key);
    let text = std::fs::read_to_string(&p).unwrap();
    assert_eq!(text.matches(&line).count(), 1);
    let odd = "day 2027-01-02 moon-base own\nday 2027-01-03 summit green-rain\nday 2027-02-30 summit own\nday\n";
    std::fs::write(&p, format!("{text}{odd}")).unwrap();
    let b = Progress::load(&p);
    assert!(b.has_ridden(d.day) && !b.has_ridden(day("2027-01-02")) && !b.has_ridden(day("2027-01-03")));
    b.save(&p).unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), format!("{text}{odd}"));
    // Ten years without a gap fit into the file.
    let mut c = b.clone();
    (0..3650).for_each(|i| c.ridden(&Daily::of(Day(i), LevelId::Summit, d.sky)));
    c.save(&p).unwrap();
    let c = Progress::load(&p);
    assert!((0..3650).all(|i| c.has_ridden(Day(i))) && c.has_ridden(d.day));
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

/// A hero from a newer version and a new field of an interrupted trip wait in the file like everything unknown.
#[test]
fn unknown_hero_and_trip_field_survive() {
    let p = path("hero");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let text = "luch-progress 7\ncharacter sledger\ntrip skier bear-forest time=200.000 lights=3 of=12 falls=1 returns=0 air=1.00 rail=2.00 combo=2 owls=4\n";
    std::fs::write(&p, text).unwrap();
    let mut a = Progress::load(&p);
    assert_eq!(a.character, Character::default());
    a.save(&p).unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), text);
    // The trip is over: its tail goes with it.
    a.set_trip(Character::Skier, None);
    a.save(&p).unwrap();
    assert!(!std::fs::read_to_string(&p).unwrap().contains("owls"));
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}

/// The file exists but cannot be read (foreign rights, disk failure): the game starts clean and the old progress stays nearby.
#[cfg(unix)]
#[test]
fn unreadable_file_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let p = path("locked");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, "luch-progress 2\ncharacter skier\nsummit time=90.000 lights=4 goals=1\n").unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0)).unwrap();
    let a = Progress::load(&p);
    assert_eq!(a, Progress::default());
    a.save(&p).unwrap();
    let kept = p.with_extension("old");
    std::fs::set_permissions(&kept, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(Progress::load(&kept).best(LevelId::Summit).done);
    std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
}
