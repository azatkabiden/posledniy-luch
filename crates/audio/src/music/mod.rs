//! Генеративная музыка: выбирает тему по времени суток, фразы и вариации по случаю, и играет живыми руками.
pub mod score;
pub mod voices;

use crate::dsp::*;
use crate::link::Controls;
use crate::reverb::Fdn;
use score::*;
use voices::*;

/// Сыгранная нота: по этому журналу проверяется гармония.
#[derive(Clone, Copy, Debug)]
pub struct Played {
    pub time: f64,
    pub inst: Inst,
    pub midi: u8,
    pub vel: f32,
    pub dur: f32,
    pub theme: u8,
    pub chord: Chord,
}
impl std::fmt::Debug for Chord {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}/{:?}", self.bass, self.v)
    }
}

#[derive(Clone, Copy)]
struct Cue {
    wait: f32,
    inst: Inst,
    midi: u8,
    vel: f32,
    dur: f32,
}

/// Чем занята текущая восьмитактовая (или четырёхтактовая) фраза.
#[derive(Clone, Copy, Default)]
struct Plan {
    section: usize,
    /// Номер фразы; `None` это пауза мелодии: слышны только аккорды и воздух.
    phrase: Option<usize>,
    /// Пропустить часть проходящих нот.
    thin: bool,
    /// Перенести хвост фразы на октаву.
    lift: bool,
    /// Ответ калимбы или шкатулки эхом.
    echo: bool,
    /// Форшлаги.
    grace: bool,
    /// Второй инструмент ведёт мелодию.
    lead: bool,
    /// Камерный проход: щётки молчат, аккомпанемент прозрачнее. Долгой езде нужны просветы.
    hush: bool,
}

pub struct Music {
    rng: Rng,
    band: Band,
    hall: Fdn,
    cues: [Cue; 128],
    count: usize,
    theme: usize,
    bar: usize,
    pass: usize,
    plan: Plan,
    last_phrase: [usize; 2],
    rested: bool,
    /// Секунд до следующего такта.
    left: f32,
    tempo: Drift,
    tod: f32,
    speed: f32,
    flight: f32,
    beats: u32,
    tape: [Delay; 2],
    wow: [f32; 2],
    wow_at: f32,
    warm: [[Lp1; 2]; 2],
    dust: (Pink, Svf, f32, f32),
    vintage: Glide,
    muffle: Glide,
    lp: [Svf; 2],
    level: Glide,
    /// В этом блоке начался такт на тоническом аккорде.
    pub tonic: bool,
    pub clock: f64,
    /// Журнал для офлайн-проверки; в игре он пуст и память не трогает.
    pub log: Vec<Played>,
}

impl Music {
    pub fn new(seed: u32) -> Self {
        Self {
            rng: Rng::new(seed),
            band: Band::new(),
            hall: Fdn::new(1.12),
            cues: [Cue { wait: 0.0, inst: Inst::Piano, midi: 0, vel: 0.0, dur: 0.0 }; 128],
            count: 0,
            theme: usize::MAX,
            bar: 0,
            pass: 0,
            plan: Plan::default(),
            last_phrase: [usize::MAX; 2],
            rested: true,
            left: 1.2,
            tempo: Drift::new(seed + 1, 0.08),
            tod: 0.0,
            speed: 0.0,
            flight: 0.0,
            beats: 0,
            tape: [Delay::new(1024), Delay::new(1024)],
            wow: [0.0; 2],
            wow_at: 60.0,
            warm: [[Lp1::hz(9000.0); 2]; 2],
            dust: (Pink::default(), Svf::new(1700.0, 1.2), 0.0, 0.0),
            vintage: Glide::new(0.0, 3.0, 3.0),
            muffle: Glide::new(18_000.0, 0.7, 0.28),
            lp: [Svf::new(18_000.0, 0.6); 2],
            level: Glide::new(0.0, 0.5, 0.3),
            tonic: false,
            clock: 0.0,
            log: Vec::new(),
        }
    }

    /// Тема по времени суток, с запасом на границах: туда-обратно темы не дёргаются.
    fn wanted(&self, tod: f32) -> usize {
        const EDGE: [f32; 3] = [0.22, 0.47, 0.64];
        let raw = |t: f32| EDGE.iter().filter(|e| t >= **e).count();
        if self.theme > 3 || raw(tod - 0.012) > self.theme || raw(tod + 0.012) < self.theme { raw(tod) } else { self.theme }
    }

