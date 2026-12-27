//! Рисование экранов. Мотив один: гирлянда. Она показывает загрузку, фокус и громкость.
use crate::{
    ending,
    hud::{Hud, Seg},
    layout::{self, CONTROL_STEP, Cap, CONTROLS, DETAIL_STEP, HILL, Layout, Styles},
    line,
    menu::{Item, Kind, MAX_ROWS, Menu, Screen},
    paint::{Color, NIGHT, Paint, Rect, cord_at},
    story,
};
use core3d::{
    both,
    lang::{GAME, tr},
    level::{Character, Goal},
};
use glam::{Vec2, vec2};
use quest::{Page, journal::ENTRIES};

const CREAM: Color = Color::rgb(255, 243, 226);
const MUTED: Color = Color::rgb(238, 223, 208);
const AMBER: Color = Color::rgb(255, 216, 146);
const BULB: Color = Color::rgb(255, 236, 196);
const DARK_BULB: Color = Color::rgb(146, 116, 104);
const GLOW: Color = Color::rgb(255, 150, 62);
const WIRE: Color = Color::rgb(128, 98, 96);

pub fn ease(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

fn bulb(p: &mut Paint, at: Vec2, r: f32, lit: f32) {
    p.glow(at, r * 6.5, GLOW.alpha(0.55 * lit));
    p.dot(at, r, DARK_BULB.mix(BULB, lit));
}

/// Заставка загрузки: вечернее небо игры и отсвет ушедшего солнца.
pub fn backdrop(p: &mut Paint, size: Vec2, alpha: f32) {
    let a = p.alpha;
    p.alpha = alpha;
    const STOPS: [Color; 5] = [Color::rgb(27, 24, 52), Color::rgb(48, 37, 74), Color::rgb(84, 55, 90), Color::rgb(128, 74, 92), Color::rgb(160, 94, 92)];
    // Полосы край в край по целым пикселям: иначе на стыке видна нить. Плавный ход между ключами прячет изломы.
    const N: usize = 32;
    let at = |i: usize| {
        let t = i as f32 / N as f32 * (STOPS.len() - 1) as f32;
        let k = (t as usize).min(STOPS.len() - 2);
        STOPS[k].mix(STOPS[k + 1], t - k as f32)
    };
    for i in 0..N {
        let (y0, y1) = ((i as f32 / N as f32 * size.y).round(), ((i + 1) as f32 / N as f32 * size.y).round());
        p.gradient(Rect::new(0.0, y0, size.x, y1 - y0), 0.0, at(i), at(i + 1));
    }
    let sun = vec2(size.x * 0.78, size.y * 0.98);
    p.glow(sun, size.y * 0.95, Color::rgb(255, 138, 66).alpha(0.42));
    p.glow(sun, size.y * 0.42, Color::rgb(255, 196, 120).alpha(0.42));
    p.alpha = a;
}

/// Название и гирлянда под ним: общие для загрузки и старта, поэтому не мигают между ними.
pub fn title(p: &mut Paint, l: &Layout, lights: f32, backing: f32, time: f32) {
    let st = Styles { u: l.u };
    let u = l.u;
    let w = p.text.width(GAME.get(), st.title());
    // Вечер сгущается из левого верхнего угла; снег внизу и правая половина остаются светлыми.
    let (right, bottom) = (l.heading.x + w - 30.0 * u, l.rows.last().map_or(l.heading.y + 50.0 * u, |r| r.hit.bottom() - 50.0 * u));
    p.scrim(Rect::new(-400.0 * u, -400.0 * u, right + 400.0 * u, bottom + 400.0 * u), 160.0 * u, 460.0 * u, backing);
    p.text(GAME.get(), l.heading, st.title(), CREAM);
    let (a, b) = (l.heading + vec2(2.0, 32.0) * u, l.heading + vec2(w / u - 2.0, 30.0) * u);
    let sag = 15.0 * u;
    p.cord(a, b, sag, 1.6 * u, WIRE);
    const N: usize = 13;
    for i in 0..N {
        let t = (i as f32 + 0.5) / N as f32;
        // Лампочки чуть живут, каждая в своём ритме; размах мал, чтобы не отвлекать.
        let breath = 1.0 - 0.10 * (0.5 + 0.5 * (time * 0.9 + i as f32 * 2.4).sin());
        bulb(p, cord_at(a, b, sag, t) + vec2(0.0, 3.2 * u), 3.4 * u, ((lights * N as f32 - i as f32).clamp(0.0, 1.0)) * breath);
    }
}

pub fn menu(p: &mut Paint, l: &Layout, m: &Menu, current: bool) {
    let (st, u) = (Styles { u: l.u }, l.u);
    let title = l.screen == Screen::Title;
    if !title {
        // Плотная колонка слева на всю высоту, картинка остаётся видна справа.
        let solid = l.column.right() + 16.0 * u;
        p.side_scrim(l.size, solid, (l.size.x - solid).max(l.size.x * 0.3) * 0.8, 1.0);
        p.text(layout::heading(m, l.screen), l.heading, st.heading(), CREAM);
        if let Some(last) = l.rows.last() {
            // На карте провод заменяет сам спуск, а к последним пунктам он уходит из его конца.
            let from = if l.screen == Screen::Levels { l.rows[l.lamps].bulb } else { vec2(last.bulb.x, -4.0 * u) };
            p.line(from, last.bulb, 1.6 * u, WIRE);
        }
    }
    match l.screen {
        Screen::Hero => hero(p, l, m, st),
        Screen::Levels => {
            hill(p, l, m, st, current);
            card(p, l, m, st);
        }
        Screen::Modes => modes(p, l, m, st),
        Screen::Finish | Screen::Pause => result(p, l, m, st, current),
        Screen::Journal => journal(p, l, m, st),
        _ => {}
    }
    for (i, r) in l.rows.iter().enumerate() {
        // Уровни и герои рисуются по-своему.
        if i < l.lamps || r.item == Item::Who {
            continue;
        }
        let lit = if current { m.lit(r.index) } else { (l.rows.len() == 1) as u8 as f32 };
        let entry = matches!(r.item, Item::Entry(_));
        // Журнал продолжается за краем: крайняя видимая строка бледнее.
        let edge = entry && (r.index == l.first && l.first > 0 || i + 2 == l.rows.len() && r.index + 1 < l.total);
        let color = MUTED.mix(AMBER, lit).alpha(if edge { 0.4 } else { 1.0 });
        // Найденное горит и без фокуса.
        bulb(p, r.bulb, (3.2 + 1.6 * lit) * u, if entry { if edge { 0.3 } else { 0.7 + 0.3 * lit } } else { lit });
        let style = match r.item {
            Item::Begin | Item::Continue => st.prompt(),
            _ if l.screen == Screen::Settings => st.row(),
            _ => st.item(),
        };
        let shut = matches!(r.item, Item::Level(id) if !m.story.is_open(id));
        let w = p.text(r.item.label(), r.label, style, if shut { color.alpha(SHUT) } else { color });
        let note = match r.item {
            Item::Continue => Some(m.target().title()),
            Item::Modes => Some(m.settings.mode.info().title),
            _ => None,
        };
        if let Some(note) = note {
            p.text(note.get(), r.label + vec2(w + 16.0 * u, 0.0), st.note(), MUTED);
        }
        match r.item.kind() {
            Kind::Button => {}
            Kind::Choice(options) => {
                let v = m.value(r.item);
                for (k, o) in options.iter().enumerate() {
                    let q = r.options[k];
                    let at = vec2(q.x + 10.0 * u, r.label.y);
                    if k == v {
                        let pill = Rect::new(q.x, r.bulb.y - 15.0 * u, q.w, 30.0 * u);
                        p.rect(pill, 15.0 * u, AMBER.alpha(0.13 + 0.09 * lit));
                        p.border(pill, 15.0 * u, 1.5 * u, AMBER.alpha(0.55 + 0.45 * lit));
                        p.text(o.get(), at, style, CREAM.mix(AMBER, lit));
                    } else {
                        p.text(o.get(), at, style, MUTED);
                    }
                }
            }
            Kind::Level => level(p, r.control, r.bulb.y, m.value(r.item), lit, u),
        }
    }
    if l.screen == Screen::Controls {
        controls(p, l, st);
    }
}

/// Громкость: десять лампочек на провисающем проводе, горит столько, сколько выбрано.
fn level(p: &mut Paint, c: Rect, mid: f32, value: usize, lit: f32, u: f32) {
    let (a, b, sag) = (vec2(c.x, mid - 5.0 * u), vec2(c.right(), mid - 5.0 * u), 9.0 * u);
    p.cord(a, b, sag, 1.4 * u, WIRE.mix(AMBER, 0.25 * lit));
    for i in 1..=10 {
        let on = if i <= value { 1.0 } else { 0.0 };
        bulb(p, cord_at(a, b, sag, (i as f32 - 0.5) / 10.0) + vec2(0.0, 2.6 * u), 3.6 * u, on * (0.72 + 0.28 * lit));
    }
}

fn key_width(p: &mut Paint, st: Styles, k: &str) -> f32 {
    (p.text.width(k, st.key()) + 18.0 * st.u).max(28.0 * st.u)
}
/// Клавиша: светлая рамка, чуть толще снизу. `mid` это середина строки.
fn key(p: &mut Paint, st: Styles, k: &str, x: f32, mid: f32) -> f32 {
    let (u, w) = (st.u, key_width(p, st, k));
    let r = Rect::new(x, mid - 14.0 * u, w, 28.0 * u);
    p.rect(Rect::new(r.x, r.y + 2.0 * u, r.w, r.h), 7.0 * u, MUTED.alpha(0.55));
    p.rect(r, 7.0 * u, Color::rgb(62, 46, 66));
    p.border(r, 7.0 * u, 1.3 * u, MUTED.alpha(0.75));
    p.text_centered(k, x + w * 0.5, mid + st.key().px * 0.35, st.key(), CREAM);
    w
}

/// «Кто едет?»: два имени, под выбранным висит гирлянда.
fn hero(p: &mut Paint, l: &Layout, m: &Menu, st: Styles) {
    let u = st.u;
    let r = &l.rows[0];
    let about = match m.story.character {
        Character::Snowboarder => tr("Доска, широкие дуги, грэбы", "A board, wide turns, grabs"),
        Character::Skier => tr("Лыжи и палки, быстрые повороты", "Skis and poles, quick turns"),
    };
    p.text(about, vec2(l.heading.x, l.heading.y + 38.0 * u), st.note(), MUTED);
    let lit = m.lit(0);
    bulb(p, r.bulb, (3.2 + 1.6 * lit) * u, lit);
    let Kind::Choice(names) = r.item.kind() else { return };
    for (k, name) in names.iter().enumerate() {
        let on = k == m.value(r.item);
        let at = vec2(r.options[k].x + 10.0 * u, r.label.y);
        let w = p.text(name.get(), at, st.place(), if on { AMBER } else { MUTED });
        if on {
            chosen(p, at, w, u);
        }
    }
}
/// Гирлянда под выбранным.
fn chosen(p: &mut Paint, at: Vec2, w: f32, u: f32) {
    let (a, b, sag) = (at + vec2(0.0, 13.0 * u), at + vec2(w, 13.0 * u), 6.0 * u);
    p.cord(a, b, sag, 1.4 * u, WIRE);
    for i in 0..5 {
        bulb(p, cord_at(a, b, sag, (i as f32 + 0.5) / 5.0) + vec2(0.0, 2.4 * u), 2.6 * u, 1.0);
    }
}

/// «Как едем?»: под заголовком пара слов о режиме в фокусе, под нынешним висит гирлянда.
fn modes(p: &mut Paint, l: &Layout, m: &Menu, st: Styles) {
    let u = st.u;
    let now = m.settings.mode;
    let looked = match m.focused() {
        Some(Item::Mode(mode)) if m.screen() == Screen::Modes => mode,
        _ => now,
    };
    p.text(looked.info().about.get(), vec2(l.heading.x, l.heading.y + 38.0 * u), st.note(), MUTED);
    if let Some(r) = l.rows.iter().find(|r| r.item == Item::Mode(now)) {
        let w = p.text.width(r.item.label(), st.item());
        chosen(p, r.label, w, u);
    }
}

/// Плавная ломаная через точки.
fn trace(p: &mut Paint, points: &[Vec2], width: f32, c: Color) {
    let n = points.len();
    let mut from = points[0];
    for i in 0..n - 1 {
        let (a, b) = (points[i], points[i + 1]);
        let (before, after) = (points[i.saturating_sub(1)], points[(i + 2).min(n - 1)]);
        let (m0, m1) = ((b - before) * 0.5, (after - a) * 0.5);
        for k in 1..=8 {
            let t = k as f32 / 8.0;
            let (t2, t3) = (t * t, t * t * t);
            let to = a * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2);
            p.line(from, to, width, c);
            from = to;
        }
    }
}

