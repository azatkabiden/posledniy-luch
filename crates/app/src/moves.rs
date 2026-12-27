//! Что райдер сделал за кадр: из физики в факты для уровня и в название трюка для экрана.
use core3d::{
    actors::List,
    both,
    glam::Vec3,
    lang::{Text, t},
};
use quest::{Entry, RideFacts, journal::entry};
use sim::{Grab, Sim};
use std::f32::consts::{PI, TAU};
use std::fmt::Write;
use ui::{line, story::{Line, capital}};

/// Скольжение по перилам в этом кадре. Из него собираются искры, звук и метры для цели.
#[derive(Clone, Copy, Debug)]
pub struct Grind {
    pub kind: core3d::level::RailKind,
    pub pos: Vec3,
    pub tangent: Vec3,
    pub speed: f32,
    pub length: f32,
    pub at: f32,
    pub side: f32,
}

/// Вращение, набранное в полёте, рад: вокруг вертикали, сальто (+ вперёд), бочка (+ вправо).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turns {
    pub spin: f32,
    pub flip: f32,
    pub roll: f32,
}

#[derive(Clone, Default)]
pub struct Moves {
    air: f32,
    turns: Turns,
    grab: f32,
    kind: Option<Grab>,
    rail: f32,
    /// Сколько трюков связано подряд и сколько секунд райдер едет просто по снегу после последнего.
    chain: u8,
    pause: f32,
    /// Последним звеном были перила.
    railed: bool,
}
/// Чистое приземление или конец перил.
#[derive(Clone, Copy)]
pub struct Trick {
    pub text: Line,
    /// Какой по счёту в связке, с единицы.
    pub combo: u8,
    /// Что из этого стоит в журнале.
    pub kinds: List<&'static Entry, 8>,
}

/// Со скольких трюков связка стоит слов.
pub const COMBO: u8 = 3;
/// Короче этого полёт или скольжение не стоят слов.
const AIR: f32 = 0.45;
const RAIL: f32 = 3.0;
const GRAB: f32 = 0.35;
/// Столько можно ехать по снегу между трюками, чтобы они остались одной связкой, с.
const PAUSE: f32 = 1.8;

fn grab_name(g: Grab) -> (Text, &'static str) {
    match g {
        Grab::Indy => (t("инди", "indy"), "trick-indy"),
        Grab::Melon => (t("мелон", "melon"), "trick-melon"),
        Grab::Nose => (t("грэб за нос", "nose grab"), "trick-nose"),
        Grab::Tail => (t("грэб за хвост", "tail grab"), "trick-tail"),
        Grab::Safety => (t("сейфти", "safety"), "trick-safety"),
    }
}

fn turns(sim: &Sim) -> Turns {
    let (spin, flip, roll) = sim.turns();
    Turns { spin, flip, roll }
}
/// По каким перилам едет.
pub fn grind(sim: &Sim) -> Option<Grind> {
    sim.grind().map(|g| Grind { kind: g.kind, pos: g.pos, tangent: g.tangent, speed: g.speed, length: g.length, at: g.at, side: g.side })
}

/// Полный оборот засчитывается и с небольшим недокрутом: доску к снегу доворачивает приземление.
fn whole(angle: f32) -> u8 {
    ((angle.abs() + 0.95) / TAU).floor() as u8
}
fn halves(angle: f32) -> u32 {
    (angle.abs() / PI).round() as u32
}

const FRONT: [Text; 3] = [t("сальто вперёд", "frontflip"), t("двойное сальто вперёд", "double frontflip"), t("тройное сальто вперёд", "triple frontflip")];
const BACK: [Text; 3] = [t("сальто назад", "backflip"), t("двойное сальто назад", "double backflip"), t("тройное сальто назад", "triple backflip")];
const ROLL: [Text; 3] = [t("бочка", "barrel roll"), t("двойная бочка", "double barrel roll"), t("тройная бочка", "triple barrel roll")];

