//! Springs and easing curves. Springs keep their velocity when the target changes,
//! so interrupted animations stay smooth.

/// How a spring should feel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpringKind {
    /// Critically damped, no overshoot. Color and opacity fades.
    Smooth,
    /// Fast with a hint of overshoot. Presses and hovers.
    Snappy,
    /// Visible overshoot. Toggles, droplets, playful motion.
    Bouncy,
    /// Slow and heavy. Layout changes and trailing edges.
    Gentle,
}

impl SpringKind {
    /// `(stiffness, damping)` for a unit mass.
    pub fn params(self) -> (f32, f32) {
        match self {
            SpringKind::Smooth => (260.0, 32.0),
            SpringKind::Snappy => (520.0, 34.0),
            SpringKind::Bouncy => (380.0, 22.0),
            SpringKind::Gentle => (170.0, 24.0),
        }
    }
}

/// A damped spring moving `value` towards `target`.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    pub kind: SpringKind,
}

impl Spring {
    pub fn new(value: f32, kind: SpringKind) -> Spring {
        Spring {
            value,
            velocity: 0.0,
            target: value,
            kind,
        }
    }

    /// True once the spring has stopped moving.
    pub fn settled(&self) -> bool {
        self.value == self.target && self.velocity == 0.0
    }

    /// Advance by `dt` seconds. Returns true while still moving.
    pub fn step(&mut self, dt: f32) -> bool {
        if self.settled() {
            return false;
        }
        let (k, c) = self.kind.params();
        let steps = (dt / (1.0 / 240.0)).ceil().max(1.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            let accel = k * (self.target - self.value) - c * self.velocity;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
        if (self.target - self.value).abs() < 0.001 && self.velocity.abs() < 0.02 {
            self.value = self.target;
            self.velocity = 0.0;
        }
        !self.settled()
    }
}

/// Classic easing curves over `0.0..=1.0`.
pub mod ease {
    pub fn out_cubic(t: f32) -> f32 {
        let u = 1.0 - t.clamp(0.0, 1.0);
        1.0 - u * u * u
    }

    pub fn in_out_cubic(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        }
    }

    pub fn smoothstep(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}
