//! Всё, что видит игрок, написано на двух языках. Первый тест читает исходники и находит строку без пары,
//! второй раскладывает все экраны на обоих языках и ищет русские буквы и тесноту в английском.
use core3d::{
    glam::vec2,
    lang::{self, Lang},
    level::{Character, LEVELS, LevelId},
    ride::MODES,
};
use std::path::{Path, PathBuf};
use ui::{
    Item, Menu, Screen, Settings,
    layout::{self, Cap, Layout, Styles},
    story,
    text::Style,
};

fn russian(s: &str) -> bool {
    s.chars().any(|c| ('а'..='я').contains(&c) || ('А'..='Я').contains(&c) || matches!(c, 'ё' | 'Ё'))
}

/// Кусок исходника: строка или всё остальное. Комментарии выброшены.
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
            // Символ в одинарных кавычках; время жизни закрывающей кавычки не имеет.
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
            // r"..." и r#"..."#.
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

/// Чьи скобки окружают место `i`.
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

/// Русские строки, у которых нет английской половины: (номер строки файла, текст).
fn unpaired(src: &str) -> Vec<(usize, String)> {
    // Тесты лежат в конце файла и говорят только с разработчиком.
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
        // Вызов, в скобках которого стоит строка: `t(`, `tr(`, `expect(`, `panic!(`.
        let bang = mark(i - 2, '!');
        let call = if mark(i - 1, '(') { word(if bang { i.wrapping_sub(3) } else { i - 2 }) } else { "" };
        let paired = matches!(call, "t" | "tr") && mark(i + 1, ',') && english(i + 2);
        // both!(format!, "ru", "en")
        let formatted = mark(i - 1, ',') && mark(i - 2, '!') && mark(i.wrapping_sub(4), '(') && word(i.wrapping_sub(6)) == "both" && mark(i + 1, ',') && english(i + 2);
        // Формы русского слова при числе: их пара идёт следом. `count(n, ["огонёк", ..], ["light", ..])`
        let forms = {
            let open = (0..i).rev().find(|&j| !matches!(t[j], Token::Str(..) | Token::Mark(',')));
            let close = (i..t.len()).find(|&j| mark(j, ']'));
            open.is_some_and(|j| mark(j, '[') && mark(j - 1, ',')) && close.is_some_and(|j| mark(j + 1, ',') && mark(j + 2, '[') && english(j + 3))
        };
        // Имя, одинаковое на обоих языках, и то, что игрок не увидит: сбой в программе, имя потока, метка для отладчика.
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
    // Сначала сам сыщик: он должен отличать пару от одиночки.
    for good in [r#"t("Да", "Yes")"#, r#"both!(format!, "{n} м", "{n} m", n)"#, r#"f(n, ["год", "года"], ["year", "years"])"#, r#"x.expect("поток")"#, r#"// "просто слова""#, r#"same("Русский")"#] {
        assert!(unpaired(&format!("fn f() {{ {good} }}")).is_empty(), "{good}");
    }
    for bad in [r#"hud.news("Да".into())"#, r#"t("Да", "")"#, r#"t("Да", "Да")"#, r#"println!("{n} м")"#, r#"both!(format!, "{n} м")"#, r#"let x = ["Да", "Нет"];"#, r#"self.word = Some("Да")"#] {
        assert!(!unpaired(&format!("fn f() {{ {bad} }}")).is_empty(), "{bad}");
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = vec![];
    // В остальных крейтах надписей для игрока нет.
    ["core", "world", "quest", "ui", "app", "gpu"].iter().for_each(|c| sources(&crates.join(c).join("src"), &mut files));
    let mut lost = vec![];
    for f in &files {
        // Git на Windows меняет переводы строк.
        let src = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
        lost.extend(unpaired(&src).into_iter().filter(|(_, s)| !tolerated(s)).map(|(l, s)| format!("{}:{l}: «{s}»", f.strip_prefix(crates).unwrap().display())));
    }
    assert!(files.len() > 60, "исходники не нашлись");
    assert!(lost.is_empty(), "нет английской половины:\n{}", lost.join("\n"));
}
/// Служебное: поиск неисправностей при сборке мира и запись кеша на диск.
fn tolerated(s: &str) -> bool {
    // Алфавит, по которому заранее рисуются буквы.
    if "абвгдеёжзийклмнопрстуфхцчшщъыьэюяАБВГДЕЖЗИКЛМНОПРСТУФХЦЧШЩЭЮЯ01234567".contains(s) {
        return true;
    }
    ["{what}: {:.2} с", "world: кеш не записан", "ВАРИАНТ"].iter().any(|k| s.starts_with(k))
}

/// Ширина с запасом: настоящие буквы интерфейса в среднем уже.
fn width(t: &str, st: Style) -> f32 {
    t.chars().count() as f32 * st.px * 0.53
}
const SIZES: [(f32, f32, f32); 7] = [(1280.0, 800.0, 1.0), (3024.0, 1964.0, 2.0), (1920.0, 1080.0, 1.0), (640.0, 480.0, 1.0), (800.0, 600.0, 1.0), (700.0, 1200.0, 1.0), (5120.0, 1440.0, 1.0)];

fn menu(id: LevelId) -> Menu {
    let mut m = Menu::new(Settings::default());
    let mut goals = core3d::actors::List::default();
    id.info().goals.iter().for_each(|g| goals.push((*g, true)));
    let r = quest::Report { level: id, character: Character::Skier, mode: Default::default(), time: 754.0, lights: 24, lights_total: 24, goals, falls: 1, returns: 0, best_time: Some(599.0) };
    (m.begun, m.playing, m.report) = (true, id, Some((r, false)));
    m
}

/// Все пояснения ко времени и погоде: ночь закрыта и открыта.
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
        for w in core3d::ride::Weather::ALL {
            n.settings.weather = w;
            out.push(ui::draw::about_ride(&n, ui::Item::Sky).get());
        }
    }
    out
}

