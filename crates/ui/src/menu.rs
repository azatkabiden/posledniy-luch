//! The screens of the game and navigation between them. Pure logic: no drawing and no system.
//! `Menu::screen` is the only source of truth about the state the game is in.
use crate::{
    ending::Finds,
    layout::Layout,
    settings::{Captions, Quality, Rate, Reach, Settings, View},
};
use core3d::daily::{Daily, Day};
use core3d::lang::{Lang, Text, same, t};
use core3d::level::{Character, LEVELS, LevelId, STORY};
use core3d::outfits::{Look, OUTFITS};
use core3d::ride::{MODES, Mode, Weather};
use glam::Vec2;
use quest::{Page, Progress, Report, journal::ENTRIES};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Loading,
    Title,
    /// "Who's riding?": the hero stands on the snow, the camera flies around.
    Hero,
    /// The mountain map: the levels of the story on the slope, the others below it.
    Levels,
    /// "How do we ride?": the list of modes.
    Modes,
    /// The journal: places, tricks and encounters in three tabs.
    Journal,
    Ride,
    Pause,
    Settings,
    /// Camera settings: opened from the settings, like the controls.
    Camera,
    Controls,
    Photo,
    Finish,
    /// The player decided to sit by the fire: there is no interface, any press brings the finish
    /// back.
    Rest,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    /// The very first launch: choose a hero first.
    Begin,
    Continue,
    /// The Daily Run: left goes to past days, right back to today's.
    Today,
    Levels,
    Journal,
    /// A journal entry, a number in `ENTRIES`.
    Entry(u8),
    Hero,
    Who,
    /// The hero's outfit.
    Outfit,
    Go,
    Level(LevelId),
    Modes,
    Mode(Mode),
    /// The hour of the run: each level's own or deep night.
    Hour,
    Sky,
    /// The best run rides alongside.
    Ghost,
    Settings,
    Quit,
    Resume,
    Photo,
    Restart,
    Home,
    Next,
    Again,
    Rest,
    Quality,
    Rate,
    Fullscreen,
    Master,
    Music,
    Effects,
    Blur,
    /// The camera settings screen.
    Camera,
    Reach,
    View,
    Shake,
    Invert,
    Captions,
    Large,
    /// "Reduce motion".
    Still,
    Language,
    Controls,
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Button,
    /// A button that can also be leafed with the arrows: `options` are "earlier" and "later".
    Days,
    Choice(&'static [Text]),
    /// The circles of the outfits, in the order of `OUTFITS`.
    Outfits,
    /// Volume 0..=10, drawn as fairy lights.
    Level,
}

impl Item {
    pub fn label(self) -> &'static str {
        let label = match self {
            Item::Who => same(""),
            Item::Level(id) => id.title(),
            Item::Mode(m) => m.info().title,
            Item::Modes => t("Как едем", "How we ride"),
            Item::Hour => t("Время", "Time"),
            Item::Sky => t("Погода", "Weather"),
            Item::Ghost => t("Призрак", "Ghost"),
            Item::Begin => t("Начать спуск", "Start the run"),
            Item::Continue => t("Продолжить", "Continue"),
            Item::Today => t("Сегодня", "Today"),
            Item::Levels => t("Карта горы", "Mountain map"),
            Item::Journal => t("Журнал", "Journal"),
            Item::Entry(i) => ENTRIES[i as usize].name,
            Item::Hero => t("Кто едет", "Who’s riding"),
            Item::Outfit => t("Наряд", "Outfit"),
            Item::Go => t("Дальше", "Next"),
            Item::Settings => t("Настройки", "Settings"),
            Item::Quit => t("Выйти", "Quit"),
            Item::Resume => t("Продолжить", "Keep riding"),
            Item::Photo => t("Режим фото", "Photo mode"),
            Item::Restart => t("Начать сначала", "Start over"),
            Item::Home => t("Главное меню", "Main menu"),
            Item::Next => t("Дальше вниз", "Further down"),
            Item::Again => t("Ещё раз", "Once more"),
            Item::Rest => t("Посидеть у костра", "Sit by the fire"),
            Item::Quality => t("Качество", "Quality"),
            Item::Rate => t("Частота кадров", "Frame rate"),
            Item::Fullscreen => t("Полный экран", "Full screen"),
            Item::Master => t("Общая громкость", "Volume"),
            Item::Music => t("Музыка", "Music"),
            Item::Effects => t("Снег и ветер", "Snow and wind"),
            Item::Blur => t("Размытие на скорости", "Speed blur"),
            Item::Camera => t("Камера", "Camera"),
            Item::Reach => t("Расстояние", "Distance"),
            Item::View => t("Угол обзора", "Field of view"),
            Item::Shake => t("Тряска камеры", "Camera shake"),
            Item::Invert => t("Инверсия обзора", "Invert look"),
            Item::Captions => t("Надписи", "Captions"),
            Item::Large => t("Крупный текст", "Large text"),
            Item::Still => t("Уменьшить движение", "Reduce motion"),
            Item::Language => t("Язык", "Language"),
            Item::Controls => t("Управление", "Controls"),
            Item::Back => t("Назад", "Back"),
        };
        label.get()
    }
    pub fn kind(self) -> Kind {
        match self {
            Item::Quality => Kind::Choice(const { &[t("Тихо", "Quiet"), t("Баланс", "Balanced"), t("Красиво", "Beautiful")] }),
            Item::Rate => Kind::Choice(const { &[t("Авто", "Auto"), same("60"), same("120")] }),
            Item::Who => Kind::Choice(const { &[t("Сноубордист", "Snowboarder"), t("Лыжник", "Skier")] }),
            Item::Outfit => Kind::Outfits,
            Item::Today => Kind::Days,
            Item::Captions => Kind::Choice(const { &[t("Все", "All"), t("Важные", "Important"), t("Нет", "None")] }),
            Item::Hour => Kind::Choice(const { &[t("Обычное", "Usual"), t("Ночь", "Night")] }),
            // The order of `Weather::ALL`.
            Item::Sky => Kind::Choice(const { &[t("Ясно", "Clear"), t("Снег", "Snow"), t("Облака", "Clouds"), t("Туман", "Fog"), t("Метель", "Storm")] }),
            Item::Reach => Kind::Choice(const { &[t("Ближе", "Near"), t("Обычно", "Usual"), t("Дальше", "Far")] }),
            Item::View => Kind::Choice(const { &[t("Уже", "Narrow"), t("Обычно", "Usual"), t("Шире", "Wide")] }),
            Item::Ghost | Item::Fullscreen | Item::Invert | Item::Shake | Item::Large | Item::Still => Kind::Choice(const { &[t("Нет", "Off"), t("Да", "On")] }),
            // A language names itself: that way it can also be found by those who cannot read the
            // current one.
            Item::Language => Kind::Choice(const { &[same("Русский"), same("English")] }),
            Item::Master | Item::Music | Item::Effects | Item::Blur => Kind::Level,
            _ => Kind::Button,
        }
    }
}

