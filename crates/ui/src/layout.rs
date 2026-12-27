//! Раскладка меню: из размера окна в пиксельные прямоугольники. Без рисования, поэтому проверяется тестами.
use crate::{
    ending,
    menu::{Item, Kind, Menu, Screen},
    paint::Rect,
    text::{Face, Style},
};
use core3d::lang::{GAME, Text, same, t};
use core3d::outfits::OUTFITS;
use glam::{Vec2, vec2};
use quest::Page;

/// Все размеры интерфейса заданы для окна 1280×800 и растут вместе с ним.
/// `unit` это сколько пикселей экрана в одной такой единице.
pub fn unit(size: Vec2, scale: f32) -> f32 {
    let pt = size / scale;
    scale * (pt.x / 1280.0).min(pt.y / 800.0).clamp(0.82, 1.5)
}

/// Единица надписей в пути, пиксели. Верхнего предела нет: на большом экране строка остаётся той же долей кадра.
pub fn ride_unit(size: Vec2, scale: f32, large: bool) -> f32 {
    let pt = size / scale;
    scale * (pt.x / 1280.0).min(pt.y / 800.0).max(0.82) * if large { 1.35 } else { 1.0 }
}
/// Надписи в пути. Размеры в единицах `v`; мельче 17 пикселей тень съедает тонкие штрихи.
#[derive(Clone, Copy)]
pub struct RideStyles {
    pub v: f32,
}
#[rustfmt::skip]
impl RideStyles {
    fn make(&self, face: Face, size: f32, least: f32) -> Style { Style { face, px: (size * self.v).max(least).round(), tracking: 0.0 } }
    /// Подсказки, советы, цели.
    pub fn line(&self) -> Style { self.make(Face::Strong, 18.0, 17.0) }
    /// Опасность.
    pub fn warn(&self) -> Style { self.make(Face::Strong, 20.0, 18.0) }
    /// Имена: трюк, место, находка.
    pub fn said(&self) -> Style { self.make(Face::Serif, 23.0, 20.0) }
    /// Буква на клавише.
    pub fn key(&self) -> Style { self.make(Face::Strong, 13.5, 12.0) }
}

#[derive(Clone, Copy)]
pub struct Styles {
    pub u: f32,
}
#[rustfmt::skip]
impl Styles {
    fn make(&self, face: Face, size: f32, tracking: f32) -> Style { Style { face, px: (size * self.u).round(), tracking } }
    pub fn title(&self) -> Style { self.make(Face::Title, 84.0, -0.018) }
    pub fn heading(&self) -> Style { self.make(Face::Serif, 46.0, -0.01) }
    pub fn place(&self) -> Style { self.make(Face::Serif, 30.0, 0.0) }
    pub fn prompt(&self) -> Style { self.make(Face::Text, 25.0, 0.0) }
    pub fn item(&self) -> Style { self.make(Face::Text, 23.0, 0.0) }
    pub fn row(&self) -> Style { self.make(Face::Text, 19.0, 0.0) }
    pub fn note(&self) -> Style { self.make(Face::Text, 17.0, 0.0) }
    pub fn key(&self) -> Style { self.make(Face::Strong, 15.0, 0.0) }
}

