//! Прогресс истории: простой текст, чтобы его можно было прочитать и поправить руками.
use crate::Report;
use core3d::level::{Character, LevelId, STORY};
use std::fmt::Write as _;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Best {
    pub done: bool,
    /// Лучшее время, с.
    pub time: Option<f32>,
    /// Больше всего огоньков за один спуск.
    pub lights: u8,
    /// Бит i: i-я цель уровня хоть раз выполнена.
    pub goals: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub character: Character,
    /// По порядку `STORY`.
    best: [Best; STORY.len()],
}

const HEAD: &str = "luch-progress 1";
const KEYS: [&str; STORY.len()] = ["summit", "bear-forest", "avalanche", "sawmill", "village"];

fn slot(id: LevelId) -> Option<usize> {
    STORY.iter().position(|l| *l == id)
}

impl Progress {
    pub fn best(&self, id: LevelId) -> Best {
        slot(id).map(|i| self.best[i]).unwrap_or_default()
    }
    /// Первый уровень и свободный спуск открыты всегда, остальные после прохождения предыдущего.
    pub fn is_open(&self, id: LevelId) -> bool {
        match slot(id) {
            Some(i) if i > 0 => self.best[i - 1].done,
            _ => true,
        }
    }
    /// Самый дальний открытый уровень: с него предлагаем продолжить.
    pub fn current(&self) -> LevelId {
        STORY.iter().rev().copied().find(|l| self.is_open(*l)).unwrap_or_default()
    }
    /// Записать прохождение. Заполняет `report.best_time`, возвращает true при новом рекорде времени.
    pub fn record(&mut self, report: &mut Report) -> bool {
        let Some(i) = slot(report.level) else { return false };
        let b = &mut self.best[i];
        let record = report.time.is_finite() && b.time.is_none_or(|t| report.time < t);
        b.done = true;
        if record {
            b.time = Some(report.time);
        }
        b.lights = b.lights.max(report.lights);
        for (k, (_, ok)) in report.goals.iter().enumerate() {
            b.goals |= (*ok as u8) << k;
        }
        report.best_time = b.time;
        record
    }

    fn text(&self) -> String {
        let mut s = format!("{HEAD}\ncharacter {}\n", if self.character == Character::Skier { "skier" } else { "snowboarder" });
        for (k, b) in KEYS.iter().zip(&self.best).filter(|(_, b)| b.done) {
            let _ = writeln!(s, "{k} time={:.3} lights={} goals={}", b.time.unwrap_or(0.0), b.lights, b.goals);
        }
        s
    }
    /// Непонятные строки пропускаются: одна испорченная не стирает остальной прогресс.
    fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.lines().take(64) {
            let mut words = line.split_whitespace();
            let Some(key) = words.next() else { continue };
            if key == "character" {
                if words.next() == Some("skier") {
                    out.character = Character::Skier;
                }
            } else if let Some(i) = KEYS.iter().position(|k| *k == key) {
                let mut b = Best { done: true, ..Best::default() };
                for (k, v) in words.filter_map(|w| w.split_once('=')) {
                    match k {
                        "time" => b.time = v.parse().ok().filter(|t: &f32| t.is_finite() && *t > 0.0),
                        "lights" => b.lights = v.parse().unwrap_or(0),
                        "goals" => b.goals = v.parse().unwrap_or(0),
                        _ => {}
                    }
                }
                out.best[i] = b;
            }
        }
        // Испорчена середина: раз пройден дальний уровень, пройдены и все до него.
        if let Some(last) = out.best.iter().rposition(|b| b.done) {
            out.best[..last].iter_mut().for_each(|b| b.done = true);
        }
        out
    }
    /// Нет файла или он испорчен: начинаем с чистого листа, игра не падает.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path).map(|b| Self::parse(&String::from_utf8_lossy(&b))).unwrap_or_default()
    }
    /// Пишем рядом и переименовываем: обрыв питания посреди записи не портит старый файл.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("tmp");
        {
            use std::io::Write as _;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(self.text().as_bytes())?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, path)
    }
}
