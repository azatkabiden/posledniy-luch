//! Ход игры: какой экран открыт, что делает мир, какая камера, что нажато. Об окне не знает ничего,
//! поэтому один и тот же код играет в окне, на снимках меню и в тестах.
use crate::{
    director::{self, Director, Glance, Shot, Swap, Veil},
    game::{Game, Progress},
    input::{Drive, Held, Pad, key},
    notice,
    paths::Paths,
    stats::Part,
};
use core3d::{
    both,
    daily::Day,
    frame::{Camera, FrameState},
    glam::{Vec2, vec2},
    lang::t,
    level::{EventKind, Goal, LevelId},
    places::PLACES,
    ride::{Conditions, NIGHT, Ride, Weather},
    rig::Bone,
};
use gpu::{CommandBuffer, Gpu, Texture, mtl::*};
use quest::{Carry, Caught, Entry, Order};
use std::{
    sync::{Arc, mpsc::Receiver},
    time::Instant,
};
use ui::{Action, Item, Nav, Notice, Pointer, RideInfo, Screen, Settings, Threat, Ui};

/// С какой частотой нужны кадры прямо сейчас.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    /// Езда: сколько разрешает настройка.
    Full,
    /// Живой фон меню и анимации.
    Calm,
    /// Ничего не движется: только опрос геймпада, кадр рисуется лишь по событию.
    Idle,
}
/// Просьбы к окну.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    Quit,
    Fullscreen(bool),
    /// Изменилась частота кадров.
    Rate,
    /// Сменился язык: у окна другое имя.
    Language,
}

pub struct Session {
    pub ui: Ui,
    pub held: Held,
    pub commands: Vec<Command>,
    pub game: Option<Game>,
    loading: Option<(Receiver<Game>, Arc<Progress>)>,
    paths: Paths,
    director: Director,
    veil: Veil,
    view: Option<FrameState>,
    size: Vec2,
    scale: f32,
    /// Что-то изменилось с последнего кадра, хотя мир стоит.
    dirty: bool,
    /// Насколько камера отвернулась, чтобы показать райдера рядом с меню, 0..1, и камера без этого поворота.
    aside: f32,
    ahead: Option<Camera>,
    /// Секунд после остановки в конце спуска и после пересечения финиша уровня.
    arrived: f32,
    finished: Option<f32>,
    glance: Glance,
    /// В прошлом кадре шла перемотка.
    unwound: bool,
    /// Журнал пополнился, а на диске этого ещё нет.
    unsaved: bool,
    /// The last write of the progress failed: closing the game tries once more.
    owed: bool,
    /// Лавина шла и в прошлом кадре.
    chased: bool,
    /// Просьба системы «уменьшить движение»: действует, пока игрок не решил сам.
    calm: bool,
    /// Этот уровень уже пройден раньше: надписей почти нет.
    known: bool,
    /// Показан новый урок: настройки запишутся, когда езда прервётся, а не посреди неё.
    learned: bool,
    /// Уровень, на который смотрят в меню, и как давно: задержались, значит пора читать его с диска.
    wish: Option<(LevelId, f32)>,
    time: f32,
    /// Следующий кадр снят с другой точки: временное накопление начинается заново.
    cut: bool,
    /// Просьба о снимке и то, что затвор уже сработал: дальше она ждёт первого нарисованного кадра.
    capture: bool,
    armed: bool,
    pub shutter: Option<Photo>,
    /// Вместо игрока едет автопилот (`--auto`).
    pub auto: bool,
    /// Погода, сияние и время суток спуска.
    pub conditions: Conditions,
    /// Дата, названная при запуске, вместо сегодняшней (`--day`).
    pub date: Option<Day>,
    /// Когда в последний раз смотрели на календарь.
    looked: f32,
    /// Ночью над этим спуском сияние. Случается редко, поэтому решается заново в каждой темноте между спусками.
    aurora: bool,
}
/// Снимок, который ждёт GPU: когда командный буфер завершится, его можно записать.
pub struct Photo {
    pub texture: Texture,
    pub path: std::path::PathBuf,
}

impl Session {
    pub fn new(gpu: &Gpu, paths: Paths, settings: Settings, loading: (Receiver<Game>, Arc<Progress>)) -> Self {
        let mut ui = Ui::new(gpu, settings);
        // Файл появляется, как только герой выбран: по нему и видно, что игра уже начата.
        ui.menu.begun = paths.progress().exists();
        ui.menu.story = quest::Progress::load(&paths.progress());
        ui.menu.closet = ui.menu.story.closet();
        Self {
            ui,
            held: Held::default(),
            commands: Vec::with_capacity(4),
            game: None,
            loading: Some(loading),
            paths,
            director: Director::new(),
            veil: Veil::default(),
            view: None,
            size: vec2(1280.0, 800.0),
            scale: 1.0,
            dirty: true,
            aside: 0.0,
            ahead: None,
            arrived: 0.0,
            finished: None,
            glance: Glance::default(),
            unwound: false,
            unsaved: false,
            owed: false,
            chased: false,
            calm: false,
            known: false,
            learned: false,
            wish: None,
            time: 0.0,
            cut: false,
            capture: false,
            armed: false,
            shutter: None,
            auto: false,
            conditions: Conditions::default(),
            date: None,
            looked: f32::MIN,
            aurora: false,
        }
    }

    pub fn resize(&mut self, w: usize, h: usize, scale: f32) {
        self.dirty = true;
        (self.size, self.scale) = (vec2(w as f32, h as f32), scale);
        self.director.side = (w as f32 / h.max(1) as f32 / 1.6).min(1.0);
        if let Some(g) = &mut self.game {
            g.resize(w, h);
        }
    }
    pub fn drawable_mismatch(&self, w: usize, h: usize) -> bool {
        self.size != vec2(w as f32, h as f32)
    }
    pub fn reduce_motion(&mut self, on: bool) {
        self.calm = on;
        let on = self.ui.menu.settings.still.unwrap_or(on);
        self.ui.menu.reduce_motion = on;
        self.director.still = on;
        if let Some(g) = &mut self.game {
            g.apply(&self.ui.menu.settings, false, on);
        }
    }
    pub fn touch(&mut self) {
        self.dirty = true;
    }
    /// Мышь управляет взглядом, а не меню: курсор спрятан.
    pub fn captures_mouse(&self) -> bool {
        matches!(self.ui.menu.screen(), Screen::Ride | Screen::Photo)
    }

    pub fn pace(&self) -> Pace {
        match self.ui.menu.screen() {
            Screen::Ride | Screen::Photo => Pace::Full,
            s if s.is_live() || s == Screen::Loading || self.veil.busy() || self.ui.animating() || self.dirty => Pace::Calm,
            _ => Pace::Idle,
        }
    }

    // ---- ввод ----

