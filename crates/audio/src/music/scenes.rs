//! Музыка истории: погоня, лавина, спасение, финиш.
//!
//! Погоня вступает и отпускает на границе такта, но отвечает сразу: первый удар и подъём томов слышны в ту же долю.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    /// Обычная езда.
    Calm,
    /// Медведь: минор, пульс баса, удвоенный хэт.
    Hunt,
    /// Лавина: шире, ниже, малый на третьей доле.
    Slide,
    /// Ушли от медведя: один долгий такт на выдохе.
    Exhale,
    /// Срыв в тишину, секунды.
    Hush(f32),
    /// Финиш, номер такта каденции.
    Coda(u8),
}

impl Music {
    /// Секунд до ближайшей доли; `div` дробит её: 0.5 это восьмые.
    pub fn grid(&self, div: f32) -> f32 {
        let step = (self.beat * div).max(0.05);
        let t = step - (self.len - self.left).rem_euclid(step);
        if t < 0.015 { t + step } else { t }
    }

    /// Снять всё, что должно прозвучать позже `t`, и начать там новую сцену.
    fn turn(&mut self, to: Scene, t: f32) {
        let mut i = 0;
        while i < self.count {
            if self.cues[i].wait >= t {
                self.count -= 1;
                self.cues[i] = self.cues[self.count];
            } else {
                i += 1;
            }
        }
        self.left = t;
        self.next = Some(to);
    }

    /// Погоня: сцена сменится с тактом, а пока глухой удар сразу и томы к сильной доле.
    fn alarm(&mut self, to: Scene) {
        let t = if self.left < 0.10 { self.grid(1.0) } else { self.left };
        self.turn(to, t);
        let first = self.grid(0.5).min(t);
        self.due(first, Inst::Kick, 0, 0.80, 1.0);
        self.due(first, Inst::Tom, 45, 0.50, 1.0);
        for (k, n) in [57u8, 53, 50, 45].into_iter().enumerate() {
            let at = t - (4 - k) as f32 * self.beat * 0.25;
            if at > first + 0.10 {
                self.due(at, Inst::Tom, n, 0.34 + 0.08 * k as f32, 1.0);
            }
        }
    }

    pub fn cue(&mut self, cue: link::Cue) {
        match cue {
            link::Cue::Caught => {
                self.band.damp();
                self.turn(Scene::Hush(if self.chaser == Some(Scene::Slide) { 2.8 } else { 1.7 }), 0.0);
            }
            link::Cue::Finish => self.turn(Scene::Coda(0), self.grid(1.0)),
            _ => {}
        }
    }

    /// Доска легла на перила: на лесопилке музыка мягко отвечает в ближайшую восьмую, каждый раз ступенью выше.
    pub fn touch(&mut self, on: bool) {
        if self.stage.info().theme != Theme::Mill || self.scene != Scene::Calm || self.riff.1 < 0.30 {
            return;
        }
        self.riff = (if self.riff.1 < 4.0 { self.riff.0 + 1 } else { 0 }, 0.0);
        let (t, ch) = (self.grid(0.5), self.now);
        let k = self.riff.0 as usize;
        let top = ch.v[k % 4] + 12;
        if !on {
            self.due(t, Inst::Kalimba, top, 0.34, self.beat);
            return;
        }
        for (i, n) in ch.v.into_iter().enumerate() {
            self.due(t + 0.010 * i as f32, Inst::Keys, n, 0.50, self.beat * 0.6);
        }
        self.due(t, Inst::Block, (k % 3) as u8, 0.55, 0.2);
        self.due(t, Inst::Kalimba, top, 0.50, self.beat);
    }

    /// Следит за игрой и решает, когда менять сцену.
    pub(super) fn watch(&mut self, c: &Controls) {
        self.riff.1 += DT;
        self.show = c.show;
        // Порог с запасом: угроза дрожит около нуля, музыка не должна.
        let edge = if self.chaser.is_some() { 0.06 } else { 0.13 };
        let who = if c.slide_threat > edge { Some(Scene::Slide) } else if c.bear && c.bear_threat > edge { Some(Scene::Hunt) } else { None };
        self.calm_for = if who.is_some() { 0.0 } else { self.calm_for + DT };
        if who.is_some() {
            self.chaser = who;
        } else if self.calm_for > 0.3 {
            self.chaser = None;
        }
        let threat = c.bear_threat.max(c.slide_threat);
        let heat = if self.chaser.is_some() { (0.08 + 0.72 * threat + 0.24 * step(7.0, 21.0, c.speed)).min(1.0) } else { 0.0 };
        self.heat += (heat - self.heat) * pole(0.7, DT);
        if c.level != self.stage {
            // Новый уровень: прежняя музыка договаривает долю и уступает.
            self.stage = c.level;
            (self.theme, self.chaser) = (usize::MAX, None);
            self.turn(Scene::Calm, self.grid(1.0).min(self.left.max(0.0)));
            return;
        }
        if self.next.is_some() {
            return;
        }
        match (self.scene, self.chaser) {
            (Scene::Calm | Scene::Exhale, Some(s)) => self.alarm(s),
            (Scene::Hunt, Some(Scene::Slide)) => self.alarm(Scene::Slide),
            (Scene::Hunt, None) => self.turn(Scene::Exhale, self.left.max(0.0)),
            (Scene::Slide, None) => {
                // Лавина осталась позади: музыка обрывается на полуслове, слышно только зал.
                self.band.damp();
                self.turn(Scene::Hush(2.2), 0.0);
            }
            _ => {}
        }
    }

