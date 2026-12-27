//! Связь игрового потока и потока звука без блокировок.
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering::*};

use core3d::level::LevelId;

/// Тройной буфер: писатель никогда не ждёт, читатель видит самый свежий целый снимок.
pub struct Triple<T> {
    slots: [UnsafeCell<T>; 3],
    /// Биты 0..1: свободный слот, бит 2: в нём новые данные.
    mid: AtomicU8,
    back: UnsafeCell<u8>,
    front: UnsafeCell<u8>,
}
const FRESH: u8 = 4;
// SAFETY: `back` трогает только писатель, `front` только читатель, слоты переходят из рук в руки обменом `mid`.
unsafe impl<T: Copy + Send> Sync for Triple<T> {}
impl<T: Copy> Triple<T> {
    pub fn new(v: T) -> Self {
        Self { slots: [UnsafeCell::new(v), UnsafeCell::new(v), UnsafeCell::new(v)], mid: AtomicU8::new(1), back: UnsafeCell::new(0), front: UnsafeCell::new(2) }
    }
    /// # Safety
    /// Вызывает только один поток-писатель.
    pub unsafe fn write(&self, v: T) {
        unsafe {
            let b = &mut *self.back.get();
            *self.slots[*b as usize].get() = v;
            *b = self.mid.swap(*b | FRESH, AcqRel) & 3;
        }
    }
    /// # Safety
    /// Вызывает только один поток-читатель.
    pub unsafe fn read(&self) -> T {
        unsafe {
            let f = &mut *self.front.get();
            if self.mid.load(Relaxed) & FRESH != 0 {
                *f = self.mid.swap(*f, AcqRel) & 3;
            }
            *self.slots[*f as usize].get()
        }
    }
}

/// Мягкие звуки меню.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSound {
    /// Перемещение по пунктам.
    Move,
    /// Выбор.
    Select,
    /// Назад.
    Back,
    /// Ползунок сдвинулся на деление.
    Tick,
    /// Меню открылось.
    Open,
    /// Меню закрылось.
    Close,
}

/// Событие спуска, которое знает только игра.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// Контрольная точка пройдена.
    Checkpoint,
    /// Необязательная цель выполнена.
    Goal,
    /// Огонёк собран. `Actors::light_picked` слышен и без этого вызова, двойного звука не будет.
    Light,
    /// Погоня догнала: удар и тишина до контрольной точки.
    Caught,
    /// Финиш уровня.
    Finish,
}

/// Разовое событие. `s` сила 0..1, `pan` -1..1, `at` откуда слышно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    None,
    Land { s: f32, hard: f32 },
    Jump { s: f32 },
    Wood { s: f32, pan: f32 },
    Fall { s: f32 },
    /// Мягкий удар о снег посреди кувырка.
    Bump { s: f32 },
    Tinkle { s: f32 },
    Ui(UiSound),
    Cue(Cue),
    /// Лапа медведя: 0 и 1 передние, 2 и 3 задние.
    Step { paw: u8, s: f32, at: Source },
    Roar { s: f32, at: Source },
    /// Короткий рык перед рывком.
    Snarl { s: f32 },
    /// Ствол затрещал.
    Crack { at: Source },
    /// Сосна легла.
    Timber { s: f32, at: Source },
    /// Лавина сорвалась.
    Slab { at: Source },
    /// Бревно ударилось о бревно или о снег.
    Log { s: f32, at: Source },
    /// Фейерверк: выстрел (`up`) или разрыв; `kind` 0 пион, 1 с треском, 2 большой.
    Shell { up: bool, kind: u8, at: Source },
    /// Доска легла на перила или сошла с них.
    Rail { on: bool, kind: u8, s: f32 },
    /// Укол палкой.
    Pole { s: f32, pan: f32 },
}

