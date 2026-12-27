//! Strength of the gamepad vibration from the snow: one and the same on all systems.
use core3d::frame::FrameState;

#[derive(Default)]
pub struct Feel {
    level: f32,
    knock: f32,
}
impl Feel {
    /// `None` on pause and in the menu: no vibration. The second in the pair is the shaking of the ground
    /// 0..1. Returns the strength 0..1.
    pub fn update(&mut self, s: Option<(&FrameState, f32)>, dt: f32) -> f32 {
        let mut want = 0.0;
        if let Some((s, ground)) = s {
            let c = &s.contact;
            if c.grounded {
                // The hiss of the snow is barely felt in the hand, skidding is more noticeable, a landing is
                // a short jolt.
                want = (c.speed * 0.0035 + c.skid.abs() * 0.045 + c.edge.abs() * c.load * 0.05).min(0.38);
                self.knock = self.knock.max((c.impact * 0.10).min(0.8));
            }
            want = (want + ground * 0.5).min(0.7);
        }
        self.knock *= (-dt * 9.0).exp();
        self.level += (want - self.level) * (1.0 - (-dt * 14.0).exp());
        (self.level + self.knock).min(1.0)
    }
}
