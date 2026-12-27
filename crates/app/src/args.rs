//! Разбор командной строки.
use core3d::{
    both,
    lang::{Lang, Text, t},
    level::{Character, LevelId, STORY},
};
use std::path::PathBuf;

/// Точка спуска: доля маршрута или секунда, на которой там оказывается автопилот.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At {
    Progress(f32),
    Seconds(f32),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Mode {
    Play,
    Shot { out: PathBuf, at: At, ui: Option<ui::Screen> },
    /// `ui`: со всей игрой вокруг, с надписями, погоней и её камерой.
    Film { dir: PathBuf, from: At, to: At, fps: f32, ui: bool },
    /// `all`: по очереди все уровни, `seconds` на каждый.
    Bench { seconds: f32, all: bool },
    Icon { out: PathBuf },
    Help,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Args {
    pub mode: Mode,
    pub size: (usize, usize),
    /// Плотность экрана для интерфейса на снимках.
    pub scale: f32,
    pub tod: Option<f32>,
    pub level: Option<LevelId>,
    pub rider: Option<Character>,
    pub quality: Option<ui::Quality>,
    pub windowed: Option<(usize, usize)>,
    pub mute: bool,
    /// В обычной игре едет автопилот.
    pub auto: bool,
    /// Закрыться самой через столько секунд и напечатать замер.
    pub exit_after: Option<f32>,
    /// Нажатия по расписанию для проверки без рук: (секунда, код клавиши, нажата).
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

Уровень и герой (и для игры, и для проверки): --level 1..5|free, --rider board|ski.
Для всех трёх: --size 1920x1080, --quality quiet|balanced|beautiful.
Для --shot ещё: --tod 0..1 (время суток), --scale 2,
  --ui title|hero|levels|ride|pause|settings|controls|photo|finish.
--film с --ui ride снимает игру целиком: с надписями, погоней и взглядом камеры.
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

Level and rider (for playing and for checks): --level 1..5|free, --rider board|ski.
For all three: --size 1920x1080, --quality quiet|balanced|beautiful.
For --shot also: --tod 0..1 (time of day), --scale 2,
  --ui title|hero|levels|ride|pause|settings|controls|photo|finish.
--film with --ui ride records the whole game: words, chase and camera glances.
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
        "ride" => Ride,
        "pause" => Pause,
        "settings" => Settings,
        "controls" => Controls,
        "photo" => Photo,
        "finish" => Finish,
        _ => return Err(both!(format!, "нет экрана «{s}»", "there is no screen {s:?}")),
    })
}

fn level(s: &str) -> Result<LevelId, String> {
    if s == "free" {
        return Ok(LevelId::Free);
    }
    let i = s.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    i.and_then(|i| STORY.get(i).copied()).ok_or_else(|| both!(format!, "нет уровня «{s}»: 1..5 или free", "there is no level {s:?}: 1..5 or free"))
}

/// «2:space 3:+right 4.5:-right»: без знака клавиша нажимается и отпускается.
fn script(s: &str) -> Result<Vec<(f32, u16, bool)>, String> {
    use crate::input::key::*;
    let mut out = vec![];
    for t in s.split_whitespace() {
        let (when, k) = t.split_once(':').ok_or_else(|| both!(format!, "«{t}» нужно в виде 2:space", "{t:?} should look like 2:space"))?;
        let (when, name) = (number(when)?, k.trim_start_matches(['+', '-']));
        let names = [("space", SPACE), ("enter", ENTER), ("esc", ESC), ("left", LEFT), ("right", RIGHT), ("up", UP), ("down", DOWN), ("w", W), ("a", A), ("s", S), ("d", D), ("r", R), ("f", F), ("q", Q), ("e", E)];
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
        let mut a = Self { mode: Mode::Play, size: (1920, 1080), scale: 1.0, tod: None, level: None, rider: None, quality: None, windowed: None, mute: false, auto: false, exit_after: None, script: vec![] };
        let (mut from, mut to, mut point, mut fps, mut over) = (At::Progress(0.0), At::Progress(1.0), None, 30.0, None);
        let mut it = args.into_iter();
        while let Some(k) = it.next() {
            let mut v = || it.next().ok_or_else(|| both!(format!, "после {k} нужно значение", "{k} needs a value"));
            match k.as_str() {
                "--shot" => a.mode = Mode::Shot { out: v()?.into(), at: At::Progress(0.0), ui: None },
                "--film" => a.mode = Mode::Film { dir: v()?.into(), from, to, fps, ui: false },
                "--bench" => {
                    a.mode = match v()?.as_str() {
                        "all" => Mode::Bench { seconds: 12.0, all: true },
                        s => Mode::Bench { seconds: number(s)?.clamp(1.0, 3600.0), all: false },
                    }
                }
                "--level" => a.level = Some(level(&v()?)?),
                "--rider" => {
                    a.rider = Some(match v()?.as_str() {
                        "board" => Character::Snowboarder,
                        "ski" => Character::Skier,
                        r => return Err(both!(format!, "нет героя «{r}»: board или ski", "there is no rider {r:?}: board or ski")),
                    })
                }
                // Сам язык уже выставлен при запуске, здесь только проверка.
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
                "--tod" => a.tod = Some(number(&v()?)?.clamp(0.0, 1.0)),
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
                // Finder до сих пор иногда передаёт приложению служебный номер процесса.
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
        assert_eq!((a.size, a.tod), ((1280, 720), Some(0.7)));
        // Порядок ключей не важен.
        assert_eq!(p("--at 42 --shot a.png").unwrap().mode, Mode::Shot { out: "a.png".into(), at: At::Seconds(42.0), ui: None });
        assert_eq!(p("--shot a.png --at 0.8s").unwrap().mode, Mode::Shot { out: "a.png".into(), at: At::Seconds(0.8), ui: None });
        assert_eq!(p("--fps 60 --from 10s --film d --to 0.3").unwrap().mode, Mode::Film { dir: "d".into(), from: At::Seconds(10.0), to: At::Progress(0.3), fps: 60.0, ui: false });
        assert_eq!(p("--bench 30").unwrap().mode, Mode::Bench { seconds: 30.0, all: false });
        assert!(matches!(p("--bench all").unwrap().mode, Mode::Bench { all: true, .. }));
        let a = p("--shot a.png --level 3 --rider ski").unwrap();
        assert_eq!((a.level, a.rider), (Some(LevelId::Avalanche), Some(Character::Skier)));
        assert_eq!(p("--level free").unwrap().level, Some(LevelId::Free));
        assert_eq!(Args::parse(["--script".into(), "1:+left 2:-left 3:esc".into()]).unwrap().script.len(), 4);
        assert!(p("--lang en").is_ok());
        assert_eq!(p("--windowed 1440x900").unwrap().windowed, Some((1440, 900)));
    }

    #[test]
    fn mistakes_are_explained() {
        for bad in ["--shot", "--size 10", "--size axb", "--size 0x0", "--at -1", "--wat", "--at x", "--ui x", "--tod nan", "--level 0", "--level 6", "--rider cat", "--bench x", "--lang de"] {
            assert!(p(bad).is_err(), "{bad}");
        }
        assert!(p("-psn_0_12345").is_ok());
    }
}
