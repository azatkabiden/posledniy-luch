//! Drawing the screens. There is one motif: fairy lights. They show loading, focus and volume.
use crate::{
    ending,
    hud::{Hud, Notice, Seg, fall_segments},
    layout::{self, CONTROL_STEP, Cap, CONTROLS, DETAIL_STEP, HILL, Layout, RideStyles, Row, Styles},
    line,
    menu::{Item, Kind, MAX_ROWS, Menu, Screen},
    paint::{Color, NIGHT, Paint, Rect, cord_at},
    story,
    text::Style,
};
use core3d::{
    actors::List,
    both,
    lang::{GAME, Text, t, tr},
    level::{Character, Goal},
    outfits::OUTFITS,
};
use glam::{Vec2, Vec3, vec2};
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

/// The loading screen: the evening sky of the game and the afterglow of a sun that has set.
pub fn backdrop(p: &mut Paint, size: Vec2, alpha: f32) {
    let a = p.alpha;
    p.alpha = alpha;
    const STOPS: [Color; 5] = [Color::rgb(27, 24, 52), Color::rgb(48, 37, 74), Color::rgb(84, 55, 90), Color::rgb(128, 74, 92), Color::rgb(160, 94, 92)];
    // Bands edge to edge on whole pixels: otherwise a thread is visible at the seam. A smooth course between
    // the keys hides the kinks.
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

/// The title and the fairy lights below it: shared by loading and the start, so they do not blink
/// between the two.
pub fn title(p: &mut Paint, l: &Layout, lights: f32, backing: f32, time: f32) {
    let st = Styles { u: l.u };
    let u = l.u;
    let w = p.text.width(GAME.get(), st.title());
    // The evening gathers from the top left corner; the snow below and the right half stay light.
    let (right, bottom) = (l.heading.x + w - 30.0 * u, l.rows.last().map_or(l.heading.y + 50.0 * u, |r| r.hit.bottom() - 50.0 * u));
    p.scrim(Rect::new(-400.0 * u, -400.0 * u, right + 400.0 * u, bottom + 400.0 * u), 160.0 * u, 460.0 * u, backing);
    p.text(GAME.get(), l.heading, st.title(), CREAM);
    let (a, b) = (l.heading + vec2(2.0, 32.0) * u, l.heading + vec2(w / u - 2.0, 30.0) * u);
    let sag = 15.0 * u;
    p.cord(a, b, sag, 1.6 * u, WIRE);
    const N: usize = 13;
    for i in 0..N {
        let t = (i as f32 + 0.5) / N as f32;
        // The bulbs are slightly alive, each in its own rhythm; the swing is small so as not to
        // distract.
        let breath = 1.0 - 0.10 * (0.5 + 0.5 * (time * 0.9 + i as f32 * 2.4).sin());
        bulb(p, cord_at(a, b, sag, t) + vec2(0.0, 3.2 * u), 3.4 * u, ((lights * N as f32 - i as f32).clamp(0.0, 1.0)) * breath);
    }
}

pub fn menu(p: &mut Paint, l: &Layout, m: &Menu, current: bool) {
    let (st, u) = (Styles { u: l.u }, l.u);
    let title = l.screen == Screen::Title;
    if !title {
        // A dense column on the left at full height, the picture stays visible on the right.
        let solid = l.column.right() + 16.0 * u;
        p.side_scrim(l.size, solid, (l.size.x - solid).max(l.size.x * 0.3) * 0.8, 1.0);
        p.text(layout::heading(m, l.screen), l.heading, st.heading(), CREAM);
        if let Some(last) = l.rows.last() {
            // On the map the slope itself replaces the wire, which leaves its end for the last
            // items.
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
        // Levels and heroes are drawn in their own way.
        if i < l.lamps || r.item == Item::Who {
            continue;
        }
        let lit = if current { m.lit(r.index) } else { (l.rows.len() == 1) as u8 as f32 };
        let entry = matches!(r.item, Item::Entry(_));
        // The journal continues past the edge: the outermost visible row is paler.
        let edge = entry && (r.index == l.first && l.first > 0 || i + 2 == l.rows.len() && r.index + 1 < l.total);
        let color = MUTED.mix(AMBER, lit).alpha(if edge { 0.4 } else { 1.0 });
        // What has been found glows even without focus.
        let ridden = r.item == Item::Today && m.story.has_ridden(m.day());
        bulb(p, r.bulb, (3.2 + 1.6 * lit) * u, if ridden { 0.7 + 0.3 * lit } else if entry { if edge { 0.3 } else { 0.7 + 0.3 * lit } } else { lit });
        let style = match r.item {
            Item::Begin | Item::Continue => st.prompt(),
            Item::Hour | Item::Sky | Item::Ghost => st.row(),
            Item::Back => st.item(),
            _ if matches!(l.screen, Screen::Settings | Screen::Camera) => st.row(),
            _ => st.item(),
        };
        let shut = matches!(r.item, Item::Level(id) if !m.story.is_open(id));
        let day = (r.item == Item::Today).then(|| story::day(m.day(), m.today));
        let w = p.text(day.as_deref().unwrap_or(r.item.label()), r.label, style, if shut { color.alpha(SHUT) } else { color });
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
            Kind::Days => days(p, r, m, st, w, lit),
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
                        let shut = r.item == Item::Hour && !m.night_open();
                        p.text(o.get(), at, style, MUTED.alpha(if shut { 0.5 } else { 1.0 }));
                    }
                }
            }
            Kind::Outfits => outfits(p, r, m, st, lit),
            Kind::Level => level(p, r.control, r.bulb.y, m.value(r.item), lit, u),
        }
    }
    if l.screen == Screen::Controls {
        controls(p, l, st);
    }
}

