//! Интерфейс: текст, меню и тихие подсказки поверх кадра.
//!
//! Порядок: ввод меняет [`Menu`] и [`Hud`], [`Ui::frame`] собирает список фигур,
//! [`Ui::draw`] рисует его в последнем проходе кадра (BGRA8, без глубины).
#![cfg_attr(not(metal), allow(unused_unsafe))]
pub mod draw;
pub mod ending;
pub mod hud;
pub mod layout;
pub mod menu;
pub mod paint;
pub mod settings;
pub mod story;
pub mod text;

use core3d::lang::{self, Lang, Text};
use glam::Vec2;
use gpu::{Gpu, RenderEncoder};
pub use hud::{Hint, Hud, RideInfo, Threat};
pub use menu::{Action, Item, Menu, Nav, Pointer, Screen};
pub use settings::{Quality, Rate, Settings};

pub struct Ui {
    pub menu: Menu,
    pub hud: Hud,
    /// Затемнение кадра 0..1 (возвращение на маршрут).
    pub veil: f32,
    /// Имя уровня и доля готовности, пока он грузится в темноте.
    pub wait: Option<(Text, f32)>,
    waited: f32,
    /// Вспышка затвора 0..1.
    pub flash: f32,
    pub paint: paint::Paint,
    pass: paint::Pass,
    layout: layout::Layout,
    old: layout::Layout,
    size: Vec2,
    scale: f32,
    time: f32,
    /// Названия мест, которые прозвучат в пути, и сколько надписей уже подготовлено.
    places: Vec<Text>,
    warmed: usize,
    /// На каком языке они подготовлены.
    lang: Lang,
}

/// Буквы обоих алфавитов: язык меняют и посреди спуска, с паузы.
const LETTERS: [&str; 21] = [
    "абвгде", "ёжзийк", "лмнопр", "стуфхц", "чшщъыь", "эюяАБВ", "ГДЕЖЗИ", "КЛМНОП", "РСТУФХ", "ЦЧШЩЭЮ", "Я01234567", "89+.,:!?«»’", "abcdef", "ghijkl", "mnopqr", "stuvwx", "yzABCD", "EFGHIJ", "KLMNOP", "QRSTUV", "WXYZ",
];

impl Ui {
    pub fn new(gpu: &Gpu, settings: Settings) -> Self {
        Self {
            menu: Menu::new(settings),
            hud: Hud::default(),
            veil: 0.0,
            wait: None,
            waited: 0.0,
            flash: 0.0,
            paint: paint::Paint::new(gpu),
            pass: paint::Pass::new(gpu),
            layout: Default::default(),
            old: Default::default(),
            size: Vec2::ZERO,
            scale: 1.0,
            time: 0.0,
            places: Vec::new(),
            warmed: 0,
            lang: lang::now(),
        }
    }

    /// Нужны ли кадры с полной частотой ради самого интерфейса.
    pub fn animating(&self) -> bool {
        self.menu.animating() || self.hud_runs() && self.hud.busy() || self.veil > 0.0 || self.flash > 0.0
    }

    /// На паузе надписи замирают вместе с миром и доигрывают после возвращения.
    fn hud_runs(&self) -> bool {
        !matches!(self.menu.screen(), Screen::Pause | Screen::Settings | Screen::Controls)
    }

    pub fn set_places(&mut self, names: impl Iterator<Item = Text>) {
        self.places = names.collect();
        self.warmed = 0;
    }
    /// Первая встреча со шрифтом стоит миллисекунды. Подсказки и названия готовятся в меню, по одной за кадр,
    /// чтобы посреди спуска ничего не дрогнуло. Возвращает false, когда всё готово.
    pub fn warm(&mut self) -> bool {
        let st = layout::Styles { u: layout::unit(self.size, self.scale) };
        let text = &mut self.paint.text;
        let i = self.warmed;
        self.warmed += 1;
        if let Some(name) = self.places.get(i) {
            text.warm(name.get(), st.place());
            return true;
        }
        let i = i - self.places.len();
        let Some(h) = Hint::ALL.get(i) else {
            // Трюки, цели и фразы уровня собираются на ходу: им хватит готовых букв.
            let Some(s) = LETTERS.get(i - Hint::ALL.len()) else {
                self.warmed -= 1;
                return false;
            };
            for style in [st.place(), st.note()] {
                text.warm(s, style);
            }
            return true;
        };
        for s in [false, true].into_iter().flat_map(|pad| h.segments(pad)) {
            match s {
                hud::Seg::Key(k) => text.warm(k.get(), st.key()),
                hud::Seg::Text(t) => text.warm(t.get(), st.note()),
            }
        }
        true
    }

