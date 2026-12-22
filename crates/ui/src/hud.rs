//! Тихие надписи поверх спуска: подсказки управления, названия мест, трюки, огоньки, погоня за спиной.
//! Каждая подсказка по управлению появляется один раз за всю жизнь настроек, когда может пригодиться.
use crate::story::Line;
use core3d::{atmosphere::smooth, glam::Vec3, scene::Landmark};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Hint {
    Steer,
    Jump,
    Grab,
    Look,
    Return,
    Photo,
    Flip,
    Roll,
    Spin,
    Balance,
}

pub enum Seg {
    Key(&'static str),
    Text(&'static str),
}
use Seg::{Key, Text};

impl Hint {
    /// В том порядке, в каком учат: сначала ехать, потом летать.
    pub const ALL: [Self; 10] = [Self::Return, Self::Balance, Self::Steer, Self::Jump, Self::Flip, Self::Grab, Self::Roll, Self::Spin, Self::Look, Self::Photo];
    fn bit(self) -> u16 {
        1 << self as u8
    }
    /// Эти появляются только там, где есть время учиться.
    fn lesson(self) -> bool {
        !matches!(self, Hint::Return | Hint::Balance | Hint::Photo)
    }
    pub fn segments(self, pad: bool) -> &'static [Seg] {
        match (self, pad) {
            (Hint::Steer, false) => &[Key("A"), Key("D"), Text("поворот")],
            (Hint::Steer, true) => &[Text("Левый стик: поворот")],
            (Hint::Jump, false) => &[Key("Пробел"), Text("удержать и отпустить: прыжок")],
            (Hint::Jump, true) => &[Key("A"), Text("удержать и отпустить: прыжок")],
            (Hint::Flip, false) => &[Key("W"), Key("S"), Text("в полёте: сальто")],
            (Hint::Flip, true) => &[Text("Левый стик вверх или вниз в полёте: сальто")],
            (Hint::Grab, false) => &[Key("Shift"), Text("в полёте: грэб")],
            (Hint::Grab, true) => &[Key("X"), Text("в полёте: грэб")],
            (Hint::Roll, false) => &[Key("Q"), Key("E"), Text("в полёте: бочка")],
            (Hint::Roll, true) => &[Key("LB"), Key("RB"), Text("в полёте: бочка")],
            (Hint::Spin, false) => &[Key("A"), Key("D"), Text("в полёте: вращение")],
            (Hint::Spin, true) => &[Text("Левый стик вбок в полёте: вращение")],
            (Hint::Balance, false) => &[Key("A"), Key("D"), Text("баланс"), Key("Пробел"), Text("спрыгнуть")],
            (Hint::Balance, true) => &[Text("Левый стик: баланс"), Key("A"), Text("спрыгнуть")],
            (Hint::Look, false) => &[Key("Мышь"), Text("оглядеться")],
            (Hint::Look, true) => &[Text("Правый стик: оглядеться")],
            (Hint::Return, false) => &[Key("R"), Text("вернуться на трассу")],
            (Hint::Return, true) => &[Key("Y"), Text("вернуться на трассу")],
            (Hint::Photo, false) => &[Key("Мышь"), Text("обзор"), Key("W A S D"), Text("полёт"), Key("Пробел"), Text("снимок"), Key("Esc"), Text("назад")],
            (Hint::Photo, true) => &[Text("Стики: полёт и обзор"), Key("A"), Text("снимок"), Key("B"), Text("назад")],
        }
    }
}

/// Погоня за спиной: насколько близка и с какой стороны.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Threat {
    /// 0 спокойно .. 1 вот-вот догонит.
    pub level: f32,
    /// -1 слева .. 1 справа.
    pub side: f32,
    /// Снежная стена, а не зверь.
    pub snow: bool,
}