/// Вариантов в строке бывает не больше.
pub const OPTIONS: usize = 6;
const _: () = assert!(OUTFITS.len() <= OPTIONS, "нарядам не хватит места в строке");
/// Кружок наряда: радиус, радиус кольца вокруг выбранного и шаг.
pub const SWATCH: (f32, f32, f32) = (8.0, 12.0, 30.0);

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub item: Item,
    /// Номер в списке экрана: длинный список виден не весь.
    pub index: usize,
    /// Куда можно нажать.
    pub hit: Rect,
    /// Лампочка фокуса.
    pub bulb: Vec2,
    /// Начало надписи на базовой линии.
    pub label: Vec2,
    /// Гирлянда громкости или весь ряд вариантов.
    pub control: Rect,
    pub options: [Rect; OPTIONS],
    pub count: usize,
}
impl Row {
    /// Громкость под курсором.
    pub fn level_at(&self, x: f32) -> usize {
        (((x - self.control.x) / self.control.w).clamp(0.0, 1.0) * 10.0).ceil() as usize
    }
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub screen: Screen,
    pub size: Vec2,
    pub u: f32,
    /// Базовая линия названия или заголовка.
    pub heading: Vec2,
    pub rows: Vec<Row>,
    /// Всё содержимое колонки: под него ложится подложка.
    pub column: Rect,
    /// Сколько первых строк стоят фонарями на склоне карты.
    pub lamps: usize,
    /// Подробности: справа от карты горы и от журнала, между заголовком и пунктами на финише и на паузе.
    pub details: Rect,
    /// Окно не низкое: на финише есть место для находок.
    pub roomy: bool,
    /// Вкладки журнала, от заголовка вниз.
    pub tabs: [Rect; 3],
    /// Верхняя видимая запись журнала, сколько их всего и базовая линия строки о ненайденном.
    pub first: usize,
    pub total: usize,
    pub more: Vec2,
}
impl Default for Layout {
    fn default() -> Self {
        Self { screen: Screen::Loading, size: Vec2::ZERO, u: 1.0, heading: Vec2::ZERO, rows: Vec::with_capacity(crate::menu::MAX_ROWS), column: Rect::default(), lamps: 0, details: Rect::default(), roomy: true, tabs: Default::default(), first: 0, total: 0, more: Vec2::ZERO }
    }
}

/// Отступ надписей от лампочки.
const INDENT: f32 = 30.0;
/// Карта горы: ширина склона, шаг между уровнями, где на склоне стоит каждый фонарь.
pub const HILL: f32 = 120.0;
const HILL_STEP: f32 = 60.0;
/// Высота склона с пятью фонарями: под неё нарисован контур горы.
pub const HILL_HEIGHT: f32 = HILL_STEP * 4.0;
const LAMPS: [f32; crate::menu::MAX_ROWS] = [60.0, 44.0, 74.0, 40.0, 82.0, 38.0, 80.0, 34.0, 86.0, 36.0, 84.0, 32.0, 88.0, 36.0, 60.0];
/// Под склоном: отступ до первой строки, шаг строк и до чего они сжимаются на длинной карте.
const JOIN: (f32, f32) = (66.0, 44.0);
const TAIL: (f32, f32) = (44.0, 34.0);
/// При шаге меньше этого второй строке у фонаря нет места.
pub const HOUR_STEP: f32 = 44.0;
/// Журнал: шаг записей, отступ до «Назад», высота вкладок и сколько записей видно самое большее.
const ENTRY_STEP: f32 = 38.0;
const ENTRY_TAIL: f32 = 54.0;
/// Отступ перед «Назад» в настройках: он крупнее строк со значениями.
const BACK_GAP: f32 = 8.0;
pub const TAB: f32 = 40.0;
const ENTRIES_SHOWN: usize = 11;
/// Ниже этого окна список находок на финише не помещается.
const ROOMY: f32 = 700.0;
/// Вторая строка спуска дня: сколько она занимает и ширина стрелки.
pub const DAY_LINE: f32 = 25.0;
pub const DAY_ARROW: f32 = 26.0;
/// Строка подробностей.
pub const DETAIL_STEP: f32 = 32.0;

