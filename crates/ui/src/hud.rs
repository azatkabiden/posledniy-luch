//! Тихие надписи поверх спуска: подсказки управления, названия мест, короткие сообщения.
//! Каждая подсказка появляется один раз за всю жизнь настроек, в тот момент, когда может пригодиться.
use core3d::{glam::Vec3, scene::Landmark};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Hint {
    Steer,
    Jump,
    Grab,
    Look,
    Return,
    Photo,
}

pub enum Seg {
    Key(&'static str),
    Text(&'static str),
}
use Seg::{Key, Text};

impl Hint {
    pub const ALL: [Self; 6] = [Self::Steer, Self::Jump, Self::Grab, Self::Look, Self::Return, Self::Photo];
    fn bit(self) -> u8 {
        1 << self as u8
    }
    pub fn segments(self, pad: bool) -> &'static [Seg] {
        match (self, pad) {
            (Hint::Steer, false) => &[Key("←"), Key("→"), Text("поворачивайте")],
            (Hint::Steer, true) => &[Text("Поворачивайте левым стиком")],
            (Hint::Jump, false) => &[Key("Пробел"), Text("удержите и отпустите: прыжок")],
            (Hint::Jump, true) => &[Key("A"), Text("удержите и отпустите: прыжок")],
            (Hint::Grab, false) => &[Key("Shift"), Text("в полёте: взяться за доску")],
            (Hint::Grab, true) => &[Key("X"), Text("в полёте: взяться за доску")],
            (Hint::Look, false) => &[Key("Мышь"), Text("оглядеться")],
            (Hint::Look, true) => &[Text("Оглядеться можно правым стиком")],
            (Hint::Return, false) => &[Key("R"), Text("вернуться на маршрут")],
            (Hint::Return, true) => &[Key("Y"), Text("вернуться на маршрут")],
            (Hint::Photo, false) => &[Key("Мышь"), Text("обзор"), Key("W A S D"), Text("полёт"), Key("Пробел"), Text("снимок"), Key("Esc"), Text("назад")],
            (Hint::Photo, true) => &[Text("Стики: полёт и обзор"), Key("A"), Text("снимок"), Key("B"), Text("назад")],
        }
    }
}

/// Что происходит на склоне: из этого выбирается подсходящая минута для подсказки.
#[derive(Clone, Copy, Debug, Default)]
pub struct RideInfo {
    pub pos: Vec3,
    pub speed: f32,
    pub airborne: bool,
    pub steering: bool,
    pub jumping: bool,
    pub grabbing: bool,
    pub looking: bool,
    pub tumbling: bool,
    /// Управляют геймпадом.
    pub pad: bool,
}

const HINT_MIN: f32 = 1.6;
const HINT_MAX: f32 = 7.0;
const FADE: f32 = 0.35;

#[derive(Default)]
pub struct Hud {
    hint: Option<(Hint, f32)>,
    /// Момент, когда подсказка начала таять.
    leaving: f32,
    since_hint: f32,
    ride_time: f32,
    stuck: f32,
    jumped: bool,
    pub pad: bool,
    place: Option<(&'static str, f32)>,
    last_place: Option<&'static str>,
    toast: Option<(&'static str, f32)>,
}

fn window(t: f32, rise: f32, hold: f32, fall: f32) -> f32 {
    let s = |x: f32| core3d::atmosphere::smooth(x);
    s(t / rise) * (1.0 - s((t - rise - hold) / fall))
}

impl Hud {
    /// Новый спуск: места снова назовутся, а подсказки помнит `seen`.
    pub fn restart(&mut self) {
        *self = Self { pad: self.pad, ..Self::default() };
    }

    /// Вызывать только во время езды. `seen` хранится в настройках; возвращает true, если он изменился.
    pub fn ride(&mut self, dt: f32, info: &RideInfo, landmarks: &[Landmark], seen: &mut u8) -> bool {
        self.pad = info.pad;
        self.ride_time += dt;
        self.since_hint += dt;
        self.stuck = if info.speed < 0.7 && !info.airborne { self.stuck + dt } else { 0.0 };
        self.jumped |= info.airborne && info.jumping;

        if self.place.is_none()
            && let Some(l) = landmarks.iter().find(|l| l.pos.distance_squared(info.pos) < l.radius * l.radius)
            && self.last_place != Some(l.name)
            // Вершина названа как сама игра, а её название только что было на экране.
            && l.name != crate::layout::heading(crate::Screen::Title)
        {
            (self.place, self.last_place) = (Some((l.name, 0.0)), Some(l.name));
        }

        if let Some((h, t)) = self.hint {
            let done = match h {
                Hint::Steer => info.steering,
                Hint::Jump => info.jumping,
                Hint::Grab => info.grabbing,
                Hint::Look => info.looking,
                Hint::Return => info.speed > 3.0,
                Hint::Photo => false,
            };
            if self.leaving == 0.0 && (t > HINT_MAX || (done && t > HINT_MIN)) {
                self.leaving = t;
            }
            return false;
        }
        let quiet = self.since_hint > 4.0;
        let next = Hint::ALL.into_iter().filter(|h| *seen & h.bit() == 0).find(|h| match h {
            Hint::Steer => self.ride_time > 1.2,
            Hint::Jump => quiet && self.ride_time > 9.0 && info.speed > 7.0 && !info.airborne,
            Hint::Grab => quiet && self.jumped && !info.airborne,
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
        (self.hint, self.leaving, self.since_hint) = (Some((h, 0.0)), 0.0, 0.0);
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
    pub fn busy(&self) -> bool {
        self.hint.is_some() || self.place.is_some() || self.toast.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(h: &mut Hud, secs: f32, info: RideInfo, l: &[Landmark], seen: &mut u8) {
        for _ in 0..(secs * 60.0) as i32 {
            h.ride(1.0 / 60.0, &info, l, seen);
            h.update(1.0 / 60.0);
        }
    }

    #[test]
    fn hints_come_once_and_leave_when_done() {
        let (mut h, mut seen) = (Hud::default(), 0);
        let still = RideInfo { speed: 10.0, ..Default::default() };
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
        let (mut h, mut seen) = (Hud::default(), 255);
        let here = RideInfo::default();
        run(&mut h, 2.0, here, &l, &mut seen);
        assert!(h.place().is_some_and(|p| p.0 == "Тихая просека" && p.1 > 0.9));
        run(&mut h, 20.0, here, &l, &mut seen);
        assert!(h.place().is_none());
    }
}