    pub fn key(&mut self, code: u16, down: bool, repeat: bool) {
        if !repeat {
            self.held.press(code, down);
        }
        if !down {
            return;
        }
        self.dirty = true;
        match (self.ui.menu.screen(), code) {
            (Screen::Ride, key::R) if !repeat => self.give_up(),
            (Screen::Ride, key::F) if !repeat => self.enter_photo(),
            (Screen::Photo, key::F | key::SPACE | key::ENTER) if !repeat => self.capture = true,
            (Screen::Ride | Screen::Photo, key::ESC) if !repeat => self.nav(Nav::Back),
            (Screen::Ride | Screen::Photo, _) => {}
            (_, key::SPACE | key::ENTER | key::ENTER2 | key::ESC) if repeat => {}
            (_, code) => {
                if let Some(n) = crate::input::nav(code) {
                    self.nav(n);
                }
            }
        }
    }
    pub fn nav(&mut self, n: Nav) {
        let a = self.ui.menu.nav(n);
        self.act(a);
    }
    pub fn pointer(&mut self, p: Vec2, what: Pointer) {
        self.held.on_pad = false;
        if self.ui.menu.screen() == Screen::Photo {
            self.capture |= what == Pointer::Down;
            return;
        }
        let a = self.ui.pointer(p, what);
        self.dirty |= a.is_some();
        self.act(a);
    }
    pub fn pad(&mut self, pad: Pad, dt: f32) {
        let lost = self.held.on_pad && !pad.connected;
        let step = self.held.poll(pad, dt);
        match self.ui.menu.screen() {
            Screen::Ride => {
                // Сел или отключился геймпад, которым управляли: райдер не должен ехать сам по себе.
                if lost || self.held.pad_pressed(|p| p.menu) {
                    self.nav(Nav::Back);
                } else if self.held.pad_pressed(|p| p.y) {
                    self.give_up();
                } else if self.held.pad_pressed(|p| p.dpad.y > 0.5) {
                    self.enter_photo();
                }
            }
            Screen::Photo => {
                self.capture |= self.held.pad_pressed(|p| p.a);
                if self.held.pad_pressed(|p| p.b || p.menu) {
                    self.nav(Nav::Back);
                }
            }
            _ => {
                if let Some(n) = step {
                    self.dirty = true;
                    self.nav(n);
                }
            }
        }
    }
    /// Окно потеряло фокус: спуск ставится на паузу, клавиши отпускаются.
    pub fn blur(&mut self) {
        self.held.release_all();
        if self.ui.menu.screen() == Screen::Ride {
            self.nav(Nav::Back);
        }
    }
    /// Полноэкранный режим сменили не из меню (зелёная кнопка, Cmd+Ctrl+F, F11).
    pub fn fullscreen_changed(&mut self, on: bool) {
        self.dirty = true;
        if self.ui.menu.settings.fullscreen != on {
            self.ui.menu.settings.fullscreen = on;
            self.save();
        }
    }

