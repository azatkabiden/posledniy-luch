//! Генеративный зимний lo-fi: выбирает тему по времени суток или уровню, собирает аранжировку восьмитактами
//! (вход, снятие и возврат барабанов, ответы, заполнения) и играет её ленивыми живыми руками.
//! Погони, спасение и финиш живут в `scenes`, рисунок отдельных партий в `parts`.
mod parts;
mod scenes;
pub mod score;
pub mod voices;

use core3d::level::{LevelId, Theme};

use crate::dsp::*;
use crate::link::{self, Controls};
use crate::reverb::Fdn;
use scenes::Scene;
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
struct Due {
    wait: f32,
    inst: Inst,
    midi: u8,
    vel: f32,
    dur: f32,
    ch: Chord,
}

/// Сколько барабанов играет.
#[derive(Clone, Copy, Default, PartialEq, PartialOrd, Debug)]
enum Kit {
    /// Только воздух, аккорды и шкатулка.
    #[default]
    Out,
    /// Бочка вполсилы и обод вместо малого.
    Soft,
    Full,
}

/// Чем занят текущий восьмитакт.
#[derive(Clone, Copy)]
struct Plan {
    section: usize,
    /// Номер фразы; `None` это пауза мелодии: слышны бит, аккорды и короткие ответы.
    phrase: Option<usize>,
    lead: Inst,
    /// Мелодию удваивает шкатулка.
    double: bool,
    /// Перенести хвост фразы на октаву.
    lift: bool,
    /// Барабаны до такта `enter` и начиная с него.
    kit: [Kit; 2],
    enter: usize,
    kick: usize,
    comp: [usize; 2],
    /// Аккорды берёт войлочное пианино вместо электро.
    felt: bool,
    fill: u32,
    /// Первые два такта темы без барабанов.
    intro: bool,
}

pub struct Music {
    rng: Rng,
    band: Band,
    hall: Fdn,
    cues: [Due; 160],
    count: usize,
    theme: usize,
    bar: usize,
    pass: usize,
    plan: Plan,
    last_phrase: [usize; 2],
    /// Секунд до следующего такта.
    left: f32,
    tempo: Drift,
    tod: f32,
    speed: f32,
    /// Уверенная езда 0..1: бит плотнее и светлее.
    ride: f32,
    /// Лента: медленная волна, дрожь и случайный увод.
    tape: [Delay; 2],
    wow: [f32; 2],
    sway: Drift,
    wow_at: f32,
    warm: [[Lp1; 2]; 2],
    /// Ленточное эхо на колокольчиках и щипке.
    echo: [Delay; 2],
    echo_lp: [Lp1; 2],
    echo_at: f32,
    dust: (Pink, Svf, f32, f32),
    muffle: Glide,
    lp: [Svf; 2],
    /// Барабаны идут через свой фильтр: в полёте он закрывается.
    skins: Glide,
    drum_lp: [Svf; 2],
    level: Glide,
    /// Уровень истории (`LevelId` числом), 0 свободный спуск.
    stage: LevelId,
    scene: Scene,
    next: Option<Scene>,
    /// Кто сейчас гонится и сколько секунд как отстал.
    chaser: Option<Scene>,
    calm_for: f32,
    /// Накал погони 0..1: близость и скорость.
    heat: f32,
    /// Доля и такт, с.
    beat: f32,
    len: f32,
    show: bool,
    /// Долгий полёт: музыка уходит вглубь и глохнет, остаётся ветер.
    hold: Glide,
    /// Открытое тихое место: музыка чуть отступает перед ветром и скольжением.
    open: Glide,
    riff: (u32, f32),
    /// Аккорд, который звучит сейчас.
    pub now: Chord,
    /// В этом блоке начался такт на тоническом аккорде.
    pub tonic: bool,
    pub clock: f64,
    /// Журнал для офлайн-проверки; в игре он пуст и память не трогает.
    pub log: Vec<Played>,
}