/// Закрытый уровень едва виден.
const SHUT: f32 = 0.72;
/// Контур горы в единицах от левого края и от первого фонаря, для склона высотой `HILL_HEIGHT`.
const LEFT: [(f32, f32); 9] = [(60.0, -40.0), (47.0, -20.0), (42.0, -16.0), (31.0, 18.0), (33.0, 30.0), (20.0, 82.0), (14.0, 104.0), (8.0, 176.0), (-4.0, 262.0)];
const RIGHT: [(f32, f32); 9] = [(60.0, -40.0), (71.0, -21.0), (77.0, -19.0), (87.0, 12.0), (86.0, 26.0), (98.0, 74.0), (103.0, 92.0), (112.0, 170.0), (HILL + 4.0, 262.0)];

/// Склон с фонарями: пройденный горит, открытый ждёт, закрытый едва виден.
fn hill(p: &mut Paint, l: &Layout, m: &Menu, st: Styles, current: bool) {
    let u = st.u;
    let (left, top) = (l.rows[0].hit.x, l.rows[0].bulb.y);
    // Контур тянется вместе со склоном, вершина над первым фонарём остаётся как есть.
    let tall = (l.rows[l.lamps - 1].bulb.y - top) / (layout::HILL_HEIGHT * u);
    for side in [LEFT, RIGHT] {
        let at = |i: usize| vec2(left + side[i].0 * u, top + side[i].1 * if side[i].1 > 0.0 { tall } else { 1.0 } * u);
        (0..side.len() - 1).for_each(|i| p.line(at(i), at(i + 1), 1.5 * u, WIRE.mix(MUTED, 0.18)));
    }
    let after = l.rows[l.lamps].bulb;
    let mut way = [after; MAX_ROWS + 3];
    way[0] = vec2(left + 60.0 * u, top - 40.0 * u);
    l.rows[..l.lamps].iter().zip(&mut way[1..]).for_each(|(r, w)| *w = r.bulb);
    way[l.lamps + 1] = after - vec2(40.0, 26.0) * u;
    trace(p, &way[..l.lamps + 3], 1.6 * u, WIRE.mix(MUTED, 0.35));
    let hours = l.rows[0].hit.h >= layout::HOUR_STEP * u;
    for i in 0..l.lamps {
        let Item::Level(id) = l.rows[i].item else { continue };
        let (r, lit) = (&l.rows[i], if current { m.lit(i) } else { 0.0 });
        let (open, done) = (m.story.is_open(id), m.story.best(id).done);
        if lit > 0.01 {
            p.line(r.bulb, vec2(r.label.x - 10.0 * u, r.bulb.y), 1.4 * u, AMBER.alpha(0.55 * lit));
        }
        if open {
            bulb(p, r.bulb, (4.6 + 1.4 * lit) * u, if done { 1.0 } else { 0.28 * lit });
            let ring = 9.0 * u;
            p.border(Rect::new(r.bulb.x - ring, r.bulb.y - ring, 2.0 * ring, 2.0 * ring), ring, 1.4 * u, AMBER.alpha(if done { lit } else { 0.55 + 0.45 * lit }));
        } else {
            p.dot(r.bulb, (3.0 + lit) * u, DARK_BULB);
        }
        let quiet = if open { 1.0 } else { SHUT };
        p.text(id.title().get(), r.label, st.item(), MUTED.mix(AMBER, lit).alpha(quiet));
        if hours {
            p.text(id.info().hour.get(), r.label + vec2(0.0, 20.0 * u), st.note(), MUTED.alpha(quiet));
        }
    }
}