/// «Двойное сальто назад + бочка + 360 + инди»; пусто, если это был просто прыжок.
fn name(turns: Turns, air: f32, grab: Option<Grab>) -> Option<Line> {
    let mut s = Line::default();
    if air < AIR {
        return None;
    }
    let mut add = |part: std::fmt::Arguments| {
        let _ = if s.is_empty() { s.write_fmt(part) } else { s.write_str(" + ").and_then(|()| s.write_fmt(part)) };
    };
    let many = |n: u8, names: [Text; 3]| names[(n.clamp(1, 3) - 1) as usize];
    let (flips, rolls, spin) = (whole(turns.flip), whole(turns.roll), halves(turns.spin));
    if flips > 0 {
        // По-английски сторона входит в само слово.
        add(format_args!("{}", if turns.flip > 0.0 { many(flips, FRONT) } else { many(flips, BACK) }));
    }
    if rolls > 0 {
        add(format_args!("{}", many(rolls, ROLL)));
    }
    if spin > 0 {
        add(format_args!("{}", spin * 180));
    }
    if let Some(g) = grab {
        add(format_args!("{}", grab_name(g).0));
    }
    if s.is_empty() { None } else { Some(capital(&s)) }
}
/// Записи журнала, которые заслужил полёт.
fn kinds(turns: Turns, grab: Option<Grab>, out: &mut List<&'static Entry, 8>) {
    let (flips, rolls, spin) = (whole(turns.flip), whole(turns.roll), halves(turns.spin));
    let mut add = |yes: bool, key: &str| {
        if yes && let Some(e) = entry(key) {
            out.push(e);
        }
    };
    add(flips > 0 && turns.flip > 0.0, "trick-frontflip");
    add(flips > 0 && turns.flip < 0.0, "trick-backflip");
    add(rolls > 0, "trick-barrel");
    add(flips > 1 || rolls > 1, "trick-double");
    add(flips > 0 && spin > 1, "trick-cork");
    add(spin == 1, "trick-spin-180");
    add(spin > 1, "trick-spin-360");
    if let Some(g) = grab {
        add(true, grab_name(g).1);
    }
}
/// Всё, из чего складывается название трюка: слова и числа (градусы и метры). Их готовят до спуска.
pub fn words() -> (impl Iterator<Item = Text>, impl Iterator<Item = u16>) {
    let grabs = [Grab::Indy, Grab::Melon, Grab::Nose, Grab::Tail, Grab::Safety].map(|g| grab_name(g).0);
    (FRONT.into_iter().chain(BACK).chain(ROLL).chain(grabs).chain([RAILED]), (RAIL as u16..80).chain((1..8).map(|k| k * 180)))
}
/// Слова в названии перил.
const RAILED: Text = t("По перилам м", "m on a rail");

