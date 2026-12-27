//! Язык игры. Он один на весь процесс и меняется на лету, поэтому строка хранится парой, а не готовой.
//!
//! Обе половины пишутся рядом, там, где строка нужна:
//! * `tr("Назад", "Back")` сразу даёт строку на текущем языке;
//! * `t("Назад", "Back")` это пара для таблиц и для надписей, которые живут дольше кадра: `get()` зовут при рисовании;
//! * `both!(format!, "{n} м", "{n} m")` подставляет значения; вместо `format` годится любой макрос с тем же видом.
//!
//! Памяти ничего не просит. Строку без второй половины находит тест `ui/tests/words.rs`.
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
    /// Как язык записан в настройках и в `--lang`.
    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }
    /// Из записи системы: `ru`, `ru-RU`, `ru_RU.UTF-8`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let main = tag.split(['-', '_', '.', '@']).next().unwrap_or_default();
        Self::ALL.into_iter().find(|l| main.eq_ignore_ascii_case(l.code()))
    }
    /// Первый знакомый из языков, которые человек расставил в системе по порядку. Если знакомых нет, английский.
    pub fn choose<S: AsRef<str>>(tags: impl IntoIterator<Item = S>) -> Self {
        tags.into_iter().find_map(|t| Self::from_tag(t.as_ref())).unwrap_or(Self::En)
    }
}

/// Одна надпись на обоих языках.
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
/// Имена и цифры, которые не переводятся.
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

/// Название игры.
pub const GAME: Text = t("Последний луч", "Last Light");

#[cfg(test)]
mod tests {
    use super::*;

    // Язык общий на процесс, поэтому переключает его только этот тест.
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