fn goal(p: &mut Paint, at: Vec2, st: Styles, g: Goal, done: bool) {
    let u = st.u;
    bulb(p, at + vec2(6.0 * u, -st.note().px * 0.3), 4.0 * u, done as u8 as f32);
    p.text(&story::goal(g), at + vec2(22.0 * u, 0.0), st.note(), if done { CREAM } else { MUTED });
}

/// Рядом с картой: что ждёт на выбранном уровне и что уже получилось.
fn card(p: &mut Paint, l: &Layout, m: &Menu, st: Styles) {
    let u = st.u;
    let id = match m.focused() {
        Some(Item::Level(id)) if m.screen() == Screen::Levels => id,
        _ => m.target(),
    };
    let mut at = vec2(l.details.x, l.details.y + st.note().px * 0.34);
    let mut down = |k: f32| {
        at.y += k * DETAIL_STEP * u;
        at
    };
    p.text(id.info().intro.get(), down(0.0), st.note(), CREAM);
    if let Some(before) = id.opener().filter(|_| !m.story.is_open(id)) {
        p.text(&both!(line!, "Сначала «{}»", "First, finish {}", before.title()), down(1.0), st.note(), MUTED);
        return;
    }
    let mode = m.settings.mode.info();
    if !mode.goals || id.info().goals.is_empty() {
        p.text(if mode.goals { tr("Без погони и целей", "No chase, no goals") } else { mode.about.get() }, down(1.0), st.note(), MUTED);
        return;
    }
    let best = m.story.best(id);
    down(0.3);
    for (i, g) in id.info().goals.iter().enumerate() {
        goal(p, down(1.0), st, *g, best.goals >> i & 1 == 1);
    }
    down(0.3);
    if let Some(t) = m.story.rival(id, m.story.character) {
        p.text(&both!(line!, "Лучшее время {}", "Best time {}", story::clock(t)), down(1.0), st.note(), MUTED);
    }
    if best.done {
        p.text(&both!(line!, "Огоньков собрано {}", "Lights gathered: {}", best.lights), down(1.0), st.note(), MUTED);
    }
}