const RING: usize = 128;
/// Очередь событий: один писатель, один читатель. Если звук стоит, лишние события теряются.
pub struct Ring {
    slots: [UnsafeCell<Event>; RING],
    head: AtomicUsize,
    tail: AtomicUsize,
}
// SAFETY: слот пишет только писатель до публикации `head` и читает только читатель до публикации `tail`.
unsafe impl Sync for Ring {}
impl Ring {
    pub fn new() -> Self {
        Self { slots: [const { UnsafeCell::new(Event::None) }; RING], head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }
    /// # Safety
    /// Вызывает только один поток-писатель.
    pub unsafe fn push(&self, e: Event) {
        let h = self.head.load(Relaxed);
        if h.wrapping_sub(self.tail.load(Acquire)) < RING {
            unsafe { *self.slots[h % RING].get() = e };
            self.head.store(h.wrapping_add(1), Release);
        }
    }
    /// # Safety
    /// Вызывает только один поток-читатель.
    pub unsafe fn pop(&self) -> Option<Event> {
        let t = self.tail.load(Relaxed);
        if t == self.head.load(Acquire) {
            return None;
        }
        let e = unsafe { *self.slots[t % RING].get() };
        self.tail.store(t.wrapping_add(1), Release);
        Some(e)
    }
}

/// Источник в мире относительно слушателя.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Source {
    pub gain: f32,
    /// -1 слева .. 1 справа.
    pub pan: f32,
    pub dist: f32,
    /// 0 спереди .. 1 за спиной.
    pub rear: f32,
}
pub const FIRE: usize = 0;
pub const HEARTH: usize = 1;
pub const CHAPEL: usize = 2;
pub const LAMP_A: usize = 3;
pub const LAMP_B: usize = 4;
pub const LIFT_A: usize = 5;
pub const LIFT_B: usize = 6;
pub const HUM: usize = 7;
pub const BROOK: usize = 8;
/// Источники уровней истории: неподвижные и живые.
pub const SAW: usize = 9;
pub const BRIDGE: usize = 10;
pub const SNOWGUN: usize = 11;
pub const GROOMER: usize = 12;
pub const SLEIGH: usize = 13;
pub const BEAR: usize = 14;
/// Падающих сосен слышно две: 15 и 16.
pub const PINE_A: usize = 15;
pub const SLIDE: usize = 17;
pub const LOGS: usize = 18;
pub const SOURCES: usize = 19;