/// The Daily Run: what it is like, beside it, and below it the arrows and the goal.
fn days(p: &mut Paint, r: &Row, m: &Menu, st: Styles, w: f32, lit: f32) {
    let u = st.u;
    let d = m.story.daily(m.day());
    p.text(&story::run(&d), r.label + vec2(w + 16.0 * u, 0.0), st.note(), MUTED);
    for (o, (side, on)) in r.options.iter().zip([(-1.0, m.day().0 > 0), (1.0, m.day() < m.today)]) {
        let at = vec2(o.x + o.w * 0.5, o.y + o.h * 0.5);
        let c = MUTED.mix(AMBER, lit).alpha(if on { 0.55 + 0.45 * lit } else { 0.2 });
        for y in [-5.0, 5.0] {
            p.line(at + vec2(-2.5 * side, y) * u, at + vec2(2.5 * side, 0.0) * u, 1.6 * u, c);
        }
    }
    let at = vec2(r.options[1].right() + 8.0 * u, r.label.y + layout::DAY_LINE * u);
    if m.settings.mode.info().goals {
        p.text(&story::goal(d.goal), at, st.note(), MUTED.alpha(0.8));
    }
}
/// Volume: ten bulbs on a sagging wire, as many lit as chosen.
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
/// A key: a light frame, slightly thicker at the bottom. `mid` is the middle of the row.
fn key(p: &mut Paint, st: Styles, k: &str, x: f32, mid: f32) -> f32 {
    let (u, w) = (st.u, key_width(p, st, k));
    let r = Rect::new(x, mid - 14.0 * u, w, 28.0 * u);
    p.rect(Rect::new(r.x, r.y + 2.0 * u, r.w, r.h), 7.0 * u, MUTED.alpha(0.55));
    p.rect(r, 7.0 * u, Color::rgb(62, 46, 66));
    p.border(r, 7.0 * u, 1.3 * u, MUTED.alpha(0.75));
    p.text_centered(k, x + w * 0.5, mid + st.key().px * 0.35, st.key(), CREAM);
    w
}