/// С какой секунды полёта музыка начинает уходить и когда уходит совсем. Прыжки на уровнях длятся до двух секунд.
const LONG: (f32, f32) = (0.85, 1.25);
/// Срез фильтра в самой глубине, Гц: остаются бас и гул аккорда.
const DEEP: f32 = 520.0;

impl Music {
    pub fn new(seed: u32) -> Self {
        let now = THEMES[0].sections[0].chords[0];
        Self {
            rng: Rng::new(seed),
            band: Band::new(),
            hall: Fdn::new(1.12),
            cues: [Due { wait: 0.0, inst: Inst::Piano, midi: 0, vel: 0.0, dur: 0.0, ch: now }; 160],
            count: 0,
            theme: usize::MAX,
            bar: 0,
            pass: 0,
            plan: Plan { section: 0, phrase: None, lead: Inst::Piano, double: false, lift: false, kit: [Kit::Out; 2], enter: 0, kick: 0, comp: [0; 2], felt: false, fill: 0, intro: false },
            last_phrase: [usize::MAX; 2],
            left: 0.8,
            tempo: Drift::new(seed + 1, 0.08),
            tod: 0.0,
            speed: 0.0,
            ride: 0.0,
            tape: [Delay::new(1024), Delay::new(1024)],
            wow: [0.0; 2],
            sway: Drift::new(seed + 2, 0.23),
            wow_at: 80.0,
            warm: [[Lp1::hz(8600.0), Lp1::hz(10_500.0)]; 2],
            echo: [Delay::new(48_000), Delay::new(48_000)],
            echo_lp: [Lp1::hz(1500.0), Lp1::hz(1300.0)],
            echo_at: 27_000.0,
            dust: (Pink::default(), Svf::new(1500.0, 0.8), 0.0, 0.0),
            muffle: Glide::new(9000.0, 0.7, 0.28),
            lp: [Svf::new(18_000.0, 0.6); 2],
            skins: Glide::new(1.0, 0.045, 0.16),
            drum_lp: [Svf::new(6000.0, 0.6); 2],
            level: Glide::new(0.0, 0.5, 0.3),
            stage: LevelId::Free,
            scene: Scene::Calm,
            next: None,
            chaser: None,
            calm_for: 9.0,
            heat: 0.0,
            beat: 0.8,
            len: 3.2,
            show: false,
            hold: Glide::new(0.0, 0.26, 0.34),
            open: Glide::new(0.0, 2.6, 2.0),
            riff: (0, 9.0),
            now,
            tonic: false,
            clock: 0.0,
            log: Vec::new(),
        }
    }

    /// Тема по времени суток, с запасом на границах: туда-обратно темы не дёргаются.
    /// В истории у каждого уровня тема своя.
    fn wanted(&self, tod: f32) -> usize {
        match self.stage.info().theme {
            Theme::ByHour => {}
            Theme::Ridge => return RIDGE,
            Theme::Glade => return GLADE,
            Theme::Dusk => return DUSK,
            Theme::Mill => return MILL,
            Theme::Lanterns => return LANTERNS,
        }
        const EDGE: [f32; 3] = [0.22, 0.47, 0.64];
        let raw = |t: f32| EDGE.iter().filter(|e| t >= **e).count();
        if self.theme > 3 || raw(tod - 0.012) > self.theme || raw(tod + 0.012) < self.theme { raw(tod) } else { self.theme }
    }

    fn due(&mut self, wait: f32, inst: Inst, midi: u8, vel: f32, dur: f32) {
        if self.count < self.cues.len() {
            self.cues[self.count] = Due { wait: wait.max(0.0), inst, midi, vel: vel.clamp(0.02, 1.0), dur: dur.max(0.04), ch: self.now };
            self.count += 1;
        }
    }

