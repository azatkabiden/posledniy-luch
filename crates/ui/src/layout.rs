//! Раскладка меню: из размера окна в пиксельные прямоугольники. Без рисования, поэтому проверяется тестами.
use crate::{
    menu::{Item, Kind, Screen},
    paint::Rect,
    text::{Face, Style},
};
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
}
impl Default for Layout {
    fn default() -> Self {
        Self { screen: Screen::Loading, size: Vec2::ZERO, u: 1.0, heading: Vec2::ZERO, rows: Vec::with_capacity(crate::menu::MAX_ROWS), column: Rect::default() }
    }
}

/// Отступ надписей от лампочки.
const INDENT: f32 = 30.0;

impl Layout {
    /// `measure` возвращает ширину строки в пикселях.
    pub fn build(&mut self, screen: Screen, size: Vec2, scale: f32, measure: &mut dyn FnMut(&str, Style) -> f32) {
        let u = unit(size, scale);
        let st = Styles { u };
        self.rows.clear();
        (self.screen, self.size, self.u) = (screen, size, u);
        let (w, h) = (size.x / u, size.y / u);
        let left = (w * 0.085).clamp(36.0, 150.0);
        let items = screen.items();

        // Высоты в единицах: заголовок, зазор под ним, строка.
        let wide = matches!(screen, Screen::Settings);
        let (cap, gap, step) = match screen {
            Screen::Title | Screen::Loading => (66.0, 104.0, 44.0),
            Screen::Settings => (34.0, 56.0, 46.0),
            Screen::Controls => (34.0, 44.0 + CONTROLS_HEIGHT, 46.0),
            _ => (34.0, 62.0, 50.0),
        };
        let height = cap + gap + step * (items.len().max(1) - 1) as f32;
        // Название держится в небе, в верхней трети; остальные меню стоят чуть выше середины.
        let top = match screen {
            Screen::Title | Screen::Loading => (h * 0.24).min(h - height - 40.0),
            _ => ((h - height) * 0.42).max(28.0),
        };
        let x = (left + if screen == Screen::Loading { 0.0 } else { INDENT }).round();
        self.heading = vec2(if matches!(screen, Screen::Title | Screen::Loading) { left } else { x }, top + cap) * u;
        let mut right = self.heading.x + measure(heading(screen), if cap > 50.0 { st.title() } else { st.heading() });

        let row_right = (x + 560.0).min(w - 36.0);
        for (i, &item) in items.iter().enumerate() {
            let y = top + cap + gap + step * i as f32;
            let style = match (item, wide) {
                (Item::Descend, _) => st.prompt(),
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
            let control_x = x + (row_right - x) * 0.46;
            match item.kind() {
                Kind::Button => {}
                Kind::Level => {
                    row.control = Rect::new(control_x * u, (mid - step * 0.5) * u, 220f32.min(row_right - control_x - 12.0) * u, step * u);
                    row.hit.w = (row_right - x + INDENT + 6.0) * u;
                }
                Kind::Choice(options) => {
                    let mut ox = control_x * u;
                    for (k, o) in options.iter().enumerate() {
                        let ow = measure(o, style);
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
        self.column = Rect::new((left - 12.0) * u, top * u, right - (left - 12.0) * u, (height + 14.0) * u);
    }
}

pub fn heading(s: Screen) -> &'static str {
    match s {
        Screen::Title | Screen::Loading => "Последний луч",
        Screen::Pause => "Передышка",
        Screen::Settings => "Настройки",
        Screen::Controls => "Управление",
        Screen::Finish => "Вот и деревня",
        Screen::Ride | Screen::Photo | Screen::Rest => "",
    }
}

/// Строки экрана «Управление»: действие, клавиши, геймпад.
pub const CONTROLS: [(&str, &[&str], &str); 9] = [
    ("Поворот", &["A", "D", "или", "←", "→"], "левый стик"),
    ("Быстрее, тише", &["W", "S", "или", "↑", "↓"], "триггеры"),
    ("Прыжок", &["Пробел", "удержать"], "A"),
    ("Грэб в полёте", &["Shift"], "X"),
    ("Обзор", &["Мышь"], "правый стик"),
    ("На маршрут", &["R"], "Y"),
    ("Режим фото", &["F"], "крестовина вверх"),
    ("Пауза", &["Esc"], "Menu"),
    ("Полный экран", &["⌃", "⌘", "F"], ""),
];
pub const CONTROL_STEP: f32 = 38.0;
const CONTROLS_HEIGHT: f32 = CONTROL_STEP * (CONTROLS.len() + 1) as f32 + 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    const SIZES: [(f32, f32, f32); 6] = [(1280.0, 800.0, 1.0), (3024.0, 1964.0, 2.0), (1920.0, 1080.0, 1.0), (640.0, 480.0, 1.0), (700.0, 1200.0, 1.0), (5120.0, 1440.0, 1.0)];

    fn build(s: Screen, (w, h, k): (f32, f32, f32)) -> Layout {
        let mut l = Layout::default();
        l.build(s, vec2(w, h), k, &mut |t, st| t.chars().count() as f32 * st.px * 0.53);
        l
    }

    #[test]
    fn rows_fit_and_do_not_overlap() {
        for size in SIZES {
            for s in [Screen::Title, Screen::Pause, Screen::Settings, Screen::Controls, Screen::Finish] {
                let l = build(s, size);
                assert!(l.column.right() <= size.0, "{s:?} {size:?}: шире окна, {}", l.column.right());
                assert!(l.column.y >= 0.0 && l.column.bottom() <= size.1, "{s:?} {size:?}: выше окна, {:?}", l.column);
                for w in l.rows.windows(2) {
                    assert!(w[0].hit.bottom() <= w[1].hit.y + 0.6, "{s:?}: строки налезают");
                }
                for r in &l.rows {
                    assert!(r.hit.h >= 28.0 * size.2, "{s:?} {size:?}: слишком мелкая строка");
                    if r.control.w > 0.0 {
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