impl Layout {
    /// `measure` возвращает ширину строки в пикселях.
    pub fn build(&mut self, menu: &Menu, screen: Screen, size: Vec2, scale: f32, measure: &mut dyn FnMut(&str, Style) -> f32) {
        let u = unit(size, scale);
        let st = Styles { u };
        self.rows.clear();
        (self.screen, self.size, self.u) = (screen, size, u);
        let (w, h) = (size.x / u, size.y / u);
        let left = (w * 0.085).clamp(36.0, 150.0);
        let items = menu.items_of(screen);
        let (garland, told) = told(menu, screen, h >= ROOMY);
        self.roomy = h >= ROOMY;
        let told_height = if told.is_empty() { 0.0 } else { ending::height(&told) + if garland { ending::GARLAND_ROOM } else { 0.0 } };
        let below = if told.is_empty() { 62.0 } else { 46.0 + told_height + 30.0 };
        self.lamps = if screen == Screen::Levels { items.iter().take_while(|i| matches!(i, Item::Level(id) if id.info().story)).count() } else { 0 };
        let lamps = self.lamps;

        // Высоты в единицах: заголовок, зазор под ним, строка.
        let wide = matches!(screen, Screen::Settings | Screen::Camera);
        let (cap, gap, mut step) = match screen {
            Screen::Title | Screen::Loading => (66.0, 104.0, 44.0),
            Screen::Settings | Screen::Camera => (34.0, 54.0, 42.0),
            Screen::Hero => (34.0, 104.0, 46.0),
            Screen::Modes => (34.0, 104.0, 54.0),
            Screen::Levels => (34.0, 66.0, HILL_STEP),
            Screen::Finish => (34.0, below, 48.0),
            Screen::Pause => (34.0, below, 50.0),
            Screen::Journal => (34.0, TAB + 70.0, ENTRY_STEP),
            Screen::Controls => (34.0, 44.0 + CONTROLS_HEIGHT, 46.0),
            _ => (34.0, 62.0, 50.0),
        };
        if wide || !told.is_empty() {
            // Длинный список садится плотнее, но строку всё ещё легко нажать.
            step = if wide && items.len() > 12 { 38.0 } else { step }.min((h - 44.0 - cap - gap - if wide { BACK_GAP } else { 0.0 }) / (items.len() - 1) as f32);
        }
        // На карте уровни вне истории и остальные пункты стоят плотнее, отдельно от склона. Длинная карта сжимается вся.
        let (mut join, mut tail) = (JOIN.0, TAIL.0);
        if screen == Screen::Levels {
            let (gaps, rest) = (lamps.saturating_sub(1) as f32, (items.len() - lamps).saturating_sub(1) as f32);
            let room = h - 44.0 - cap - gap;
            let k = (room / (step * gaps + join + tail * rest)).min(1.0);
            (join, tail) = ((join * k).max(JOIN.1), (tail * k).max(TAIL.1));
            step = step.min((room - join - tail * rest) / gaps.max(1.0));
        }
        // Из длинного журнала видна часть: фокус и по соседу с каждой стороны.
        let entries = if screen == Screen::Journal { items.len() - 1 } else { 0 };
        let unseen = if screen == Screen::Journal { menu.story.unseen(menu.page()) } else { 0 };
        let line = if unseen > 0 { ENTRY_STEP } else { 0.0 };
        let shown = entries.min((((h - 44.0 - cap - gap - line - ENTRY_TAIL) / step) as usize + 1).min(ENTRIES_SHOWN));
        // Уходящий экран остаётся, каким был: фокус уже у следующего.
        let focus = if menu.screen() == screen { menu.focus() } else { menu.top + 1 };
        let (f, last) = (focus.min(entries), entries - shown);
        (self.first, self.total) = (menu.top.clamp((f + 2).saturating_sub(shown).min(last), f.saturating_sub(1).min(last)), entries);
        let first = self.first;
        let day = items.iter().position(|i| *i == Item::Today).unwrap_or(usize::MAX);
        let slope = step * lamps.saturating_sub(1) as f32;
        let down = |i: usize| match screen {
            Screen::Levels if i >= lamps => slope + join + tail * (i - lamps) as f32,
            // Под именем героя висит гирлянда.
            Screen::Hero if i > 0 => 26.0 + step * i as f32,
            // Под спуском дня стоит вторая строка.
            Screen::Title if i > day => step * i as f32 + DAY_LINE,
            // Последним всегда «Назад», между ним и записями строка о ненайденном.
            Screen::Journal if i == entries => step * shown.saturating_sub(1) as f32 + if shown > 0 { line } else { line.min(0.0) } + if entries + unseen > 0 { ENTRY_TAIL } else { 0.0 },
            Screen::Journal => step * (i - first) as f32,
            _ if wide && i + 1 == items.len() => step * i as f32 + BACK_GAP,
            _ => step * i as f32,
        };
        let height = cap + gap + down(items.len().max(1) - 1);
        // Название держится в небе, в верхней трети; остальные меню стоят чуть выше середины.
        let top = match screen {
            Screen::Title | Screen::Loading => (h * 0.24).min(h - height - 40.0),
            _ => ((h - height) * 0.42).max(28.0),
        };
        let x = (left + if screen == Screen::Loading { 0.0 } else { INDENT }).round();
        self.heading = vec2(if matches!(screen, Screen::Title | Screen::Loading) { left } else { x }, top + cap) * u;
        let mut right = self.heading.x + measure(heading(menu, screen), if cap > 50.0 { st.title() } else { st.heading() });
        self.details = Rect::default();
        // Склон слева, названия уровней справа от него.
        let x = if screen == Screen::Levels { (left + HILL + 26.0).round() } else { x };

        let row_right = (x + 560.0).min(w - 36.0);
        for (i, &item) in items.iter().enumerate().filter(|(i, _)| screen != Screen::Journal || *i == entries || (first..first + shown).contains(i)) {
            let y = top + cap + gap + down(i);
            let step = if screen == Screen::Levels && i >= lamps { tail } else { step };
            let style = match (item, wide) {
                (Item::Begin | Item::Continue, _) => st.prompt(),
                (Item::Who, _) => st.place(),
                // «Назад» на всех экранах одного размера.
                (Item::Back, _) => st.item(),
                (_, true) | (Item::Hour | Item::Sky | Item::Ghost, _) => st.row(),
                _ => st.item(),
            };
            let label_w = measure(item.label(), style);
            // Центр строчных букв чуть выше базовой линии: по нему стоят лампочки и гирлянды.
            let mid = y - if screen == Screen::Modes { st.item() } else { style }.px / u * 0.26;
            let mut row = Row {
                item,
                index: i,
                hit: Rect::new((x - INDENT - 6.0) * u, (mid - step * 0.5) * u, label_w + (INDENT + 24.0) * u, step * u),
                bulb: vec2(x - INDENT + 6.0, mid) * u,
                label: vec2(x, y) * u,
                control: Rect::default(),
                options: [Rect::default(); OPTIONS],
                count: 0,
            };
            if i < lamps {
                let lamp = LAMPS[i];
                row.bulb.x = (left + lamp) * u;
                row.hit = Rect::new(left * u, row.hit.y, (x - left) * u + label_w + 24.0 * u, step * u);
            }
            let control_x = if item == Item::Who { x } else { x + (row_right - x) * 0.46 };
            match item.kind() {
                Kind::Button => {}
                Kind::Days => {
                    // Стрелки стоят в начале второй строки: сколько ни листай, они остаются под курсором.
                    row.hit.h += DAY_LINE * u;
                    row.count = 2;
                    for (k, o) in row.options[..2].iter_mut().enumerate() {
                        *o = Rect::new((x - 8.0 + DAY_ARROW * k as f32) * u, (y + DAY_LINE - 21.0) * u, DAY_ARROW * u, 30.0 * u);
                    }
                }
                Kind::Level => {
                    row.control = Rect::new(control_x * u, (mid - step * 0.5) * u, 220f32.min(row_right - control_x - 12.0) * u, step * u);
                    row.hit.w = (row_right - x + INDENT + 6.0) * u;
                }
                Kind::Outfits => {
                    let (from, pitch) = (row.label.x + label_w + 20.0 * u, SWATCH.2 * u);
                    row.count = OUTFITS.len();
                    for (k, o) in row.options[..row.count].iter_mut().enumerate() {
                        *o = Rect::new(from + pitch * k as f32, (mid - step * 0.5) * u, pitch, step * u);
                    }
                    row.control = Rect::new(from, row.options[0].y, pitch * row.count as f32, step * u);
                    row.hit.w = (row_right - x + INDENT + 6.0) * u;
                }
                Kind::Choice(options) => {
                    let mut ox = control_x * u;
                    for (k, o) in options.iter().enumerate() {
                        let ow = measure(o.get(), style);
                        row.options[k] = Rect::new(ox - 10.0 * u, (mid - step * 0.5) * u, ow + 20.0 * u, step * u);
                        ox += ow + 26.0 * u;
                    }
                    row.count = options.len();
                    row.control = Rect::new(control_x * u, row.options[0].y, ox - 26.0 * u - control_x * u, step * u);
                    row.hit.w = (row_right - x + INDENT + 6.0) * u;
                }
            }
            right = right.max(row.label.x + label_w).max(row.control.right());
            self.rows.push(row);
        }
        if screen == Screen::Controls {
            right = right.max(row_right * u);
        }
        if screen == Screen::Levels {
            let at = self.rows.iter().map(|r| r.hit.right()).fold(0.0, f32::max) + 14.0 * u;
            self.details = Rect::new(at, self.rows[0].bulb.y, (w - 20.0) * u - at, HILL_HEIGHT * u);
            self.details.w = self.details.w.min(300.0 * u);
            right = self.details.right();
        }
        if !told.is_empty() {
            self.details = Rect::new(x * u, (top + cap + 30.0) * u, row_right.min(x + 440.0) * u - x * u, told_height * u);
            right = right.max(self.details.right());
        }
        self.tabs = Default::default();
        if screen == Screen::Journal {
            let (mut at, y) = (x * u, (top + cap + TAB) * u);
            for (tab, p) in self.tabs.iter_mut().zip(Page::ALL) {
                let tab_w = measure(p.title().get(), st.item());
                *tab = Rect::new(at - 12.0 * u, y - 26.0 * u, tab_w + 24.0 * u, 44.0 * u);
                at += tab_w + 34.0 * u;
            }
            self.more = vec2(x, top + cap + gap + step * shown as f32) * u;
            let more_w = measure(&ending::unseen(unseen.max(1), menu.page()), st.note()) + DOTS * unseen.min(MORE_DOTS) as f32 * u;
            let at = self.rows.iter().map(|r| r.hit.right()).fold(self.more.x + more_w, f32::max).max((x + 250.0) * u) + 30.0 * u;
            self.details = Rect::new(at, (top + cap + gap) * u, ((w - 20.0) * u - at).min(400.0 * u), 100.0 * u);
            right = right.max(self.details.right());
        }
        self.column = Rect::new((left - 12.0) * u, top * u, right - (left - 12.0) * u, (height + 14.0) * u);
    }
}

