//! Parsing the command line.
use core3d::{
    both,
    daily::Day,
    lang::{Lang, Text, t},
    level::{Character, LEVELS, LevelId, STORY},
    outfits::{OUTFITS, Outfit},
    ride::{self, Conditions, MODES, Weather},
};
use std::path::PathBuf;

/// A point of the run: a share of the route or the second at which the autopilot is there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At {
    Progress(f32),
    Seconds(f32),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Mode {
    Play,
    Shot { out: PathBuf, at: At, ui: Option<ui::Screen> },
    /// `ui`: with the whole game around it, with captions, the chase and its camera.
    Film { dir: PathBuf, from: At, to: At, fps: f32, ui: bool },
    /// `all`: every level in turn, `seconds` for each. `check`: the same but shorter, and with an error code
    /// if the limits on memory and allocations are broken.
    Bench { seconds: f32, all: bool, check: bool },
    /// A run without drawing: which captions appeared and for what share of the time.
    Words,
    Icon { out: PathBuf },
    Help,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Args {
    pub mode: Mode,
    pub size: (usize, usize),
    /// Screen density for the interface in shots.
    pub scale: f32,
    /// Weather, aurora and time of day of the run.
    pub conditions: Conditions,
    /// Mode of the run: usual or zen.
    pub way: Option<ride::Mode>,
    /// Take this day for today: the run of the day in the menu gets its date from here.
    pub day: Option<Day>,
    pub level: Option<LevelId>,
    pub rider: Option<Character>,
    /// The outfit in the shot, a number in `OUTFITS`: one that is not open yet will do too.
    pub outfit: usize,
    pub quality: Option<ui::Quality>,
    /// Captions during the ride: which ones, whether large, whether motion is calm, whether the level has
    /// been finished before.
    pub captions: ui::Captions,
    pub large: bool,
    pub still: bool,
    pub known: bool,
    /// A ghost of the same autopilot rides alongside, this many seconds ahead.
    pub ghost: Option<f32>,
    /// While measuring, every third second runs backwards.
    pub rewind: bool,
    /// Keep one sample caption on the screen (`ui::Notice::samples`).
    pub say: Option<ui::Notice>,
    pub windowed: Option<(usize, usize)>,
    pub mute: bool,
    /// The autopilot rides in the normal game.
    pub auto: bool,
    /// Close by itself after this many seconds and print the measurements.
    pub exit_after: Option<f32>,
    /// Key presses on a schedule, for a hands-free check: (second, key code, pressed).
    pub script: Vec<(f32, u16, bool)>,
}

pub const HELP: Text = t(
    "\
Последний луч

  ./play                                играть
  ./play --windowed 1440x900            играть в окне этого размера
  ./play --mute                         без звука
  ./play --lang ru|en                   язык; его же можно сменить в настройках
  ./play --auto                         едет автопилот, можно просто смотреть

Проверка без окна (райдера ведёт автопилот):
  --shot кадр.png --at 0.5              кадр на середине маршрута (0..1 доля пути)
  --shot кадр.png --at 42s              кадр на 42-й секунде спуска
  --film папка --from 0.2 --to 0.25 --fps 30    последовательность кадров
  --bench 30                            замер по всей трассе, 30 секунд рендера
  --bench all                           таблица по всем уровням
  --bench check                         минутная проверка: нет выделений и рывков сборки, память в пределе
  --words                               какие надписи появляются за спуск и какую долю времени

Спуск (и для игры, и для проверки):
  --level 3, --level sawmill            номер в истории или имя; вся гора зовётся free
  --rider board|ski                     сноубордист или лыжник
  --outfit wool|pine|lantern|afterglow|embers   наряд героя (только для проверки)
  --mode usual|zen                      как обычно или без погони, целей и надписей
  --weather clear|snow|clouds|fog|storm погода; сила после двоеточия: snow:0.5
  --aurora 0..1                         полярное сияние
  --ghost 1                             рядом едет призрак, впереди на 1 с (только для проверки)
  --rewind                              в замере каждая третья секунда отматывается назад
  --day 2026-12-24                      какой день считать сегодняшним для спуска дня
  --tod 0..1.5                          застывшее время суток: 0 закат, 1 вечер, 1.5 ночь
Для всех трёх: --size 1920x1080, --quality quiet|balanced|beautiful.
Для --shot ещё: --scale 2, --script с --ui,
  --ui title|hero|levels|modes|journal|ride|pause|settings|controls|photo|finish.
--film с --ui ride снимает игру целиком: с надписями, погоней и взглядом камеры.
Надписи: --captions all|important|none, --large, --still (уменьшить движение),
  --known (уровень уже пройден), --say goal|combo|rewind|... (держать образец).
  --script \"2:+tab 5:-tab\"             нажатия по секундам от первого кадра; tab это перемотка
",
    "\
Last Light

  ./play                                play
  ./play --windowed 1440x900            play in a window of this size
  ./play --mute                         no sound
  ./play --lang ru|en                   language; you can also change it in the settings
  ./play --auto                         the autopilot rides, just sit back and watch

Checks without a window (the autopilot rides):
  --shot frame.png --at 0.5             a frame halfway down (0..1 of the route)
  --shot frame.png --at 42s             a frame 42 seconds into the run
  --film folder --from 0.2 --to 0.25 --fps 30   a sequence of frames
  --bench 30                            measure the whole route, 30 seconds of rendering
  --bench all                           a table of all levels
  --bench check                         a one minute check: no allocations or late pipelines, memory in its limit
  --words                               which captions a run shows and for how much of it

The run (for playing and for checks):
  --level 3, --level sawmill            number in the story or a name; the whole mountain is free
  --rider board|ski                     snowboarder or skier
  --outfit wool|pine|lantern|afterglow|embers   the rider’s outfit (checks only)
  --mode usual|zen                      as usual, or no chase, goals or words
  --weather clear|snow|clouds|fog|storm weather, with its strength after a colon: snow:0.5
  --aurora 0..1                         northern lights
  --ghost 1                             a ghost rides beside, 1 s ahead (checks only)
  --rewind                              while measuring every third second runs backwards
  --day 2026-12-24                      the date to treat as today for the run of the day
  --tod 0..1.5                          time of day held still: 0 sunset, 1 evening, 1.5 night
For all three: --size 1920x1080, --quality quiet|balanced|beautiful.
For --shot also: --scale 2, --script with --ui,
  --ui title|hero|levels|modes|journal|ride|pause|settings|controls|photo|finish.
--film with --ui ride records the whole game: words, chase and camera glances.
Captions: --captions all|important|none, --large, --still (reduced motion),
  --known (the level was finished before), --say goal|combo|rewind|... (hold a sample).
  --script \"2:+tab 5:-tab\"             key presses, seconds from the first frame; tab rewinds
",
);

fn size(s: &str) -> Result<(usize, usize), String> {
    let bad = || both!(format!, "размер «{s}» нужен в виде 1920x1080", "size {s:?} should look like 1920x1080");
    let (w, h) = s.split_once(['x', 'х', '×']).ok_or_else(bad)?;
    let (w, h) = (w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?);
    if !(64..=8192).contains(&w) || !(64..=8192).contains(&h) { Err(bad()) } else { Ok((w, h)) }
}
fn number(s: &str) -> Result<f32, String> {
    s.parse().ok().filter(|v: &f32| v.is_finite()).ok_or_else(|| both!(format!, "«{s}» не число", "{s:?} is not a number"))
}
fn at(s: &str) -> Result<At, String> {
    if let Some(t) = s.strip_suffix(['s', 'с']) {
        return Ok(At::Seconds(number(t)?.max(0.0)));
    }
    let v = number(s)?;
    if v < 0.0 {
        return Err(both!(format!, "«{s}»: точка не может быть отрицательной", "{s:?}: a point on the run can’t be negative"));
    }
    Ok(if v <= 1.0 { At::Progress(v) } else { At::Seconds(v) })
}
fn screen(s: &str) -> Result<ui::Screen, String> {
    use ui::Screen::*;
    Ok(match s {
        "loading" => Loading,
        "title" => Title,
        "hero" => Hero,
        "levels" => Levels,
        "modes" => Modes,
        "journal" => Journal,
        "ride" => Ride,
        "pause" => Pause,
        "settings" => Settings,
        "camera" => Camera,
        "controls" => Controls,
        "photo" => Photo,
        "finish" => Finish,
        _ => return Err(both!(format!, "нет экрана «{s}»", "there is no screen {s:?}")),
    })
}

fn level(s: &str) -> Result<LevelId, String> {
    let i = s.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    i.and_then(|i| STORY.get(i).copied()).or_else(|| LevelId::from_key(s)).ok_or_else(|| {
        let (n, names) = (STORY.len(), LEVELS.iter().map(|l| l.key).collect::<Vec<_>>().join(", "));
        both!(format!, "нет уровня «{s}»: 1..{n} или {names}", "there is no level {s:?}: 1..{n} or {names}")
    })
}
/// "snow" or "snow:0.5": without a number the weather is at full strength.
fn weather(s: &str) -> Result<(Weather, f32), String> {
    let (name, power) = s.split_once(':').unwrap_or((s, "1"));
    let w = Weather::from_key(name).ok_or_else(|| {
        let names = Weather::ALL.map(Weather::key).join(", ");
        both!(format!, "нет погоды «{name}»: {names}", "there is no weather {name:?}: {names}")
    })?;
    Ok((w, number(power)?.clamp(0.0, 1.0)))
}

/// "2:space 3:+right 4.5:-right": without a sign the key is pressed and released.
fn script(s: &str) -> Result<Vec<(f32, u16, bool)>, String> {
    use crate::input::key::*;
    let mut out = vec![];
    for t in s.split_whitespace() {
        let (when, k) = t.split_once(':').ok_or_else(|| both!(format!, "«{t}» нужно в виде 2:space", "{t:?} should look like 2:space"))?;
        let (when, name) = (number(when)?, k.trim_start_matches(['+', '-']));
        let names = [("space", SPACE), ("enter", ENTER), ("esc", ESC), ("left", LEFT), ("right", RIGHT), ("up", UP), ("down", DOWN), ("w", W), ("a", A), ("s", S), ("d", D), ("r", R), ("f", F), ("q", Q), ("e", E), ("tab", TAB)];
        let code = names.iter().find(|n| n.0 == name).ok_or_else(|| both!(format!, "нет клавиши «{name}»", "there is no key {name:?}"))?.1;
        if !k.starts_with('-') {
            out.push((when, code, true));
        }
        if !k.starts_with('+') {
            out.push((when + if k.starts_with('-') { 0.0 } else { 0.08 }, code, false));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(out)
}

impl Args {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut a = Self { mode: Mode::Play, size: (1920, 1080), scale: 1.0, conditions: Conditions::default(), way: None, day: None, level: None, rider: None, outfit: 0, quality: None, captions: ui::Captions::All, large: false, still: false, known: false, ghost: None, rewind: false, say: None, windowed: None, mute: false, auto: false, exit_after: None, script: vec![] };
        let (mut from, mut to, mut point, mut fps, mut over) = (At::Progress(0.0), At::Progress(1.0), None, 30.0, None);
        let mut it = args.into_iter();
        while let Some(k) = it.next() {
            let mut v = || it.next().ok_or_else(|| both!(format!, "после {k} нужно значение", "{k} needs a value"));
            match k.as_str() {
                "--shot" => a.mode = Mode::Shot { out: v()?.into(), at: At::Progress(0.0), ui: None },
                "--film" => a.mode = Mode::Film { dir: v()?.into(), from, to, fps, ui: false },
                "--bench" => {
                    a.mode = match v()?.as_str() {
                        "all" => Mode::Bench { seconds: 12.0, all: true, check: false },
                        "check" => Mode::Bench { seconds: 3.0, all: true, check: true },
                        s => Mode::Bench { seconds: number(s)?.clamp(1.0, 3600.0), all: false, check: false },
                    }
                }
                "--words" => a.mode = Mode::Words,
                "--captions" => {
                    a.captions = match v()?.as_str() {
                        "all" => ui::Captions::All,
                        "important" => ui::Captions::Important,
                        "none" => ui::Captions::None,
                        c => return Err(both!(format!, "«{c}»: нужно all, important или none", "{c:?} should be all, important or none")),
                    }
                }
                "--large" => a.large = true,
                "--still" => a.still = true,
                "--known" => a.known = true,
                "--ghost" => a.ghost = Some(number(&v()?)?.clamp(-10.0, 10.0)),
                "--rewind" => a.rewind = true,
                "--say" => {
                    let s = v()?;
                    let all = ui::Notice::samples();
                    a.say = Some(all.iter().find(|n| n.0 == s).map(|n| n.1).ok_or_else(|| {
                        let names = all.map(|n| n.0).join(", ");
                        both!(format!, "нет надписи «{s}»: {names}", "there is no caption {s:?}: {names}")
                    })?);
                }
                "--day" => {
                    let d = v()?;
                    a.day = Some(Day::parse(&d).ok_or_else(|| both!(format!, "«{d}»: дата нужна в виде 2026-12-24", "{d:?} should look like 2026-12-24"))?);
                }
                "--level" => a.level = Some(level(&v()?)?),
                "--rider" => {
                    a.rider = Some(match v()?.as_str() {
                        "board" => Character::Snowboarder,
                        "ski" => Character::Skier,
                        r => return Err(both!(format!, "нет героя «{r}»: board или ski", "there is no rider {r:?}: board or ski")),
                    })
                }
                "--outfit" => {
                    let o = v()?;
                    a.outfit = Outfit::find(&o).ok_or_else(|| {
                        let names = OUTFITS.map(|o| o.key).join(", ");
                        both!(format!, "нет наряда «{o}»: {names}", "there is no outfit {o:?}: {names}")
                    })?;
                }
                // The language itself was already set at launch, this is only a check.
                "--lang" => {
                    let l = v()?;
                    Lang::from_tag(&l).ok_or_else(|| both!(format!, "нет языка «{l}»: ru или en", "there is no language {l:?}: ru or en"))?;
                }
                "--icon" => a.mode = Mode::Icon { out: v()?.into() },
                "--at" => point = Some(at(&v()?)?),
                "--from" => from = at(&v()?)?,
                "--to" => to = at(&v()?)?,
                "--fps" => fps = number(&v()?)?.clamp(1.0, 240.0),
                "--ui" => over = Some(screen(&v()?)?),
                "--size" => a.size = size(&v()?)?,
                "--scale" => a.scale = number(&v()?)?.clamp(0.5, 4.0),
                "--weather" => (a.conditions.weather, a.conditions.power) = weather(&v()?)?,
                "--aurora" => a.conditions.aurora = number(&v()?)?.clamp(0.0, 1.0),
                "--mode" => {
                    let m = v()?;
                    a.way = Some(ride::Mode::from_key(&m).ok_or_else(|| {
                        let names = MODES.iter().map(|m| m.key).collect::<Vec<_>>().join(", ");
                        both!(format!, "нет режима «{m}»: {names}", "there is no mode {m:?}: {names}")
                    })?);
                }
                "--tod" => a.conditions.tod = Some(number(&v()?)?.clamp(0.0, ride::NIGHT)),
                "--windowed" => a.windowed = Some(size(&v()?)?),
                "--mute" => a.mute = true,
                "--auto" => a.auto = true,
                "--exit-after" => a.exit_after = Some(number(&v()?)?),
                "--script" => a.script = script(&v()?)?,
                "--quality" => {
                    a.quality = Some(match v()?.as_str() {
                        "quiet" => ui::Quality::Quiet,
                        "balanced" => ui::Quality::Balanced,
                        "beautiful" => ui::Quality::Beautiful,
                        q => return Err(both!(format!, "нет качества «{q}»", "there is no quality {q:?}")),
                    })
                }
                "-h" | "--help" => a.mode = Mode::Help,
                // Finder still sometimes passes an app its process serial number.
                _ if k.starts_with("-psn") => {}
                _ => return Err(both!(format!, "незнакомый ключ {k}", "unknown option {k}")),
            }
        }
        match &mut a.mode {
            Mode::Shot { at, ui, .. } => (*at, *ui) = (point.unwrap_or(*at), over),
            Mode::Film { from: f, to: t, fps: r, ui, .. } => (*f, *t, *r, *ui) = (from, to, fps, over.is_some()),
            _ => {}
        }
        Ok(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(s: &str) -> Result<Args, String> {
        Args::parse(s.split_whitespace().map(String::from))
    }

    #[test]
    fn modes() {
        assert_eq!(p("").unwrap().mode, Mode::Play);
        let a = p("--shot a.png --at 0.5 --size 1280x720 --tod 0.7").unwrap();
        assert_eq!(a.mode, Mode::Shot { out: "a.png".into(), at: At::Progress(0.5), ui: None });
        assert_eq!((a.size, a.conditions.tod), ((1280, 720), Some(0.7)));
        // The order of the options does not matter.
        assert_eq!(p("--at 42 --shot a.png").unwrap().mode, Mode::Shot { out: "a.png".into(), at: At::Seconds(42.0), ui: None });
        assert_eq!(p("--shot a.png --at 0.8s").unwrap().mode, Mode::Shot { out: "a.png".into(), at: At::Seconds(0.8), ui: None });
        assert_eq!(p("--fps 60 --from 10s --film d --to 0.3").unwrap().mode, Mode::Film { dir: "d".into(), from: At::Seconds(10.0), to: At::Progress(0.3), fps: 60.0, ui: false });
        assert_eq!(p("--bench 30").unwrap().mode, Mode::Bench { seconds: 30.0, all: false, check: false });
        assert!(matches!(p("--bench all").unwrap().mode, Mode::Bench { all: true, check: false, .. }));
        assert!(matches!(p("--bench check").unwrap().mode, Mode::Bench { all: true, check: true, .. }));
        let a = p("--shot a.png --level 4 --rider ski").unwrap();
        assert_eq!((a.level, a.rider), (Some(LevelId::Avalanche), Some(Character::Skier)));
        assert_eq!((p("--outfit pine").unwrap().outfit, a.outfit), (2, 0));
        assert_eq!(p("--level 2").unwrap().level, Some(LevelId::Glacier));
        assert_eq!(p("--level free").unwrap().level, Some(LevelId::Free));
        assert_eq!(p("--level bear-forest").unwrap().level, Some(LevelId::BearForest));
        let a = p("--weather snow:0.5 --aurora 0.8 --mode zen").unwrap();
        assert_eq!((a.conditions, a.way), (Conditions { tod: None, weather: Weather::Snow, power: 0.5, aurora: 0.8 }, Some(ride::Mode::Zen)));
        assert_eq!(p("--weather storm").unwrap().conditions.power, 1.0);
        assert_eq!(Args::parse(["--script".into(), "1:+left 2:-left 3:esc".into()]).unwrap().script.len(), 4);
        assert_eq!(p("--day 2026-12-24").unwrap().day, Day::new(2026, 12, 24));
        assert!(p("--lang en").is_ok());
        assert_eq!(p("--windowed 1440x900").unwrap().windowed, Some((1440, 900)));
    }

    #[test]
    fn mistakes_are_explained() {
        for bad in ["--shot", "--size 10", "--size axb", "--size 0x0", "--at -1", "--wat", "--at x", "--ui x", "--tod nan", "--level 0", "--level 99", "--rider cat", "--outfit tuxedo", "--weather rain", "--weather snow:x", "--aurora", "--mode race", "--say x", "--captions few", "--bench x", "--lang de", "--day 2026-02-30"] {
            assert!(p(bad).is_err(), "{bad}");
        }
        assert!(p("-psn_0_12345").is_ok());
    }
}