/// "Who's riding?": two names, with fairy lights hanging under the chosen one.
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
/// Outfits: a circle for each, a ring around the chosen one and its name beside it. A locked one is a dark dot, and
/// instead of the name it says how to unlock it.
fn outfits(p: &mut Paint, r: &Row, m: &Menu, st: Styles, lit: f32) {
    let (u, who, now) = (st.u, m.story.character, m.value(r.item));
    let (radius, ring, _) = layout::SWATCH;
    // The paints of the models are linear while the interface draws in screen gamma; at sunset clothes are
    // slightly lighter than their paint.
    let paint = |c: Vec3| {
        let [r, g, b] = (c * 1.25).to_array().map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
        Color::rgb(r, g, b)
    };
    for (k, (o, q)) in OUTFITS.iter().zip(&r.options).enumerate() {
        let (at, open) = (vec2(q.x + q.w * 0.5, r.bulb.y), m.story.has_outfit(k));
        if open {
            // The yoke only lights up the top: an outfit is recognised by the jacket.
            let [jacket, yoke] = o.swatch(who);
            let [jacket, yoke] = [jacket, yoke.lerp(jacket, 0.45)].map(paint);
            p.gradient(Rect::new(at.x - radius * u, at.y - radius * u, 2.0 * radius * u, 2.0 * radius * u), radius * u, yoke, jacket);
        } else {
            p.dot(at, 3.2 * u, DARK_BULB);
        }
        if k == now {
            p.border(Rect::new(at.x - ring * u, at.y - ring * u, 2.0 * ring * u, 2.0 * ring * u), ring * u, 1.5 * u, AMBER.alpha(if open { 0.55 + 0.45 * lit } else { 0.5 }));
        }
    }
    let at = vec2(r.control.right() + 12.0 * u, r.label.y);
    if m.story.has_outfit(now) {
        p.text(OUTFITS[now].name.get(), at, st.note(), CREAM);
    } else {
        p.text(&story::need(OUTFITS[now].need, m.story.toward(OUTFITS[now].need).0), at, st.note(), MUTED);
    }
}
/// Fairy lights under the chosen one.
fn chosen(p: &mut Paint, at: Vec2, w: f32, u: f32) {
    let (a, b, sag) = (at + vec2(0.0, 13.0 * u), at + vec2(w, 13.0 * u), 6.0 * u);
    p.cord(a, b, sag, 1.4 * u, WIRE);
    for i in 0..5 {
        bulb(p, cord_at(a, b, sag, (i as f32 + 0.5) / 5.0) + vec2(0.0, 2.4 * u), 2.6 * u, 1.0);
    }
}

/// "How do we ride?": under the heading a few words about the row in focus, with fairy lights
/// hanging under the current mode.
fn modes(p: &mut Paint, l: &Layout, m: &Menu, st: Styles) {
    let u = st.u;
    let now = m.settings.mode;
    let about = match m.focused().filter(|_| m.screen() == Screen::Modes) {
        Some(Item::Mode(mode)) => mode.info().about,
        Some(item @ (Item::Hour | Item::Sky | Item::Ghost)) => about_ride(m, item),
        _ => now.info().about,
    };
    p.text(about.get(), vec2(l.heading.x, l.heading.y + 38.0 * u), st.note(), MUTED);
    if let Some(r) = l.rows.iter().find(|r| r.item == Item::Mode(now)) {
        let w = p.text.width(r.item.label(), st.item());
        chosen(p, r.label, w, u);
    }
}

/// What the chosen time or weather means.
pub fn about_ride(m: &Menu, item: Item) -> Text {
    match (item, m.value(item)) {
        (Item::Hour, _) if !m.night_open() => t("Ночь откроется, когда доедешь до деревни", "Night opens once you reach the village"),
        (Item::Hour, 0) => t("От заката до огней", "From sunset to the lights"),
        (Item::Hour, _) => t("Луна, фонарь на груди, иногда сияние", "The moon, a lamp on your chest, sometimes the aurora"),
        (Item::Ghost, 0) => t("Едешь один", "You ride alone"),
        (Item::Ghost, _) if !m.settings.mode.info().goals => t("В дзене его не будет", "No ghost in zen"),
        (Item::Ghost, _) => t("Рядом едет твой лучший спуск", "Your best run rides beside you"),
        (_, 0) => t("Видно всю гору", "You can see the whole mountain"),
        (_, 1) => t("Крупный мягкий снег", "Big soft flakes"),
        (_, 2) => t("Нырнуть в облако и выйти под ним", "Dive into a cloud and come out below"),
        (_, 3) => t("Огни сквозь молоко", "Lights through the milk"),
        _ => t("Ветер, позёмка, порывы", "Wind, drifting snow, gusts"),
    }
}

/// A smooth polyline through points.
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

/// A locked level is barely visible.
const SHUT: f32 = 0.72;
/// The outline of the mountain in units from the left edge and from the first lamp, for a slope
/// `HILL_HEIGHT` high.
const LEFT: [(f32, f32); 9] = [(60.0, -40.0), (47.0, -20.0), (42.0, -16.0), (31.0, 18.0), (33.0, 30.0), (20.0, 82.0), (14.0, 104.0), (8.0, 176.0), (-4.0, 262.0)];
const RIGHT: [(f32, f32); 9] = [(60.0, -40.0), (71.0, -21.0), (77.0, -19.0), (87.0, 12.0), (86.0, 26.0), (98.0, 74.0), (103.0, 92.0), (112.0, 170.0), (HILL + 4.0, 262.0)];