    fn cue(&mut self, wait: f32, inst: Inst, midi: u8, vel: f32, dur: f32) {
        if self.count < self.cues.len() {
            self.cues[self.count] = Cue { wait: wait.max(0.0), inst, midi, vel: vel.clamp(0.02, 1.0), dur: dur.max(0.04) };
            self.count += 1;
        }
    }

    fn plan(&mut self, first: bool) {
        // Форма A A' B A'': припев приходит, когда к теме привыкли.
        let section = if self.pass % 4 == 2 { 1 } else { 0 };
        let n = THEMES[self.theme].sections[section].phrases.len();
        let rest = match self.theme {
            RIDGE => 0.34,
            LANTERNS => 0.14,
            _ => 0.24,
        };
        let phrase = if first || (!self.rested && self.rng.chance(rest)) {
            None
        } else {
            let mut p = (self.rng.unit() * n as f32) as usize % n;
            if p == self.last_phrase[section] {
                p = (p + 1) % n;
            }
            self.last_phrase[section] = p;
            Some(p)
        };
        self.rested = phrase.is_none();
        let r = &mut self.rng;
        self.plan = Plan {
            section, phrase, thin: r.chance(0.35), lift: r.chance(0.22), echo: r.chance(0.40), grace: r.chance(0.35), hush: self.pass > 0 && r.chance(0.28),
            lead: match self.theme {
                RIDGE => false,
                GLADE => r.chance(0.65),
                DUSK => r.chance(0.25),
                _ => r.chance(0.30),
            },
        };
    }

    /// Сочинить следующий такт.
    fn compose(&mut self) {
        let want = self.wanted(self.tod);
        let th = &THEMES[self.theme.min(3)];
        if self.theme > 3 || (want != self.theme && self.bar % 2 == 0) {
            // Темы сцепляются на границе такта: прежние ноты дозвучат поверх общего тона, мелодия даёт фразу тишины.
            let quick = self.theme <= 3;
            self.theme = want;
            (self.bar, self.pass) = (0, 0);
            self.plan(true);
            // Перед лесом и деревней ждать целую фразу незачем: мелодия входит с половины.
            if quick && want != RIDGE {
                self.bar = THEMES[want].sections[0].chords.len() / 2;
            }
        } else if self.bar >= th.sections[self.plan.section].chords.len() {
            self.bar = 0;
            self.pass += 1;
            self.plan(false);
        }
        let th = &THEMES[self.theme];
        let sec = &th.sections[self.plan.section];
        let (bar, bars) = (self.bar, sec.chords.len());
        let ch = sec.chords[bar.min(bars - 1)];
        let next = sec.chords[(bar + 1) % bars];
        self.tonic = matches!(ch.bass, 41 | 45) && ch.v.contains(&60) && ch.v.contains(&64);
        // Рубато: темп дышит, а к концу фразы чуть оседает.
        let ease = if bar + 1 == bars { [0.955, 0.985, 0.97, 0.975][self.theme] } else { 1.0 };
        let bpm = th.bpm * (1.0 + 0.018 * self.tempo.advance(0.31)) * ease;
        let beat = 60.0 / bpm;
        let len = th.beats as f32 * beat;
        self.left += len;
        self.band.chord(&ch.v);

        let arc = 0.88 + 0.16 * (std::f32::consts::PI * (bar as f32 + 0.5) / bars as f32).sin();
        // Новая тема входит вполголоса и разворачивается за свою первую фразу.
        let enter = if self.pass == 0 { lerp(0.55, 1.0, (bar as f32 + 1.0) / bars as f32) } else { 1.0 };
        let arc = arc * enter;
        let ride = step(3.0, 15.0, self.speed) * enter * enter;
        match self.theme {
            RIDGE => self.accompany_ridge(ch, beat, len, arc),
            GLADE => self.accompany_glade(ch, beat, len, arc, ride),
            DUSK => self.accompany_dusk(ch, beat, len, arc, ride),
            _ => self.accompany_waltz(ch, next, bar, beat, arc),
        }
        if let Some(p) = self.plan.phrase {
            self.melody(sec.phrases[p][bar], ch, bar, bars, th.beats, beat, arc);
        }
        self.bar += 1;
    }

