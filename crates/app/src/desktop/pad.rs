//! Геймпад на Windows, Linux и Mac с Intel.
use crate::{input::Pad, rumble::Feel};
use core3d::{frame::FrameState, glam::vec2};
use gilrs::{
    Axis, Button, GamepadId, Gilrs,
    ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Replay, Ticks},
};

pub struct PadReader {
    /// `None`: система не дала доступа к геймпадам, играем с клавиатуры.
    all: Option<Gilrs>,
    /// Тот, которого трогали последним.
    now: Option<GamepadId>,
    motor: Option<(GamepadId, Effect)>,
    feel: Feel,
    sent: f32,
    wait: f32,
}

impl PadReader {
    pub fn new() -> Self {
        Self { all: Gilrs::new().ok(), now: None, motor: None, feel: Feel::default(), sent: 0.0, wait: 0.0 }
    }

    pub fn read(&mut self, _: f32) -> Pad {
        let Some(all) = &mut self.all else { return Pad::default() };
        while let Some(e) = all.next_event() {
            self.now = Some(e.id);
        }
        let Some(g) = self.now.and_then(|id| all.connected_gamepad(id)).or_else(|| all.gamepads().next().map(|g| g.1)) else {
            self.now = None;
            return Pad::default();
        };
        self.now = Some(g.id());
        let on = |b| g.is_pressed(b);
        let axis = |a| g.value(a);
        // У триггеров бывает только кнопка, без хода.
        let trigger = |b| g.button_data(b).map_or(0.0, |d| d.value().max(d.is_pressed() as u8 as f32));
        let pair = |a, b| on(a) as i32 as f32 - on(b) as i32 as f32;
        Pad {
            connected: true,
            left: vec2(axis(Axis::LeftStickX), axis(Axis::LeftStickY)),
            right: vec2(axis(Axis::RightStickX), axis(Axis::RightStickY)),
            triggers: [trigger(Button::LeftTrigger2), trigger(Button::RightTrigger2)],
            a: on(Button::South),
            b: on(Button::East),
            x: on(Button::West),
            y: on(Button::North),
            bumpers: [on(Button::LeftTrigger), on(Button::RightTrigger)],
            menu: on(Button::Start),
            dpad: vec2(pair(Button::DPadRight, Button::DPadLeft) + axis(Axis::DPadX), pair(Button::DPadUp, Button::DPadDown) + axis(Axis::DPadY)).clamp(vec2(-1.0, -1.0), vec2(1.0, 1.0)),
        }
    }

    /// `None` на паузе и в меню: вибрации нет. Второе в паре это дрожь земли 0..1.
    pub fn feel(&mut self, s: Option<(&FrameState, f32)>, dt: f32) {
        let out = self.feel.update(s, dt);
        let (Some(all), Some(id)) = (&mut self.all, self.now) else { return };
        if self.motor.as_ref().is_none_or(|m| m.0 != id) {
            if !all.connected_gamepad(id).is_some_and(|g| g.is_ff_supported()) || out < 0.01 {
                return;
            }
            let base = |kind| BaseEffect { kind, scheduling: Replay { play_for: Ticks::from_ms(1000), ..Default::default() }, ..Default::default() };
            let made = EffectBuilder::new()
                .add_effect(base(BaseEffectType::Strong { magnitude: 40_000 }))
                .add_effect(base(BaseEffectType::Weak { magnitude: 65_000 }))
                .repeat(Repeat::Infinitely)
                .gamepads(&[id])
                .gain(0.0)
                .finish(all);
            let Ok(e) = made else { return };
            let _ = e.play();
            (self.motor, self.sent) = (Some((id, e)), 0.0);
        }
        self.wait += dt;
        // 30 раз в секунду достаточно: каждая отправка уходит в драйвер.
        if self.wait >= 1.0 / 30.0
            && (out - self.sent).abs() > 0.01
            && let Some((_, e)) = &self.motor
        {
            self.sent = if out < 0.01 { 0.0 } else { out };
            let _ = e.set_gain(self.sent);
            self.wait = 0.0;
        }
    }
}
