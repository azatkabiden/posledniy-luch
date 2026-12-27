//! Everything the player sees is written in two languages. The first test reads the sources and finds a
//! string without its pair, the second lays out all the screens in both languages and looks for Russian
//! letters and cramped places in the English.
use core3d::{
    daily::{Daily, Day, SKIES},
    glam::vec2,
    lang::{self, Lang},
    level::{Character, LEVELS, LevelId},
    outfits::OUTFITS,
    ride::{MODES, Mode},
};
use quest::{Page, journal::ENTRIES};
use std::path::{Path, PathBuf};
use ui::{
    Item, Menu, Screen, Settings,
    hud::Seg,
    layout::{self, Cap, Layout, RideStyles, Styles},
    story,
    text::Style,
};

fn russian(s: &str) -> bool {
    s.chars().any(|c| ('а'..='я').contains(&c) || ('А'..='Я').contains(&c) || matches!(c, 'ё' | 'Ё'))
}

/// A piece of source: a string or everything else. Comments are thrown out.
#[derive(Debug)]
enum Token {
    Word(String),
    Mark(char),
    Str(String, usize),
}
fn tokens(src: &str) -> Vec<Token> {
    let c: Vec<char> = src.chars().collect();
    let (mut out, mut i, mut line) = (vec![], 0, 1);
    while i < c.len() {
        match c[i] {
            '\n' => (line, i) = (line + 1, i + 1),
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    line += (c[i] == '\n') as usize;
                    i += 1;
                }
                i += 2;
            }
            // A character in single quotes; a lifetime has no closing quote.
            '\'' if c.get(i + 1) == Some(&'\\') => i += 3 + c[i + 3..].iter().position(|x| *x == '\'').unwrap_or(0),
            '\'' if c.get(i + 2) == Some(&'\'') => i += 3,
            '"' => {
                let (at, mut s) = (line, String::new());
                i += 1;
                while c[i] != '"' {
                    if c[i] == '\\' {
                        s.push(c[i]);
                        i += 1;
                    }
                    line += (c[i] == '\n') as usize;
                    s.push(c[i]);
                    i += 1;
                }
                i += 1;
                out.push(Token::Str(s, at));
            }
            // r"..." and r#"..."#.
            'r' if matches!(c.get(i + 1), Some('"' | '#')) && !c.get(i.wrapping_sub(1)).is_some_and(|p| p.is_alphanumeric() || *p == '_') => {
                let hashes = c[i + 1..].iter().take_while(|x| **x == '#').count();
                if c.get(i + 1 + hashes) != Some(&'"') {
                    i += 1;
                    continue;
                }
                let (at, from) = (line, i + 2 + hashes);
                let end = (from..c.len()).find(|&k| c[k] == '"' && c[k + 1..].iter().take(hashes).filter(|x| **x == '#').count() == hashes).unwrap();
                line += c[from..end].iter().filter(|x| **x == '\n').count();
                out.push(Token::Str(c[from..end].iter().collect(), at));
                i = end + 1 + hashes;
            }
            x if x.is_alphanumeric() || x == '_' => {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                out.push(Token::Word(c[from..i].iter().collect()));
            }
            x if x.is_whitespace() => i += 1,
            x => {
                out.push(Token::Mark(x));
                i += 1;
            }
        }
    }
    out
}

/// Whose parentheses surround the place `i`.
fn around(t: &[Token], i: usize) -> &str {
    let mut depth = 0;
    for j in (0..i).rev() {
        match t[j] {
            Token::Mark(')') => depth += 1,
            Token::Mark('(') if depth > 0 => depth -= 1,
            Token::Mark('(') => {
                let bang = matches!(t.get(j.wrapping_sub(1)), Some(Token::Mark('!')));
                return match t.get(j.wrapping_sub(1 + bang as usize)) {
                    Some(Token::Word(w)) => w,
                    _ => "",
                };
            }
            _ => {}
        }
    }
    ""
}