/// Спуск словами: гирлянда всех огоньков уровня, что собрано, цели, время, находки.
fn result(p: &mut Paint, l: &Layout, m: &Menu, st: Styles, current: bool) {
    let u = st.u;
    let (garland, rows) = layout::told(m, l.screen, l.roomy);
    let mut at = vec2(l.details.x, l.details.y);
    if let Some((r, _)) = m.report.as_ref().filter(|_| garland) {
        let (a, b, sag) = (at, at + vec2(ending::GARLAND.0.min(l.details.w / u), 0.0) * u, ending::GARLAND.1 * u);
        p.cord(a, b, sag, 1.5 * u, WIRE);
        // Собранные загораются по очереди слева направо.
        let run = if m.reduce_motion || !current { 1.0 } else { (m.age() - 0.2) / 0.6 };
        let n = r.lights_total as f32;
        for i in 0..r.lights_total {
            let lit = if i < r.lights { (run * r.lights as f32 - i as f32).clamp(0.0, 1.0) } else { 0.0 };
            bulb(p, cord_at(a, b, sag, (i as f32 + 0.5) / n) + vec2(0.0, 2.8 * u), 3.0 * u, lit);
        }
        at.y += ending::GARLAND_ROOM * u;
    }
    at.y += st.note().px * 0.9;
    for r in rows.iter() {
        at.y += if r.gap { ending::GAP * u } else { 0.0 };
        let color = if r.best { AMBER } else if r.bulb == Some(false) { MUTED } else { CREAM };
        let mut x = at.x;
        if let Some(done) = r.bulb {
            bulb(p, vec2(x + 6.0 * u, at.y - st.note().px * 0.3), 4.0 * u, done as u8 as f32);
            x += 22.0 * u;
        }
        x += p.text(&r.text, vec2(x, at.y), st.note(), color) + 14.0 * u;
        p.text(&r.tail, vec2(x, at.y), st.note(), MUTED);
        at.y += ending::ROW * u;
    }
}