impl Screen {
    /// `begun`: a hero has been chosen before. `next`: there is a next level beyond this finish.
    pub fn items(self, begun: bool, next: bool) -> &'static [Item] {
        use Item::*;
        match self {
            Screen::Title if begun => &[Continue, Today, Levels, Journal, Hero, Settings, Quit],
            Screen::Title => &[Begin, Settings, Quit],
            Screen::Hero => &[Who, Outfit, Go, Back],
            Screen::Levels => &MAP,
            Screen::Modes => &WAYS,
            Screen::Pause => &[Resume, Photo, Settings, Restart, Home, Quit],
            Screen::Settings => &[Quality, Rate, Fullscreen, Master, Music, Effects, Blur, Still, Captions, Large, Language, Camera, Controls, Back],
            Screen::Camera => &[Reach, View, Shake, Invert, Back],
            Screen::Controls => &[Back],
            Screen::Finish if next => &[Next, Again, Home, Settings],
            // At the bottom, in the village, there is a fire.
            Screen::Finish => &[Again, Rest, Home, Settings],
            // Only `Menu` knows the journal entries.
            Screen::Loading | Screen::Ride | Screen::Photo | Screen::Rest | Screen::Journal => &[],
        }
    }
    /// The world is alive under this screen (otherwise it is frozen and hardly any frames are
    /// drawn).
    pub fn is_live(self) -> bool {
        matches!(self, Screen::Title | Screen::Hero | Screen::Levels | Screen::Modes | Screen::Journal | Screen::Ride | Screen::Finish | Screen::Rest)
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

/// What the application must do in response.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Ride this level from the start.
    Play(LevelId),
    /// Continue from the same place.
    Resume,
    /// The same run from the start.
    Restart,
    /// To the main menu.
    Home,
    /// The hero is chosen and confirmed.
    Chosen,
    EnterPhoto,
    LeavePhoto,
    Quit,
    /// A setting has changed: apply and save it.
    Changed(Item),
    /// Only the sound of a response.
    Moved,
    Opened,
}

/// Fourteen are enough for the settings and for the mountain map with twelve levels, the mode
/// choice and the exit.
pub const MAX_ROWS: usize = 15;
/// The journal is longer: it scrolls.
const MAX_LIST: usize = 40;

/// The items of the map. The story levels come first: a lamp for each of them stands on the slope.
const MAP: [Item; LEVELS.len() + 2] = {
    let mut out = [Item::Back; LEVELS.len() + 2];
    let (mut n, mut i) = (0, 0);
    while n < STORY.len() {
        out[n] = Item::Level(STORY[n]);
        n += 1;
    }
    while i < LEVELS.len() {
        if !LEVELS[i].story {
            out[n] = Item::Level(LEVELS[i].id);
            n += 1;
        }
        i += 1;
    }
    out[n] = Item::Modes;
    out
};
const WAYS: [Item; MODES.len() + 4] = {
    let mut out = [Item::Back; MODES.len() + 4];
    let mut i = 0;
    while i < MODES.len() {
        out[i] = Item::Mode(MODES[i].mode);
        i += 1;
    }
    (out[i], out[i + 1], out[i + 2]) = (Item::Hour, Item::Sky, Item::Ghost);
    out
};
const _: () = assert!(MAP.len() <= MAX_ROWS && WAYS.len() <= MAX_ROWS, "the menu is longer than the screen can take");

pub struct Menu {
    pub settings: Settings,
    pub reduce_motion: bool,
    /// The share loaded, 0..1.
    pub progress: f32,
    /// What has been completed, and the hero.
    pub story: Progress,
    /// A hero has been chosen before: the main menu offers to continue.
    pub begun: bool,
    /// The level named at launch (`--level`): Continue leads to it until it is completed.
    pub asked: Option<LevelId>,
    /// Today's date in local time. The application brings it.
    pub today: Day,
    /// The past day leafed to; empty while today's is on the screen.
    past: Option<Day>,
    /// A Daily Run is under way. The date was taken at the start: midnight in the middle of a run
    /// changes nothing.
    pub daily: Option<Daily>,
    /// The level that is loaded now.
    pub playing: LevelId,
    /// The result of the last run and whether it is a new record.
    pub report: Option<(Report, bool)>,
    /// What the last run added to the journal.
    pub finds: Finds,
    /// The outfits unlocked before it, as the bits of `Progress::closet`.
    pub closet: u8,
    /// The locked outfit being looked at now. It cannot be put on, so the progress does not know
    /// about it.
    tried: Option<usize>,
    /// The run waiting on pause.
    pub ride: Option<Report>,
    /// The open page of the journal, its rows and the top visible one.
    page: Page,
    entries: Vec<Item>,
    pub top: usize,
    /// The items of the mountain map; checks put a longer map in.
    #[doc(hidden)]
    pub map: &'static [Item],
    screen: Screen,
    prev: Screen,
    /// How many seconds the current screen has been shown.
    age: f32,
    focus: usize,
    /// The highlight of the rows: it smoothly catches up with the focus.
    lit: [f32; MAX_LIST],
    /// Where to return from the settings and from photo mode.
    origin: Screen,
    photo_origin: Screen,
    /// The hero is being chosen before the first run, and the map opens next.
    first: bool,
    dragging: bool,
}

