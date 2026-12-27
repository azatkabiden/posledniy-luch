//! Input: keys, mouse and gamepad come down to one `Drive` per frame.
use core3d::glam::{Vec2, vec2};
use ui::Nav;

/// The command to the rider for a frame. The physics smooths it.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Drive {
    /// + right on the screen.
    pub steer: f32,
    /// + forward (faster), - back (brake).
    pub pitch: f32,
    /// Barrel roll: + right.
    pub roll: f32,
    pub jump: bool,
    pub grab: bool,
    /// Rewind while it is held.
    pub back: bool,
    /// Turn of the view per frame, radians: + right, + up.
    pub look: Vec2,
    /// Flight in photo mode: forward and up.
    pub fly: Vec2,
    pub pad: bool,
}

/// Key codes do not depend on the layout: WASD works in the Russian one too.
pub mod key {
    pub const A: u16 = 0;
    pub const S: u16 = 1;
    pub const D: u16 = 2;
    pub const F: u16 = 3;
    pub const Q: u16 = 12;
    pub const W: u16 = 13;
    pub const E: u16 = 14;
    pub const R: u16 = 15;
    pub const ENTER: u16 = 36;
    pub const TAB: u16 = 48;
    pub const SPACE: u16 = 49;
    pub const ESC: u16 = 53;
    pub const ENTER2: u16 = 76;
    pub const LEFT: u16 = 123;
    pub const RIGHT: u16 = 124;
    pub const DOWN: u16 = 125;
    pub const UP: u16 = 126;
}

pub fn nav(code: u16) -> Option<Nav> {
    Some(match code {
        key::UP | key::W => Nav::Up,
        key::DOWN | key::S | key::TAB => Nav::Down,
        key::LEFT | key::A => Nav::Left,
        key::RIGHT | key::D => Nav::Right,
        key::ENTER | key::ENTER2 | key::SPACE => Nav::Accept,
        key::ESC => Nav::Back,
        _ => return None,
    })
}

/// The state of the gamepad from one poll.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pad {
    pub connected: bool,
    pub left: Vec2,
    pub right: Vec2,
    pub triggers: [f32; 2],
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    /// The bumpers: left and right.
    pub bumpers: [bool; 2],
    pub menu: bool,
    pub dpad: Vec2,
}

pub const MOUSE_SPEED: f32 = 0.0026;
const PAD_LOOK: f32 = 2.6;

#[derive(Default)]
pub struct Held {
    down: u128,
    pub shift: bool,
    /// Mouse movement accumulated since the last frame, points.
    pub mouse: Vec2,
    pub pad: Pad,
    was: Pad,
    /// The gamepad was touched last.
    pub on_pad: bool,
    /// The rider is in flight: the vertical of the stick turns flips instead of speeding up.
    pub air: bool,
    repeat: f32,
    /// The jump button was pressed back in the menu: until it is released this is not a jump.
    spent: bool,
    /// The same for the rewind button: it also pages through the menu and leaves it.
    done: bool,
}

fn deadzone(v: Vec2) -> Vec2 {
    let l = v.length();
    if l < 0.12 { Vec2::ZERO } else { v / l * ((l - 0.12) / 0.88).min(1.0) }
}

impl Held {
    pub fn press(&mut self, code: u16, down: bool) {
        if code < 128 {
            let bit = 1 << code;
            self.down = if down { self.down | bit } else { self.down & !bit };
        }
        self.on_pad &= !down;
    }
    pub fn is(&self, code: u16) -> bool {
        self.down >> code & 1 == 1
    }
    /// The window lost focus: the key releases will not come any more.
    pub fn release_all(&mut self) {
        (self.down, self.shift, self.mouse) = (0, false, Vec2::ZERO);
    }
    /// A menu is open: whatever confirmed an item does not jump on the snow.
    pub fn in_menu(&mut self) {
        (self.spent, self.done) = (true, true);
    }
    fn axis(&self, neg: [u16; 2], pos: [u16; 2]) -> f32 {
        let on = |k: [u16; 2]| k.iter().any(|c| self.is(*c)) as i32 as f32;
        on(pos) - on(neg)
    }

    /// A new poll of the gamepad. Returns a step through the menu: a press at once, holding repeats.
    pub fn poll(&mut self, pad: Pad, dt: f32) -> Option<Nav> {
        self.was = std::mem::replace(&mut self.pad, pad);
        let stick = if pad.dpad != Vec2::ZERO { pad.dpad } else { deadzone(pad.left) };
        self.on_pad = pad.connected && (self.on_pad || pad.a || pad.b || pad.x || pad.y || pad.menu || pad.bumpers != [false; 2] || stick.length() > 0.3);
        if pad.a && !self.was.a {
            return Some(Nav::Accept);
        }
        if (pad.b && !self.was.b) || (pad.menu && !self.was.menu) {
            return Some(Nav::Back);
        }
        if stick.length() < 0.5 {
            self.repeat = 0.0;
            return None;
        }
        let fresh = self.repeat == 0.0;
        self.repeat += dt;
        if !fresh && self.repeat < 0.40 {
            return None;
        }
        self.repeat = if fresh { 1e-4 } else { 0.28 };
        Some(match stick {
            v if v.y.abs() >= v.x.abs() => if v.y > 0.0 { Nav::Up } else { Nav::Down },
            v => if v.x > 0.0 { Nav::Right } else { Nav::Left },
        })
    }
    pub fn pad_pressed(&self, f: impl Fn(&Pad) -> bool) -> bool {
        f(&self.pad) && !f(&self.was)
    }

