//! Раскладка меню: из размера окна в пиксельные прямоугольники. Без рисования, поэтому проверяется тестами.
use crate::{
    menu::{Item, Kind, Menu, Screen},
    paint::Rect,
    story,
    text::{Face, Style},
};
use core3d::lang::{GAME, Text, same, t};
use glam::{Vec2, vec2};

/// Все размеры интерфейса заданы для окна 1280×800 и растут вместе с ним.
/// `unit` это сколько пикселей экрана в одной такой единице.
pub fn unit(size: Vec2, scale: f32) -> f32 {
    let pt = size / scale;
    scale * (pt.x / 1280.0).min(pt.y / 800.0).clamp(0.82, 1.5)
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

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub item: Item,
    /// Куда можно нажать.
    pub hit: Rect,
    /// Лампочка фокуса.
    pub bulb: Vec2,
    /// Начало надписи на базовой линии.
    pub label: Vec2,
    /// Гирлянда громкости или весь ряд вариантов.
    pub control: Rect,
    pub options: [Rect; 3],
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
    /// Подробности: справа от карты горы или между заголовком и пунктами финиша.
    pub details: Rect,
}
impl Default for Layout {
    fn default() -> Self {
        Self { screen: Screen::Loading, size: Vec2::ZERO, u: 1.0, heading: Vec2::ZERO, rows: Vec::with_capacity(crate::menu::MAX_ROWS), column: Rect::default(), details: Rect::default() }
    }
}

