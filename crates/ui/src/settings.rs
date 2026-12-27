//! Настройки игрока. Хранятся простым текстом «ключ = значение». Испорченное молча пропускается, незнакомые ключи
//! переживают запись (`Settings::rest`).
use core3d::{
    lang::{Lang, tr},
    level::LevelId,
    ride::{MODES, Mode, Weather},
};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Quiet,
    Balanced,
    Beautiful,
}
/// Частота кадров. `Auto`: до 120 от сети и до 60 от батареи.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rate {
    Auto,
    Fps60,
    Fps120,
}

/// Как далеко едет камера.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    Near,
    Usual,
    Far,
}
/// Угол обзора.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Narrow,
    Usual,
    Wide,
}

/// Надписи во время езды.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Captions {
    All,
    /// Опасность, уроки управления, выполненные цели, падение и перемотка.
    Important,
    None,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub lang: Lang,
    pub quality: Quality,
    pub rate: Rate,
    pub fullscreen: bool,
    /// Громкости 0..=10.
    pub master: u8,
    pub music: u8,
    pub effects: u8,
    pub invert: bool,
    pub reach: Reach,
    pub view: View,
    /// Размытие на скорости 0..=10 и тряска камеры. Пока игрок их не трогал, решает система:
    /// при «уменьшить движение» выключены.
    pub blur: Option<u8>,
    pub shake: Option<bool>,
    /// «Уменьшить движение»: пусто, пока решает система.
    pub still: Option<bool>,
    pub captions: Captions,
    /// Надписи в пути крупнее на треть.
    pub large: bool,
    /// Как едем: выбирают на карте горы.
    pub mode: Mode,
    /// Ночной спуск и погода: выбирают там же. Ночь действует, только когда она открыта.
    pub night: bool,
    pub weather: Weather,
    /// В прошлый раз катались на уровне вне истории: «Продолжить» ведёт туда.
    pub aside: Option<LevelId>,
    /// Рядом едет лучший спуск.
    pub ghost: bool,
    /// Уже показанные подсказки, по биту на каждую (`hud::Hint`).
    pub seen: u16,
}
impl Default for Settings {
    fn default() -> Self {
        Self { lang: Lang::Ru, quality: Quality::Balanced, rate: Rate::Auto, fullscreen: true, master: 8, music: 7, effects: 8, invert: false, reach: Reach::Usual, view: View::Usual, blur: None, shake: None, still: None, captions: Captions::All, large: false, mode: Mode::Usual, night: false, weather: Weather::Clear, aside: None, ghost: false, seen: 0 }
    }
}

const QUALITY: [&str; 3] = ["quiet", "balanced", "beautiful"];
const RATE: [&str; 3] = ["auto", "60", "120"];
const REACH: [&str; 3] = ["near", "usual", "far"];
const VIEW: [&str; 3] = ["narrow", "usual", "wide"];
const CAPTIONS: [&str; 3] = ["all", "important", "none"];