/// Журнал: вкладки, строка о ненайденном и рассказ о записи в фокусе.
fn journal(p: &mut Paint, l: &Layout, m: &Menu, st: Styles) {
    let u = st.u;
    for (tab, page) in l.tabs.iter().zip(Page::ALL) {
        let (on, at) = (page == m.page(), vec2(tab.x + 12.0 * u, tab.y + 26.0 * u));
        let w = p.text(page.title().get(), at, st.item(), if on { AMBER } else { MUTED });
        if on {
            chosen(p, at, w, u);
        }
    }
    let unseen = m.story.unseen(m.page());
    if unseen > 0 {
        let dots = unseen.min(layout::MORE_DOTS);
        for i in 0..dots {
            p.dot(l.more + vec2(4.0 * u + i as f32 * layout::DOTS * u, -st.note().px * 0.3), 3.2 * u, DARK_BULB);
        }
        p.text(&ending::unseen(unseen, m.page()), l.more + vec2(dots as f32 * layout::DOTS + 6.0, 0.0) * u, st.note(), MUTED);
    }
    if let Some(Item::Entry(i)) = m.focused().filter(|_| m.screen() == Screen::Journal) {
        let (e, at) = (&ENTRIES[i as usize], vec2(l.details.x, l.details.y));
        p.text(e.name.get(), at, st.place(), CREAM);
        p.text(e.place().get(), at + vec2(0.0, 34.0) * u, st.note(), MUTED);
        p.text(e.about.get(), at + vec2(0.0, 34.0 + DETAIL_STEP) * u, st.note(), CREAM);
    }
}