impl Menu {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            reduce_motion: false,
            progress: 0.0,
            story: Progress::default(),
            begun: false,
            asked: None,
            today: Day::default(),
            past: None,
            daily: None,
            playing: LevelId::Summit,
            report: None,
            finds: Finds::default(),
            closet: 1,
            tried: None,
            ride: None,
            page: Page::default(),
            entries: Vec::with_capacity(MAX_LIST),
            top: 0,
            map: &MAP,
            screen: Screen::Loading,
            prev: Screen::Loading,
            age: 10.0,
            focus: 0,
            lit: [0.0; MAX_LIST],
            origin: Screen::Title,
            photo_origin: Screen::Pause,
            first: false,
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
    pub fn items(&self) -> &[Item] {
        self.items_of(self.screen)
    }
    pub fn items_of(&self, s: Screen) -> &[Item] {
        match s {
            Screen::Levels => return self.map,
            Screen::Journal => return &self.entries,
            _ => {}
        }
        s.items(self.begun, self.playing.next().is_some())
    }
    pub fn page(&self) -> Page {
        self.page
    }
    /// Opens a page of the journal. The focus goes to the first entry.
    pub fn turn_to(&mut self, page: Page) -> Option<Action> {
        let same = page == self.page && self.screen == Screen::Journal;
        self.page = page;
        self.tried = None;
        self.entries.clear();
        let found = ENTRIES.iter().enumerate().filter(|(_, e)| e.page == page && self.story.has_found(e.key));
        self.entries.extend(found.map(|(i, _)| Item::Entry(i as u8)));
        self.entries.push(Item::Back);
        (self.focus, self.top) = (0, 0);
        self.light();
        (!same).then_some(Action::Moved)
    }
    /// The highlight goes straight to the focus.
    fn light(&mut self) {
        self.lit = [0.0; MAX_LIST];
        if let Some(l) = self.lit.get_mut(self.focus) {
            *l = 1.0;
        }
    }
    pub fn focused(&self) -> Option<Item> {
        self.items().get(self.focus).copied()
    }
    /// A pause in the middle of a run together with everything opened from it. In the other menus the
    /// music plays in full.
    pub fn resting(&self) -> bool {
        match self.screen {
            Screen::Pause => true,
            Screen::Settings | Screen::Camera | Screen::Controls => self.origin == Screen::Pause,
            Screen::Photo => matches!(self.photo_origin, Screen::Pause | Screen::Ride),
            _ => false,
        }
    }
    /// Where Continue leads.
    pub fn target(&self) -> LevelId {
        self.asked.or(self.settings.aside.filter(|id| self.story.is_open(*id))).unwrap_or_else(|| self.story.current())
    }
    /// Which day the menu item shows. There is no future, even if the clock was turned back.
    pub fn day(&self) -> Day {
        self.past.map_or(self.today, |d| d.min(self.today))
    }
    fn leaf(&mut self, d: i32) -> Option<Action> {
        let to = Day((self.day().0 + d).clamp(0, self.today.0.max(0)));
        if to == self.day() {
            return None;
        }
        self.past = (to != self.today).then_some(to);
        Some(Action::Moved)
    }
    /// The village opens the night: first the mountain is completed in its own light.
    pub fn night_open(&self) -> bool {
        self.story.best(LevelId::Village).done
    }
    /// The level about to be needed: it can be prepared in advance.
    pub fn wanted(&self) -> Option<LevelId> {
        match (self.screen, self.focused()) {
            (Screen::Levels, Some(Item::Level(id))) => Some(id).filter(|id| self.story.is_open(*id)),
            (Screen::Title, Some(Item::Today)) => Some(self.story.daily(self.day()).level),
            (Screen::Title | Screen::Hero | Screen::Levels | Screen::Modes | Screen::Journal, _) => Some(self.target()),
            (Screen::Finish, _) => self.playing.next(),
            _ => None,
        }
    }
    pub fn lit(&self, row: usize) -> f32 {
        self.lit[row]
    }
    /// Whether a transition or highlight is under way: while it is, frames are needed at the full
    /// rate.
    pub fn animating(&self) -> bool {
        self.age < 0.5 || self.lit.iter().enumerate().any(|(i, l)| (l - self.glow(i)).abs() > 0.004)
    }
    fn glow(&self, row: usize) -> f32 {
        if row == self.focus && !self.items().is_empty() { 1.0 } else { 0.0 }
    }

    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        let k = if self.reduce_motion { 1.0 } else { 1.0 - (-dt / 0.045).exp() };
        for i in 0..MAX_LIST {
            self.lit[i] += (self.glow(i) - self.lit[i]) * k;
        }
    }

    pub fn open(&mut self, to: Screen) {
        if to == self.screen {
            return;
        }
        let from = self.screen;
        if to == Screen::Settings && !matches!(from, Screen::Camera | Screen::Controls) {
            self.origin = from;
        }
        if to == Screen::Photo {
            self.photo_origin = from;
        }
        (self.prev, self.screen, self.age, self.dragging, self.tried) = (from, to, 0.0, false, None);
        if to == Screen::Journal {
            self.turn_to(self.page);
            return;
        }
        // Going back to the previous screen also returns the focus to the item it was left from.
        let came_from = match from {
            Screen::Settings => Item::Settings,
            Screen::Hero if to == Screen::Title => Item::Hero,
            Screen::Levels if to == Screen::Title => Item::Levels,
            Screen::Journal => Item::Journal,
            // After a Daily Run the menu stands on it.
            _ if to == Screen::Title && self.daily.is_some() => Item::Today,
            Screen::Modes => Item::Modes,
            _ if to == Screen::Modes => Item::Mode(self.settings.mode),
            _ if to == Screen::Levels => Item::Level(self.target()),
            Screen::Camera => Item::Camera,
            Screen::Controls => Item::Controls,
            Screen::Photo => Item::Photo,
            Screen::Rest => Item::Rest,
            _ => Item::Back,
        };
        self.focus = self.items().iter().position(|i| *i == came_from && *i != Item::Back).unwrap_or(0);
        self.light();
    }

    pub fn nav(&mut self, n: Nav) -> Option<Action> {
        // A key takes the focus off the volume: there is nothing left to drag.
        self.dragging = false;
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
        let (items, now) = (self.items().len(), self.focused()?);
        match n {
            // "Who's riding?": left and right choose the hero whichever row has the focus, except the outfits
            // themselves.
            Nav::Left | Nav::Right if self.screen == Screen::Hero && now != Item::Outfit => self.adjust(Item::Who, if n == Nav::Left { -1 } else { 1 }),
            // The journal is leafed the same way, from any entry.
            Nav::Left | Nav::Right if self.screen == Screen::Journal => {
                let i = Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0) as i32 + if n == Nav::Left { -1 } else { 1 };
                Page::ALL.get(usize::try_from(i).ok()?).and_then(|p| self.turn_to(*p))
            }
            Nav::Up => self.move_to((self.focus + items - 1) % items),
            Nav::Down => self.move_to((self.focus + 1) % items),
            Nav::Left => self.adjust(now, -1),
            Nav::Right => self.adjust(now, 1),
            Nav::Accept => self.accept(now),
            Nav::Back => match self.screen {
                Screen::Pause => {
                    self.open(Screen::Ride);
                    Some(Action::Resume)
                }
                Screen::Settings | Screen::Camera | Screen::Controls | Screen::Hero | Screen::Levels | Screen::Modes | Screen::Journal => self.accept(Item::Back),
                // At the start and by the fire there is nowhere to go back to: an accidental Esc
                // must not close the game.
                _ => None,
            },
        }
    }

    fn move_to(&mut self, i: usize) -> Option<Action> {
        if i == self.focus {
            return None;
        }
        (self.focus, self.tried) = (i, None);
        Some(Action::Moved)
    }

    fn accept(&mut self, item: Item) -> Option<Action> {
        let daily = match item {
            Item::Today => Some(self.story.daily(self.day())),
            _ => None,
        };
        let (to, action) = match item {
            Item::Begin | Item::Hero => {
                self.first = item == Item::Begin;
                (Screen::Hero, Action::Opened)
            }
            // A locked one can only be looked at.
            Item::Outfit if self.tried.is_some() => return None,
            Item::Who | Item::Outfit | Item::Go => {
                self.begun = true;
                (if self.first { Screen::Levels } else { Screen::Title }, Action::Chosen)
            }
            Item::Levels => (Screen::Levels, Action::Opened),
            Item::Modes => (Screen::Modes, Action::Opened),
            Item::Journal => (Screen::Journal, Action::Opened),
            // The entry is already shown alongside.
            Item::Entry(_) => return None,
            Item::Mode(m) => {
                self.settings.mode = m;
                (Screen::Levels, Action::Changed(item))
            }
            // A locked level stays silent: what opens it is written alongside.
            Item::Level(id) if !self.story.is_open(id) => return None,
            Item::Level(id) => (Screen::Ride, Action::Play(id)),
            Item::Continue => (Screen::Ride, Action::Play(self.target())),
            Item::Today => (Screen::Ride, Action::Play(daily?.level)),
            Item::Next => (Screen::Ride, Action::Play(self.playing.next()?)),
            Item::Resume => (Screen::Ride, Action::Resume),
            Item::Restart | Item::Again => (Screen::Ride, Action::Restart),
            Item::Home => (Screen::Title, Action::Home),
            Item::Photo => (Screen::Photo, Action::EnterPhoto),
            Item::Settings => (Screen::Settings, Action::Opened),
            Item::Camera => (Screen::Camera, Action::Opened),
            Item::Controls => (Screen::Controls, Action::Opened),
            Item::Rest => (Screen::Rest, Action::Opened),
            Item::Quit => return Some(Action::Quit),
            Item::Back if matches!(self.screen, Screen::Camera | Screen::Controls) => (Screen::Settings, Action::Opened),
            Item::Back if self.screen == Screen::Modes => (Screen::Levels, Action::Opened),
            Item::Back if matches!(self.screen, Screen::Hero | Screen::Levels | Screen::Journal) => (Screen::Title, Action::Opened),
            Item::Back => (self.origin, Action::Opened),
            // The locked night stays silent, like a locked level.
            Item::Hour if !self.night_open() => return None,
            // Enter on a switch goes through the options in a circle, on the volume it does
            // nothing.
            _ => {
                let Kind::Choice(o) = item.kind() else { return None };
                self.set(item, (self.value(item) + 1) % o.len());
                return Some(Action::Changed(item));
            }
        };
        self.open(to);
        if matches!(action, Action::Play(_) | Action::Home) {
            self.daily = daily;
        }
        Some(action)
    }

    fn adjust(&mut self, item: Item, d: i32) -> Option<Action> {
        let max = match item.kind() {
            Kind::Button => return None,
            Kind::Days => return self.leaf(d),
            Kind::Choice(o) => o.len() - 1,
            Kind::Outfits => OUTFITS.len() - 1,
            Kind::Level => 10,
        };
        self.change(item, (self.value(item) as i32 + d).clamp(0, max as i32) as usize)
    }
    fn change(&mut self, item: Item, v: usize) -> Option<Action> {
        if v == self.value(item) || (item == Item::Hour && !self.night_open()) {
            return None;
        }
        self.set(item, v);
        // Looking at a locked outfit changes nothing, but the world under the menu must show it.
        Some(if item == Item::Outfit && self.tried.is_some() { Action::Moved } else { Action::Changed(item) })
    }
    /// What the hero is wearing now. On the hero screen a locked outfit is visible too, as a
    /// silhouette.
    pub fn look(&self, who: Character) -> Look {
        match self.tried.filter(|_| who == self.story.character) {
            Some(i) => Look { outfit: i as u8, shut: true },
            None => Look { outfit: self.story.dressed(who) as u8, shut: false },
        }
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
            Item::Blur => s.blur(self.reduce_motion) as usize,
            Item::Shake => s.shake(self.reduce_motion) as usize,
            Item::Invert => s.invert as usize,
            Item::Reach => s.reach as usize,
            Item::View => s.view as usize,
            Item::Captions => s.captions as usize,
            Item::Large => s.large as usize,
            Item::Still => self.reduce_motion as usize,
            Item::Language => s.lang as usize,
            Item::Who => self.story.character as usize,
            Item::Outfit => self.look(self.story.character).outfit as usize,
            Item::Hour => (s.night && self.night_open()) as usize,
            Item::Sky => s.weather as usize,
            Item::Ghost => s.ghost as usize,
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
            Item::Blur => s.blur = Some(v as u8),
            Item::Shake => s.shake = Some(v == 1),
            Item::Invert => s.invert = v == 1,
            Item::Reach => s.reach = Reach::ALL[v],
            Item::View => s.view = View::ALL[v],
            Item::Captions => s.captions = Captions::ALL[v],
            Item::Large => s.large = v == 1,
            Item::Still => (s.still, self.reduce_motion) = (Some(v == 1), v == 1),
            Item::Language => {
                s.lang = Lang::ALL[v];
                core3d::lang::set(s.lang);
            }
            Item::Who => (self.story.character, self.tried) = (Character::ALL[v], None),
            Item::Outfit if self.story.has_outfit(v) => {
                self.tried = None;
                let who = self.story.character;
                if v != self.story.dressed(who) {
                    self.story.wear(who, (v > 0).then_some(OUTFITS[v].key));
                }
            }
            Item::Outfit => self.tried = Some(v),
            Item::Hour => s.night = v == 1,
            Item::Sky => s.weather = Weather::ALL[v],
            Item::Ghost => s.ghost = v == 1,
            _ => {}
        }
    }

    /// The mouse: hovering moves the focus, clicking chooses, the volume can be dragged.
    pub fn pointer(&mut self, layout: &Layout, p: Vec2, what: Pointer) -> Option<Action> {
        if what == Pointer::Up {
            self.dragging = false;
            return None;
        }
        // A move without a button held: another window got the release.
        self.dragging &= what == Pointer::Drag;
        if self.dragging {
            let item = self.focused()?;
            let row = layout.rows.iter().find(|r| r.index == self.focus)?;
            return self.change(item, row.level_at(p.x));
        }
        // The layout may be left over from the previous screen: the mouse is ignored in the frame
        // of a transition.
        if layout.screen != self.screen {
            return None;
        }
        if let Some(i) = layout.tabs.iter().position(|r| r.contains(p)) {
            return (what == Pointer::Down).then(|| self.turn_to(Page::ALL[i])).flatten();
        }
        let Some(row) = layout.rows.iter().find(|r| r.hit.contains(p)) else {
            return match (self.screen, what) {
                (Screen::Rest, Pointer::Down) => self.nav(Nav::Back),
                _ => None,
            };
        };
        if what != Pointer::Down {
            return self.move_to(row.index);
        }
        self.move_to(row.index);
        match row.item.kind() {
            Kind::Button => self.accept(row.item),
            Kind::Days => match row.options[..row.count].iter().position(|o| o.contains(p)) {
                Some(i) => self.leaf(i as i32 * 2 - 1),
                None => self.accept(row.item),
            },
            Kind::Choice(_) | Kind::Outfits => {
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
    use Nav::*;
    use glam::vec2;

    fn at(s: Screen) -> Menu {
        let mut m = Menu::new(Settings::default());
        m.begun = true;
        m.open(s);
        m
    }
    /// Completes a level the way the application does.
    fn pass(m: &mut Menu, id: LevelId) {
        let mut r = Report { level: id, ..crate::story::tests::report() };
        let record = m.story.record(&mut r);
        (m.playing, m.report) = (id, Some((r, record)));
    }
    fn laid(m: &Menu) -> Layout {
        let mut l = Layout::default();
        l.build(m, m.screen(), vec2(1280.0, 800.0), 1.0, &mut |s, st| s.chars().count() as f32 * st.px * 0.5);
        l
    }
    fn mid(r: crate::paint::Rect) -> Vec2 {
        vec2(r.x + r.w * 0.5, r.y + r.h * 0.5)
    }

    #[test]
    fn first_run_picks_hero_then_level() {
        let mut m = Menu::new(Settings::default());
        m.open(Screen::Title);
        assert_eq!(m.items(), [Item::Begin, Item::Settings, Item::Quit]);
        assert_eq!(m.nav(Back), None, "Esc at the start does not close the game");
        m.nav(Accept);
        assert_eq!(m.screen(), Screen::Hero);
        assert_eq!(m.nav(Right), Some(Action::Changed(Item::Who)));
        assert_eq!((m.nav(Right), m.story.character), (None, Character::Skier));
        m.nav(Down);
        m.nav(Down);
        assert_eq!(m.nav(Left), Some(Action::Changed(Item::Who)), "arrows choose the hero from any row except the outfits");
        assert_eq!(m.nav(Accept), Some(Action::Chosen));
        assert_eq!((m.screen(), m.focused()), (Screen::Levels, Some(Item::Level(LevelId::Summit))));
        m.nav(Down);
        assert_eq!((m.nav(Accept), m.screen()), (None, Screen::Levels), "the second level is still locked");
        m.nav(Up);
        assert_eq!(m.nav(Accept), Some(Action::Play(LevelId::Summit)));
        assert_eq!(m.screen(), Screen::Ride);
        assert_eq!(m.nav(Down), None);
    }

    #[test]
    fn outfits_are_tried_and_worn() {
        let mut m = at(Screen::Hero);
        ENTRIES.iter().filter(|e| e.page == Page::Places).take(6).for_each(|e| _ = m.story.find(e.key));
        let who = Character::Snowboarder;
        m.nav(Down);
        // The first is still locked: visible, but not worn and not carried off the screen.
        assert_eq!((m.focused(), m.nav(Right)), (Some(Item::Outfit), Some(Action::Moved)));
        assert_eq!((m.look(who), m.story.outfit(who)), (Look { outfit: 1, shut: true }, None));
        assert_eq!(m.nav(Accept), None);
        m.nav(Down);
        assert_eq!((m.look(who), m.value(Item::Outfit)), (Look::default(), 0));
        m.nav(Up);
        m.nav(Right);
        assert_eq!((m.nav(Right), m.story.outfit(who)), (Some(Action::Changed(Item::Outfit)), Some("pine")));
        assert_eq!((m.look(who).outfit, m.look(Character::Skier)), (2, Look::default()), "each has their own");
        (0..9).for_each(|_| _ = m.nav(Right));
        assert_eq!((m.value(Item::Outfit), m.nav(Right)), (OUTFITS.len() - 1, None));
        m.nav(Back);
        assert_eq!((m.look(who), m.screen()), (Look { outfit: 2, shut: false }, Screen::Title));
        // The same with the mouse, and Next after a look at a locked one leaves what is worn.
        m.open(Screen::Hero);
        let l = laid(&m);
        assert_eq!(m.pointer(&l, mid(l.rows[1].options[4]), Pointer::Down), Some(Action::Moved));
        assert!(m.look(who).shut);
        assert_eq!(m.pointer(&l, mid(l.rows[1].options[0]), Pointer::Down), Some(Action::Changed(Item::Outfit)));
        assert_eq!(m.story.outfit(who), None);
        assert_eq!(m.nav(Accept), Some(Action::Chosen));
    }

    #[test]
    fn next_launch_continues_with_one_press() {
        let mut m = at(Screen::Title);
        pass(&mut m, LevelId::Summit);
        assert_eq!((m.focused(), m.wanted()), (Some(Item::Continue), Some(LevelId::Glacier)));
        assert_eq!(m.nav(Accept), Some(Action::Play(LevelId::Glacier)));
        let mut m = at(Screen::Title);
        m.settings.aside = Some(LevelId::Free);
        assert_eq!(m.nav(Accept), Some(Action::Play(LevelId::Free)));
    }

    #[test]
    fn day_is_leafed_back_but_not_ahead() {
        let mut m = at(Screen::Title);
        let today = Day::parse("2026-12-24").unwrap();
        m.today = today;
        STORY.iter().for_each(|id| pass(&mut m, *id));
        m.nav(Down);
        assert_eq!((m.focused(), m.day(), m.nav(Right)), (Some(Item::Today), today, None), "there is no tomorrow yet");
        assert_eq!(m.nav(Left), Some(Action::Moved));
        m.nav(Left);
        let past = m.story.daily(Day(today.0 - 2));
        assert_eq!((m.day(), m.wanted()), (past.day, Some(past.level)));
        assert_eq!((m.nav(Accept), m.daily, m.screen()), (Some(Action::Play(past.level)), Some(past), Screen::Ride));
        // "Start over" means the same day, and the menu opens on it and remembers where it was
        // leafed to.
        m.nav(Back);
        (0..3).for_each(|_| _ = m.nav(Down));
        assert_eq!((m.nav(Accept), m.daily), (Some(Action::Restart), Some(past)));
        m.nav(Back);
        (0..4).for_each(|_| _ = m.nav(Down));
        assert_eq!((m.nav(Accept), m.daily, m.focused(), m.day()), (Some(Action::Home), None, Some(Item::Today), past.day));
        // With the mouse: the arrows leaf, the row itself starts the ride.
        let l = laid(&m);
        let r = l.rows.iter().find(|r| r.item == Item::Today).unwrap();
        assert_eq!((m.pointer(&l, mid(r.options[1]), Pointer::Down), m.day()), (Some(Action::Moved), Day(today.0 - 1)));
        m.pointer(&l, mid(r.options[1]), Pointer::Down);
        assert_eq!((m.pointer(&l, mid(r.options[1]), Pointer::Down), m.day()), (None, today));
        // Midnight: today's changed by itself.
        m.today = Day(today.0 + 1);
        assert_eq!(m.day(), m.today);
        assert!(matches!(m.pointer(&l, r.label, Pointer::Down), Some(Action::Play(_))));
        // An ordinary run does not remember the day.
        m.open(Screen::Title);
        m.nav(Up);
        m.nav(Accept);
        assert_eq!(m.daily, None);
    }

    #[test]
    fn mode_is_picked_from_the_map() {
        let mut m = at(Screen::Levels);
        m.nav(Up);
        m.nav(Up);
        assert_eq!((m.focused(), m.nav(Accept)), (Some(Item::Modes), Some(Action::Opened)));
        // The list opens on what is chosen now.
        assert_eq!((m.screen(), m.focused()), (Screen::Modes, Some(Item::Mode(Mode::Usual))));
        m.nav(Down);
        assert_eq!((m.settings.mode, m.nav(Accept)), (Mode::Usual, Some(Action::Changed(Item::Mode(Mode::Zen)))));
        assert_eq!((m.settings.mode, m.screen(), m.focused()), (Mode::Zen, Screen::Levels, Some(Item::Modes)));
        m.nav(Accept);
        assert_eq!(m.focused(), Some(Item::Mode(Mode::Zen)));
        m.nav(Back);
        assert_eq!((m.settings.mode, m.screen(), m.focused()), (Mode::Zen, Screen::Levels, Some(Item::Modes)));
    }

    #[test]
    fn night_opens_after_the_village() {
        let mut m = at(Screen::Modes);
        m.settings.night = true;
        while m.focused() != Some(Item::Hour) {
            m.nav(Down);
        }
        assert_eq!((m.value(Item::Hour), m.nav(Right), m.nav(Accept)), (0, None, None), "the night is locked before the village");
        let l = laid(&m);
        let night = l.rows.iter().find(|r| r.item == Item::Hour).unwrap().options[1];
        assert_eq!(m.pointer(&l, mid(night), Pointer::Down), None);
        m.settings.night = false;
        pass(&mut m, LevelId::Village);
        assert_eq!((m.nav(Right), m.settings.night, m.screen()), (Some(Action::Changed(Item::Hour)), true, Screen::Modes));
        m.nav(Down);
        (0..9).for_each(|_| _ = m.nav(Right));
        assert_eq!((m.focused(), m.settings.weather), (Some(Item::Sky), Weather::Storm));
        m.nav(Accept);
        assert_eq!(m.settings.weather, Weather::Clear, "around the circle");
    }

    #[test]
    fn whole_game_by_keyboard() {
        let mut m = at(Screen::Ride);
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
        assert_eq!(m.focused(), Some(Item::Back), "around the circle");
        m.nav(Up);
        m.nav(Accept);
        assert_eq!(m.screen(), Screen::Controls);
        m.nav(Back);
        assert_eq!((m.screen(), m.focused()), (Screen::Settings, Some(Item::Controls)));
        m.nav(Up);
        m.nav(Accept);
        assert_eq!((m.screen(), m.focused(), m.nav(Right)), (Screen::Camera, Some(Item::Reach), Some(Action::Changed(Item::Reach))));
        assert_eq!((m.settings.reach, m.settings.view), (Reach::Far, View::Usual));
        m.nav(Back);
        assert_eq!((m.screen(), m.focused()), (Screen::Settings, Some(Item::Camera)));
        m.nav(Back);
        assert_eq!((m.screen(), m.focused()), (Screen::Pause, Some(Item::Settings)));
        m.nav(Down);
        assert_eq!((m.nav(Accept), m.screen()), (Some(Action::Restart), Screen::Ride));
        m.nav(Back);
        (0..4).for_each(|_| _ = m.nav(Down));
        assert_eq!((m.nav(Accept), m.screen()), (Some(Action::Home), Screen::Title));
        m.nav(Down);
        m.nav(Down);
        m.nav(Accept);
        assert_eq!(m.screen(), Screen::Levels);
        m.nav(Back);
        assert_eq!(m.focused(), Some(Item::Levels), "the focus returned to the item it was left from");
        m.nav(Down);
        m.nav(Down);
        m.nav(Accept);
        assert_eq!(m.nav(Accept), Some(Action::Chosen));
        assert_eq!((m.screen(), m.focused()), (Screen::Title, Some(Item::Hero)), "changing the hero returns to the menu");
    }

    #[test]
    fn volume_drag_ends_when_focus_moves() {
        let mut m = at(Screen::Settings);
        let l = laid(&m);
        let r = l.rows.iter().find(|r| r.item == Item::Master).unwrap();
        let (y, right) = (mid(r.control).y, vec2(r.control.right() - 1.0, mid(r.control).y));
        m.pointer(&l, vec2(r.control.x + 1.0, y), Pointer::Down);
        m.pointer(&l, right, Pointer::Drag);
        assert_eq!(m.settings.master, 10);
        // The mouse button is still held, but the arrows have already moved the focus to a switch
        // with three options.
        while m.focused() != Some(Item::Quality) {
            m.nav(Up);
        }
        let quality = m.settings.quality;
        assert_eq!(m.pointer(&l, right, Pointer::Drag), Some(Action::Moved));
        assert_eq!(m.settings.quality, quality);
        // The release got lost: a simple move does not change the volume.
        m.pointer(&l, right, Pointer::Down);
        m.pointer(&l, vec2(r.control.x + 1.0, y), Pointer::Move);
        assert_eq!(m.settings.master, 10);
    }

    #[test]
    fn finish_leads_down_the_mountain() {
        let mut m = at(Screen::Ride);
        for id in core3d::level::STORY {
            pass(&mut m, id);
            m.open(Screen::Finish);
            assert_eq!(m.wanted(), id.next());
            match id.next() {
                Some(next) => assert_eq!(m.nav(Accept), Some(Action::Play(next))),
                None => {
                    m.nav(Down);
                    m.nav(Accept);
                    assert_eq!(m.screen(), Screen::Rest);
                    m.nav(Accept);
                    assert_eq!((m.screen(), m.focused()), (Screen::Finish, Some(Item::Rest)));
                    m.nav(Up);
                    assert_eq!(m.nav(Accept), Some(Action::Restart));
                }
            }
        }
        assert!(core3d::level::STORY.iter().all(|id| m.story.is_open(*id)));
    }

    #[test]
    fn photo_from_ride_returns_to_ride() {
        let mut m = at(Screen::Ride);
        m.open(Screen::Photo);
        assert_eq!(m.nav(Back), Some(Action::LeavePhoto));
        assert_eq!(m.screen(), Screen::Ride);
    }

    #[test]
    fn only_a_break_in_the_ride_is_quiet() {
        for (from, quiet) in [(Screen::Title, false), (Screen::Finish, false), (Screen::Pause, true)] {
            let mut m = Menu::new(Settings::default());
            m.open(from);
            assert_eq!(m.resting(), quiet, "{from:?}");
            for s in [Screen::Settings, Screen::Camera, Screen::Settings, Screen::Controls, Screen::Settings] {
                m.open(s);
                assert_eq!(m.resting(), quiet, "{from:?} → {s:?}");
            }
        }
        for s in [Screen::Hero, Screen::Levels, Screen::Ride] {
            let mut m = Menu::new(Settings::default());
            m.open(s);
            assert!(!m.resting(), "{s:?}");
        }
    }
    #[test]
    fn values_clamp_and_cycle() {
        let mut m = at(Screen::Settings);
        assert_eq!(m.nav(Right), Some(Action::Changed(Item::Quality)));
        assert_eq!(m.nav(Right), None, "does not leaf at the edge");
        assert_eq!(m.nav(Accept), Some(Action::Changed(Item::Quality)));
        assert_eq!(m.settings.quality, Quality::Quiet);
        for _ in 0..3 {
            m.nav(Down);
        }
        assert_eq!(m.focused(), Some(Item::Master));
        for _ in 0..20 {
            m.nav(Right);
        }
        assert_eq!(m.settings.master, 10);
    }

    #[test]
    fn reduced_motion_only_changes_untouched_values() {
        let mut m = at(Screen::Settings);
        m.reduce_motion = true;
        assert_eq!((m.value(Item::Blur), m.value(Item::Shake)), (0, 0));
        (0..6).for_each(|_| _ = m.nav(Down));
        assert_eq!((m.focused(), m.nav(Right)), (Some(Item::Blur), Some(Action::Changed(Item::Blur))));
        assert_eq!((m.settings.blur, m.settings.shake), (Some(1), None));
        m.reduce_motion = false;
        assert_eq!((m.value(Item::Blur), m.value(Item::Shake)), (1, 1));
    }

    #[test]
    fn every_row_is_reachable() {
        for s in [Screen::Title, Screen::Hero, Screen::Levels, Screen::Modes, Screen::Pause, Screen::Settings, Screen::Camera, Screen::Controls, Screen::Finish] {
            let mut m = at(s);
            m.focus = 0;
            let mut seen = vec![m.focused().unwrap()];
            for _ in 1..m.items().len() {
                m.nav(Down);
                seen.push(m.focused().unwrap());
            }
            assert_eq!(seen, m.items());
            assert!(seen.len() <= MAX_ROWS);
        }
    }

    #[test]
    fn journal_turns_pages_and_scrolls() {
        let mut m = at(Screen::Title);
        m.open(Screen::Journal);
        assert_eq!(m.items(), [Item::Back], "an empty page");
        m.nav(Back);
        assert_eq!((m.screen(), m.focused()), (Screen::Title, Some(Item::Journal)));
        ENTRIES.iter().for_each(|e| _ = m.story.find(e.key));
        m.nav(Accept);
        let places = ENTRIES.iter().filter(|e| e.page == Page::Places).count();
        assert_eq!((m.items().len(), m.nav(Accept)), (places + 1, None), "an entry can only be read");
        // The focus is always on the screen, and the entry next to it is visible too.
        for i in 1..=places {
            let l = laid(&m);
            m.top = l.first;
            let k = l.rows.iter().position(|r| r.index == i - 1).expect("the focus is visible");
            assert!(k + 1 < l.rows.len() && l.rows[k + 1].index == i, "{i}");
            assert!(l.rows.iter().all(|r| r.hit.bottom() <= 800.0) && l.rows.last().unwrap().item == Item::Back);
            m.nav(Down);
        }
        assert_eq!((m.focused(), m.nav(Left)), (Some(Item::Back), None), "there are no pages further left");
        assert_eq!((m.nav(Right), m.page(), m.focus()), (Some(Action::Moved), Page::Tricks, 0));
        let l = laid(&m);
        assert_eq!((m.pointer(&l, mid(l.tabs[2]), Pointer::Down), m.page()), (Some(Action::Moved), Page::Encounters));
        let l = laid(&m);
        m.pointer(&l, mid(l.rows[3].hit), Pointer::Move);
        assert_eq!((m.focus(), m.nav(Back), m.screen()), (3, Some(Action::Opened), Screen::Title));
    }

    #[test]
    fn mouse() {
        let mut m = at(Screen::Title);
        let l = laid(&m);
        assert_eq!(m.pointer(&l, mid(l.rows[5].hit), Pointer::Move), Some(Action::Moved));
        assert_eq!(m.focus(), 5);
        m.pointer(&l, mid(l.rows[5].hit), Pointer::Down);
        assert_eq!(m.screen(), Screen::Settings);
        assert_eq!(m.pointer(&l, mid(l.rows[2].hit), Pointer::Down), None, "an old layout cannot be clicked");
        let l = laid(&m);
        let row = l.rows.iter().position(|r| r.item == Item::Music).unwrap();
        let c = l.rows[row].control;
        m.pointer(&l, vec2(c.x - 1.0, c.y + c.h * 0.5), Pointer::Down);
        assert_eq!(m.settings.music, 0);
        m.pointer(&l, vec2(c.right() + 300.0, 0.0), Pointer::Drag);
        assert_eq!(m.settings.music, 10, "drags beyond the row as well");
        m.pointer(&l, vec2(c.x, c.y), Pointer::Up);
        assert_eq!(m.pointer(&l, mid(l.rows[0].options[0]), Pointer::Down), Some(Action::Changed(Item::Quality)));
        assert_eq!(m.settings.quality, Quality::Quiet);

        let mut m = at(Screen::Hero);
        let l = laid(&m);
        assert_eq!(m.pointer(&l, mid(l.rows[0].options[1]), Pointer::Down), Some(Action::Changed(Item::Who)));
        assert_eq!((m.screen(), m.story.character), (Screen::Hero, Character::Skier));

        let mut m = at(Screen::Levels);
        let l = laid(&m);
        assert_eq!(m.pointer(&l, l.rows[2].bulb, Pointer::Down), None, "a locked lamp cannot be clicked");
        assert_eq!(m.focused(), Some(Item::Level(LevelId::BearForest)), "but one can read about it");
        assert_eq!(m.pointer(&l, l.rows[0].bulb, Pointer::Down), Some(Action::Play(LevelId::Summit)));
    }
}
