//! Всё, о чём спуск может сказать игроку. Что из этого показать, какими словами и на сколько, решают надписи.
use crate::moves::{COMBO, Trick};
use core3d::lang::{Text, tr};
use core3d::level::Goal;
use quest::{Aim, Entry};
use ui::{Hud, story, story::Line};

/// Значения новостей, у которых надписи ещё нет, пока никто не читает.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum Notice {
    /// Фраза уровня или слова после возврата.
    Say(Text),
    Checkpoint,
    /// Огонёк в руках: сколько их теперь.
    Light(u8),
    /// Половина длинной цели и последний шаг, каждый раз за спуск.
    GoalHalf(Aim),
    GoalLast(Aim),
    GoalDone(Goal),
    /// Чистый трюк или перила вне связки.
    Trick(Line),
    /// Связка от трёх трюков, на каждом новом звене: сколько их и как назывался последний.
    Combo(u8, Line),
    /// Новая запись журнала.
    Found(&'static Entry),
    Fell,
    /// Лента идёт назад, приходит каждый кадр: сколько прошлого осталось, 0..1.
    Rewind(f32),
    /// Кнопку отпустили, спуск продолжается.
    Resumed,
}
impl From<&Trick> for Notice {
    fn from(t: &Trick) -> Self {
        if t.combo >= COMBO { Self::Combo(t.combo, t.text) } else { Self::Trick(t.text) }
    }
}

/// Единственное место, где новости становятся надписями.
pub fn show(hud: &mut Hud, n: Notice) {
    match n {
        Notice::Say(t) => hud.tell(t),
        Notice::Checkpoint => hud.news(tr("Контрольная точка", "Checkpoint").into(), false),
        Notice::Light(n) => hud.light(n),
        Notice::GoalDone(g) => hud.news(story::goal(g), true),
        Notice::Trick(t) | Notice::Combo(_, t) => hud.news(t, false),
        // Этим новостям надписей пока нет.
        Notice::GoalHalf(_) | Notice::GoalLast(_) | Notice::Found(_) | Notice::Fell | Notice::Rewind(_) | Notice::Resumed => {}
    }
}