impl Settings {
    pub fn blur(&self, reduce_motion: bool) -> u8 {
        self.blur.unwrap_or(if reduce_motion { 0 } else { 8 })
    }
    pub fn shake(&self, reduce_motion: bool) -> bool {
        self.shake.unwrap_or(!reduce_motion)
    }
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        text.lines().for_each(|l| _ = s.take(l));
        s
    }
    /// Строки с ключами, которых эта сборка не знает: их дописывают при сохранении, чтобы не стереть чужое.
    pub fn rest(text: &str) -> String {
        let mut s = Self::default();
        text.lines().filter(|l| !s.take(l)).flat_map(|l| [l.trim_end(), "\n"]).collect()
    }
    /// Прочитать строку; false, если ключ незнаком.
    fn take(&mut self, line: &str) -> bool {
        let s = self;
        let Some((k, v)) = line.split('#').next().and_then(|l| l.split_once('=')) else { return true };
        let v = v.trim();
        let flag = |old: bool| match v {
            "yes" => true,
            "no" => false,
            _ => old,
        };
        let level = |old: u8| v.parse().map_or(old, |n: u8| n.min(10));
        match k.trim() {
            "language" => s.lang = Lang::from_tag(v).unwrap_or(s.lang),
            "quality" => s.quality = QUALITY.iter().position(|q| *q == v).map_or(s.quality, |i| Quality::ALL[i]),
            "rate" => s.rate = RATE.iter().position(|q| *q == v).map_or(s.rate, |i| Rate::ALL[i]),
            "fullscreen" => s.fullscreen = flag(s.fullscreen),
            "volume" => s.master = level(s.master),
            "music" => s.music = level(s.music),
            "effects" => s.effects = level(s.effects),
            "invert_look" => s.invert = flag(s.invert),
            "camera_distance" => s.reach = REACH.iter().position(|q| *q == v).map_or(s.reach, |i| Reach::ALL[i]),
            "field_of_view" => s.view = VIEW.iter().position(|q| *q == v).map_or(s.view, |i| View::ALL[i]),
            "speed_blur" => s.blur = v.parse().ok().map(|n: u8| n.min(10)).or(s.blur),
            "camera_shake" => s.shake = Some(flag(s.shake.unwrap_or(true))),
            "reduce_motion" => s.still = Some(flag(s.still.unwrap_or(false))),
            "captions" => s.captions = CAPTIONS.iter().position(|q| *q == v).map_or(s.captions, |i| Captions::ALL[i]),
            "large_text" => s.large = flag(s.large),
            "mode" => s.mode = Mode::from_key(v).unwrap_or(s.mode),
            "night" => s.night = flag(s.night),
            "weather" => s.weather = Weather::from_key(v).unwrap_or(s.weather),
            "ghost" => s.ghost = flag(s.ghost),
            "last_ride" => s.aside = LevelId::from_key(v).filter(|l| !l.info().story),
            // Так это писалось, пока уровень вне истории был один.
            "free_ride" => s.aside = flag(false).then_some(LevelId::Free),
            "hints_seen" => s.seen = v.parse().unwrap_or(s.seen),
            _ => return false,
        }
        true
    }
    pub fn to_text(&self) -> String {
        let yes = |b| if b { "yes" } else { "no" };
        let mut t = String::from(tr(
            "# «Последний луч»: настройки. Можно править руками или удалить, тогда вернутся исходные.\n",
            "# Last Light: settings. Edit them by hand, or delete the file to get the defaults back.\n",
        ));
        let _ = writeln!(t, "language = {}   # ru, en", self.lang.code());
        let _ = writeln!(t, "quality = {}   # quiet, balanced, beautiful", QUALITY[self.quality as usize]);
        let _ = writeln!(t, "rate = {}   # auto, 60, 120", RATE[self.rate as usize]);
        let _ = writeln!(t, "fullscreen = {}", yes(self.fullscreen));
        let _ = writeln!(t, "volume = {}   # 0..10", self.master);
        let _ = writeln!(t, "music = {}", self.music);
        let _ = writeln!(t, "effects = {}", self.effects);
        let _ = writeln!(t, "invert_look = {}", yes(self.invert));
        let _ = writeln!(t, "camera_distance = {}   # near, usual, far", REACH[self.reach as usize]);
        let _ = writeln!(t, "field_of_view = {}   # narrow, usual, wide", VIEW[self.view as usize]);
        if let Some(b) = self.blur {
            let _ = writeln!(t, "speed_blur = {b}   # 0..10");
        }
        if let Some(b) = self.shake {
            let _ = writeln!(t, "camera_shake = {}", yes(b));
        }
        if let Some(b) = self.still {
            let _ = writeln!(t, "reduce_motion = {}", yes(b));
        }
        let _ = writeln!(t, "captions = {}   # all, important, none", CAPTIONS[self.captions as usize]);
        let _ = writeln!(t, "large_text = {}", yes(self.large));
        let _ = writeln!(t, "mode = {}   # {}", self.mode.info().key, MODES.iter().map(|m| m.key).collect::<Vec<_>>().join(", "));
        let _ = writeln!(t, "night = {}", yes(self.night));
        let _ = writeln!(t, "weather = {}   # {}", self.weather.key(), Weather::ALL.map(Weather::key).join(", "));
        let _ = writeln!(t, "ghost = {}", yes(self.ghost));
        if let Some(l) = self.aside {
            let _ = writeln!(t, "last_ride = {}", l.info().key);
        }
        let _ = writeln!(t, "hints_seen = {}   # {}", self.seen, tr("0 покажет подсказки заново", "0 shows the hints again"));
        t
    }
}
impl Quality {
    pub const ALL: [Self; 3] = [Self::Quiet, Self::Balanced, Self::Beautiful];
}
impl Reach {
    pub const ALL: [Self; 3] = [Self::Near, Self::Usual, Self::Far];
}
impl View {
    pub const ALL: [Self; 3] = [Self::Narrow, Self::Usual, Self::Wide];
}
impl Captions {
    pub const ALL: [Self; 3] = [Self::All, Self::Important, Self::None];
}
impl Rate {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Fps60, Self::Fps120];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_tolerance() {
        let s = Settings { lang: Lang::En, quality: Quality::Beautiful, rate: Rate::Fps60, fullscreen: false, master: 3, music: 0, effects: 10, invert: true, reach: Reach::Far, view: View::Narrow, blur: Some(4), shake: Some(false), still: Some(true), captions: Captions::Important, large: true, mode: Mode::Zen, night: true, weather: Weather::Fog, aside: Some(LevelId::Free), ghost: true, seen: 517 };
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse(""), Settings::default());
        // Нетронутое зависит от системы, выбранное игроком уже нет.
        let d = Settings::parse(&Settings::default().to_text());
        assert_eq!((d.blur(true), d.shake(true), d.blur(false) > 0, d.shake(false)), (0, false, true, true));
        assert_eq!((s.blur(true), s.shake(false)), (4, false));
        assert_eq!(Settings::parse("free_ride = yes").aside, Some(LevelId::Free));
        assert_eq!(Settings::rest(&format!("{}free_ride = no\nколдовство\nglow = 3  # из новой версии\n", s.to_text())), "glow = 3  # из новой версии\n");
        let broken = Settings::parse("quality=ужас\nvolume = 99\nmusic=-1\nчто-то\nrate = 120 # быстро");
        assert_eq!((broken.quality, broken.master, broken.music, broken.rate), (Quality::Balanced, 10, 7, Rate::Fps120));
    }
}