/// Отступ надписей от лампочки.
const INDENT: f32 = 30.0;
/// Карта горы: ширина склона, шаг между уровнями, где на склоне стоит каждый фонарь.
pub const HILL: f32 = 120.0;
const HILL_STEP: f32 = 60.0;
pub const LAMPS: [f32; 5] = [60.0, 44.0, 74.0, 40.0, 82.0];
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
        let report = menu.report.filter(|_| screen == Screen::Finish);

        // Высоты в единицах: заголовок, зазор под ним, строка.
        let wide = matches!(screen, Screen::Settings);
        let (cap, gap, mut step) = match screen {
            Screen::Title | Screen::Loading => (66.0, 104.0, 44.0),
            Screen::Settings => (34.0, 54.0, 42.0),
            Screen::Hero => (34.0, 104.0, 46.0),
            Screen::Levels => (34.0, 66.0, HILL_STEP),
            Screen::Finish => (34.0, 62.0 + report.map_or(0.0, |r| (r.0.goals.len() + 2) as f32 * DETAIL_STEP + 34.0), 48.0),
            Screen::Controls => (34.0, 44.0 + CONTROLS_HEIGHT, 46.0),
            _ => (34.0, 62.0, 50.0),
        };
        if wide {
            // В низком окне длинный список садится плотнее, но строку всё ещё легко нажать.
            step = step.min((h - 44.0 - cap - gap) / (items.len() - 1) as f32);
        }
        // На карте два последних пункта стоят плотнее, отдельно от склона.
        let down = |i: usize| match screen {
            Screen::Levels if i >= LAMPS.len() => HILL_STEP * 4.0 + 66.0 + 44.0 * (i - LAMPS.len()) as f32,
            // Под именем героя висит гирлянда.
            Screen::Hero if i > 0 => 26.0 + step * i as f32,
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
        for (i, &item) in items.iter().enumerate() {
            let y = top + cap + gap + down(i);
            let step = if screen == Screen::Levels && i >= LAMPS.len() { 44.0 } else { step };
            let style = match (item, wide) {
                (Item::Begin | Item::Continue, _) => st.prompt(),
                (Item::Who, _) => st.place(),
                (_, true) => st.row(),
                _ => st.item(),
            };
            let label_w = measure(item.label(), style);
            // Центр строчных букв чуть выше базовой линии: по нему стоят лампочки и гирлянды.
            let mid = y - style.px / u * 0.26;
            let mut row = Row {
                item,
                hit: Rect::new((x - INDENT - 6.0) * u, (mid - step * 0.5) * u, label_w + (INDENT + 24.0) * u, step * u),
                bulb: vec2(x - INDENT + 6.0, mid) * u,
                label: vec2(x, y) * u,
                control: Rect::default(),
                options: [Rect::default(); 3],
                count: 0,
            };
            if let (Item::Level(_), Some(lamp)) = (item, LAMPS.get(i)) {
                row.bulb.x = (left + lamp) * u;
                row.hit = Rect::new(left * u, row.hit.y, (x - left) * u + label_w + 24.0 * u, step * u);
            }
            let control_x = if item == Item::Who { x } else { x + (row_right - x) * 0.46 };
            match item.kind() {
                Kind::Button => {}
                Kind::Level => {
                    row.control = Rect::new(control_x * u, (mid - step * 0.5) * u, 220f32.min(row_right - control_x - 12.0) * u, step * u);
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
            self.details = Rect::new(at, self.rows[0].bulb.y, (w - 20.0) * u - at, HILL_STEP * 4.0 * u);
            self.details.w = self.details.w.min(300.0 * u);
            right = self.details.right();
        }
        if let Some((r, _)) = report {
            self.details = Rect::new(x * u, (top + cap + 46.0) * u, row_right.min(x + 360.0) * u - x * u, (r.goals.len() + 2) as f32 * DETAIL_STEP * u);
            right = right.max(self.details.right());
        }
        self.column = Rect::new((left - 12.0) * u, top * u, right - (left - 12.0) * u, (height + 14.0) * u);
    }
}

pub fn heading(m: &Menu, s: Screen) -> &'static str {
    let heading = match s {
        Screen::Hero => t("Кто едет?", "Who’s riding?"),
        Screen::Levels => t("Карта горы", "Mountain map"),
        Screen::Title | Screen::Loading => GAME,
        Screen::Pause => t("Передышка", "Taking a breather"),
        Screen::Settings => t("Настройки", "Settings"),
        Screen::Controls => t("Управление", "Controls"),
        Screen::Finish => story::finish(m.playing),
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
pub const CONTROLS: [(Text, &[Cap], Text); 12] = [
    (t("Поворот", "Turn"), &[key("A"), key("D"), OR, key("←"), key("→")], STICK),
    (t("Быстрее, тише", "Faster, slower"), &[key("W"), key("S"), OR, key("↑"), key("↓")], t("триггеры", "triggers")),
    (t("Прыжок, соскок", "Jump, hop off"), &[Cap::Key(SPACE), Cap::Word(t("удержать", "hold"))], same("A")),
    (t("Сальто в полёте", "Flip in the air"), &[key("W"), key("S")], STICK),
    (t("Вращение, баланс", "Spin, balance"), &[key("A"), key("D")], STICK),
    (t("Бочка", "Barrel roll"), &[key("Q"), key("E")], same("LB, RB")),
    (t("Грэб", "Grab"), &[key("Shift")], same("X")),
    (t("Обзор", "Look around"), &[Cap::Key(MOUSE)], t("правый стик", "right stick")),
    (t("Вернуться на трассу", "Back to the trail"), &[key("R")], same("Y")),
    (t("Режим фото", "Photo mode"), &[key("F")], t("крестовина вверх", "D-pad up")),
    (t("Пауза", "Pause"), &[key("Esc")], same("Menu")),
    (t("Полный экран", "Full screen"), if cfg!(metal) { &[key("⌃"), key("⌘"), key("F")] } else { &[key("F11")] }, same("")),
];
pub const SPACE: Text = t("Пробел", "Space");
pub const MOUSE: Text = t("Мышь", "Mouse");
pub const CONTROL_STEP: f32 = 33.0;
const CONTROLS_HEIGHT: f32 = CONTROL_STEP * (CONTROLS.len() + 1) as f32 + 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    const SIZES: [(f32, f32, f32); 6] = [(1280.0, 800.0, 1.0), (3024.0, 1964.0, 2.0), (1920.0, 1080.0, 1.0), (640.0, 480.0, 1.0), (700.0, 1200.0, 1.0), (5120.0, 1440.0, 1.0)];

    const ALL: [Screen; 7] = [Screen::Title, Screen::Hero, Screen::Levels, Screen::Pause, Screen::Settings, Screen::Controls, Screen::Finish];
    fn width(t: &str, st: Style) -> f32 {
        t.chars().count() as f32 * st.px * 0.53
    }
    fn build(s: Screen, (w, h, k): (f32, f32, f32)) -> Layout {
        let (mut l, mut m) = (Layout::default(), Menu::new(crate::Settings::default()));
        m.begun = true;
        m.report = Some((story::tests::report(), true));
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
                    assert!(r.hit.h >= 28.0 * size.2, "{s:?} {size:?}: слишком мелкая строка");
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
            for s in [Screen::Levels, Screen::Finish] {
                let l = build(s, size);
                let widest = core3d::level::STORY.iter().flat_map(|id| story::goals(*id)).map(|g| width(&story::goal(*g), Styles { u: l.u }.note())).fold(0.0, f32::max);
                assert!(l.details.w >= widest + 24.0 * l.u, "{s:?} {size:?}: целям тесно, {} < {widest}", l.details.w);
                assert!(l.details.right() <= size.0 && l.details.bottom() < size.1, "{s:?} {size:?} {:?}", l.details);
                if s == Screen::Finish {
                    assert!(l.details.bottom() < l.rows[0].hit.y + 1.0, "итоги над пунктами");
                }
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
