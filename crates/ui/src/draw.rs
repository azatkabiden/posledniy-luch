//! Рисование экранов. Мотив один: гирлянда. Она показывает загрузку, фокус и громкость.
use crate::{
    hud::{Hud, Seg},
    layout::{self, CONTROL_STEP, CONTROLS, Layout, Styles},
    menu::{Item, Kind, Menu, Screen},
    paint::{Color, NIGHT, Paint, Rect, cord_at},
};
use glam::{Vec2, vec2};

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
    let w = p.text.width(layout::heading(Screen::Title), st.title());
    // Вечер сгущается из левого верхнего угла; снег внизу и правая половина остаются светлыми.
    let (right, bottom) = (l.heading.x + w - 30.0 * u, l.rows.last().map_or(l.heading.y + 50.0 * u, |r| r.hit.bottom() - 50.0 * u));
    p.scrim(Rect::new(-400.0 * u, -400.0 * u, right + 400.0 * u, bottom + 400.0 * u), 160.0 * u, 460.0 * u, backing);
    p.text(layout::heading(Screen::Title), l.heading, st.title(), CREAM);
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
        p.text(layout::heading(l.screen), l.heading, st.heading(), CREAM);
        if let Some(last) = l.rows.last() {
            p.line(vec2(last.bulb.x, -4.0 * u), last.bulb, 1.6 * u, WIRE);
        }
    }
    for (i, r) in l.rows.iter().enumerate() {
        let lit = if current { m.lit(i) } else { (l.rows.len() == 1) as u8 as f32 };
        let color = MUTED.mix(AMBER, lit);
        bulb(p, r.bulb, (3.2 + 1.6 * lit) * u, lit);
        let style = match r.item {
            Item::Descend => st.prompt(),
            _ if l.screen == Screen::Settings => st.row(),
            _ => st.item(),
        };
        p.text(r.item.label(), r.label, style, color);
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
                        p.text(o, at, style, CREAM.mix(AMBER, lit));
                    } else {
                        p.text(o, at, style, MUTED);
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

fn controls(p: &mut Paint, l: &Layout, st: Styles) {
    let u = st.u;
    let x = l.heading.x;
    let right = l.column.right();
    let (keys, pad) = (x + (right - x) * 0.33, x + (right - x) * 0.72);
    let top = l.heading.y + 46.0 * u;
    p.text("Клавиатура", vec2(keys, top), st.key(), AMBER);
    p.text("Геймпад", vec2(pad, top), st.key(), AMBER);
    for (i, (what, caps, stick)) in CONTROLS.iter().enumerate() {
        let y = top + CONTROL_STEP * (i + 1) as f32 * u;
        let mid = y - st.note().px * 0.34;
        p.text(what, vec2(x, y), st.note(), CREAM);
        let mut kx = keys;
        for k in *caps {
            // «или» и «удержать» это слова между клавишами, а не клавиши.
            if matches!(*k, "или" | "удержать") {
                kx += p.text(k, vec2(kx + 2.0 * u, y), st.note(), MUTED) + 10.0 * u;
            } else {
                kx += key(p, st, k, kx, mid) + 6.0 * u;
            }
        }
        p.text(stick, vec2(pad, y), st.note(), MUTED);
    }
}

pub fn hud(p: &mut Paint, h: &Hud, size: Vec2, scale: f32, still: bool) {
    let u = layout::unit(size, scale);
    let st = Styles { u };
    let cx = size.x * 0.5;
    if let Some((name, a)) = h.place() {
        // Дощечка на двух верёвках, как указатель на трассе: опускается сверху и поднимается обратно.
        p.alpha = if still { a } else { (a * 3.0).min(1.0) };
        let w = p.text.width(name, st.place()) + 56.0 * u;
        let plate = Rect::new((cx - w * 0.5).round(), (if still { 40.0 } else { -76.0 + 116.0 * a } * u).round(), w.round(), (62.0 * u).round());
        for x in [plate.x + 26.0 * u, plate.right() - 26.0 * u] {
            p.line(vec2(x, -4.0 * u), vec2(x, plate.y + 9.0 * u), 1.8 * u, Color::rgb(74, 50, 54));
        }
        self::plate(p, plate, 14.0 * u, u);
        p.text_centered(name, cx, plate.y + 41.0 * u, st.place(), CREAM);
    }
    let y = size.y - 64.0 * u;
    if let Some((text, a)) = h.toast() {
        p.alpha = a;
        line(p, st, &[Seg::Text(text)], cx, y);
    } else if let Some((hint, a)) = h.hint() {
        p.alpha = a;
        line(p, st, hint.segments(h.pad), cx, y);
    }
    p.alpha = 1.0;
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
            Seg::Key(k) => key_width(p, st, k) + 10.0 * u,
            Seg::Text(t) => p.text.width(t, st.note()) + 10.0 * u,
        };
    }
    let mut x = (cx - width * 0.5).round();
    let mid = y - st.note().px * 0.34;
    plate(p, Rect::new(x - 20.0 * u, mid - 24.0 * u, width + 40.0 * u, 48.0 * u), 24.0 * u, u);
    for s in segs {
        x += 10.0 * u
            + match s {
                Seg::Key(k) => key(p, st, k, x, mid),
                Seg::Text(t) => p.text(t, vec2(x, y), st.note(), CREAM),
            };
    }
}

/// Короткое затемнение на весь экран (возвращение на маршрут).
pub fn veil(p: &mut Paint, size: Vec2, c: Color, a: f32) {
    p.rect(Rect::new(0.0, 0.0, size.x, size.y), 0.0, c.alpha(a));
}
pub const VEIL: Color = NIGHT;
