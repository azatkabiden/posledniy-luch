//! Экраны игры и навигация по ним. Чистая логика: ни рисования, ни системы.
//! `Menu::screen` это единственный источник правды о том, в каком состоянии игра.
use crate::{
    layout::Layout,
    settings::{Quality, Rate, Settings},
};
use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Loading,
    Title,
    Ride,
    Pause,
    Settings,
    Controls,
    Photo,
    Finish,
    /// Игрок решил посидеть у костра: интерфейса нет, любое нажатие вернёт финиш.
    Rest,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Descend,
    Settings,
    Quit,
    Resume,
    Photo,
    Restart,
    Again,
    Rest,
    Quality,
    Rate,
    Fullscreen,
    Master,
    Music,
    Effects,
    Invert,
    Controls,
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Button,
    Choice(&'static [&'static str]),
    /// Громкость 0..=10, рисуется гирляндой.
    Level,
}

impl Item {
    pub fn label(self) -> &'static str {
        match self {
            Item::Descend => "Нажмите, чтобы спуститься",
            Item::Settings => "Настройки",
            Item::Quit => "Выйти",
            Item::Resume => "Продолжить",
            Item::Photo => "Режим фото",
            Item::Restart => "Вернуться на вершину",
            Item::Again => "Подняться ещё раз",
            Item::Rest => "Посидеть у костра",
            Item::Quality => "Качество",
            Item::Rate => "Частота кадров",
            Item::Fullscreen => "Полный экран",
            Item::Master => "Общая громкость",
            Item::Music => "Музыка",
            Item::Effects => "Снег и ветер",
            Item::Invert => "Инверсия обзора",
            Item::Controls => "Управление",
            Item::Back => "Назад",
        }
    }
    pub fn kind(self) -> Kind {
        match self {
            Item::Quality => Kind::Choice(&["Тихо", "Баланс", "Красиво"]),
            Item::Rate => Kind::Choice(&["Авто", "60", "120"]),
            Item::Fullscreen | Item::Invert => Kind::Choice(&["Нет", "Да"]),
            Item::Master | Item::Music | Item::Effects => Kind::Level,
            _ => Kind::Button,
        }
    }
}

impl Screen {
    pub fn items(self) -> &'static [Item] {
        use Item::*;
        match self {
            Screen::Title => &[Descend, Settings, Quit],
            Screen::Pause => &[Resume, Photo, Settings, Restart, Quit],
            Screen::Settings => &[Quality, Rate, Fullscreen, Master, Music, Effects, Invert, Controls, Back],
            Screen::Controls => &[Back],
            Screen::Finish => &[Again, Rest, Settings, Quit],
            Screen::Loading | Screen::Ride | Screen::Photo | Screen::Rest => &[],
        }
    }
    /// Мир живёт под этим экраном (иначе он замер и кадры почти не рисуются).
    pub fn is_live(self) -> bool {
        matches!(self, Screen::Title | Screen::Ride | Screen::Finish | Screen::Rest)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Back,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pointer {
    Move,
    Down,
    Drag,
    Up,
}

/// Что приложение должно сделать в ответ.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Тронуться с вершины.
    Descend,
    /// Продолжить с того же места.
    Resume,
    /// Снова на вершину и сразу ждать старта.
    ToTop,
    EnterPhoto,
    LeavePhoto,
    Quit,
    /// Изменилась настройка: применить и сохранить.
    Changed(Item),
    /// Только звук отклика.
    Moved,
    Opened,
}

pub const MAX_ROWS: usize = 9;

pub struct Menu {
    pub settings: Settings,
    pub reduce_motion: bool,
    /// Доля загрузки 0..1.
    pub progress: f32,
    screen: Screen,
    prev: Screen,
    /// Сколько секунд показан текущий экран.
    age: f32,
    focus: usize,
    /// Подсветка строк: плавно догоняет фокус.
    lit: [f32; MAX_ROWS],
    /// Куда вернуться из настроек и из режима фото.
    origin: Screen,
    photo_origin: Screen,
    dragging: bool,
}