/// Лампочки ненайденного: шаг и сколько их самое большее.
pub const DOTS: f32 = 14.0;
pub const MORE_DOTS: usize = 6;

/// Что рассказать о спуске под заголовком: нужна ли гирлянда огоньков и строки. Дзен молчит.
pub fn told(m: &Menu, s: Screen, roomy: bool) -> (bool, ending::Rows) {
    let quiet = |r: &quest::Report| !r.mode.info().goals;
    match s {
        Screen::Finish => match m.report.as_ref().filter(|(r, _)| !quiet(r)) {
            Some((r, record)) => (r.lights_total > 0, ending::rows(r, *record, &m.finds, m.story.closet() & !m.closet, roomy)),
            None => Default::default(),
        },
        Screen::Pause => (false, m.ride.as_ref().filter(|r| !quiet(r)).map(ending::now).unwrap_or_default()),
        _ => Default::default(),
    }
}

pub fn heading(m: &Menu, s: Screen) -> &'static str {
    let heading = match s {
        Screen::Hero => t("Кто едет?", "Who’s riding?"),
        Screen::Levels => t("Карта горы", "Mountain map"),
        Screen::Journal => t("Журнал", "Journal"),
        Screen::Modes => t("Как едем?", "How do we ride?"),
        Screen::Title | Screen::Loading => GAME,
        Screen::Pause => t("Передышка", "Taking a breather"),
        Screen::Settings => t("Настройки", "Settings"),
        Screen::Camera => t("Камера", "Camera"),
        Screen::Controls => t("Управление", "Controls"),
        Screen::Finish => m.playing.info().finish,
        Screen::Ride | Screen::Photo | Screen::Rest => same(""),
    };
    heading.get()
}