impl Moves {
    /// Звать после каждого шага физики. Вторая часть ответа приходит в кадре приземления или в конце перил.
    pub fn update(&mut self, sim: &Sim, grind: Option<&Grind>, progress: f32, dt: f32) -> (RideFacts, Option<Trick>) {
        self.step(sim.air_time(), turns(sim), (sim.grab() > 0.6).then(|| sim.grab_kind()), sim.down(), grind.map(|g| g.speed * dt), progress, dt)
    }
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, air: f32, turns: Turns, grab: Option<Grab>, down: bool, slid: Option<f32>, progress: f32, dt: f32) -> (RideFacts, Option<Trick>) {
        let mut facts = RideFacts { air, down, progress, grind: slid.unwrap_or(0.0), ..Default::default() };
        let mut done = None;
        if down {
            // Связка гаснет молча.
            (self.chain, self.railed) = (0, false);
        } else if air <= 0.0 && slid.is_none() && self.air <= 0.0 && self.rail <= 0.0 {
            self.pause += dt;
            // С перил на перила прыгают: между ними нет снега.
            self.railed &= self.pause < 0.2;
            if self.pause > PAUSE {
                self.chain = 0;
            }
        }
        if air > 0.0 {
            // Новый прыжок мог начаться в том же кадре, в котором закончился прошлый.
            if air < self.air {
                (self.grab, self.kind) = (0.0, None);
            }
            (self.air, self.turns) = (air, turns);
            if grab.is_some() {
                (self.grab, self.kind) = (self.grab + dt, grab);
            }
        } else if self.air > 0.0 {
            if !down {
                (facts.flips, facts.barrels) = (whole(self.turns.flip), whole(self.turns.roll));
                facts.spins = (halves(self.turns.spin) / 2) as u8;
                let held = self.kind.filter(|_| self.grab > GRAB);
                if let Some(text) = name(self.turns, self.air, held) {
                    let mut trick = self.link(text);
                    kinds(self.turns, held, &mut trick.kinds);
                    done = Some(trick);
                }
            }
            (self.air, self.grab, self.kind, self.pause) = (0.0, 0.0, None, 0.0);
        }
        match slid {
            Some(m) => self.rail += m,
            None if self.rail > 0.0 => {
                if self.rail > RAIL && !down {
                    let mut trick = self.link(both!(line!, "По перилам {:.0} м", "{:.0} m on a rail", self.rail));
                    entry("trick-rail").into_iter().for_each(|e| trick.kinds.push(e));
                    if std::mem::replace(&mut self.railed, true) {
                        entry("trick-rail-to-rail").into_iter().for_each(|e| trick.kinds.push(e));
                    }
                    done = Some(trick);
                }
                (self.rail, self.pause) = (0.0, 0.0);
            }
            None => {}
        }
        if let Some(d) = &mut done {
            facts.combo = d.combo;
            if d.combo >= COMBO {
                entry("trick-chain").into_iter().for_each(|e| d.kinds.push(e));
            }
        }
        (facts, done)
    }
    /// Ещё одно звено.
    fn link(&mut self, text: Line) -> Trick {
        self.chain = self.chain.saturating_add(1);
        Trick { text, combo: self.chain, kinds: List::default() }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;
    fn jump(t: Turns, secs: f32, grab: bool, down: bool) -> (RideFacts, Option<String>) {
        let (f, s) = fly(&mut Moves::default(), t, secs, grab.then_some(Grab::Indy), down);
        (f, s.map(|s| s.text.to_string()))
    }
    fn fly(m: &mut Moves, t: Turns, secs: f32, grab: Option<Grab>, down: bool) -> (RideFacts, Option<Trick>) {
        let n = (secs * 60.0) as i32;
        for i in 1..=n {
            let k = i as f32 / n as f32;
            let t = Turns { spin: t.spin * k, flip: t.flip * k, roll: t.roll * k };
            let (f, s) = m.step(i as f32 / 60.0, t, grab, false, None, 0.0, STEP);
            assert!(s.is_none() && f.flips == 0, "в воздухе ещё ничего не сделано");
        }
        let (f, s) = m.step(0.0, Turns::default(), None, down, None, 0.0, STEP);
        assert!(m.step(0.0, Turns::default(), None, down, None, 0.0, STEP).1.is_none(), "одно приземление, одна строка");
        (f, s)
    }
    /// Проехать `secs` секунд по снегу или по перилам.
    fn glide(m: &mut Moves, secs: f32, rail: Option<f32>) -> Option<Trick> {
        (0..(secs / STEP) as i32).filter_map(|_| m.step(0.0, Turns::default(), None, false, rail.map(|v| v * STEP), 0.0, STEP).1).last()
    }

    /// Слова названий готовятся до спуска: ни одно сочетание не должно встретиться со шрифтом посреди него.
    #[test]
    fn every_name_is_made_of_ready_words() {
        let (parts, numbers) = words();
        let parts: Vec<Text> = parts.collect();
        let mut ready: std::collections::HashSet<String> = numbers.map(|n| n.to_string()).chain(["+".into()]).collect();
        for w in parts.iter().flat_map(|t| [t.ru, t.en]).flat_map(|t| t.split(' ')) {
            ready.extend([w.to_string(), capital(w).to_string()]);
        }
        let angles = |n: i32| (-n..=n).map(|k| k as f32 * TAU);
        let grabs = [None, Some(Grab::Indy), Some(Grab::Melon), Some(Grab::Nose), Some(Grab::Tail), Some(Grab::Safety)];
        for (flip, roll) in angles(3).flat_map(|f| angles(3).map(move |r| (f, r))) {
            for (spin, grab) in (0..8).flat_map(|k| grabs.map(|g| (k as f32 * PI, g))) {
                let Some(n) = name(Turns { spin, flip, roll }, 1.0, grab) else { continue };
                assert!(n.split(' ').all(|w| ready.contains(w)), "{}", &*n);
            }
        }
        assert!("По перилам 14 м".split(' ').chain("14 m on a rail".split(' ')).all(|w| ready.contains(w)));
    }
    #[test]
    fn tricks_are_named_and_counted() {
        let t = |spin, flip, roll| Turns { spin, flip, roll };
        let (f, s) = jump(t(TAU + 0.2, -TAU + 0.3, 0.0), 1.4, false, false);
        assert_eq!((f.flips, f.spins, f.barrels, s.as_deref()), (1, 1, 0, Some("Сальто назад + 360")));
        assert_eq!(jump(t(0.0, 0.0, TAU), 1.0, false, false).1.as_deref(), Some("Бочка"));
        assert_eq!(jump(t(-PI, 2.0 * TAU, 0.0), 2.0, true, false).1.as_deref(), Some("Двойное сальто вперёд + 180 + инди"));
        assert_eq!(jump(t(0.3, 0.4, 0.0), 1.2, false, false).1, None, "просто прыжок");
        assert_eq!(jump(t(PI, 0.0, 0.0), 0.2, false, false).1, None, "кочка");
        let (f, s) = jump(t(0.0, -TAU, 0.0), 1.4, false, true);
        assert_eq!((f.flips, s), (0, None), "упал: не засчитано");
    }

    #[test]
    fn rails_add_up_to_one_line() {
        let mut m = Moves::default();
        let mut sum = 0.0;
        for _ in 0..140 {
            let (f, s) = m.step(0.0, Turns::default(), None, false, Some(0.1), 0.0, 0.01);
            assert!(s.is_none());
            sum += f.grind;
        }
        let (_, s) = m.step(0.1, Turns::default(), None, false, None, 0.0, 0.01);
        assert_eq!(s.as_ref().map(|s| &*s.text), Some("По перилам 14 м"));
        assert!((sum - 14.0).abs() < 0.01);
    }

    #[test]
    fn tricks_link_across_a_short_pause() {
        let flip = Turns { flip: -TAU, ..Default::default() };
        let keys = |t: &Trick| t.kinds.iter().map(|e| e.key).collect::<Vec<_>>();
        let mut m = Moves::default();
        let a = fly(&mut m, flip, 1.2, Some(Grab::Safety), false).1.unwrap();
        assert_eq!((a.combo, keys(&a)), (1, vec!["trick-backflip", "trick-safety"]));
        // Перила после полёта, потом с перил на перила через простой прыжок: он связку держит, но звеном не считается.
        glide(&mut m, 1.0, None);
        assert!(glide(&mut m, 1.0, Some(9.0)).is_none());
        let b = glide(&mut m, 0.1, None).unwrap();
        assert_eq!((b.combo, keys(&b)), (2, vec!["trick-rail"]));
        assert!(fly(&mut m, Turns::default(), 0.8, None, false).1.is_none());
        glide(&mut m, 1.0, Some(9.0));
        let (f, c) = m.step(0.02, Turns::default(), None, false, None, 0.0, STEP);
        let c = c.unwrap();
        assert_eq!((f.combo, c.combo, keys(&c)), (3, 3, vec!["trick-rail", "trick-rail-to-rail", "trick-chain"]));
        m.step(0.0, Turns::default(), None, false, None, 0.0, STEP);
        // Пауза подольше: счёт сначала.
        glide(&mut m, 2.0, None);
        assert_eq!(fly(&mut m, flip, 1.2, None, false).1.unwrap().combo, 1);
        // Падение гасит связку, ничего не говоря.
        assert!(fly(&mut m, flip, 1.2, None, true).1.is_none());
        assert_eq!(fly(&mut m, flip, 1.2, None, false).1.unwrap().combo, 1);
    }

    #[test]
    fn journal_knows_every_trick() {
        for g in [Grab::Indy, Grab::Melon, Grab::Nose, Grab::Tail, Grab::Safety] {
            assert!(entry(grab_name(g).1).is_some_and(|e| e.small));
        }
        let all = ["frontflip", "backflip", "barrel", "double", "cork", "spin-180", "spin-360", "rail", "rail-to-rail", "chain"];
        assert!(all.iter().all(|k| entry(&format!("trick-{k}")).is_some()));
    }
}
