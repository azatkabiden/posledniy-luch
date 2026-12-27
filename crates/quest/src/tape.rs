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
        character, today, rules, route, field, lanes, slab, lights, lights_total, start,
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
        Self { seen: self.seen, watch: self.watch, ..Self::with(level, ride) }
    }
}
