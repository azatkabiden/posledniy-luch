//! Staging the chase: where the den is, at which places the bear comes ahead and where its forest ends.
//! Everything is worked out once on loading: how much room there is beside the course and where no pines
//! fall.
use crate::ground::{Field, Route, away};
use crate::math::*;
use core3d::glam::Vec2;
use core3d::level::{EventKind, Level, StageProp};

const STEP: f32 = 2.0;
/// Room is not searched for beyond this distance from the axis.
const WIDE: f32 = 16.0;
/// How many metres the rider covers while the bear runs alongside.
const RUN: f32 = 56.0;
/// One episode for about this many metres of the chase.
const EVERY: f32 = 270.0;

/// The den: where the bear climbs out and where it rears up.
#[derive(Clone, Copy, Debug)]
pub struct Lair {
    /// The number of the event that starts the chase.
    pub event: usize,
    pub gap: f32,
    pub from: Vec2,
    /// The way around the den and the place where the bear is visible from the course.
    pub path: [Vec2; 2],
    pub s: f32,
}

pub struct Lanes {
    /// Free room from the axis: towards `side(d)` and the other way.
    room: Vec<[f32; 2]>,
    pub lair: Option<Lair>,
    /// Metres of the route where the bear should end up beside the rider.
    pub spots: Vec<f32>,
    /// The edge the bear will not cross.
    pub edge: Option<f32>,
    /// Edges of the jumps: no time for looking back there.
    pub lips: Vec<f32>,
}

/// The side axis: a positive offset for the direction `d` (left on the screen).
pub fn side(d: Vec2) -> Vec2 {
    Vec2::new(d.y, -d.x)
}

impl Lanes {
    pub fn new(level: &Level, route: &Route, field: &Field, falls: &[f32]) -> Self {
        let mut room = Vec::with_capacity((route.length() / STEP) as usize + 1);
        for i in 0..=(route.length() / STEP) as usize {
            let s = i as f32 * STEP;
            let (p, n) = (route.at(s), side(route.dir(s, 4.0)));
            room.push([1.0f32, -1.0].map(|k| {
                let mut u = 2.0;
                while u < WIDE {
                    let q = p + n * (k * u);
                    if field.near(q).any(|c| away(c, q).0 < 1.0) {
                        break;
                    }
                    u += 0.5;
                }
                u
            }));
        }
        let find = |kind: StageProp| level.data.stage.iter().filter(move |s| s.kind == kind);
        let mut lips: Vec<f32> = find(StageProp::KickerLip).map(|k| route.locate(xz(k.pos), None).0).collect();
        lips.sort_by(f32::total_cmp);
        let events = &level.data.events;
        let start = events.iter().enumerate().find_map(|(i, e)| if let EventKind::BearStart { from, gap } = e.kind { Some((i, xz(from), gap)) } else { None });
        let stop = events.iter().find(|e| matches!(e.kind, EventKind::BearStop)).map(|e| route.meters(e.at));
        let lair = start.map(|(event, from, gap)| {
            // It keeps to the side of the axis the entrance is on. It goes around the rock of the den from
            // above.
            let den = find(StageProp::Den).map(|d| xz(d.pos)).min_by(|a, b| a.distance_squared(from).total_cmp(&b.distance_squared(from)));
            let (s, _) = route.locate(den.unwrap_or(from), None);
            let on = |s: f32, u: f32| route.at(s) + side(route.dir(s, 4.0)) * u;
            let u = (from - route.at(s)).dot(side(route.dir(s, 4.0)));
            let (k, u) = (u.signum(), u.abs());
            let show = if den.is_some() { u.min(9.0) } else { u };
            let back = if den.is_some() { 6.5 } else { 0.0 };
            Lair { event, gap, from, path: [on(s - back + 0.6, k * u.min(16.5)), on(s - back, k * show)], s }
        });
        let edge = stop.map(|s| lips.iter().copied().find(|l| (s - 25.0..s + 60.0).contains(l)).unwrap_or(s));
        let mut out = Self { room, lair, spots: vec![], edge, lips };
        if let (Some(l), Some(stop)) = (lair, edge) {
            out.plan(l.s + 95.0, stop - 190.0, falls);
        }
        out
    }

    /// Evenly over the chase, but where no pines fall underfoot and the bear has room to run.
    fn plan(&mut self, from: f32, to: f32, falls: &[f32]) {
        let n = ((to - from) / EVERY + 0.7).clamp(1.0, 5.0) as usize;
        for i in 0..n {
            let ideal = lerp(from, to, (i as f32 + 0.5) / n as f32);
            let mut best = (f32::MAX, ideal);
            for k in -22..=22 {
                let s = ideal + k as f32 * 4.0;
                if s < from || s > to || self.spots.last().is_some_and(|p| s - p < 130.0) {
                    continue;
                }
                let hit = falls.iter().filter(|f| (s - 4.0..s + RUN + 6.0).contains(*f)).count() as f32;
                let lip = self.lips.iter().filter(|l| (s - 6.0..s + RUN).contains(*l)).count() as f32;
                let mut tight = 0.0;
                for j in 0..14 {
                    let q = s + j as f32 * 4.0;
                    tight += (15.5 - self.room(q, 0.0, 1.0).min(9.0) - self.room(q, 0.0, -1.0).min(9.0)).max(0.0) / 14.0;
                }
                let cost = (s - ideal).abs() / 90.0 + hit * 1.5 + lip * 0.8 + tight * 0.4;
                if cost < best.0 {
                    best = (cost, s);
                }
            }
            if best.0 < f32::MAX {
                self.spots.push(best.1);
            }
        }
    }

    /// Free room to the side over the stretch `s .. s + ahead`; `k` is the sign of the side.
    pub fn room(&self, s: f32, ahead: f32, k: f32) -> f32 {
        let i = ((s / STEP) as usize).min(self.room.len() - 1);
        let j = (((s + ahead) / STEP).ceil() as usize).clamp(i + 1, self.room.len());
        self.room[i..j].iter().map(|r| r[(k < 0.0) as usize]).fold(WIDE, f32::min)
    }
}