/// Что происходит на склоне: из этого выбирается подходящая минута для подсказки.
#[derive(Clone, Copy, Debug, Default)]
pub struct RideInfo {
    pub pos: Vec3,
    pub speed: f32,
    pub airborne: bool,
    pub grinding: bool,
    pub steering: bool,
    pub pitching: bool,
    pub rolling: bool,
    pub jumping: bool,
    pub grabbing: bool,
    pub looking: bool,
    pub tumbling: bool,
    /// Спокойный уровень: здесь можно учить.
    pub lessons: bool,
    /// Герой умеет бочку: пока не умеет, о ней молчим.
    pub barrels: bool,
    pub threat: Threat,
    /// Управляют геймпадом.
    pub pad: bool,
}

const HINT_MIN: f32 = 1.6;
const HINT_MAX: f32 = 7.0;
const FADE: f32 = 0.35;
/// Погоня заметна с этой близости.
const NOTICE: f32 = 0.3;

/// Тёплая строка о только что сделанном.
#[derive(Clone, Copy)]
pub struct News {
    pub text: Line,
    /// Выполнена цель: перед строкой горит лампочка.
    pub goal: bool,
}

#[derive(Default)]
pub struct Hud {
    hint: Option<(Hint, f32)>,
    /// Момент, когда подсказка начала таять.
    leaving: f32,
    since_hint: f32,
    ride_time: f32,
    stuck: f32,
    /// Был прыжок, после которого ещё ничему не учили.
    jumped: bool,
    pub pad: bool,
    place: Option<(&'static str, f32)>,
    last_place: Option<&'static str>,
    toast: Option<(&'static str, f32)>,
    /// Фраза уровня и та, что ждёт за ней.
    told: Option<(&'static str, f32)>,
    tell_next: Option<&'static str>,
    news: Vec<News>,
    news_age: f32,
    /// Огоньки: собрано, сколько ещё показывать, видимость, вспышка подбора.
    lights: u8,
    lights_for: f32,
    lights_seen: f32,
    lights_pop: f32,
    threat: Threat,
    breath: f32,
}

fn window(t: f32, rise: f32, hold: f32, fall: f32) -> f32 {
    smooth(t / rise) * (1.0 - smooth((t - rise - hold) / fall))
}
/// Сколько держать фразу, чтобы её успели прочитать, не отрываясь от склона.
fn reading(text: &str) -> f32 {
    1.8 + text.chars().count() as f32 * 0.05
}

impl Hud {
    /// Новый спуск: места снова назовутся, а подсказки помнит `seen`.
    pub fn restart(&mut self) {
        let mut news = std::mem::take(&mut self.news);
        news.clear();
        news.reserve(8);
        *self = Self { pad: self.pad, news, ..Self::default() };
    }

    /// Вызывать только во время езды. `seen` хранится в настройках; возвращает true, если он изменился.
    pub fn ride(&mut self, dt: f32, info: &RideInfo, landmarks: &[Landmark], seen: &mut u16) -> bool {
        self.pad = info.pad;
        self.ride_time += dt;
        self.since_hint += dt;
        self.stuck = if info.speed < 0.7 && !info.airborne { self.stuck + dt } else { 0.0 };
        self.jumped |= info.airborne && info.jumping;
        let k = 1.0 - (-dt / 0.35).exp();
        self.threat.level += (info.threat.level - self.threat.level) * k;
        if info.threat.level > 0.0 {
            self.threat.side += (info.threat.side - self.threat.side) * k;
            self.threat.snow = info.threat.snow;
        }

        if self.place.is_none()
            && let Some(l) = landmarks.iter().find(|l| l.pos.distance_squared(info.pos) < l.radius * l.radius)
            && self.last_place != Some(l.name)
            // Вершина названа как сама игра, а её название только что было на экране.
            && l.name != crate::layout::GAME
        {
            (self.place, self.last_place) = (Some((l.name, 0.0)), Some(l.name));
        }

        if let Some((h, t)) = self.hint {
            let done = match h {
                Hint::Steer => info.steering,
                Hint::Jump => info.jumping,
                Hint::Grab => info.grabbing,
                Hint::Flip => info.airborne && info.pitching,
                Hint::Roll => info.airborne && info.rolling,
                Hint::Spin => info.airborne && info.steering,
                Hint::Balance => !info.grinding && t > 3.0,
                Hint::Look => info.looking,
                Hint::Return => info.speed > 3.0,
                Hint::Photo => false,
            };
            if self.leaving == 0.0 && (t > HINT_MAX || (done && t > HINT_MIN)) {
                self.leaving = t;
            }
            return false;
        }
        // Фраза уровня важнее урока, а во время погони не учат.
        if self.told.is_some() || self.tell_next.is_some() || info.threat.level > NOTICE {
            return false;
        }
        let quiet = self.since_hint > 4.0;
        let next = Hint::ALL.into_iter().filter(|h| *seen & h.bit() == 0 && (info.lessons || !h.lesson()) && (info.barrels || *h != Hint::Roll)).find(|h| match h {
            Hint::Steer => self.ride_time > 1.2,
            Hint::Jump => quiet && self.ride_time > 9.0 && info.speed > 7.0 && !info.airborne,
            Hint::Flip | Hint::Grab | Hint::Roll | Hint::Spin => quiet && self.jumped && !info.airborne && !info.tumbling,
            Hint::Balance => info.grinding,
            Hint::Look => quiet && self.ride_time > 40.0 && !info.airborne,
            Hint::Return => self.stuck > 5.0 && self.ride_time > 8.0,
            Hint::Photo => false,
        });
        if let Some(h) = next {
            *seen |= h.bit();
            self.show(h);
            return true;
        }
        false
    }
    pub fn show(&mut self, h: Hint) {
        (self.hint, self.leaving, self.since_hint, self.jumped) = (Some((h, 0.0)), 0.0, 0.0, false);
    }
    pub fn hide_hint(&mut self) {
        if let Some((_, t)) = self.hint
            && self.leaving == 0.0
        {
            self.leaving = t.max(0.01);
        }
    }
    pub fn say(&mut self, text: &'static str) {
        self.toast = Some((text, 0.0));
    }
    /// Фраза уровня. Подсказка по управлению уступает ей место.
    pub fn tell(&mut self, text: &'static str) {
        self.tell_next = Some(text);
        self.hide_hint();
        if let Some((s, t)) = &mut self.told {
            *t = t.max(reading(s) - 0.6);
        }
    }
    /// Трюк или выполненная цель.
    pub fn news(&mut self, text: Line, goal: bool) {
        if self.news.len() < 8 {
            self.news.push(News { text, goal });
        }
    }
    pub fn light(&mut self, count: u8) {
        (self.lights, self.lights_for, self.lights_pop) = (count, 2.2, 1.0);
    }

    /// Двигает времена надписей; вызывать каждый кадр, кроме паузы.
    pub fn update(&mut self, dt: f32) {
        if let Some((h, t)) = &mut self.hint {
            *t += dt;
            if self.leaving == 0.0 && *h == Hint::Photo && *t > HINT_MAX {
                self.leaving = *t;
            }
            if self.leaving > 0.0 && *t > self.leaving + FADE {
                (self.hint, self.leaving, self.since_hint) = (None, 0.0, 0.0);
            }
        }
        let tick = |slot: &mut Option<(&'static str, f32)>, life: f32| {
            if let Some((_, t)) = slot {
                *t += dt;
                if *t > life {
                    *slot = None;
                }
            }
        };
        tick(&mut self.place, 5.4);
        tick(&mut self.toast, 3.0);
        let life = self.told.map_or(0.0, |t| reading(t.0));
        tick(&mut self.told, life);
        if self.told.is_none() && self.hint.is_none() && self.toast.is_none() {
            self.told = self.tell_next.take().map(|t| (t, 0.0));
        }

        if !self.news.is_empty() {
            self.news_age += dt;
            if self.news_age > self.news_life() {
                self.news.remove(0);
                self.news_age = 0.0;
            }
        }
        self.lights_for -= dt;
        self.lights_seen = (self.lights_seen + if self.lights_for > 0.0 { dt / 0.18 } else { -dt / 0.9 }).clamp(0.0, 1.0);
        self.lights_pop *= (-dt * 5.0).exp();
        self.breath += dt * (0.8 + 1.4 * self.threat.level);
    }
    /// Если новостей несколько, каждая короче.
    fn news_life(&self) -> f32 {
        if self.news.len() > 1 { 1.5 } else { 2.8 }
    }

    pub fn hint(&self) -> Option<(Hint, f32)> {
        self.hint.map(|(h, t)| (h, window(t, FADE, if self.leaving > 0.0 { self.leaving - FADE } else { 1e9 }, FADE).clamp(0.0, 1.0)))
    }
    pub fn place(&self) -> Option<(&'static str, f32)> {
        self.place.map(|(n, t)| (n, window(t, 1.1, 2.9, 1.4)))
    }
    pub fn toast(&self) -> Option<(&'static str, f32)> {
        self.toast.map(|(n, t)| (n, window(t, 0.2, 2.2, 0.6)))
    }
    pub fn told(&self) -> Option<(&'static str, f32)> {
        self.told.map(|(n, t)| (n, window(t, 0.3, reading(n) - 0.8, 0.5)))
    }
    pub fn latest(&self) -> Option<(&News, f32)> {
        self.news.first().map(|n| (n, window(self.news_age, 0.16, self.news_life() - 0.66, 0.5)))
    }
    /// Собрано, видимость, вспышка.
    pub fn lights(&self) -> Option<(u8, f32, f32)> {
        (self.lights_seen > 0.0).then_some((self.lights, smooth(self.lights_seen), self.lights_pop))
    }
    /// Погоня: сила 0..1 после порога, сторона, снег ли это, и ход дыхания.
    pub fn threat(&self) -> Option<(f32, f32, bool, f32)> {
        let k = smooth((self.threat.level - NOTICE) / (1.0 - NOTICE));
        (k > 0.004).then_some((k, self.threat.side, self.threat.snow, self.breath))
    }
    pub fn busy(&self) -> bool {
        self.hint.is_some() || self.place.is_some() || self.toast.is_some() || self.told.is_some() || !self.news.is_empty() || self.lights_seen > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(h: &mut Hud, secs: f32, info: RideInfo, l: &[Landmark], seen: &mut u16) {
        for _ in 0..(secs * 60.0) as i32 {
            h.ride(1.0 / 60.0, &info, l, seen);
            h.update(1.0 / 60.0);
        }
    }

    #[test]
    fn hints_come_once_and_leave_when_done() {
        let (mut h, mut seen) = (Hud::default(), 0);
        let still = RideInfo { speed: 10.0, lessons: true, ..Default::default() };
        run(&mut h, 2.0, still, &[], &mut seen);
        assert_eq!(h.hint().unwrap().0, Hint::Steer);
        run(&mut h, 2.0, RideInfo { steering: true, ..still }, &[], &mut seen);
        assert!(h.hint().is_none(), "повернул, подсказка ушла");
        run(&mut h, 6.0, still, &[], &mut seen);
        assert_eq!(h.hint().unwrap().0, Hint::Jump);
        run(&mut h, 60.0, RideInfo { looking: true, ..still }, &[], &mut seen);
        let mut again = Hud::default();
        run(&mut again, 8.0, still, &[], &mut seen);
        assert!(again.hint().is_none(), "увиденное не повторяется");
    }

    #[test]
    fn place_is_named_once() {
        let l = [Landmark { pos: Vec3::ZERO, radius: 30.0, name: "Тихая просека" }];
        let (mut h, mut seen) = (Hud::default(), u16::MAX);
        let here = RideInfo::default();
        run(&mut h, 2.0, here, &l, &mut seen);
        assert!(h.place().is_some_and(|p| p.0 == "Тихая просека" && p.1 > 0.9));
        run(&mut h, 20.0, here, &l, &mut seen);
        assert!(h.place().is_none());
    }

    #[test]
    fn tricks_are_taught_one_per_jump() {
        let (mut h, mut seen) = (Hud::default(), Hint::Steer.bit() | Hint::Jump.bit() | Hint::Look.bit());
        let ride = RideInfo { speed: 10.0, lessons: true, barrels: true, ..Default::default() };
        run(&mut h, 20.0, ride, &[], &mut seen);
        assert!(h.hint().is_none(), "пока не прыгал, про сальто рано");
        for want in [Hint::Flip, Hint::Grab, Hint::Roll, Hint::Spin] {
            run(&mut h, 0.5, RideInfo { airborne: true, jumping: true, ..ride }, &[], &mut seen);
            assert!(h.hint().is_none(), "в полёте не до чтения");
            run(&mut h, 0.5, ride, &[], &mut seen);
            assert_eq!(h.hint().map(|h| h.0), Some(want));
            run(&mut h, 20.0, ride, &[], &mut seen);
            assert!(h.hint().is_none());
        }
        let mut seen = 0;
        let mut h = Hud::default();
        run(&mut h, 30.0, RideInfo { lessons: false, ..ride }, &[], &mut seen);
        assert!(h.hint().is_none(), "на трудных уровнях уроков нет");
        run(&mut h, 1.0, RideInfo { lessons: false, grinding: true, ..ride }, &[], &mut seen);
        assert_eq!(h.hint().map(|h| h.0), Some(Hint::Balance), "кроме первых перил");
    }

    #[test]
    fn level_phrase_takes_the_line() {
        let (mut h, mut seen) = (Hud::default(), 0);
        let ride = RideInfo { speed: 10.0, lessons: true, ..Default::default() };
        run(&mut h, 2.0, ride, &[], &mut seen);
        assert!(h.hint().is_some());
        h.tell("Медведь!");
        run(&mut h, 1.0, ride, &[], &mut seen);
        assert!(h.hint().is_none() && h.told().is_some_and(|t| t.0 == "Медведь!" && t.1 > 0.9));
        run(&mut h, 3.0, ride, &[], &mut seen);
        assert!(h.told().is_none());
    }

    #[test]
    fn news_wait_in_line_and_lights_melt() {
        let mut h = Hud::default();
        h.news("Бочка".into(), false);
        h.news("Сделать сальто или бочку".into(), true);
        (0..60).for_each(|_| h.update(1.0 / 60.0));
        assert!(h.latest().is_some_and(|n| !n.0.goal));
        (0..60).for_each(|_| h.update(1.0 / 60.0));
        assert!(h.latest().is_some_and(|n| n.0.goal));
        (0..200).for_each(|_| h.update(1.0 / 60.0));
        assert!(h.latest().is_none());
        h.light(3);
        h.update(0.2);
        assert!(h.lights().is_some_and(|l| l.0 == 3 && l.1 > 0.9));
        (0..240).for_each(|_| h.update(1.0 / 60.0));
        assert!(h.lights().is_none() && !h.busy());
    }

    #[test]
    fn chase_is_felt_only_when_close() {
        let (mut h, mut seen) = (Hud::default(), 0);
        let near = |level| RideInfo { speed: 10.0, threat: Threat { level, side: 0.6, snow: false }, ..Default::default() };
        run(&mut h, 3.0, near(0.28), &[], &mut seen);
        assert!(h.threat().is_none());
        run(&mut h, 3.0, near(0.9), &[], &mut seen);
        assert!(h.threat().is_some_and(|t| t.0 > 0.6 && t.1 > 0.5));
        run(&mut h, 3.0, near(0.0), &[], &mut seen);
        assert!(h.threat().is_none());
    }
}