    /// Секунды от начала такта до доли `at`: слабые восьмые и шестнадцатые оттянуты, бит качается.
    fn feel(&self, at: f32) -> f32 {
        let (e, s) = THEMES[self.theme.min(7)].style.swing;
        let x = at.fract() * 4.0;
        let k = (x as usize).min(3);
        let p = [0.0, e * s, e, e + (1.0 - e) * s, 1.0];
        (at.floor() + lerp(p[k], p[k + 1], x - k as f32)) * self.beat
    }
    /// Нота на доле `at`, оттянутая на `lay` мс и сыгранная с неточностью до `ms`.
    fn play(&mut self, at: f32, lay: f32, ms: f32, inst: Inst, midi: u8, vel: f32, dur: f32) {
        let t = self.feel(at) + 0.012 + (lay + ms * self.rng.human()) * 0.001;
        let v = vel * (1.0 + 0.08 * self.rng.human());
        self.due(t, inst, midi, v, dur * self.beat);
    }

    /// Собрать следующий восьмитакт.
    fn plan(&mut self) {
        // Большая форма длиннее трёх минут: барабаны приходят, уходят и возвращаются, мелодия отдыхает, припев не стоит на одном месте.
        use Kit::*;
        let chase = matches!(self.scene, Scene::Hunt | Scene::Slide);
        let first = self.pass == 0;
        let (section, kit, enter, rest) = if chase {
            match self.pass % 5 {
                0 => (0, [Full, Full], 0, false),
                1 => (1, [Full, Full], 0, false),
                2 => (0, [Full, Full], 0, true),
                3 => (0, [Soft, Full], 2, false),
                _ => (1, [Full, Full], 0, false),
            }
        } else {
            match if first { 0 } else { (self.pass - 1) % 8 + 1 } {
                0 => (0, [Soft, Full], 4, false),
                1 => (0, [Full, Full], 0, false),
                2 => (1, [Full, Full], 0, false),
                3 => (0, [Full, Full], 0, true),
                4 => (0, [Out, Full], 4, false),
                5 => (1, [Full, Full], 0, false),
                6 => (0, [Soft, Full], 4, false),
                7 => (0, [Full, Out], 6, true),
                _ => (1, [Full, Full], 0, false),
            }
        };
        let th = &THEMES[self.theme.min(7)];
        let n = th.sections[section].phrases.len();
        // Первая фраза каждой темы это мотив: по нему уровень и узнаётся.
        let phrase = if rest {
            None
        } else if first {
            Some(0)
        } else {
            let mut p = (self.rng.unit() * n as f32) as usize % n;
            if p == self.last_phrase[section] {
                p = (p + 1) % n;
            }
            Some(p)
        };
        if let Some(p) = phrase {
            self.last_phrase[section] = p;
        }
        let was = self.plan.lead;
        let r = &mut self.rng;
        let mut lead = th.style.leads[if first { 0 } else { r.bits() as usize % 3 }];
        if !first && lead == was && r.chance(0.7) {
            lead = th.style.leads[r.bits() as usize % 3];
        }
        let breakdown = kit[0] == Out && !first;
        self.plan = Plan {
            section,
            phrase,
            // Когда барабаны ушли, мотив поёт шкатулка.
            lead: if breakdown && !chase { Inst::Box } else { lead },
            double: !chase && !breakdown && self.pass % 8 == 6 && self.theme != MILL,
            lift: !first && r.chance(0.22),
            kit,
            enter,
            kick: r.bits() as usize % 3,
            comp: [r.bits() as usize % 5, r.bits() as usize % 5],
            felt: r.chance(0.3),
            fill: r.bits(),
            intro: first && !chase,
        };
    }

    /// Сочинить следующий такт.
    fn compose(&mut self) {
        if self.staged() {
            return;
        }
        let want = self.wanted(self.tod);
        if self.theme > 7 || (want != self.theme && self.bar % 2 == 0) {
            // Темы сцепляются на границе такта: прежние ноты дозвучат поверх общего тона.
            let quick = self.theme <= 7 && self.pass + self.bar > 0;
            self.theme = want;
            (self.bar, self.pass) = (0, 0);
            self.plan();
            if quick {
                // На ходу бит не обрывается: новая тема подхватывает его сразу.
                self.plan.intro = false;
            }
        } else if self.bar >= THEMES[self.theme].sections[self.plan.section].chords.len() {
            self.bar = 0;
            self.pass += 1;
            self.plan();
        }
        self.measure();
    }

