//! Что райдер сделал за кадр: из физики в факты для уровня и в название трюка для экрана.
use core3d::{
    both,
    glam::Vec3,
    lang::{Text, t, tr},
};
use quest::RideFacts;
use sim::Sim;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;
use ui::{line, story::Line};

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
    rail: f32,
}
/// Показывать ли в подсказках бочку.
pub const BARRELS: bool = true;

/// Короче этого полёт или скольжение не стоят слов.
const AIR: f32 = 0.45;
const RAIL: f32 = 3.0;
const GRAB: f32 = 0.35;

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

/// «Двойное сальто назад + бочка + 360 + грэб»; пусто, если это был просто прыжок.
fn name(turns: Turns, air: f32, grab: f32) -> Option<Line> {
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
    if grab > GRAB {
        add(format_args!("{}", tr("грэб", "grab")));
    }
    if s.is_empty() { None } else { Some(capital(&s)) }
}
fn capital(s: &str) -> Line {
    let mut out = Line::default();
    let mut c = s.chars();
    let _ = c.next().map_or(Ok(()), |f| f.to_uppercase().try_for_each(|f| out.write_char(f)));
    let _ = out.write_str(c.as_str());
    out
}

impl Moves {
    /// Звать после каждого шага физики. Вторая часть ответа это строка для экрана в кадре приземления.
    pub fn update(&mut self, sim: &Sim, grind: Option<&Grind>, progress: f32, dt: f32) -> (RideFacts, Option<Line>) {
        self.step(sim.air_time(), turns(sim), sim.grab(), sim.down(), grind.map(|g| g.speed * dt), progress, dt)
    }
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, air: f32, turns: Turns, grab: f32, down: bool, slid: Option<f32>, progress: f32, dt: f32) -> (RideFacts, Option<Line>) {
        let mut facts = RideFacts { air, down, progress, grind: slid.unwrap_or(0.0), ..Default::default() };
        let mut text = None;
        if air > 0.0 {
            // Новый прыжок мог начаться в том же кадре, в котором закончился прошлый.
            if air < self.air {
                self.grab = 0.0;
            }
            (self.air, self.turns) = (air, turns);
            self.grab += if grab > 0.6 { dt } else { 0.0 };
        } else if self.air > 0.0 {
            if !down {
                (facts.flips, facts.barrels) = (whole(self.turns.flip), whole(self.turns.roll));
                facts.spins = (halves(self.turns.spin) / 2) as u8;
                text = name(self.turns, self.air, self.grab);
            }
            (self.air, self.grab) = (0.0, 0.0);
        }
        match slid {
            Some(m) => self.rail += m,
            None if self.rail > 0.0 => {
                if self.rail > RAIL && !down {
                    text = Some(both!(line!, "По перилам {:.0} м", "{:.0} m on a rail", self.rail));
                }
                self.rail = 0.0;
            }
            None => {}
        }
        (facts, text)
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jump(t: Turns, secs: f32, grab: bool, down: bool) -> (RideFacts, Option<String>) {
        let mut m = Moves::default();
        let n = (secs * 60.0) as i32;
        for i in 1..=n {
            let k = i as f32 / n as f32;
            let t = Turns { spin: t.spin * k, flip: t.flip * k, roll: t.roll * k };
            let (f, s) = m.step(i as f32 / 60.0, t, grab as u8 as f32, false, None, 0.0, 1.0 / 60.0);
            assert!(s.is_none() && f.flips == 0, "в воздухе ещё ничего не сделано");
        }
        let (f, s) = m.step(0.0, Turns::default(), 0.0, down, None, 0.0, 1.0 / 60.0);
        assert!(m.step(0.0, Turns::default(), 0.0, down, None, 0.0, 1.0 / 60.0).1.is_none(), "одно приземление, одна строка");
        (f, s.map(|s| s.to_string()))
    }

    #[test]
    fn tricks_are_named_and_counted() {
        let t = |spin, flip, roll| Turns { spin, flip, roll };
        let (f, s) = jump(t(TAU + 0.2, -TAU + 0.3, 0.0), 1.4, false, false);
        assert_eq!((f.flips, f.spins, f.barrels, s.as_deref()), (1, 1, 0, Some("Сальто назад + 360")));
        assert_eq!(jump(t(0.0, 0.0, TAU), 1.0, false, false).1.as_deref(), Some("Бочка"));
        assert_eq!(jump(t(-PI, 2.0 * TAU, 0.0), 2.0, true, false).1.as_deref(), Some("Двойное сальто вперёд + 180 + грэб"));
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
            let (f, s) = m.step(0.0, Turns::default(), 0.0, false, Some(0.1), 0.0, 0.01);
            assert!(s.is_none());
            sum += f.grind;
        }
        let (_, s) = m.step(0.1, Turns::default(), 0.0, false, None, 0.0, 0.01);
        assert_eq!(s.as_deref(), Some("По перилам 14 м"));
        assert!((sum - 14.0).abs() < 0.01);
    }
}
