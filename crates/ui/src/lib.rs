//! The interface: text, menus and a quiet line over the frame.
//!
//! The order: input changes [`Menu`] and [`Hud`], [`Ui::frame`] builds the list of shapes,
//! [`Ui::draw`] draws it in the last pass of the frame (BGRA8, no depth).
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

use core3d::{
    lang::{self, Lang, Text},
    level::{Goal, Phrase},
};
use glam::Vec2;
use gpu::{Gpu, RenderEncoder};
pub use hud::{Hint, Hud, Notice, RideInfo, Threat};
pub use menu::{Action, Item, Menu, Nav, Pointer, Screen};
pub use settings::{Captions, Quality, Rate, Reach, Settings, View};

pub struct Ui {
    pub menu: Menu,
    pub hud: Hud,
    /// The fade of the frame, 0..1 (the return to the route).
    pub veil: f32,
    /// The name of the level and the share that is ready while it loads in the dark.
    pub wait: Option<(Text, f32)>,
    waited: f32,
    /// The shutter flash, 0..1.
    pub flash: f32,
    pub paint: paint::Paint,
    pass: paint::Pass,
    layout: layout::Layout,
    old: layout::Layout,
    size: Vec2,
    scale: f32,
    time: f32,
    /// The lines that may come up on the way and how many of them are already prepared.
    words: Vec<Word>,
    warmed: usize,
    /// In which language they are prepared and whether large.
    lang: Lang,
    large: bool,
}

/// A string and its face.
#[derive(Clone, Copy)]
enum Word {
    Said(Text),
    Warn(Text),
    Line(Text),
    Key(Text),
    Goal(Goal),
    /// A piece of a trick's name: by words, capitalised and not.
    Trick(Text),
    Number(u16),
}

/// The letters of both alphabets: the language can be changed even in the middle of a run, from the
/// pause.
const LETTERS: [&str; 21] = [
    "абвгде", "ёжзийк", "лмнопр", "стуфхц", "чшщъыь", "эюяАБВ", "ГДЕЖЗИ", "КЛМНОП", "РСТУФХ", "ЦЧШЩЭЮ", "Я01234567", "89+.,:!?«»’", "abcdef", "ghijkl", "mnopqr", "stuvwx", "yzABCD", "EFGHIJ", "KLMNOP", "QRSTUV", "WXYZ",
];

impl Ui {
    pub fn new(gpu: &Gpu, settings: Settings) -> Self {
        Self {
            menu: Menu::new(settings),
            hud: Hud::new(),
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
            words: Vec::new(),
            warmed: 0,
            lang: lang::now(),
            large: settings.large,
        }
    }

    /// Whether full-rate frames are needed for the interface alone.
    pub fn animating(&self) -> bool {
        self.menu.animating() || self.hud_runs() && self.hud.busy() || self.veil > 0.0 || self.flash > 0.0
    }

    /// On pause the captions freeze together with the world and finish playing after the return.
    fn hud_runs(&self) -> bool {
        !matches!(self.menu.screen(), Screen::Pause | Screen::Settings | Screen::Camera | Screen::Controls)
    }

