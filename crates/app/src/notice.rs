//! News of the run that turns into a quiet line. When to show it, and whether to, is decided by the queue of
//! captions.
use crate::moves::Trick;
use core3d::{
    lang::GAME,
    level::{Goal, Phrase},
};
use quest::{Aim, Entry, Page};
use ui::Notice;

/// The words of a level: a danger has a short form, advice does not.
pub fn phrase(p: Phrase) -> Notice {
    match p.short {
        Some(short) => Notice::Danger { text: p.text, short },
        None => Notice::Advice(p.text),
    }
}
/// Half of a goal. Only the lights are worth mentioning: metres and seconds tell you nothing in the middle of
/// a run.
pub fn half(a: Aim) -> Option<Notice> {
    matches!(a.goal, Goal::Lights(_)).then_some(Notice::Half { have: a.have as u8, of: a.of as u8 })
}
/// A trick that was not in the journal yet, or a combo.
pub fn trick(t: &Trick, new: bool) -> Option<Notice> {
    (new || t.combo >= crate::moves::COMBO).then_some(Notice::Trick { name: t.text, linked: t.combo })
}
/// A new journal entry. The summit is named like the game itself, and its title was on the screen just now.
pub fn found(e: &Entry) -> Option<Notice> {
    match e.page {
        _ if e.small || e.name == GAME => None,
        Page::Places => Some(Notice::Place(e.name)),
        Page::Encounters => Some(Notice::Find(e.name)),
        // The landing itself names the trick.
        Page::Tricks => None,
    }
}
