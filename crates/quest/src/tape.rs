//! Снимок событий уровня для перемотки: погоня, сосны, брёвна, огоньки, цели, контрольные точки.
//!
//! Не возвращается сделанное навсегда. Время спуска идёт дальше, иначе рекорд можно было бы собрать из удачных кусков.
//! Сказанные подсказки остаются сказанными, увиденное увиденным.
use crate::*;

core3d::moment! {
    Moment of Quest {
        actors: Actors,
        was: Spot,
        prey: Prey,
        rest: f32,
        steps: u64,
        moving: bool,
        fresh: bool,
        cursor: usize,
        bear: Option<Bear>,
        slide: Option<Slide>,
        pines: Pines,
        things: Moving,
        pack: Pack,
        pending: u64,
        show: Option<(Vec3, f32)>,
        reached: Option<u8>,
        returning: Option<f32>,
        pinned: f32,
        lost: f32,
        finished: bool,
        tally: Tally,
        air: f32,
        was_down: bool,
        done: u8,
        jolt: f32,
        rumble: f32,
    } but {
        // Устройство уровня.
        character, today, rules, trip, onward, chase, before, route, field, lanes, slab, crew, lights, lights_total, start,
        // Живёт один кадр.
        orders, flash, bear_steps, bear_roar,
        // Перемотке не подчиняется.
        time, seen, told, watch,
    }
}
impl Moment {
    /// Списки сосен лежат отдельно от снимка, байт.
    #[doc(hidden)]
    pub const HEAP: usize = Pines::HEAP;
    pub fn actors(&self) -> &Actors {
        &self.actors
    }
}

impl Quest {
    pub fn moment(&self) -> Moment {
        self.copy_of()
    }
    /// Без выделений памяти: сосны ложатся в уже выделенные списки.
    pub fn save(&self, m: &mut Moment) {
        self.copy_to(m);
    }
    pub fn load(&mut self, m: &Moment) {
        self.copy_from(m);
        while self.orders.pop().is_some() {}
        // Возврат к контрольной точке отменён вместе с тем, что к нему привело.
        self.returning = None;
    }
    pub fn finished(&self) -> bool {
        self.finished
    }
    /// Возврат к контрольной точке уже заказан: в такой миг остаться нельзя.
    pub fn returning(&self) -> bool {
        self.returning.is_some()
    }
    /// Тот же спуск ещё раз: подсказки, которые уже звучали, молчат.
    pub fn again(&self, level: &Level, ride: &Ride) -> Self {
        let mut out = Self { seen: self.seen, watch: self.watch, ..Self::with(level, ride) };
        out.set_carry(self.before);
        out
    }
    /// Счёт, с которым начинается следующий участок.
    pub fn carry(&self) -> Carry {
        let t = &self.tally;
        Carry {
            time: self.time,
            lights: t.lights,
            lights_total: self.before.lights_total.saturating_add(self.lights_total),
            falls: t.falls,
            returns: t.returns,
            air: t.longest_air,
            rail: t.longest_rail,
            combo: t.combo,
        }
    }
    /// Начать участок с этим счётом. Звать до первого `update`.
    pub fn set_carry(&mut self, c: Carry) {
        (self.before, self.time) = (c, c.time);
        self.tally = Tally { lights: c.lights, falls: c.falls, returns: c.returns, longest_air: c.air, longest_rail: c.rail, combo: c.combo, ..Tally::default() };
    }
    /// Продолжить спуск прошлого участка на ходу: полёт через ворота считается одним, время не останавливается.
    pub fn carry_on(&mut self, from: &Quest) {
        self.set_carry(from.carry());
        (self.moving, self.air, self.was_down, self.watch) = (from.moving, from.air, from.was_down, from.watch);
    }
}