    /// Аранжировка слоёв: у каждой темы своя, езда и угроза её двигают.
    fn mix(&self) -> Mix {
        let ride = self.ride;
        let h = self.heat;
        let g = |pad, piano, pluck, kalimba, keys, bass, drum, pad_cut| Mix { pad, piano, pluck, kalimba, keys, bass, drum, pad_cut };
        let m = match self.theme {
            RIDGE => g(0.95, 1.05, 0.75, 0.80, 0.80, 0.90, 0.82, 760.0),
            GLADE => g(0.80, 0.95, 0.85, 0.80, 0.86, 0.95, 0.88, 680.0),
            DUSK => g(0.90, 0.95, 0.75, 0.80, 0.90, 0.95, 0.85, 600.0),
            LANTERNS => g(0.80, 1.05, 0.70, 0.92, 0.88, 1.00, 0.88, 760.0),
            MILL => g(0.55, 0.90, 0.95, 0.95, 0.84, 1.05, 1.00, 640.0),
            HUNT => g(0.70, 0.92, 0.95, 0.70, 0.88, 0.92, 0.88 + 0.15 * h, 420.0 + 700.0 * h),
            SLIDE => g(1.05, 0.92, 0.80, 0.70, 0.88, 1.15, 0.90 + 0.20 * h, 380.0 + 900.0 * h),
            _ => g(0.95, 1.10, 0.80, 1.00, 0.92, 1.05, 1.05, 900.0),
        };
        let calm = !matches!(self.scene, Scene::Hunt | Scene::Slide);
        match self.scene {
            Scene::Hush(_) => Mix { pad: 0.0, pad_cut: 400.0, ..m },
            _ if calm => Mix { drum: m.drum * lerp(0.72, 1.0, ride), ..m },
            _ => m,
        }
    }

    /// Насколько вокруг пусто и тихо, 0..1: на вершине целиком, на открытых склонах ниже наполовину.
    /// В лесу, у деревни, на лесопилке, в погоне и на финише музыка играет полно.
    fn quiet(&self, c: &Controls) -> f32 {
        let place = match self.theme {
            RIDGE => 1.0,
            GLADE | DUSK => 0.5,
            _ => 0.0,
        };
        let alone = (1.0 - step(0.05, 0.40, c.forest)) * (1.0 - step(0.0, 0.5, c.village));
        if self.scene == Scene::Calm { place * alone } else { 0.0 }
    }

    pub fn run(&mut self, c: &Controls, paused: bool, out: [&mut Buf; 2]) {
        self.tod = c.tod;
        self.speed += (c.speed - self.speed) * pole(1.5, DT);
        self.ride = step(2.0, 14.0, self.speed);
        self.tonic = false;
        self.watch(c);
        self.left -= DT;
        if self.left <= 0.0 {
            self.compose();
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
                self.log.push(Played { time: self.clock, inst: q.inst, midi: q.midi, vel: q.vel, dur: q.dur, theme: self.theme as u8, chord: q.ch });
            }
        }
        self.clock += DT as f64;

        let [mut l, mut r, mut dl, mut dr, mut sl, mut sr, mut ping] = [[0.0; BLOCK]; 7];
        let mix = self.mix();
        self.band.run(&mix, [&mut l, &mut r], [&mut dl, &mut dr], [&mut sl, &mut sr], &mut ping);