impl Menu {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            reduce_motion: false,
            progress: 0.0,
            screen: Screen::Loading,
            prev: Screen::Loading,
            age: 10.0,
            focus: 0,
            lit: [0.0; MAX_ROWS],
            origin: Screen::Title,
            photo_origin: Screen::Pause,
            dragging: false,
        }
    }
    pub fn screen(&self) -> Screen {
        self.screen
    }
    pub fn previous(&self) -> Screen {
        self.prev
    }
    pub fn age(&self) -> f32 {
        self.age
    }
    pub fn focus(&self) -> usize {
        self.focus
    }
    pub fn focused(&self) -> Option<Item> {
        self.screen.items().get(self.focus).copied()
    }
    pub fn lit(&self, row: usize) -> f32 {
        self.lit[row]
    }
    /// Идёт ли переход или подсветка: пока да, кадры нужны с полной частотой.
    pub fn animating(&self) -> bool {
        self.age < 0.5 || self.lit.iter().enumerate().any(|(i, l)| (l - self.target(i)).abs() > 0.004)
    }
    fn target(&self, row: usize) -> f32 {
        if row == self.focus && !self.screen.items().is_empty() { 1.0 } else { 0.0 }
    }

    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        let k = if self.reduce_motion { 1.0 } else { 1.0 - (-dt / 0.045).exp() };
        for i in 0..MAX_ROWS {
            self.lit[i] += (self.target(i) - self.lit[i]) * k;
        }
    }

    pub fn open(&mut self, to: Screen) {
        if to == self.screen {
            return;
        }
        let from = self.screen;
        if to == Screen::Settings && from != Screen::Controls {
            self.origin = from;
        }
        if to == Screen::Photo {
            self.photo_origin = from;
        }
        (self.prev, self.screen, self.age, self.dragging) = (from, to, 0.0, false);
        // Возврат на прежний экран возвращает и фокус на пункт, из которого ушли.
        let came_from = match from {
            Screen::Settings => Item::Settings,
            Screen::Controls => Item::Controls,
            Screen::Photo => Item::Photo,
            Screen::Rest => Item::Rest,
            _ => Item::Back,
        };
        self.focus = to.items().iter().position(|i| *i == came_from && *i != Item::Back).unwrap_or(0);
        self.lit = [0.0; MAX_ROWS];
        if let Some(l) = self.lit.get_mut(self.focus) {
            *l = 1.0;
        }
    }

    pub fn nav(&mut self, n: Nav) -> Option<Action> {
        match (self.screen, n) {
            (Screen::Loading, _) => return None,
            (Screen::Ride, Nav::Back) => {
                self.open(Screen::Pause);
                return Some(Action::Opened);
            }
            (Screen::Ride, _) => return None,
            (Screen::Photo, Nav::Back) => {
                self.open(self.photo_origin);
                return Some(Action::LeavePhoto);
            }
            (Screen::Photo, _) => return None,
            (Screen::Rest, _) => {
                self.open(Screen::Finish);
                return Some(Action::Opened);
            }
            _ => {}
        }
        let items = self.screen.items();
        match n {
            Nav::Up => self.move_to((self.focus + items.len() - 1) % items.len()),
            Nav::Down => self.move_to((self.focus + 1) % items.len()),
            Nav::Left => self.adjust(items[self.focus], -1),
            Nav::Right => self.adjust(items[self.focus], 1),
            Nav::Accept => self.accept(items[self.focus]),
            Nav::Back => match self.screen {
                Screen::Pause => {
                    self.open(Screen::Ride);
                    Some(Action::Resume)
                }
                Screen::Settings | Screen::Controls => self.accept(Item::Back),
                // На старте и у костра назад идти некуда: случайный Esc не должен закрывать игру.
                _ => None,
            },
        }
    }

    fn move_to(&mut self, i: usize) -> Option<Action> {
        if i == self.focus {
            return None;
        }
        self.focus = i;
        Some(Action::Moved)
    }

    fn accept(&mut self, item: Item) -> Option<Action> {
        let (to, action) = match item {
            Item::Descend => (Screen::Ride, Action::Descend),
            Item::Resume => (Screen::Ride, Action::Resume),
            Item::Restart | Item::Again => (Screen::Title, Action::ToTop),
            Item::Photo => (Screen::Photo, Action::EnterPhoto),
            Item::Settings => (Screen::Settings, Action::Opened),
            Item::Controls => (Screen::Controls, Action::Opened),
            Item::Rest => (Screen::Rest, Action::Opened),
            Item::Quit => return Some(Action::Quit),
            Item::Back if self.screen == Screen::Controls => (Screen::Settings, Action::Opened),
            Item::Back => (self.origin, Action::Opened),
            // Ввод на переключателе листает варианты по кругу, на громкости ничего не делает.
            _ => {
                let Kind::Choice(o) = item.kind() else { return None };
                self.set(item, (self.value(item) + 1) % o.len());
                return Some(Action::Changed(item));
            }
        };
        self.open(to);
        Some(action)
    }

    fn adjust(&mut self, item: Item, d: i32) -> Option<Action> {
        let max = match item.kind() {
            Kind::Button => return None,
            Kind::Choice(o) => o.len() - 1,
            Kind::Level => 10,
        };
        self.change(item, (self.value(item) as i32 + d).clamp(0, max as i32) as usize)
    }
    fn change(&mut self, item: Item, v: usize) -> Option<Action> {
        if v == self.value(item) {
            return None;
        }
        self.set(item, v);
        Some(Action::Changed(item))
    }

    pub fn value(&self, item: Item) -> usize {
        let s = &self.settings;
        match item {
            Item::Quality => s.quality as usize,
            Item::Rate => s.rate as usize,
            Item::Fullscreen => s.fullscreen as usize,
            Item::Master => s.master as usize,
            Item::Music => s.music as usize,
            Item::Effects => s.effects as usize,
            Item::Invert => s.invert as usize,
            _ => 0,
        }
    }
    fn set(&mut self, item: Item, v: usize) {
        let s = &mut self.settings;
        match item {
            Item::Quality => s.quality = Quality::ALL[v],
            Item::Rate => s.rate = Rate::ALL[v],
            Item::Fullscreen => s.fullscreen = v == 1,
            Item::Master => s.master = v as u8,
            Item::Music => s.music = v as u8,
            Item::Effects => s.effects = v as u8,
            Item::Invert => s.invert = v == 1,
            _ => {}
        }
    }

    /// Мышь: наведение переносит фокус, нажатие выбирает, громкость можно тянуть.
    pub fn pointer(&mut self, layout: &Layout, p: Vec2, what: Pointer) -> Option<Action> {
        if what == Pointer::Up {
            self.dragging = false;
            return None;
        }
        if self.dragging {
            let item = self.focused()?;
            return self.change(item, layout.rows[self.focus].level_at(p.x));
        }
        // Раскладка могла остаться от прошлого экрана: в кадре перехода мышь не слушаем.
        if layout.screen != self.screen {
            return None;
        }
        let Some(i) = layout.rows.iter().position(|r| r.hit.contains(p)) else {
            return match (self.screen, what) {
                (Screen::Title, Pointer::Down) => self.accept(Item::Descend),
                (Screen::Rest, Pointer::Down) => self.nav(Nav::Back),
                _ => None,
            };
        };
        if what != Pointer::Down {
            return self.move_to(i);
        }
        self.focus = i;
        let row = &layout.rows[i];
        match row.item.kind() {
            Kind::Button => self.accept(row.item),
            Kind::Choice(_) => {
                let v = row.options.iter().position(|o| o.contains(p)).filter(|v| *v < row.count);
                v.and_then(|v| self.change(row.item, v))
            }
            Kind::Level => {
                if !row.control.grow(row.control.h * 0.3).contains(p) {
                    return None;
                }
                self.dragging = true;
                self.change(row.item, row.level_at(p.x))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Layout;
    use glam::vec2;

    fn at(s: Screen) -> Menu {
        let mut m = Menu::new(Settings::default());
        m.open(s);
        m
    }
    fn laid(m: &Menu) -> Layout {
        let mut l = Layout::default();
        l.build(m.screen(), vec2(1280.0, 800.0), 1.0, &mut |s, st| s.chars().count() as f32 * st.px * 0.5);
        l
    }

    #[test]
    fn whole_game_by_keyboard() {
        use Nav::*;
        let mut m = at(Screen::Title);
        assert_eq!(m.nav(Back), None, "Esc на старте не закрывает игру");
        assert_eq!(m.nav(Accept), Some(Action::Descend));
        assert_eq!(m.screen(), Screen::Ride);
        assert_eq!(m.nav(Down), None);
        m.nav(Back);
        assert_eq!(m.screen(), Screen::Pause);
        assert_eq!(m.nav(Back), Some(Action::Resume));
        m.nav(Back);
        m.nav(Down);
        assert_eq!(m.nav(Accept), Some(Action::EnterPhoto));
        assert_eq!(m.nav(Back), Some(Action::LeavePhoto));
        assert_eq!((m.screen(), m.focused()), (Screen::Pause, Some(Item::Photo)));
        m.nav(Down);
        m.nav(Accept);
        assert_eq!(m.screen(), Screen::Settings);
        m.nav(Up);
        assert_eq!(m.focused(), Some(Item::Back), "по кругу");
        m.nav(Up);
        m.nav(Accept);
        assert_eq!(m.screen(), Screen::Controls);
        m.nav(Back);
        assert_eq!((m.screen(), m.focused()), (Screen::Settings, Some(Item::Controls)));
        m.nav(Back);
        assert_eq!((m.screen(), m.focused()), (Screen::Pause, Some(Item::Settings)));
        m.open(Screen::Finish);
        m.nav(Down);
        m.nav(Accept);
        assert_eq!(m.screen(), Screen::Rest);
        m.nav(Accept);
        assert_eq!((m.screen(), m.focused()), (Screen::Finish, Some(Item::Rest)));
        m.nav(Up);
        assert_eq!(m.nav(Accept), Some(Action::ToTop));
        assert_eq!(m.screen(), Screen::Title);
    }

    #[test]
    fn photo_from_ride_returns_to_ride() {
        let mut m = at(Screen::Ride);
        m.open(Screen::Photo);
        assert_eq!(m.nav(Nav::Back), Some(Action::LeavePhoto));
        assert_eq!(m.screen(), Screen::Ride);
    }

    #[test]
    fn values_clamp_and_cycle() {
        let mut m = at(Screen::Settings);
        assert_eq!(m.nav(Nav::Right), Some(Action::Changed(Item::Quality)));
        assert_eq!(m.nav(Nav::Right), None, "у края не листает");
        assert_eq!(m.nav(Nav::Accept), Some(Action::Changed(Item::Quality)));
        assert_eq!(m.settings.quality, Quality::Quiet);
        for _ in 0..3 {
            m.nav(Nav::Down);
        }
        assert_eq!(m.focused(), Some(Item::Master));
        for _ in 0..20 {
            m.nav(Nav::Right);
        }
        assert_eq!(m.settings.master, 10);
    }

    #[test]
    fn every_row_is_reachable() {
        for s in [Screen::Title, Screen::Pause, Screen::Settings, Screen::Controls, Screen::Finish] {
            let mut m = at(s);
            let mut seen = vec![m.focused().unwrap()];
            for _ in 1..s.items().len() {
                m.nav(Nav::Down);
                seen.push(m.focused().unwrap());
            }
            assert_eq!(seen, s.items());
            assert!(s.items().len() <= MAX_ROWS);
        }
    }

    #[test]
    fn mouse() {
        let mut m = at(Screen::Title);
        let l = laid(&m);
        let mid = |r: crate::paint::Rect| vec2(r.x + r.w * 0.5, r.y + r.h * 0.5);
        assert_eq!(m.pointer(&l, mid(l.rows[1].hit), Pointer::Move), Some(Action::Moved));
        assert_eq!(m.focus(), 1);
        m.pointer(&l, mid(l.rows[1].hit), Pointer::Down);
        assert_eq!(m.screen(), Screen::Settings);
        assert_eq!(m.pointer(&l, mid(l.rows[2].hit), Pointer::Down), None, "старая раскладка не нажимается");
        let l = laid(&m);
        let row = l.rows.iter().position(|r| r.item == Item::Music).unwrap();
        let c = l.rows[row].control;
        m.pointer(&l, vec2(c.x - 1.0, c.y + c.h * 0.5), Pointer::Down);
        assert_eq!(m.settings.music, 0);
        m.pointer(&l, vec2(c.right() + 300.0, 0.0), Pointer::Drag);
        assert_eq!(m.settings.music, 10, "тянется и за пределами строки");
        m.pointer(&l, c_mid(&l, row), Pointer::Up);
        let q = &l.rows[0];
        assert_eq!(m.pointer(&l, mid(q.options[0]), Pointer::Down), Some(Action::Changed(Item::Quality)));
        assert_eq!(m.settings.quality, Quality::Quiet);
        let mut m = at(Screen::Title);
        let l = laid(&m);
        assert_eq!(m.pointer(&l, vec2(1200.0, 700.0), Pointer::Down), Some(Action::Descend), "нажатие в любом месте");
    }
    fn c_mid(l: &Layout, i: usize) -> Vec2 {
        vec2(l.rows[i].control.x, l.rows[i].control.y)
    }
}
