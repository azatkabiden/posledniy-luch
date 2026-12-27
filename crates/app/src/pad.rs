//! The gamepad through GameController and a light vibration from the snow through CoreHaptics.
use crate::{input::Pad, rumble::Feel};
use core3d::{frame::FrameState, glam::vec2};
use objc2::{AnyThread, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_core_haptics::*;
use objc2_foundation::NSArray;
use objc2_game_controller::*;

pub struct PadReader {
    gamepad: Option<(Retained<GCController>, Retained<GCExtendedGamepad>)>,
    rumble: Option<Rumble>,
    /// There is no need to look for a new gamepad every frame.
    search_in: f32,
}

impl PadReader {
    pub fn new() -> Self {
        Self { gamepad: None, rumble: None, search_in: 0.0 }
    }

    pub fn read(&mut self, dt: f32) -> Pad {
        self.search_in -= dt;
        if self.search_in <= 0.0 {
            self.search_in = 1.0;
            let now = unsafe { GCController::current() };
            if now.as_ref().map(Retained::as_ptr) != self.gamepad.as_ref().map(|g| Retained::as_ptr(&g.0)) {
                self.rumble = now.as_ref().and_then(|c| Rumble::new(c));
                self.gamepad = now.and_then(|c| unsafe { c.extendedGamepad() }.map(|g| (c, g)));
            }
        }
        let Some((_, g)) = &self.gamepad else { return Pad::default() };
        unsafe {
            let stick = |d: &GCControllerDirectionPad| vec2(d.xAxis().value(), d.yAxis().value());
            Pad {
                connected: true,
                left: stick(&g.leftThumbstick()),
                right: stick(&g.rightThumbstick()),
                triggers: [g.leftTrigger().value(), g.rightTrigger().value()],
                a: g.buttonA().isPressed(),
                b: g.buttonB().isPressed(),
                x: g.buttonX().isPressed(),
                y: g.buttonY().isPressed(),
                bumpers: [g.leftShoulder().isPressed(), g.rightShoulder().isPressed()],
                menu: g.buttonMenu().isPressed(),
                dpad: stick(&g.dpad()),
            }
        }
    }

    /// `None` on pause and in the menu: no vibration. The second in the pair is the shaking of the ground
    /// 0..1.
    pub fn feel(&mut self, s: Option<(&FrameState, f32)>, dt: f32) {
        if let Some(r) = &mut self.rumble {
            r.update(s, dt);
        }
    }
}

struct Rumble {
    _engine: Retained<CHHapticEngine>,
    player: Retained<ProtocolObject<dyn CHHapticPatternPlayer>>,
    feel: Feel,
    sent: f32,
    wait: f32,
    playing: bool,
    /// How long the current event has been playing.
    age: f32,
}
/// An event lasts half a minute and is restarted: there are no endless continuous events.
const LONG: f32 = 28.0;

impl Rumble {
    fn new(c: &GCController) -> Option<Self> {
        unsafe {
            // The bindings hide this method behind iOS, but macOS has had it since version 11.
            let engine: Option<Retained<CHHapticEngine>> = msg_send![&*c.haptics()?, createEngineWithLocality: GCHapticsLocalityDefault];
            let engine = engine?;
            engine.startAndReturnError().ok()?;
            let p = |id, v| CHHapticEventParameter::initWithParameterID_value(CHHapticEventParameter::alloc(), id, v);
            let params = NSArray::from_retained_slice(&[p(CHHapticEventParameterIDHapticIntensity, 1.0), p(CHHapticEventParameterIDHapticSharpness, 0.25)]);
            let event = CHHapticEvent::initWithEventType_parameters_relativeTime_duration(CHHapticEvent::alloc(), CHHapticEventTypeHapticContinuous, &params, 0.0, LONG as f64 + 2.0);
            let pattern = CHHapticPattern::initWithEvents_parameters_error(CHHapticPattern::alloc(), &NSArray::from_retained_slice(&[event]), &NSArray::new()).ok()?;
            let player = engine.createPlayerWithPattern_error(&pattern).ok()?;
            Some(Self { _engine: engine, player, feel: Feel::default(), sent: -1.0, wait: 0.0, playing: false, age: 0.0 })
        }
    }
    fn update(&mut self, s: Option<(&FrameState, f32)>, dt: f32) {
        let out = self.feel.update(s, dt);
        self.wait += dt;
        self.age += dt;
        // 30 times a second is enough: every request is an object and a call into another process.
        if self.wait < 1.0 / 30.0 && self.playing {
            return;
        }
        unsafe {
            if out > 0.01 && (!self.playing || self.age > LONG) {
                self.playing = self.player.startAtTime_error(0.0).is_ok();
                (self.sent, self.age) = (-1.0, 0.0);
            } else if self.playing && out < 0.005 {
                let _ = self.player.stopAtTime_error(0.0);
                self.playing = false;
            }
            if self.playing && (out - self.sent).abs() > 0.01 {
                self.sent = out;
                let id = CHHapticDynamicParameterIDHapticIntensityControl;
                let p = CHHapticDynamicParameter::initWithParameterID_value_relativeTime(CHHapticDynamicParameter::alloc(), id, out, 0.0);
                let _ = self.player.sendParameters_atTime_error(&NSArray::from_retained_slice(&[p]), 0.0);
            }
        }
        self.wait = 0.0;
    }
}
