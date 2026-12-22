//! Настройки игрока. Хранятся простым текстом «ключ = значение»; незнакомое и испорченное молча пропускается.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub quality: Quality,
    pub rate: Rate,
    pub fullscreen: bool,
    /// Громкости 0..=10.
    pub master: u8,
    pub music: u8,
    pub effects: u8,
    pub invert: bool,
    /// Размытие на скорости 0..=10 и тряска камеры. Пока игрок их не трогал, решает система:
    /// при «уменьшить движение» выключены.
    pub blur: Option<u8>,
    pub shake: Option<bool>,
    /// В прошлый раз катались в свободном спуске: «Продолжить» ведёт туда.
    pub free: bool,
    /// Уже показанные подсказки, по биту на каждую (`hud::Hint`).
    pub seen: u16,
}
impl Default for Settings {
    fn default() -> Self {
        Self { quality: Quality::Balanced, rate: Rate::Auto, fullscreen: true, master: 8, music: 7, effects: 8, invert: false, blur: None, shake: None, free: false, seen: 0 }
    }
}

const QUALITY: [&str; 3] = ["quiet", "balanced", "beautiful"];
const RATE: [&str; 3] = ["auto", "60", "120"];

impl Settings {
    pub fn blur(&self, reduce_motion: bool) -> u8 {
        self.blur.unwrap_or(if reduce_motion { 0 } else { 8 })
    }
    pub fn shake(&self, reduce_motion: bool) -> bool {
        self.shake.unwrap_or(!reduce_motion)
    }
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split('#').next().unwrap().split_once('=') else { continue };
            let v = v.trim();
            let flag = |old: bool| match v {
                "yes" => true,
                "no" => false,
                _ => old,
            };
            let level = |old: u8| v.parse().map_or(old, |n: u8| n.min(10));
            match k.trim() {
                "quality" => s.quality = QUALITY.iter().position(|q| *q == v).map_or(s.quality, |i| Quality::ALL[i]),
                "rate" => s.rate = RATE.iter().position(|q| *q == v).map_or(s.rate, |i| Rate::ALL[i]),
                "fullscreen" => s.fullscreen = flag(s.fullscreen),
                "volume" => s.master = level(s.master),
                "music" => s.music = level(s.music),
                "effects" => s.effects = level(s.effects),
                "invert_look" => s.invert = flag(s.invert),
                "speed_blur" => s.blur = v.parse().ok().map(|n: u8| n.min(10)).or(s.blur),
                "camera_shake" => s.shake = Some(flag(s.shake.unwrap_or(true))),
                "free_ride" => s.free = flag(s.free),
                "hints_seen" => s.seen = v.parse().unwrap_or(s.seen),
                _ => {}
            }
        }
        s
    }
    pub fn to_text(&self) -> String {
        let yes = |b| if b { "yes" } else { "no" };
        let mut t = String::from("# «Последний луч»: настройки. Можно править руками или удалить, тогда вернутся исходные.\n");
        let _ = writeln!(t, "quality = {}   # quiet, balanced, beautiful", QUALITY[self.quality as usize]);
        let _ = writeln!(t, "rate = {}   # auto, 60, 120", RATE[self.rate as usize]);
        let _ = writeln!(t, "fullscreen = {}", yes(self.fullscreen));
        let _ = writeln!(t, "volume = {}   # 0..10", self.master);
        let _ = writeln!(t, "music = {}", self.music);
        let _ = writeln!(t, "effects = {}", self.effects);
        let _ = writeln!(t, "invert_look = {}", yes(self.invert));
        if let Some(b) = self.blur {
            let _ = writeln!(t, "speed_blur = {b}   # 0..10");
        }
        if let Some(b) = self.shake {
            let _ = writeln!(t, "camera_shake = {}", yes(b));
        }
        let _ = writeln!(t, "free_ride = {}", yes(self.free));
        let _ = writeln!(t, "hints_seen = {}   # 0 покажет подсказки заново", self.seen);
        t
    }
}
impl Quality {
    pub const ALL: [Self; 3] = [Self::Quiet, Self::Balanced, Self::Beautiful];
}
impl Rate {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Fps60, Self::Fps120];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_tolerance() {
        let s = Settings { quality: Quality::Beautiful, rate: Rate::Fps60, fullscreen: false, master: 3, music: 0, effects: 10, invert: true, blur: Some(4), shake: Some(false), free: true, seen: 517 };
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse(""), Settings::default());
        // Нетронутое зависит от системы, выбранное игроком уже нет.
        let d = Settings::parse(&Settings::default().to_text());
        assert_eq!((d.blur(true), d.shake(true), d.blur(false) > 0, d.shake(false)), (0, false, true, true));
        assert_eq!((s.blur(true), s.shake(false)), (4, false));
        let broken = Settings::parse("quality=ужас\nvolume = 99\nmusic=-1\nчто-то\nrate = 120 # быстро");
        assert_eq!((broken.quality, broken.master, broken.music, broken.rate), (Quality::Balanced, 10, 7, Rate::Fps120));
    }
}