/// Клавиша или слово между клавишами.
pub enum Cap {
    Key(Text),
    Word(Text),
}
const fn key(s: &'static str) -> Cap {
    Cap::Key(same(s))
}
const OR: Cap = Cap::Word(t("или", "or"));
const STICK: Text = t("левый стик", "left stick");

/// Строки экрана «Управление»: действие, клавиши, геймпад.
pub const CONTROLS: [(Text, &[Cap], Text); 13] = [
    (t("Поворот", "Turn"), &[key("A"), key("D"), OR, key("←"), key("→")], STICK),
    (t("Быстрее, медленнее", "Faster, slower"), &[key("W"), key("S"), OR, key("↑"), key("↓")], t("триггеры", "triggers")),
    (t("Прыжок, соскок", "Jump, hop off"), &[Cap::Key(SPACE), Cap::Word(t("удержать", "hold"))], same("A")),
    (t("Сальто в полёте", "Flip in the air"), &[key("W"), key("S")], STICK),
    (t("Вращение, баланс", "Spin, balance"), &[key("A"), key("D")], STICK),
    (t("Бочка", "Barrel roll"), &[key("Q"), key("E")], same("LB, RB")),
    (t("Грэб", "Grab"), &[key("Shift")], same("X")),
    (t("Обзор", "Look around"), &[Cap::Key(MOUSE)], t("правый стик", "right stick")),
    (t("Отмотать назад", "Rewind"), &[key("Tab"), Cap::Word(t("удержать", "hold"))], same("B")),
    (t("Вернуться на трассу", "Back to the trail"), &[key("R")], same("Y")),
    (t("Режим фото", "Photo mode"), &[key("F")], t("крестовина вверх", "D-pad up")),
    (t("Пауза", "Pause"), &[key("Esc")], same("Menu")),
    (t("Полный экран", "Full screen"), if cfg!(metal) { &[key("⌃"), key("⌘"), key("F")] } else { &[key("F11")] }, same("")),
];
pub const SPACE: Text = t("Пробел", "Space");
pub const MOUSE: Text = t("Мышь", "Mouse");
pub const CONTROL_STEP: f32 = 30.5;
const CONTROLS_HEIGHT: f32 = CONTROL_STEP * (CONTROLS.len() + 1) as f32 + 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story;
    use quest::journal::ENTRIES;
    const SIZES: [(f32, f32, f32); 6] = [(1280.0, 800.0, 1.0), (3024.0, 1964.0, 2.0), (1920.0, 1080.0, 1.0), (640.0, 480.0, 1.0), (700.0, 1200.0, 1.0), (5120.0, 1440.0, 1.0)];

    const ALL: [Screen; 10] = [Screen::Title, Screen::Hero, Screen::Levels, Screen::Modes, Screen::Journal, Screen::Pause, Screen::Settings, Screen::Camera, Screen::Controls, Screen::Finish];
    fn width(t: &str, st: Style) -> f32 {
        t.chars().count() as f32 * st.px * 0.53
    }
    fn build(s: Screen, (w, h, k): (f32, f32, f32)) -> Layout {
        let (mut l, mut m) = (Layout::default(), Menu::new(crate::Settings::default()));
        m.begun = true;
        m.report = Some((story::tests::report(), true));
        m.ride = Some(story::tests::report());
        ENTRIES.iter().step_by(2).for_each(|e| m.finds.push(e));
        ENTRIES.iter().step_by(2).for_each(|e| _ = m.story.find(e.key));
        m.open(s);
        l.build(&m, s, vec2(w, h), k, &mut width);
        l
    }

    #[test]
    fn rows_fit_and_do_not_overlap() {
        for size in SIZES {
            for s in ALL {
                let l = build(s, size);
                assert!(l.column.right() <= size.0, "{s:?} {size:?}: шире окна, {}", l.column.right());
                assert!(l.column.y >= 0.0 && l.column.bottom() <= size.1, "{s:?} {size:?}: выше окна, {:?}", l.column);
                for w in l.rows.windows(2) {
                    assert!(w[0].hit.bottom() <= w[1].hit.y + 0.6, "{s:?}: строки налезают");
                }
                for r in &l.rows {
                    assert!(r.hit.h >= 26.0 * size.2, "{s:?} {size:?}: слишком мелкая строка");
                    if r.control.w > 0.0 && r.item != Item::Who {
                        let label = r.label.x + r.item.label().chars().count() as f32 * 19.0 * l.u * 0.53;
                        assert!(label < r.control.x, "{size:?} {:?}: надпись налезла на значение", r.item);
                    }
                    for k in 1..r.count {
                        assert!(r.options[k - 1].right() <= r.options[k].x + 0.1);
                    }
                }
            }
        }
    }

    #[test]
    fn details_have_room() {
        for size in SIZES {
            for s in [Screen::Levels, Screen::Finish, Screen::Pause] {
                let l = build(s, size);
                let widest = core3d::level::STORY.iter().flat_map(|id| id.info().goals).map(|g| width(&story::goal(*g), Styles { u: l.u }.note())).fold(0.0, f32::max);
                assert!(l.details.w >= widest + 24.0 * l.u, "{s:?} {size:?}: целям тесно, {} < {widest}", l.details.w);
                assert!(l.details.right() <= size.0 && l.details.bottom() < size.1, "{s:?} {size:?} {:?}", l.details);
                if s != Screen::Levels {
                    assert!(l.details.bottom() < l.rows[0].hit.y + 1.0, "итоги над пунктами");
                }
            }
        }
    }

    /// Двенадцать уровней: весь склон истории или большинство вне её.
    #[test]
    fn twelve_levels_fit() {
        use core3d::level::LevelId::*;
        const LONG: [Item; 14] = {
            let mut a = [Item::Level(Summit); 14];
            (a[12], a[13]) = (Item::Modes, Item::Back);
            a
        };
        const WIDE: [Item; 14] = {
            let mut a = [Item::Level(Free); 14];
            (a[0], a[1], a[2], a[3], a[4]) = (Item::Level(Summit), Item::Level(BearForest), Item::Level(Avalanche), Item::Level(Sawmill), Item::Level(Village));
            (a[12], a[13]) = (Item::Modes, Item::Back);
            a
        };
        for (map, lamps) in [(&LONG, 12), (&WIDE, 5)] {
            for size in SIZES {
                let (mut l, mut m) = (Layout::default(), Menu::new(crate::Settings::default()));
                m.map = map;
                l.build(&m, Screen::Levels, vec2(size.0, size.1), size.2, &mut width);
                assert_eq!((l.lamps, l.rows.len()), (lamps, 14));
                assert!(l.column.y >= 0.0 && l.column.bottom() <= size.1, "{size:?}: выше окна, {:?}", l.column);
                assert!(l.rows.windows(2).all(|w| w[0].hit.bottom() <= w[1].hit.y + 0.6), "{size:?}: строки налезают");
                assert!(l.rows.iter().all(|r| r.hit.h >= 25.0 * size.2), "{size:?}: слишком мелкая строка");
            }
        }
    }

    #[test]
    fn level_follows_pointer() {
        let l = build(Screen::Settings, SIZES[0]);
        let r = l.rows.iter().find(|r| r.item == Item::Music).unwrap();
        assert_eq!([r.level_at(0.0), r.level_at(r.control.x + r.control.w * 0.5), r.level_at(9999.0)], [0, 5, 10]);
    }

    #[test]
    fn title_does_not_move_when_loading_ends() {
        assert_eq!(build(Screen::Loading, SIZES[1]).heading, build(Screen::Title, SIZES[1]).heading);
    }
}