    /// Спуск, каким его сейчас выбрал игрок. Уровень игра знает сама.
    fn choice(&self) -> Ride {
        Ride { hero: self.ui.menu.story.character, mode: self.ui.menu.settings.mode, conditions: self.sky(), goal: self.ui.menu.daily.map(|d| d.goal), ..Ride::default() }
    }
    /// Время, погода и сияние: названное при запуске важнее выбранного в меню.
    fn sky(&self) -> Conditions {
        let (asked, menu) = (self.conditions, &self.ui.menu);
        if let Some(d) = &menu.daily {
            let c = d.conditions();
            return if asked == Conditions::default() { c } else { asked };
        }
        let mut c = asked;
        if menu.settings.night && menu.night_open() {
            c.tod = asked.tod.or(Some(NIGHT));
        }
        if asked.weather == Weather::Clear {
            (c.weather, c.power) = (menu.settings.weather, menu.settings.weather.usual());
        }
        if self.aurora && c.is_night() {
            c.aurora = asked.aurora.max(1.0);
        }
        c
    }
    /// Одна ночь из четырёх.
    fn draw_lots(&mut self) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u32 ^ d.as_secs() as u32);
        self.aurora = core3d::noise::hash2i((now & 0xffff) as i32, (now >> 16) as i32, 7) < 0.25;
    }
    /// С какого участка и с каким счётом поедет долгий спуск; у обычного уровня пусто.
    fn part(&self, id: LevelId) -> Option<(LevelId, Carry)> {
        let story = &self.ui.menu.story;
        id.is_trip().then(|| story.trip(story.character).unwrap_or((id.info().parts[0], Carry::default())))
    }
    /// День сменяется в полночь, даже если меню открыто с вечера.
    fn look_at_calendar(&mut self) {
        self.looked = self.time;
        let (y, m, d) = crate::system::today();
        if let Some(today) = self.date.or_else(|| Day::new(y, m, d)) {
            self.ui.menu.today = today;
        }
    }
    fn enter_photo(&mut self) {
        self.ui.menu.open(Screen::Photo);
        self.act(Some(Action::EnterPhoto));
    }
    fn save(&self) {
        self.paths.save_settings(&self.ui.menu.settings);
    }

    /// Находки ложатся на диск, когда спуск не идёт: запись посреди езды дёрнула бы кадр.
    fn save_finds(&mut self) {
        if std::mem::take(&mut self.unsaved) {
            self.save_story();
        }
    }
    /// Игра закрывается.
    pub fn close(&mut self) {
        self.unsaved |= self.owed;
        self.save_finds();
    }
    fn save_story(&mut self) {
        let done = self.ui.menu.story.save(&self.paths.progress());
        self.owed = done.is_err();
        if let Err(e) = done {
            both!(eprintln!, "прогресс не сохранился: {e}", "progress was not saved: {e}");
        }
    }
    /// Застрял или передумал: обратно на трассу.
    fn give_up(&mut self) {
        if self.game.as_mut().is_some_and(Game::give_up) {
            self.veil.start(Swap::Respawn);
        }
    }

    fn act(&mut self, a: Option<Action>) {
        let Some(a) = a else { return };
        self.dirty = true;
        if a == Action::EnterPhoto && self.veil.busy() {
            // Темно: место съёмки вот-вот подменят.
            _ = self.ui.menu.nav(Nav::Back);
            return;
        }
        if matches!(a, Action::Play(_) | Action::Restart | Action::Home) {
            // Прошлый спуск закончен: его финиш не должен открыться ещё раз, пока темнеет.
            (self.arrived, self.finished) = (0.0, None);
        }
        match a {
            Action::Play(id) => {
                // Спуск дня это прогулка в сторону: «Продолжить» ведёт туда же, куда вело.
                let daily = self.ui.menu.daily.is_some();
                let aside = if daily { self.ui.menu.settings.aside } else { (!id.info().story).then_some(id) };
                if self.ui.menu.settings.aside != aside {
                    self.ui.menu.settings.aside = aside;
                    self.save();
                }
                let (from, ride) = (self.part(id), self.choice());
                match &mut self.game {
                    // Уже стоит на этом старте и под тем же небом: просто поехали. Другое небо меняется в темноте.
                    Some(g) if g.fresh(id) && g.stands(id, from) && !self.veil.busy() && g.ride_info().conditions == ride.conditions => {
                        g.forget();
                        g.set_ride(ride);
                        self.begin(true);
                    }
                    Some(g) if g.stands(id, from) => self.veil.start(Swap::Restart),
                    _ => self.veil.start(Swap::Load(id)),
                }
            }
            Action::Restart => {
                // Долгий спуск начинают сначала с самой вершины, где бы ни остановились.
                // It may still be loading: then the first part is built instead of the interrupted one.
                let id = self.game.as_ref().and_then(|g| g.level().or(g.coming().map(|c| c.0))).filter(|id| id.is_trip());
                if id.is_some() {
                    self.ui.menu.story.set_trip(self.ui.menu.story.character, None);
                    self.save_story();
                }
                self.veil.start(match id {
                    Some(id) if self.game.as_ref().is_some_and(|g| !g.stands(id, self.part(id))) => Swap::Load(id),
                    _ => Swap::Restart,
                });
            }
            Action::Home => self.veil.start(Swap::Home),
            Action::Chosen => self.save_story(),
            Action::Resume => {}
            Action::EnterPhoto => {
                self.director.cut_to(Shot::Photo, false);
                self.ui.hud.pad = self.held.on_pad;
                self.ui.hud.enter_photo();
            }
            Action::LeavePhoto => {
                self.ui.hud.leave_photo();
                // Полёт мог закончиться далеко, поэтому к райдеру камера возвращается сразу.
                self.director.cut_to(Shot::Ride, false);
                self.cut = true;
            }
            Action::Quit => self.commands.push(Command::Quit),
            Action::Changed(Item::Who) => {
                // В первый раз выбор ещё надо подтвердить, дальше он действует сразу.
                if self.ui.menu.begun {
                    self.save_story();
                }
                self.veil.start(Swap::Hero);
            }
            Action::Changed(Item::Outfit) => {
                if self.ui.menu.begun {
                    self.save_story();
                }
            }
            Action::Changed(item) => {
                self.save();
                if item == Item::Hour {
                    self.draw_lots();
                }
                if matches!(item, Item::Mode(_) | Item::Hour | Item::Sky) {
                    self.agree();
                }
                match item {
                    Item::Fullscreen => self.commands.push(Command::Fullscreen(self.ui.menu.settings.fullscreen)),
                    Item::Rate => self.commands.push(Command::Rate),
                    Item::Language => self.commands.push(Command::Language),
                    Item::Still => self.reduce_motion(self.calm),
                    _ => {}
                }
                if let Some(g) = &mut self.game {
                    g.apply(&self.ui.menu.settings, item == Item::Quality, self.ui.menu.reduce_motion);
                }
            }
            Action::Moved | Action::Opened => {}
        }
        if let Some(g) = &mut self.game {
            g.sound(a);
        }
    }

    // ---- кадр ----

    fn finish_loading(&mut self) {
        let Some((rx, progress)) = &self.loading else { return };
        // Полоса не дёргается: догоняет настоящий ход плавно и доходит до конца только с готовым миром.
        let p = &mut self.ui.menu.progress;
        *p += (progress.get() * 0.97 - *p).max(0.0) * 0.08;
        let Ok(mut g) = rx.try_recv() else { return };
        *p = 1.0;
        g.resize(self.size.x as usize, self.size.y as usize);
        g.ghost.home = Some(self.paths.cache());
        self.game = Some(g);
        self.loading = None;
        self.settle();
        self.draw_lots();
        self.agree();
        self.ui.menu.open(Screen::Title);
    }

    /// Новый уровень на месте: сообщить о нём меню, надписям и настройкам.
    fn settle(&mut self) {
        let Some(g) = &mut self.game else { return };
        let menu = &mut self.ui.menu;
        g.apply(&menu.settings, false, menu.reduce_motion);
        menu.playing = g.level().unwrap_or(menu.playing);
        if let (Some(w), Some(d)) = (g.world(), g.data()) {
            let phrases = d.events.iter().filter_map(|e| if let EventKind::Hint(p) = e.kind { Some(p) } else { None });
            // Долгий спуск весь впереди: имена всех его мест готовятся сразу, ведь темноты на пути больше не будет.
            let parts = g.ride_info().parts();
            let names = w.landmarks.iter().map(|l| l.name).filter(|_| parts.is_empty());
            let along = PLACES.iter().filter(|p| parts.contains(&p.level)).map(|p| p.name);
            self.ui.set_level(names.chain(along), phrases, if parts.is_empty() { &d.goals } else { &[] });
            // Сейчас темно или открыто меню: лучшее время встретиться со шрифтом.
            while self.ui.warm() {}
        }
        self.cut = true;
    }
    /// Донести выбор игрока до всех частей игры.
    fn agree(&mut self) {
        let ride = self.choice();
        if let Some(g) = &mut self.game {
            g.set_ride(ride);
        }
    }
    /// Поехали с места старта.
    pub fn begin(&mut self, soft: bool) {
        self.ui.hud.restart();
        if let Some(d) = &self.ui.menu.daily {
            self.ui.set_goal(d.goal);
            while self.ui.warm() {}
        }
        // О новых нарядах говорит финиш. Не доехал до него: скажет следующий.
        if self.ui.menu.report.take().is_some() {
            self.ui.menu.closet = self.ui.menu.story.closet();
        }
        self.ui.menu.finds.clear();
        self.ui.menu.story.reserve();
        (self.arrived, self.finished, self.chased) = (0.0, None, false);
        self.recall();
        self.glance.stop();
        self.director.cut_to(Shot::Ride, soft);
        if let Some(g) = &mut self.game {
            g.launch(!soft);
        }
    }
    fn recall(&mut self) {
        self.known = self.ui.menu.story.best(self.ui.menu.playing).done;
    }
    /// Подмена в полной темноте.
    fn swap(&mut self, s: Swap) {
        if matches!(s, Swap::Restart | Swap::Home | Swap::Load(_)) {
            self.draw_lots();
        }
        self.agree();
        self.save_finds();
        let Some(g) = &mut self.game else { return };
        self.cut = true;
        self.glance.stop();
        match s {
            Swap::Respawn => g.respawn(),
            Swap::Return(p) => g.return_to(p),
            Swap::Restart => {
                g.restart();
                g.forget();
                self.begin(false);
            }
            Swap::Home => {
                g.restart();
                self.director.cut_to(Shot::Top, false);
            }
            Swap::Load(id) => {
                let story = &self.ui.menu.story;
                let from = id.is_trip().then(|| story.trip(story.character).unwrap_or((id.info().parts[0], Carry::default())));
                g.leave_for(id, from);
                self.veil.hold = true;
            }
            Swap::Hero => {}
        }
    }
    /// Уровень собрался в темноте: встать на старт и осветить.
    fn arrive(&mut self) {
        let Some(g) = &mut self.game else { return };
        if g.arrive() {
            self.veil.hold = false;
            self.agree();
            self.settle();
            // Пока грузилось, игрок мог уйти в главное меню и дальше в настройки.
            if self.ui.menu.screen() == Screen::Ride || self.ui.menu.resting() {
                self.begin(false);
            } else {
                self.director.cut_to(Shot::Top, false);
            }
        }
        // Доля готовности неизвестна: гирлянда загорается быстро и дальше всё медленнее.
        self.ui.wait = self.game.as_ref().and_then(Game::coming).map(|(id, secs)| (id.title(), 1.0 - (-secs / 2.2).exp()));
    }
    /// Сказать игроку, если в этом режиме вообще говорят.
    fn tell(&mut self, n: Option<Notice>) {
        if let Some(n) = n
            && self.game.as_ref().is_some_and(|g| g.ride_info().mode.info().words)
        {
            self.ui.hud.post(n);
        }
    }
    /// Записать в журнал и помнить до финиша. Правда, если это новое.
    fn find(&mut self, e: &'static Entry) -> bool {
        let new = self.ui.menu.story.find(e.key);
        if new {
            self.unsaved = true;
            self.ui.menu.finds.push(e);
        }
        new
    }
    /// Просьбы уровня и новости о трюках.
    fn listen(&mut self) {
        let Some(g) = &mut self.game else { return };
        let back = g.rewinding().then(|| g.stock());
        if let Some(t) = g.take_trick() {
            let new = t.kinds.iter().fold(false, |new, e| self.find(e) && !e.small || new);
            self.tell(notice::trick(&t, new));
        }
        if let Some(k) = back {
            self.tell(Some(Notice::Rewind(k)));
        }
        while let Some(g) = &mut self.game
            && let Some(o) = g.take_order()
        {
            match o {
                Order::Hint(p) => self.tell(Some(notice::phrase(p))),
                // Слов нет: маяк вспыхивает сам.
                Order::CheckpointReached(_) => g.cue(audio::Cue::Checkpoint),
                Order::GoalDone(goal) => {
                    g.cue(audio::Cue::Goal);
                    self.tell(Some(Notice::Goal(goal)));
                }
                Order::GoalHalf(a) => self.tell(notice::half(a)),
                // Последний шаг виден на паузе, а в пути он только торопил бы.
                Order::GoalLast(_) => {}
                Order::Fell => self.tell(Some(Notice::Fall)),
                Order::Met(e) => {
                    if self.find(e) {
                        self.tell(notice::found(e));
                    }
                }
                Order::ReturnTo(c, why) => {
                    if matches!(why, Caught::Bear | Caught::Avalanche) {
                        g.cue(audio::Cue::Caught);
                    }
                    self.veil.start(Swap::Return(c.progress));
                }
                Order::Finished(mut r) => {
                    // Вольная гора финиша не объявляет: едут, пока не остановятся.
                    let course = r.level.info().course;
                    if course {
                        g.cue(audio::Cue::Finish);
                    }
                    let menu = &mut self.ui.menu;
                    if r.level.is_trip() {
                        menu.story.set_trip(r.character, None);
                    }
                    let record = menu.story.record(&mut r);
                    if let Some(d) = menu.daily.filter(|d| course && d.level == r.level) {
                        menu.story.ridden(&d);
                    }
                    (menu.report, menu.asked) = (Some((r, record)), None);
                    self.finished = course.then_some(0.0);
                    self.unsaved = false;
                    self.save_story();
                }
            }
        }
    }

    /// Сразу открыть экран для снимка: без переходов и ввода.
    pub fn stage(&mut self, s: Screen) {
        let shot = match s {
            Screen::Title | Screen::Levels | Screen::Modes | Screen::Journal => Shot::Top,
            Screen::Hero => Shot::Hero,
            Screen::Finish => Shot::Fire,
            _ => Shot::Ride,
        };
        self.director.cut_to(shot, false);
        self.cut = true;
        self.recall();
        self.ui.menu.open(s);
        if s == Screen::Photo {
            self.act(Some(Action::EnterPhoto));
        }
    }
    /// Снимок рисует кадр дважды и занимает два места в кольцах буферов: ему нужна почти пустая очередь.
    pub fn wants_capture(&self) -> bool {
        self.capture
    }

    fn turning(&self) -> bool {
        self.aside != menu_over(self.ui.menu.screen()) as u32 as f32
    }

    /// Продвинуть игру на `dt`. Возвращает false, если рисовать новый кадр незачем.
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.game.is_none() {
            self.finish_loading();
        }
        let (dark, swap) = self.veil.update(dt);
        self.ui.veil = dark;
        if let Some(s) = swap {
            self.swap(s);
        }
        self.arrive();
        self.ui.veil = self.ui.veil.max(self.game.as_ref().map_or(0.0, Game::dark));
        if let Some(saved) = crate::photo::outcome() {
            self.ui.hud.say(if saved { self.paths.saved_to() } else { t("Снимок не записался. Проверь место на диске", "The photo wasn’t saved. Check your disk space") });
            self.dirty = true;
        }
        if self.time - self.looked > 1.0 {
            self.look_at_calendar();
        }
        let screen = self.ui.menu.screen();
        if screen != Screen::Ride {
            self.save_finds();
        }
        if screen == Screen::Pause {
            self.ui.menu.ride = self.game.as_ref().and_then(Game::report);
        }
        if screen == Screen::Rest
            && let Some(e) = quest::journal::entry("meet-campfire")
        {
            self.find(e);
        }
        let live = screen.is_live() || swap.is_some();
        let moving = live || matches!(screen, Screen::Photo | Screen::Loading) || self.veil.busy() || self.ui.animating() || self.turning();
        if !moving && !self.dirty {
            return false;
        }
        self.dirty = false;

        self.time += dt;
        self.browse(screen, dt);
        self.held.air = self.game.as_ref().is_some_and(|g| !g.state().contact.grounded);
        let drive = self.held.take(dt, self.ui.menu.settings.invert);
        if screen != Screen::Ride && std::mem::take(&mut self.learned) {
            self.save();
        }
        if screen != Screen::Ride {
            self.held.in_menu();
        }
        let resting = self.ui.menu.resting();
        if let Some(g) = &mut self.game {
            g.set_paused(resting);
            g.freeze(!live && !resting);
            // В темноте смены спуска перематывать нечего: прошлое сейчас исчезнет.
            g.hold_back(drive.back && screen == Screen::Ride && !self.veil.starting());
            if live && g.level().is_some() {
                if screen != Screen::Ride {
                    g.wait(dt);
                } else if self.auto {
                    g.autopilot(dt);
                } else {
                    g.ride(&drive, dt);
                }
            }
        }
        if let Some(at) = self.game.as_mut().and_then(Game::take_crossing) {
            // Дальше прерванный спуск продолжится отсюда. На диск это ляжет, когда езда прервётся.
            let story = &mut self.ui.menu.story;
            story.set_trip(story.character, Some(at));
            self.unsaved = true;
        }
        if live {
            self.listen();
        }
        if live && screen == Screen::Ride {
            if self.game.as_ref().is_some_and(Game::rewinding) {
                self.unwinding(&drive, dt);
            } else {
                self.riding(&drive, dt);
            }
        }
        self.film(&drive, live, screen, dt);
        if self.capture && !self.armed {
            self.armed = self.ui.flash == 0.0;
            self.capture = self.armed;
            if self.armed {
                self.ui.flash = 1.0;
            }
        }
        let begin = Instant::now();
        self.ui.frame(dt, self.size, self.scale);
        if let Some(g) = &mut self.game {
            g.cost.add(Part::Ui, begin);
        }
        true
    }

    /// Меню: камера следует за экраном, а уровень, на котором задержался выбор, читается заранее.
    fn browse(&mut self, screen: Screen, dt: f32) {
        let shot = match screen {
            Screen::Title | Screen::Levels | Screen::Modes | Screen::Journal => Shot::Top,
            Screen::Hero => Shot::Hero,
            _ => self.director.shot(),
        };
        if shot != self.director.shot() && !self.veil.busy() {
            self.director.cut_to(shot, true);
        }
        let want = self.ui.menu.wanted();
        let from = want.and_then(|id| self.part(id));
        self.wish = want.map(|id| (id, self.wish.filter(|w| w.0 == id).map_or(0.0, |w| w.1 + dt)));
        if let (Some((id, secs)), Some(g)) = (self.wish, &mut self.game)
            && secs > 0.35
        {
            g.prepare(from.map_or(id, |f| f.0));
        }
    }

    /// Кадр перемотки: всё, что было решено о будущем, отменяется.
    fn unwinding(&mut self, drive: &Drive, dt: f32) {
        self.veil.cancel();
        self.glance.stop();
        (self.arrived, self.chased) = (0.0, true);
        // Финиш остаётся пересечённым, только если лента до него не дошла.
        self.finished = None;
        self.unwound = true;
        // Строка с запасом живёт и сейчас, остальным словам не время.
        if let Some(g) = self.game.as_ref().filter(|g| g.ride_info().mode.info().words) {
            let menu = &mut self.ui.menu;
            let info = RideInfo { ahead: true, known: self.known, captions: menu.settings.captions, tod: g.state().tod, pad: drive.pad, ..RideInfo::default() };
            self.learned |= self.ui.hud.ride(dt, &info, &mut menu.settings.seen);
        }
    }
    /// Езда: надписи в пути и конец спуска.
    fn riding(&mut self, drive: &Drive, dt: f32) {
        let Some(g) = &self.game else { return };
        if g.world().is_none() {
            return;
        }
        let (s, a) = (g.state(), g.actors());
        let rider = s.pose.pos(Bone::Board);
        let c = s.camera;
        let right = c.dir.cross(c.up).normalize_or_zero();
        let side = |p: core3d::glam::Vec3| (p - rider).normalize_or_zero().dot(right);
        let bear = a.bear.map_or(Threat::default(), |b| Threat { level: b.threat, side: side(b.pos), snow: false });
        let slide = a.avalanche.map_or(Threat::default(), |v| Threat { level: v.threat, side: side(v.front), snow: true });
        // Лавина накатила первый раз: один короткий взгляд назад. Момент выбирает погоня, чтобы не мешать прыжку.
        if let Some(v) = &a.avalanche {
            let at = v.front + core3d::glam::Vec3::Y * v.height * 0.45;
            if !self.chased && g.looming() && s.contact.grounded && !s.tumbling && !self.veil.busy() {
                self.chased = true;
                if !self.director.still {
                    self.glance.start(at);
                }
            }
            self.glance.follow(at);
        }
        self.chased &= a.avalanche.is_some();
        let (ahead, left) = g.outlook();
        let (level, calm) = (g.ride_info().level.info(), g.ride_info().trip.is_some());
        let info = RideInfo {
            speed: s.velocity.length(),
            airborne: !s.contact.grounded,
            grinding: g.grinding(),
            steering: drive.steer.abs() > 0.3,
            pitching: drive.pitch.abs() > 0.3,
            jumping: drive.jump,
            grabbing: drive.grab,
            tumbling: s.tumbling,
            lessons: level.lessons && !calm,
            rails: !calm && level.goals.iter().any(|g| matches!(g, Goal::Grind(_))),
            ahead,
            left,
            known: self.known,
            captions: self.ui.menu.settings.captions,
            tod: s.tod,
            threat: if slide.level > bear.level { slide } else { bear },
            pad: drive.pad,
        };
        let resumed = std::mem::take(&mut self.unwound);
        if resumed {
            self.finished = (g.over() && g.ride_info().level.info().course).then_some(0.0);
            if !g.over() {
                self.ui.menu.report = None;
            }
        }
        let parked = g.at_finish();
        let words = g.ride_info().mode.info().words;
        let menu = &mut self.ui.menu;
        if words {
            self.learned |= self.ui.hud.ride(dt, &info, &mut menu.settings.seen);
        }
        self.arrived = if parked { self.arrived + dt } else { 0.0 };
        self.finished = self.finished.map(|t| t + dt);
        // Дать остановиться и посмотреть вокруг, прежде чем что-то предлагать.
        if self.arrived > 1.4 || self.finished.is_some_and(|t| t > 6.0) {
            menu.open(Screen::Finish);
            self.director.cut_to(Shot::Fire, true);
        }
    }

    /// Камера и состояние этого кадра.
    fn film(&mut self, drive: &Drive, live: bool, screen: Screen, dt: f32) {
        let Some(g) = &self.game else { return };
        let Some(world) = g.world() else { return };
        let mut v = *g.state();
        if !live {
            // Мир замер: время не идёт ни для снега, ни для ветра.
            v.dt = 0.0;
        }
        let cut = std::mem::take(&mut self.cut) || (live && v.camera.cut) || self.view.is_none();
        let turn = menu_over(screen) as u32 as f32;
        self.aside += (turn - self.aside).clamp(-dt / 0.35, dt / 0.35);
        if self.director.still {
            self.aside = turn;
        }
        let rider = v.pose.pos(Bone::Pelvis);
        if live || cut || screen == Screen::Photo {
            v.camera = self.director.camera(dt, v.camera, rider, world, drive);
            if screen == Screen::Ride {
                v.camera = self.glance.apply(v.camera, rider, world, drive.look.length(), dt);
                if self.ui.menu.settings.shake(self.ui.menu.reduce_motion) {
                    v.camera = director::shake(v.camera, g.rumble(), self.time);
                }
            }
        } else if let Some(c) = self.ahead {
            v.camera = c;
        }
        self.ahead = Some(v.camera);
        if self.aside > 0.0 {
            let k = core3d::atmosphere::smooth(self.aside);
            v.camera = director::aside(v.camera, rider, self.size.x / self.size.y, k);
        }
        v.camera.cut = cut;
        self.view = Some(v);
    }

    /// Записать кадр в командный буфер.
    pub fn render(&mut self, gpu: &Gpu, cb: &CommandBuffer, target: &Texture) {
        let (Some(g), Some(v)) = (&mut self.game, &self.view) else {
            return overlay_only(cb, &mut self.ui, target);
        };
        // Герой в мире сменится только в темноте, а наряд до тех пор спрашивается для прежнего.
        g.dress(self.ui.menu.look(g.ride_info().hero));
        if std::mem::take(&mut self.armed) {
            self.capture = false;
            // Тот же миг без интерфейса и вспышки.
            let (w, h) = (target.width(), target.height());
            let t = gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
            g.render(cb, v, None, &t);
            self.shutter = Some(Photo { texture: t, path: self.paths.next_photo() });
        }
        g.render(cb, v, Some(&mut self.ui), target);
    }
}

