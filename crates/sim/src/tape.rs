//! A snapshot of the physics for rewinding: everything the next step depends on. The world, the obstacles and
//! the rails are not part of it, and the game passes the live obstacles anew before every step.
use crate::*;

/// The cloth, camera and pose are kept as they are, so after going back the rider continues with the
/// same movement.
#[derive(Clone)]
pub struct Moment {
    body: Body,
    mode: Phase,
}

/// The same as `Mode` but without pointers: the snapshot lies in one piece.
#[derive(Clone)]
#[allow(clippy::large_enum_variant)]
enum Phase {
    Ride,
    Tumble(Ragdoll),
    Rise { from: Past, origin: Vec3, over: f32, t: f32 },
}
impl Phase {
    fn of(m: &Mode) -> Self {
        match m {
            Mode::Ride => Phase::Ride,
            Mode::Tumble(d) => Phase::Tumble((**d).clone()),
            Mode::Rise { from, origin, over, t } => Phase::Rise { from: (**from).clone(), origin: *origin, over: *over, t: *t },
        }
    }
}

core3d::moment! {
    Body of Sim {
        ride: Ride,
        rider: Hero,
        cloth: Cloth,
        chase: Chase,
        prev: Snapshot,
        now: Snapshot,
        rest: f32,
        steps: u64,
        time: f32,
        tod: f32,
        at: f32,
        route_dir: Vec3,
        stuck: f32,
        cut: bool,
        finishing: bool,
        finish_left: bool,
        rested: bool,
        hush: f32,
    } but { solid, sight, live, rails, mode, spare, conditions, through, framing, }
}

impl Sim {
    /// A new snapshot. After that `save` updates it without allocating memory.
    pub fn moment(&self) -> Moment {
        Moment { body: self.copy_of(), mode: Phase::of(&self.mode) }
    }
    pub fn save(&self, m: &mut Moment) {
        self.copy_to(&mut m.body);
        m.mode = Phase::of(&self.mode);
    }
    /// Goes back to a snapshot. The tumble and getting up take the memory set aside for them at
    /// load time.
    pub fn load(&mut self, m: &Moment) {
        self.copy_from(&m.body);
        self.live.clear();
        match std::mem::replace(&mut self.mode, Mode::Ride) {
            Mode::Tumble(b) => self.spare.0 = Some(b),
            Mode::Rise { from, .. } => self.spare.1 = Some(from),
            Mode::Ride => {}
        }
        self.mode = match &m.mode {
            Phase::Ride => Mode::Ride,
            Phase::Tumble(d) => {
                let mut b = self.spare.0.take().unwrap_or_else(|| Box::new(d.clone()));
                (*b).clone_from(d);
                Mode::Tumble(b)
            }
            Phase::Rise { from, origin, over, t } => {
                let mut b = self.spare.1.take().unwrap_or_else(|| Box::new(from.clone()));
                (*b).clone_from(from);
                Mode::Rise { from: b, origin: *origin, over: *over, t: *t }
            }
        };
    }

    /// The run goes on beyond the finish of this world: the rider passes the gate at speed.
    pub fn set_through(&mut self, on: bool) {
        self.through = on;
    }
    /// Continues a run begun in a neighbouring world with the same coordinates: speed, pose, cloth and camera pass
    /// over as they are, only the snow under the board and the route change. Neither a tumble nor a rail is carried
    /// across the border: the switch waits for them to end.
    pub fn carry_on(&mut self, world: &World, from: &Sim) {
        let calm = from.tod;
        self.load(&from.moment());
        let place = route::locate(&world.route, self.ride.pos, None);
        self.at = place.at;
        self.tod = self.hour(world, place.at);
        self.hush = calm + from.hush - self.tod;
        (self.finishing, self.finish_left, self.rested, self.stuck) = (false, false, false, 0.0);
        self.framing = from.framing;
    }
}