    /// Takes the command for the frame. `invert` flips the view vertically.
    pub fn take(&mut self, dt: f32, invert: bool) -> Drive {
        let p = &self.pad;
        let (l, r) = (deadzone(p.left), deadzone(p.right));
        let mouse = std::mem::take(&mut self.mouse) * vec2(1.0, -1.0) * MOUSE_SPEED;
        let mut look = mouse + r * r.length() * PAD_LOOK * dt;
        if invert {
            look.y = -look.y;
        }
        // Triggers are more precise than the stick: its vertical is heeded only when tilted on purpose.
        let lean = if self.air { l.y } else { p.triggers[1] - p.triggers[0] + if l.y.abs() > 0.55 { l.y } else { 0.0 } };
        let side = |k: usize| p.bumpers[k] as i32 as f32;
        let keys = self.axis([key::DOWN, key::S], [key::UP, key::W]);
        let jump = self.is(key::SPACE) || p.a;
        self.spent &= jump;
        let back = self.is(key::TAB) || p.b;
        self.done &= back;
        Drive {
            steer: (self.axis([key::LEFT, key::A], [key::RIGHT, key::D]) + l.x).clamp(-1.0, 1.0),
            pitch: (keys + lean).clamp(-1.0, 1.0),
            roll: (self.axis([key::Q; 2], [key::E; 2]) + side(1) - side(0)).clamp(-1.0, 1.0),
            jump: jump && !self.spent,
            grab: self.shift || p.x,
            back: back && !self.done,
            look,
            fly: vec2(keys + l.y, self.axis([key::Q; 2], [key::E; 2]) + p.triggers[1] - p.triggers[0]).clamp(Vec2::NEG_ONE, Vec2::ONE),
            pad: self.on_pad,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_cancel_and_release() {
        let mut h = Held::default();
        h.press(key::A, true);
        assert_eq!(h.take(0.01, false).steer, -1.0);
        h.press(key::RIGHT, true);
        assert_eq!(h.take(0.01, false).steer, 0.0);
        h.press(key::A, false);
        assert_eq!(h.take(0.01, false).steer, 1.0);
        h.release_all();
        assert_eq!(h.take(0.01, false), Drive::default());
    }

    #[test]
    fn menu_press_is_not_a_jump() {
        let mut h = Held::default();
        h.in_menu();
        h.press(key::SPACE, true);
        assert!(!h.take(0.01, false).jump && !h.take(0.01, false).jump, "the space that started the run");
        h.press(key::SPACE, false);
        h.take(0.01, false);
        h.press(key::SPACE, true);
        assert!(h.take(0.01, false).jump);
    }

    #[test]
    fn leaving_the_menu_with_b_does_not_rewind() {
        let mut h = Held::default();
        h.in_menu();
        h.poll(Pad { connected: true, b: true, ..Default::default() }, 0.01);
        assert!(!h.take(0.01, false).back && !h.take(0.01, false).back);
        h.poll(Pad { connected: true, ..Default::default() }, 0.01);
        h.take(0.01, false);
        h.press(key::TAB, true);
        assert!(h.take(0.01, false).back);
    }

    #[test]
    fn tricks_in_the_air() {
        let mut h = Held::default();
        h.press(key::Q, true);
        assert_eq!(h.take(0.01, false).roll, -1.0);
        h.press(key::E, true);
        assert_eq!(h.take(0.01, false).roll, 0.0);
        h.release_all();
        let pad = Pad { connected: true, left: vec2(0.0, -0.4), triggers: [0.0, 1.0], bumpers: [false, true], ..Default::default() };
        h.poll(pad, 0.01);
        assert!(h.on_pad);
        assert_eq!((h.take(0.01, false).pitch, h.take(0.01, false).roll), (1.0, 1.0), "on the snow the right trigger speeds up");
        h.air = true;
        assert!(h.take(0.01, false).pitch < -0.2, "in flight the same stick is a back flip");
    }

    #[test]
    fn mouse_is_consumed_once_and_inverts() {
        let mut h = Held { mouse: vec2(10.0, 10.0), ..Default::default() };
        let d = h.take(0.01, false);
        assert!(d.look.x > 0.0 && d.look.y < 0.0);
        assert_eq!(h.take(0.01, false).look, Vec2::ZERO);
        h.mouse = vec2(0.0, 10.0);
        assert!(h.take(0.01, true).look.y > 0.0);
    }

    #[test]
    fn stick_steps_once_then_repeats() {
        let mut h = Held::default();
        let pad = Pad { connected: true, left: vec2(0.0, -1.0), ..Default::default() };
        let steps = (0..60).filter(|_| h.poll(pad, 1.0 / 60.0) == Some(Nav::Down)).count();
        assert!((4..=7).contains(&steps), "{steps}");
        assert_eq!(h.poll(Pad { a: true, ..pad }, 0.01), Some(Nav::Accept));
        assert_eq!(h.poll(Pad { a: true, connected: true, ..Default::default() }, 0.01), None, "holding does not press again");
    }
}