    pub fn pointer(&mut self, p: Vec2, what: Pointer) -> Option<Action> {
        self.menu.pointer(&self.layout, p, what)
    }

    /// Собрать кадр интерфейса. `size` в пикселях, `scale` это плотность экрана (2 на Retina).
    pub fn frame(&mut self, dt: f32, size: Vec2, scale: f32) {
        if size != self.size || scale != self.scale {
            (self.size, self.scale) = (size, scale);
            self.paint.text.reset();
            self.warmed = 0;
        }
        if self.lang != lang::now() {
            (self.lang, self.warmed) = (lang::now(), 0);
        }
        self.time += dt;
        if self.menu.screen() != Screen::Loading {
            self.warm();
        }
        self.menu.update(dt);
        self.waited = if self.wait.is_some() { self.waited + dt } else { 0.0 };
        if self.hud_runs() {
            self.hud.update(dt);
        }
        self.flash = (self.flash - dt / 0.35).max(0.0);
        let before = self.paint.text.generation;
        self.build();
        // Атлас переполнился и начат заново: глифы из прежнего нарисовались бы мусором.
        if self.paint.text.generation != before {
            self.build();
        }
    }

    fn build(&mut self) {
        let Self { menu, hud, paint, layout, old, size, scale, .. } = self;
        let menu = &*menu;
        let (size, scale) = (*size, *scale);
        paint.clear();
        let (now, prev, age) = (menu.screen(), menu.previous(), menu.age());
        let mut lay = |l: &mut layout::Layout, s: Screen| l.build(menu, s, size, scale, &mut |t, st| paint.text.width(t, st));
        lay(layout, now);
        lay(old, prev);

        let titled = |s| matches!(s, Screen::Loading | Screen::Title);
        let (enter, leave) = (draw::ease(age / 0.24), 1.0 - draw::ease(age / 0.16));
        let slide = |k: f32| if menu.reduce_motion { Vec2::ZERO } else { Vec2::new(0.0, (1.0 - k) * 10.0 * layout.u) };
        let time = if menu.reduce_motion { 0.0 } else { self.time };

        // Загрузка кончилась: небо-заглушка медленно открывает мир, название стоит на месте.
        let curtain = match now {
            Screen::Loading => 1.0,
            _ if prev == Screen::Loading => 1.0 - core3d::atmosphere::smooth(age / 0.9),
            _ => 0.0,
        };
        if curtain > 0.0 {
            draw::backdrop(paint, size, curtain);
        }
        let title = if titled(now) { if titled(prev) { 1.0 } else { enter } } else if titled(prev) { leave } else { 0.0 };
        if title > 0.0 {
            paint.alpha = title;
            let lights = if now == Screen::Loading { menu.progress } else { 1.0 };
            draw::title(paint, if titled(now) { layout } else { old }, lights, 1.0 - curtain, time);
        }
        if leave > 0.0 && prev != now && !old.rows.is_empty() {
            paint.alpha = leave;
            draw::menu(paint, old, menu, false);
        }
        if !layout.rows.is_empty() {
            (paint.alpha, paint.offset) = (enter, slide(enter));
            draw::menu(paint, layout, menu, true);
        }
        (paint.alpha, paint.offset) = (1.0, Vec2::ZERO);
        if matches!(now, Screen::Ride | Screen::Photo) {
            draw::hud(paint, hud, size, scale, menu.reduce_motion);
        }
        draw::veil(paint, size, draw::VEIL, self.veil);
        // Быстрая загрузка проходит в темноте молча: надпись мелькнула бы зря.
        if let Some((name, k)) = self.wait {
            draw::wait(paint, size, scale, name.get(), k, core3d::atmosphere::smooth((self.waited - 0.45) / 0.4));
        }
        draw::veil(paint, size, paint::Color::rgb(255, 246, 232), self.flash * self.flash * 0.7);
        if now == Screen::Journal {
            // Прокрутка продолжается с того места, которое видно.
            self.menu.top = self.layout.first;
        }
    }

    /// Последнее, что рисуется в кадре. Размер вложения должен совпадать с `size` из `frame`.
    pub fn draw(&mut self, enc: &RenderEncoder) {
        self.pass.draw(&self.paint, enc, self.size);
    }
}