    /// Живая рука: чуть раньше, чуть позже.
    fn loose(&mut self, t: f32, ms: f32) -> f32 {
        t + 0.012 + self.rng.human() * ms * 0.001
    }

    fn melody(&mut self, notes: &[Note], ch: Chord, bar: usize, bars: usize, beats: usize, beat: f32, arc: f32) {
        let p = self.plan;
        let (lead, soft) = match self.theme {
            _ if !p.lead => (Inst::Piano, 0.50),
            GLADE => (Inst::Kalimba, 0.66),
            LANTERNS => (Inst::Box, 0.60),
            _ => (Inst::Kalimba, 0.55),
        };
        let lay = if self.theme == LANTERNS { 0.035 } else { 0.0 };
        for (i, &(at, dur, midi)) in notes.iter().enumerate() {
            let strong = at.fract() == 0.0;
            if p.thin && dur <= 0.5 && self.rng.chance(0.45) {
                continue;
            }
            let mut m = midi;
            let up = p.lift && bar * 2 >= bars && midi <= 74;
            if up || lead == Inst::Box && midi < 72 {
                m += 12;
            }
            // Вторая доля вальса и слабые восьмые чуть оттянуты: мелодия поёт над ритмом.
            let t = self.loose(at * beat + lay * if strong { 0.5 } else { 1.0 }, if self.theme == RIDGE { 22.0 } else { 11.0 });
            let shape = if strong { 1.0 } else { 0.82 } + (m as f32 - 74.0) * 0.008;
            let vel = soft * arc * shape * (1.0 + 0.09 * self.rng.human());
            let ring = if self.theme == RIDGE { dur * beat + 1.6 } else { dur * beat * 1.08 + 0.12 };
            self.cue(t, lead, m, vel, ring);
            if p.grace && dur >= 1.5 && strong && i > 0 && self.rng.chance(0.5) {
                let g = if ch.scale >> ((m - 2) % 12) & 1 == 1 { m - 2 } else { m - 1 };
                if ch.scale >> (g % 12) & 1 == 1 {
                    self.cue((t - 0.075).max(0.0), lead, g, vel * 0.45, 0.10);
                }
            }
            // Эхо: длинная нота откликается тихим звуком того же аккорда октавой выше.
            if p.echo && dur >= 2.0 && at + 1.5 <= beats as f32 && self.rng.chance(0.7) {
                let e = ch.v.iter().map(|n| n + 24).filter(|n| *n > m && (*n - m) % 12 != 1).min().unwrap_or(m + 12);
                let who = if self.theme == LANTERNS { Inst::Box } else { Inst::Kalimba };
                let w = self.loose((at + 1.0) * beat, 14.0);
                self.cue(w, who, m.min(84), vel * 0.42, beat);
                let w = self.loose((at + 1.5) * beat, 14.0);
                self.cue(w, who, e.min(91), vel * 0.34, beat * 1.5);
            }
        }
    }

    fn accompany_ridge(&mut self, ch: Chord, beat: f32, len: f32, arc: f32) {
        let t = self.loose(0.0, 14.0);
        self.cue(t, Inst::Piano, ch.bass, 0.36 * arc, len + 0.5);
        self.cue(t + 0.01, Inst::Bass, ch.bass, 0.40 * arc, len * 0.95);
        // Левая рука роняет звуки аккорда по одному, каждый раз в другом порядке.
        let order = [[0usize, 1, 2, 3], [0, 2, 1, 3], [1, 0, 3, 2], [0, 1, 3, 2]][(self.rng.bits() & 3) as usize];
        let sparse = self.plan.phrase.is_some();
        for (k, i) in order.into_iter().enumerate() {
            if self.rng.chance(if sparse { 0.35 } else { 0.15 }) {
                continue;
            }
            let t = self.loose((0.5 + k as f32 * 0.5) * beat, 26.0);
            self.cue(t, Inst::Piano, ch.v[i], (0.30 - 0.02 * k as f32) * arc, len - t + 0.4);
        }
        if !sparse && self.rng.chance(0.5) {
            // Отблеск высоко в небе.
            let n = ch.v[1 + (self.rng.bits() & 1) as usize] + 24;
            let t = self.loose(2.5 * beat, 40.0);
            self.cue(t, Inst::Piano, n, 0.24, len);
        }
    }

