//! Новости спуска, которые становятся тихой строкой. Когда её показать и показать ли, решает очередь надписей.
use crate::moves::Trick;
use core3d::{
    lang::GAME,
    level::{Goal, Phrase},
};
use quest::{Aim, Entry, Page};
use ui::Notice;

/// Слова уровня: у опасности есть короткий вид, у совета нет.
pub fn phrase(p: Phrase) -> Notice {
    match p.short {
        Some(short) => Notice::Danger { text: p.text, short },
        None => Notice::Advice(p.text),
    }
}
/// Половина цели. Слов стоят только огоньки: метры и секунды посреди спуска ничего не подсказывают.
pub fn half(a: Aim) -> Option<Notice> {
    matches!(a.goal, Goal::Lights(_)).then_some(Notice::Half { have: a.have as u8, of: a.of as u8 })
}
/// Трюк, которого ещё не было в журнале, или связка.
pub fn trick(t: &Trick, new: bool) -> Option<Notice> {
    (new || t.combo >= crate::moves::COMBO).then_some(Notice::Trick { name: t.text, linked: t.combo })
}
/// Новая запись журнала. Вершина названа как сама игра, а её название только что было на экране.
pub fn found(e: &Entry) -> Option<Notice> {
    match e.page {
        _ if e.small || e.name == GAME => None,
        Page::Places => Some(Notice::Place(e.name)),
        Page::Encounters => Some(Notice::Find(e.name)),
        // Трюк называет само приземление.
        Page::Tricks => None,
    }
}
