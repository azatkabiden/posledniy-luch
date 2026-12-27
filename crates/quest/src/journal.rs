//! Журнал: места, трюки и встречи горы. Имя записи стоит в сохранениях и после выпуска не меняется, слова менять можно.
use core3d::actors::Actors;
use core3d::glam::Vec3;
use core3d::lang::{Text, t};
use core3d::level::{Level, LevelId, StageProp};
use core3d::places::{PLACES, Place};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Places,
    Tricks,
    Encounters,
}
impl Page {
    pub const ALL: [Self; 3] = [Self::Places, Self::Tricks, Self::Encounters];
    pub fn title(self) -> Text {
        match self {
            Self::Places => t("Места", "Places"),
            Self::Tricks => t("Трюки", "Tricks"),
            Self::Encounters => t("Встречи", "Encounters"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Spot {
    Level(LevelId),
    Other(Text),
}
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub key: &'static str,
    pub page: Page,
    pub name: Text,
    pub spot: Spot,
    pub about: Text,
    /// Мелочь вроде простого грэба: в журнал ложится, а говорить о ней в пути незачем.
    pub small: bool,
}
impl PartialEq for Entry {
    fn eq(&self, o: &Self) -> bool {
        self.key == o.key
    }
}
impl Entry {
    /// Где это было.
    pub fn place(&self) -> Text {
        match self.spot {
            Spot::Level(id) => id.title(),
            Spot::Other(t) => t,
        }
    }
    pub fn level(&self) -> Option<LevelId> {
        match self.spot {
            Spot::Level(id) => Some(id),
            Spot::Other(_) => None,
        }
    }
}

const fn place(p: &Place) -> Entry {
    Entry { key: p.key, page: Page::Places, name: p.name, spot: Spot::Level(p.level), about: p.about, small: false }
}
const fn trick(key: &'static str, name: Text, spot: Text, about: Text) -> Entry {
    Entry { key, page: Page::Tricks, name, spot: Spot::Other(spot), about, small: false }
}
const fn small(e: Entry) -> Entry {
    Entry { small: true, ..e }
}
const fn meet(key: &'static str, name: Text, level: LevelId, about: Text) -> Entry {
    Entry { key, page: Page::Encounters, name, spot: Spot::Level(level), about, small: false }
}

const AIR: Text = t("В полёте", "In the air");
const RAILS: Text = t("На перилах", "On the rails");
const BOARD: Text = t("В полёте, на сноуборде", "In the air, on a snowboard");
const SKIS: Text = t("В полёте, на лыжах", "In the air, on skis");

const TRICKS: [Entry; 14] = [
    small(trick("trick-spin-180", t("Разворот 180", "180"), AIR, t("Приехал спиной вперёд", "Landed facing uphill"))),
    trick("trick-spin-360", t("Полный оборот", "Full 360"), AIR, t("Весь горизонт за один прыжок", "The whole horizon in one jump")),
    trick("trick-frontflip", t("Сальто вперёд", "Frontflip"), AIR, t("Небо под ногами, и снова снег", "Sky underfoot, then snow again")),
    trick("trick-backflip", t("Сальто назад", "Backflip"), AIR, t("Гора вверх ногами, на секунду", "The mountain upside down, for a second")),
    trick("trick-barrel", t("Бочка", "Barrel roll"), AIR, t("Вокруг собственного шарфа", "Once around your own scarf")),
    trick("trick-double", t("Двойное вращение", "Double"), AIR, t("Дважды за один полёт", "Twice in a single flight")),
    trick("trick-cork", t("Сальто с оборотом", "Flip with a spin"), AIR, t("И кувырок, и разворот сразу", "A flip and a turn at once")),
    small(trick("trick-indy", t("Инди", "Indy"), BOARD, t("Задняя рука, кант у носков", "Back hand, toe edge"))),
    small(trick("trick-melon", t("Мелон", "Melon"), BOARD, t("Передняя рука, кант у пяток", "Front hand, heel edge"))),
    small(trick("trick-safety", t("Сейфти", "Safety"), SKIS, t("Ладонь на лыже, под ботинком", "A hand on the ski, by the boot"))),
    small(trick("trick-nose", t("Грэб за нос", "Nose grab"), AIR, t("Рука тянется к самому носку", "Reaching for the very tip"))),
    small(trick("trick-tail", t("Грэб за хвост", "Tail grab"), AIR, t("Рука тянется назад, к хвосту", "Reaching back for the tail"))),
    trick("trick-rail", t("По перилам", "Rail slide"), RAILS, t("Дерево, иней и равновесие", "Wood, frost and balance")),
    trick("trick-rail-to-rail", t("С перил на перила", "Rail to rail"), RAILS, t("Прыжок в конце, и снова скользим", "A hop at the end, and sliding again")),
];
const CHAIN: Entry = trick("trick-chain", t("Три подряд", "Three in a row"), t("Где получится", "Wherever it happens"), t("Один трюк вёл к другому", "One trick led to another"));

const MEETINGS: [Entry; 8] = [
    meet("meet-bear", t("Медведь у берлоги", "Bear by the den"), LevelId::BearForest, t("Проснулся и решил догнать", "Woke up and gave chase")),
    meet("meet-pine", t("Падающая сосна", "Falling pine"), LevelId::BearForest, t("Долго трещала, потом решилась", "Creaked for a while, then let go")),
    meet("meet-avalanche", t("Лавина", "Avalanche"), LevelId::Avalanche, t("Гора вздохнула и пошла следом", "The mountain sighed and followed")),
    meet("meet-logs", t("Сбежавшие брёвна", "Runaway logs"), LevelId::Sawmill, t("Штабель не дождался весны", "The stack did not wait for spring")),
    meet("meet-groomer", t("Водитель ратрака", "Snowcat driver"), LevelId::Village, t("Гладит склон до самой ночи", "Smooths the slope well into the night")),
    meet("meet-sleigh", t("Сани", "Sleigh"), LevelId::Village, t("Едут поперёк, никуда не торопясь", "Crossing over, in no hurry at all")),
    meet("meet-fireworks", t("Салют над деревней", "Fireworks"), LevelId::Village, t("Кажется, нас ждали", "It seems we were expected")),
    meet("meet-campfire", t("Вечер у костра", "Evening by the fire"), LevelId::Village, t("Посидели, пока трещали угли", "Sat while the embers crackled")),
];

const COUNT: usize = PLACES.len() + TRICKS.len() + 1 + MEETINGS.len();
/// Все записи. Порядок только для экрана, его можно менять.
pub static ENTRIES: [Entry; COUNT] = {
    let mut out = [CHAIN; COUNT];
    let mut i = 0;
    while i < PLACES.len() {
        out[i] = place(&PLACES[i]);
        i += 1;
    }
    let mut n = i;
    i = 0;
    while i < TRICKS.len() {
        out[n + i] = TRICKS[i];
        i += 1;
    }
    n += TRICKS.len() + 1;
    i = 0;
    while i < MEETINGS.len() {
        out[n + i] = MEETINGS[i];
        i += 1;
    }
    out
};
const _: () = assert!(COUNT <= 128, "записям не хватит бит в `Watch`");

pub fn entry(key: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|e| e.key == key)
}

/// Что уже замечено за этот спуск. Встреченное дважды называется один раз, знает ли о нём журнал, решает игра.
#[derive(Clone, Copy, Default)]
pub(crate) struct Watch(u128);
/// На таком расстоянии мимо чего-то проехали, а не увидели вдали, м.
const NEAR: f32 = 24.0;
const PINE: f32 = 60.0;
/// Сколько салют уже идёт, с: первая ракета ещё не раскрылась.
const BLOOM: f32 = 1.5;

impl Watch {
    fn note(&mut self, key: &str, tell: &mut impl FnMut(&'static Entry)) {
        let Some(i) = ENTRIES.iter().position(|e| e.key == key).filter(|i| self.0 >> i & 1 == 0) else { return };
        self.0 |= 1 << i;
        tell(&ENTRIES[i]);
    }
    /// `chased`: медведь и лавина уже гонятся.
    pub fn look(&mut self, level: &Level, a: &Actors, at: Vec3, chased: (bool, bool), mut tell: impl FnMut(&'static Entry)) {
        let tell = &mut tell;
        for l in level.world.landmarks.iter().filter(|l| l.pos.distance_squared(at) < l.radius * l.radius) {
            if let Some(p) = PLACES.iter().find(|p| p.name == l.name) {
                self.note(p.key, tell);
            }
        }
        if chased.0 {
            self.note("meet-bear", tell);
        }
        if chased.1 {
            self.note("meet-avalanche", tell);
        }
        if a.trees.iter().any(|t| t.crack && t.transform.w_axis.truncate().distance_squared(at) < PINE * PINE) {
            self.note("meet-pine", tell);
        }
        for m in a.moving.iter().filter(|m| m.transform.w_axis.truncate().distance_squared(at) < NEAR * NEAR) {
            match m.prop {
                StageProp::RollingLog => self.note("meet-logs", tell),
                StageProp::Groomer => self.note("meet-groomer", tell),
                StageProp::Sleigh => self.note("meet-sleigh", tell),
                _ => {}
            }
        }
        if a.fireworks.is_some_and(|f| f.1 > BLOOM) {
            self.note("meet-fireworks", tell);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_words_fit() {
        for (i, e) in ENTRIES.iter().enumerate() {
            assert!(ENTRIES[..i].iter().all(|o| o.key != e.key), "{}", e.key);
            assert!(e.key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "{}", e.key);
            for t in [e.name, e.place(), e.about] {
                assert!(!t.ru.is_empty() && !t.en.is_empty() && !t.ru.contains('—') && !t.en.contains('—'));
                assert!(t.ru.chars().count() <= 40 && t.en.chars().count() <= 40, "{}: {t:?}", e.key);
            }
        }
        // На каждой странице что-то есть, и таблица собрана целиком.
        assert!(Page::ALL.iter().all(|p| ENTRIES.iter().filter(|e| e.page == *p).count() >= 8));
        assert_eq!(ENTRIES.iter().filter(|e| e.key == CHAIN.key).count(), 1);
    }
}