    fn accompany_glade(&mut self, ch: Chord, beat: f32, len: f32, arc: f32, ride: f32) {
        let t = self.loose(0.0, 8.0);
        self.cue(t, Inst::Bass, ch.bass, 0.52 * arc, len * 0.6);
        if self.rng.chance(0.35 + 0.45 * ride) {
            let fifth = if ch.bass < 43 { ch.bass + 7 } else { ch.bass - 5 };
            let n = if ch.scale >> (fifth % 12) & 1 == 1 { fifth } else { ch.bass };
            let t = self.loose(2.5 * beat, 10.0);
            self.cue(t, Inst::Bass, n, 0.38 * arc, beat * 1.2);
        }
        // Щипок: ломаный аккорд; чем быстрее едем, тем плотнее узор.
        let fig = [[0usize, 2, 1, 3, 2, 1, 3, 1], [0, 1, 2, 3, 1, 2, 3, 2], [0, 3, 2, 1, 3, 2, 1, 2]][self.pass % 3];
        for (k, i) in fig.into_iter().enumerate() {
            let strong = k % 2 == 0;
            if !strong && self.rng.chance(0.62 - 0.50 * ride) || strong && k > 0 && self.rng.chance(0.10) || k > 0 && self.plan.hush && self.rng.chance(0.45) {
                continue;
            }
            let n = if k == 0 { ch.v[0] } else { ch.v[i] };
            let swing = if strong { 0.0 } else { 0.03 };
            let t = self.loose((k as f32 * 0.5 + swing) * beat, 9.0);
            let v = if k == 0 { 0.62 } else if strong { 0.52 } else { 0.42 };
            self.cue(t, Inst::Pluck, n, v * arc, beat * 2.0);
        }
        for (at, v) in [(0.0, 0.8), (1.5, 0.38), (2.0, 0.6)] {
            if at != 1.5 || self.rng.chance(ride) {
                let t = self.loose(at * beat, 5.0);
                self.cue(t, Inst::Pulse, 0, v, 1.0);
            }
        }
        if ride > 0.4 && !self.plan.hush {
            for at in [1.0, 3.0] {
                let t = self.loose(at * beat, 8.0);
                self.cue(t, Inst::Tap, 0, 0.5 * ride, 0.16);
            }
        }
    }

    fn accompany_dusk(&mut self, ch: Chord, beat: f32, len: f32, arc: f32, ride: f32) {
        let t = self.loose(0.0, 10.0);
        self.cue(t, Inst::Bass, ch.bass, 0.52 * arc, len * 0.9);
        // Электропиано берёт аккорд мягким перекатом.
        for (k, n) in ch.v.into_iter().enumerate() {
            let t = self.loose(0.02 + k as f32 * 0.028, 6.0);
            self.cue(t, Inst::Keys, n, 0.55 * arc, len * 0.92);
        }
        if self.rng.chance(0.55) {
            for k in [1usize, 2, 3] {
                let t = self.loose(2.5 * beat + k as f32 * 0.022, 6.0);
                self.cue(t, Inst::Keys, ch.v[k], 0.34 * arc, beat * 1.3);
            }
        }
        for (k, i) in [(1.0, 1usize), (1.5, 2), (2.5, 3), (3.0, 2), (3.5, 1)] {
            if self.rng.chance(0.35 + 0.35 * ride) {
                let t = self.loose(k * beat, 11.0);
                self.cue(t, Inst::Pluck, ch.v[i], 0.42 * arc, beat * 2.0);
            }
        }
        for (at, v) in [(0.0, 0.75), (2.0, 0.42)] {
            let t = self.loose(at * beat, 6.0);
            self.cue(t, Inst::Pulse, 0, v, 1.0);
        }
        let t = self.loose(beat, 9.0);
        self.cue(t, Inst::Swish, 0, 0.35, beat * 1.4);
        let t = self.loose(3.0 * beat, 9.0);
        self.cue(t, Inst::Tap, 0, 0.45, 0.18);
    }