/// Уровень грузится дольше, чем длится затемнение: в темноте его имя и гирлянда.
pub fn wait(p: &mut Paint, size: Vec2, scale: f32, name: &str, progress: f32, alpha: f32) {
    let st = Styles { u: layout::unit(size, scale) };
    let (u, c) = (st.u, size * 0.5);
    p.alpha = alpha;
    p.text_centered(name, c.x, c.y - 14.0 * u, st.heading(), CREAM);
    let (a, b, sag) = (c + vec2(-130.0, 18.0) * u, c + vec2(130.0, 18.0) * u, 12.0 * u);
    p.cord(a, b, sag, 1.5 * u, WIRE);
    for i in 0..9 {
        bulb(p, cord_at(a, b, sag, (i as f32 + 0.5) / 9.0) + vec2(0.0, 3.0 * u), 3.4 * u, (progress * 9.0 - i as f32).clamp(0.0, 1.0));
    }
    p.alpha = 1.0;
}

fn controls(p: &mut Paint, l: &Layout, st: Styles) {
    let u = st.u;
    let x = l.heading.x;
    let right = l.column.right();
    let (keys, pad) = (x + (right - x) * 0.33, x + (right - x) * 0.72);
    let top = l.heading.y + 46.0 * u;
    p.text(tr("Клавиатура", "Keyboard"), vec2(keys, top), st.key(), AMBER);
    p.text(tr("Геймпад", "Gamepad"), vec2(pad, top), st.key(), AMBER);
    for (i, (what, caps, stick)) in CONTROLS.iter().enumerate() {
        let y = top + CONTROL_STEP * (i + 1) as f32 * u;
        let mid = y - st.note().px * 0.34;
        p.text(what.get(), vec2(x, y), st.note(), CREAM);
        let mut kx = keys;
        for k in *caps {
            kx += match k {
                Cap::Word(w) => p.text(w.get(), vec2(kx + 2.0 * u, y), st.note(), MUTED) + 10.0 * u,
                Cap::Key(k) => key(p, st, k.get(), kx, mid) + 6.0 * u,
            };
        }
        p.text(stick.get(), vec2(pad, y), st.note(), MUTED);
    }
}