    /// What may come up on this level: names of places and finds, phrases and goals.
    pub fn set_level(&mut self, names: impl Iterator<Item = Text>, phrases: impl Iterator<Item = Phrase>, goals: &[Goal]) {
        self.words.clear();
        self.paint.text.tidy();
        self.words.extend(names.map(Word::Said));
        for p in phrases {
            match p.short {
                Some(short) => self.words.extend([p.text, short].map(Word::Warn)),
                None => self.words.push(Word::Line(p.text)),
            }
        }
        self.words.extend(goals.iter().map(|g| Word::Goal(*g)));
        for pad in [false, true] {
            self.words.extend(Hint::LESSONS.iter().flat_map(|h| h.segments(pad)).chain(hud::fall_segments(pad)).map(|s| match *s {
                hud::Seg::Key(k) | hud::Seg::Stick(k) => Word::Key(k),
                hud::Seg::Text(t) => Word::Line(t),
            }));
        }
        self.warmed = 0;
    }
    /// What the names of tricks are made of. Set word by word: there are over a thousand combinations and only dozens
    /// of words.
    pub fn set_tricks(&mut self, parts: impl Iterator<Item = Text>, numbers: impl Iterator<Item = u16>) {
        self.words.extend(parts.map(Word::Trick).chain(numbers.map(Word::Number)));
        self.warmed = 0;
    }
    /// The goal of the Daily Run: known at the start, not along with the level.
    pub fn set_goal(&mut self, g: Goal) {
        if !self.words.iter().any(|w| matches!(w, Word::Goal(o) if *o == g)) {
            self.words.push(Word::Goal(g));
            self.warmed = 0;
        }
    }
    /// The first encounter with a font costs milliseconds and memory, so everything that may come up on the way
    /// is prepared in advance, one line per frame. Returns false when ready.
    pub fn warm(&mut self) -> bool {
        let st = layout::RideStyles { v: layout::ride_unit(self.size, self.scale, self.menu.settings.large) };
        let text = &mut self.paint.text;
        let i = self.warmed;
        if let Some(w) = self.words.get(i) {
            match *w {
                Word::Said(t) => text.warm(t.get(), st.said()),
                Word::Warn(t) => text.warm(t.get(), st.warn()),
                Word::Line(t) => text.warm(t.get(), st.line()),
                Word::Key(t) => text.warm(t.get(), st.key()),
                Word::Trick(t) => t.get().split(' ').chain([" ", "+"]).for_each(|w| {
                    text.warm(w, st.said());
                    text.warm(&story::capital(w), st.said());
                }),
                Word::Number(n) => text.warm(&line!("{n}"), st.said()),
                Word::Goal(g) => {
                    if let Goal::Lights(n) = g {
                        text.warm(&story::of(n.div_ceil(2), n), st.line());
                    }
                    if let Some(s) = story::goal_done(g) {
                        text.warm(&s, st.line());
                    }
                }
            }
        } else if let Some(s) = LETTERS.get(i - self.words.len()) {
            // Tricks are put together on the go: ready letters are enough for them.
            text.warm(s, st.said());
        } else {
            return false;
        }
        self.warmed += 1;
        true
    }

    pub fn pointer(&mut self, p: Vec2, what: Pointer) -> Option<Action> {
        self.menu.pointer(&self.layout, p, what)
    }

    /// Builds a frame of the interface. `size` is in pixels, `scale` is the screen density (2 on
    /// Retina).
    pub fn frame(&mut self, dt: f32, size: Vec2, scale: f32) {
        if size != self.size || scale != self.scale {
            (self.size, self.scale) = (size, scale);
            self.paint.text.reset();
            self.warmed = 0;
        }
        if (self.lang, self.large) != (lang::now(), self.menu.settings.large) {
            (self.lang, self.large, self.warmed) = (lang::now(), self.menu.settings.large, 0);
        }
        self.time += dt;
        if self.menu.screen() != Screen::Loading {
            self.warm();
        }
        self.menu.update(dt);
        self.waited = if self.wait.is_some() { self.waited + dt } else { 0.0 };
        if self.hud_runs() {
            self.hud.update(dt, self.menu.screen() == Screen::Photo);
        }
        self.flash = (self.flash - dt / 0.35).max(0.0);
        let before = self.paint.text.generation;
        self.build();
        // The atlas overflowed and was started again: glyphs from the previous one would be drawn
        // as garbage.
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

        // Loading is over: the placeholder sky slowly reveals the world, the title stays in place.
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
            draw::hud(paint, hud, size, scale, menu.settings.large, now == Screen::Photo);
        }
        draw::veil(paint, size, draw::VEIL, self.veil);
        // A quick load passes silently in the dark: a caption would only flash by.
        if let Some((name, k)) = self.wait {
            draw::wait(paint, size, scale, name.get(), k, core3d::atmosphere::smooth((self.waited - 0.45) / 0.4));
        }
        draw::veil(paint, size, paint::Color::rgb(255, 246, 232), self.flash * self.flash * 0.7);
        if now == Screen::Journal {
            // Scrolling continues from the place that is visible.
            self.menu.top = self.layout.first;
        }
    }

    /// The last thing drawn in a frame. The size of the attachment must match `size` from `frame`.
    pub fn draw(&mut self, enc: &RenderEncoder) {
        self.pass.draw(&self.paint, enc, self.size);
    }
}