    fn accompany_waltz(&mut self, ch: Chord, next: Chord, bar: usize, beat: f32, arc: f32) {
        let t = self.loose(0.0, 7.0);
        self.cue(t, Inst::Bass, ch.bass, 0.68 * arc, beat * if bar % 2 == 0 { 2.6 } else { 1.8 });
        // Контрабас ведёт к следующему аккорду: подход снизу или сверху по ладу.
        if bar % 2 == 1 && self.rng.chance(0.6) {
            let up = next.bass > ch.bass;
            let near = |d: i32| (next.bass as i32 + if up { -d } else { d }) as u8;
            let n = if ch.scale >> (near(2) % 12) & 1 == 1 { near(2) } else { near(1) };
            if ch.scale >> (n % 12) & 1 == 1 {
                let t = self.loose(2.0 * beat, 8.0);
                self.cue(t, Inst::Bass, n, 0.46 * arc, beat * 0.9);
            }
        }
        // Аккорды на вторую и третью доли; третья легче и иногда молчит.
        for (b, v, p) in [(1.0, 0.56, 0.94), (2.0, 0.42, 0.70)] {
            if !self.rng.chance(p) || b == 2.0 && self.plan.hush {
                continue;
            }
            for (k, n) in ch.v.into_iter().enumerate() {
                let t = self.loose((b + 0.03) * beat + k as f32 * 0.009, 5.0);
                let v = v * arc * (1.0 + 0.06 * self.rng.human());
                let hold = if self.plan.hush { 1.85 } else if b == 1.0 { 0.95 } else { 0.8 };
                self.cue(t, Inst::Keys, n, v, beat * hold);
            }
        }
        // Вторая рука пианино поддерживает паузу мелодии.
        if self.plan.phrase.is_none() || self.rng.chance(0.18) {
            for (k, i) in [(0.0, 0usize), (0.5, 1), (1.0, 2), (1.5, 3), (2.0, 2)] {
                if self.rng.chance(0.72) {
                    let t = self.loose(k * beat, 12.0);
                    self.cue(t, Inst::Piano, ch.v[i], 0.30 * arc, beat * 2.0);
                }
            }
        }
        if self.plan.hush {
            return;
        }
        if self.rng.chance(0.86) {
            let (t, v, long) = (self.loose(0.0, 9.0), self.rng.range(0.38, 0.62), self.rng.range(1.4, 1.95));
            self.cue(t, Inst::Swish, 0, v, beat * long);
        }
        for (b, v) in [(1.0, 0.55), (2.0, 0.42)] {
            let t = self.loose((b + 0.02) * beat, 7.0);
            self.cue(t, Inst::Tap, 0, v, 0.17);
        }
        if bar % 4 == 3 {
            let t = self.loose(2.55 * beat, 8.0);
            self.cue(t, Inst::Tap, 0, 0.30, 0.13);
        }
    }

    /// Аранжировка плавно перетекает вместе с закатом.
    fn mix(&self) -> Mix {
        let t = self.tod;
        let zone = [1.0 - step(0.19, 0.27, t), step(0.19, 0.27, t) * (1.0 - step(0.44, 0.51, t)), step(0.44, 0.51, t) * (1.0 - step(0.61, 0.68, t)), step(0.61, 0.68, t)];
        let ride = step(4.0, 15.0, self.speed) * (1.0 - 0.8 * self.flight);
        let of = |v: [f32; 4]| v.iter().zip(zone).map(|(a, z)| a * z).sum::<f32>();
        Mix {
            pad: of([1.0, 0.62, 0.80, 0.62]),
            piano: of([1.0, 0.92, 0.95, 1.05]),
            pluck: of([0.6, 1.0, 0.72, 0.4]),
            kalimba: of([0.70, 0.95, 0.80, 0.85]),
            keys: of([0.4, 0.5, 0.72, 0.72]),
            bass: of([0.75, 0.85, 0.90, 1.0]),
            brush: of([0.0, 0.55, 0.60, 1.0]),
            pulse: of([0.0, 0.25 + 0.75 * ride, 0.35 + 0.45 * ride, 0.0]),
            pad_cut: of([880.0, 900.0, 760.0, 700.0]) * (1.0 + 0.35 * self.flight),
        }
    }

