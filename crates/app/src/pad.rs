//! Геймпад через GameController и лёгкая вибрация от снега через CoreHaptics.
use crate::input::Pad;
use core3d::{frame::FrameState, glam::vec2};
use objc2::{AnyThread, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_core_haptics::*;
use objc2_foundation::NSArray;
use objc2_game_controller::*;

pub struct PadReader {
    gamepad: Option<(Retained<GCController>, Retained<GCExtendedGamepad>)>,
    rumble: Option<Rumble>,
    /// Искать новый геймпад каждый кадр незачем.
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

    /// `None` на паузе и в меню: вибрации нет. Второе в паре это дрожь земли 0..1.
    pub fn feel(&mut self, s: Option<(&FrameState, f32)>, dt: f32) {
        if let Some(r) = &mut self.rumble {
            r.update(s, dt);
        }
    }
}

struct Rumble {
    _engine: Retained<CHHapticEngine>,
    player: Retained<ProtocolObject<dyn CHHapticPatternPlayer>>,
    level: f32,
    sent: f32,
    wait: f32,
    knock: f32,
    playing: bool,
    /// Сколько звучит текущее событие.
    age: f32,
}
/// Событие длится полминуты и перезапускается: бесконечных непрерывных событий нет.
const LONG: f32 = 28.0;

impl Rumble {
    fn new(c: &GCController) -> Option<Self> {
        unsafe {
            // Привязки прячут этот метод за iOS, но на macOS он есть с версии 11.
            let engine: Option<Retained<CHHapticEngine>> = msg_send![&*c.haptics()?, createEngineWithLocality: GCHapticsLocalityDefault];
            let engine = engine?;
            engine.startAndReturnError().ok()?;
            let p = |id, v| CHHapticEventParameter::initWithParameterID_value(CHHapticEventParameter::alloc(), id, v);
            let params = NSArray::from_retained_slice(&[p(CHHapticEventParameterIDHapticIntensity, 1.0), p(CHHapticEventParameterIDHapticSharpness, 0.25)]);
            let event = CHHapticEvent::initWithEventType_parameters_relativeTime_duration(CHHapticEvent::alloc(), CHHapticEventTypeHapticContinuous, &params, 0.0, LONG as f64 + 2.0);
            let pattern = CHHapticPattern::initWithEvents_parameters_error(CHHapticPattern::alloc(), &NSArray::from_retained_slice(&[event]), &NSArray::new()).ok()?;
            let player = engine.createPlayerWithPattern_error(&pattern).ok()?;
            Some(Self { _engine: engine, player, level: 0.0, sent: -1.0, wait: 0.0, knock: 0.0, playing: false, age: 0.0 })
        }
    }
    fn update(&mut self, s: Option<(&FrameState, f32)>, dt: f32) {
        let mut want = 0.0;
        if let Some((s, ground)) = s {
            let c = &s.contact;
            if c.grounded {
                // Шорох снега чуть слышен рукой, соскальзывание заметнее, приземление это короткий толчок.
                want = (c.speed * 0.0035 + c.skid.abs() * 0.045 + c.edge.abs() * c.load * 0.05).min(0.38);
                self.knock = self.knock.max((c.impact * 0.10).min(0.8));
            }
            want = (want + ground * 0.5).min(0.7);
        }
        self.knock *= (-dt * 9.0).exp();
        self.level += (want - self.level) * (1.0 - (-dt * 14.0).exp());
        self.wait += dt;
        self.age += dt;
        let out = (self.level + self.knock).min(1.0);
        // 30 раз в секунду достаточно: каждая отправка это объект и вызов в чужой процесс.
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