/// Снимок состояния игры, сведённый к тому, что слышно.
#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub tod: f32,
    pub speed: f32,
    pub ground: f32,
    /// |закантовка|, рад.
    pub edge: f32,
    /// Куда заложен поворот на экране: -1 влево .. 1 вправо.
    pub lean: f32,
    /// |соскальзывание|, м/с.
    pub skid: f32,
    pub depth: f32,
    pub load: f32,
    pub groomed: f32,
    pub powder: f32,
    /// Лёд под доской, 0..1.
    pub ice: f32,
    pub tumble: f32,
    /// Скорость воздуха относительно головы, м/с, и откуда он дует: доля в правое ухо -1..1.
    pub air: f32,
    pub air_side: f32,
    /// Метель вместе с порывом, 0..1.
    pub storm: f32,
    /// Высота над снегом, м.
    pub height: f32,
    pub forest: f32,
    /// Близость пролетающих мимо деревьев слева и справа.
    pub near_l: f32,
    pub near_r: f32,
    /// Движение рук и корпуса, 0..1.
    pub body: f32,
    pub village: f32,
    pub src: [Source; SOURCES],
    /// Музыку и голоса места по нему подсказывает таблица уровней.
    pub level: LevelId,
    /// Две лыжи вместо доски.
    pub ski: bool,
    /// Сколько длится полёт, с (на перилах 0).
    pub flight: f32,
    pub bear: bool,
    pub bear_threat: f32,
    pub bear_speed: f32,
    /// Рост снежного облака 0..1; ноль значит, что лавины нет.
    pub slide: f32,
    pub slide_threat: f32,
    pub slide_speed: f32,
    /// Две ближайшие падающие сосны: скорость макушки, м/с, и наклон 0..1.
    pub tip: [f32; 2],
    pub lean_over: [f32; 2],
    /// Сколько катится брёвен и как быстро, м/с.
    pub logs: f32,
    pub log_speed: f32,
    pub groomer_speed: f32,
    pub sleigh_speed: f32,
    /// Скольжение по перилам: вид (`RailKind` числом), скорость, длина, пройденная доля, поворот поперёк.
    pub grind: bool,
    pub rail: u8,
    pub rail_speed: f32,
    pub rail_len: f32,
    pub rail_at: f32,
    pub rail_side: f32,
    /// Идёт фейерверк.
    pub show: bool,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            tod: 0.0, speed: 0.0, ground: 1.0, edge: 0.0, lean: 0.0, skid: 0.0, depth: 0.1, load: 1.0, groomed: 0.0, powder: 0.6, ice: 0.0, tumble: 0.0,
            air: 0.0, air_side: 0.0, storm: 0.0, height: 0.0, forest: 0.0, near_l: 0.0, near_r: 0.0, body: 0.0, village: 0.0, src: [Source::default(); SOURCES],
            level: LevelId::Free, ski: false, flight: 0.0, bear: false, bear_threat: 0.0, bear_speed: 0.0, slide: 0.0, slide_threat: 0.0, slide_speed: 0.0, tip: [0.0; 2], lean_over: [0.0; 2],
            logs: 0.0, log_speed: 0.0, groomer_speed: 0.0, sleigh_speed: 0.0, grind: false, rail: 0, rail_speed: 0.0, rail_len: 8.0, rail_at: 0.0, rail_side: 0.0, show: false,
        }
    }
}

pub struct Shared {
    pub ctl: Triple<Controls>,
    pub ring: Ring,
    pub volumes: [AtomicU32; 3],
    pub paused: AtomicBool,
    /// Плавно увести всё в тишину перед выходом.
    pub quit: AtomicBool,
    /// Сколько блоков посчитано: по нему видно, что устройство живо.
    pub beats: AtomicU32,
    /// Звук затих после `quit`.
    pub quiet: AtomicBool,
}
impl Shared {
    pub fn new() -> Self {
        Self {
            ctl: Triple::new(Controls::default()),
            ring: Ring::new(),
            volumes: [const { AtomicU32::new(0x3f80_0000) }; 3],
            paused: AtomicBool::new(false),
            quit: AtomicBool::new(false),
            beats: AtomicU32::new(0),
            quiet: AtomicBool::new(false),
        }
    }
    pub fn volume(&self, i: usize) -> f32 {
        f32::from_bits(self.volumes[i].load(Relaxed))
    }
    pub fn set_volume(&self, i: usize, v: f32) {
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        self.volumes[i].store(v.to_bits(), Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triple_never_tears_and_ends_on_last() {
        let t = std::sync::Arc::new(Triple::new([0u64; 8]));
        let w = t.clone();
        let h = std::thread::spawn(move || {
            for i in 1..=200_000u64 {
                // SAFETY: единственный писатель.
                unsafe { w.write([i; 8]) };
            }
        });
        let mut last = 0;
        while last < 200_000 {
            // SAFETY: единственный читатель.
            let v = unsafe { t.read() };
            assert!(v.iter().all(|x| *x == v[0]) && v[0] >= last);
            last = v[0];
        }
        h.join().unwrap();
    }
    #[test]
    fn ring_keeps_order_and_drops_overflow() {
        let r = Ring::new();
        // SAFETY: один поток.
        unsafe {
            for i in 0..RING * 2 {
                r.push(Event::Jump { s: i as f32 });
            }
            for i in 0..RING {
                assert_eq!(r.pop(), Some(Event::Jump { s: i as f32 }));
            }
            assert_eq!(r.pop(), None);
        }
    }
}