    pub fn run(&mut self, c: &Controls, paused: bool, out: [&mut Buf; 2]) {
        self.tod = c.tod;
        self.speed += (c.speed - self.speed) * pole(1.5, DT);
        self.flight += (step(0.4, 2.0, c.height) - self.flight) * pole(0.35, DT);
        self.tonic = false;
        self.left -= DT;
        if self.left <= 0.0 {
            self.compose();
            self.beats += 1;
        }
        let mut i = 0;
        while i < self.count {
            let q = &mut self.cues[i];
            q.wait -= DT;
            if q.wait > 0.0 {
                i += 1;
                continue;
            }
            let q = *q;
            self.count -= 1;
            self.cues[i] = self.cues[self.count];
            self.band.note(q.inst, q.midi, q.vel, q.dur);
            if self.log.len() < self.log.capacity() {
                let sec = &THEMES[self.theme.min(3)].sections[self.plan.section];
                let chord = sec.chords[self.bar.saturating_sub(1).min(sec.chords.len() - 1)];
                self.log.push(Played { time: self.clock, inst: q.inst, midi: q.midi, vel: q.vel, dur: q.dur, theme: self.theme as u8, chord });
            }
        }
        self.clock += DT as f64;

        let (mut l, mut r, mut sl, mut sr) = ([0.0; BLOCK], [0.0; BLOCK], [0.0; BLOCK], [0.0; BLOCK]);
        let mix = self.mix();
        self.band.run(&mix, &mut l, &mut r, &mut sl, &mut sr);
        let village = step(0.60, 0.70, self.tod);
        self.hall.set(lerp(3.4, 2.1, village), lerp(2600.0, 3200.0, village));
        self.hall.run([&sl, &sr], [&mut l, &mut r], Ramp::line(0.62, 0.62));

        // Лента: медленный «вау», быстрый «флаттер», лёгкое насыщение и пыль пластинки, сильнее всего в деревне.
        let vin = self.vintage.to(0.18 + 0.82 * village);
        let v = vin.end();
        self.wow[0] = (self.wow[0] + 0.53 * DT).fract();
        self.wow[1] = (self.wow[1] + 6.3 * DT).fract();
        let at = 60.0 + v * (34.0 * sin_turn(self.wow[0]) + 0.55 * sin_turn(self.wow[1]));
        let tape = Ramp::line(self.wow_at, at);
        self.wow_at = at;
        let top = lerp(11_000.0, 5200.0, v);
        for w in &mut self.warm {
            w[0].set(top);
            w[1].set(top * 1.6);
        }
        // Пауза и падение в снег накрывают музыку, как подушкой.
        let cut = self.muffle.to(if paused { 620.0 } else if c.tumble > 0.5 { 1500.0 } else { 18_000.0 }).end();
        for f in &mut self.lp {
            f.set(cut, 0.6);
        }
        // У костра, когда ехать уже некуда, музыка отступает и даёт послушать вечер.
        let hearth = 1.0 + village * (0.14 - 0.18 * (1.0 - step(0.3, 4.0, self.speed)));
        let level = self.level.to(if paused { 0.50 } else { hearth });
        let [ol, or] = out;
        for i in 0..BLOCK {
            let w = self.rng.white();
            if self.rng.unit() < 5.0 / SR {
                self.dust.2 = self.rng.unit().powi(3) * 0.8;
            }
            self.dust.2 *= 0.985;
            let dust = (self.dust.0.tick(w) * 0.0010 + self.dust.1.bp(w * self.dust.2) * 0.028) * (vin.at(i) - 0.18).max(0.0);
            for (n, x) in [l[i], r[i]].into_iter().enumerate() {
                self.tape[n].push(x);
                let x = self.tape[n].frac(tape.at(i));
                // Чётная гармоника с лампы, постоянная составляющая уйдёт на мастере.
                let x = soft((x + 0.10 * x * x) * 2.6) + dust;
                let x = self.warm[n][0].lp(x);
                let x = self.warm[n][1].lp(x);
                let y = self.lp[n].lp(x) * level.at(i);
                if n == 0 {
                    ol[i] += y;
                } else {
                    or[i] += y;
                }
            }
        }
    }
}
