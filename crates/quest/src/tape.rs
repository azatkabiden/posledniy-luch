//! A snapshot of the level's events for the rewind: the chase, pines, logs, lights, goals, checkpoints.
//!
//! What has been done for good does not come back. Ride time goes on, or a record could be put together from
//! lucky pieces. Hints that were given stay given, and what was seen stays seen.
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
        // The setup of the level.
        character, today, rules, trip, onward, chase, before, route, field, lanes, slab, crew, lights, lights_total, start,
        // Lives for one frame.
        orders, flash, bear_steps, bear_roar,
        // Not subject to the rewind.
        time, seen, told, watch,
    }
}
impl Moment {
    /// The lists of pines lie apart from the snapshot, bytes.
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
    /// No memory allocations: the pines go into lists allocated beforehand.
    pub fn save(&self, m: &mut Moment) {
        self.copy_to(m);
    }
    pub fn load(&mut self, m: &Moment) {
        self.copy_from(m);
        while self.orders.pop().is_some() {}
        // A return to the checkpoint is cancelled together with what led to it.
        self.returning = None;
    }
    pub fn finished(&self) -> bool {
        self.finished
    }
    /// A return to the checkpoint has already been requested: you cannot stay in such a moment.
    pub fn returning(&self) -> bool {
        self.returning.is_some()
    }
    /// The same run once more: hints that have already been given stay silent.
    pub fn again(&self, level: &Level, ride: &Ride) -> Self {
        let mut out = Self { seen: self.seen, watch: self.watch, ..Self::with(level, ride) };
        out.set_carry(self.before);
        out
    }
    /// The tally the next section starts with.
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
    /// Starts the section with this tally. Call it before the first `update`.
    pub fn set_carry(&mut self, c: Carry) {
        (self.before, self.time) = (c, c.time);
        self.tally = Tally { lights: c.lights, falls: c.falls, returns: c.returns, longest_air: c.air, longest_rail: c.rail, combo: c.combo, ..Tally::default() };
    }
    /// Continues the run of the previous section on the move: a flight through the gate counts as one, and
    /// the time does not stop.
    pub fn carry_on(&mut self, from: &Quest) {
        self.set_carry(from.carry());
        (self.moving, self.air, self.was_down, self.watch) = (from.moving, from.air, from.was_down, from.watch);
    }
}