    /// Такт истории. `false`: играть обычный такт темы.
    pub(super) fn staged(&mut self) -> bool {
        if let Some(s) = self.next.take() {
            // Пока стояла тишина, погоня могла начаться заново.
            self.scene = match (s, self.chaser) {
                (Scene::Calm, Some(chase)) => chase,
                _ => s,
            };
            let theme = match self.scene {
                Scene::Hunt => Some(HUNT),
                Scene::Slide => Some(SLIDE),
                Scene::Calm => {
                    // Своя тема уровня: возврат всегда через вступление без барабанов.
                    self.theme = usize::MAX;
                    Some(self.wanted(self.tod))
                }
                _ => None,
            };
            if let Some(t) = theme {
                self.theme = t;
                (self.pass, self.bar) = (0, 0);
                self.plan();
            }
        }
        match self.scene {
            Scene::Calm => return false,
            Scene::Hunt | Scene::Slide => {
                if self.bar >= THEMES[self.theme].sections[self.plan.section].chords.len() {
                    self.bar = 0;
                    self.pass += 1;
                    self.plan();
                }
                self.measure();
            }
            Scene::Hush(len) => {
                self.left += len;
                (self.beat, self.len) = (len, len);
                self.next = Some(Scene::Calm);
            }
            Scene::Exhale => {
                self.theme = usize::MAX;
                self.theme = self.wanted(self.tod);
                let th = &THEMES[self.theme];
                let ch = th.sections[0].chords[0];
                let beat = 60.0 / (th.style.bpm * 0.92);
                (self.beat, self.len, self.now) = (beat, 4.0 * beat, ch);
                self.left += self.len;
                self.band.chord(&ch.v);
                self.play(0.0, 0.0, 4.0, Inst::Bass, ch.bass, 0.72, 3.6);
                self.play(0.0, 0.0, 4.0, Inst::Kick, 0, 0.60, 0.5);
                self.strum(0.0, Inst::Keys, ch, 0.56, 3.7);
                for (k, n) in ch.v.into_iter().enumerate() {
                    self.play(1.0 + 0.5 * k as f32, 12.0, 14.0, Inst::Box, n + 24, 0.34 - 0.03 * k as f32, 2.0);
                }
                self.next = Some(Scene::Calm);
            }
            Scene::Coda(k) => self.coda(k),
        }
        true
    }

    /// Каденция: три аккорда, над ними конец мотива приходит домой. В деревне перед ней мотив раскрывается целиком.
    fn coda(&mut self, k: u8) {
        let grand = self.stage.info().theme == Theme::Lanterns;
        if grand && k < 8 {
            if k == 0 {
                self.theme = FINALE;
                (self.pass, self.bar) = (0, 0);
                self.plan();
                (self.plan.kit, self.plan.phrase, self.plan.comp) = ([Kit::Full; 2], Some(0), [1, 4]);
            }
            self.measure();
            self.scene = Scene::Coda(k + 1);
            return;
        }
        let k = if grand { 2 } else { (k as usize).min(2) };
        let evening = matches!(self.theme, DUSK | MILL | SLIDE);
        let (ch, notes) = if evening { EVENING } else { HOME }[k];
        // К последнему аккорду время растягивается.
        let beat = [0.78, 0.86, 1.0][k];
        let len = beat * [2.0, 2.0, 7.0][k];
        (self.beat, self.len, self.now, self.bar) = (beat, len, ch, 0);
        self.left += len;
        self.band.chord(&ch.v);
        let hold = if k == 2 { 6.6 } else { 1.95 };
        self.play(0.0, 0.0, 4.0, Inst::Bass, ch.bass, 0.78, hold);
        self.play(0.0, 0.0, 4.0, Inst::Kick, 0, 0.62, 0.5);
        self.strum(0.0, Inst::Keys, ch, 0.58, hold);
        for &(at, dur, m) in notes {
            self.play(at, 20.0, 8.0, Inst::Piano, m, 0.60, dur);
            self.play(at, 24.0, 8.0, Inst::Box, if m < 77 { m + 12 } else { m }, 0.42, dur);
        }
        if k == 2 {
            for (i, v) in [1usize, 2, 3, 0, 1, 2].into_iter().enumerate() {
                let n = ch.v[v] + 12 + if i > 2 { 12 } else { 0 };
                self.play(1.5 + 0.5 * i as f32, 10.0, 14.0, if i > 2 { Inst::Box } else { Inst::Kalimba }, n, 0.42 - 0.04 * i as f32, 3.0);
            }
            self.next = Some(Scene::Calm);
        } else {
            self.scene = Scene::Coda(k as u8 + 1);
        }
    }

    /// Темы разной плотности уравнены по громкости: погоня берёт ритмом, а не уровнем.
    pub(super) fn trim(&self) -> f32 {
        match self.scene {
            Scene::Hunt | Scene::Slide => 0.64,
            _ => 0.86,
        }
    }
}