// Язык общий на процесс, поэтому все проверки с его переключением идут подряд в одном тесте.
#[test]
fn both_languages_fit_every_screen() {
    for l in Lang::ALL {
        lang::set(l);
        let mut seen: Vec<String> = vec![];
        for id in LEVELS.iter().map(|l| l.id) {
            let m = menu(id);
            for t in [id.title(), id.info().hour, id.info().intro, id.info().finish] {
                seen.push(t.get().into());
            }
            seen.extend(id.info().goals.iter().map(|g| story::goal(*g).to_string()));
            for s in [Screen::Title, Screen::Hero, Screen::Levels, Screen::Modes, Screen::Pause, Screen::Settings, Screen::Controls, Screen::Finish] {
                seen.push(layout::heading(&m, s).into());
                for (w, h, k) in SIZES {
                    let mut lay = Layout::default();
                    lay.build(&m, s, vec2(w, h), k, &mut width);
                    let st = Styles { u: lay.u };
                    let at = format!("{l:?} {s:?} {w}×{h}");
                    assert!(lay.column.right() <= w && lay.column.y >= 0.0 && lay.column.bottom() <= h, "{at}: не помещается, {:?}", lay.column);
                    assert!(lay.heading.x + width(layout::heading(&m, s), if s == Screen::Title { st.title() } else { st.heading() }) <= w, "{at}: заголовок");
                    for r in &lay.rows {
                        assert!(r.label.x + width(r.item.label(), st.row()) < if r.control.w > 0.0 && r.item != Item::Who { r.control.x } else { w }, "{at}: {}", r.item.label());
                    }
                    let detail = |t: &str, room: f32| assert!(width(t, st.note()) * 0.92 <= room, "{at}: «{t}» шире {room:.0}");
                    match s {
                        Screen::Levels => {
                            detail(id.info().intro.get(), w - lay.details.x);
                            id.info().goals.iter().for_each(|g| detail(&story::goal(*g), lay.details.w - 22.0 * lay.u));
                        }
                        Screen::Finish => {
                            id.info().goals.iter().for_each(|g| detail(&story::goal(*g), lay.details.w - 22.0 * lay.u));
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
                            // Три колонки те же, что в `draw::controls`.
                            let (x, right) = (lay.heading.x, lay.column.right());
                            let (keys, pad) = (x + (right - x) * 0.33, x + (right - x) * 0.72);
                            for (what, caps, stick) in &layout::CONTROLS {
                                assert!(x + width(what.get(), st.note()) * 0.92 < keys, "{at}: {what}");
                                let wide: f32 = caps.iter().map(|c| match c {
                                    Cap::Word(t) => width(t.get(), st.note()) * 0.92 + 10.0 * lay.u,
                                    Cap::Key(t) => (width(t.get(), st.key()) + 18.0 * lay.u).max(28.0 * lay.u) + 6.0 * lay.u,
                                }).sum();
                                assert!(keys + wide < pad + 1.0, "{at}: клавиши «{what}»");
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
        for h in ui::Hint::ALL {
            for pad in [false, true] {
                let u = 0.82;
                let words: Vec<_> = h.segments(pad).iter().map(|s| match s {
                    ui::hud::Seg::Key(t) => (t.get(), 34.0),
                    ui::hud::Seg::Text(t) => (t.get(), 10.0),
                }).collect();
                let wide: f32 = words.iter().map(|(t, gap)| width(t, Styles { u }.note()) * 0.92 + gap * u).sum::<f32>() + 40.0 * u;
                assert!(wide <= 640.0, "{l:?}: подсказка {h:?} не помещается в маленькое окно, {wide:.0}");
                seen.extend(words.iter().map(|w| w.0.to_string()));
            }
        }
        assert!(l == Lang::Ru || seen.iter().all(|s| !russian(s)), "русское осталось: {:?}", seen.iter().filter(|s| russian(s)).collect::<Vec<_>>());
        assert!(l == Lang::En || seen.iter().filter(|s| russian(s)).count() > 100);
        assert!(seen.iter().all(|s| !s.contains('—')), "длинного тире в игре нет");
    }
    lang::set(Lang::Ru);
}