        // Эхо на три шестнадцатых: темп меняется, и лента догоняет его, а не прыгает.
        let want = (self.beat * 0.75 * SR).clamp(9000.0, 46_000.0);
        let next = self.echo_at + (want - self.echo_at).clamp(-6.0, 6.0);
        let at = Ramp::line(self.echo_at, next);
        self.echo_at = next;
        for i in 0..BLOCK {
            let a = self.echo_lp[0].lp(self.echo[0].frac(at.at(i)));
            let b = self.echo_lp[1].lp(self.echo[1].frac(at.at(i)));
            // Слева, справа, слева: повторы ходят по кругу и глохнут.
            self.echo[0].push(ping[i] * 0.7 + b * 0.42);
            self.echo[1].push(a * 0.80);
            l[i] += a * 0.40;
            r[i] += b * 0.40;
            sl[i] += b * 0.18;
            sr[i] += a * 0.18;
        }
        // Короткий прыжок музыку не трогает, долгий уносит её вглубь: сама она стихает раньше своего зала.
        let air = c.flight > LONG.0 && c.height > 0.5 && !c.grind;
        let hold = self.hold.to(if air { step(LONG.0, LONG.1, c.flight) } else { 0.0 });
        for i in 0..BLOCK {
            let near = 1.0 - 0.55 * hold.at(i);
            l[i] *= near;
            r[i] *= near;
        }
        let hold = hold.end();
        self.hall.set(2.7, 2300.0);
        self.hall.run([&sl, &sr], [&mut l, &mut r], Ramp::line(0.62, 0.62));

        // Кассета: медленная волна, быстрая дрожь и редкий увод; четыре–шесть центов, не больше.
        self.wow[0] = (self.wow[0] + 0.55 * DT).fract();
        self.wow[1] = (self.wow[1] + 6.1 * DT).fract();
        let at = 80.0 + 30.0 * sin_turn(self.wow[0]) + 0.75 * sin_turn(self.wow[1]) + 22.0 * self.sway.next();
        let tape = Ramp::line(self.wow_at, at);
        self.wow_at = at;

        let chase = matches!(self.scene, Scene::Hunt | Scene::Slide);
        // Погоня открывает фильтр вместе с угрозой. Пауза и падение в снег накрывают музыку, как подушкой.
        let open = if chase { 1500.0 * 6.0f32.powf(self.heat) } else { 9500.0 };
        let cut = self.muffle.to(if paused { 1100.0 } else if c.tumble > 0.5 { 900.0 } else { open }).end();
        let cut = cut * (DEEP / cut.max(DEEP)).powf(hold);
        for f in &mut self.lp {
            f.set(cut, 0.6);
        }
        let dull = lerp(5600.0, 8800.0, self.ride) * (300.0f32 / 6000.0).powf(hold);
        for f in &mut self.drum_lp {
            f.set(dull, 0.62);
        }
        let skins = self.skins.to(1.0 - 0.6 * hold);
        // У костра, когда ехать уже некуда, музыка отступает и даёт послушать вечер.
        let hearth = 1.0 - 0.16 * step(0.60, 0.70, self.tod) * (1.0 - step(0.3, 4.0, self.speed));
        let open = self.open.to(self.quiet(c)).end();
        let level = self.level.to((1.0 - 0.30 * open) * if paused { 0.50 } else { hearth * self.trim() * (1.0 - 0.25 * hold) });
        let [ol, or] = out;
        for i in 0..BLOCK {
            let w = self.rng.white();
            // Пластинка: редкие мягкие песчинки и почти неслышный шорох.
            if self.rng.unit() < 7.0 / SR {
                self.dust.2 = 0.10 + self.rng.unit().powi(4);
                self.dust.3 = self.rng.range(0.30, 0.70);
            }
            self.dust.2 *= 0.988;
            let hiss = self.dust.0.tick(w) * 0.0020;
            let tick = self.dust.1.bp(w * self.dust.2) * 0.040;
            for n in 0..2 {
                let (x, d, side) = if n == 0 { (l[i], dl[i], self.dust.3) } else { (r[i], dr[i], 1.0 - self.dust.3) };
                let d = soft(self.drum_lp[n].lp(d) * 2.4) * 0.42 * skins.at(i);
                self.tape[n].push(x + d);
                let x = self.tape[n].frac(tape.at(i));
                // Чётная гармоника с лампы, постоянная составляющая уйдёт на мастере.
                let x = soft((x + 0.14 * x * x) * 2.6) + hiss + tick * side;
                let x = self.warm[n][0].lp(x);
                let x = self.warm[n][1].lp(x) * 1.14;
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