/// Russian strings that have no English half: (line number in the file, text).
fn unpaired(src: &str) -> Vec<(usize, String)> {
    // Tests are at the end of a file and speak only to the developer.
    let src = src.split("#[cfg(test)]\nmod tests").next().unwrap().split("#[cfg(test)]\npub mod tests").next().unwrap();
    let t = tokens(src);
    let word = |i: usize| match t.get(i) {
        Some(Token::Word(w)) => w.as_str(),
        _ => "",
    };
    let mark = |i: usize, m: char| matches!(t.get(i), Some(Token::Mark(c)) if *c == m);
    let english = |i: usize| matches!(t.get(i), Some(Token::Str(s, _)) if !s.trim().is_empty() && !russian(s));
    let mut out = vec![];
    for (i, k) in t.iter().enumerate() {
        let Token::Str(s, line) = k else { continue };
        if !russian(s) || i < 2 {
            continue;
        }
        // The call whose parentheses hold the string: `t(`, `tr(`, `expect(`, `panic!(`.
        let bang = mark(i - 2, '!');
        let call = if mark(i - 1, '(') { word(if bang { i.wrapping_sub(3) } else { i - 2 }) } else { "" };
        let paired = matches!(call, "t" | "tr") && mark(i + 1, ',') && english(i + 2);
        // both!(format!, "ru", "en")
        let formatted = mark(i - 1, ',') && mark(i - 2, '!') && mark(i.wrapping_sub(4), '(') && word(i.wrapping_sub(6)) == "both" && mark(i + 1, ',') && english(i + 2);
        // Forms of a Russian word after a number: their pair comes next. `count(n, ["огонёк", ..],
        // ["light", ..])`
        let forms = {
            let open = (0..i).rev().find(|&j| !matches!(t[j], Token::Str(..) | Token::Mark(',')));
            let close = (i..t.len()).find(|&j| mark(j, ']'));
            open.is_some_and(|j| mark(j, '[') && mark(j - 1, ',')) && close.is_some_and(|j| mark(j + 1, ',') && mark(j + 2, '[') && english(j + 3))
        };
        // A name that is the same in both languages, and what the player will not see: a failure in the program, a
        // thread name, a debugger label.
        let label = call == "Some" && word(i.wrapping_sub(4)) == "label";
        let inner = label || matches!(call, "same" | "spawn" | "name" | "bad" | "lap") || matches!(around(&t, i), "expect" | "panic" | "unreachable" | "assert" | "assert_eq" | "debug_assert");
        if !(paired || formatted || forms || inner) {
            out.push((*line, s.clone()));
        }
    }
    out
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for f in std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()) {
        if f.is_dir() {
            sources(&f, out);
        } else if f.extension().is_some_and(|e| e == "rs") {
            out.push(f);
        }
    }
}