/// Широкие списки: райдер отходит из-под них вправо.
fn menu_over(s: Screen) -> bool {
    matches!(s, Screen::Pause | Screen::Settings | Screen::Camera | Screen::Controls | Screen::Levels | Screen::Modes | Screen::Journal)
}

/// Пока мира нет, интерфейс рисуется сам, поверх пустого кадра.
pub fn overlay_only(cb: &CommandBuffer, ui: &mut Ui, target: &Texture) {
    let rp = MTLRenderPassDescriptor::new();
    let c = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
    c.setTexture(Some(target));
    c.setLoadAction(MTLLoadAction::Clear);
    c.setClearColor(MTLClearColor { red: 0.1, green: 0.09, blue: 0.19, alpha: 1.0 });
    c.setStoreAction(MTLStoreAction::Store);
    let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
    ui.draw(&e);
    e.endEncoding();
}

#[cfg(test)]
mod tests {
    use super::*;
    use core3d::level::{Character, STORY};
    use std::sync::mpsc;

    /// Своя папка настроек и прогресса, а миры и модели берутся из общего кеша.
    fn start(name: &str, id: LevelId) -> (Session, std::path::PathBuf) {
        let gpu = Gpu::new();
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("cache")).unwrap();
        let settings = Settings { aside: (!id.info().story).then_some(id), ..Settings::default() };
        let game = Game::load(&gpu, &Paths::find().cache(), &settings, Ride::new(id, Character::default()), (640, 400), true, &Progress::default());
        let (tx, rx) = mpsc::channel();
        tx.send(game).unwrap_or_else(|_| panic!());
        let mut s = Session::new(&gpu, Paths::at(root.clone()), settings, (rx, Arc::default()));
        s.resize(640, 400, 1.0);
        run(&mut s, 0.5);
        assert_eq!(s.ui.menu.screen(), Screen::Title);
        (s, root)
    }
    fn run(s: &mut Session, secs: f32) {
        (0..(secs * 60.0) as u32).for_each(|_| _ = s.tick(1.0 / 60.0));
    }
    fn press(s: &mut Session, k: u16) {
        s.key(k, true, false);
        s.key(k, false, false);
    }
    /// Дождаться, пока уровень соберётся: это настоящее время, а не время игры.
    fn lit(s: &mut Session) {
        let since = Instant::now();
        while s.veil.busy() && since.elapsed().as_secs() < 120 {
            s.tick(1.0 / 60.0);
            std::thread::sleep(std::time::Duration::from_millis(if s.veil.hold { 5 } else { 0 }));
        }
        assert!(!s.veil.busy());
    }
    fn rider(s: &Session) -> core3d::glam::Vec3 {
        s.view.unwrap().pose.pos(Bone::Pelvis)
    }
    /// Автопилот до экрана финиша. Возвращает секунды.
    fn descend(s: &mut Session) -> f32 {
        s.auto = true;
        let mut secs = 0.0;
        while s.ui.menu.screen() == Screen::Ride && secs < 600.0 {
            run(s, 1.0);
            secs += 1.0;
        }
        s.auto = false;
        assert_eq!(s.ui.menu.screen(), Screen::Finish, "за {secs} с не доехал");
        secs
    }

    /// Свободный спуск без окна: старт, пауза, фото, возврат на трассу, костёр и главное меню.
    /// Собирает настоящий мир, поэтому запускается отдельно: `./x test -p app --release -- --include-ignored`.
    #[test]
    #[ignore = "собирает мир"]
    fn whole_descent() {
        let (mut s, root) = start("luch-test-free", LevelId::Free);
        s.ui.menu.begun = true;
        let top = rider(&s);
        run(&mut s, 3.0);
        assert!(rider(&s).distance(top) < 0.5, "на вершине райдер стоит");

        press(&mut s, key::SPACE);
        run(&mut s, 5.0);
        assert_eq!(s.ui.menu.screen(), Screen::Ride);
        assert!(s.view.unwrap().velocity.length() > 2.0, "после старта едет сам");

        s.blur();
        run(&mut s, 0.8);
        assert_eq!((s.ui.menu.screen(), s.pace()), (Screen::Pause, Pace::Idle), "без фокуса пауза и тишина");
        assert!(!s.tick(0.01), "замерший кадр не рисуется");
        let (still, eye) = (rider(&s), s.view.unwrap().camera.eye);
        press(&mut s, key::ESC);

        press(&mut s, key::F);
        s.held.press(key::W, true);
        run(&mut s, 1.0);
        let v = s.view.unwrap();
        assert!(v.camera.eye.distance(eye) > 1.0 && rider(&s) == still, "камера летит, райдер замер");
        s.held.press(key::W, false);
        press(&mut s, key::ESC);
        assert_eq!(s.ui.menu.screen(), Screen::Ride);

        press(&mut s, key::R);
        run(&mut s, 1.0);
        assert_eq!(s.ui.veil, 0.0);

        descend(&mut s);
        let (r, record) = s.ui.menu.report.expect("итог вольной горы");
        println!("свободный: {:.0} с, полёт {:.1} с, перила {:.0} м, подряд {}", r.time, r.air, r.rail, r.combo);
        assert!(record && r.time > 100.0 && s.ui.menu.finds.len() >= 4, "{r:?}");
        let saved = quest::Progress::load(&s.paths.progress());
        assert_eq!(saved.record_of(LevelId::Free, Character::Snowboarder).air, (r.air * 100.0).round() / 100.0);
        assert!(["place-top", "place-bonfire-square"].iter().all(|k| saved.has_found(k)) && !saved.best(LevelId::Free).done);
        run(&mut s, 4.0);
        // «Ещё раз» сразу едет, а пауза ведёт в главное меню.
        press(&mut s, key::ENTER);
        lit(&mut s);
        assert_eq!(s.ui.menu.screen(), Screen::Ride);
        assert!(rider(&s).distance(top) < 5.0, "снова на вершине");
        press(&mut s, key::ESC);
        (0..4).for_each(|_| press(&mut s, key::DOWN));
        press(&mut s, key::ENTER);
        lit(&mut s);
        assert_eq!(s.ui.menu.screen(), Screen::Title);
        assert!(rider(&s).distance(top) < 1.0);
        let _ = std::fs::remove_dir_all(root);
    }

    /// История без окна: герой, карта, пять уровней подряд с погонями, прогресс на диске.
    #[test]
    #[ignore = "собирает мир"]
    fn whole_story() {
        let (mut s, root) = start("luch-test-story", LevelId::Summit);
        press(&mut s, key::ENTER);
        assert_eq!(s.ui.menu.screen(), Screen::Hero);
        press(&mut s, key::RIGHT);
        press(&mut s, key::LEFT);
        press(&mut s, key::RIGHT);
        run(&mut s, 3.0);
        press(&mut s, key::ENTER);
        assert_eq!(s.ui.menu.screen(), Screen::Levels);
        run(&mut s, 1.0);
        press(&mut s, key::ENTER);
        lit(&mut s);

        let mut returned = 0;
        for id in STORY {
            assert_eq!(s.game.as_ref().unwrap().level(), Some(id));
            assert_eq!(s.ui.menu.playing, id);
            run(&mut s, 4.0);
            assert!(s.view.unwrap().velocity.length() > if matches!(id, LevelId::Summit | LevelId::Torchlight) { 2.0 } else { 5.0 }, "{id:?}: едет");
            let (lo, hi) = id.tod();
            let tod = s.view.unwrap().tod;
            assert!(tod >= lo - 1e-4 && tod <= lo + 0.3 * (hi - lo) + 1e-4, "{id:?}: время суток продолжается, {tod}");
            // Возврат к контрольной точке: темнота, перестановка, едет дальше.
            s.auto = true;
            run(&mut s, 60.0);
            s.auto = false;
            let far = s.game.as_ref().unwrap().progress();
            press(&mut s, key::R);
            run(&mut s, 0.1);
            assert!(s.veil.busy() || s.ui.menu.screen() != Screen::Ride, "{id:?}: R ведёт к контрольной точке");
            lit(&mut s);
            assert!(s.game.as_ref().unwrap().progress() <= far + 0.02);

            descend(&mut s);
            let (r, record) = s.ui.menu.report.expect("итог");
            assert!(record && r.level == id && r.character == Character::Skier && r.time > 40.0, "{r:?}");
            returned += r.returns;
            assert!(s.ui.menu.story.best(id).done);
            println!("{id:?}: {:.0} с, огоньков {} из {}, падений {}, возвратов {}", r.time, r.lights, r.lights_total, r.falls, r.returns);
            run(&mut s, 2.0);
            if id.next().is_some() {
                press(&mut s, key::ENTER);
                assert_eq!(s.ui.menu.screen(), Screen::Ride);
                lit(&mut s);
            }
        }
        assert!(returned >= STORY.len() as u16);
        // Второй запуск: герой помнится, продолжение там, где остались цели, а журнал помнит всех, кто встретился.
        let saved = quest::Progress::load(&Paths::at(root.clone()).progress());
        assert_eq!(saved.character, Character::Skier);
        assert!(saved.current().info().goals.len() as u32 > saved.best(saved.current()).goals.count_ones());
        println!("журнал: {:?}, дальше {:?}", saved.found().collect::<Vec<_>>(), saved.current());
        for k in ["meet-bear", "meet-pine", "meet-avalanche", "meet-logs", "meet-groomer", "meet-sleigh", "meet-fireworks", "place-needle", "place-street-rails"] {
            assert!(saved.has_found(k), "{k}");
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// Поймал медведь, кнопка перемотки: темноты и возврата нет, райдер снова едет. Потом повтор без ожидания.
    #[test]
    #[ignore = "собирает мир"]
    fn rewind_undoes_a_catch_and_retry_is_instant() {
        let (mut s, root) = start("luch-test-rewind", LevelId::BearForest);
        s.ui.menu.begun = true;
        s.ui.menu.open(Screen::Ride);
        s.act(Some(Action::Play(LevelId::BearForest)));
        lit(&mut s);
        s.auto = true;
        while s.game.as_ref().unwrap().actors().bear.is_none_or(|b| b.gap > 20.0 || b.gap < 0.0) {
            run(&mut s, 0.1);
        }
        s.auto = false;
        s.held.press(key::DOWN, true);
        while !s.veil.busy() {
            run(&mut s, 0.02);
        }
        let hit = rider(&s);
        s.held.press(key::DOWN, false);
        s.held.press(key::TAB, true);
        run(&mut s, 2.5);
        assert!(s.game.as_ref().unwrap().rewinding() && !s.veil.busy() && s.ui.veil == 0.0);
        assert!(matches!(s.ui.hud.line(), Some((Notice::Rewind(_), a)) if a > 0.9), "запас прошлого виден");
        s.held.press(key::TAB, false);
        run(&mut s, 0.2);
        let g = s.game.as_ref().unwrap();
        assert!(!g.rewinding() && rider(&s).distance(hit) > 12.0 && g.state().velocity.length() > 5.0, "едет дальше с прежней скоростью");
        // Пауза посреди перемотки и главное меню: ничего не залипает.
        s.held.press(key::TAB, true);
        run(&mut s, 0.5);
        press(&mut s, key::ESC);
        assert_eq!(s.ui.menu.screen(), Screen::Pause);
        s.held.press(key::TAB, false);
        press(&mut s, key::ESC);
        run(&mut s, 0.3);
        assert!(!s.game.as_ref().unwrap().rewinding());

        let hints = |s: &mut Session| {
            let g = s.game.as_mut().unwrap();
            let mut n = 0;
            for _ in 0..60 * 12 {
                g.autopilot(1.0 / 60.0);
                n += std::iter::from_fn(|| g.take_order()).filter(|o| matches!(o, Order::Hint(_))).count();
            }
            n
        };
        s.act(Some(Action::Restart));
        let (mut dark, mut worst) = (0.0, 0.0f32);
        while s.veil.busy() {
            let t = Instant::now();
            s.tick(1.0 / 60.0);
            worst = worst.max(t.elapsed().as_secs_f32());
            dark += 1.0 / 60.0;
        }
        println!("повтор: {dark:.2} с, самый долгий кадр {:.1} мс", worst * 1e3);
        assert!(dark <= 0.32 && rider(&s).distance(s.game.as_ref().unwrap().world().unwrap().spawn) < 4.0);
        assert_eq!(hints(&mut s), 0, "подсказки начала уже звучали");
        let _ = std::fs::remove_dir_all(root);
    }

    /// Пока уровень собирается, игрок успевает нажать что угодно.
    #[test]
    #[ignore = "собирает мир"]
    fn buttons_while_level_loads() {
        let (mut s, root) = start("luch-test-loading", LevelId::Summit);
        s.ui.menu.begun = true;
        let load = |s: &mut Session, id| {
            s.ui.menu.open(Screen::Ride);
            s.act(Some(Action::Play(id)));
            while !s.veil.hold {
                s.tick(0.01);
            }
        };
        load(&mut s, LevelId::BearForest);
        press(&mut s, key::F);
        assert_eq!(s.ui.menu.screen(), Screen::Ride, "в темноте снимать нечего");
        // Пауза, главное меню, другой герой, настройки: всё до того, как уровень готов.
        press(&mut s, key::ESC);
        s.act(Some(Action::Home));
        s.ui.menu.open(Screen::Hero);
        press(&mut s, key::RIGHT);
        quest::journal::ENTRIES.iter().for_each(|e| _ = s.ui.menu.story.find(e.key));
        press(&mut s, key::DOWN);
        press(&mut s, key::RIGHT);
        press(&mut s, key::RIGHT);
        s.ui.menu.open(Screen::Title);
        s.ui.menu.open(Screen::Settings);
        lit(&mut s);
        assert_eq!(quest::Progress::load(&s.paths.progress()).character, Character::Skier, "выбор сохранён без подтверждения");
        assert_eq!(quest::Progress::load(&s.paths.progress()).outfit(Character::Skier), Some("pine"), "и наряд тоже");
        assert_eq!((s.ui.menu.screen(), s.director.shot()), (Screen::Settings, Shot::Top));
        press(&mut s, key::ESC);
        let still = rider(&s);
        run(&mut s, 2.0);
        assert!(rider(&s).distance(still) < 0.5, "в главном меню райдер ждёт на старте");

        // Уровень встаёт под открытую паузу: спуск ждёт игрока.
        load(&mut s, LevelId::Avalanche);
        press(&mut s, key::ESC);
        lit(&mut s);
        assert_eq!((s.ui.menu.screen(), s.director.shot()), (Screen::Pause, Shot::Ride));
        press(&mut s, key::ESC);
        run(&mut s, 1.0);
        assert!(s.view.unwrap().velocity.length() > 3.0);

        // Кадр после затвора мог не нарисоваться: просьба о снимке ждёт следующего.
        press(&mut s, key::F);
        press(&mut s, key::SPACE);
        run(&mut s, 0.1);
        assert!(s.wants_capture() && s.armed);
        s.key(key::ESC, true, false);
        s.key(key::ESC, true, true);
        assert_eq!(s.ui.menu.screen(), Screen::Ride, "удержание Esc не проскакивает до паузы");

        // Геймпад отключился на ходу.
        s.pad(Pad { connected: true, a: true, ..Default::default() }, 0.01);
        s.pad(Pad::default(), 0.01);
        assert_eq!(s.ui.menu.screen(), Screen::Pause);
        let _ = std::fs::remove_dir_all(root);
    }

    /// Карта показывает цели до загрузки уровня: они в таблице, и в прочитанном мире те же.
    #[test]
    #[ignore = "собирает мир"]
    fn map_knows_the_goals() {
        for id in STORY {
            let level = world::load_level(&Paths::find().cache(), id);
            assert_eq!(level.data.goals, id.info().goals, "{id:?}");
        }
    }

    /// Долгий спуск: ворота первого участка проезжают без темноты и без финиша, прерванный продолжается со второго,
    /// а «начать сначала» возвращает на вершину.
    #[test]
    fn long_way_down_goes_on_and_resumes() {
        let (mut s, root) = start("luch-test-long", LevelId::Long);
        let part = |s: &Session| s.game.as_ref().map(|g| g.ride_info().level);
        s.game.as_mut().unwrap().strict = true;
        s.act(Some(Action::Play(LevelId::Long)));
        s.ui.menu.open(Screen::Ride);
        s.auto = true;
        let (mut was, mut dark) = (rider(&s), 0.0f32);
        for _ in 0..60 * 170 {
            s.tick(1.0 / 60.0);
            let now = rider(&s);
            assert!(now.distance(was) < 1.0, "райдер не прыгает на стыке");
            (was, dark) = (now, dark.max(s.ui.veil));
            if part(&s) == Some(LevelId::BearForest) {
                break;
            }
        }
        assert_eq!((part(&s), s.ui.menu.screen()), (Some(LevelId::BearForest), Screen::Ride));
        assert!(dark == 0.0 && s.ui.menu.report.is_none(), "ни темноты, ни финиша");
        run(&mut s, 3.0);
        let time = s.game.as_ref().unwrap().report().unwrap().time;
        assert!(time > 100.0, "время идёт с вершины: {time}");
        press(&mut s, key::ESC);
        run(&mut s, 0.5);
        let who = s.ui.menu.story.character;
        let kept = quest::Progress::load(&s.paths.progress()).trip(who).expect("прерванный спуск записан");
        assert_eq!(kept.0, LevelId::BearForest);
        s.ui.menu.open(Screen::Title);
        s.act(Some(Action::Home));
        lit(&mut s);
        s.act(Some(Action::Play(LevelId::Long)));
        s.ui.menu.open(Screen::Ride);
        lit(&mut s);
        run(&mut s, 1.0);
        let now = s.game.as_ref().unwrap().report().unwrap();
        assert_eq!((part(&s), now.level), (Some(LevelId::BearForest), LevelId::Long));
        assert!(now.time >= kept.1.time && now.time < kept.1.time + 5.0);
        s.act(Some(Action::Restart));
        lit(&mut s);
        run(&mut s, 1.0);
        assert_eq!(part(&s), Some(LevelId::Summit));
        assert!(s.ui.menu.story.trip(who).is_none() && s.game.as_ref().unwrap().report().unwrap().time < 5.0);
        let _ = std::fs::remove_dir_all(root);
    }

    /// The disk was full when the progress was saved: nothing is lost, closing the game writes it again.
    #[test]
    #[ignore = "собирает мир"]
    fn failed_save_is_tried_again() {
        let (mut s, root) = start("luch-test-full-disk", LevelId::Free);
        let tmp = s.paths.progress().with_extension("tmp");
        std::fs::create_dir_all(&tmp).unwrap();
        let e = quest::journal::entry("meet-campfire").unwrap();
        assert!(s.find(e));
        run(&mut s, 0.1);
        assert!(!s.paths.progress().exists(), "the write must fail");
        std::fs::remove_dir(&tmp).unwrap();
        s.close();
        assert!(quest::Progress::load(&s.paths.progress()).has_found("meet-campfire"));
        let _ = std::fs::remove_dir_all(root);
    }

    /// "Start over" while an interrupted long descent is still loading: the run begins at the top anyway.
    #[test]
    #[ignore = "собирает мир"]
    fn trip_starts_over_while_it_loads() {
        let (mut s, root) = start("luch-test-over", LevelId::Free);
        s.ui.menu.begun = true;
        let who = s.ui.menu.story.character;
        s.ui.menu.story.set_trip(who, Some((LevelId::BearForest, Carry { time: 200.0, ..Carry::default() })));
        s.ui.menu.open(Screen::Ride);
        s.act(Some(Action::Play(LevelId::Long)));
        while !s.veil.hold {
            s.tick(0.01);
        }
        press(&mut s, key::ESC);
        s.ui.menu.open(Screen::Ride);
        s.act(Some(Action::Restart));
        lit(&mut s);
        run(&mut s, 1.0);
        let g = s.game.as_ref().unwrap();
        assert_eq!(g.ride_info().level, LevelId::Summit);
        assert!(g.report().unwrap().time < 5.0 && s.ui.menu.story.trip(who).is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    /// A player who presses anything at any time: the game does not crash, the rider does not fly off to nowhere,
    /// and from any place one can go back to the title and ride. `LUCH_SEED` picks one level, `LUCH_SALT` other presses.
    #[test]
    #[ignore = "собирает мир"]
    fn any_buttons_at_any_time() {
        let ids = [LevelId::Long, LevelId::Avalanche, LevelId::Glacier, LevelId::Torchlight, LevelId::BearForest, LevelId::Free];
        let only: Option<usize> = std::env::var("LUCH_SEED").ok().and_then(|v| v.parse().ok());
        for (n, id) in ids.into_iter().enumerate().filter(|(n, _)| only.is_none_or(|o| o == *n)) {
            let (mut s, root) = start(&format!("luch-test-any-{n}"), id);
            s.ui.menu.begun = true;
            STORY.iter().for_each(|l| _ = s.ui.menu.story.record(&mut blank(*l)));
            s.ui.menu.open(Screen::Ride);
            s.act(Some(Action::Play(id)));
            lit(&mut s);
            let salt: u32 = std::env::var("LUCH_SALT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            let mut seed = 0x9e37_79b9u32.wrapping_mul(n as u32 + 1 + salt * 16) | 1;
            let (mut rode, mut crossed) = (0.0, 0);
            let mut dice = move |k: u32| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed % k
            };
            let mut log = Vec::new();
            for step in 0..160 {
                let what = dice(24);
                log.push((what, s.ui.menu.screen()));
                let part = s.game.as_ref().unwrap().ride_info().level;
                if s.ui.menu.screen() != Screen::Ride && dice(3) == 0 {
                    // From any menu back to a run: the same level or another one, sometimes before the previous has loaded.
                    let to = if dice(6) == 0 { ids[dice(ids.len() as u32) as usize] } else { id };
                    s.ui.menu.open(Screen::Ride);
                    s.act(Some(Action::Play(to)));
                    if dice(3) > 0 {
                        lit(&mut s);
                    }
                }
                match what {
                    0..=4 => {
                        s.held.press(key::TAB, true);
                        run(&mut s, 0.1 + dice(30) as f32 * 0.1);
                        s.held.press(key::TAB, false);
                    }
                    5 => press(&mut s, key::R),
                    6 => press(&mut s, key::F),
                    7 => press(&mut s, key::SPACE),
                    8 => press(&mut s, key::ESC),
                    9 => press(&mut s, key::ENTER),
                    10 => press(&mut s, key::DOWN),
                    11 => press(&mut s, key::RIGHT),
                    12 => press(&mut s, key::LEFT),
                    13 => s.blur(),
                    14 => {
                        s.pad(Pad { connected: true, a: dice(2) == 0, b: dice(2) == 0, y: dice(3) == 0, menu: dice(4) == 0, left: core3d::glam::vec2(1.0, -1.0), ..Default::default() }, 0.02);
                        run(&mut s, 0.4);
                        s.pad(Pad { connected: dice(2) == 0, ..Default::default() }, 0.02);
                    }
                    15 => s.resize([64, 640, 3000][dice(3) as usize], [64, 400, 90][dice(3) as usize], 1.0),
                    16 => {
                        s.held.press(key::SPACE, true);
                        run(&mut s, 0.5);
                        s.held.press(key::SPACE, false);
                    }
                    _ => {
                        s.auto = true;
                        let secs = dice(if id == LevelId::Long { 40 } else { 12 }) as f32;
                        rode += if s.ui.menu.screen() == Screen::Ride { secs } else { 0.0 };
                        run(&mut s, secs);
                        s.auto = dice(2) == 0;
                    }
                }
                run(&mut s, 0.05);
                s.commands.clear();
                crossed += (s.game.as_ref().unwrap().ride_info().level != part) as u32;
                let v = s.view.unwrap();
                let p = v.pose.pos(Bone::Pelvis);
                assert!(p.is_finite() && v.camera.eye.is_finite() && v.velocity.is_finite() && p.length() < 3e4, "{id:?}, step {step}: {p}, {:?}", &log[log.len().saturating_sub(12)..]);
            }
            println!("{id:?}: rode {rode} s, parts and levels changed {crossed}, screen {:?}, level {:?}", s.ui.menu.screen(), s.game.as_ref().unwrap().level());
            lit(&mut s);
            s.act(Some(Action::Home));
            s.ui.menu.open(Screen::Title);
            lit(&mut s);
            s.ui.menu.open(Screen::Ride);
            s.act(Some(Action::Play(id)));
            lit(&mut s);
            s.auto = true;
            let from = rider(&s);
            run(&mut s, 12.0);
            assert!(rider(&s).distance(from) > 10.0, "{id:?}: rides again after all that");
            let _ = std::fs::remove_dir_all(root);
        }
    }
    fn blank(level: LevelId) -> quest::Report {
        quest::Report { level, character: Character::default(), mode: core3d::ride::Mode::Usual, time: 90.0, lights: 1, lights_total: 12, goals: Default::default(), today: None, falls: 0, returns: 0, air: 0.0, rail: 0.0, combo: 0, best_time: None, pace: None, fresh: Default::default() }
    }
}