/// The slope with lamps: a completed one is lit, an open one waits, a locked one is barely visible.
fn hill(p: &mut Paint, l: &Layout, m: &Menu, st: Styles, current: bool) {
    let u = st.u;
    let (left, top) = (l.rows[0].hit.x, l.rows[0].bulb.y);
    // The outline stretches with the slope, the peak above the first lamp stays as it is.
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

/// Beside the map: what awaits on the chosen level and what has already been achieved.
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
    if id.is_trip() {
        p.text(tr("Без погони и целей", "No chase, no goals"), down(1.0), st.note(), MUTED);
        down(0.3);
        if let Some((part, _)) = m.story.trip(m.story.character) {
            p.text(&both!(line!, "Дальше: {}", "Next: {}", part.title()), down(1.0), st.note(), AMBER);
        }
        if let Some(t) = m.story.rival(id, m.story.character).filter(|_| mode.goals) {
            p.text(&both!(line!, "Лучшее время {}", "Best time {}", story::clock(t)), down(1.0), st.note(), MUTED);
        }
        return;
    }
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

/// More bulbs than this in the finish's fairy lights merge into a solid strip.
const BULBS: u8 = 26;

/// The run in words: fairy lights for all the lights of the level, what was gathered, goals, time,
/// finds.
fn result(p: &mut Paint, l: &Layout, m: &Menu, st: Styles, current: bool) {
    let u = st.u;
    let (garland, rows) = layout::told(m, l.screen, l.roomy);
    let mut at = vec2(l.details.x, l.details.y);
    if let Some((r, _)) = m.report.as_ref().filter(|_| garland) {
        let (a, b, sag) = (at, at + vec2(ending::GARLAND.0.min(l.details.w / u), 0.0) * u, ending::GARLAND.1 * u);
        p.cord(a, b, sag, 1.5 * u, WIRE);
        // The gathered ones light up in turn from left to right.
        let run = if m.reduce_motion || !current { 1.0 } else { (m.age() - 0.2) / 0.6 };
        // On the long run there are more lights than bulbs that fit in a row: then the fairy lights show
        // the share.
        let bulbs = r.lights_total.min(BULBS);
        let (n, got) = (bulbs as f32, (r.lights as u32 * bulbs as u32).div_ceil(r.lights_total.max(1) as u32) as u8);
        for i in 0..bulbs {
            let lit = if i < got { (run * got as f32 - i as f32).clamp(0.0, 1.0) } else { 0.0 };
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

/// The journal: tabs, a line about what has not been found and the story of the entry in focus.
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

/// A level takes longer to load than the fade lasts: in the dark, its name and the fairy lights.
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

/// The ink around the letters: the colour of a shadow on snow.
const INK: Color = Color::rgb(40, 30, 74);

/// A piece of an on-the-way line, already in the current language.
#[derive(Clone, Copy)]
enum Piece<'a> {
    Key(&'a str),
    Stick(&'a str),
    Text(&'a str, Style),
    /// The name of a trick: set word by word, from words prepared beforehand.
    Words(&'a str, Style),
    /// Bulbs in a row: a completed goal or the tricks of a combo.
    Bulbs(u8),
    /// Fairy lights: the first so many of so many are lit.
    Garland(f32, u8),
}
const PIECES: usize = 8;

/// The line on the way: a single one, at the bottom centre, without a backing.
pub fn hud(p: &mut Paint, h: &Hud, size: Vec2, scale: f32, large: bool, photo: bool) {
    let st = RideStyles { v: layout::ride_unit(size, scale, large) };
    let segs = |segs: &'static [Seg]| {
        segs.iter().map(move |s| match s {
            Seg::Key(k) => Piece::Key(k.get()),
            Seg::Stick(k) => Piece::Stick(k.get()),
            Seg::Text(t) => Piece::Text(t.get(), st.line()),
        })
    };
    let mut row: List<Piece, PIECES> = List::default();
    if photo {
        if let Some((keys, said, a)) = h.photo() {
            segs(keys).for_each(|s| row.push(s));
            said.iter().for_each(|w| row.push(Piece::Text(w.get(), st.line())));
            quiet_line(p, st, &row, size, a);
        }
        return;
    }
    if let Some(t) = h.threat() {
        chase(p, t, size, st.v);
    }
    let Some((what, a)) = h.line() else { return };
    let words: story::Line;
    match what {
        Notice::Danger { text, short } => row.push(Piece::Text(if h.brief() { short.get() } else { text.get() }, st.warn())),
        Notice::Advice(t) => row.push(Piece::Text(t.get(), st.line())),
        Notice::Place(t) | Notice::Find(t) => row.push(Piece::Text(t.get(), st.said())),
        Notice::Half { have, of } => {
            words = story::of(*have, *of);
            row.push(Piece::Garland(*have as f32 / (*of).max(1) as f32, (*of).min(12)));
            row.push(Piece::Text(&words, st.line()));
        }
        Notice::Goal(g) => {
            words = story::goal_done(*g).unwrap_or_default();
            row.push(Piece::Bulbs(1));
            row.push(Piece::Text(&words, st.line()));
        }
        Notice::Trick { name, linked } => {
            if *linked >= 3 {
                row.push(Piece::Bulbs((*linked).min(8)));
            }
            row.push(Piece::Words(name, st.said()));
        }
        Notice::Fall => segs(fall_segments(h.pad)).for_each(|s| row.push(s)),
        Notice::Rewind(left) => row.push(Piece::Garland(*left, 8)),
        Notice::Lesson(hint) => segs(hint.segments(h.pad)).for_each(|s| row.push(s)),
    }
    quiet_line(p, st, &row, size, a);
}

impl Piece<'_> {
    fn width(&self, p: &mut Paint, st: RideStyles) -> f32 {
        let v = st.v;
        match self {
            Piece::Key(k) => (p.text.width(k, st.key()) + 12.0 * v).max(CAP * v),
            Piece::Stick(_) => CAP * v,
            Piece::Text(t, style) => p.text.width(t, *style),
            Piece::Words(t, style) => words(p, t, *style, |_, _, _| ()),
            Piece::Bulbs(n) => (6.0 + 10.0 * n.saturating_sub(1) as f32) * v,
            Piece::Garland(_, n) => 9.5 * *n as f32 * v,
        }
    }
}
/// Goes through a line by words: the word and its offset from the start. Returns the width of the line.
fn words(p: &mut Paint, s: &str, style: Style, mut each: impl FnMut(&mut Paint, &str, f32)) -> f32 {
    let (space, mut x) = (p.text.width(" ", style), 0.0);
    for w in s.split(' ') {
        each(p, w, x);
        x += p.text.width(w, style) + space;
    }
    x - space
}
/// The height of a key.
const CAP: f32 = 23.0;

fn quiet_line(p: &mut Paint, st: RideStyles, row: &List<Piece, PIECES>, size: Vec2, alpha: f32) {
    let v = st.v;
    let gap = 7.0 * v;
    let width = row.iter().map(|s| s.width(p, st) + gap).sum::<f32>() - gap;
    let (mut x, y) = ((size.x * 0.5 - width * 0.5).round(), (size.y - 34.0 * v).round());
    // The middle of the lowercase letters: bulbs and keys are aligned to it.
    let mid = y - st.line().px * 0.34;
    p.alpha = alpha;
    for s in row.iter() {
        let w = s.width(p, st);
        match s {
            Piece::Text(t, style) => _ = p.inked(t, vec2(x, y), *style, CREAM, INK, v),
            Piece::Words(t, style) => {
                // First the shadow of the whole line, then the letters: a word's shadow must not fall on its neighbour.
                words(p, t, *style, |p, w, dx| p.shade_text(w, vec2(x + dx, y), *style, INK, v));
                words(p, t, *style, |p, w, dx| _ = p.text(w, vec2(x + dx, y), *style, CREAM));
            }
            Piece::Key(k) => cap(p, st, k, Rect::new(x, mid - CAP * 0.5 * v, w, CAP * v), 5.5 * v),
            Piece::Stick(k) => cap(p, st, k, Rect::new(x, mid - CAP * 0.5 * v, w, CAP * v), CAP * 0.5 * v),
            Piece::Bulbs(n) => (0..*n).for_each(|i| lamp(p, vec2(x + (3.0 + 10.0 * i as f32) * v, mid), 3.0 * v, 1.0, v)),
            Piece::Garland(lit, n) => garland(p, vec2(x, mid - 2.5 * v), w, *lit, *n, v),
        }
        x += w + gap;
    }
    p.alpha = 1.0;
}

/// A key or a stick: dark, as on the Controls screen, with a light edge.
fn cap(p: &mut Paint, st: RideStyles, k: &str, r: Rect, radius: f32) {
    let v = st.v;
    p.rect(r.grow(1.2 * v), radius + 1.2 * v, INK.alpha(0.30));
    p.rect(r, radius, Color::rgb(62, 46, 66).alpha(0.92));
    p.border(r, radius, 1.2 * v, MUTED.alpha(0.70));
    p.text_centered(k, r.x + r.w * 0.5, r.y + r.h * 0.5 + st.key().px * 0.35, st.key(), CREAM);
}

/// A bulb on snow: the ink under it holds the edge, the light is on top.
fn lamp(p: &mut Paint, at: Vec2, r: f32, lit: f32, v: f32) {
    for (d, a) in [(3.6, 0.12), (2.2, 0.18), (1.0, 0.30)] {
        p.dot(at, r + d * v, INK.alpha(a));
    }
    p.glow(at, 5.0 * r, GLOW.alpha(0.6 * lit));
    p.dot(at, r, DARK_BULB.mix(BULB, lit));
}
fn garland(p: &mut Paint, at: Vec2, w: f32, lit: f32, n: u8, v: f32) {
    let (a, b, sag) = (at, at + vec2(w, 0.0), 3.5 * v);
    for (width, c) in [(4.0, INK.alpha(0.16)), (2.2, INK.alpha(0.30)), (1.2, WIRE)] {
        p.cord(a, b, sag, width * v, c);
    }
    let lit = lit * n as f32;
    for i in 0..n {
        let on = (lit - i as f32).clamp(0.0, 1.0);
        let at = cord_at(a, b, sag, (i as f32 + 0.5) / n as f32) + vec2(0.0, 1.8 * v);
        lamp(p, at, (2.1 + 0.7 * on) * v, on, v * 0.7);
    }
}

/// A chase from behind. Not a gauge: a shadow covers the very edge of the frame on the side the
/// pursuer comes from. It does not pulse and adds no words: the chase is carried by the beast, the
/// snow, the camera and the sound.
fn chase(p: &mut Paint, (k, side, snow, tod): (f32, f32, bool, f32), size: Vec2, v: f32) {
    const SHADE: Color = Color([54, 44, 138, 28]);
    let big = 0.2 * size.y;
    if snow {
        // The avalanche comes across the full width, with dust showing white above the shadow.
        p.shade(Rect::new(-0.1 * size.x, size.y - 2.0 * v, 1.2 * size.x, big), 0.0, 0.027 * size.y * (0.7 + 0.5 * k), SHADE, 0.8 * k);
        for i in 0..9 {
            p.glow(vec2(size.x * (i as f32 + 0.5) / 9.0, size.y + 14.0 * v), 0.075 * size.x, Color::rgb(196, 190, 255).alpha(0.3 * k));
        }
        return;
    }
    let (x, half) = (size.x * (0.5 + 0.40 * side.clamp(-1.0, 1.0)), 0.065 * size.x);
    // At dusk a shadow on dark snow is not visible: embers smoulder there.
    let dusk = core3d::atmosphere::smooth((tod - 0.5) / 0.2);
    // Three layers, the narrower the higher: a mound with soft sides, not a plate.
    for (w, up) in [(1.0, 0.0), (0.7, 0.5), (0.4, 1.0)] {
        let soft = 0.03 * size.y * (1.0 + 0.4 * k);
        p.shade(Rect::new(x - half * w, size.y + (4.0 - 6.0 * up) * v, 2.0 * half * w, big), half * w, soft * 1.5, SHADE, (0.55 - 0.3 * dusk) * k);
    }
    if dusk > 0.0 {
        for i in 0..5 {
            p.glow(vec2(x + half * (i as f32 - 2.0) * 0.4, size.y + 4.0 * v), 30.0 * v, GLOW.alpha(0.8 * k * dusk));
        }
    }
}

/// A short fade over the whole screen (the return to the route).
pub fn veil(p: &mut Paint, size: Vec2, c: Color, a: f32) {
    p.rect(Rect::new(0.0, 0.0, size.x, size.y), 0.0, c.alpha(a));
}
pub const VEIL: Color = NIGHT;