#[test]
fn every_russian_line_has_its_english() {
    // First the detective itself: it must tell a pair from a single one.
    for good in [r#"t("Да", "Yes")"#, r#"both!(format!, "{n} м", "{n} m", n)"#, r#"f(n, ["год", "года"], ["year", "years"])"#, r#"x.expect("поток")"#, r#"// "просто слова""#, r#"same("Русский")"#] {
        assert!(unpaired(&format!("fn f() {{ {good} }}")).is_empty(), "{good}");
    }
    for bad in [r#"hud.news("Да".into())"#, r#"t("Да", "")"#, r#"t("Да", "Да")"#, r#"println!("{n} м")"#, r#"both!(format!, "{n} м")"#, r#"let x = ["Да", "Нет"];"#, r#"self.word = Some("Да")"#] {
        assert!(!unpaired(&format!("fn f() {{ {bad} }}")).is_empty(), "{bad}");
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = vec![];
    // The other crates have no text for the player.
    ["core", "world", "quest", "ui", "app", "gpu"].iter().for_each(|c| sources(&crates.join(c).join("src"), &mut files));
    let mut lost = vec![];
    for f in &files {
        // Git on Windows changes line endings.
        let src = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
        lost.extend(unpaired(&src).into_iter().filter(|(_, s)| !tolerated(s)).map(|(l, s)| format!("{}:{l}: «{s}»", f.strip_prefix(crates).unwrap().display())));
    }
    assert!(files.len() > 60, "the sources were not found");
    assert!(lost.is_empty(), "no English half:\n{}", lost.join("\n"));
}
/// Service output: tracing faults while a world is built and the cache is written to disk.
fn tolerated(s: &str) -> bool {
    // The alphabet whose letters are drawn in advance.
    if "абвгдеёжзийклмнопрстуфхцчшщъыьэюяАБВГДЕЖЗИКЛМНОПРСТУФХЦЧШЩЭЮЯ01234567".contains(s) {
        return true;
    }
    ["{what}: {:.2} с", "world: кеш не записан", "ВАРИАНТ"].iter().any(|k| s.starts_with(k))
}

/// The width with a margin: the real letters of the interface are narrower on average.
fn width(t: &str, st: Style) -> f32 {
    t.chars().count() as f32 * st.px * 0.53
}
const SIZES: [(f32, f32, f32); 7] = [(1280.0, 800.0, 1.0), (3024.0, 1964.0, 2.0), (1920.0, 1080.0, 1.0), (640.0, 480.0, 1.0), (800.0, 600.0, 1.0), (700.0, 1200.0, 1.0), (5120.0, 1440.0, 1.0)];

fn menu(id: LevelId) -> Menu {
    let mut m = Menu::new(Settings::default());
    let mut goals = core3d::actors::List::default();
    id.info().goals.iter().for_each(|g| goals.push(quest::Aim { goal: *g, have: 105.0, of: 120.0, done: false }));
    let r = quest::Report { level: id, character: Character::Skier, mode: Default::default(), time: 754.0, lights: 24, lights_total: 24, goals, today: None, falls: 1, returns: 0, air: 2.4, rail: 88.0, combo: 7, best_time: Some(599.0), pace: Some(-12.4), fresh: Default::default() };
    (m.begun, m.playing, m.report, m.ride) = (true, id, Some((r, false)), Some(r));
    ENTRIES.iter().filter(|e| e.level() != Some(LevelId::Avalanche)).for_each(|e| _ = m.story.find(e.key));
    // The longest names: they must have enough room too.
    ENTRIES.iter().filter(|e| e.name.ru.chars().count() > 17).for_each(|e| m.finds.push(e));
    m
}

/// All the explanations of the time and weather: the night locked and open.
fn about(m: &ui::Menu) -> Vec<&'static str> {
    let mut out = vec![];
    for done in [false, true] {
        let mut n = menu(m.playing);
        n.story = Default::default();
        if done {
            n.story.record(&mut quest::Report { level: LevelId::Village, ..m.report.unwrap().0 });
        }
        for night in [false, true] {
            n.settings.night = night;
            out.push(ui::draw::about_ride(&n, ui::Item::Hour).get());
        }
        for (ghost, mode) in [(false, Mode::Usual), (true, Mode::Usual), (true, Mode::Zen)] {
            (n.settings.ghost, n.settings.mode) = (ghost, mode);
            out.push(ui::draw::about_ride(&n, ui::Item::Ghost).get());
        }
        for w in core3d::ride::Weather::ALL {
            n.settings.weather = w;
            out.push(ui::draw::about_ride(&n, ui::Item::Sky).get());
        }
    }
    out
}