pub fn hud(p: &mut Paint, h: &Hud, size: Vec2, scale: f32, still: bool) {
    let u = layout::unit(size, scale);
    let st = Styles { u };
    let cx = size.x * 0.5;
    if let Some(t) = h.threat() {
        chase(p, t, size, u, still);
    }
    if let Some((name, a)) = h.place() {
        // Дощечка на двух верёвках, как указатель на трассе: опускается сверху и поднимается обратно.
        p.alpha = if still { a } else { (a * 3.0).min(1.0) };
        let w = p.text.width(name.get(), st.place()) + 56.0 * u;
        let plate = Rect::new((cx - w * 0.5).round(), (if still { 40.0 } else { -76.0 + 116.0 * a } * u).round(), w.round(), (62.0 * u).round());
        for x in [plate.x + 26.0 * u, plate.right() - 26.0 * u] {
            p.line(vec2(x, -4.0 * u), vec2(x, plate.y + 9.0 * u), 1.8 * u, Color::rgb(74, 50, 54));
        }
        self::plate(p, plate, 14.0 * u, u);
        p.text_centered(name.get(), cx, plate.y + 41.0 * u, st.place(), CREAM);
    }
    let y = size.y - 64.0 * u;
    if let Some((text, a)) = h.toast() {
        p.alpha = a;
        line(p, st, &[Seg::Text(text)], cx, y);
    } else if let Some((text, a)) = h.told() {
        p.alpha = a;
        line(p, st, &[Seg::Text(text)], cx, y);
    } else if let Some((hint, a)) = h.hint() {
        p.alpha = a;
        line(p, st, hint.segments(h.pad), cx, y);
    }
    if let Some((n, a)) = h.latest() {
        // Тёплая строка над подсказками, без рамки: сделал и поехал дальше.
        p.alpha = a;
        let (style, y) = (st.place(), size.y - 138.0 * u);
        let bulb_w = if n.goal { 34.0 * u } else { 0.0 };
        let w = p.text.width(&n.text, style) + bulb_w;
        let x = (cx - w * 0.5).round();
        p.scrim(Rect::new(x - 6.0 * u, y - 26.0 * u, w + 12.0 * u, 34.0 * u), 17.0 * u, 52.0 * u, 1.0);
        if n.goal {
            bulb(p, vec2(x + 8.0 * u, y - 10.0 * u), 5.0 * u, 1.0);
        }
        p.text(&n.text, vec2(x + bulb_w, y), style, AMBER);
    }
    if let Some((n, a, pop)) = h.lights() {
        p.alpha = a;
        let text = line!("{n}");
        let w = p.text.width(&text, st.prompt());
        let (right, y) = (size.x - 52.0 * u, 62.0 * u);
        p.scrim(Rect::new(right - w - 40.0 * u, y - 24.0 * u, w + 48.0 * u, 32.0 * u), 16.0 * u, 34.0 * u, 1.0);
        bulb(p, vec2(right - w - 22.0 * u, y - 9.0 * u), (5.0 + if still { 0.0 } else { 3.0 * pop }) * u, 1.0);
        p.text(&text, vec2(right - w, y), st.prompt(), CREAM);
    }
    p.alpha = 1.0;
}

/// Погоня за спиной. Не шкала: у самой нижней кромки теплится отсвет с той стороны, откуда догоняют, и дышит вместе с ней.
/// Картинку не затемняет: снег внизу кадра должен оставаться чистым.
fn chase(p: &mut Paint, (k, side, snow, breath): (f32, f32, bool, f32), size: Vec2, u: f32, still: bool) {
    let pulse = if still { 1.0 } else { 0.8 + 0.2 * (breath * std::f32::consts::TAU).sin() };
    // Зверь догоняет с одной стороны, лавина идёт во всю ширину.
    let (x, half, color) = if snow { (0.5, 0.5, CREAM) } else { (0.5 + 0.40 * side.clamp(-1.0, 1.0), 0.13, GLOW) };
    let r = Rect::new(size.x * (x - half), size.y - 2.0 * u, size.x * half * 2.0, 12.0 * u);
    p.shadow(r, 6.0 * u, (26.0 + 22.0 * k) * u, color.alpha(0.75 * k * pulse));
}

/// Табличка: сквозь неё чуть видно картинку, под ней мягкая тень.
fn plate(p: &mut Paint, r: Rect, radius: f32, u: f32) {
    p.shadow(Rect::new(r.x, r.y + 6.0 * u, r.w, r.h), radius, 26.0 * u, NIGHT.alpha(0.30));
    p.scrim(r, radius, 1.0, 1.0);
    p.border(r, radius, 1.2 * u, AMBER.alpha(0.16));
}

fn line(p: &mut Paint, st: Styles, segs: &[Seg], cx: f32, y: f32) {
    let u = st.u;
    let mut width = -10.0 * u;
    for s in segs {
        width += match s {
            Seg::Key(k) => key_width(p, st, k.get()) + 10.0 * u,
            Seg::Text(t) => p.text.width(t.get(), st.note()) + 10.0 * u,
        };
    }
    let mut x = (cx - width * 0.5).round();
    let mid = y - st.note().px * 0.34;
    plate(p, Rect::new(x - 20.0 * u, mid - 24.0 * u, width + 40.0 * u, 48.0 * u), 24.0 * u, u);
    for s in segs {
        x += 10.0 * u
            + match s {
                Seg::Key(k) => key(p, st, k.get(), x, mid),
                Seg::Text(t) => p.text(t.get(), vec2(x, y), st.note(), CREAM),
            };
    }
}

/// Короткое затемнение на весь экран (возвращение на маршрут).
pub fn veil(p: &mut Paint, size: Vec2, c: Color, a: f32) {
    p.rect(Rect::new(0.0, 0.0, size.x, size.y), 0.0, c.alpha(a));
}
pub const VEIL: Color = NIGHT;
