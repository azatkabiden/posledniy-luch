//! The language of the game. There is one per process and it changes on the fly, so a line is stored as a
//! pair, not ready-made.
//!
//! Both halves are written side by side, where the line is needed:
//! * `tr("Назад", "Back")` gives a string in the current language at once;
//! * `t("Назад", "Back")` is a pair for tables and for captions that live longer than a frame: `get()` is
//!   called when drawing;
//! * `both!(format!, "{n} м", "{n} m")` fills in values; any macro of the same shape works in place of
//!   `format`.
//!
//! It asks for no memory. A line without its second half is found by the test `ui/tests/words.rs`.
use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

static NOW: AtomicU8 = AtomicU8::new(Lang::Ru as u8);

pub fn now() -> Lang {
    if NOW.load(Relaxed) == Lang::En as u8 { Lang::En } else { Lang::Ru }
}
pub fn set(l: Lang) {
    NOW.store(l as u8, Relaxed);
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::Ru, Self::En];
    /// How the language is written in the settings and in `--lang`.
    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }
    /// From the system's notation: `ru`, `ru-RU`, `ru_RU.UTF-8`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let main = tag.split(['-', '_', '.', '@']).next().unwrap_or_default();
        Self::ALL.into_iter().find(|l| main.eq_ignore_ascii_case(l.code()))
    }
    /// The first one we know among the languages the user has put in order in the system. If there is none,
    /// English.
    pub fn choose<S: AsRef<str>>(tags: impl IntoIterator<Item = S>) -> Self {
        tags.into_iter().find_map(|t| Self::from_tag(t.as_ref())).unwrap_or(Self::En)
    }
}

/// One caption in both languages.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Text {
    pub ru: &'static str,
    pub en: &'static str,
}
impl Text {
    pub fn get(self) -> &'static str {
        self.of(now())
    }
    pub const fn of(self, l: Lang) -> &'static str {
        match l {
            Lang::Ru => self.ru,
            Lang::En => self.en,
        }
    }
}
impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(self.get())
    }
}

pub const fn t(ru: &'static str, en: &'static str) -> Text {
    Text { ru, en }
}
/// Names and numbers that are not translated.
pub const fn same(s: &'static str) -> Text {
    Text { ru: s, en: s }
}
pub fn tr(ru: &'static str, en: &'static str) -> &'static str {
    t(ru, en).get()
}

#[macro_export]
macro_rules! both {
    ($m:ident!, $ru:literal, $en:literal $(, $($a:tt)*)?) => {
        match $crate::lang::now() {
            $crate::lang::Lang::Ru => $m!($ru $(, $($a)*)?),
            $crate::lang::Lang::En => $m!($en $(, $($a)*)?),
        }
    };
}

/// The name of the game.
pub const GAME: Text = t("Последний луч", "Last Light");

#[cfg(test)]
mod tests {
    use super::*;

    // The language is shared by the process, so only this test switches it.
    #[test]
    fn switch_changes_everything_at_once() {
        let (n, name) = (3, t("Ель", "Fir"));
        assert_eq!((name.get(), both!(format!, "{n} м", "{n} m")), ("Ель", "3 м".into()));
        set(Lang::En);
        assert_eq!((name.get(), tr("Да", "Yes"), format!("{name:>5}")), ("Fir", "Yes", "  Fir".into()));
        assert_eq!(both!(format!, "{} из {}", "{} of {}", 1, 2), "1 of 2");
        set(Lang::Ru);
    }

    #[test]
    fn system_language() {
        assert_eq!(Lang::choose(["ru-KZ", "en-US"]), Lang::Ru);
        assert_eq!(Lang::choose(["de_DE.UTF-8", "ru_RU.UTF-8", "en"]), Lang::Ru);
        assert_eq!(Lang::choose(["C.UTF-8"]), Lang::En);
        assert_eq!(Lang::choose::<&str>([]), Lang::En);
        assert_eq!(Lang::from_tag("rum"), None);
    }
}