// The language is shared by the process, so all checks that switch it run one after another in a
// single test.
#[test]
fn both_languages_fit_every_screen() {
    for l in Lang::ALL {
        lang::set(l);
        let mut seen: Vec<String> = vec![];
        for id in LEVELS.iter().map(|l| l.id) {
            let mut m = menu(id);
            for t in [id.title(), id.info().hour, id.info().intro, id.info().finish] {
                seen.push(t.get().into());
            }
            seen.extend(id.info().goals.iter().map(|g| story::goal(*g).to_string()));
            for s in [Screen::Title, Screen::Hero, Screen::Levels, Screen::Modes, Screen::Journal, Screen::Pause, Screen::Settings, Screen::Camera, Screen::Controls, Screen::Finish] {
                m.open(s);
                seen.push(layout::heading(&m, s).into());
                for (w, h, k) in SIZES {
                    let mut lay = Layout::default();
                    lay.build(&m, s, vec2(w, h), k, &mut width);
                    let st = Styles { u: lay.u };
                    let at = format!("{l:?} {s:?} {w}×{h}");
                    assert!(lay.column.right() <= w && lay.column.y >= 0.0 && lay.column.bottom() <= h, "{at}: does not fit, {:?}", lay.column);
                    assert!(lay.heading.x + width(layout::heading(&m, s), if s == Screen::Title { st.title() } else { st.heading() }) <= w, "{at}: heading");
                    for r in &lay.rows {
                        assert!(r.label.x + width(r.item.label(), st.row()) < if r.control.w > 0.0 && r.item != Item::Who { r.control.x } else { w }, "{at}: {}", r.item.label());
                    }
                    let detail = |t: &str, room: f32| assert!(width(t, st.note()) * 0.92 <= room, "{at}: \"{t}\" is wider than {room:.0}");
                    match s {
                        Screen::Title => {
                            let r = lay.rows.iter().find(|r| r.item == ui::Item::Today).expect("the Daily Run");
                            m.today = Day::parse("2026-12-24").unwrap();
                            let old = Day::parse("2025-09-24").unwrap();
                            for d in [m.today, Day(m.today.0 - 1), Day(m.today.0 - 2), Day(m.today.0 - 3), old] {
                                let name = story::day(d, m.today);
                                for sky in SKIES {
                                    let run = story::run(&Daily::of(d, id, sky));
                                    // The tightest window also holds last year's date.
                                    detail(&run, w - r.label.x - (width(&name, st.item()) * 0.92 + 16.0 * lay.u));
                                    seen.push(format!("{name} {run}"));
                                }
                            }
                        }
                        Screen::Levels => {
                            detail(id.info().intro.get(), w - lay.details.x);
                            id.info().goals.iter().for_each(|g| detail(&story::goal(*g), lay.details.w - 22.0 * lay.u));
                        }
                        Screen::Finish | Screen::Pause => {
                            let rows = layout::told(&m, s, lay.roomy).1;
                            assert!(!rows.is_empty() && (s == Screen::Pause || lay.details.bottom() < lay.rows[0].hit.y + 1.0));
                            for r in rows.iter() {
                                let mark = if r.bulb.is_some() { 22.0 } else { 0.0 } + if r.tail.is_empty() { 0.0 } else { 14.0 };
                                detail(&format!("{}{}", r.text, r.tail), w - lay.details.x - mark * lay.u);
                                seen.push(format!("{} {}", r.text, r.tail));
                            }
                        }
                        Screen::Journal => {
                            for p in Page::ALL {
                                m.turn_to(p);
                                lay.build(&m, s, vec2(w, h), k, &mut width);
                                assert!(lay.column.bottom() <= h && lay.tabs[2].right() <= w, "{at} {p:?}");
                                assert!(lay.rows.len() >= 4 && (m.story.unseen(p) == 0 || lay.more.y < lay.rows.last().unwrap().hit.y + 1.0), "{at} {p:?}");
                                for e in ENTRIES.iter().filter(|e| e.page == p) {
                                    assert!(lay.details.x + width(e.name.get(), st.place()) * 0.92 <= w, "{at}: {}", e.name);
                                    [e.place(), e.about].iter().for_each(|t| detail(t.get(), w - lay.details.x));
                                    seen.extend([e.name, e.place(), e.about].map(|t| t.get().to_string()));
                                }
                                seen.push(p.title().get().into());
                                (1..30).for_each(|n| seen.push(ui::ending::unseen(n, p).to_string()));
                            }
                            m.turn_to(Page::Places);
                        }
                        Screen::Hero => {
                            let r = lay.rows.iter().find(|r| r.item == ui::Item::Outfit).expect("the outfit row");
                            let room = w - r.control.right() - 12.0 * lay.u;
                            for o in &OUTFITS {
                                detail(o.name.get(), room);
                                seen.push(o.name.get().into());
                                let of = m.story.toward(o.need).1;
                                for have in 0..of.max(1) {
                                    let t = story::need(o.need, have);
                                    detail(&t, room);
                                    seen.push(t.to_string());
                                }
                            }
                        }
                        Screen::Modes => {
                            MODES.iter().for_each(|m| detail(m.about.get(), w - lay.heading.x));
                            about(&m).iter().for_each(|t| detail(t, w - lay.heading.x));
                            for r in &lay.rows {
                                if let ui::menu::Kind::Choice(o) = r.item.kind() {
                                    o.iter().zip(&r.options).for_each(|(o, q)| assert!(q.w > 0.0 && q.right() <= w, "{at}: {o}"));
                                }
                            }
                        }
                        Screen::Controls => {
                            // The same three columns as in `draw::controls`.
                            let (x, right) = (lay.heading.x, lay.column.right());
                            let (keys, pad) = (x + (right - x) * 0.33, x + (right - x) * 0.72);
                            for (what, caps, stick) in &layout::CONTROLS {
                                assert!(x + width(what.get(), st.note()) * 0.92 < keys, "{at}: {what}");
                                let wide: f32 = caps.iter().map(|c| match c {
                                    Cap::Word(t) => width(t.get(), st.note()) * 0.92 + 10.0 * lay.u,
                                    Cap::Key(t) => (width(t.get(), st.key()) + 18.0 * lay.u).max(28.0 * lay.u) + 6.0 * lay.u,
                                }).sum();
                                assert!(keys + wide < pad + 1.0, "{at}: keys \"{what}\"");
                                assert!(pad + width(stick.get(), st.note()) * 0.92 <= w, "{at}: {stick}");
                            }
                        }
                        _ => {}
                    }
                }
                seen.extend(MODES.iter().map(|m| m.about.get().to_string()));
                seen.extend(about(&m).iter().map(|t| t.to_string()));
                seen.extend(m.items_of(s).iter().map(|i| i.label().to_string()));
            }
        }
        // The line on the way: a single one, no wider than a small window even when large.
        for (w, h, k) in SIZES {
            for large in [false, true] {
                let st = RideStyles { v: layout::ride_unit(vec2(w, h), k, large) };
                let mut fits = |parts: &[Seg]| {
                    let wide: f32 = parts.iter().map(|s| match s {
                        Seg::Key(t) | Seg::Stick(t) => (width(t.get(), st.key()) * 0.96 + 12.0 * st.v).max(23.0 * st.v),
                        Seg::Text(t) => width(t.get(), st.line()) * 0.96,
                    } + 7.0 * st.v).sum();
                    assert!(wide <= w, "{l:?} {w}×{h} {large}: the line is wider than the window, {wide:.0}: {parts:?}");
                    seen.extend(parts.iter().map(|s| match s { Seg::Key(t) | Seg::Stick(t) | Seg::Text(t) => t.get().to_string() }));
                };
                for pad in [false, true] {
                    ui::Hint::LESSONS.iter().for_each(|h| fits(h.segments(pad)));
                    fits(ui::hud::fall_segments(pad));
                    if !large {
                        fits(ui::Hint::Photo.segments(pad));
                    }
                }
                for (name, n) in ui::Notice::samples() {
                    let s = story::brief(&n);
                    assert!(s.chars().count() <= 40 && width(&s, st.said()) <= w, "{l:?} {w}×{h}: {name} «{s}»");
                    seen.push(s.to_string());
                }
                for g in LEVELS.iter().flat_map(|l| l.goals).filter_map(|g| story::goal_done(*g)) {
                    assert!(g.chars().count() <= 34, "{g}");
                    seen.push(g.to_string());
                }
            }
        }
        assert!(l == Lang::Ru || seen.iter().all(|s| !russian(s)), "Russian is left: {:?}", seen.iter().filter(|s| russian(s)).collect::<Vec<_>>());
        assert!(l == Lang::En || seen.iter().filter(|s| russian(s)).count() > 100);
        assert!(seen.iter().all(|s| !s.contains('—')), "there are no em dashes in the game");
    }
    lang::set(Lang::Ru);
}
